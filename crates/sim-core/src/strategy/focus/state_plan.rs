//! Plans of the state: every five years a government that steers its economy sets two or three
//! targets and is judged by them.
//!
//! Any country has them that lives under a command economy, or under a ruling party that guides
//! the market. The goods and the figures come from its own economy. Nothing here knows a country
//! by name. Periods begin in years that end in 1 and 6, as they did in several planned
//! economies; what is asked, given and lost is game design.
use super::*;
use crate::strategy::economy::{EcoState, eco_table};
use crate::strategy::politics::{LawCategory, years_after};

/// Most targets of one plan, and how many officials set where the government names none.
pub const STATE_TARGETS: usize = 3;
const USUAL_TARGETS: usize = 2;
/// Influence for one target, and for the third.
const TARGET_PRICE: i32 = 10;
const THIRD_PRICE: i32 = 25;
/// Days before the end of a plan in which the next is written.
const DRAFTING: u32 = 365;
/// Years of the longest first plan: one that begins a year before the usual day.
const LONGEST: u32 = 6;
/// Source of what the running targets ask of the country.
const BURDEN: &str = "Targets of the state plan";

simple_enum!(
    /// What a target asks for.
    StateAim {
        Trade => "Sales abroad",
        Industry => "Heavy industry",
        Supply => "Self-supply",
        Interior => "Poorer provinces",
        Science => "Science",
        Living => "Standard of living",
    }
);
impl StateAim {
    pub fn icon(self) -> &'static str {
        match self {
            Self::Trade => "globe",
            Self::Industry => "factory",
            Self::Supply => "lock",
            Self::Interior => "mountains",
            Self::Science => "flask",
            Self::Living => "users",
        }
    }
    /// The wing that asked for it, and the one that gains if it is missed.
    pub fn wings(self) -> (Wing, Wing) {
        match self {
            Self::Trade | Self::Science => (Wing::Reform, Wing::OldGuard),
            Self::Industry | Self::Supply => (Wing::OldGuard, Wing::Reform),
            Self::Interior => (Wing::Centre, Wing::OldGuard),
            Self::Living => (Wing::Centre, Wing::Reform),
        }
    }
    /// What the country does without while the target stands.
    pub fn burden(self) -> &'static [(EffectKind, i32)] {
        match self {
            Self::Trade => &[(EffectKind::InfluenceGain, -3)],
            Self::Industry => &[(EffectKind::PublicMood, -1)],
            Self::Supply => &[(EffectKind::Income, -5)],
            Self::Interior => &[(EffectKind::Income, -6)],
            Self::Science => &[(EffectKind::Income, -4)],
            Self::Living => &[(EffectKind::Production, -1)],
        }
    }
    /// Where the money for building goes while it stands.
    pub fn pulls(self) -> &'static [(FocusPull, i32)] {
        match self {
            Self::Trade => &[(FocusPull::Light, 150)],
            Self::Industry => &[(FocusPull::Heavy, 150)],
            Self::Supply => &[(FocusPull::Heavy, 75), (FocusPull::Homes, 75)],
            Self::Interior => &[(FocusPull::Poorer, 150)],
            Self::Science => &[(FocusPull::Learned, 150)],
            Self::Living => &[(FocusPull::Homes, 150)],
        }
    }
    pub fn met(self) -> &'static [FocusReward] {
        use EffectKind as E;
        use FocusReward as R;
        match self {
            Self::Trade => &[
                R::Gain(E::Income, 4),
                R::Gain(E::Prestige, 2),
                R::Wing(Wing::Reform, 7),
            ],
            Self::Industry => &[
                R::Gain(E::Production, 2),
                R::Gain(E::Prestige, 2),
                R::Wing(Wing::OldGuard, 7),
            ],
            Self::Supply => &[
                R::Gain(E::Procurement, 4),
                R::Loyalty(4),
                R::Wing(Wing::OldGuard, 7),
            ],
            Self::Interior => &[R::Unrest(-4), R::Legitimacy(4), R::Wing(Wing::Centre, 7)],
            Self::Science => &[
                R::Gain(E::Research, 3),
                R::Gain(E::Prestige, 2),
                R::Wing(Wing::Reform, 7),
            ],
            Self::Living => &[
                R::Gain(E::Approval, 5),
                R::Legitimacy(4),
                R::Wing(Wing::Centre, 7),
            ],
        }
    }
    pub fn missed(self) -> &'static [FocusReward] {
        use EffectKind as E;
        use FocusReward as R;
        const fn cost(wing: Wing) -> [FocusReward; 3] {
            [R::Gain(E::Prestige, -3), R::Loyalty(-3), R::Wing(wing, 8)]
        }
        match self.wings().1 {
            Wing::Reform => const { &cost(Wing::Reform) },
            Wing::Centre => const { &cost(Wing::Centre) },
            Wing::OldGuard => const { &cost(Wing::OldGuard) },
        }
    }
}
/// The year after the last of a first plan that begins in this one. Plans end with the years that
/// end in 5 and 0, and a first one lasts two years at least.
fn first_end(begins: u16) -> u16 {
    (begins + 2..).find(|y| y % 5 == 1).expect("a year")
}
/// One target of a running plan.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StateTarget {
    pub aim: StateAim,
    /// The good it is about, where it is about one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub good: Option<String>,
    /// The measure on the day it was set, and what it should be on the last.
    pub from: i64,
    pub goal: i64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StatePlan {
    pub begins: CampaignDay,
    pub ends: CampaignDay,
    /// Empty until the first plan begins.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub targets: Vec<StateTarget>,
    /// What the government wants in the next plan.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub draft: Vec<StateAim>,
    /// Targets met and missed in all plans so far.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub met: BTreeMap<StateAim, u32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub missed: BTreeMap<StateAim, u32>,
}
/// A target as it stands today.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateTargetView {
    pub aim: StateAim,
    pub text: String,
    pub from: i64,
    pub now: i64,
    pub goal: i64,
}
fn first_of(year: u16) -> CampaignDay {
    years_after(CampaignDay::new(0), year - 2000)
}
fn year_of(day: CampaignDay) -> u16 {
    crate::date(day)[..4].parse().expect("a year")
}
/// The good of a group of buildings that counts most by a measure.
fn most(measure: impl Fn(usize) -> i64) -> Option<usize> {
    let goods = 0..eco_table().goods.len();
    let (much, g) = goods.map(|g| (measure(g), std::cmp::Reverse(g))).max()?;
    (much > 0).then_some(g.0)
}
/// The third of the provinces where the least is made for each person.
fn poorer(e: &EcoState, id: &str) -> Vec<String> {
    let mut all: Vec<_> = (e.places_of(id))
        .map(|p| {
            let made = province_profile(&p.id).map_or(0, |f| {
                i64::from(f.economy) * 1000 / i64::from(f.people).max(1)
            });
            (made, p.id.clone())
        })
        .collect();
    all.sort();
    let part = all.len() / 3;
    all.into_iter().take(part).map(|(_, id)| id).collect()
}

