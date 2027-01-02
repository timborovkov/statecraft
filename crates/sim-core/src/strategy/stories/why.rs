//! Why a decision is on the desk now: who is angry, about what, and since when.
//!
//! Apart from the causes in [`since`], every sentence is read from the simulated world. The
//! first card of a story says who is angry and since when; then come the facts behind it as
//! they stand today and the people who feel it most. The policy it grew out of and the answers
//! so far are told by the card itself. An occasional event needs a real cause to happen at
//! all.
use super::super::views::{name, signed};
use super::*;

/// Occasions that are pleasant or curious, and never worth stopping the clock for.
const LIGHT: [&str; 7] = [
    "concert",
    "whales",
    "laureate",
    "space",
    "bridge",
    "athens",
    "bumper_harvest",
];
/// Mood below which a group is angry enough to act.
const ANGRY: i32 = 45;
/// Fighting this many kilometres away sends people to the border.
const FLIGHT_KM: i64 = 3000;

/// An occasion's cause, and how strongly it belongs to this government.
pub(super) struct Cause {
    pub weight: i32,
    pub words: String,
}
const fn cause(weight: i32, words: String) -> Option<Cause> {
    Some(Cause { weight, words })
}
impl World {
    /// Names the unhappiest of these groups, its mood, what weighs on it, and since when.
    fn anger_words(&self, id: &CountryId, kinds: &[GroupKind], below: i32) -> Option<String> {
        let p = self.polity_of(id);
        let kind = *kinds
            .iter()
            .min_by_key(|k| (p.group(**k).mood, **k as usize))?;
        let mood = p.group(kind).mood;
        if mood >= below {
            return None;
        }
        let mut worst: Vec<(String, i32)> = (self.group_reasons(id, kind).into_iter())
            .filter(|(text, v)| *v < 0 && text != "Rising expectations")
            .collect();
        worst.sort_by_key(|(_, v)| *v);
        let about: Vec<String> = (worst.iter().take(2))
            .map(|(text, _)| {
                let law = p.rollouts.values().find(|r| r.law.label() == text);
                let since = match law {
                    Some(r) => Some(r.since),
                    // They have been outside since this government took office.
                    None if text == "Shut out of government" => Some(p.office_since),
                    None => None,
                };
                let since = since.map_or(String::new(), |d| format!(" (since {})", spelled(d)));
                format!("“{text}”{since}")
            })
            .collect();
        let about = match about.as_slice() {
            [] => "no single measure stands out".into(),
            list => list.join(" and "),
        };
        Some(format!(
            "The angriest people are {}: their mood is {mood} of 100, and what weighs most is {about}.",
            followers(kind)
        ))
    }
    /// A fact of a story in words, where it says something about today.
    fn fact_words(&self, content: &Content, id: &CountryId, fact: If) -> Option<String> {
        if !self.story_fact(content, id, fact) {
            return None;
        }
        let gauge = |g| self.story_gauge(content, id, g);
        let standing = |code: &str| Some(self.relation_words(content, id, &CountryId(code.into())));
        let plain = |text: String| Some(text);
        match fact {
            If::Did(mark) => {
                let day = self.ledger(id)?.marks.get(mark)?;
                plain(format!(
                    "It goes back to a decision that you took on {}.",
                    spelled(*day)
                ))
            }
            If::Over(g, _) | If::Under(g, _) => {
                let v = gauge(g);
                match g {
                    Gauge::Approval => plain(format!("Your approval stands at {v}%.")),
                    Gauge::Legitimacy => plain(format!(
                        "People grant your government {v} of 100 points of legitimacy."
                    )),
                    Gauge::Unrest => plain(format!("Unrest in the country stands at {v} of 100.")),
                    Gauge::Debt => plain(format!("The public debt is {v}% of a year's output.")),
                    Gauge::Administration => {
                        plain(format!("The administration works at {v} of 100."))
                    }
                    Gauge::Prestige => plain(format!("Your standing abroad is {v} of 100.")),
                    Gauge::Energy => plain(format!("The power supply covers {v}% of the need.")),
                    Gauge::Food => plain(format!("The food supply covers {v}% of the need.")),
                    Gauge::Tension => plain(self.tension_words(content)),
                    Gauge::Office => plain(format!(
                        "Your government has been in office since {}.",
                        spelled(self.polity_of(id).office_since)
                    )),
                    Gauge::Science => {
                        plain(format!("Your researchers have mastered {v} technologies."))
                    }
                    Gauge::Towns => plain(format!("{v}% of the people live in towns.")),
                    _ => None,
                }
            }
            If::Likes(code, _) | If::Dislikes(code, _) => standing(code),
            If::Hot(at, _) => plain(format!(
                "The dispute over {} has reached a heat of {}.",
                at.info().place(),
                self.st().statecraft.flashpoint(at)?.heat
            )),
            If::Dear(g, _) | If::Cheap(g, _) => plain(format!(
                "{} now costs {}% of its price at the start.",
                g.label(),
                self.st().industry.prices[g.index()] / 100
            )),
            If::Makes(g, at) if at >= 3 => {
                plain(format!("{} is one of your large industries.", g.label()))
            }
            If::Makes(g, _) => plain(format!(
                "Your country produces {}.",
                g.label().to_lowercase()
            )),
            If::Sanctioned => {
                let c = (self.st().trade.sanctions.iter()).find(|c| &c.target == id)?;
                plain(format!(
                    "{} has held sanctions against you since {}.",
                    name(content, &c.by),
                    spelled(c.since)
                ))
            }
            If::Lives(law) => {
                let since = (self.polity_of(id).rollouts.values()).find(|r| r.law == law)?;
                plain(format!(
                    "“{}” has been the law since {}.",
                    law.label(),
                    spelled(since.since)
                ))
            }
            If::Opening => plain("The country is preparing for free elections.".into()),
            If::Closing => plain("The country is preparing to end free elections.".into()),
            If::NoVote => plain("People expect a parliament and have none.".into()),
            If::Either(list) => {
                // Every one that holds is a part of the reason.
                let all: Vec<String> = (list.iter())
                    .filter_map(|f| self.fact_words(content, id, *f))
                    .collect();
                (!all.is_empty()).then(|| all.join(" "))
            }
            If::Happy(kind, _) => plain(format!(
                "The mood of {} is {} of 100.",
                followers(kind),
                self.polity_of(id).group(kind).mood
            )),
            _ => None,
        }
    }
    fn relation_words(&self, content: &Content, id: &CountryId, them: &CountryId) -> String {
        let opinion = self.st().opinion(id, them);
        let plain = format!(
            "Relations with {} stand at {}.",
            name(content, them),
            signed(i64::from(opinion))
        );
        let quarrel = (opinion < 0 && id == &self.player)
            .then(|| self.grievance(content, them))
            .flatten();
        match quarrel {
            Some(why) => format!("{plain} {why}"),
            None => plain,
        }
    }
    /// How tense the world is, and which war or quarrel is behind it, since when.
    pub(super) fn tension_words(&self, content: &Content) -> String {
        let state = self.st();
        let who = |c: &CountryId| name(content, c);
        let war = (state.wars.iter())
            .max_by_key(|w| (w.started, w.id))
            .map(|w| {
                format!(
                    "{} and {} have been at war since {}.",
                    who(&w.attacker),
                    who(&w.defender),
                    spelled(w.started)
                )
            });
        let quarrel = || {
            let list = state.statecraft.incidents.iter().filter(|i| i.left < 0);
            list.min_by_key(|i| (i.left, std::cmp::Reverse(i.day)))
                .map(|i| {
                    format!(
                        "The worst quarrel, between {} and {}, goes back to {}: “{}”.",
                        who(&i.actor),
                        who(&i.target),
                        spelled(i.day),
                        i.text
                    )
                })
        };
        let dispute = || {
            let open = (state.statecraft.flashpoints.iter()).filter(|f| !f.is_settled());
            open.max_by_key(|f| (f.heat, std::cmp::Reverse(f.id)))
                .map(|f| {
                    format!(
                        "The hottest dispute is over {}, at {} of 100.",
                        f.id.info().place(),
                        f.heat
                    )
                })
        };
        let level = format!("World tension stands at {} of 100.", state.tension);
        match war.or_else(quarrel).or_else(dispute) {
            Some(why) => format!("{level} {why}"),
            None => level,
        }
    }
    /// The people a card's answers touch, and how they feel today. What else they hold
    /// against the government is not the reason for this card, so it is left out.
    fn touched(&self, id: &CountryId, step: &Step) -> Option<String> {
        let mut kinds: Vec<GroupKind> = vec![];
        for c in step.choices {
            let odds = c.gamble.iter().flat_map(|g| g.good.iter().chain(g.bad));
            for f in c.sure.iter().chain(odds) {
                if let Fx::Mood(k, _) = f
                    && !kinds.contains(k)
                {
                    kinds.push(*k);
                }
            }
        }
        let mood = |k: &GroupKind| self.polity_of(id).group(*k).mood;
        kinds.sort_by_key(|k| (mood(k), *k as usize));
        let parts: Vec<String> = (kinds.iter().take(2))
            .map(|k| format!("{} (mood {} of 100)", followers(*k), mood(k)))
            .collect();
        (!parts.is_empty()).then(|| format!("Your answer touches {}.", parts.join(" and ")))
    }
    pub(super) fn why_chapter(
        &self,
        content: &Content,
        id: &CountryId,
        chain: &Chain,
        step: &Step,
    ) -> String {
        let run = (self.ledger(id)).and_then(|l| l.runs.iter().find(|r| r.chain == chain.id));
        let mut said: Vec<String> = vec![];
        if let Some(r) = run.filter(|r| r.chapter > 0 && r.told.is_empty()) {
            said.push(format!(
                "The matter has been open since {}.",
                spelled(r.since)
            ));
        } else if openings::opens_the_campaign(chain.id) && run.is_none_or(|r| r.chapter == 0) {
            // No event set this off: the country begins with it.
            let since = run.map_or(self.day, |r| r.since);
            return format!(
                "{} This has been on your desk since {}.",
                openings::first_line(id).unwrap_or_default(),
                spelled(since)
            );
        } else {
            if run.is_none_or(|r| r.chapter == 0) {
                said.extend(since::since(chain.id).map(String::from));
            }
            // The card lists the cause and the answers so far by itself, in `so_far`. A
            // figure given there as the cause is not news on the first card.
            let cause = run
                .filter(|r| r.chapter == 0)
                .and_then(|r| r.cause.as_ref());
            let shown = cause.and_then(|x| x.level.map(|_| chain.shown));
            let told = |f: &&If| matches!(f, If::Over(g, _) | If::Under(g, _) if Some(*g) == shown);
            let facts = chain.cause.iter().chain(chain.drive.iter().map(|(f, _)| f));
            let facts = facts.filter(|f| !told(f));
            for words in facts.filter_map(|f| self.fact_words(content, id, *f)) {
                if said.len() < 2 && !said.contains(&words) {
                    said.push(words);
                }
            }
        }
        if said.len() < 2 {
            said.extend(self.touched(id, step));
        }
        if !said.iter().any(|w| w.contains(char::is_numeric)) {
            // A story without parties at home concerns the governments its answers touch. A
            // fact without a figure, such as what a country produces, is thin on its own.
            let powers = step
                .choices
                .iter()
                .flat_map(|c| c.sure)
                .filter_map(|f| match f {
                    Fx::With(code, _) if *code != "all" && *code != id.0 => Some(*code),
                    _ => None,
                });
            let standing = powers
                .map(|code| CountryId(code.into()))
                .find(|c| self.countries.contains_key(c));
            said.push(standing.map_or_else(
                || {
                    let approval = self.countries[id].approval;
                    // The box above may already count from the day it took office.
                    let dated = run.and_then(|r| r.cause.as_ref());
                    if dated.is_some_and(|x| x.focus.is_empty() && x.level.is_none()) {
                        return format!("{approval}% of the people approve of your government.");
                    }
                    format!(
                        "Your government has been in office since {}, and {approval}% of the people approve of it.",
                        spelled(self.polity_of(id).office_since)
                    )
                },
                |c| self.relation_words(content, id, &c),
            ));
        }
        said.join(" ")
    }
    /// Another government the player is close to, or at odds with, for an occasion that
    /// needs one. The strongest tie wins; ties are broken by the code.
    fn party(
        &self,
        content: &Content,
        fits: impl Fn(&CountryId) -> bool,
    ) -> Option<(i32, CountryId)> {
        let me = &self.player;
        (self.countries.keys())
            .filter(|c| *c != me && fits(c))
            .map(|c| (self.closeness(content, me, c), c.clone()))
            .max_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1)))
    }
    fn quarrel_with(
        &self,
        content: &Content,
        fits: impl Fn(&CountryId) -> bool,
    ) -> Option<(CountryId, String)> {
        let me = &self.player;
        let sour = |c: &CountryId| self.st().opinion(me, c) <= -10 && fits(c);
        let (_, them) = self.party(content, sour)?;
        let words = self.grievance(content, &them)?;
        Some((them, words))
    }
    /// The nearest war or rebellion people would run from towards the player's border.
    fn flight(&self, content: &Content) -> Option<String> {
        let me = &self.player;
        let at = |c: &str| {
            let seat = seat_province(&CountryId(c.into()));
            province_profile(seat?).map(|p| p.at)
        };
        let home = at(&me.0)?;
        let far = |c: &str| at(c).map(|p| province_distance(home, p).isqrt() * 111 / 10);
        let mut found: Vec<(i64, String)> = vec![];
        for w in &self.st().wars {
            if w.side(me).is_some() {
                continue;
            }
            let near = [&w.attacker, &w.defender]
                .into_iter()
                .filter_map(|c| far(&c.0))
                .min();
            if let Some(km) = near {
                found.push((
                    km,
                    format!(
                        "Most of them come from the war between {} and {}, which began on {}.",
                        name(content, &w.attacker),
                        name(content, &w.defender),
                        spelled(w.started)
                    ),
                ));
            }
        }
        for r in self
            .st()
            .rebels
            .risings
            .iter()
            .filter(|r| r.stage >= RebelStage::Rebellion)
        {
            if r.country != me.0
                && let Some(km) = far(&r.country)
            {
                found.push((
                    km,
                    format!(
                        "Most of them come from {}, where a rebellion has been going on since {}.",
                        super::super::views::target_name(content, &r.country),
                        spelled(r.began)
                    ),
                ));
            }
        }
        found.retain(|(km, _)| *km <= FLIGHT_KM);
        found.into_iter().min().map(|(_, words)| words)
    }
    /// What is behind an occasional event in the player's country today. Without a cause it
    /// does not happen, and a cause close to the government makes it likelier.
    pub(super) fn occasion_cause(&self, content: &Content, event: &str) -> Option<Cause> {
        use GroupKind as K;
        let me = self.player.clone();
        let c = &self.countries[&me];
        let level = |g: Good| {
            self.national_industry(&me)
                .map_or(0, |n| n.levels[g.index()])
        };
        let office = || spelled(self.polity_of(&me).office_since);
        match event {
            "strike_wave" => cause(4, self.anger_words(&me, &[K::Labour], ANGRY)?),
            "youth_wave" => cause(
                4,
                self.anger_words(&me, &[K::Civic, K::Professionals], ANGRY)?,
            ),
            "general_speaks" => cause(4, self.anger_words(&me, &[K::Security], ANGRY + 5)?),
            "scandal" if c.administration < 85 => cause(
                2,
                format!(
                    "Auditors work with an administration that stands at {} of 100, and nobody has checked the ministers' accounts since you took office on {}.",
                    c.administration,
                    office()
                ),
            ),
            "defector" => {
                let (them, why) = self.quarrel_with(content, |_| true)?;
                cause(4, format!("The defector comes from {}. {why}", name(content, &them)))
            }
            "border_incident" => {
                let rules = content.strategy.as_ref()?;
                let (them, why) = self.quarrel_with(content, |c| rules.adjacent(&me, c))?;
                cause(
                    5,
                    format!("The men on the other side came from {}. {why}", name(content, &them)),
                )
            }
            "refugees" => cause(4, self.flight(content)?),
            "bumper_harvest" => cause(
                1,
                format!("Farms already cover {}% of what the country eats.", c.food_capacity),
            ),
            "blackout" => cause(
                3,
                format!(
                    "The power supply covers only {}% of the need, and there is no reserve.",
                    c.energy_capacity
                ),
            ),
            "laureate" | "space" => cause(
                1,
                format!(
                    "Your researchers have mastered {} technologies.",
                    self.story_gauge(content, &me, Gauge::Science)
                ),
            ),
            "arms_fair" if level(Good::Arms) >= 2 => cause(
                3,
                format!(
                    "Your own arms makers want buyers: the industry stands at level {}.",
                    level(Good::Arms)
                ),
            ),
            "think_tank" => {
                let (them, why) = self.quarrel_with(content, |_| true)?;
                cause(
                    3,
                    format!("The report is mainly about {}. {why}", name(content, &them)),
                )
            }
            "concert" => cause(
                1,
                format!("Your approval stands at {}%, and your staff would like you to be seen.", c.approval),
            ),
            "bridge" => cause(
                1,
                format!("The contract was signed before you took office on {}.", office()),
            ),
            "oil_shock" => cause(
                3,
                format!(
                    "Oil costs {}% of its price at the start. {}",
                    self.st().industry.prices[Good::Oil.index()] / 100,
                    self.tension_words(content)
                ),
            ),
            "royal_visit" => {
                let warm = |c: &CountryId| self.st().opinion(&me, c) >= 20;
                let (tie, them) = self.party(content, warm)?;
                (tie >= HEARD_AT).then_some(())?;
                cause(3, format!("The guest comes from {}. {}", name(content, &them), self.standing(content, &them)))
            }
            "hackers" => cause(
                2,
                self.anger_words(&me, &[K::Civic, K::Professionals], ANGRY + 10)?,
            ),
            "surplus" => {
                let flows = &self.st().economy.lands.get(&me.0)?.flows;
                (flows.revenue() > flows.outlays).then_some(())?;
                cause(
                    2,
                    format!(
                        "The state takes in more than it spends, and its debt is {}% of a year's output.",
                        self.story_gauge(content, &me, Gauge::Debt)
                    ),
                )
            }
            "whales" => cause(1, "The navy holds this exercise every year.".into()),
            "rival_poaches" => {
                let (them, why) = self.quarrel_with(content, |_| true)?;
                cause(4, format!("The envoys come from {}. {why}", name(content, &them)))
            }
            // Dates of the real calendar, which the game world shares at its start.
            "euro_cash" => cause(
                1,
                "The members of the common currency have kept fixed exchange rates since 1 January 1999.".into(),
            ),
            "millennium_summit" => cause(
                1,
                format!(
                    "Governments have prepared this meeting since 1 January 2000, and world tension stands at {} of 100.",
                    self.st().tension
                ),
            ),
            "athens" => cause(
                1,
                "Greece has been building for the games since 1 January 2000, and the preparations are complete.".into(),
            ),
            _ => None,
        }
    }
    /// The words of a cause, kept with the card from the day it comes.
    pub(in crate::strategy) fn occasion_reason(
        &self,
        content: &Content,
        event: &str,
    ) -> Option<String> {
        self.occasion_cause(content, event).map(|c| c.words)
    }
    /// Why this decision has come now.
    pub fn why_decision(&self, content: &Content, d: &PendingDecision) -> Option<String> {
        self.strategy.as_ref()?;
        let words = if let Some(cause) = &d.cause {
            cause.clone()
        } else if let Some((chain, step)) = read_key(&d.event) {
            self.why_chapter(content, &self.player, chain, step)
        } else if let Some(why) = self.shock_why(content, d) {
            why
        } else {
            self.occasion_cause(content, &d.event)?.words
        };
        Some(with_articles(&words))
    }
    /// Pleasant and curious occasions keep their date in the tray, and so does a disaster
    /// that is ordinary for the country.
    pub fn decision_can_wait(&self, d: &PendingDecision) -> bool {
        d.waits() || LIGHT.contains(&d.event.as_str())
    }
}
/// The people behind an interest group, inside a sentence.
fn followers(kind: GroupKind) -> &'static str {
    match kind {
        GroupKind::Business => "business owners",
        GroupKind::Labour => "the trade unions",
        GroupKind::Farmers => "the farmers",
        GroupKind::Professionals => "teachers, doctors and other professionals",
        GroupKind::Security => "the officers and the security services",
        GroupKind::CivilService => "the civil servants",
        GroupKind::Faith => "the religious and the traditional",
        GroupKind::Civic => "the civic movements",
    }
}
