//! Areas of 1 January 2000 that a list of countries does not explain, read once from
//! `data/areas-2000.json`: parts of a country its government did not control, and areas of
//! the map that are no country of the campaign. Nothing here changes a campaign; the
//! movements behind the first kind do (`table.rs`).
use super::*;
use std::sync::OnceLock;

/// Land that ran its own affairs although the world counted it to another country.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SeparateArea {
    pub country: String,
    /// The people of the movement in the table of movements.
    pub people: String,
    pub name: String,
    pub provinces: Vec<String>,
    pub run_by: String,
    /// Year since which the government had no control.
    pub since: i32,
    /// Countries that recognised it as a state.
    pub recognised_by: Vec<String>,
    pub text: String,
    pub url: String,
}
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AreaKind {
    /// An independent state too small to be played.
    State,
    /// Counted to the country named.
    Held,
    /// Without an owner everybody accepts.
    Disputed,
    /// Ruled by no state at all.
    Nobody,
}
/// An area of the map that is no country of the campaign.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct MapArea {
    pub code: String,
    pub name: String,
    pub kind: AreaKind,
    #[serde(default)]
    pub country: Option<String>,
    pub text: String,
    pub url: String,
}
#[derive(Deserialize)]
struct AreaTable {
    separate: Vec<SeparateArea>,
    areas: Vec<MapArea>,
}
fn table() -> &'static AreaTable {
    static TABLE: OnceLock<AreaTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../../data/areas-2000.json"))
            .expect("the bundled table of areas is valid")
    })
}
pub fn separate_areas() -> &'static [SeparateArea] {
    &table().separate
}
pub fn map_areas() -> &'static [MapArea] {
    &table().areas
}
pub fn map_area(code: &str) -> Option<&'static MapArea> {
    map_areas().iter().find(|a| a.code == code)
}
/// The area a movement ran on the first day, if the government had no control of it.
pub fn separate_area(country: &CountryId, people: PeopleId) -> Option<&'static SeparateArea> {
    separate_areas()
        .iter()
        .find(|a| a.country == country.0 && a.people == people.id())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_area_outside_control_belongs_to_a_movement_and_the_other_way_round() {
        let movements: BTreeSet<_> = (movement_rows().iter())
            .filter(|m| m.self_rule == SelfRuleStatus::Separate)
            .map(|m| (m.country.as_str(), m.people.as_str()))
            .collect();
        let areas: BTreeSet<_> = (separate_areas().iter())
            .map(|a| (a.country.as_str(), a.people.as_str()))
            .collect();
        assert_eq!(movements, areas);
        assert_eq!(areas.len(), separate_areas().len(), "listed once");
        let content = Content::grand_strategy_world().unwrap();
        for a in separate_areas() {
            let row = (movement_rows().iter())
                .find(|m| m.country == a.country && m.people == a.people)
                .unwrap();
            assert!(!a.provinces.is_empty());
            for p in &a.provinces {
                assert!(row.homeland.contains(p), "{}: {p}", a.name);
                assert_eq!(province_profile(p).unwrap().country.0, a.country);
            }
            for c in &a.recognised_by {
                assert!(content.country(&CountryId(c.clone())).is_some(), "{c}");
            }
            assert!((1945..2000).contains(&a.since) && a.url.starts_with("https://"));
        }
    }
}
