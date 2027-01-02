//! Disasters, epidemics and climate as a player meets them: orders, saves and unattended
//! years. Frequencies and rules against many seeds are tested next to the code in
//! `strategy/shocks/tests.rs`.
use sim_core::*;

fn campaign(code: &str, seed: u64) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, CountryId(code.into()), seed).unwrap();
    let me = world.player.clone();
    let n = world
        .strategy
        .as_mut()
        .unwrap()
        .nations
        .get_mut(&me)
        .unwrap();
    n.influence = INFLUENCE_CAP;
    (content, world)
}
fn order(content: &Content, world: &mut World, order: ShockOrder) {
    let action = Action::Strategy {
        action: StrategyAction::Shock(order),
    };
    world.issue(content, action).unwrap();
    world.validate(content).unwrap();
}

#[test]
fn protection_carbon_and_rules_are_priced_orders() {
    let (content, mut world) = campaign("TUR", 4);
    let me = world.player.clone();
    let now = world.protection(&me).level[Safeguard::Codes as usize];
    assert!(now < 3);
    let same = StrategyAction::Shock(ShockOrder::Protect {
        what: Safeguard::Codes,
        level: now,
    });
    assert!(world.strategy_quote(&content, &me, &same).is_err());
    let cash = world.player_country().available_cash();
    order(
        &content,
        &mut world,
        ShockOrder::Protect {
            what: Safeguard::Codes,
            level: 3,
        },
    );
    assert!(world.player_country().available_cash().0 < cash.0);
    order(&content, &mut world, ShockOrder::Carbon { level: 1 });
    order(
        &content,
        &mut world,
        ShockOrder::SetCurb {
            curb: Curb::Restrict,
        },
    );
    order(
        &content,
        &mut world,
        ShockOrder::ShareVaccines { share: true },
    );
    let p = world.protection(&me);
    assert_eq!((p.carbon, p.curb, p.shares), (1, Curb::Restrict, true));
    let n = &world.strategy.as_ref().unwrap().nations[&me];
    for source in ["Protection against disasters", "Carbon policy", "Epidemic"] {
        assert!(
            n.modifiers
                .iter()
                .any(|m| m.source == source && m.amount < 0),
            "{source}"
        );
    }
}
#[test]
fn unattended_years_stay_valid_and_a_save_carries_everything() {
    let (content, mut world) = campaign("PAK", 11);
    for _ in 0..12 {
        world.advance(&content, DaySpan::new(120)).unwrap();
        world.validate(&content).unwrap();
    }
    let s = &world.strategy.as_ref().unwrap().shocks;
    assert!(!s.disasters.is_empty() && s.warming > 0);
    // The dead are buried once a month and leave the books of the population. Only those of
    // the same day wait: the month of a drought is counted after the burials.
    assert_eq!(world.day.units() % 30, 0);
    let state = world.strategy.as_ref().unwrap();
    for (place, dead) in &s.toll {
        let holder = state.province_holder(place).unwrap();
        let fresh = (s.disasters.iter()).any(|d| {
            d.holder == holder
                && (d.day == world.day
                    || d.hazard == Hazard::Drought && d.over.is_none_or(|o| o == world.day))
        });
        assert!(fresh, "{place}: {dead:?}");
    }
    // Every government the computer runs has answered what struck it.
    for d in s
        .disasters
        .iter()
        .filter(|d| d.size >= 3 && d.over.is_some())
    {
        assert!(d.answer.is_some() || d.holder == "PAK", "{d:?}");
    }
    let text = serde_json::to_string(&world).unwrap();
    let mut loaded: World = serde_json::from_str(&text).unwrap();
    assert_eq!(loaded.hash(), world.hash());
    world.advance(&content, DaySpan::new(60)).unwrap();
    loaded.advance(&content, DaySpan::new(60)).unwrap();
    assert_eq!(loaded.hash(), world.hash());
}
/// Papers about disasters wait while the clock runs. Answered or left alone, two years as
/// India come out the same from a save and from the list of orders.
#[test]
fn answers_to_disasters_survive_a_save_and_a_replay() {
    let (content, world) = campaign("IND", 2000);
    // An untouched campaign: a replay starts from the same opening.
    let mut world = World::new(&content, world.player, 2000).unwrap();
    let mut given = 0;
    while world.day.units() < 730 {
        world.advance(&content, DaySpan::new(10)).unwrap();
        let open = world.strategy.as_ref().unwrap().decisions.clone();
        for d in open.iter().filter(|d| d.waits() && d.id % 2 == 0) {
            let action = StrategyAction::ResolveDecision {
                decision: d.id,
                option: 0,
            };
            world.issue(&content, Action::Strategy { action }).unwrap();
            given += 1;
        }
    }
    let shocks = &world.strategy.as_ref().unwrap().shocks;
    let left = (shocks.disasters.iter())
        .filter(|d| d.holder == "IND" && d.answer == Some(ReliefAnswer::Nothing))
        .count();
    assert!(given > 0 && left > 0, "{given} {left}");
    let bytes = persistence::encode(&world, &content).unwrap();
    assert_eq!(persistence::decode(&bytes, &content).unwrap(), world);
    assert_eq!(persistence::replay(&world, &content).unwrap(), world);
}
#[test]
fn a_save_from_before_disasters_still_opens() {
    let (content, world) = campaign("FRA", 3);
    let mut value = serde_json::to_value(&world).unwrap();
    let state = value["strategy"].as_object_mut().unwrap();
    state.remove("shocks");
    let mut old: World = serde_json::from_value(value).unwrap();
    old.advance(&content, DaySpan::new(90)).unwrap();
    old.validate(&content).unwrap();
}
/// A province that broke away governs itself: no government and no smaller state holds it.
#[test]
fn a_province_that_broke_away_can_ask_the_world_for_help() {
    let (content, mut world) = campaign("TUR", 4);
    let me = world.player.clone();
    for (n, code) in ["IND", "BRA", "POL"].into_iter().enumerate() {
        let state = world.strategy.as_ref().unwrap();
        let free = state.provinces_of(code).nth(1).unwrap().0.to_string();
        world.transfer_province(&free, &free).unwrap();
        let (day, state) = (world.day, world.strategy.as_mut().unwrap());
        let id = state.next_id;
        state.next_id += 1;
        state.shocks.disasters.push(Disaster {
            id,
            hazard: Hazard::Quake,
            day,
            holder: free.clone(),
            province: free,
            also: vec![],
            places: 1,
            size: 4,
            dead: 3000 + n as i64,
            homeless: 20_000,
            loss: 500,
            ready: 100,
            over: Some(day),
            answer: Some(ReliefAnswer::Local),
            appeal: Some(day),
            helpers: vec![],
            hidden: false,
        });
        // Nobody can hold influence there, so none is promised.
        let send = StrategyAction::Shock(ShockOrder::SendRelief { disaster: id });
        let quote = world.strategy_quote(&content, &me, &send).unwrap();
        assert!(
            !quote.lines.iter().any(|l| l.contains("influence share")),
            "{quote:?}"
        );
    }
    world.advance(&content, DaySpan::new(16)).unwrap();
    world.validate(&content).unwrap();
}
