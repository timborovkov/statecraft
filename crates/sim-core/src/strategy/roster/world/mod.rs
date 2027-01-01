//! Countries built from tables instead of by hand.
//!
//! `data/world-2000.json` holds what is known about each country on 1 January 2000, with
//! the origin of every figure. The modules here turn one row into the same complete
//! [`PowerKit`] a hand-made country has, by rules written down in
//! `docs/world-countries.md`. Figures come from the table; everything that measures play
//! (forces, levels, opinions, clout) is authored by rule. A country that gets a folder of
//! its own in `roster/` stops using its row.
use super::*;
use std::sync::OnceLock;

mod data;
mod economy;
mod outside;
mod state;
mod words;
use data::*;
pub(super) use data::{Edition, LEAST_GDP};
pub use data::{debt_is_estimated, output_is_estimated};
pub(in crate::strategy) use data::{planned_before, world_peoples, world_power_mix};
pub(in crate::strategy) use words::{WorldSituation, world_area, world_situation};

/// A string or list that lives as long as the program, like the tables written by hand.
fn keep(text: impl Into<String>) -> &'static str {
    Box::leak(text.into().into_boxed_str())
}
fn hold<T>(list: Vec<T>) -> &'static [T] {
    Box::leak(list.into_boxed_slice())
}
/// What the shared national plan needs to know about a country built from the tables.
pub(in crate::strategy) struct WorldPlan {
    pub code: &'static str,
    pub situation: WorldSituation,
    pub region: &'static str,
    /// The two branches it lives from.
    pub sells: [Good; 2],
    pub agendas: [KitAgenda; 3],
    /// Its situation if nobody fought and no oil flowed.
    pub otherwise: WorldSituation,
    /// Where it lies, as finely as the regional parts of a plan ask.
    pub area: &'static str,
    /// Countries across a land border.
    pub near: Vec<&'static str>,
    pub capital: &'static str,
    pub capital_at: [i64; 2],
    /// 0 poor to 3 rich.
    pub wealth: usize,
    /// 0 calm to 3 at war with itself, in 2000.
    pub tension: i32,
    /// Elections have long been a habit here, as far as income and calm tell.
    pub settled: bool,
}
/// Kits and plans of the countries of the table without a kit of their own, in the order
/// of their codes.
pub(super) struct WorldCountries {
    pub kits: Vec<&'static PowerKit>,
    pub plans: Vec<WorldPlan>,
    /// Pairs the first edition of the world left without a relation.
    pub later_missions: Vec<(&'static str, &'static str)>,
}

