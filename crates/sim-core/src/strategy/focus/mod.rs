//! National focus trees: one branching plan per playable power.
//!
//! The trees are authored fiction. Their starting points, such as Japan's stagnant
//! decade, Cuba's lost trade partner or South Africa's young democracy, are well-known
//! background to the year 2000. Every number, choice and consequence is game design.
//! No focus names a real living person or a company.
//!
//! One system, one record: the running focus is `Nation::agenda` and finished ones are
//! listed in `Nation::completed`, exactly where the older agendas were kept. The queue,
//! paused work, national spirits, letters and rewards still on their way live in
//! `FocusState`. Agenda ids from earlier plans stay readable.
//!
//! Other modules can ask `World::focus_finished_on` when a focus was completed.
use super::views::{name, target_name};
use super::*;
use std::collections::BTreeSet;

mod ai;
#[cfg(test)]
mod checks;
mod choose;
mod clock;
mod street;
mod unions;
mod conditions;
mod contract;
mod direction;
mod folk;
mod further;
mod ground;
mod heights;
mod mandate;
mod modules;
mod orders;
#[cfg(test)]
mod part_checks;
#[cfg(test)]
mod reach;
mod rewards;
#[cfg(test)]
mod roads;
mod runtime;
mod state_plan;
mod states;
mod trees;
#[cfg(test)]
mod trial;
mod trunk;
mod views;
pub use clock::*;
pub use street::*;
pub use unions::*;
pub use conditions::*;
pub use contract::*;
pub use direction::*;
pub use folk::*;
pub use heights::*;
pub use mandate::*;
pub use modules::*;
pub use rewards::*;
pub use state_plan::*;
pub use states::*;
pub use trees::{default_focus_trees, focus_trees};
pub use trunk::FocusTrunk;
pub use views::*;

/// Focuses that can wait in line, and that can lie half-finished.
pub const FOCUS_QUEUE: usize = 6;
pub const FOCUS_PAUSED: usize = 3;
/// Days a letter waits for an answer.
pub const FOCUS_LETTER_DAYS: u32 = 45;
/// Prestige lost when work is broken off, by choice or by a change of rule.
pub const FOCUS_BROKEN_PRICE: i32 = 2;

