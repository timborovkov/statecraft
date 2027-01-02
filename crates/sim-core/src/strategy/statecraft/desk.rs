//! What reaches the player's desk, why now, and what can wait.
//!
//! Three questions are answered here, always from the state of the world and never by
//! chance: how much a government matters to another one (its *closeness*, a sum of named
//! ties), which real cause stands behind a letter, and whether the letter is worth
//! stopping the clock for. The weights are AUTHORED GAME VALUES.
use super::*;
use crate::strategy::provinces::province_distance;
use crate::strategy::views::name;

/// Governments with at least this much to do with the player write and are written about.
pub const HEARD_AT: i32 = 25;
/// Even a country with few ties hears from this many governments, the closest ones.
const HEARD_LEAST: usize = 10;
/// Capitals this close, in kilometres, are neighbours although water lies between them.
const NEAR_KM: i64 = 700;
/// How long a quarrel explains a new one.
const GRUDGE_DAYS: u32 = 1100;
/// Governments this close call on the player without being asked.
const FRIEND_AT: i32 = 60;
/// Heat or tension that friends want to talk about.
const SHARED_HEAT: i32 = 40;
/// Papers of one kind that may lie in the tray before others stop writing.
const TRAY_ROOM: usize = 3;
/// Days until the same leader can ask again, and until another friend does.
const VISIT_AGAIN: u32 = 360;
const CALL_REST: u32 = 90;

/// One reason why two governments matter to each other.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bond {
    pub weight: i32,
    /// Completes "France is ...", as told to the player.
    pub words: String,
}
/// First letter in upper case, for sentences that open with a name or a label.
fn opened(text: &str) -> String {
    let mut c = text.chars();
    c.next()
        .map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}
