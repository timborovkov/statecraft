//! Promises with a date: made, kept, broken, saved and replayed.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn britain() -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id("GBR"), 2000).unwrap();
    nation(&mut world).influence = INFLUENCE_CAP;
    (content, world)
}
fn state(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn nation(world: &mut World) -> &mut Nation {
    state(world).nations.get_mut(&id("GBR")).unwrap()
}
fn polity(world: &World) -> &Polity {
    world.politics_of(&id("GBR")).unwrap()
}
fn run(world: &mut World, content: &Content, days: u32) {
    world.advance(content, DaySpan::new(days)).unwrap();
    world.validate(content).unwrap();
}
fn offer(world: &World, content: &Content, wanted: fn(&PromiseOffer) -> bool) -> PromiseOffer {
    let offers = world.promise_offers(content, &id("GBR"));
    let found = offers.iter().find(|o| wanted(o)).cloned();
    found.unwrap_or_else(|| panic!("not offered: {offers:?}"))
}
fn give(world: &mut World, content: &Content, o: &PromiseOffer) -> Result<(), String> {
    let action = StrategyAction::Promise {
        to: o.to.clone(),
        goal: o.goal.clone(),
    };
    world.issue(content, Action::Strategy { action })
}
fn to_voters(o: &PromiseOffer) -> bool {
    o.to == PromiseTo::Voters && matches!(o.goal, PromiseGoal::Focus(_))
}
fn to_party(o: &PromiseOffer) -> bool {
    matches!(o.to, PromiseTo::Wing(_))
}
fn told(world: &World, words: &str) -> bool {
    world.events.iter().any(|e| e.text.contains(words))
}

#[test]
fn a_kept_promise_to_voters_earns_trust() {
    let (content, mut world) = britain();
    let o = offer(&world, &content, to_voters);
    let PromiseGoal::Focus(goal) = o.goal.clone() else {
        unreachable!()
    };
    let mood = |w: &World| {
        w.strategy.as_ref().unwrap().nations[&id("GBR")].modifier(EffectKind::PublicMood)
    };
    let before = mood(&world);
    give(&mut world, &content, &o).unwrap();
    assert!(mood(&world) > before, "a promise helps at once");
    // The same promise cannot be made twice.
    assert!(
        give(&mut world, &content, &o)
            .unwrap_err()
            .contains("already given your word")
    );

    // Finish what was promised, one focus after the other.
    for key in world.focus_path(&content, &id("GBR"), &goal) {
        nation(&mut world).influence = INFLUENCE_CAP;
        let action = StrategyAction::Focus(FocusOrder::Start { focus: key.into() });
        world.issue(&content, Action::Strategy { action }).unwrap();
        while !nation(&mut world).completed.iter().any(|c| c == key) {
            run(&mut world, &content, 5);
        }
    }
    run(&mut world, &content, 1);
    assert!(world.promises_of(&id("GBR")).is_empty());
    assert!(told(&world, "Promise kept"));
    let trust: Vec<i32> = (polity(&world).memories.iter())
        .filter(|m| m.reason.starts_with("Kept its word"))
        .map(|m| m.amount)
        .collect();
    assert_eq!(trust, [6]);
}
#[test]
fn a_broken_promise_costs_more_than_it_brought() {
    let (content, mut world) = britain();
    let o = offer(&world, &content, to_voters);
    give(&mut world, &content, &o).unwrap();
    let due = world.promises_of(&id("GBR"))[0].due;
    assert_eq!(due.units(), world.day.units() + o.days);
    while world.day < due {
        run(&mut world, &content, 15);
    }
    assert!(world.promises_of(&id("GBR")).is_empty());
    assert!(told(&world, "Promise broken"));
    let cost: i32 = (polity(&world).memories.iter())
        .filter(|m| m.reason.starts_with("Broke its word"))
        .map(|m| m.amount)
        .sum();
    assert_eq!(cost, -8);
    let state = world.strategy.as_ref().unwrap();
    let resent = (state.nations[&id("GBR")].modifiers.iter())
        .any(|m| m.source.starts_with("Broke its word") && m.amount < 0);
    assert!(resent);
}
#[test]
fn a_wing_and_an_ally_remember_too() {
    let (content, mut world) = britain();
    let o = offer(&world, &content, to_party);
    let PromiseTo::Wing(wing) = o.to else {
        unreachable!()
    };
    let mood = |w: &World| w.own_party(&id("GBR")).unwrap().faction(wing).mood;
    let before = mood(&world);
    give(&mut world, &content, &o).unwrap();
    assert!(mood(&world) > before);

    let friend = {
        let state = world.strategy.as_ref().unwrap();
        let mut all = state.nations.keys().filter(|c| **c != id("GBR"));
        all.find(|c| state.has_pact(&id("GBR"), c, Pact::Alliance))
            .cloned()
    }
    .expect("an ally at the start");
    let o = (world.promise_offers(&content, &id("GBR")).into_iter())
        .find(|o| {
            matches!(&o.to, PromiseTo::Ally(_)) && matches!(o.goal, PromiseGoal::Readiness(_))
        })
        .expect("allies want ready forces");
    let PromiseTo::Ally(ally) = o.to.clone() else {
        unreachable!()
    };
    let _ = friend;
    give(&mut world, &content, &o).unwrap();
    let trust = world.trust(&ally, &id("GBR"));
    nation(&mut world).readiness = 95;
    run(&mut world, &content, 1);
    assert!(world.trust(&ally, &id("GBR")) > trust);
    assert!(told(&world, "Promise kept"));
}
#[test]
fn peace_is_broken_by_an_attack_and_promises_are_few() {
    let (content, mut world) = britain();
    let peace = offer(&world, &content, |o| {
        o.goal == PromiseGoal::Peace && o.to == PromiseTo::Voters
    });
    give(&mut world, &content, &peace).unwrap();
    let mut given = 1;
    let mut last = Ok(());
    for o in world.promise_offers(&content, &id("GBR")) {
        last = give(&mut world, &content, &o);
        given += usize::from(last.is_ok());
    }
    assert_eq!(given, MAX_PROMISES);
    assert!(last.is_err());
    let day = world.day;
    let next = state(&mut world).next_id;
    state(&mut world).next_id += 1;
    state(&mut world).wars.push(War {
        id: next,
        attacker: id("GBR"),
        defender: id("RUS"),
        attackers: vec![id("GBR")],
        defenders: vec![id("RUS")],
        goal: WarGoal::Humiliate,
        started: day,
        score: 0,
        battles: vec![],
        attacker_losses: 0,
        defender_losses: 0,
        offensives: vec![],
    });
    world.advance(&content, DaySpan::new(1)).unwrap();
    assert!(told(&world, "Promise broken"));
    assert!(
        world
            .promises_of(&id("GBR"))
            .iter()
            .all(|p| p.goal != PromiseGoal::Peace)
    );
}
#[test]
fn open_promises_survive_saving_and_replay() {
    let (content, mut world) = britain();
    for wanted in [to_voters as fn(&PromiseOffer) -> bool, to_party] {
        let o = offer(&world, &content, wanted);
        give(&mut world, &content, &o).unwrap();
    }
    run(&mut world, &content, 40);
    let bytes = persistence::encode(&world, &content).unwrap();
    let mut again = persistence::decode(&bytes, &content).unwrap();
    assert_eq!(again, world);
    run(&mut world, &content, 60);
    run(&mut again, &content, 60);
    assert_eq!(world.hash(), again.hash());
}
