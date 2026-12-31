use super::super::tests::{expect, panel};
use super::*;
use sim_core::{CountryId, Devastation, Ruin};

/// A country with a place that was shelled and then flooded.
fn hurt(code: &str) -> (Content, World, String) {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, CountryId(code.into()), 3).unwrap();
    let s = world.strategy.as_mut().unwrap();
    let place = s.provinces_of(code).next().unwrap().0.to_string();
    let parts = BTreeMap::from([(Ruin::Battle, 250), (Ruin::Disaster, 60)]);
    let damage = Devastation { parts, payer: None };
    s.devastation.insert(place.clone(), damage);
    (content, world, place)
}
#[test]
fn the_page_tells_the_level_its_causes_and_the_way_out() {
    for code in ["DEU", "IND", "CUB"] {
        let (content, mut world, place) = hurt(code);
        let words = panel(460.0, |ui| {
            section(ui, &content, &world, &place);
        });
        expect(
            &words,
            &[
                "31%: devastated",
                "Battles",
                "Disasters",
                "Output lost",
                "Fewer births",
                "Healed in about",
                "a month and takes about",
                "Pay to rebuild",
            ],
        );
        let s = world.strategy.as_mut().unwrap();
        s.devastation.get_mut(&place).unwrap().payer = Some(CountryId(code.into()));
        let words = panel(460.0, |ui| {
            section(ui, &content, &world, &place);
        });
        expect(&words, &["Rebuilding costs", "Stop rebuilding"]);
    }
}
#[test]
fn the_map_shows_damage_everywhere_and_nothing_is_left_blank() {
    let (content, world, place) = hurt("DEU");
    let map = fills(&world);
    assert_eq!(map.len(), province_profiles().len());
    assert_eq!(map[place.as_str()], color(310));
    assert_eq!(map["JPN.tokyo"], color(0));
    // One ruined province does not paint the whole country.
    let share = province_profile(&place).unwrap().people;
    let whole = Some(Shade::plain(color(310 * share / 1000)));
    assert_eq!(shade(&world, "DEU"), whole);
    assert_eq!(hint(&content, &world, "JPN").unwrap(), "No lasting damage");
    assert!(hint(&content, &world, "DEU").unwrap().contains("31%"));
    assert_eq!(hint(&content, &world, &place), None);
    let mut light = world.clone();
    let s = light.strategy.as_mut().unwrap();
    s.devastation.get_mut(&place).unwrap().parts = BTreeMap::from([(Ruin::Battle, 15)]);
    let said = hint(&content, &light, &place).unwrap();
    assert!(said.contains("2%: hardly damaged"), "{said}");
    assert!(map_notes(&world, "JPN.tokyo").is_empty());
    assert_eq!(map_notes(&world, &place).len(), 1);
    let words = panel(460.0, |ui| {
        own_places(ui, &content, &world);
    });
    expect(&words, &["31% devastated"]);
    assert_eq!(legend().len(), 5);
}