fn joined(list: &[String]) -> String {
    match list {
        [] => String::new(),
        [one] => one.clone(),
        [most @ .., last] => format!("{} and {last}", most.join(", ")),
    }
}
impl World {
    fn near_capitals(a: &CountryId, b: &CountryId) -> bool {
        let at = |c| province_profile(seat_province(c)?).map(|p| p.at);
        at(a)
            .zip(at(b))
            .is_some_and(|(a, b)| province_distance(a, b).isqrt() * 111 / 10 <= NEAR_KM)
    }
    /// A shared border, or capitals with only a narrow sea between them.
    pub fn neighbours(&self, content: &Content, a: &CountryId, b: &CountryId) -> bool {
        content
            .strategy
            .as_ref()
            .is_some_and(|r| r.adjacent(a, b) || r.adjacent(b, a))
            || Self::near_capitals(a, b)
    }
    /// Everything that makes `them` matter to `me`, the strongest tie first.
    pub fn shared_ties(&self, content: &Content, me: &CountryId, them: &CountryId) -> Vec<Bond> {
        let mut list: Vec<Bond> = vec![];
        if me == them || !self.countries.contains_key(them) {
            return list;
        }
        let (state, s) = (self.st(), self.sc());
        let mut add = |weight: i32, words: String| list.push(Bond { weight, words });
        if let Some(w) = state.wars.iter().find(|w| w.opposes(me, them)) {
            add(40, format!("at war with you since {}", spelled(w.started)));
        }
        if self.neighbours(content, me, them) {
            add(30, "your neighbour".into());
        }
        if state.has_pact(me, them, Pact::Alliance) {
            add(25, "your ally".into());
        }
        if let Some(d) = s
            .esteem(me, them)
            .rival_since
            .or(s.esteem(them, me).rival_since)
        {
            add(25, format!("your rival since {}", spelled(d)));
        }
        for (by, target, words) in [
            (me, them, "under your sanctions since"),
            (them, me, "holding sanctions against you since"),
        ] {
            if let Some(c) = state.trade.case(by, target) {
                add(20, format!("{words} {}", spelled(c.since)));
            }
        }
        if let Some((place, heat)) = self.hottest_dispute(me, them) {
            add(
                10 + heat / 10,
                format!("on the other side of the dispute over {}", disputed(place)),
            );
        }
        let interest = interest_in(me, &them.0);
        if interest > 0 {
            add(
                interest * 12,
                [
                    "of interest to you",
                    "important to you",
                    "a vital interest of yours",
                ][(interest - 1).clamp(0, 2) as usize]
                    .into(),
            );
        }
        let shared = s
            .orgs
            .list
            .iter()
            .filter(|o| o.close() && o.in_force() && o.active(&me.0) && o.active(&them.0))
            .map(|o| o.name.clone())
            .collect::<Vec<_>>();
        if !shared.is_empty() {
            add(
                8 + 4 * shared.len().min(2) as i32,
                format!("a fellow member of the {}", joined(&shared[..1])),
            );
        }
        if state.has_pact(me, them, Pact::Trade) {
            add(8, "tied to you by a trade agreement".into());
        }
        if let Some(t) = s.treaties_between(me, them).next() {
            add(
                8,
                format!("bound to you by the treaty of {}", spelled(t.signed)),
            );
        }
        let size = self.gdp(content, them) * 100 / self.gdp(content, me).max(1);
        if size >= 40 {
            add(
                (size / 8).clamp(5, 18) as i32,
                "one of the largest economies you deal with".into(),
            );
        }
        list.sort_by_key(|b| std::cmp::Reverse(b.weight));
        list
    }
    /// How much `them` matters to `me`: the sum of its bonds.
    pub fn closeness(&self, content: &Content, me: &CountryId, them: &CountryId) -> i32 {
        self.shared_ties(content, me, them)
            .iter()
            .map(|b| b.weight)
            .sum()
    }
    /// Whether another letter may come. One that needs an answer comes alone; papers that
    /// wait in the tray keep nobody from writing until a few have piled up.
    pub(in crate::strategy) fn room_for_letters(&self, content: &Content) -> bool {
        let offers = &self.sc().offers;
        offers.len() < TRAY_ROOM && offers.iter().all(|o| self.offer_can_wait(content, o))
    }
    /// The same for pacts, of which each government proposes one at a time.
    pub(in crate::strategy) fn room_for_pacts(&self, content: &Content, from: &CountryId) -> bool {
        let list = &self.st().proposals;
        list.len() < TRAY_ROOM
            && (list.iter()).all(|p| &p.from != from && self.proposal_can_wait(content, p))
    }
    /// Whether the player hears from a government. The others deal with the foreign ministry.
    pub fn heard(&self, content: &Content, them: &CountryId) -> bool {
        let me = &self.player;
        let mine = self.closeness(content, me, them);
        if mine <= 0 {
            return false;
        }
        if mine >= HEARD_AT {
            return true;
        }
        let key = |c: &CountryId, v: i32| (std::cmp::Reverse(v), c.clone());
        let own = key(them, mine);
        self.countries
            .keys()
            .filter(|c| *c != me && *c != them)
            .filter(|c| key(c, self.closeness(content, me, c)) < own)
            .take(HEARD_LEAST)
            .count()
            < HEARD_LEAST
    }
    /// "France is your neighbour and your ally."
    pub(in crate::strategy) fn standing(&self, content: &Content, them: &CountryId) -> String {
        let bonds = self.shared_ties(content, &self.player, them);
        let words: Vec<String> = bonds.into_iter().take(2).map(|b| b.words).collect();
        let who = name(content, them);
        if words.is_empty() {
            let opinion = self.st().opinion(&self.player, them);
            format!(
                "Relations with {who} stand at {}.",
                crate::strategy::views::signed(i64::from(opinion))
            )
        } else {
            format!("{} is {}.", opened(&who), joined(&words))
        }
    }
    /// What stands between two governments, with its date: the root of a new quarrel.
    pub(in crate::strategy) fn grievance(
        &self,
        content: &Content,
        them: &CountryId,
    ) -> Option<String> {
        let me = &self.player;
        let who = name(content, them);
        let (state, s) = (self.st(), self.sc());
        if let Some(w) = state.wars.iter().find(|w| w.opposes(me, them)) {
            return Some(format!(
                "You have been at war with {who} since {}.",
                spelled(w.started)
            ));
        }
        if let Some(c) = state.trade.case(me, them) {
            return Some(format!(
                "{who} has been angry about your sanctions since {}.",
                spelled(c.since)
            ));
        }
        if let Some(c) = state.trade.case(them, me) {
            return Some(format!(
                "{who} has held sanctions against you since {}: {}.",
                spelled(c.since),
                c.reason.label().to_lowercase()
            ));
        }
        let today = self.day.units();
        let fresh = |d: CampaignDay| d.units() + GRUDGE_DAYS > today;
        if let Some(i) = s
            .incidents
            .iter()
            .filter(|i| i.left < 0 && fresh(i.day))
            .filter(|i| &i.actor == me && &i.target == them || &i.actor == them && &i.target == me)
            .max_by_key(|i| (-i.left, i.day))
        {
            return Some(format!(
                "The quarrel with {who} goes back to {}: “{}”.",
                spelled(i.day),
                i.text
            ));
        }
        if let Some(d) = s
            .esteem(me, them)
            .rival_since
            .or(s.esteem(them, me).rival_since)
        {
            return Some(format!("{who} has been your rival since {}.", spelled(d)));
        }
        // A friend's war is held against those who stand beside the friend.
        let friends = state.partners(me, Pact::Alliance);
        if let Some((w, friend)) = state
            .wars
            .iter()
            .find_map(|w| Some((w, friends.iter().find(|f| w.opposes(f, them))?)))
        {
            return Some(format!(
                "{who} has been at war with your ally {} since {}.",
                name(content, friend),
                spelled(w.started)
            ));
        }
        if let Some((place, _)) = self.hottest_dispute(me, them) {
            return Some(format!(
                "You and {who} stand on opposite sides of the dispute over {}.",
                disputed(place)
            ));
        }
        let opinion = state.opinion(me, them);
        (opinion <= -15).then(|| {
            format!(
                "Relations with {who} have been cold since before you took office, and stand at {}.",
                crate::strategy::views::signed(i64::from(opinion))
            )
        })
    }
    /// The cause of a matter around an embassy. Without one the matter does not arise.
    pub(super) fn trouble_cause(
        &self,
        content: &Content,
        kind: TroubleKind,
        owner: &CountryId,
        host: &CountryId,
    ) -> Option<String> {
        use TroubleKind as K;
        let me = &self.player;
        let them = if owner == me { host } else { owner };
        let who = name(content, them);
        let quarrel = || self.grievance(content, them);
        let standing = || self.standing(content, them);
        match kind {
            K::Spies => {
                let since = self.network(owner, host)?.since;
                Some(if owner == me {
                    format!(
                        "Your service has worked in {who} since {}, and their police had been watching the embassy.",
                        spelled(since)
                    )
                } else {
                    quarrel().unwrap_or_else(standing)
                })
            }
            K::Asylum => {
                let rule = self.governing_regime(content, host).ok()?;
                let since = spelled(self.polity_of(host).office_since);
                (!rule.competitive()).then(|| {
                    if host == me {
                        format!("Critics have had no legal way to oppose you since your government took over on {since}.")
                    } else {
                        format!("{who} has no free elections, and its leaders have silenced critics since they took over on {since}.")
                    }
                })
            }
            K::Crowd | K::Microphones | K::QuietWord => quarrel(),
            K::Prisoner => Some(quarrel().unwrap_or_else(|| {
                format!("The court ruled on {}. {}", spelled(self.day), standing())
            })),
            K::Accident => Some(format!(
                "It happened on {}, and nobody has had an answer yet. {}",
                spelled(CampaignDay::new(self.day.units().saturating_sub(3))),
                quarrel().unwrap_or_else(standing)
            )),
        }
    }
    /// Why somebody has now come to the gate, for the card of an embassy matter.
    pub fn why_trouble(&self, content: &Content, t: &Trouble) -> String {
        // The reasons of the first day are old once a matter comes back.
        if let Some(matter) = &t.matter {
            let them = t.other(&self.player);
            return with_articles(&format!(
                "Neither government has let go of this since {}. {}",
                spelled(matter.began()),
                self.standing(content, them)
            ));
        }
        with_articles(&t.cause.clone().unwrap_or_else(|| {
            self.trouble_cause(content, t.kind, &t.owner, &t.host)
                .unwrap_or_else(|| self.standing(content, t.other(&self.player)))
        }))
    }
    /// What makes one side need an article, in figures of today.
    pub(super) fn need(
        &self,
        content: &Content,
        giver: &CountryId,
        taker: &CountryId,
        article: &TreatyArticle,
    ) -> Option<String> {
        use TreatyArticle as A;
        let own = taker == &self.player;
        let who = if own {
            "Your country".to_string()
        } else {
            name(content, taker)
        };
        let at_war = || {
            let w = self.st().wars_of(taker).next()?;
            let foe = if w.side(taker) == Some(true) {
                &w.defender
            } else {
                &w.attacker
            };
            Some(format!(
                "{who} has been at war with {} since {}.",
                name(content, foe),
                spelled(w.started)
            ))
        };
        match article {
            A::ArmsSales => at_war().or_else(|| {
                let n = self.national_industry(taker)?;
                let k = Good::Arms.index();
                let part = n.made[k] * 100 / n.need[k].max(1);
                Some(if part < 100 {
                    format!("{who} makes only {part}% of the arms that its forces need.")
                } else {
                    format!("{who} is caught up in a hot dispute and wants better weapons.")
                })
            }),
            A::EnergySupply => Some(format!("{who} buys more fuel abroad than it sells.")),
            A::BasingRights | A::MilitaryTransit => at_war(),
            A::DebtRelief | A::Cash { .. } => self
                .debt_trouble(content, taker)
                .map(|t| format!("{who} is short of money. {t}"))
                .or_else(|| {
                    let p = self.public_finance(taker)?;
                    (p.rating <= 10).then(|| {
                        format!(
                            "{who} pays dearly for credit: its rating is {}.",
                            credit_letters(p.rating)
                        )
                    })
                }),
            A::Trade(TradeArticle::SupplyContract { good, .. }) => {
                let n = self.national_industry(taker)?;
                let k = good.index();
                let part = n.made[k] * 100 / n.need[k].max(1);
                let what = good.label().to_lowercase();
                (part < 80).then(|| format!("{who} makes only {part}% of the {what} that it uses."))
            }
            // Whoever is let into the market wants the customers.
            A::TradeAccess
            | A::Trade(
                TradeArticle::TariffCut { .. }
                | TradeArticle::ImportQuota { .. }
                | TradeArticle::MostFavoured
                | TradeArticle::FreeTrade,
            ) => {
                let times = self.gdp(content, giver) / self.gdp(content, taker).max(1);
                (times >= 2).then(|| {
                    format!(
                        "{} {} the size of {}.",
                        if own {
                            format!("{} is an economy", name(content, giver))
                        } else {
                            format!("{who} wants customers, and your economy is")
                        },
                        if times == 2 {
                            "twice".into()
                        } else {
                            format!("{times} times")
                        },
                        if own { "yours" } else { "its own" }
                    )
                })
            }
            A::TechnologySharing | A::JointResearch => {
                let known = |c| {
                    self.national_industry(c)
                        .map_or(0, |n| n.research.known().count())
                };
                let (mine, theirs) = (known(taker), known(giver));
                (theirs >= mine + 3).then(|| {
                    format!(
                        "{who} has mastered {mine} technologies, and {} {theirs}.",
                        if giver == &self.player {
                            "you".into()
                        } else {
                            name(content, giver)
                        }
                    )
                })
            }
            A::NonInterference { state } => Some(format!(
                "{who} works for its own influence in {} and meets {} there.",
                target_name(content, state),
                if giver == &self.player {
                    "your diplomats".into()
                } else {
                    name(content, giver)
                }
            )),
            _ => None,
        }
    }
    /// The reason behind a letter from another government: a need, a cause and a tie.
    pub fn why_offer(&self, content: &Content, o: &StatecraftOffer) -> String {
        let me = &self.player;
        let who = name(content, &o.from);
        let standing = self.standing(content, &o.from);
        let text = match &o.kind {
            StatecraftOfferKind::Treaty(d) => {
                let theirs = d.want.iter().map(|a| (me, &o.from, a));
                let yours = d.give.iter().map(|a| (&o.from, me, a));
                let mut needs: Vec<String> = vec![];
                for n in theirs
                    .chain(yours)
                    .filter_map(|(g, t, a)| self.need(content, g, t, a))
                {
                    if !needs.contains(&n) && needs.len() < 2 {
                        needs.push(n);
                    }
                }
                needs.push(standing);
                needs.join(" ")
            }
            // An answer to the player's own draft: what it changes, and the need behind it.
            StatecraftOfferKind::Counter { draft, yours, .. } => {
                self.counter_words(content, &o.from, yours, draft)
            }
            StatecraftOfferKind::JoinOrg { org } => {
                let Some(o) = self.sc().orgs.get(*org) else {
                    return with_articles(&standing);
                };
                let mut close: Vec<(i32, String)> = o
                    .members
                    .iter()
                    .map(|m| CountryId(m.code.clone()))
                    .map(|c| (self.closeness(content, me, &c), name(content, &c)))
                    .filter(|(v, _)| *v >= HEARD_AT)
                    .collect();
                close.sort_by(|a, b| b.cmp(a));
                let names: Vec<String> = close.into_iter().take(3).map(|(_, n)| n).collect();
                format!(
                    "The {} was founded in {} and has {} members{}. {standing}",
                    o.name,
                    o.year,
                    o.members.len(),
                    if names.is_empty() {
                        String::new()
                    } else {
                        format!(", among them {}", joined(&names))
                    }
                )
            }
            StatecraftOfferKind::Embassy(kind) => {
                let last = self
                    .grievance(content, &o.from)
                    .map_or_else(String::new, |g| format!(" {g}"));
                let aim = match kind {
                    EmbassyOffer::Visit => format!(
                        "{who} wants a meeting at the top.{}",
                        self.shared_matter(me, &o.from)
                            .map_or(String::new(), |m| format!(" {m}"))
                    ),
                    EmbassyOffer::Raise(_) => format!(
                        "{who} thinks that relations have outgrown their present level: {}.",
                        self.ties(me, &o.from).label().to_lowercase()
                    ),
                };
                format!("{aim} {standing}{last}")
            }
            StatecraftOfferKind::Ally(_) => {
                let threat = self
                    .st()
                    .wars_of(&o.from)
                    .next()
                    .map(|w| {
                        format!(
                            "{who} has been fighting the {} since {}. ",
                            war_title(content, w),
                            spelled(w.started)
                        )
                    })
                    .unwrap_or_default();
                format!("{threat}{standing}")
            }
            StatecraftOfferKind::Trade(appeal) => {
                let target = match appeal {
                    TradeAppeal::JoinSanctions { target }
                    | TradeAppeal::JoinEmbargo { target, .. } => target,
                };
                let case = self.st().trade.case(&o.from, target).map(|c| {
                    format!(
                        "{who} has held sanctions against {} since {}: {}. ",
                        name(content, target),
                        spelled(c.since),
                        c.reason.label().to_lowercase()
                    )
                });
                format!("{}{standing}", case.unwrap_or_default())
            }
        };
        with_articles(&text)
    }
    /// The reason behind an offered pact, a call to arms or terms of peace.
    pub fn why_proposal(&self, content: &Content, p: &Proposal) -> String {
        let me = &self.player;
        let who = name(content, &p.from);
        let standing = self.standing(content, &p.from);
        let state = self.st();
        let text = match &p.kind {
            ProposalKind::Pact(Pact::Trade) => {
                let need = self
                    .need(content, me, &p.from, &TreatyArticle::TradeAccess)
                    .or_else(|| self.need(content, &p.from, me, &TreatyArticle::TradeAccess));
                format!("{} {standing}", need.unwrap_or_default())
            }
            ProposalKind::Pact(Pact::Nonaggression) => {
                let cause = self.hottest_dispute(me, &p.from).map_or_else(
                    || "Neither side has yet promised the other not to use force.".into(),
                    |(place, heat)| {
                        format!("The dispute over {} has reached a heat of {heat}, and {who} does not want it to end in war.", disputed(place))
                    },
                );
                format!("{cause} {standing}")
            }
            ProposalKind::Pact(_) => {
                let hostile = |a: &CountryId, c: &CountryId| state.opinion(a, c) <= -40;
                let shared: Vec<String> = state
                    .nations
                    .keys()
                    .filter(|c| *c != me && **c != p.from && hostile(me, c) && hostile(&p.from, c))
                    .take(2)
                    .map(|c| name(content, c))
                    .collect();
                let cause = if shared.is_empty() {
                    String::new()
                } else {
                    format!("You are both on bad terms with {}. ", joined(&shared))
                };
                format!("{cause}{standing}")
            }
            ProposalKind::CallToArms { war } => state.war(*war).map_or(standing, |w| {
                format!(
                    "{} attacked {} on {}. {}",
                    name(content, &w.attacker),
                    name(content, &w.defender),
                    spelled(w.started),
                    self.standing(content, &p.from)
                )
            }),
            ProposalKind::Peace { war, .. } => state.war(*war).map_or(standing, |w| {
                format!(
                    "The war has lasted since {}, and its balance stands at {} for you.",
                    spelled(w.started),
                    crate::strategy::views::signed(i64::from(w.score_for(me)))
                )
            }),
        };
        with_articles(text.trim())
    }
    /// Why a government asks for a loan.
    pub fn why_loan(&self, content: &Content, r: &LoanRequest) -> String {
        let need = self
            .need(content, &self.player, &r.from, &TreatyArticle::DebtRelief)
            .unwrap_or_else(|| {
                format!(
                    "{} cannot cover its bills from its own treasury this month.",
                    name(content, &r.from)
                )
            });
        with_articles(&format!("{need} {}", self.standing(content, &r.from)))
    }
    /// What lies behind a matter of the secret service.
    pub fn why_dilemma(&self, content: &Content, d: &Dilemma) -> String {
        let me = &self.player;
        let text = match &d.kind {
            DilemmaKind::Complication { target, .. } => {
                let run = self
                    .sc()
                    .operations
                    .iter()
                    .find(|o| &o.owner == me && &o.target == target);
                let who = name(content, target);
                run.map_or_else(
                    || self.standing(content, target),
                    |o| {
                        format!(
                            "You ordered this operation in {who} on {}. It is ready on {}.",
                            spelled(o.started),
                            spelled(o.ready)
                        )
                    },
                )
            }
            DilemmaKind::Suspect { .. } => {
                "Secrets have been reaching another government, and only a few people had read them all.".into()
            }
            DilemmaKind::Scandal | DilemmaKind::ProudChief => {
                self.service(me).map_or_else(String::new, |s| {
                    if d.kind == DilemmaKind::Scandal {
                        format!(
                            "The service has collected abuses under {}: an inquiry would find {} points of 100.",
                            s.chief.name, s.abuse
                        )
                    } else {
                        format!(
                            "{} has led the service since {}, and its loyalty to you has fallen to {} of 100.",
                            s.chief.name,
                            spelled(s.chief.since),
                            s.chief.loyalty
                        )
                    }
                })
            }
            DilemmaKind::WalkIn { target, .. } => self
                .grievance(content, target)
                .unwrap_or_else(|| self.standing(content, target)),
        };
        with_articles(&text)
    }

