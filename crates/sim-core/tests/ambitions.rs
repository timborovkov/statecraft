//! Ambitions that fit the situation of a country, whichever country it is.
use sim_core::*;

/// Different sizes, incomes, regions and systems of rule, with nobody as the model.
const VARIED: [&str; 12] = [
    "BRA", "CHN", "CUB", "DEU", "GBR", "IND", "IRN", "JPN", "EGY", "PRK", "SAU", "TUR",
];
fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn new(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id(player), 2000).unwrap();
    (content, world)
}
fn aim(content: &Content, world: &mut World, ambition: Ambition) -> Result<(), String> {
    let action = StrategyAction::Configure {
        difficulty: Difficulty::Standard,
        ambition,
    };
    world.issue(content, Action::Strategy { action })
}
fn state(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn now(world: &World) -> &StrategyState {
    world.strategy.as_ref().unwrap()
}
/// The ambitions that a country's situation calls for.
fn own(content: &Content, world: &World, country: &CountryId) -> Vec<Ambition> {
    let mut all = world.ambition_choices(content, country);
    all.retain(|a| !a.general());
    all
}
fn goal(content: &Content, world: &World, ambition: Ambition, label: &str) -> AmbitionGoal {
    world
        .ambition_goals(content, ambition)
        .into_iter()
        .find(|g| g.label.contains(label))
        .unwrap_or_else(|| panic!("no goal about {label}"))
}

#[test]
fn every_playable_country_has_ambitions_that_fit_it() {
    let content = Content::grand_strategy_world().unwrap();
    let world = World::new(&content, id("NZL"), 2000).unwrap();
    let mut seen = std::collections::BTreeMap::<Ambition, usize>::new();
    assert!(world.countries.len() >= 170);
    for country in world.countries.keys() {
        let who = &country.0;
        let choices = world.ambition_choices(&content, country);
        let own = own(&content, &world, country);
        assert!(!own.is_empty(), "{who} has no ambition of its own");
        // What the situation calls for comes first, then the same three for everybody.
        assert_eq!(choices[..own.len()], own, "{who}");
        assert_eq!(choices.len(), own.len() + 3, "{who}");
        for ambition in own {
            *seen.entry(ambition).or_default() += 1;
            let subject = world.ambition_subject(&content, country, ambition).unwrap();
            let text = world.ambition_text(&content, ambition, &subject);
            assert!(
                text.len() > 40 && !text.contains(['{', '}']) && !text.contains("  "),
                "{who}: {text}"
            );
            assert!(text.chars().next().unwrap().is_uppercase(), "{who}: {text}");
            let goals = world.ambition_progress(&content, country, ambition, &subject);
            assert!(goals.len() >= 4, "{who} {ambition:?}");
            let open = goals.iter().filter(|g| !g.met).count();
            assert!(open >= 1, "{who} {ambition:?} is reached before it begins");
            for g in goals {
                assert!(!g.hint.is_empty(), "{who} {ambition:?}: {}", g.label);
            }
        }
    }
    // Nothing in the list was made for one country only.
    for ambition in Ambition::ALL.iter().filter(|a| !a.general()) {
        let n = seen.get(ambition).copied().unwrap_or(0);
        assert!(n >= 3, "{ambition:?} fits only {n}");
    }
}

#[test]
fn the_situation_decides_and_not_the_name() {
    let (content, mut world) = new("BRA");
    let brazil = id("BRA");
    // A sanctioned country has an embargo to outlast, whoever it is.
    assert!(!own(&content, &world, &brazil).contains(&Ambition::Embargo));
    let mut case = now(&world)
        .trade
        .against(&id("CUB"))
        .next()
        .unwrap()
        .clone();
    assert!(own(&content, &world, &id("CUB")).contains(&Ambition::Embargo));
    case.target = brazil.clone();
    state(&mut world).trade.sanctions.push(case);
    assert!(own(&content, &world, &brazil).contains(&Ambition::Embargo));
    // When a movement is content, the country is no longer in danger of breaking up.
    let turkey = id("TUR");
    assert!(own(&content, &world, &turkey).contains(&Ambition::Union));
    let all = &mut state(&mut world).independence.movements;
    all.retain(|m| m.country != turkey);
    assert!(!own(&content, &world, &turkey).contains(&Ambition::Union));
}

#[test]
fn an_ambition_keeps_its_places_and_targets_once_chosen() {
    for code in VARIED {
        let (content, mut world) = new(code);
        let me = id(code);
        for ambition in world.ambition_choices(&content, &me) {
            let fresh = world.ambition_subject(&content, &me, ambition);
            aim(&content, &mut world, ambition).unwrap();
            assert_eq!(now(&world).ambition, ambition);
            assert_eq!(Some(now(&world).ambition_subject.clone()), fresh);
        }
        let ambition = own(&content, &world, &me)[0];
        aim(&content, &mut world, ambition).unwrap();
        let chosen = now(&world).ambition_subject.clone();
        world.advance(&content, DaySpan::new(20)).unwrap();
        assert_eq!(now(&world).ambition_subject, chosen, "{code}");
        // Nor do they change when the same aim is confirmed with another difficulty.
        aim(&content, &mut world, ambition).unwrap();
        assert_eq!(now(&world).ambition_subject, chosen, "{code}");
        let bytes = persistence::encode(&world, &content).unwrap();
        assert_eq!(persistence::decode(&bytes, &content).unwrap(), world);
    }
}

#[test]
fn every_ambition_that_does_not_fit_is_refused() {
    for code in VARIED {
        let (content, mut world) = new(code);
        let choices = world.ambition_choices(&content, &id(code));
        for ambition in Ambition::ALL.iter().filter(|a| !choices.contains(a)) {
            assert!(world.ambition_goals(&content, *ambition).is_empty());
            let refused = aim(&content, &mut world, *ambition).unwrap_err();
            assert!(refused.contains(ambition.label()), "{refused}");
        }
        assert_eq!(now(&world).ambition, Ambition::Prosperity);
    }
}

#[test]
fn growth_counts_from_the_day_an_ambition_is_chosen() {
    let (content, mut world) = new("IND");
    let target = |world: &World| goal(&content, world, Ambition::Poverty, "Output").target;
    assert_eq!(target(&world), 200);
    let book = state(&mut world).economy.books.get_mut("IND").unwrap();
    book.grown = book.grown * 3 / 2;
    assert_eq!(target(&world), 300);
}

#[test]
fn a_region_that_leaves_counts_against_holding_the_country_together() {
    for code in ["CAN", "GBR", "IND", "TUR"] {
        let (content, mut world) = new(code);
        let union = Ambition::Union;
        aim(&content, &mut world, union).unwrap();
        let before = goal(&content, &world, union, "Regions under");
        let place = now(&world).ambition_subject.places[0].clone();
        let leaving = (state(&mut world).independence.movements.iter_mut())
            .find(|m| m.country == id(code))
            .unwrap();
        leaving.area = vec![place];
        leaving.self_rule = SelfRuleStatus::Separate;
        let left = goal(&content, &world, union, "Regions under");
        assert!(!left.met, "{code}");
        assert_eq!(left.current, before.current - 1, "{code}");
        assert_eq!(left.target, before.target, "{code}");
    }
}

#[test]
fn new_industry_counts_only_in_the_regions_the_ambition_is_about() {
    for (code, ambition) in [
        ("GBR", Ambition::OldIndustry),
        ("POL", Ambition::OldIndustry),
        ("BRA", Ambition::Regions),
        ("EGY", Ambition::Regions),
    ] {
        let (content, mut world) = new(code);
        if !own(&content, &world, &id(code)).contains(&ambition) {
            panic!("{code} {ambition:?}");
        }
        aim(&content, &mut world, ambition).unwrap();
        let industry = |w: &World| goal(&content, w, ambition, "Industry").current;
        let before = industry(&world);
        let places = now(&world).ambition_subject.places.clone();
        let elsewhere = (province_profiles().iter())
            .find(|p| p.country == id(code) && !places.contains(&p.id))
            .unwrap();
        let build = |world: &mut World, place: &str| {
            let all = &mut state(world).provinces.provinces;
            all.get_mut(place).unwrap().levels[0] += 1;
        };
        build(&mut world, &elsewhere.id);
        assert_eq!(industry(&world), before, "{code}");
        build(&mut world, &places[0]);
        assert_eq!(industry(&world), before + 1, "{code}");
    }
}

#[test]
fn keeping_the_system_and_opening_it_pull_in_opposite_directions() {
    for code in ["CHN", "CUB", "PRK", "SAU"] {
        let (content, world) = new(code);
        let choices = own(&content, &world, &id(code));
        assert!(choices.contains(&Ambition::Regime), "{code}");
        assert!(choices.contains(&Ambition::Opening), "{code}");
        assert!(goal(&content, &world, Ambition::Regime, "Free elections").met);
        assert!(!goal(&content, &world, Ambition::Opening, "Free elections").met);
    }
}

#[test]
fn days_with_every_goal_met_are_banked_and_lost_again() {
    let (content, mut world) = new("CUB");
    aim(&content, &mut world, Ambition::Regime).unwrap();
    let calm = |world: &mut World, unrest: i32| {
        let p = &mut state(world).politics.countries.get_mut(&id("CUB")).unwrap();
        (p.legitimacy, p.loyalty, p.succession, p.unrest) = (90, 90, 90, unrest);
    };
    for _ in 0..5 {
        calm(&mut world, 0);
        world.advance(&content, DaySpan::new(1)).unwrap();
    }
    assert_eq!(now(&world).ambition_days, 5);
    for _ in 0..2 {
        calm(&mut world, 60);
        world.advance(&content, DaySpan::new(1)).unwrap();
    }
    assert_eq!(now(&world).ambition_days, 3);
}

#[test]
fn an_ambition_moves_along_only_where_it_fits_the_new_country() {
    let (content, mut world) = new("SAU");
    aim(&content, &mut world, Ambition::Regime).unwrap();
    world.advance(&content, DaySpan::new(20)).unwrap();
    let mut go = |from: &str, to: &str, keeps: bool| {
        let action = StrategyAction::TakeOver { country: id(to) };
        let quote = world.strategy_quote(&content, &id(from), &action).unwrap();
        let lost = quote.lines.iter().any(|l| l.contains("Golden Age"));
        assert_eq!(lost, !keeps, "{to}");
        world.issue(&content, Action::Strategy { action }).unwrap();
        let kept = now(&world).ambition == Ambition::Regime;
        assert_eq!(kept, keeps, "{to}");
    };
    go("SAU", "CHN", true);
    go("CHN", "FRA", false);
    world.advance(&content, DaySpan::new(20)).unwrap();
    world.validate(&content).unwrap();
    let again = persistence::replay(&world, &content).unwrap();
    assert_eq!(again.hash(), world.hash());
}
