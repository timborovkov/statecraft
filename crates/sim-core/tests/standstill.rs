//! A government that does nothing gets into trouble, and can see why.
use sim_core::*;

fn content() -> Content {
    Content::grand_strategy_bundled().unwrap()
}
fn months(world: &mut World, content: &Content, count: u32) {
    world.advance(content, DaySpan::new(count * 30)).unwrap();
}
#[test]
fn an_idle_britain_loses_support_for_reasons_it_can_read() {
    let content = content();
    let me = CountryId("GBR".into());
    let mut idle = World::new(&content, me.clone(), 42).unwrap();
    months(&mut idle, &content, 5);
    assert_eq!(idle.standstill(&me), 0, "a slow start is forgiven");
    let early = idle.countries[&me].approval;
    months(&mut idle, &content, 19);
    let late = idle.countries[&me].approval;
    assert!(late < early - 8, "{early} -> {late}");
    let cost = idle.standstill_mood(&me);
    assert!(cost >= 10);
    let outlook = idle.approval_outlook(&content, &me).unwrap();
    assert!(outlook.parts.contains(&("Nothing gets done", -cost)));
    let names = |r: Reasons| r.into_iter().map(|(l, _)| l).collect::<Vec<_>>();
    assert!(names(idle.unrest_reasons(&me)).contains(&"Problems nobody deals with".into()));
    assert!(names(idle.legitimacy_reasons(&me)).contains(&"No results to show".into()));
    for word in ["Months without a decision", "A year without results"] {
        assert!(
            (idle.events.iter()).any(|e| e.country == me && e.text.contains(word)),
            "{word}"
        );
    }
    // Computer-led governments keep working, so the rule does not unsettle the world.
    let nations = &idle.strategy.as_ref().unwrap().nations;
    let still = nations.keys().filter(|c| idle.standstill(c) > 0).count();
    assert!(still <= 5, "{still} governments at a standstill");
}
#[test]
fn work_ends_a_standstill_and_a_glance_at_the_settings_does_not() {
    let content = content();
    let me = CountryId("GBR".into());
    let mut world = World::new(&content, me.clone(), 42).unwrap();
    months(&mut world, &content, 12);
    let before = world.standstill(&me);
    assert!(before >= 5);
    let act = |world: &mut World, action| {
        world.issue(&content, Action::Strategy { action }).unwrap();
    };
    act(
        &mut world,
        StrategyAction::Configure {
            difficulty: Difficulty::Standard,
            ambition: Ambition::Concert,
        },
    );
    months(&mut world, &content, 1);
    assert_eq!(world.standstill(&me), before + 1);
    act(
        &mut world,
        StrategyAction::StartAgenda {
            agenda: "growth_compact".into(),
        },
    );
    months(&mut world, &content, 2);
    assert!(world.standstill(&me) < before - 2);
    // The count survives a save.
    let copy: World = serde_json::from_slice(&serde_json::to_vec(&world).unwrap()).unwrap();
    assert_eq!(copy.standstill(&me), world.standstill(&me));
    assert_eq!(copy.hash(), world.hash());
}