/// The province that holds the capital of a country from the tables.
pub(in crate::strategy) fn world_capital(code: &str) -> Option<&'static str> {
    data::capital(code)
}
/// A government that had already won its election on 1 January 2000.
pub(super) struct Incoming {
    /// Days after the start of the campaign.
    pub day: u32,
    pub executive: &'static str,
    pub house_seats: Option<i32>,
    /// Name in the table and thousandths of the new lower house.
    pub seats: Vec<(&'static str, i64)>,
}
pub(super) fn incoming(code: &str) -> Option<Incoming> {
    let row = tables().countries.iter().find(|r| r.code == code)?;
    let next = row.incoming.as_ref()?;
    // All of them fall in the first quarter of 2000.
    let mut parts = next.executive_from.split('-').skip(1);
    let month: u32 = parts.next()?.parse().ok()?;
    let day: u32 = parts.next()?.parse().ok()?;
    Some(Incoming {
        day: [0, 31, 60][(month as usize - 1).min(2)] + day - 1,
        executive: &next.executive,
        house_seats: next.house_seats,
        seats: (next.seats.iter())
            .map(|(name, share)| (name.as_str(), (share * 10.0) as i64))
            .collect(),
    })
}
pub(super) fn world_countries(
    by_hand: &[&'static PowerKit],
    edition: Edition,
) -> &'static WorldCountries {
    static WORLD: [OnceLock<WorldCountries>; 2] = [const { OnceLock::new() }; 2];
    WORLD[edition as usize].get_or_init(|| {
        let tables = tables();
        let lands: Vec<Land> = (tables.countries.iter())
            .filter(|r| !by_hand.iter().any(|k| k.code == r.code))
            .filter(|r| r.minor.is_none() || edition == Edition::Current)
            .map(|row| Land::new(tables, row, edition))
            .collect();
        WorldCountries {
            kits: (0..lands.len())
                .map(|i| &*Box::leak(Box::new(build(&lands, i))))
                .collect(),
            plans: lands.iter().map(plan).collect(),
            later_missions: outside::later_missions(&lands),
        }
    })
}
/// What a pack published without this country lacks: its entry among the smaller states.
pub(super) fn own_minor(code: &str) -> Option<&'static MinorProfile> {
    let row = tables().countries.iter().find(|r| r.code == code)?;
    row.minor.as_ref()
}
fn plan(land: &Land) -> WorldPlan {
    let planned = planned_before(land.code);
    let capital_at = land.row.capital_at.map(|x| (x * 10.0).round() as i64);
    let levels = economy::industry(land).levels;
    let mut goods: Vec<Good> = Good::ALL.to_vec();
    // Offices are everywhere; a plan is about what a country is known for.
    goods.retain(|g| *g != Good::Services);
    goods.sort_by_key(|g| std::cmp::Reverse(levels[g.index()] * g.info().size));
    WorldPlan {
        code: land.code,
        situation: words::situation(land),
        region: land.region,
        sells: [goods[0], goods[1]],
        agendas: words::agendas(land),
        otherwise: words::settled_situation(land),
        area: words::world_area(land.region, capital_at, planned),
        near: land.near.clone(),
        capital: &land.row.capital,
        capital_at,
        wealth: land.wealth,
        tension: land.tension,
        settled: !planned
            && (land.wealth == 3
                || land.wealth == 2
                    && (land.tension == 0
                        || land.tension == 1 && land.regime == Regime::Parliamentary)),
    }
}
fn build(lands: &[Land], i: usize) -> PowerKit {
    let land = &lands[i];
    let (parties, coalition) = state::parties(land);
    let officers = land.names(0);
    let (given, family) = land.names(3);
    PowerKit {
        code: land.code,
        home: land.region,
        template: state::template(&land.regime),
        facts: PowerFacts {
            name: land.name,
            capital: &land.row.capital,
            regime: &land.row.regime,
            executive: state::leader(land),
            office: state::office(land),
            currency: &land.row.currency,
            population: land.people,
            gdp: land.gdp,
            gdp_published: &land.row.gdp_published,
            tax: economy::tax(land),
            services: economy::services(land),
            welfare: land.by_wealth([2, 2, 3, 5]),
            energy: economy::energy(land),
            food: economy::food(land),
            capacity: (land.by_wealth([44, 54, 64, 82]) - land.tension * 4).max(20),
            approval: (54 - land.tension * 3).clamp(38, 60),
            at: [
                land.row.capital_at[0].round() as i32,
                land.row.capital_at[1].round() as i32,
            ],
            territorial_form: state::territorial_form(land),
        },
        parties,
        suspended: state::suspended(land),
        coalition,
        profile: outside::nation(land),
        relations: outside::relations(lands, i),
        agendas: words::agendas(land),
        leanings: outside::leanings(lands, i),
        politics: state::opening(land, parties, coalition),
        modern_laws: state::modern_laws(land),
        society: state::society(land),
        names: Names {
            country: land.code,
            given,
            family,
        },
        regions: state::vote_regions(land),
        terms: state::terms(land),
        houses: state::houses(land),
        ballot: state::ballot(land),
        threshold: if land.row.ballot == "proportional" {
            30
        } else {
            0
        },
        turnout: land.row.turnout.unwrap_or(60).clamp(30, 90),
        industry: economy::industry(land),
        character: economy::character(land),
        credit: economy::credit(land),
        currency: economy::currency(land),
        former_need: economy::former_need(land),
        forces: outside::forces(land, officers),
        nuclear: outside::nuclear(land),
        interests: outside::interests(land),
        stakes: outside::stakes(land),
        ties: outside::ties(land),
        envoys: land.envoys(),
        infamy: outside::infamy(land.code),
        city: &land.row.capital,
        provinces: outside::provinces(land),
        brief: words::brief(land),
    }
}
