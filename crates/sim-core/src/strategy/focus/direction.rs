//! Directions: what a country builds for years because of a road it took.
//!
//! A national spirit or a target of the state plan can pull investors and officials towards some
//! trades, or towards the coast or the poorer provinces. The money for building stays the same,
//! so whatever is not favoured gets less of it. Any country can have any direction.
use super::*;
use crate::strategy::economy::{EcoPull, EcoState, eco_table};
use crate::strategy::provinces::{province_has_coast, province_profile};

simple_enum!(
    FocusPull {
        Heavy => "heavy industry",
        Light => "light industry",
        Learned => "advanced industry",
        Homes => "homes, food and services",
        Coast => "the coast",
        Poorer => "the poorer provinces",
    }
);
impl FocusPull {
    /// The buildings it favours everywhere; nothing where it favours places.
    pub fn kinds(self) -> &'static [&'static str] {
        match self {
            Self::Heavy => &[
                "steelworks",
                "aluminium_works",
                "chemical_works",
                "fertiliser_works",
                "cement_works",
                "machine_works",
                "engine_works",
                "shipyard",
                "coal_mine",
                "iron_mine",
                "refinery",
            ],
            Self::Light => &[
                "textile_mill",
                "furniture_works",
                "household_works",
                "plastics_works",
                "appliance_works",
                "electronics_works",
                "port",
                "trade_centre",
            ],
            Self::Learned => &[
                "chip_works",
                "computer_works",
                "electrical_works",
                "medicine_works",
                "aircraft_works",
                "software_house",
                "telecom_net",
            ],
            Self::Homes => &[
                "housing_estate",
                "shops",
                "food_works",
                "drinks_works",
                "garden_farm",
                "ranch",
                "offices",
            ],
            Self::Coast | Self::Poorer => &[],
        }
    }
}
impl World {
    /// Everything that pulls a country today, in percent of the usual draw.
    pub fn focus_pulls(&self, id: &CountryId) -> BTreeMap<FocusPull, i32> {
        let mut all = BTreeMap::new();
        let spirits = self.focus_spirits(id).into_iter().flat_map(|s| s.0.pulls);
        let targets = self.state_plan(id).into_iter().flat_map(|p| &p.targets);
        for (pull, percent) in spirits.chain(targets.flat_map(|t| t.aim.pulls())) {
            *all.entry(*pull).or_default() += percent;
        }
        all
    }
    /// Once a month the building of every country takes its direction.
    pub(in crate::strategy) fn follow_directions(&self, economy: &mut EcoState) {
        for id in self.st().focuses.nations.keys() {
            let pulls = self.focus_pulls(id);
            let Some(land) = economy.lands.get(&id.0) else {
                continue;
            };
            let draws = self.spread_draws(id);
            if pulls.is_empty() && draws.is_empty() && land.pull.is_none() {
                continue;
            }
            let mut pull = EcoPull::default();
            for (to, percent) in &pulls {
                let percent = i64::from(*percent);
                for kind in to.kinds() {
                    let kind = eco_table().kind(kind).expect("a building") as u8;
                    *pull.kinds.entry(kind).or_default() += percent;
                }
                let places = economy.places_of(&id.0).map(|p| &p.id);
                let here: Vec<&String> = match to {
                    FocusPull::Coast => places.filter(|p| province_has_coast(p)).collect(),
                    FocusPull::Poorer => poorer(places.collect()),
                    _ => vec![],
                };
                for p in here {
                    *pull.places.entry(p.clone()).or_default() += percent;
                }
            }
            let any = !pulls.is_empty() || !draws.is_empty();
            for (p, percent) in draws {
                *pull.places.entry(p).or_default() += percent;
            }
            let land = economy.lands.get_mut(&id.0).expect("a country");
            land.pull = any.then_some(pull);
        }
    }
}
/// The provinces that made less per head than the country as a whole in 2000.
fn poorer(places: Vec<&String>) -> Vec<&String> {
    let facts = |p: &String| {
        let f = province_profile(p)?;
        Some((i64::from(f.economy), i64::from(f.people)))
    };
    let (mut made, mut heads) = (0, 0);
    for (m, h) in places.iter().filter_map(|p| facts(p)) {
        made += m;
        heads += h;
    }
    let less = |p: &&String| facts(p).is_some_and(|(m, h)| m * heads < made * h);
    places.into_iter().filter(less).collect()
}
/// What a direction does, for the texts of spirits and targets.
pub fn pull_text((pull, percent): &(FocusPull, i32)) -> String {
    format!(
        "Builds more in {}: {percent:+}% draw on money",
        pull.label()
    )
}
#[cfg(test)]
mod tests {
    use super::*;

    /// A direction moves money and makes none: what it favours grows at the cost of the rest.
    #[test]
    #[ignore = "plays two years twice"]
    fn a_direction_moves_building_money() {
        let content = Content::grand_strategy_world().unwrap();
        let posts = |e: &EcoState, land: &str, pull: FocusPull| -> i64 {
            let kinds = pull.kinds().iter().filter_map(|k| eco_table().kind(k));
            let all = kinds.flat_map(|k| e.places_of(land).filter_map(move |p| p.building(k)));
            all.map(|b| b.posts()).sum()
        };
        // Countries of any size and rule, all at once: each of them goes one way and then the other.
        let lands = ["LAO", "POL", "GHA"];
        let lead = |pull: FocusPull| {
            let mut w = World::new(&content, CountryId("POL".into()), 9).unwrap();
            for _ in 0..104 {
                w.advance(&content, DaySpan::new(7)).unwrap();
                for land in lands {
                    // As a spirit would, but without a plan that has to hold one.
                    let kinds = pull.kinds().iter();
                    let kinds = kinds.filter_map(|k| eco_table().kind(k));
                    let land = w.st_mut().economy.lands.get_mut(land).unwrap();
                    land.pull = Some(EcoPull {
                        kinds: kinds.map(|k| (k as u8, 400)).collect(),
                        places: BTreeMap::new(),
                    });
                }
            }
            w.st().economy.clone()
        };
        let (heavy, homes) = (lead(FocusPull::Heavy), lead(FocusPull::Homes));
        for land in lands {
            for (pull, more, less) in [
                (FocusPull::Heavy, &heavy, &homes),
                (FocusPull::Homes, &homes, &heavy),
            ] {
                let (more, less) = (posts(more, land, pull), posts(less, land, pull));
                assert!(more > less, "{land} {pull:?}: {more} and {less}");
            }
        }
    }
    #[test]
    fn every_direction_names_real_buildings_or_places() {
        for pull in FocusPull::ALL {
            for kind in pull.kinds() {
                assert!(eco_table().kind(kind).is_some(), "{kind}");
            }
            let places = matches!(pull, FocusPull::Coast | FocusPull::Poorer);
            assert_eq!(pull.kinds().is_empty(), places);
        }
    }
}