impl World {
    /// Whether the state sets targets for the economy of this country.
    pub fn plans_economy(&self, id: &CountryId) -> bool {
        match self.law_in_force(id, LawCategory::Economy) {
            Statute::CommandEconomy => true,
            Statute::GuidedMarket => self.polity(id).regime == Regime::SingleParty,
            _ => false,
        }
    }
    /// Whether a state plan from a save can be used.
    pub(super) fn state_plan_sound(&self, id: &CountryId) -> bool {
        let Some(p) = self.state_plan(id) else {
            return true;
        };
        let once = |list: Vec<StateAim>| {
            list.len() <= STATE_TARGETS && list.iter().collect::<BTreeSet<_>>().len() == list.len()
        };
        p.begins < p.ends
            && p.ends.units() - p.begins.units() <= LONGEST * 366
            && once(p.draft.clone())
            && once(p.targets.iter().map(|t| t.aim).collect())
            && p.targets.iter().all(|t| {
                let about_good = matches!(t.aim, StateAim::Industry | StateAim::Supply);
                let known = |g: &String| eco_table().good(g).is_some();
                t.good.is_some() == about_good
                    && t.good.as_ref().is_none_or(known)
                    && 0 < t.from
                    && t.from < t.goal
            })
    }
    pub fn state_plan(&self, id: &CountryId) -> Option<&StatePlan> {
        self.focus_record(id)?.plan.as_ref()
    }
    /// Whether the targets of the next plan can be set today.
    pub fn state_plan_drafting(&self, id: &CountryId) -> bool {
        self.plans_economy(id)
            && (self.state_plan(id)).is_some_and(|p| {
                p.targets.is_empty() || self.day.units() + DRAFTING >= p.ends.units()
            })
    }
    /// What a target would ask for if it were set today. Nothing where the country has nothing
    /// to measure.
    fn state_target(&self, id: &CountryId, aim: StateAim) -> Option<StateTarget> {
        let e = &self.st().economy;
        let table = eco_table();
        let good = match aim {
            StateAim::Industry => {
                let made = |g: usize| {
                    let heavy = table.goods[g].traded && table.goods[g].group == "industrial";
                    let works = table
                        .kinds
                        .iter()
                        .any(|k| k.main == g && k.category == "industry");
                    if !heavy || !works {
                        return 0;
                    }
                    e.good_report(&id.0, g).made()
                };
                Some(most(made)?)
            }
            StateAim::Supply => {
                let bought = |g: usize| {
                    let worked = table
                        .kinds
                        .iter()
                        .any(|k| k.main == g && k.category == "industry");
                    if !table.goods[g].traded || !worked {
                        return 0;
                    }
                    let r = e.good_report(&id.0, g);
                    let made = r.made();
                    // Only what the country makes already can be made in greater numbers soon.
                    if made * 10 < r.used() || made >= r.used() {
                        return 0;
                    }
                    r.imports
                };
                Some(most(bought)?)
            }
            _ => None,
        };
        let good = good.map(|g| table.goods[g].id.clone());
        let from = self.state_measure(id, aim, good.as_deref());
        if from <= 0 {
            return None;
        }
        let more = |percent: i64| from + (from * percent / 100).max(1);
        let goal = match aim {
            StateAim::Trade => more(TRADE_MORE),
            StateAim::Industry => more(INDUSTRY_MORE),
            StateAim::Supply => from + SUPPLY_MORE,
            StateAim::Interior => more(INTERIOR_MORE),
            StateAim::Science => from + SCIENCE_MORE,
            StateAim::Living => more(LIVING_MORE),
        };
        Some(StateTarget {
            aim,
            good,
            from,
            goal,
        })
    }
    fn state_measure(&self, id: &CountryId, aim: StateAim, good: Option<&str>) -> i64 {
        let e = &self.st().economy;
        let Some(land) = e.lands.get(&id.0) else {
            return 0;
        };
        let report = || {
            let g = good.and_then(|g| eco_table().good(g));
            g.map(|g| e.good_report(&id.0, g)).unwrap_or_default()
        };
        match aim {
            StateAim::Trade => land.exports.iter().sum(),
            StateAim::Industry => report().made(),
            StateAim::Supply => {
                let r = report();
                r.made() * 100 / r.used().max(1)
            }
            StateAim::Interior => {
                let poor = poorer(e, &id.0);
                let there = e.places_of(&id.0).filter(|p| poor.contains(&p.id));
                let works = there.flat_map(|p| &p.buildings);
                works
                    .filter(|b| b.info().category != "subsistence")
                    .map(|b| b.staff)
                    .sum()
            }
            StateAim::Science => self
                .national_industry(id)
                .map_or(0, |n| n.research.known.len() as i64),
            StateAim::Living => e.books.get(&id.0).map_or(0, |b| b.used_to),
        }
    }
    fn state_target_view(&self, id: &CountryId, t: &StateTarget) -> StateTargetView {
        let name = |g: &str| {
            let name = eco_table().good(g).map(|g| &eco_table().goods[g].name);
            name.map_or(String::new(), |n| n.to_lowercase())
        };
        let good = t.good.as_deref().map(name).unwrap_or_default();
        let more = (t.goal - t.from) * 100 / t.from.max(1);
        let text = match t.aim {
            StateAim::Trade => format!("Sell {more}% more abroad"),
            StateAim::Industry => format!("Make {more}% more {good}"),
            StateAim::Supply => format!("Make {}% of the {good} used at home", t.goal),
            StateAim::Interior => format!("{more}% more posts in the poorer provinces"),
            StateAim::Science => format!("Master {} more technologies", t.goal - t.from),
            StateAim::Living => format!("Homes buy {more}% more"),
        };
        StateTargetView {
            aim: t.aim,
            text,
            from: t.from,
            now: self.state_measure(id, t.aim, t.good.as_deref()),
            goal: t.goal,
        }
    }
    /// The targets of the running plan with their figures of today.
    pub fn state_targets(&self, id: &CountryId) -> Vec<StateTargetView> {
        let plan = self.state_plan(id).into_iter();
        plan.flat_map(|p| &p.targets)
            .map(|t| self.state_target_view(id, t))
            .collect()
    }
    /// What the next plan could ask for, as it would read today.
    pub fn state_choices(&self, id: &CountryId) -> Vec<StateTargetView> {
        if !self.state_plan_drafting(id) {
            return vec![];
        }
        StateAim::ALL
            .iter()
            .filter_map(|aim| self.state_target(id, *aim))
            .map(|t| self.state_target_view(id, &t))
            .collect()
    }