    /// What stands between the player and a government that shoots or sues for peace.
    pub fn why_quarrel(&self, content: &Content, them: &CountryId) -> String {
        with_articles(
            &self
                .grievance(content, them)
                .unwrap_or_else(|| self.standing(content, them)),
        )
    }
    /// Why the international lender is at the door.
    pub fn why_rescue(&self, content: &Content) -> String {
        let me = &self.player;
        self.debt_trouble(content, me).unwrap_or_else(|| {
            let grade = self.public_finance(me).map_or(0, |p| p.rating);
            format!(
                "Your country can hardly borrow any more: its rating is {}.",
                credit_letters(grade)
            )
        })
    }

    // ---- What can wait ----------------------------------------------------------------

    /// A single article that changes little for either side.
    fn light_article(article: &TreatyArticle) -> bool {
        use TreatyArticle as A;
        matches!(
            article,
            A::TradeAccess
                | A::Investment
                | A::EnergySupply
                | A::JointResearch
                | A::Extradition
                | A::Favour
                | A::CouncilSupport
                | A::Cash { size: 1 }
                | A::Trade(_)
        )
    }
    /// Whether a letter goes to the tray. It keeps its date and never stops the clock.
    pub fn offer_can_wait(&self, content: &Content, o: &StatecraftOffer) -> bool {
        match &o.kind {
            StatecraftOfferKind::Treaty(d) => {
                d.give.iter().chain(&d.want).all(Self::light_article)
                    && !self.large_partner(content, &o.from)
            }
            StatecraftOfferKind::Embassy(_) | StatecraftOfferKind::Ally(AllyRequest::Costs) => true,
            _ => false,
        }
    }
    fn large_partner(&self, content: &Content, them: &CountryId) -> bool {
        self.gdp(content, them) * 4 >= self.gdp(content, &self.player)
    }
    /// Pacts with small partners wait; war, peace, alliances and hot borders do not.
    pub fn proposal_can_wait(&self, content: &Content, p: &Proposal) -> bool {
        match &p.kind {
            ProposalKind::Pact(Pact::Trade) => !self.large_partner(content, &p.from),
            ProposalKind::Pact(Pact::Nonaggression) => {
                self.hottest_dispute(&self.player, &p.from).is_none()
            }
            _ => false,
        }
    }
    /// Everyday matters around an embassy wait; arrests, asylum and secrets do not.
    pub fn trouble_can_wait(&self, content: &Content, t: &Trouble) -> bool {
        // What has come back can become a crisis, and is no small matter any more.
        t.matter.is_none()
            && matches!(
                t.kind,
                TroubleKind::Accident | TroubleKind::Crowd | TroubleKind::Microphones
            )
            && !(t.kind == TroubleKind::Crowd && self.large_partner(content, t.other(&self.player)))
    }
    pub fn loan_can_wait(&self, content: &Content, r: &LoanRequest) -> bool {
        r.amount.0 * 500 < self.gdp(content, &self.player)
    }
    /// The most pressing matter abroad in which both governments have a stake without
    /// being on opposite sides.
    fn shared_matter(&self, a: &CountryId, b: &CountryId) -> Option<String> {
        let hot = (self.sc().flashpoints.iter())
            .filter(|f| !f.is_settled() && f.heat >= SHARED_HEAT)
            .filter(|f| {
                let stake = |c: &CountryId| f.id.info().stake(c);
                match (stake(a), stake(b)) {
                    (Some(x), Some(y)) => x.side.is_none() || y.side.is_none() || x.side == y.side,
                    _ => false,
                }
            })
            .max_by_key(|f| (f.heat, f.id.info().name));
        if let Some(f) = hot {
            return Some(format!(
                "Both of you have a stake in the dispute over {}, which has reached a heat of {}.",
                f.id.info().place(),
                f.heat
            ));
        }
        (self.st().tension >= SHARED_HEAT)
            .then(|| format!("World tension stands at {} of 100.", self.st().tension))
    }
    /// Whether a close friend asks for a meeting this month. The closer it is, the likelier,
    /// and only one friend a season does.
    pub(super) fn wants_to_talk(&self, content: &Content, from: &CountryId) -> bool {
        let me = &self.player;
        if from == me || !self.room_for_letters(content) {
            return false;
        }
        let tie = self.closeness(content, me, from).min(150);
        if tie < FRIEND_AT {
            return false;
        }
        // Leaders of large economies call more often.
        let (gdp, own) = (self.gdp(content, from), self.gdp(content, me));
        let weight = match gdp {
            v if v >= own * 2 => 250,
            v if v * 2 >= own => 700,
            v if v * 20 >= own => 1500,
            _ => 6000,
        };
        let recent = CampaignDay::new(self.day.units() + VISIT_AGAIN - CALL_REST);
        self.ai_chance(from, "call", tie * tie / weight)
            && self.st().opinion(me, from) >= 0
            && !(self.em().links.iter())
                .any(|l| (&l.a == me || &l.b == me) && l.next_visit.is_some_and(|d| d > recent))
            && self.shared_matter(me, from).is_some()
            && self.visit_answer(content, from, me).accepted()
    }
    /// Nobody promises peace to a country that no border and no dispute sets against it.
    pub(in crate::strategy) fn worth_a_pact(
        &self,
        content: &Content,
        from: &CountryId,
        pact: Pact,
    ) -> bool {
        pact != Pact::Nonaggression
            || self.neighbours(content, &self.player, from)
            || self.hottest_dispute(&self.player, from).is_some()
    }
    /// Whether a government would write to the player about this article at all.
    pub(in crate::strategy) fn worth_a_letter(
        &self,
        content: &Content,
        from: &CountryId,
        draft: &TreatyDraft,
    ) -> bool {
        let known = |c: &CountryId| {
            self.national_industry(c)
                .map_or(0, |n| n.research.known().count())
        };
        let research = draft.give.contains(&TreatyArticle::JointResearch)
            || draft.give.contains(&TreatyArticle::TechnologySharing);
        // Without a need on either side there is nothing to write about.
        let theirs = draft.want.iter().map(|a| (&self.player, from, a));
        let yours = draft.give.iter().map(|a| (from, &self.player, a));
        let mut all = theirs.chain(yours);
        if !all.any(|(g, t, a)| self.need(content, g, t, a).is_some()) {
            return false;
        }
        // Joint laboratories need two sides with something to show.
        !research
            || known(from) * 10 >= known(&self.player) * 7 && {
                let size = |c: &CountryId| self.gdp(content, c);
                size(from) * 50 >= size(&self.player)
            }
    }
}
/// "Kosovo war" and the like, without the article.
fn war_title(content: &Content, w: &War) -> String {
    format!(
        "war between {} and {}",
        name(content, &w.attacker),
        name(content, &w.defender)
    )
}
