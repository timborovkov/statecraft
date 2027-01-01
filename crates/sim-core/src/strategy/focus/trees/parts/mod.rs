//! The parts from which the plans of all countries without a tree of their own are made.
//!
//! Which parts a country gets follows from its own data; see `choose.rs`. Everything here is
//! authored for the game. Words in braces are filled in for each country.
use super::short::*;
use crate::strategy::focus::modules::GOAL;
use crate::strategy::{FocusCrossing, FocusFolk, FocusModule, FocusSlot, FocusSpirit as Spirit};

#[rustfmt::skip]
mod economies;
#[rustfmt::skip]
mod governments;
#[rustfmt::skip]
mod meetings;
#[rustfmt::skip]
mod people;
#[rustfmt::skip]
mod regions;
#[rustfmt::skip]
mod situations;
#[rustfmt::skip]
mod troubles;
pub(in crate::strategy::focus) use situations::heading;

pub(in crate::strategy::focus) static MODULES: [&[FocusModule]; 6] = [
    &situations::LIST,
    &regions::LIST,
    &economies::LIST,
    &governments::LIST,
    &people::LIST,
    &troubles::LIST,
];
pub(in crate::strategy::focus) static CROSSINGS: &[FocusCrossing] = &meetings::LIST;