    // ---- Orders --------------------------------------------------------------------

    pub(super) fn state_target_terms(
        &self,
        content: &Content,
        id: &CountryId,
        aim: StateAim,
        set: bool,
    ) -> Result<Quote, String> {
        let plan = (self.state_plan(id))
            .filter(|_| self.plans_economy(id))
            .ok_or("The state sets no targets for the economy here.")?;
        if !self.state_plan_drafting(id) {
            return Err(format!(
                "The next plan is written in the last year of this one, from {}.",
                spelled(CampaignDay::new(plan.ends.units() - DRAFTING))
            ));
        }
        let mut q = Quote::default();
        let there = plan.draft.contains(&aim);
        if !set {
            if !there {
                return Err("It is not in the draft.".into());
            }
            q.lines
                .push("Leaves the draft; the influence is spent".into());
            return Ok(q);
        }
        if there {
            return Err("It is in the draft already.".into());
        }
        if plan.draft.len() >= STATE_TARGETS {
            return Err(format!("A plan holds {STATE_TARGETS} targets at most."));
        }
        let target = self
            .state_target(id, aim)
            .ok_or("There is nothing to measure here.")?;
        q.influence = if plan.draft.len() + 1 == STATE_TARGETS {
            THIRD_PRICE
        } else {
            TARGET_PRICE
        };
        let view = self.state_target_view(id, &target);
        q.lines.push(format!("Within five years: {}", view.text));
        let telling = |list: &[FocusReward]| -> String {
            let lines = list.iter();
            let lines = lines.map(|r| self.focus_reward_text(content, id, r));
            lines.collect::<Vec<_>>().join(", ")
        };
        let burden: Vec<_> = (aim.burden().iter())
            .map(|(k, v)| self.focus_reward_text(content, id, &FocusReward::Gain(*k, *v)))
            .chain(aim.pulls().iter().map(pull_text))
            .collect();
        q.lines
            .push(format!("While it stands: {}", burden.join(", ")));
        q.lines.push(format!("If met: {}", telling(aim.met())));
        q.lines
            .push(format!("If missed: {}", telling(aim.missed())));
        Ok(q)
    }
    pub(super) fn state_target_apply(&mut self, id: &CountryId, aim: StateAim, set: bool) {
        let Some(plan) = self.focus_record_mut(id).plan.as_mut() else {
            return;
        };
        if set {
            plan.draft.push(aim);
        } else {
            plan.draft.retain(|a| *a != aim);
        }
        let what = if set { "takes in" } else { "drops" };
        let aim = aim.label().to_lowercase();
        self.event(
            id,
            false,
            format!("The draft of the state plan {what} a target: {aim}."),
        );
    }
    /// A government that the player does not lead writes its own draft, one target at a time.
    pub(super) fn state_plan_ai(&mut self, content: &Content, id: &CountryId) {
        if !self.state_plan_drafting(id) {
            return;
        }
        let Some(plan) = self.state_plan(id) else {
            return;
        };
        if plan.draft.len() >= USUAL_TARGETS {
            return;
        }
        let period = plan.ends.units();
        let polity = self.polity(id);
        let factions = polity
            .party(&self.countries[id].ruling_party)
            .map(|p| &p.factions);
        let weight = |wing: Wing| {
            let f = factions.and_then(|f| f.iter().find(|f| f.wing == wing));
            f.map_or(30, |f| f.weight)
        };
        let unrest = polity.unrest;
        let taste = |aim: StateAim| {
            let need = match aim {
                StateAim::Interior | StateAim::Living => unrest / 2,
                StateAim::Supply if self.focus_denied(id, None) => 30,
                _ => 0,
            };
            let mood = self.roll(&format!("state-aim:{}:{period}:{aim:?}", id.0), 40);
            weight(aim.wings().0) + need + mood
        };
        let choice = (StateAim::ALL.iter())
            .filter(|a| !plan.draft.contains(a) && self.state_target(id, **a).is_some())
            .max_by_key(|a| taste(**a));
        if let Some(aim) = choice.copied() {
            self.ai_order(
                content,
                id,
                StrategyAction::Focus(FocusOrder::Aim { aim, set: true }),
            );
        }
    }

