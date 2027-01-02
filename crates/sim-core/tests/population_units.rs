use sim_core::*;

#[test]
fn a_population_outside_the_range_is_refused() {
    let raw = include_str!("../../../data/synthetic-test.json");
    for invalid in [
        serde_json::json!(-1),
        serde_json::json!(999),
        serde_json::json!(2_000_000_001_u64),
        serde_json::json!(1_000.5),
        serde_json::json!("1000000"),
    ] {
        let mut data: serde_json::Value = serde_json::from_str(raw).unwrap();
        data["countries"][0]["population"] = invalid;
        assert!(Content::from_json(&data.to_string()).is_err());
    }
}

#[test]
fn uneven_typed_census_initializes_exact_cohorts_and_retains_the_published_progression() {
    let mut content =
        Content::from_json(include_str!("../../../data/synthetic-test.json")).unwrap();
    let country = CountryId("AUR".into());
    content
        .countries
        .iter_mut()
        .find(|definition| definition.id == country)
        .unwrap()
        .population = Population(1_000_003);
    content.validate().unwrap();
    let mut world = World::new(&content, country.clone(), 17).unwrap();
    assert_eq!(
        world
            .player_country()
            .households
            .iter()
            .map(|group| u128::from(group.population.0))
            .sum::<u128>(),
        1_000_003
    );
    world.advance(&content, DaySpan::new(61)).unwrap();
    assert_eq!(
        world.player_country().population,
        content.country(&country).unwrap().population
    );
    assert_eq!(world.hash(), 0x1de9f0670f03a23a);
    assert_eq!(world, persistence::replay(&world, &content).unwrap());
    let bytes = persistence::encode(&world, &content).unwrap();
    assert_eq!(world, persistence::decode(&bytes, &content).unwrap());
}
