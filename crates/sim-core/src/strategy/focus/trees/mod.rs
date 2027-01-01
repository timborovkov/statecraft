//! One plan per power, written by hand.
//!
//! Each module opens with the background it starts from. That background is common
//! knowledge about the year 2000; the names, choices and effects are authored.
use super::*;

mod argentina;
mod brazil;
mod britain;
#[path = "../../roster/canada/plan.rs"]
mod canada;
mod china;
mod common;
mod congo;
mod cuba;
#[path = "../../roster/egypt/plan.rs"]
mod egypt;
mod ethiopia;
#[path = "../../roster/finland/plan.rs"]
mod finland;
mod frames;
mod france;
mod germany;
mod greece;
mod india;
mod indonesia;
mod iran;
#[path = "../../roster/italy/plan.rs"]
mod italy;
mod japan;
mod kazakhstan;
mod late;
mod mexico;
mod myanmar;
mod netherlands;
mod north_korea;
#[path = "../../roster/pakistan/plan.rs"]
mod pakistan;
mod parts;
#[path = "../../roster/poland/plan.rs"]
mod poland;
mod russia;
mod saudi_arabia;
mod south_africa;
#[path = "../../roster/south_korea/plan.rs"]
mod south_korea;
mod spain;
mod sweden;
#[path = "../../roster/turkey/plan.rs"]
mod turkey;
#[path = "../../roster/ukraine/plan.rs"]
mod ukraine;
mod united_states;
mod vietnam;
mod yugoslavia;

/// Short names, so that a tree reads like a plan rather than like code.
pub(super) mod short {
    use super::super::FocusLimb;
    pub(in crate::strategy::focus) use super::super::trunk::local;
    // Each tree takes the names it needs.
    #[allow(unused_imports)]
    pub(in crate::strategy::focus) use super::super::{
        FocusCondition as C, FocusDeal as D, FocusLate, FocusLetter, FocusPlace as P,
        FocusPull as Pull, FocusReward as R, FocusSpiritEnd as End, FocusTree, Height, Holder,
        NationalFocus, StateAim, spirit,
    };
    pub(in crate::strategy::focus) use crate::strategy::{
        Doctrine, EffectKind as E, FlashpointId as F, Good, GroupKind as G, OrgField, Pact, Regime,
        ServiceBranch as B, Statute as S, Wing,
    };
    pub(in crate::strategy::focus) const ECO: FocusLimb = FocusLimb::Economy;
    pub(in crate::strategy::focus) const SOC: FocusLimb = FocusLimb::Society;
    pub(in crate::strategy::focus) const STA: FocusLimb = FocusLimb::State;
    pub(in crate::strategy::focus) const WOR: FocusLimb = FocusLimb::World;
    pub(in crate::strategy::focus) const ARM: FocusLimb = FocusLimb::Arms;
    /// Work that takes time.
    pub(in crate::strategy::focus) const fn focus(
        id: &'static str,
        limb: FocusLimb,
        name: &'static str,
        icon: &'static str,
        days: u32,
        text: &'static str,
    ) -> NationalFocus {
        NationalFocus::new(id, limb, name, icon, days, text)
    }
    /// A goal in the world, claimed when it is reached.
    pub(in crate::strategy::focus) const fn mission(
        id: &'static str,
        limb: FocusLimb,
        name: &'static str,
        icon: &'static str,
        text: &'static str,
    ) -> NationalFocus {
        NationalFocus::new(id, limb, name, icon, 0, text)
    }
    pub(in crate::strategy::focus) const fn letter(
        key: &'static str,
        title: &'static str,
        text: &'static str,
        answers: &'static [(&'static str, &'static [R])],
    ) -> FocusLetter {
        FocusLetter {
            key,
            title,
            text,
            answers,
        }
    }
}
pub(super) use frames::FRAMES;
/// Plans with named arcs in place of the five usual columns.
pub(super) const LARGE: &[FocusLarge] = &[
    china::LARGE,
    united_states::LARGE,
    russia::LARGE,
    india::LARGE,
    germany::LARGE,
    japan::LARGE,
    france::LARGE,
    britain::LARGE,
];
/// Parts that a plan can be made of, and what opens where two of them meet.
pub(super) use parts::{CROSSINGS, MODULES, heading};
/// What the plan of a country built from the tables keeps whatever happens: the shared trunk
/// and the three goals of its own.
pub(super) fn base_tree(id: &super::CountryId) -> Option<&'static FocusTree> {
    static TREES: std::sync::OnceLock<Vec<FocusTree>> = std::sync::OnceLock::new();
    let own = |code: &str| focus_trees().iter().any(|t| t.country == code);
    let plans = || world_plans().iter().filter(|p| !own(p.code));
    let trees = TREES.get_or_init(|| plans().map(common::base).collect());
    let known = trees.iter().find(|t| t.country == id.0);
    known.or_else(|| {
        static NEWBORN: std::sync::OnceLock<FocusTree> = std::sync::OnceLock::new();
        Some(NEWBORN.get_or_init(common::newborn))
    })
}
/// The shared plan that campaigns from before the parts still play, as it reads in each country
/// built from the tables that has none of its own.
pub fn default_focus_trees() -> &'static [FocusTree] {
    static TREES: std::sync::OnceLock<Vec<FocusTree>> = std::sync::OnceLock::new();
    TREES.get_or_init(|| {
        let own = |code: &str| focus_trees().iter().any(|t| t.country == code);
        let plans = world_plans().iter().map(common::tree);
        plans.filter(|t| !own(t.country)).collect()
    })
}
/// Every national plan written for one country, in the order of country codes, later countries last.
pub fn focus_trees() -> &'static [FocusTree] {
    static TREES: [FocusTree; 36] = [
        brazil::TREE,
        china::TREE,
        cuba::TREE,
        germany::TREE,
        france::TREE,
        britain::TREE,
        india::TREE,
        iran::TREE,
        japan::TREE,
        myanmar::TREE,
        north_korea::TREE,
        russia::TREE,
        saudi_arabia::TREE,
        united_states::TREE,
        south_africa::TREE,
        italy::TREE,
        turkey::TREE,
        pakistan::TREE,
        poland::TREE,
        ukraine::TREE,
        finland::TREE,
        south_korea::TREE,
        canada::TREE,
        egypt::TREE,
        spain::TREE,
        netherlands::TREE,
        sweden::TREE,
        greece::TREE,
        yugoslavia::TREE,
        mexico::TREE,
        argentina::TREE,
        indonesia::TREE,
        vietnam::TREE,
        ethiopia::TREE,
        congo::TREE,
        kazakhstan::TREE,
    ];
    &TREES
}