    // ---- The calendar ---------------------------------------------------------------

    /// Looks whether the state plans here at all, and whether a plan begins or ends today.
    pub(super) fn state_plan_daily(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        let own = id == &self.player;
        let look = day.units().is_multiple_of(10);
        let due = self
            .state_plan(id)
            .is_some_and(|p| day == p.ends || p.targets.is_empty() && day >= p.begins);
        if !look && !due {
            return;
        }
        if !self.plans_economy(id) {
            let record = self.focus_record_mut(id);
            // What was met and missed is remembered, should the planners return.
            let was = record.plan.as_mut().map(|p| {
                p.draft.clear();
                std::mem::take(&mut p.targets)
            });
            if was.is_some_and(|targets| !targets.is_empty()) {
                self.state_burden(id, &[]);
                self.event(
                    id,
                    own,
                    "The planning office closes. The targets of the state plan no longer bind.",
                );
            }
            return;
        }
        let next = year_of(day) + 1;
        let stale = |p: &StatePlan| p.targets.is_empty() && day.units() > p.begins.units() + 10;
        if self.state_plan(id).is_none_or(stale) {
            let ends = first_end(next);
            let plan = &mut self.focus_record_mut(id).plan;
            let old = plan.take();
            let (met, missed) = old.map_or_else(Default::default, |p| (p.met, p.missed));
            *plan = Some(StatePlan {
                begins: first_of(next),
                ends: first_of(ends),
                targets: vec![],
                draft: vec![],
                met,
                missed,
            });
            let last = ends - 1;
            self.event(
                id,
                own,
                format!("Officials draw up the state plan for {next} to {last}. Its targets can be set until the end of the year."),
            );
            return;
        }
        if !due {
            return;
        }
        if self.state_plan(id).is_some_and(|p| day == p.ends) {
            self.state_plan_judged(content, id);
            let year = year_of(day);
            if let Some(p) = self.focus_record_mut(id).plan.as_mut() {
                (p.begins, p.ends) = (day, first_of(year + 5));
            }
        }
        self.state_plan_begins(id);
    }
    fn state_plan_judged(&mut self, content: &Content, id: &CountryId) {
        let own = id == &self.player;
        let views = self.state_targets(id);
        let mut told = vec![];
        for v in views {
            let met = v.now >= v.goal;
            if let Some(p) = self.focus_record_mut(id).plan.as_mut() {
                let list = if met { &mut p.met } else { &mut p.missed };
                *list.entry(v.aim).or_default() += 1;
            }
            let rewards = if met { v.aim.met() } else { v.aim.missed() };
            for r in rewards {
                let _ = self.focus_deliver(content, id, "The state plan", r);
            }
            let verb = if met { "met" } else { "missed" };
            told.push(format!("{verb}: {}", v.text));
        }
        if !told.is_empty() {
            self.event(
                id,
                own,
                format!("The state plan ends. Targets {}.", told.join("; ")),
            );
        }
    }
    fn state_plan_begins(&mut self, id: &CountryId) {
        let own = id == &self.player;
        let mut aims = self
            .focus_record_mut(id)
            .plan
            .as_mut()
            .map(|p| std::mem::take(&mut p.draft))
            .unwrap_or_default();
        if aims.is_empty() {
            // Officials take what the last plan missed, and then the usual.
            let missed = |a: &StateAim| {
                let p = self.state_plan(id);
                p.and_then(|p| p.missed.get(a)).copied().unwrap_or(0)
            };
            let mut list: Vec<_> = StateAim::ALL.to_vec();
            list.sort_by_key(|a| std::cmp::Reverse(missed(a)));
            aims = (list.into_iter())
                .filter(|a| self.state_target(id, *a).is_some())
                .take(USUAL_TARGETS)
                .collect();
        }
        let targets: Vec<_> = aims
            .iter()
            .filter_map(|a| self.state_target(id, *a))
            .collect();
        let told: Vec<_> = targets
            .iter()
            .map(|t| self.state_target_view(id, t).text)
            .collect();
        self.state_burden(id, &aims);
        let Some(p) = self.focus_record_mut(id).plan.as_mut() else {
            return;
        };
        p.targets = targets;
        let last = year_of(p.ends) - 1;
        self.event(
            id,
            own,
            format!("A state plan until {last}: {}.", told.join("; ")),
        );
    }
    /// The running targets ask something of the country, and nothing more when they end.
    fn state_burden(&mut self, id: &CountryId, aims: &[StateAim]) {
        let mut sums: BTreeMap<EffectKind, i32> = BTreeMap::new();
        for (kind, _) in StateAim::ALL.iter().flat_map(|a| a.burden()) {
            sums.insert(*kind, 0);
        }
        for (kind, v) in aims.iter().flat_map(|a| a.burden()) {
            *sums.entry(*kind).or_default() += v;
        }
        for (kind, v) in sums {
            self.nation_mut(id).set_modifier(BURDEN, kind, v);
        }
    }
    /// Whether another power that sells much of a group of goods refuses to sell it here, or any
    /// group at all.
    pub(super) fn focus_denied(&self, id: &CountryId, good: Option<Good>) -> bool {
        self.focus_refuses(id, good).is_some()
    }
    pub(super) fn focus_refuses(&self, id: &CountryId, good: Option<Good>) -> Option<&CountryId> {
        let s = self.st();
        let asked = |g: Good| good.is_none_or(|x| x == g);
        let barred = s
            .trade
            .sanctions
            .iter()
            .filter(|c| &c.target == id)
            .find(|c| {
                let goods = Good::ALL.iter().filter(|g| asked(**g));
                goods
                    .clone()
                    .any(|g| s.trade.denial(&c.by, id, *g) >= REFUSED)
            });
        let embargo = || {
            let all = s.industry.nations.iter();
            all.filter(|(_, n)| {
                let here = n
                    .embargoes
                    .iter()
                    .filter(|e| &e.target == id && asked(e.good));
                here.clone().next().is_some()
            })
            .map(|(by, _)| by)
            .next()
        };
        barred.map(|c| &c.by).or_else(embargo)
    }
}
/// Thousandths of a trade that a government has to stop before it counts as refused.
const REFUSED: i64 = 300;
/// What five years should bring. AUTHORED, a little above what the economies do by themselves.
const TRADE_MORE: i64 = 25;
const INDUSTRY_MORE: i64 = 25;
const SUPPLY_MORE: i64 = 8;
const INTERIOR_MORE: i64 = 12;
const SCIENCE_MORE: i64 = 10;
const LIVING_MORE: i64 = 15;

