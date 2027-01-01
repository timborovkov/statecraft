//! What a focus may ask of the world, and how that reads.
use super::*;

/// A fact about the country or the world that opens, holds or ends something.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FocusCondition {
    Elected,
    Unelected,
    /// The parties in government hold a majority in every house that must agree.
    Majority,
    /// Voters gave the government a clear win in the last two years.
    ClearWin,
    Rule(&'static [Regime]),
    Law(Statute),
    /// The governing party stands left or right on the economy.
    Left,
    Right,
    /// The governing party stands open or traditional on society.
    Liberal,
    Traditional,
    /// A group sits in government.
    Governs(GroupKind),
    Peace,
    War,
    Ally(&'static str),
    Allies(i64),
    TradePartner(&'static str),
    TradePartners(i64),
    /// Opinion of another power at or above a level.
    Friend(&'static str, i64),
    /// Opinion of another power at or below a level.
    Cold(&'static str, i64),
    /// Full embassies on both sides.
    Embassy(&'static str),
    Org(OrgField),
    ChairsOrg,
    /// Smaller states in the sphere.
    Sphere(i64),
    Region(&'static str, i64),
    State(&'static str),
    Foothold(&'static str, i64),
    Tech(&'static str),
    Built(&'static str),
    Industry(Good, i64),
    /// Sells more of a good abroad than it buys.
    Exports(Good),
    Approval(i64),
    Legitimacy(i64),
    UnrestBelow(i64),
    UnrestAbove(i64),
    Prestige(i64),
    /// Debt below a share of GDP, in percent.
    DebtBelow(i64),
    DebtAbove(i64),
    /// Power supply below a level.
    EnergyBelow(i64),
    /// Place among the powers, 1 being the strongest.
    Rank(i64),
    Year(u32),
    Quiet(FlashpointId, i64),
    Hot(FlashpointId, i64),
    /// One of these smaller states has stability below a level.
    Troubled(&'static [&'static str], i64),
    /// A crash of share or house prices has happened, or the central bank warns of one.
    PriceCrash,
    TensionBelow(i64),
    TensionAbove(i64),
    InfamyBelow(i64),
    Forces(i64),
    Schooled(i64),
    Service(ServiceBranch, i64),
    /// Nobody holds sanctions against the country.
    NoSanctions,
    Sanctioned,
    Finished(i64),
    /// Its own works cover at least this percent of what the country uses of a good.
    Makes(&'static str, i64),
    /// A good makes up at least this percent of all that the country sells abroad.
    Sells(&'static str, i64),
    /// Imports cover at least this percent of what the country uses of a good.
    Buys(&'static str, i64),
    /// One other power provides at least this percent of what the country uses of a group of
    /// goods.
    Relies(Good, i64),
    /// No other power provides so much of a group of goods.
    ReliesBelow(Good, i64),
    /// Buildings of a kind are at work, measured in thousands of people.
    Runs(&'static str, i64),
    /// A reform that goes from state to state has reached so many percent of the people.
    Spread(&'static str, i64),
    /// Retired know-how costs at least, or at most, so many percent of output.
    Lost(i64),
    LostBelow(i64),
    /// Closeness to the customs union, and unity at home, of at least so much; or not closer.
    Closer(i64),
    CloserBelow(i64),
    United(i64),
    /// Pressure in the street of at least so much.
    Street(i64),
    /// Trust between the parties in government.
    Trust(i64),
    /// Who holds one of the commanding heights.
    Height(Height, Holder),
    /// The state sets targets for the economy.
    PlansEconomy,
    /// So many targets of one kind were met in the state plans so far.
    Met(StateAim, i64),
    /// A target of this kind was missed.
    Missed(StateAim),
    /// Another power refuses to sell a group of goods here.
    Refused(Good),
    /// A figure about the people at or above, or at or below, so many percent.
    Folk(FocusFolk, i64),
    FolkBelow(FocusFolk, i64),
    Any(&'static [FocusCondition]),
}
/// A condition as it stands today.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FocusCheck {
    pub text: String,
    pub met: bool,
    /// Where things stand and where they should be, when that can be counted.
    pub progress: Option<(i64, i64)>,
}
impl FocusCondition {
    /// Whether a system of rule leaves this path in existence, whatever else changes.
    pub(super) fn fits_rule(&self, regime: &Regime) -> bool {
        match self {
            Self::Elected => regime.competitive(),
            Self::Unelected => !regime.competitive(),
            Self::Rule(list) => list.contains(regime),
            _ => true,
        }
    }
}
/// The system of rule in the middle of a sentence.
fn rule_text(regime: &Regime) -> &'static str {
    match regime {
        Regime::Parliamentary => "a parliament",
        Regime::Presidential => "an elected president",
        Regime::SemiPresidential => "a president and a parliament",
        Regime::SingleParty => "a single party",
        Regime::AbsoluteMonarchy => "a ruling monarch",
        Regime::Theocracy => "the clergy",
        Regime::Personalist => "one leader",
        Regime::Military => "the army",
    }
}
impl World {
    pub fn focus_check(
        &self,
        content: &Content,
        id: &CountryId,
        condition: &FocusCondition,
    ) -> FocusCheck {
        use FocusCondition as C;
        let state = self.st();
        let politics = &state.politics.countries[id];
        let nation = self.nation(id);
        let power = |code: &str| CountryId(code.into());
        let who = |code: &str| target_name(content, code);
        let yes = |met: bool, text: String| FocusCheck {
            text,
            met,
            progress: None,
        };
        let least = |now: i64, goal: i64, text: String| FocusCheck {
            text,
            met: now >= goal,
            progress: Some((now, goal)),
        };
        let most = |now: i64, goal: i64, text: String| FocusCheck {
            text,
            met: now < goal,
            progress: Some((now, goal)),
        };
        let leaning = |f: fn(&Party) -> bool| self.own_party(id).is_some_and(f);
        match condition {
            C::Elected => yes(
                politics.regime.competitive(),
                "Government chosen in elections".into(),
            ),
            C::Unelected => yes(
                !politics.regime.competitive(),
                "Rule without open elections".into(),
            ),
            C::Rule(list) => yes(
                list.contains(&politics.regime),
                format!(
                    "Rule by {}",
                    list.iter().map(rule_text).collect::<Vec<_>>().join(" or ")
                ),
            ),
            C::Law(law) => yes(
                politics.law(law.category()) == *law,
                format!("Law in force: {}", law.label()),
            ),
            C::Left => yes(
                leaning(|p| p.economy < 0),
                "The left is in government".into(),
            ),
            C::Right => yes(
                leaning(|p| p.economy >= 0),
                "The right is in government".into(),
            ),
            C::Liberal => yes(
                leaning(|p| p.society < 0),
                "Social liberals are in government".into(),
            ),
            C::Traditional => yes(
                leaning(|p| p.society >= 0),
                "Traditionalists are in government".into(),
            ),
            C::Governs(kind) => yes(
                politics.governs(*kind),
                format!("In government: {}", self.group_name(id, *kind)),
            ),
            C::Spread(key, n) => least(
                self.spread(id, key).map_or(0, |v| v.people),
                *n,
                format!(
                    "% of the people in states that joined: {}",
                    (self.focus_plan(id).and_then(|p| p.spirit(key))).map_or(*key, |s| s.name)
                ),
            ),
            C::Lost(n) => least(
                self.clock(id).map_or(0, |c| i64::from(c.lost)),
                *n,
                "% of output lost to the population clock".into(),
            ),
            C::LostBelow(n) => most(
                self.clock(id).map_or(0, |c| i64::from(c.lost)),
                *n,
                "% of output lost to the population clock".into(),
            ),
            C::Closer(n) => least(
                self.two_unions(id).map_or(50, |u| i64::from(u.abroad)),
                *n,
                "Closeness to the customs union".into(),
            ),
            C::CloserBelow(n) => most(
                self.two_unions(id).map_or(50, |u| i64::from(u.abroad)),
                *n,
                "Closeness to the customs union".into(),
            ),
            C::United(n) => least(
                self.two_unions(id).map_or(60, |u| i64::from(u.home)),
                *n,
                "Unity at home".into(),
            ),
            C::Street(n) => least(
                self.street(id).map_or(0, |s| i64::from(s.pressure)),
                *n,
                "Pressure in the street".into(),
            ),
            C::Trust(n) => least(
                self.contract(id).map_or(0, |c| i64::from(c.trust)),
                *n,
                "Trust between the coalition partners".into(),
            ),
            C::Height(height, holder) => yes(
                self.height(id, *height)
                    .is_some_and(|v| v.holder == *holder),
                format!("{} held by {}", height.label(), holder.label()),
            ),
            C::Peace => yes(state.wars_of(id).next().is_none(), "At peace".into()),
            C::War => yes(state.wars_of(id).next().is_some(), "At war".into()),
            C::Ally(code) => yes(
                state.has_pact(id, &power(code), Pact::Alliance),
                format!("Alliance with {}", who(code)),
            ),
            C::Allies(n) => least(
                state.partners(id, Pact::Alliance).len() as i64,
                *n,
                "Alliances".into(),
            ),
            C::TradePartner(code) => yes(
                state.has_pact(id, &power(code), Pact::Trade),
                format!("Trade agreement with {}", who(code)),
            ),
            C::TradePartners(n) => least(
                state.partners(id, Pact::Trade).len() as i64,
                *n,
                "Trade agreements".into(),
            ),
            C::Friend(code, v) => least(
                state.opinion(id, &power(code)).into(),
                *v,
                format!("Opinion with {}", who(code)),
            ),
            C::Cold(code, v) => {
                let now = i64::from(state.opinion(id, &power(code)));
                FocusCheck {
                    text: format!("Opinion with {} no better than", who(code)),
                    met: now <= *v,
                    progress: Some((now, *v)),
                }
            }
            C::Embassy(code) => yes(
                self.ties(id, &power(code)) >= Ties::Embassy,
                format!("Full embassies with {}", who(code)),
            ),
            C::Org(field) => yes(
                (state.statecraft.orgs.of(&id.0))
                    .any(|o| o.field == *field && o.close() && o.active(&id.0)),
                match field {
                    OrgField::Security => "Member of a defence pact".into(),
                    OrgField::Economic => "Member of a customs union".into(),
                    OrgField::Political => "Member of a political union".into(),
                },
            ),
            C::ChairsOrg => yes(
                state
                    .statecraft
                    .orgs
                    .of(&id.0)
                    .any(|o| o.chair.as_ref() == Some(&id.0)),
                "Holds the chair of an organisation".into(),
            ),
            C::Sphere(n) => least(
                state.sphere_members(id).count() as i64,
                *n,
                "Smaller states in your sphere".into(),
            ),
            C::Region(region, n) => {
                let rules = content.strategy.as_ref().expect("strategy rules");
                let held = state
                    .sphere_members(id)
                    .filter(|code| rules.minor(code).is_some_and(|m| m.region == *region))
                    .count();
                let place = rules.regions.get(*region).map_or(*region, String::as_str);
                least(held as i64, *n, format!("States in your sphere: {place}"))
            }
            C::State(code) if self.is_power(code) => yes(
                (state.nations[&CountryId((*code).into())].overlord).as_ref() == Some(id),
                format!("{} is your client", who(code)),
            ),
            C::Foothold(code, v) if self.is_power(code) => {
                self.focus_check(content, id, &C::Friend(code, *v))
            }
            C::State(code) => yes(
                state
                    .minors
                    .get(*code)
                    .is_some_and(|m| m.sphere.as_ref() == Some(id)),
                format!("{} in your sphere", who(code)),
            ),
            C::Foothold(code, v) => least(
                state
                    .minors
                    .get(*code)
                    .and_then(|m| m.influence.get(id))
                    .map_or(0, |v| i64::from(*v)),
                *v,
                format!("Influence in {}", who(code)),
            ),
            C::Tech(key) => yes(
                self.has_tech(id, key),
                format!("Technology: {}", tech(key).map_or(*key, |t| t.name)),
            ),
            C::Built(key) => yes(
                self.national_industry(id)
                    .is_some_and(|n| n.research.built.contains_key(*key)),
                format!("Great project: {}", project(key).map_or(*key, |p| p.name)),
            ),
            C::Industry(good, n) => least(
                self.national_industry(id)
                    .map_or(0, |i| i64::from(i.levels[good.index()])),
                *n,
                format!("Level of {}", good.info().industry.to_lowercase()),
            ),
            C::Exports(good) => yes(
                self.national_industry(id).is_some_and(|n| {
                    n.exported[good.index()] > 0
                        && n.exported[good.index()] > n.imported[good.index()]
                }),
                format!("Sells more {} abroad than it buys", good.lower()),
            ),
            C::Approval(n) => least(
                self.countries[id].approval.into(),
                *n,
                "Public approval".into(),
            ),
            C::Legitimacy(n) => least(politics.legitimacy.into(), *n, "Legitimacy".into()),
            C::UnrestBelow(n) => most(politics.unrest.into(), *n, "Unrest below".into()),
            C::UnrestAbove(n) => least(politics.unrest.into(), *n, "Unrest".into()),
            C::Prestige(n) => least(nation.prestige.into(), *n, "Prestige".into()),
            C::DebtBelow(n) => most(
                self.focus_debt(content, id),
                *n,
                "Public debt, % of GDP, below".into(),
            ),
            C::DebtAbove(n) => least(
                self.countries[id].debt.0 * 100 / gdp(content, id).max(1),
                *n,
                "Public debt, % of GDP".into(),
            ),
            C::EnergyBelow(n) => most(
                self.countries[id].energy_capacity.into(),
                *n,
                "Power supply, below".into(),
            ),
            C::Rank(n) => {
                let rank = 1 + self
                    .power_ranking(content)
                    .iter()
                    .position(|s| &s.country == id)
                    .unwrap_or(0) as i64;
                FocusCheck {
                    text: "Place among the powers, at worst".into(),
                    met: rank <= *n,
                    progress: Some((rank, *n)),
                }
            }
            C::Year(y) => {
                let now: i64 = date(self.day)[..4].parse().unwrap_or(2000);
                yes(now >= i64::from(*y), format!("The year {y} or later"))
            }
            C::Quiet(place, n) => {
                let f = state.statecraft.flashpoint(*place);
                let settled = f.is_some_and(Flashpoint::is_settled);
                let mut c = most(
                    f.map_or(0, |f| f.heat.into()),
                    *n,
                    format!("Heat in the dispute, below: {}", place.info().name),
                );
                c.met |= settled;
                c
            }
            C::Hot(place, n) => least(
                state
                    .statecraft
                    .flashpoint(*place)
                    .map_or(0, |f| f.heat.into()),
                *n,
                format!("Heat in the dispute: {}", place.info().name),
            ),
            C::PriceCrash => yes(
                self.bubble_felt(id),
                "A crash of share or house prices, or a warning of one".into(),
            ),
            C::Troubled(codes, n) => {
                let now = |code: &&str| state.minors.get(*code).map(|m| i64::from(m.stability));
                let names: Vec<_> = codes.iter().map(|code| who(code)).collect();
                most(
                    codes.iter().filter_map(now).min().unwrap_or(100),
                    *n,
                    format!("Lowest stability of {}, below", names.join(", ")),
                )
            }
            C::TensionBelow(n) => most(state.tension.into(), *n, "World tension below".into()),
            C::TensionAbove(n) => least(state.tension.into(), *n, "World tension".into()),
            C::InfamyBelow(n) => most(self.infamy(id).into(), *n, "Infamy below".into()),
            C::Forces(n) => least(
                nation.total_force().into(),
                *n,
                "Strength of the armed forces".into(),
            ),
            C::Schooled(n) => least(
                state.theatre.command(id).map_or(0, |c| c.steps.into()),
                *n,
                "Steps in one military doctrine".into(),
            ),
            C::Service(branch, n) => least(
                self.branch_level(id, *branch).into(),
                *n,
                format!("Secret service: {}", branch.label().to_lowercase()),
            ),
            C::NoSanctions => yes(
                state.trade.against(id).next().is_none(),
                "No sanctions against you".into(),
            ),
            C::Sanctioned => yes(
                state.trade.against(id).next().is_some(),
                "Sanctions against you".into(),
            ),
            C::Finished(n) => least(nation.completed.len() as i64, *n, "Finished focuses".into()),
            C::Makes(good, n) => least(
                self.focus_home_share(id, good),
                *n,
                format!("Made at home, % of the {} used", good_name(good)),
            ),
            C::Buys(good, n) => {
                let r = self.focus_good(id, good);
                let now = r.imports * 100 / r.used().max(1);
                least(
                    now,
                    *n,
                    format!("Imported, % of the {} used", good_name(good)),
                )
            }
            C::Sells(good, n) => {
                let now = self.focus_export_share(id, good);
                least(
                    now,
                    *n,
                    format!("Share of {} in all exports, %", good_name(good)),
                )
            }
            C::Folk(what, n) => least(self.focus_folk_share(id, *what), *n, what.label().into()),
            C::FolkBelow(what, n) => {
                let now = self.focus_folk_share(id, *what);
                FocusCheck {
                    text: format!("{}, at most", what.label()),
                    met: now <= *n,
                    progress: Some((now, *n)),
                }
            }
            C::Relies(group, n) => {
                let (share, seller) = self.focus_seller(content, id, *group);
                least(share, *n, seller_text(content, *group, seller, false))
            }
            C::ReliesBelow(group, n) => {
                let (share, seller) = self.focus_seller(content, id, *group);
                most(share, *n, seller_text(content, *group, seller, true))
            }
            C::Majority => yes(
                self.mandate(id).is_some_and(|m| m.majority()),
                "The government has a majority in every house that must agree".into(),
            ),
            C::ClearWin => yes(
                (self.mandate(id)).is_some_and(|m| m.clear_until.is_some()),
                "A clear election win in the last two years".into(),
            ),
            C::PlansEconomy => yes(self.plans_economy(id), "The state plans the economy".into()),
            C::Met(aim, n) => {
                let met = self.state_plan(id).and_then(|p| p.met.get(aim));
                least(
                    met.map_or(0, |n| i64::from(*n)),
                    *n,
                    format!("Targets met in state plans: {}", aim.label().to_lowercase()),
                )
            }
            C::Missed(aim) => yes(
                self.state_plan(id)
                    .is_some_and(|p| p.missed.contains_key(aim)),
                format!(
                    "A target missed in a state plan: {}",
                    aim.label().to_lowercase()
                ),
            ),
            C::Refused(good) => {
                let by = self.focus_refuses(id, Some(*good));
                let who = by.map_or("Another power".into(), |c| {
                    super::name(content, c).to_owned()
                });
                yes(
                    by.is_some(),
                    format!("{who} refuses to sell you {}", good.lower()),
                )
            }
            C::Runs(kind, n) => least(
                self.focus_staff(id, kind),
                *n,
                format!("Thousands at work in {}", kind_name(kind)),
            ),
            C::Any(list) => {
                let checks: Vec<_> = list
                    .iter()
                    .map(|c| self.focus_check(content, id, c))
                    .collect();
                yes(
                    checks.iter().any(|c| c.met),
                    checks
                        .iter()
                        .map(FocusCheck::line)
                        .collect::<Vec<_>>()
                        .join(", or "),
                )
            }
        }
    }
}
/// The name of a good in the middle of a sentence.
pub(super) fn good_name(good: &str) -> String {
    let t = eco_table();
    t.good(good)
        .map_or_else(|| good.to_string(), |g| low(&t.goods[g].name))
}
/// The name of a kind of building in the middle of a sentence.
pub(super) fn kind_name(kind: &str) -> String {
    let t = eco_table();
    t.kind(kind)
        .map_or_else(|| kind.to_string(), |k| low(&t.kinds[k].name))
}
fn low(name: &str) -> String {
    let mut letters = name.chars();
    letters
        .next()
        .map_or_else(String::new, |f| f.to_lowercase().chain(letters).collect())
}
fn seller_text(content: &Content, group: Good, seller: Option<CountryId>, below: bool) -> String {
    let least = if below { ", below" } else { "" };
    match seller {
        Some(s) => format!(
            "Largest seller of {} is {}, % of use{least}",
            group.lower(),
            crate::strategy::views::with_articles(&name(content, &s))
        ),
        None => format!("Largest seller of {}, % of use{least}", group.lower()),
    }
}
impl World {
    fn focus_good(&self, id: &CountryId, good: &str) -> EcoGoodReport {
        eco_table()
            .good(good)
            .map(|g| self.st().economy.good_report(&id.0, g))
            .unwrap_or_default()
    }
    /// Public debt in percent of a year's output.
    pub(super) fn focus_debt(&self, content: &Content, id: &CountryId) -> i64 {
        self.countries[id].debt.0 * 100 / self.gdp(content, id).max(1)
    }
    /// What a country makes of a good, in percent of what it uses.
    pub(super) fn focus_home_share(&self, id: &CountryId, good: &str) -> i64 {
        let r = self.focus_good(id, good);
        r.made() * 100 / r.used().max(1)
    }
    /// Thousands of people at work in a kind of building.
    pub(super) fn focus_staff(&self, id: &CountryId, kind: &str) -> i64 {
        let at = eco_table().kind(kind);
        (self.st().economy.places_of(&id.0))
            .filter_map(|p| p.building(at?))
            .map(|b| b.staff)
            .sum::<i64>()
            / 1000
    }
    /// Percent of the value of all exports that one good makes up.
    pub(super) fn focus_export_share(&self, id: &CountryId, good: &str) -> i64 {
        let e = &self.st().economy;
        let (Some(land), Some(g)) = (e.lands.get(&id.0), eco_table().good(good)) else {
            return 0;
        };
        let all: i64 = land.exports.iter().sum();
        land.exports[g] * 100 / all.max(1)
    }
    /// The power that provides most of a group of goods, and its percent of the use.
    fn focus_seller(
        &self,
        content: &Content,
        id: &CountryId,
        group: Good,
    ) -> (i64, Option<CountryId>) {
        let Some(n) = self.national_industry(id) else {
            return (0, None);
        };
        let k = group.index();
        let need = n.need[k].max(1);
        let best = (self.suppliers(content, id, group).into_iter())
            .filter_map(|s| match s.origin {
                Origin::Power(seller) => {
                    Some((i64::from(s.share) * n.imported[k].min(need) / need, seller))
                }
                _ => None,
            })
            .max_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
        best.map_or((0, None), |(share, seller)| (share / 10, Some(seller)))
    }
}
impl FocusCheck {
    /// "Public approval 60 (now 54)".
    pub fn line(&self) -> String {
        match self.progress {
            Some((now, goal)) => format!("{} {goal} (now {now})", self.text),
            None => self.text.clone(),
        }
    }
}
