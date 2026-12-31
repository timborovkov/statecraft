//! Ambitions that belong to one country, with Britain as the first.
use sim_core::*;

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
fn goal(content: &Content, world: &World, ambition: Ambition, label: &str) -> AmbitionGoal {
    world
        .ambition_goals(content, ambition)
        .into_iter()
        .find(|g| g.label.contains(label))
        .unwrap_or_else(|| panic!("no goal about {label}"))
}
fn own(country: &str) -> Vec<Ambition> {
    Ambition::choices(&id(country))
        .into_iter()
        .filter(|a| a.country().is_some())
        .collect()
}

#[test]
fn a_country_offers_its_own_ambitions_before_the_general_ones() {
    let (content, mut britain) = new("GBR");
    let choices = Ambition::choices(&id("GBR"));
    assert_eq!(own("GBR").len(), 3);
    assert_eq!(choices.len(), 6);
    assert!(choices[..3].iter().all(|a| a.country() == Some("GBR")));
    for ambition in &choices {
        aim(&content, &mut britain, *ambition).unwrap();
        assert_eq!(britain.strategy.as_ref().unwrap().ambition, *ambition);
    }
    let (content, mut france) = new("FRA");
    assert_eq!(Ambition::choices(&id("FRA")).len(), 3);
    for ambition in own("GBR") {
        let refused = aim(&content, &mut france, ambition).unwrap_err();
        assert!(refused.contains(ambition.label()), "{refused}");
    }
    assert_eq!(
        france.strategy.as_ref().unwrap().ambition,
        Ambition::Prosperity
    );
}

#[test]
fn britain_starts_with_work_to_do_on_each_of_its_ambitions() {
    let (content, world) = new("GBR");
    for ambition in own("GBR") {
        let goals = world.ambition_goals(&content, ambition);
        let open = goals.iter().filter(|g| !g.met).count();
        assert!(open >= 3, "{ambition:?} has only {open} open goals");
        assert!(goals.iter().all(|g| !g.hint.is_empty()), "{ambition:?}");
        assert!(!ambition.text().is_empty());
    }
}

#[test]
fn every_open_goal_of_every_country_says_where_to_work_on_it() {
    let (content, world) = new("GBR");
    for ambition in Ambition::choices(&id("GBR")) {
        for g in world.ambition_goals(&content, ambition) {
            // The focus tree is named in the goal itself.
            let plain = g.label.contains("national focuses");
            assert!(plain || !g.hint.is_empty(), "{ambition:?}: {}", g.label);
        }
    }
}
#[test]
fn the_kingdom_is_not_held_by_force_or_after_a_nation_has_left() {
    let (content, mut world) = new("GBR");
    let union = Ambition::BritishUnion;
    assert!(goal(&content, &world, union, "Regions still governed").met);
    let support = goal(&content, &world, union, "Strongest movement").current;
    let scots = state(&mut world)
        .independence
        .movements
        .iter_mut()
        .find(|m| m.country == id("GBR") && m.homeland().iter().any(|p| p == "GBR.scotland"))
        .unwrap();
    let movement = scots.id;
    let action = StrategyAction::SelfRule(SelfRuleOrder::Revoke { movement });
    // Peace of mind elsewhere, so that only the lost parliament of the Scots counts.
    for m in &mut state(&mut world).independence.movements {
        m.memory = 0;
    }
    state(&mut world)
        .nations
        .get_mut(&id("GBR"))
        .unwrap()
        .influence = INFLUENCE_CAP;
    let mut forced = world.clone();
    forced.issue(&content, Action::Strategy { action }).unwrap();
    let wrongs = |w: &World| goal(&content, w, union, "Wrongs").current;
    assert!(wrongs(&forced) > wrongs(&world));

    // A region that has gone counts, however quiet the rest is.
    let leaving = state(&mut world)
        .independence
        .movements
        .iter_mut()
        .find(|m| m.id == movement)
        .unwrap();
    leaving.area = vec!["GBR.scotland".into()];
    leaving.self_rule = SelfRuleStatus::Separate;
    let left = goal(&content, &world, union, "Regions still governed");
    assert!(!left.met);
    assert_eq!(left.current, left.target - 1);
    assert!(support > 0);
}

#[test]
fn new_industry_counts_in_the_old_regions_only() {
    let (content, mut world) = new("GBR");
    let towns = Ambition::BritishTowns;
    let industry = |w: &World| goal(&content, w, towns, "Industry").current;
    let before = industry(&world);
    let build = |world: &mut World, place: &str| {
        let all = &mut state(world).provinces.provinces;
        all.get_mut(place).unwrap().levels[0] += 1;
    };
    build(&mut world, "GBR.london");
    assert_eq!(industry(&world), before);
    for (n, place) in OLD_TOWNS.iter().enumerate() {
        build(&mut world, place);
        assert_eq!(industry(&world), before + n as i64 + 1);
    }
    assert!(!goal(&content, &world, towns, "Decline").met);
}

#[test]
fn days_with_every_goal_met_are_banked_and_a_cooler_capital_stops_them() {
    let (content, mut world) = new("GBR");
    let bridge = Ambition::BritishBridge;
    aim(&content, &mut world, bridge).unwrap();
    world.advance(&content, DaySpan::new(1)).unwrap();
    assert_eq!(world.strategy.as_ref().unwrap().ambition_days, 0);
    let day = world.day;
    let s = state(&mut world);
    s.nations.get_mut(&id("GBR")).unwrap().prestige = 95;
    for (n, code) in ["USA", "USA", "FRA", "DEU", "DEU"].iter().enumerate() {
        s.statecraft.treaties.push(Treaty {
            id: 900_000 + n as u64,
            a: id("GBR"),
            b: id(code),
            a_gives: vec![],
            b_gives: vec![],
            signed: day,
            expires: CampaignDay::new(4000),
            years: 10,
            imposed: false,
        });
    }
    let warm = |world: &mut World, opinion: i32| {
        for r in &mut state(world).relations {
            let pair = [r.a.0.as_str(), r.b.0.as_str()];
            if pair.contains(&"GBR") && ["USA", "FRA", "DEU"].iter().any(|c| pair.contains(c)) {
                r.opinion = opinion;
            }
        }
    };
    warm(&mut world, 95);
    world.advance(&content, DaySpan::new(5)).unwrap();
    assert_eq!(world.strategy.as_ref().unwrap().ambition_days, 5);
    warm(&mut world, 40);
    world.advance(&content, DaySpan::new(2)).unwrap();
    assert_eq!(world.strategy.as_ref().unwrap().ambition_days, 3);
}

#[test]
fn a_british_ambition_survives_saving_and_stays_behind_when_the_player_leaves() {
    let (content, mut world) = new("GBR");
    aim(&content, &mut world, Ambition::BritishUnion).unwrap();
    world.advance(&content, DaySpan::new(20)).unwrap();
    let bytes = persistence::encode(&world, &content).unwrap();
    assert_eq!(persistence::decode(&bytes, &content).unwrap(), world);

    let action = StrategyAction::TakeOver { country: id("FRA") };
    let quote = world.strategy_quote(&content, &id("GBR"), &action).unwrap();
    assert!(quote.lines.iter().any(|l| l.contains("Golden Age")));
    world.issue(&content, Action::Strategy { action }).unwrap();
    assert_eq!(
        world.strategy.as_ref().unwrap().ambition,
        Ambition::Prosperity
    );
    world.advance(&content, DaySpan::new(20)).unwrap();
    world.validate(&content).unwrap();
    let again = persistence::replay(&world, &content).unwrap();
    assert_eq!(again.hash(), world.hash());
}
