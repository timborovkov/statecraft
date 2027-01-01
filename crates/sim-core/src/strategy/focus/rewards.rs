//! What a finished focus does. Nearly everything goes through an existing system: a bill
//! still has to pass, a partner still decides, a great project still costs money.
use super::*;

/// A subject for a treaty that both sides put on the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusDeal {
    Trade,
    Investment,
    Energy,
    Technology,
    Research,
    Arms,
    Transit,
    Basing,
    Intelligence,
}
impl FocusDeal {
    pub fn article(self) -> TreatyArticle {
        match self {
            Self::Trade => TreatyArticle::TradeAccess,
            Self::Investment => TreatyArticle::Investment,
            Self::Energy => TreatyArticle::EnergySupply,
            Self::Technology => TreatyArticle::TechnologySharing,
            Self::Research => TreatyArticle::JointResearch,
            Self::Arms => TreatyArticle::ArmsSales,
            Self::Transit => TreatyArticle::MilitaryTransit,
            Self::Basing => TreatyArticle::BasingRights,
            Self::Intelligence => TreatyArticle::IntelligenceSharing,
        }
    }
}
/// Where in the country a site is meant to rise. The nearest fit counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusPlace {
    Capital,
    /// The province with the least output for its people.
    Poorest,
    Restive,
    Coast,
    /// Where most of that work is done already.
    Usual,
}
/// One consequence of a focus or of an answer to a letter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FocusReward {
    /// A plain effect of the shared kind; lasting kinds stay for good.
    Gain(EffectKind, i32),
    Toward(&'static str, i32),
    World(i32),
    Region(&'static str, i32),
    Foothold(&'static str, i32),
    Spirit(&'static str),
    EndSpirit(&'static str),
    /// A spirit that begins in willing states and spreads, where states have a say.
    States(&'static str),
    /// The same, in every state from today.
    AllStates(&'static str),
    /// Put a bill on the table; the usual votes follow.
    Law(Statute),
    Claim(&'static str),
    Heat(FlashpointId, i32),
    Talks(FlashpointId, i32),
    Offer(&'static str, Pact),
    /// Offer one article and ask for another.
    Treaty(&'static str, FocusDeal, FocusDeal),
    Embassy(&'static str),
    /// By key: "eu", "nato".
    JoinOrg(&'static str),
    Cohesion(i32),
    Rivalry(&'static str),
    Factory(Good),
    /// The state orders a named building in a kind of province. Its cost in hundredths of a
    /// percent of GDP comes out of the construction budget.
    Site(&'static str, FocusPlace, i32),
    /// Every building of a kind goes over to a named method; the state pays for the refit.
    Method(&'static str, &'static str),
    /// A licence on one good: percent of duty on what comes in and on what goes out.
    Duty(&'static str, i32, i32),
    /// A reserve of one good that lasts so many days.
    Reserve(&'static str, i32),
    /// Investors abroad buy this percent of a kind of business, and take their part of its
    /// profits home from then on.
    Investors(&'static str, i32),
    /// The population clock stands still for so many months; a young country earns on it.
    Time(i32),
    /// Closer to the customs union or further away. Without two unions, its cohesion feels it.
    Closer(i32),
    /// Unity of the peoples at home. Without two unions, legitimacy feels it.
    United(i32),
    /// Pressure in the street; where nobody may gather, unrest feels it.
    Street(i32),
    /// Trust between parties that govern together; elsewhere the legislature feels it.
    Trust(i32),
    /// One of the commanding heights passes to the state, to loyal owners or to free ones.
    Height(Height, Holder),
    // Know-how and specialities join this list when the economy has them (#87, #88).
    /// Better work in a group of industries, in percent.
    Skill(Good, i32),
    Project(&'static str),
    Tech(&'static str),
    Research(i32),
    Doctrine(Doctrine),
    Commander,
    Service(ServiceBranch, i32),
    Group(GroupKind, i32),
    Wing(Wing, i32),
    /// Tenths of a percent of the vote, and some order in the ranks.
    Party(i32),
    Legitimacy(i32),
    Unrest(i32),
    Loyalty(i32),
    Succession(i32),
    Infamy(i32),
    /// News that asks for a decision, some days later.
    Letter(&'static str, u32),
}
/// Whether a reward has happened.
pub(super) enum FocusDelivery {
    Done,
    /// Not possible today; try again later.
    Later,
}
/// Days a reward keeps trying before it is written off.
pub(super) const REWARD_PATIENCE: u32 = 1095;
/// Research points handed over when a technology cannot be learned outright.
const TECH_SHARE: i32 = 60;

impl FocusReward {
    /// The national spirit that begins with it, if one does.
    pub fn begins(&self) -> Option<&'static str> {
        match self {
            Self::Spirit(key) | Self::States(key) | Self::AllStates(key) => Some(key),
            _ => None,
        }
    }
    pub fn icon(&self) -> &'static str {
        match self {
            Self::Gain(kind, _) => match kind {
                EffectKind::Cash | EffectKind::Income => "coins",
                EffectKind::Approval | EffectKind::PublicMood => "smiley",
                EffectKind::EnergyCapacity => "lightning",
                EffectKind::FoodCapacity => "grains",
                EffectKind::Research => "flask",
                EffectKind::Production => "factory",
                EffectKind::Army | EffectKind::Combat | EffectKind::Readiness => "shield",
                EffectKind::Navy => "anchor",
                EffectKind::Air => "airplane",
                EffectKind::Prestige => "star",
                EffectKind::Covert => "eye",
                _ => "hexagon",
            },
            Self::Toward(..) | Self::World(_) => "handshake",
            Self::Region(..) | Self::Foothold(..) => "map_pin",
            Self::Spirit(_) | Self::EndSpirit(_) => "flag_banner",
            Self::States(_) | Self::AllStates(_) => "map",
            Self::Law(_) => "gavel",
            Self::Claim(_) => "map",
            Self::Heat(_, v) if *v > 0 => "fire",
            Self::Heat(..) | Self::Talks(..) => "dove",
            Self::Offer(..) => "handshake",
            Self::Treaty(..) => "scroll",
            Self::Embassy(_) => "buildings",
            Self::JoinOrg(_) | Self::Cohesion(_) => "users_three",
            Self::Rivalry(_) => "sword",
            Self::Factory(_) => "factory",
            Self::Site(..) => "hard_hat",
            Self::Method(..) => "gear",
            Self::Duty(..) => "scales",
            Self::Reserve(..) => "package",
            Self::Investors(..) => "briefcase",
            Self::Height(height, _) => height.icon(),
            Self::Trust(_) => "handshake",
            Self::Street(_) => "megaphone",
            Self::Closer(_) => "arrows_merge",
            Self::United(_) => "house",
            Self::Time(_) => "hourglass",
            Self::Skill(..) => "gear",
            Self::Project(_) => "hard_hat",
            Self::Tech(_) | Self::Research(_) => "atom",
            Self::Doctrine(_) => "strategy",
            Self::Commander => "medal",
            Self::Service(..) => "binoculars",
            Self::Group(..) | Self::Wing(..) | Self::Party(_) => "users",
            Self::Legitimacy(_) | Self::Loyalty(_) | Self::Succession(_) => "crown",
            Self::Unrest(_) => "fist",
            Self::Infamy(_) => "warning",
            Self::Letter(..) => "envelope",
        }
    }
    /// `Some(true)` for plainly welcome, `Some(false)` for a price, `None` for a matter
    /// of taste.
    pub fn welcome(&self) -> Option<bool> {
        match self {
            Self::Gain(EffectKind::Tension, v)
            | Self::Unrest(v)
            | Self::Infamy(v)
            | Self::Heat(_, v) => Some(*v < 0),
            Self::Gain(_, v)
            | Self::Toward(_, v)
            | Self::World(v)
            | Self::Region(_, v)
            | Self::Foothold(_, v)
            | Self::Cohesion(v)
            | Self::Service(_, v)
            | Self::Group(_, v)
            | Self::Party(v)
            | Self::Legitimacy(v)
            | Self::Loyalty(v)
            | Self::Succession(v)
            | Self::Talks(_, v) => Some(*v > 0),
            Self::Factory(_)
            | Self::Site(..)
            | Self::Skill(..)
            | Self::Tech(_)
            | Self::Research(_)
            | Self::Doctrine(_)
            | Self::Commander => Some(true),
            _ => None,
        }
    }
}
fn plus(v: i32) -> String {
    if v < 0 {
        format!("−{}", -v)
    } else {
        format!("+{v}")
    }
}
/// Name of a power or a smaller state for the middle of a sentence.
fn place(content: &Content, code: &str) -> String {
    crate::strategy::views::with_articles(&target_name(content, code))
}
impl World {
    pub fn focus_spirit_text(
        &self,
        content: &Content,
        id: &CountryId,
        spirit: &FocusSpirit,
    ) -> Vec<String> {
        self.spirit_text_at(content, id, spirit, 100)
    }
    /// What it does today, which is less while a reform has not reached every state.
    pub fn focus_spirit_now(
        &self,
        content: &Content,
        id: &CountryId,
        spirit: &FocusSpirit,
    ) -> Vec<String> {
        let people = self.spread(id, spirit.key).map_or(100, |v| v.people);
        self.spirit_text_at(content, id, spirit, people)
    }
    fn spirit_text_at(
        &self,
        content: &Content,
        id: &CountryId,
        spirit: &FocusSpirit,
        people: i64,
    ) -> Vec<String> {
        (spirit.effects.iter())
            .map(|(kind, amount)| (kind, share_of(*amount, people)))
            .filter(|(_, amount)| *amount != 0)
            .map(|(kind, amount)| {
                self.effect_text(
                    content,
                    id,
                    &Effect {
                        kind: *kind,
                        amount,
                        days: None,
                        target: None,
                    },
                )
            })
            .chain(spirit.pulls.iter().map(pull_text))
            .collect()
    }
}
impl World {
    /// When a national spirit ends.
    pub fn focus_spirit_end(
        &self,
        content: &Content,
        id: &CountryId,
        spirit: &FocusSpirit,
    ) -> String {
        match spirit.end {
            FocusSpiritEnd::Years(1) => "for a year".into(),
            FocusSpiritEnd::Years(y) => format!("for {y} years"),
            FocusSpiritEnd::While(c) => {
                format!(
                    "while this holds: {}",
                    self.focus_check(content, id, &c).line()
                )
            }
            FocusSpiritEnd::Open => "until another focus ends it".into(),
            FocusSpiritEnd::Rule => "until the system of rule changes".into(),
        }
    }
    /// One consequence as a sentence, with the present odds where others decide.
    pub fn focus_reward_text(
        &self,
        content: &Content,
        id: &CountryId,
        reward: &FocusReward,
    ) -> String {
        use FocusReward as R;
        let effect = |kind, amount, target: Option<&str>| {
            self.effect_text(
                content,
                id,
                &Effect {
                    kind,
                    amount,
                    days: None,
                    target: target.map(String::from),
                },
            )
        };
        let plan = self.focus_plan(id);
        match reward {
            R::Gain(kind, v) => effect(*kind, *v, None),
            R::Toward(code, v) => effect(EffectKind::Opinion, *v, Some(code)),
            R::World(v) => effect(EffectKind::Opinion, *v, Some("all")),
            R::Region(region, v) => effect(EffectKind::RegionInfluence, *v, Some(region)),
            R::Foothold(code, v) if self.is_power(code) => {
                effect(EffectKind::Opinion, *v, Some(code))
            }
            R::Foothold(code, v) => format!("{} influence share in {}", plus(*v), place(content, code)),
            R::Spirit(key) => plan.and_then(|p| p.spirit(key)).map_or_else(
                || (*key).to_string(),
                |s| {
                    format!(
                        "National spirit \"{}\": {}, {}",
                        s.name,
                        self.focus_spirit_text(content, id, s).join(", "),
                        self.focus_spirit_end(content, id, s)
                    )
                },
            ),
            R::States(key) => self.spread_text(content, id, key),
            R::AllStates(key) => {
                let s = plan.and_then(|p| p.spirit(key));
                let effects = s.map(|s| self.focus_spirit_text(content, id, s).join(", "));
                format!(
                    "Every state has to join \"{}\": {}",
                    s.map_or(*key, |s| s.name),
                    effects.unwrap_or_default()
                )
            }
            R::EndSpirit(key) => format!(
                "Ends the national spirit \"{}\"",
                plan.and_then(|p| p.spirit(key)).map_or(*key, |s| s.name)
            ),
            R::Law(law) => {
                let politics = &self.st().politics.countries[id];
                if politics.law(law.category()) == *law {
                    format!("{} is law already: +10 influence instead", law.label())
                } else if let Err(why) = law.suits(&politics.regime) {
                    format!("A bill for {}. Not possible now: {why}", law.label())
                } else if politics.regime.competitive() {
                    format!("A bill goes before parliament: {}. It can still fail", law.label())
                } else {
                    format!("The ruling circle takes up a law: {}", law.label())
                }
            }
            R::Claim(code) => format!(
                "A public case against {}, ready for use in a demand or worse",
                place(content, code)
            ),
            R::Heat(at, v) => format!("{} heat in a dispute: {}", plus(*v), at.info().name),
            R::Talks(at, v) => format!("{} progress in talks: {}", plus(*v), at.info().name),
            R::Offer(code, pact) => {
                let to = CountryId((*code).into());
                let what = pact.label().to_lowercase();
                let who = place(content, code);
                if self.st().has_pact(id, &to, *pact) {
                    format!("+10 opinion with {who}, already bound to you by this: {what}")
                } else {
                    let score = self.pact_acceptance(content, id, &to, *pact).score() + 5;
                    let mood = if to == self.player {
                        "the answer is yours".to_string()
                    } else if score >= 0 {
                        "they would say yes today".to_string()
                    } else {
                        format!("they would say no today, {} points short", -score)
                    };
                    format!("+10 opinion with {who}, then an offer of a pact ({what}): {mood}")
                }
            }
            R::Treaty(code, give, want) => format!(
                "A treaty draft for {}: you give {}, they give {}. They may refuse",
                place(content, code),
                give.article().label().to_lowercase(),
                want.article().label().to_lowercase()
            ),
            R::Embassy(code) => {
                let to = CountryId((*code).into());
                let who = place(content, code);
                match self.ties(id, &to).raised() {
                    Some(level) => format!(
                        "Closer relations with {who}, if both sides are ready: {}",
                        level.label().to_lowercase()
                    ),
                    None => format!("+6 opinion with {who}"),
                }
            }
            R::JoinOrg(org) => {
                format!("An application to join the {}; its members decide", org.to_uppercase())
            }
            R::Cohesion(v) => format!("{} cohesion in every close organisation you belong to", plus(*v)),
            R::Rivalry(code) => format!("Declares {} a rival", place(content, code)),
            R::Factory(good) => format!(
                "A new plant at no cost: {}, one more level",
                good.info().industry.to_lowercase()
            ),
            R::Site(kind, at, size) => match self.focus_site(id, kind, *at, self.focus_levels(content, id, kind, *size)) {
                Some(province) => format!(
                    "The state builds {} in {}, for {} from the construction budget",
                    kind_name(kind),
                    self.province_name(content, &province),
                    money_text(self.bps(content, id, *size))
                ),
                None => format!("No room for {} anywhere: 12 of cash instead", kind_name(kind)),
            },
            R::Method(kind, way) => {
                let what = kind_name(kind);
                match self.focus_method(id, kind, way) {
                    Some(Way::Used) => format!("{what}: {} is the rule already, 12 of cash instead", way.to_lowercase()),
                    Some(Way::Unknown(needs)) => format!(
                        "New way of working in {what}: {}. Waits up to three years for this technology: {}",
                        way.to_lowercase(),
                        opener(&needs).map_or("unknown yet", |t| t.name)
                    ),
                    _ => format!(
                        "New way of working in {what}: {}. The refit comes out of the construction budget",
                        way.to_lowercase()
                    ),
                }
            }
            R::Duty(good, come, leave) => {
                let mut parts = vec![];
                for (what, rate) in [("on imports", come), ("on exports", leave)] {
                    match rate.signum() {
                        1 => parts.push(format!("{rate}% duty {what}")),
                        -1 => parts.push(format!("{}% paid by the Treasury {what}", -rate)),
                        _ => {}
                    }
                }
                if parts.is_empty() {
                    parts.push("free trade".into());
                }
                let bound = if self.focus_own_border(id) {
                    ""
                } else {
                    ". Waits while a customs union sets the duties"
                };
                format!("Licence for {}: {}{bound}", good_name(good), parts.join(", "))
            }
            R::Reserve(good, days) => format!(
                "A national reserve of {} for {days} days, bought at market prices",
                good_name(good)
            ),
            R::Height(height, to) => self.height_text(id, *height, *to),
            R::Time(months) => self.time_text(content, id, *months),
            R::Street(v) => self.street_text(id, *v),
            R::Closer(v) if self.two_unions(id).is_some() => {
                format!("{} closeness to the customs union", plus(*v))
            }
            R::Closer(v) => self.focus_reward_text(content, id, &R::Cohesion(v / 3)),
            R::United(v) if self.two_unions(id).is_some() => {
                format!("{} unity at home", plus(*v))
            }
            R::United(v) => self.focus_reward_text(content, id, &R::Legitimacy(v / 3)),
            R::Trust(v) if self.contract(id).is_some() => {
                format!("{v:+} trust between the coalition partners").replace('-', "−")
            }
            R::Trust(v) => effect(EffectKind::LegislativeSupport, v / 2, None),
            R::Investors(kind, share) => {
                let sum = self.focus_stake(id, kind, *share).2 / ECO_MILLION;
                if sum == 0 {
                    format!("Investors abroad look at {}; there is little to buy today", kind_name(kind))
                } else {
                    format!(
                        "Investors abroad buy {share}% of {} for {}. The same part of the profits leaves the country from then on",
                        kind_name(kind),
                        money_text(sum)
                    )
                }
            }
            R::Skill(good, percent) => format!(
                "{} make {percent}% more with the same people, over some years",
                good.info().industry
            ),
            R::Project(key) => project(key).map_or_else(
                || (*key).to_string(),
                |p| {
                    let status = match self.project_status(id, p) {
                        ProjectStatus::Built(_) => "already built: +4 prestige instead".into(),
                        ProjectStatus::Running(_) => "already under way: 60 research points instead".into(),
                        ProjectStatus::Ready => {
                            format!("begins as soon as there is room and money, for {} a year",
                                money_text(self.bps(content, id, p.yearly)))
                        }
                        ProjectStatus::Locked(why) => {
                            format!("waits up to three years. {why}")
                        }
                    };
                    format!("Great project \"{}\": {status}", p.name)
                },
            ),
            R::Tech(key) => tech(key).map_or_else(
                || (*key).to_string(),
                |t| {
                    if self.has_tech(id, key) {
                        format!("{} is known already: {TECH_SHARE} research points instead", t.name)
                    } else if self.focus_can_learn(id, t) {
                        format!("Technology: {}", t.name)
                    } else {
                        format!(
                            "Technology: {}, if its groundwork is done by then; otherwise {TECH_SHARE} research points",
                            t.name
                        )
                    }
                },
            ),
            R::Research(v) => format!("{} research points", plus(*v)),
            R::Doctrine(path) => {
                let staff = self.st().theatre.command(id);
                match staff.and_then(|c| c.doctrine.map(|d| (d, c.steps))) {
                    Some((d, 4)) => format!("{} is complete: +10 readiness instead", d.label()),
                    Some((d, _)) => format!("The next step of your doctrine: {}", d.label()),
                    None => format!("The staff take up a doctrine: {}", path.label()),
                }
            }
            R::Commander => {
                "An able officer takes over your least experienced formation".into()
            }
            R::Service(branch, v) => {
                format!("{} to a branch of the secret service: {}", plus(*v), branch.label().to_lowercase())
            }
            R::Group(kind, v) => format!("{} mood: {}", plus(*v), self.group_name(id, *kind)),
            R::Wing(wing, v) => format!(
                "{} weight inside the government: {}",
                plus(*v),
                wing_name(&self.st().politics.countries[id].regime, *wing).to_lowercase()
            ),
            R::Party(v) => {
                let sign = if *v < 0 { "−" } else { "+" };
                let v = v.unsigned_abs();
                format!("{sign}{}.{}% support for the governing party", v / 10, v % 10)
            }
            R::Legitimacy(v) => format!("{} legitimacy for two years", plus(*v)),
            R::Unrest(v) => format!("{} unrest for a year", plus(*v)),
            R::Loyalty(v) => format!("{} loyalty in the inner circle for two years", plus(*v)),
            R::Succession(v) => format!("{} to a settled succession", plus(*v)),
            R::Infamy(v) => format!("{} infamy", plus(*v)),
            R::Letter(_, days) => format!(
                "A surprise: something will need a decision, some {} months later",
                (days / 30).max(1)
            ),
        }
    }
    /// Carry out one consequence for a government.
    pub(super) fn focus_deliver(
        &mut self,
        content: &Content,
        id: &CountryId,
        source: &str,
        reward: &FocusReward,
    ) -> FocusDelivery {
        use FocusDelivery::{Done, Later};
        use FocusReward as R;
        let plain = |w: &mut Self, kind, amount, target: Option<&str>| {
            let effect = Effect {
                kind,
                amount,
                days: None,
                target: target.map(String::from),
            };
            w.apply_effects(content, id, &[effect], source);
        };
        let power = |code: &str| CountryId(code.into());
        match reward {
            R::Gain(kind, v) => plain(self, *kind, *v, None),
            R::Toward(code, v) => plain(self, EffectKind::Opinion, *v, Some(code)),
            R::World(v) => plain(self, EffectKind::Opinion, *v, Some("all")),
            R::Region(region, v) => plain(self, EffectKind::RegionInfluence, *v, Some(region)),
            R::Foothold(code, v) if self.is_power(code) => {
                plain(self, EffectKind::Opinion, *v, Some(code));
            }
            R::Foothold(code, v) => {
                if let Some(m) = self.st_mut().minors.get_mut(*code) {
                    m.gain(id, *v);
                }
            }
            R::Spirit(key) => self.begin_focus_spirit(content, id, key),
            R::States(key) => self.begin_spread(content, id, key),
            R::AllStates(key) => self.whole_spread(content, id, key),
            R::EndSpirit(key) => self.end_focus_spirit(id, key),
            R::Law(law) => {
                let politics = &self.st().politics.countries[id];
                if politics.law(law.category()) == *law {
                    plain(self, EffectKind::Influence, 10, None);
                } else if law.suits(&politics.regime).is_err() || !self.focus_bill(id, *law) {
                    return Later;
                } else {
                    let text = if self.st().politics.countries[id].regime.competitive() {
                        format!("{source}: {} goes to drafting.", law.label())
                    } else {
                        format!("{source}: the ruling circle takes up {}.", law.label())
                    };
                    self.event(id, false, text);
                }
            }
            R::Claim(code) => self.prepare_case(content, id, code),
            R::Heat(at, v) => self.focus_stir_flashpoint(*at, *v, 0),
            R::Talks(at, v) => self.focus_stir_flashpoint(*at, 0, *v),
            R::Offer(code, pact) => {
                let to = power(code);
                // Fellow members of a defence treaty have promised it already.
                let bound = self.st().has_pact(id, &to, *pact)
                    || *pact == Pact::Nonaggression
                        && self.st().statecraft.orgs.pledged(&id.0, &to.0).is_some();
                let order = StrategyAction::ProposePact {
                    target: to.clone(),
                    pact: *pact,
                };
                // Goodwill comes first, so that the answer is given in its light.
                if !bound && self.strategy_terms(content, id, &order).is_err() {
                    return Later;
                }
                plain(self, EffectKind::Opinion, 10, Some(code));
                if !bound {
                    self.focus_free_order(content, id, &order);
                }
            }
            R::Treaty(code, give, want) => {
                let order = StrategyAction::Statecraft(StatecraftOrder::ProposeTreaty {
                    target: power(code),
                    draft: TreatyDraft {
                        give: vec![give.article()],
                        want: vec![want.article()],
                        years: 5,
                        favour: false,
                    },
                });
                if self.strategy_terms(content, id, &order).is_err() {
                    return Later;
                }
                self.focus_free_order(content, id, &order);
            }
            R::Embassy(code) => {
                let to = power(code);
                if self.ties(id, &to).raised().is_none() {
                    plain(self, EffectKind::Opinion, 6, Some(code));
                } else {
                    let order =
                        StrategyAction::Statecraft(StatecraftOrder::Embassy(EmbassyOrder::Raise {
                            target: to,
                        }));
                    if self.strategy_terms(content, id, &order).is_err() {
                        return Later;
                    }
                    self.focus_free_order(content, id, &order);
                }
            }
            R::JoinOrg(org) => {
                let found = self.st().statecraft.orgs.find(org).map(|o| o.id);
                let Some(org) = found else {
                    return Later;
                };
                let order =
                    StrategyAction::Statecraft(StatecraftOrder::Organisation(OrgOrder::Apply {
                        org,
                    }));
                if self.strategy_terms(content, id, &order).is_err() {
                    return Later;
                }
                self.focus_free_order(content, id, &order);
            }
            R::Cohesion(v) => {
                for b in &mut self.st_mut().statecraft.orgs.list {
                    if b.close() && b.active(&id.0) {
                        b.cohesion = (b.cohesion + v).clamp(0, 100);
                    }
                }
            }
            R::Rivalry(code) => {
                let order = StrategyAction::Statecraft(StatecraftOrder::DeclareRivalry {
                    target: power(code),
                });
                if self.strategy_terms(content, id, &order).is_ok() {
                    self.focus_free_order(content, id, &order);
                }
            }
            R::Factory(good) => {
                // Land and deposits set the limit.
                if self.grant_plants(id, *good, 1) {
                    let n = self.st_mut().industry.nations.get_mut(id).expect("nation");
                    let level = &mut n.levels[good.index()];
                    *level = (*level + 1).min(200);
                    self.settle_provinces();
                } else {
                    plain(self, EffectKind::Cash, 12, None);
                }
            }
            R::Site(kind, at, size) => {
                let levels = self.focus_levels(content, id, kind, *size);
                let place = self.focus_site(id, kind, *at, levels);
                match (place, eco_table().kind(kind)) {
                    (Some(place), Some(k)) => {
                        self.st_mut().economy.order_site(&place, k, levels);
                    }
                    _ => plain(self, EffectKind::Cash, 12, None),
                }
            }
            R::Method(kind, way) => match self.focus_method(id, kind, way) {
                Some(Way::Ready(k, group, method)) => {
                    let economy = &mut self.st_mut().economy;
                    economy.order_method(&id.0, k, group, method);
                }
                // Nothing to refit: the money is free, as where a site finds no room.
                Some(Way::Used) => plain(self, EffectKind::Cash, 12, None),
                _ => return Later,
            },
            R::Duty(good, come, leave) => {
                if !self.focus_own_border(id) {
                    return Later;
                }
                if let (Some(g), Some(b)) = (
                    eco_table().good(good),
                    self.st_mut().economy.books.get_mut(&id.0),
                ) {
                    b.border.insert(g as u8, [*come, *leave]);
                }
            }
            R::Reserve(good, days) => self.keep_reserve(id, good, *days),
            R::Time(months) => {
                if !self.buy_time(id, *months) {
                    plain(self, EffectKind::Income, Self::spare_time(*months), None);
                }
            }
            R::Closer(v) => {
                if !self.unions_move(id, *v, 0) {
                    return self.focus_deliver(content, id, source, &R::Cohesion(v / 3));
                }
            }
            R::United(v) => {
                if !self.unions_move(id, 0, *v) {
                    return self.focus_deliver(content, id, source, &R::Legitimacy(v / 3));
                }
            }
            R::Street(v) => {
                let now = self.street(id).map_or(0, |s| s.pressure);
                // Whoever calms an empty street calms the country.
                let rest = if self.street_moves(id, *v, None) {
                    (v + now).min(0)
                } else {
                    *v
                };
                if rest / 3 != 0 {
                    self.group_remember(id, MemoryTopic::Unrest, rest / 3, 365, source);
                }
            }
            R::Trust(v) => {
                if !self.trust_moves(id, *v) {
                    plain(self, EffectKind::LegislativeSupport, v / 2, None);
                }
            }
            R::Height(height, to) => {
                if !self.height_give(id, *height, *to) {
                    return Later;
                }
            }
            R::Investors(kind, share) => {
                let (private, state, _) = self.focus_stake(id, kind, *share);
                if private + state == 0 {
                    return Later;
                }
                if let Some(k) = eco_table().kind(kind) {
                    self.st_mut().economy.sell_abroad(&id.0, k, *share);
                }
                let why = "Shares sold to investors abroad";
                self.pay(
                    id,
                    Account::External,
                    Account::Firms,
                    private / ECO_MILLION,
                    why,
                );
                if state > 0 {
                    self.strategy_receive(id, state / ECO_MILLION, why);
                }
            }
            R::Skill(good, percent) => self.grant_skill(id, *good, *percent),
            R::Project(key) => {
                let Some(p) = project(key) else {
                    return Done;
                };
                match self.project_status(id, p) {
                    ProjectStatus::Built(_) => plain(self, EffectKind::Prestige, 4, None),
                    ProjectStatus::Running(_) => self.grant_research(id, TECH_SHARE),
                    ProjectStatus::Locked(_) => return Later,
                    ProjectStatus::Ready => {
                        let order =
                            StrategyAction::Industry(IndustryOrder::Lab(LabOrder::StartProject {
                                project: p.key.into(),
                            }));
                        if self.strategy_terms(content, id, &order).is_err() {
                            return Later;
                        }
                        self.focus_free_order(content, id, &order);
                    }
                }
            }
            R::Tech(key) => match tech(key) {
                Some(t) if self.focus_can_learn(id, t) => self.focus_learn(content, id, t),
                _ => self.grant_research(id, TECH_SHARE),
            },
            R::Research(v) => self.grant_research(id, *v),
            R::Doctrine(path) => {
                let command = self.command_mut(id);
                if command.steps >= 4 {
                    plain(self, EffectKind::Readiness, 10, None);
                } else {
                    command.doctrine.get_or_insert(*path);
                    command.steps += 1;
                }
            }
            R::Commander => {
                let command = self.command_mut(id);
                command.officers += 1;
                let next = Commander::appoint(id, command.officers, 45);
                if let Some(f) = command
                    .formations
                    .iter_mut()
                    .min_by_key(|f| (f.commander.experience, f.id))
                    && f.commander.experience < next.experience
                {
                    let text = format!("{} takes command of the {}.", next.name, f.name);
                    f.commander = next;
                    self.event(id, false, text);
                } else {
                    plain(self, EffectKind::Readiness, 6, None);
                }
            }
            R::Service(branch, v) => {
                if let Some(s) = self.st_mut().statecraft.espionage.services.get_mut(id) {
                    let level = &mut s.levels[*branch as usize];
                    *level = (*level + v).clamp(0, 100);
                }
            }
            R::Group(kind, v) => {
                self.group_remember(id, MemoryTopic::Group(*kind), *v, 730, source);
            }
            R::Wing(wing, v) => self.focus_shift_wing(id, *wing, *v),
            R::Party(v) => self.focus_lift_party(id, *v),
            R::Legitimacy(v) => {
                self.group_remember(id, MemoryTopic::Legitimacy, *v, 730, source);
            }
            R::Unrest(v) => self.group_remember(id, MemoryTopic::Unrest, *v, 365, source),
            R::Loyalty(v) => self.group_remember(id, MemoryTopic::Loyalty, *v, 730, source),
            R::Succession(v) => {
                let p = self.polity_mut(id);
                p.succession = (p.succession + v).clamp(0, 100);
            }
            R::Infamy(v) => self.add_infamy(id, *v, source),
            R::Letter(key, days) => {
                // The post is never quite on time.
                let late = self.roll(&format!("letter:{}:{key}", id.0), 30) as u32;
                let arrives = CampaignDay::new(self.day.units() + days + late);
                let state = self.st_mut();
                let letter = PendingLetter {
                    id: state.allocate(),
                    key: (*key).into(),
                    arrives,
                };
                state
                    .focuses
                    .nations
                    .entry(id.clone())
                    .or_default()
                    .letters
                    .push(letter);
            }
        }
        Done
    }
    fn focus_can_learn(&self, id: &CountryId, t: &'static Tech) -> bool {
        matches!(
            self.tech_status(id, t),
            TechStatus::Available | TechStatus::Active(..)
        ) && self
            .national_industry(id)
            .is_some_and(|n| t.requires.iter().all(|k| n.research.known.contains(*k)))
    }
    /// An order the plan has already paid for with its own price; money still counts.
    fn focus_free_order(&mut self, content: &Content, id: &CountryId, action: &StrategyAction) {
        let Ok(quote) = self.strategy_terms(content, id, action) else {
            return;
        };
        let before = self.nation(id).influence;
        self.nation_mut(id).influence = before.max(quote.influence * 100);
        if let Err(reason) = self.apply_strategy(content, id, action) {
            // Only a lack of cash can end here, and then nothing has happened yet.
            self.event(id, false, format!("Not carried out: {reason}"));
        }
        self.nation_mut(id).influence = before;
    }
}
/// The technology that brings a way of working.
fn opener(way: &str) -> Option<&'static Tech> {
    let opens = |e: &TechEffect| matches!(e, TechEffect::Opens(k) if *k == way);
    TECHS.iter().find(|t| t.effects.iter().any(opens))
}
/// Where a country stands with a way of working.
enum Way {
    Used,
    Unknown(String),
    /// Kind of building, group of methods and place in it.
    Ready(usize, usize, u8),
}
impl World {
    fn focus_own_border(&self, id: &CountryId) -> bool {
        let land = self.st().economy.lands.get(&id.0);
        land.is_some_and(|l| l.market == id.0)
    }
    /// Hundredths of a level of a building that a part of GDP pays for.
    fn focus_levels(&self, content: &Content, id: &CountryId, kind: &str, bps: i32) -> i64 {
        let e = &self.st().economy;
        let Some((k, place)) = eco_table()
            .kind(kind)
            .zip(e.places_of(&id.0).max_by_key(|p| p.hands))
        else {
            return 0;
        };
        let money = i128::from(self.bps(content, id, bps)) * i128::from(ECO_MILLION);
        let cost = e.forecast(place, &e.new_building(place, k)).cost.max(1);
        ((money * 100 / i128::from(cost)) as i64).clamp(1, 2000)
    }
    /// The province that fits a wish best and still has room.
    pub(super) fn focus_site(
        &self,
        id: &CountryId,
        kind: &str,
        at: FocusPlace,
        size: i64,
    ) -> Option<String> {
        let e = &self.st().economy;
        let (k, land) = eco_table().kind(kind).zip(e.lands.get(&id.0))?;
        let info = &eco_table().kinds[k];
        let fit = |p: &EcoPlace| -> i64 {
            let facts = province_profile(&p.id);
            let known = |f: fn(&ProvinceProfile) -> i64| facts.map_or(0, f);
            let there = p.building(k).map_or(0, |b| b.staff);
            match at {
                FocusPlace::Capital => i64::from(seat_province(id) == Some(p.id.as_str())),
                FocusPlace::Poorest => {
                    -known(|f| i64::from(f.economy) * 1000 / i64::from(f.people).max(1))
                }
                FocusPlace::Restive => known(|f| i64::from(f.restive)),
                FocusPlace::Coast => i64::from(province_has_coast(&p.id)),
                FocusPlace::Usual => there,
            }
        };
        e.places_of(&id.0)
            .filter(|p| p.room_for(info, &land.queue) >= size)
            .max_by_key(|p| (fit(p), p.hands, std::cmp::Reverse(&p.id)))
            .map(|p| p.id.clone())
    }
    fn focus_method(&self, id: &CountryId, kind: &str, way: &str) -> Option<Way> {
        let e = &self.st().economy;
        let (k, land) = eco_table().kind(kind).zip(e.lands.get(&id.0))?;
        let methods = &eco_table().kinds[k].methods;
        let (group, at) = (0..methods.len()).find_map(|g| {
            let at = methods[g].iter().position(|m| m.name == way)?;
            Some((g, at))
        })?;
        let needs = &methods[group][at].needs;
        if !needs.is_empty() && !land.known.contains(needs) {
            return Some(Way::Unknown(needs.clone()));
        }
        let mut all = e.places_of(&id.0).filter_map(|p| p.building(k)).peekable();
        all.peek()?;
        // A better way of the same group is never given up for an older one.
        let done = |b: &EcoBuilding| {
            let now = usize::from(b.method[group]);
            now == at || group == 0 && now > at
        };
        Some(if all.all(done) {
            Way::Used
        } else {
            Way::Ready(k, group, at as u8)
        })
    }
    /// Dollars that investors abroad pay to private owners and to the state for a part of a
    /// kind of business, and the sum.
    fn focus_stake(&self, id: &CountryId, kind: &str, percent: i32) -> (i64, i64, i64) {
        let e = &self.st().economy;
        let Some(k) = eco_table().kind(kind) else {
            return (0, 0, 0);
        };
        let (mut private, mut state) = (0, 0);
        for p in e.places_of(&id.0) {
            let Some(b) = p.building(k) else { continue };
            let worth = e.worth_of(&p.id, k);
            let (a, b) = b.stake(i64::from(percent) * 10);
            private += eco_part(worth, a, 1000);
            state += eco_part(worth, b, 1000);
        }
        let whole = |v: i64| v / ECO_MILLION * ECO_MILLION;
        let (private, state) = (whole(private), whole(state));
        (private, state, private + state)
    }
}
