//! Facts and opening values of 1 January 2000, by country: the shared catalogue.
//!
//! No rule lives here. A table has one row for every country the fact applies to, says
//! where its facts come from, and is read by one system that treats all countries alike.
//! `scripts/country_check.py` lets these files name countries and reports any other place.
use super::*;

mod economy;
mod first;
mod nuclear;
mod states;
mod world;
pub use economy::ECO_UNIONS;
pub(in crate::strategy) use economy::*;
pub(in crate::strategy) use first::*;
pub use first::{CREDIT_OPENINGS, CURRENCY_OPENINGS};
pub(in crate::strategy) use nuclear::*;
pub use nuclear::{NUCLEAR_RECORD, RECOGNISED_POWERS};
pub use states::PERMANENT_MEMBERS;
pub(in crate::strategy) use states::*;
pub(in crate::strategy) use world::*;

/// Whether a list of codes, written "ARG BRA PRY URY", holds one.
pub(in crate::strategy) fn among(list: &str, code: &str) -> bool {
    list.split(' ').any(|c| c == code)
}