#[cfg(test)]
mod tests {
    use super::*;

    fn opening(player: &str) -> (Content, World) {
        let content = Content::grand_strategy_world().unwrap();
        let world = World::new(&content, CountryId(player.into()), 2000).unwrap();
        (content, world)
    }
    /// Numbers behind the goals above. `cargo test --release -p sim-core --lib what_five_years
    /// -- --ignored --nocapture`
    #[test]
    #[ignore = "plays eleven years"]
    fn what_five_years_bring() {
        let (content, mut world) = opening("GBR");
        let ids: Vec<_> = content.countries.iter().map(|c| c.id.clone()).collect();
        for _ in 0..132 {
            for _ in 0..6 {
                let before: Vec<_> = ids.iter().map(|id| world.state_targets(id)).collect();
                let was: Vec<_> = (ids.iter())
                    .map(|id| world.state_plan(id).cloned())
                    .collect();
                world.advance(&content, DaySpan::new(5)).unwrap();
                for (i, id) in ids.iter().enumerate() {
                    let now = world.state_plan(id);
                    if now.map(|p| p.begins) != was[i].as_ref().map(|p| p.begins) {
                        for v in &before[i] {
                            let done = v.now >= v.goal;
                            println!(
                                "{}\t{}\t{:?}\t{}\t{}\t{}\t{done}\t{}",
                                id.0,
                                crate::date(world.day),
                                v.aim,
                                v.from,
                                v.now,
                                v.goal,
                                v.text
                            );
                        }
                    }
                }
            }
        }
        for id in &ids {
            if let Some(p) = world.state_plan(id) {
                println!("PLAN {} {:?}", id.0, p);
            }
        }
    }
    /// A country can turn to planning in any year, and its plan can be saved.
    #[test]
    fn a_first_plan_fits_the_calendar() {
        for begins in 2001..2031 {
            let years = first_end(begins) - begins;
            assert!(
                (2..=LONGEST).contains(&u32::from(years)),
                "{begins}: {years}"
            );
        }
        let (_, mut world) = opening("LAO");
        let me = world.player.clone();
        let plan = world.state_plan(&me).cloned().unwrap_or(StatePlan {
            begins: first_of(2005),
            ends: first_of(first_end(2005)),
            targets: vec![],
            draft: vec![],
            met: BTreeMap::new(),
            missed: BTreeMap::new(),
        });
        for begins in 2001..2031 {
            let (begins, ends) = (first_of(begins), first_of(first_end(begins)));
            let plan = StatePlan {
                begins,
                ends,
                ..plan.clone()
            };
            world.focus_record_mut(&me).plan = Some(plan);
            assert!(world.state_plan_sound(&me), "{begins:?}");
        }
    }
    /// Every aim pays the wing that asked for it when it is met, and the other when it is not.
    #[test]
    fn a_plan_is_judged_by_its_targets() {
        let (content, mut world) = opening("LAO");
        let me = world.player.clone();
        world.advance(&content, DaySpan::new(12)).unwrap();
        let weight = |w: &World, wing: Wing| {
            let party = &w.countries[&me].ruling_party;
            let factions = &w.polity(&me).party(party).unwrap().factions;
            factions.iter().find(|f| f.wing == wing).unwrap().weight
        };
        for aim in [StateAim::Trade, StateAim::Living] {
            for met in [true, false] {
                let mut w = world.clone();
                let mut target = w.state_target(&me, aim).unwrap();
                let ends = CampaignDay::new(w.day.units() + 1);
                let now = target.from;
                (target.from, target.goal) = if met { (1, 2) } else { (now, now * 9) };
                let begins = w.day;
                let plan = w.focus_record_mut(&me).plan.as_mut().unwrap();
                (plan.begins, plan.ends) = (begins, ends);
                plan.targets = vec![target];
                w.validate(&content).unwrap();
                let before = aim.wings();
                let was = [weight(&w, before.0), weight(&w, before.1)];
                w.state_plan_judged(&content, &me);
                let is = [weight(&w, before.0), weight(&w, before.1)];
                assert_eq!(is[0] > was[0], met, "{aim:?}");
                assert_eq!(is[1] > was[1], !met, "{aim:?}");
                let check = |c| w.focus_check(&content, &me, &c).met;
                assert_eq!(check(FocusCondition::Met(aim, 1)), met);
                assert_eq!(check(FocusCondition::Missed(aim)), !met);
                // The next plan begins on the same day and runs five years.
                w.advance(&content, DaySpan::new(1)).unwrap();
                let plan = w.state_plan(&me).unwrap();
                assert_eq!(plan.begins, ends);
                assert!(!plan.targets.is_empty());
            }
        }
    }
    /// A country that frees its economy loses the plan, and one that plans again remembers.
    #[test]
    fn a_plan_ends_with_the_planned_economy() {
        let (content, mut world) = opening("LAO");
        let me = world.player.clone();
        world.advance(&content, DaySpan::new(400)).unwrap();
        let burden = |w: &World| {
            let list = &w.nation(&me).modifiers;
            list.iter().any(|m| m.source == BURDEN)
        };
        assert!(!world.state_plan(&me).unwrap().targets.is_empty());
        assert!(burden(&world));
        let steered = |w: &World| w.st().economy.lands[&me.0].pull.is_some();
        assert!(steered(&world) && !world.focus_pulls(&me).is_empty());
        let plan = world.focus_record_mut(&me).plan.as_mut().unwrap();
        plan.met.insert(StateAim::Trade, 1);
        let free = Statute::FreeMarket;
        world
            .polity_mut(&me)
            .laws
            .insert(LawCategory::Economy, free);
        world.advance(&content, DaySpan::new(36)).unwrap();
        assert!(world.state_targets(&me).is_empty());
        assert!(!burden(&world));
        // No draft can be paid for that nobody will carry out.
        assert!(world.state_choices(&me).is_empty());
        let aim = FocusOrder::Aim {
            aim: StateAim::Trade,
            set: true,
        };
        let order = StrategyAction::Focus(aim);
        assert!(world.strategy_terms(&content, &me, &order).is_err());
        assert!(!steered(&world) && world.focus_pulls(&me).is_empty());
        let met = FocusCondition::Met(StateAim::Trade, 1);
        assert!(world.focus_check(&content, &me, &met).met);
        let command = Statute::CommandEconomy;
        world
            .polity_mut(&me)
            .laws
            .insert(LawCategory::Economy, command);
        world.advance(&content, DaySpan::new(10)).unwrap();
        let plan = world.state_plan(&me).unwrap();
        assert!(plan.begins > world.day && plan.met[&StateAim::Trade] == 1);
    }
    #[test]
    fn planned_economies_and_no_others_set_targets() {
        let (content, mut world) = opening("GBR");
        world.advance(&content, DaySpan::new(12)).unwrap();
        let mut planners = vec![];
        for c in &content.countries {
            let planned = world.plans_economy(&c.id);
            assert_eq!(world.state_plan(&c.id).is_some(), planned, "{:?}", c.id);
            if !planned {
                continue;
            }
            planners.push(c.id.0.clone());
            let choices = world.state_choices(&c.id);
            // A small country may have nothing in one field, never too little for a plan.
            assert!(choices.len() >= STATE_TARGETS, "{:?}: {choices:?}", c.id);
            for v in choices {
                assert!(v.goal > v.now && !v.text.contains('_'), "{:?}: {v:?}", c.id);
            }
        }
        println!("{planners:?}");
        assert!(planners.len() >= 3, "a rule for one country: {planners:?}");
    }
}