simple_enum!(
    /// The five parts of every plan, from left to right.
    FocusLimb {
        Economy => "Economy",
        Society => "Society",
        State => "State",
        World => "World",
        Arms => "Armed forces",
    }
);
impl FocusLimb {
    pub fn icon(self) -> &'static str {
        match self {
            Self::Economy => "coins",
            Self::Society => "users",
            Self::State => "bank",
            Self::World => "globe",
            Self::Arms => "shield",
        }
    }
}
/// One entry of a national plan.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NationalFocus {
    pub id: &'static str,
    pub limb: FocusLimb,
    pub name: &'static str,
    pub icon: &'static str,
    pub text: &'static str,
    /// Working days; zero for a mission, which is claimed when the world is right.
    pub days: u32,
    /// Every one of these must be finished first.
    pub all: &'static [&'static str],
    /// At least one of these must be finished first.
    pub any: &'static [&'static str],
    /// Finishing or running one of these closes this one.
    pub not: &'static [&'static str],
    /// At least one of these missions must have run out of time first.
    pub lost: &'static [&'static str],
    /// Days a mission stays open once everything before it is finished; zero for ever.
    pub within: u32,
    /// The path exists only while these hold; if they fail, running work is dropped.
    pub open: &'static [FocusCondition],
    /// Needed on the day it starts or is claimed.
    pub needs: &'static [FocusCondition],
    pub gives: &'static [FocusReward],
    /// What a country adds to a focus it shares with others.
    pub more: &'static [FocusReward],
    /// How readily a computer government takes this path, 0 being ordinary.
    pub lean: i32,
    /// Every power has a focus with this id.
    pub shared: bool,
}
impl NationalFocus {
    const fn new(
        id: &'static str,
        limb: FocusLimb,
        name: &'static str,
        icon: &'static str,
        days: u32,
        text: &'static str,
    ) -> Self {
        Self {
            id,
            limb,
            name,
            icon,
            text,
            days,
            all: &[],
            any: &[],
            not: &[],
            lost: &[],
            within: 0,
            open: &[],
            needs: &[],
            gives: &[],
            more: &[],
            lean: 0,
            shared: false,
        }
    }
    const fn all(mut self, ids: &'static [&'static str]) -> Self {
        self.all = ids;
        self
    }
    const fn any(mut self, ids: &'static [&'static str]) -> Self {
        self.any = ids;
        self
    }
    const fn not(mut self, ids: &'static [&'static str]) -> Self {
        self.not = ids;
        self
    }
    /// The other way on, for when one of these missions was missed.
    #[allow(dead_code)]
    const fn lost(mut self, ids: &'static [&'static str]) -> Self {
        self.lost = ids;
        self
    }
    /// A mission that ends after so many days.
    #[allow(dead_code)]
    const fn within(mut self, days: u32) -> Self {
        self.within = days;
        self
    }
    const fn open(mut self, list: &'static [FocusCondition]) -> Self {
        self.open = list;
        self
    }
    const fn needs(mut self, list: &'static [FocusCondition]) -> Self {
        self.needs = list;
        self
    }
    const fn gives(mut self, list: &'static [FocusReward]) -> Self {
        self.gives = list;
        self
    }
    const fn lean(mut self, by: i32) -> Self {
        self.lean = by;
        self
    }
    pub fn is_mission(&self) -> bool {
        self.days == 0
    }
    pub fn rewards(&self) -> impl Iterator<Item = &'static FocusReward> {
        self.gives.iter().chain(self.more)
    }
    /// Influence, and basis points of GDP, paid when work begins.
    pub fn price(&self) -> (i32, i32) {
        match self.days {
            0 => (0, 0),
            1..=60 => (10, 5),
            61..=100 => (10, 9),
            101..=140 => (15, 14),
            141..=180 => (25, 20),
            _ => (35, 30),
        }
    }
}
/// How long a national spirit lasts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FocusSpiritEnd {
    Years(u32),
    /// Until another focus or decision ends it.
    Open,
    /// As long as this stays true.
    While(FocusCondition),
    /// Until the system of rule changes.
    Rule,
}
/// A lasting mark on the country, with a name and an end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FocusSpirit {
    pub key: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub text: &'static str,
    pub effects: &'static [(EffectKind, i32)],
    /// Where it draws the money for building, in percent of the usual draw.
    pub pulls: &'static [(FocusPull, i32)],
    pub end: FocusSpiritEnd,
    /// The country starts the game with it.
    pub opening: bool,
}
const fn spirit(
    key: &'static str,
    name: &'static str,
    icon: &'static str,
    text: &'static str,
    effects: &'static [(EffectKind, i32)],
    end: FocusSpiritEnd,
) -> FocusSpirit {
    FocusSpirit {
        key,
        name,
        icon,
        text,
        effects,
        pulls: &[],
        end,
        opening: false,
    }
}
impl FocusSpirit {
    const fn pulls(mut self, pulls: &'static [(FocusPull, i32)]) -> Self {
        self.pulls = pulls;
        self
    }
    const fn opening(mut self) -> Self {
        self.opening = true;
        self
    }
}
/// News that arrives months after a focus and asks for a decision.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FocusLetter {
    pub key: &'static str,
    pub title: &'static str,
    pub text: &'static str,
    /// The first answer is the one ministers give when nobody else does.
    pub answers: &'static [(&'static str, &'static [FocusReward])],
}
/// The authored part of a national plan.
#[derive(Clone, Copy, Debug)]
pub struct FocusTree {
    pub country: &'static str,
    pub motto: &'static str,
    /// Local names of the five limbs, in `FocusLimb::ALL` order.
    pub limbs: [&'static str; 5],
    /// Local wording and extra rewards of the shared trunk, in trunk order.
    pub trunk: [FocusTrunk; trunk::TRUNK],
    pub own: &'static [NationalFocus],
    /// What the next generation has to settle, from about 2010 on.
    pub late: FocusLate,
    pub spirits: &'static [FocusSpirit],
    pub letters: &'static [FocusLetter],
}
/// The later chapters of a plan.
#[derive(Clone, Copy, Debug)]
pub struct FocusLate {
    pub focuses: &'static [NationalFocus],
    pub spirits: &'static [FocusSpirit],
    pub letters: &'static [FocusLetter],
}
impl FocusTree {
    /// Everything but the shared trunk.
    pub fn national(&self) -> impl Iterator<Item = &'static NationalFocus> {
        self.own.iter().chain(self.late.focuses)
    }
    pub fn all_spirits(&self) -> impl Iterator<Item = &'static FocusSpirit> {
        self.spirits.iter().chain(self.late.spirits)
    }
    pub fn all_letters(&self) -> impl Iterator<Item = &'static FocusLetter> {
        self.letters.iter().chain(self.late.letters)
    }
}
/// Where a focus hangs in the plan of one country.
#[derive(Clone, Copy, Debug)]
pub struct FocusMove {
    pub id: &'static str,
    pub limb: FocusLimb,
    pub all: &'static [&'static str],
    pub any: &'static [&'static str],
}
/// How a country arranges its plan: shared focuses it does without or keeps elsewhere, and a
/// chain of missions of its own.
#[derive(Clone, Copy, Debug)]
pub struct FocusFrame {
    pub country: &'static str,
    /// A shared focus that is gone, and the one that later work now follows instead.
    pub without: &'static [(&'static str, &'static str)],
    pub moved: &'static [FocusMove],
    pub chain: &'static [NationalFocus],
}
/// One of the named columns of a large plan, with everything that stands in it.
#[derive(Clone, Copy, Debug)]
pub struct FocusArc {
    pub name: &'static str,
    pub icon: &'static str,
    /// The part of government it belongs to, which gives it its colour.
    pub limb: FocusLimb,
    pub focuses: &'static [NationalFocus],
    /// Shared focuses that stand here instead of in their usual place.
    pub shared: &'static [FocusMove],
}
/// A plan too large for the five usual columns.
#[derive(Clone, Copy, Debug)]
pub struct FocusLarge {
    pub country: &'static str,
    /// Focuses of the plan before that it does without, and what later work follows instead.
    /// A focus that left goes here and never out of the tree, or old campaigns cannot be read.
    pub without: &'static [(&'static str, &'static str)],
    pub arcs: &'static [FocusArc],
}
impl FocusFrame {
    /// Puts a plan in this shape and hands back what fell out of it.
    fn arrange(&self, focuses: &mut Vec<NationalFocus>) -> Vec<NationalFocus> {
        let gone = |id: &str| self.without.iter().find(|(old, _)| *old == id);
        let links = |ids: &'static [&'static str]| -> &'static [&'static str] {
            if !ids.iter().any(|id| gone(id).is_some()) {
                return ids;
            }
            let mut list: Vec<&'static str> = vec![];
            for id in ids.iter().map(|id| gone(id).map_or(*id, |(_, new)| *new)) {
                if !list.contains(&id) {
                    list.push(id);
                }
            }
            // Plans are built once and kept for good.
            list.leak()
        };
        let retired = focuses.extract_if(.., |f| gone(f.id).is_some()).collect();
        for f in focuses.iter_mut() {
            f.all = links(f.all);
            f.any = links(f.any);
            if let Some(m) = self.moved.iter().find(|m| m.id == f.id) {
                (f.limb, f.all, f.any) = (m.limb, m.all, m.any);
            }
        }
        focuses.extend(self.chain);
        retired
    }
}
/// A plan ready for play: shared trunk and own focuses in one list.
#[derive(Debug)]
pub struct FocusPlan {
    pub tree: &'static FocusTree,
    pub focuses: Vec<NationalFocus>,
    index: BTreeMap<&'static str, usize>,
    /// Exclusions read from both ends.
    rivals: Vec<Vec<&'static str>>,
    /// Longest chain of earlier focuses.
    depth: Vec<usize>,
    /// The part a focus came with, where it came with one.
    homes: BTreeMap<&'static str, &'static FocusModule>,
    /// Missions that end after a time.
    timed: Vec<usize>,
    /// Shared focuses the country does without. Campaigns from before that may have them
    /// finished, at work or in line, so they keep their name and their rewards.
    retired: Vec<NationalFocus>,
    /// The named columns of a large plan.
    arcs: &'static [FocusArc],
}
/// One column of a plan on the table.
#[derive(Clone, Debug)]
pub struct FocusColumn<'a> {
    pub name: &'static str,
    pub icon: &'static str,
    pub limb: FocusLimb,
    pub focuses: Vec<&'a NationalFocus>,
}
impl FocusPlan {
    /// Reads links, exclusions and depths out of a tree.
    pub fn build(tree: &'static FocusTree) -> Self {
        let mut focuses = trunk::localised(&tree.trunk);
        focuses.extend(tree.national());
        let frame = trees::FRAMES.iter().find(|f| f.country == tree.country);
        let large = trees::LARGE.iter().find(|f| f.country == tree.country);
        let retired = match (frame, large) {
            (Some(f), _) => f.arrange(&mut focuses),
            (None, Some(l)) => {
                focuses.extend(l.arcs.iter().flat_map(|a| a.focuses));
                let moved: Vec<FocusMove> = l.arcs.iter().flat_map(|a| a.shared).copied().collect();
                let frame = FocusFrame {
                    country: l.country,
                    without: l.without,
                    moved: moved.leak(),
                    chain: &[],
                };
                frame.arrange(&mut focuses)
            }
            _ => vec![],
        };
        let index: BTreeMap<_, _> = focuses.iter().enumerate().map(|(i, f)| (f.id, i)).collect();
        let rivals = focuses
            .iter()
            .map(|f| {
                let mut list: Vec<&'static str> = focuses
                    .iter()
                    .filter(|o| o.id != f.id && (o.not.contains(&f.id) || f.not.contains(&o.id)))
                    .map(|o| o.id)
                    .collect();
                list.sort_unstable();
                list
            })
            .collect();
        let mut depth = vec![0; focuses.len()];
        // Chains are short; a cycle, which the tests forbid, would stop at this limit.
        for _ in 0..focuses.len() {
            for (i, f) in focuses.iter().enumerate() {
                let below = |ids: &[&'static str]| {
                    ids.iter()
                        .filter_map(|p| index.get(p))
                        .map(|p| depth[*p] + 1)
                        .collect::<Vec<_>>()
                };
                let all = below(f.all).into_iter().max().unwrap_or(0);
                let any = below(f.any).into_iter().max().unwrap_or(0);
                let lost = below(f.lost).into_iter().max().unwrap_or(0);
                depth[i] = all.max(any).max(lost).min(focuses.len());
            }
        }
        let timed = (0..focuses.len())
            .filter(|i| focuses[*i].within > 0)
            .collect();
        Self {
            tree,
            focuses,
            index,
            rivals,
            depth,
            homes: BTreeMap::new(),
            timed,
            retired,
            arcs: large.map_or(&[], |l| l.arcs),
        }
    }
    /// The columns from left to right: name, icon, part of government and what stands there.
    pub fn columns(&self) -> Vec<FocusColumn<'_>> {
        if self.arcs.is_empty() {
            let limbs = FocusLimb::ALL.iter().zip(self.tree.limbs);
            return limbs
                .map(|(limb, name)| FocusColumn {
                    name,
                    icon: limb.icon(),
                    limb: *limb,
                    focuses: self.focuses.iter().filter(|f| f.limb == *limb).collect(),
                })
                .collect();
        }
        let of = |a: &'static FocusArc| {
            let here = |f: &&NationalFocus| {
                a.focuses.iter().any(|x| x.id == f.id) || a.shared.iter().any(|x| x.id == f.id)
            };
            FocusColumn {
                name: a.name,
                icon: a.icon,
                limb: a.limb,
                focuses: self.focuses.iter().filter(here).collect(),
            }
        };
        self.arcs.iter().map(of).collect()
    }
    pub fn is_large(&self) -> bool {
        !self.arcs.is_empty()
    }
    /// The part a focus came with; nothing for what every plan of the country has.
    pub fn module_of(&self, id: &str) -> Option<&'static FocusModule> {
        self.homes.get(id).copied()
    }
    pub(super) fn timed(&self) -> impl Iterator<Item = &NationalFocus> {
        self.timed.iter().map(|i| &self.focuses[*i])
    }
    pub fn focus(&self, id: &str) -> Option<&NationalFocus> {
        let gone = || self.retired.iter().find(|f| f.id == id);
        self.index.get(id).map(|i| &self.focuses[*i]).or_else(gone)
    }
    /// Whether a focus is only known from campaigns that began before the plan changed.
    pub fn is_retired(&self, id: &str) -> bool {
        self.retired.iter().any(|f| f.id == id)
    }
    pub fn rivals(&self, id: &str) -> &[&'static str] {
        self.index.get(id).map_or(&[], |i| &self.rivals[*i])
    }
    pub fn depth(&self, id: &str) -> usize {
        self.index.get(id).map_or(0, |i| self.depth[*i])
    }
    pub fn spirit(&self, key: &str) -> Option<&'static FocusSpirit> {
        self.tree.all_spirits().find(|s| s.key == key)
    }
    pub fn letter(&self, key: &str) -> Option<&'static FocusLetter> {
        self.tree.all_letters().find(|l| l.key == key)
    }
}
/// The national plan a power opens with. In a campaign ask `World::focus_plan`, which knows
/// the parts that were exchanged since.
pub fn focus_plan(id: &CountryId) -> Option<&'static FocusPlan> {
    static PLANS: std::sync::LazyLock<BTreeMap<&'static str, FocusPlan>> =
        std::sync::LazyLock::new(|| {
            focus_trees()
                .iter()
                .chain(default_focus_trees())
                .map(|t| (t.country, FocusPlan::build(t)))
                .collect()
        });
    PLANS.get(id.0.as_str())
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PausedFocus {
    pub focus: String,
    pub done: u32,
    pub days: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NationalSpirit {
    pub key: String,
    pub since: CampaignDay,
    pub until: Option<CampaignDay>,
    /// For a reform that goes from state to state.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spread: Option<Spread>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PendingLetter {
    pub id: u64,
    pub key: String,
    pub arrives: CampaignDay,
}
/// A reward that could not happen on the day and is tried again.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct WaitingReward {
    pub focus: String,
    /// Place among the rewards of that focus.
    pub reward: usize,
    pub until: CampaignDay,
}
/// When a focus was finished, and under which system of rule.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FinishedFocus {
    pub day: CampaignDay,
    pub regime: Regime,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct FocusRecord {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub queue: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paused: Vec<PausedFocus>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spirits: Vec<NationalSpirit>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub letters: Vec<PendingLetter>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waiting: Vec<WaitingReward>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub finished: BTreeMap<String, FinishedFocus>,
    /// Missions whose time runs, with the last day of each.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub terms: BTreeMap<String, CampaignDay>,
    /// Missions that ran out of time.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub missed: BTreeMap<String, CampaignDay>,
    /// The parts that make up the plan, for a country that has them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brief: Option<FocusBrief>,
    /// The plan of the state, where it steers the economy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<StatePlan>,
    /// What was agreed with the owners of a height: true while they stay close to the government.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub owners: BTreeMap<Height, bool>,
    /// Closeness to a customs union and unity at home, where a country has to think of both.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unions: Option<TwoUnions>,
    /// Pressure of those who pay for reforms, and the crowd that came of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub street: Option<Street>,
    /// What the country loses as its workers retire.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clock: Option<Clock>,
    /// What parties that govern together have agreed on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contract: Option<Contract>,
    /// The rule and the government the plan was last checked against.
    pub regime: Option<Regime>,
    pub government: Option<GovernmentId>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct FocusState {
    pub nations: BTreeMap<CountryId, FocusRecord>,
}
impl FocusState {
    /// Countries begin with the spirits of their recent past.
    pub(super) fn opening(nations: &mut BTreeMap<CountryId, Nation>, day: CampaignDay) -> Self {
        let nations = nations
            .iter_mut()
            .map(|(id, n)| {
                let mut record = FocusRecord::default();
                for s in focus_plan(id)
                    .into_iter()
                    .flat_map(|p| p.tree.all_spirits())
                    .filter(|s| s.opening)
                {
                    record.spirits.push(NationalSpirit {
                        key: s.key.into(),
                        since: day,
                        spread: None,
                        until: match s.end {
                            FocusSpiritEnd::Years(y) => {
                                Some(CampaignDay::new(day.units() + 365 * y))
                            }
                            _ => None,
                        },
                    });
                    for (kind, amount) in s.effects {
                        n.set_modifier(s.name, *kind, *amount);
                    }
                }
                (id.clone(), record)
            })
            .collect();
        Self { nations }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FocusOrder {
    /// Begin a focus, or take paused work up again.
    Start {
        focus: String,
    },
    /// Put it in line behind the running one.
    Queue {
        focus: String,
    },
    Unqueue {
        focus: String,
    },
    /// Lay the running focus aside; the days worked are kept.
    Pause,
    Abandon {
        focus: String,
    },
    /// Collect a mission whose conditions are met.
    Claim {
        focus: String,
    },
    Answer {
        letter: u64,
        answer: usize,
    },
    /// Answer a crowd in the street.
    Street {
        answer: StreetAnswer,
    },
    /// Write a focus into the coalition contract, or strike it out.
    Agree {
        focus: String,
        set: bool,
    },
    /// Put a target in the draft of the next state plan, or take it out.
    Aim {
        aim: StateAim,
        set: bool,
    },
}
