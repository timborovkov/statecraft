//! A debt brake binds: deficits are measured, and breaking the rule costs trust.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn britain() -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("GBR"), 2000).unwrap();
    (content, world)
}
fn purse(world: &mut World) -> &mut PublicFinance {
    let state = world.strategy.as_mut().unwrap();
    state.finance.nations.get_mut(&id("GBR")).unwrap()
}
fn run(world: &mut World, content: &Content, days: u32) {
    world.advance(content, DaySpan::new(days)).unwrap();
    world.validate(content).unwrap();
}
/// Move money abroad, as a government does that spends more than it takes in.
fn overspend(world: &mut World, content: &Content, bps: i64) {
    let size = content.country(&id("GBR")).unwrap().gdp.units();
    let millions = -(size * bps / 10_000);
    if millions != 0 {
        let action = StrategyAction::Cheat(CheatOrder::Money { millions });
        world.issue(content, Action::Strategy { action }).unwrap();
    }
}
fn legitimacy_memories(world: &World) -> Vec<(String, i32)> {
    let state = world.strategy.as_ref().unwrap();
    let memories = &state.politics.countries[&id("GBR")].memories;
    let ours = |m: &&Memory| m.topic == MemoryTopic::Legitimacy && m.reason.contains("budget rule");
    (memories.iter().filter(ours))
        .map(|m| (m.reason.clone(), m.amount))
        .collect()
}
/// Complete the national focus that promises binding budget rules.
fn bind(world: &mut World, content: &Content) {
    let state = world.strategy.as_mut().unwrap();
    state.nations.get_mut(&id("GBR")).unwrap().influence = INFLUENCE_CAP;
    let action = StrategyAction::Focus(FocusOrder::Start {
        focus: "growth_compact".into(),
    });
    world.issue(content, Action::Strategy { action }).unwrap();
    assert!(world.budget_room(content, &id("GBR")).is_none());
    run(world, content, 75);
}
#[test]
fn binding_budget_rules_bind() {
    let (content, mut world) = britain();
    bind(&mut world, &content);
    let me = id("GBR");
    assert_eq!(
        world.public_finance(&me).unwrap().office.rule,
        BudgetRule::Brake
    );
    let room = world.budget_room(&content, &me).unwrap();
    assert!(room.left.0 > 0 && !room.broken);

    // Spending within the limit goes unpunished.
    run(&mut world, &content, 40);
    assert!(legitimacy_memories(&world).is_empty());
    let score = |w: &World| -> i32 {
        w.credit_score_parts(&content, &me)
            .iter()
            .map(|p| p.1)
            .sum()
    };
    let trusted = score(&world);

    overspend(&mut world, &content, 500);
    run(&mut world, &content, 31);
    assert!(world.budget_room(&content, &me).unwrap().broken);
    let cost = legitimacy_memories(&world);
    assert!(cost.len() == 1 && cost[0].1 <= -5, "{cost:?}");
    assert!(score(&world) < trusted, "lenders notice");
    // One breach a year is one scandal, not twelve.
    run(&mut world, &content, 31);
    assert_eq!(legitimacy_memories(&world).len(), 1);

    let bytes = persistence::encode(&world, &content).unwrap();
    let mut again = persistence::decode(&bytes, &content).unwrap();
    run(&mut world, &content, 60);
    run(&mut again, &content, 60);
    assert_eq!(world.hash(), again.hash());
}
#[test]
fn a_year_within_the_rule_earns_trust_and_a_second_breach_costs_more() {
    let (content, mut world) = britain();
    bind(&mut world, &content);
    let me = id("GBR");
    let ends = world.budget_room(&content, &me).unwrap().ends;
    // Keep the books level, so that only the rule is being tested.
    while world.day < ends {
        let level = world.countries[&me].debt.0 - world.countries[&me].accounts.treasury.0;
        run(&mut world, &content, 5);
        let now = world.countries[&me].debt.0 - world.countries[&me].accounts.treasury.0;
        let size = content.country(&me).unwrap().gdp.units();
        overspend(&mut world, &content, (level - now) * 10_000 / size);
    }
    run(&mut world, &content, 31);
    assert!(legitimacy_memories(&world).iter().any(|m| m.1 > 0));
    let mut costs = vec![];
    for _ in 0..2 {
        overspend(&mut world, &content, 450);
        run(&mut world, &content, 31);
        let worst = legitimacy_memories(&world).iter().map(|m| m.1).min();
        costs.push(worst.unwrap());
        let watch = purse(&mut world).office.watch.as_mut().unwrap();
        watch.broken = false;
        world
            .strategy
            .as_mut()
            .unwrap()
            .politics
            .countries
            .get_mut(&me)
            .unwrap()
            .memories
            .clear();
    }
    assert!(costs[1] < costs[0], "{costs:?}");
}
#[test]
fn orders_warn_before_they_break_the_rule() {
    let (content, mut world) = britain();
    bind(&mut world, &content);
    let me = id("GBR");
    let size = content.country(&me).unwrap().gdp.units();
    let order = StrategyAction::Finance(FinanceOrder::GiveBack {
        amount: Money(size * 2 / 100),
    });
    let warned = |world: &World| {
        let quote = world.strategy_terms(&content, &me, &order).unwrap();
        quote
            .lines
            .iter()
            .any(|l| l.contains("Breaks your budget rule"))
    };
    assert!(!warned(&world));
    overspend(&mut world, &content, 200);
    assert!(warned(&world));
}
#[test]
fn a_planned_deficit_names_the_day_it_breaks_the_rule() {
    let (content, mut world) = britain();
    let me = id("GBR");
    let size = content.country(&me).unwrap().gdp.units();
    let start = CampaignDay::new(world.day.units() + 20);
    let day =
        |world: &World, daily: i64| world.budget_breach_day(&content, &me, start, Money(daily));
    assert_eq!(day(&world, size / 1_000), None, "no rule, no breach");
    bind(&mut world, &content);
    let room = world.budget_room(&content, &me).unwrap();
    let daily = room.left.0 / 50;
    let breach = day(&world, daily).expect("fifty days of room");
    assert!((50..=52).contains(&(breach.units() - start.max(world.day).units())));
    assert_eq!(
        day(&world, room.left.0 / 2_000),
        None,
        "too small this year"
    );
    assert_eq!(day(&world, -daily), None, "a surplus");
}
#[test]
fn the_rule_binds_every_playable_country() {
    let content = Content::grand_strategy_world().unwrap();
    let mut world = World::new(&content, id("NZL"), 2000).unwrap();
    let all: Vec<CountryId> = world.countries.keys().cloned().collect();
    assert!(all.len() > 170);
    let state = world.strategy.as_mut().unwrap();
    for who in &all {
        state.finance.nations.get_mut(who).unwrap().office.rule = BudgetRule::Brake;
    }
    run(&mut world, &content, 31);
    // Governments with little debt may abolish a rule they do not need.
    let bound = |world: &World| -> Vec<CountryId> {
        let list = all
            .iter()
            .filter(|c| world.budget_room(&content, c).is_some());
        list.cloned().collect()
    };
    for who in &bound(&world) {
        let room = world.budget_room(&content, who).unwrap();
        assert!(!room.broken, "{} broke the rule at once", who.0);
        // Everyone has spent far more than the limit allows.
        let size = content.country(who).unwrap().gdp.units();
        let purse = world
            .strategy
            .as_mut()
            .unwrap()
            .finance
            .nations
            .get_mut(who);
        let watch = purse.unwrap().office.watch.as_mut().unwrap();
        watch.opening += size * 9 / 100;
    }
    run(&mut world, &content, 31);
    let left = bound(&world);
    assert!(left.len() > 120, "{} countries kept the rule", left.len());
    for who in &left {
        let room = world.budget_room(&content, who).unwrap();
        let memories = &world.politics_of(who).unwrap().memories;
        let blamed = (memories.iter())
            .any(|m| m.topic == MemoryTopic::Legitimacy && m.reason.contains("budget rule"));
        assert_eq!(room.broken, !room.suspended, "{}: {room:?}", who.0);
        assert_eq!(blamed, room.broken, "{}", who.0);
    }
}
/// A falling currency makes debt in foreign money heavier. That is no deficit, and no
/// government breaks its word by it.
#[test]
fn a_falling_currency_breaks_no_rule() {
    let content = Content::grand_strategy_world().unwrap();
    let mut world = World::new(&content, id("NZL"), 2000).unwrap();
    let all: Vec<CountryId> = world.countries.keys().cloned().collect();
    for purse in world
        .strategy
        .as_mut()
        .unwrap()
        .finance
        .nations
        .values_mut()
    {
        purse.office.rule = BudgetRule::Brake;
    }
    run(&mut world, &content, 31);
    let mut before = std::collections::BTreeMap::new();
    for who in &all {
        if let Some(room) = world.budget_room(&content, who) {
            before.insert(who.clone(), (room.deficit, world.countries[who].debt.0));
        }
        let state = world.strategy.as_mut().unwrap();
        let purse = state.finance.nations.get_mut(who).unwrap();
        purse.currency_mark = (purse.currency * 3 / 2).min(20_000);
    }
    run(&mut world, &content, 31);
    let mut heavier = 0;
    for (who, (deficit, debt)) in &before {
        let Some(room) = world.budget_room(&content, who) else {
            continue;
        };
        let size = content.country(who).unwrap().gdp.units();
        let more = (world.countries[who].debt.0 - debt) * 10_000 / size;
        if more < 600 {
            continue;
        }
        heavier += 1;
        assert!(!room.broken, "{}: {room:?}, debt +{more}", who.0);
        assert!(room.deficit - deficit < 300, "{}: {room:?}", who.0);
    }
    assert!(heavier > 30, "{heavier}");
}
#[test]
fn a_war_suspends_the_rule_and_peace_begins_a_new_year() {
    let (content, mut world) = britain();
    bind(&mut world, &content);
    let me = id("GBR");
    let day = world.day;
    let state = world.strategy.as_mut().unwrap();
    let war = state.next_id;
    state.next_id += 1;
    state.wars.push(War {
        id: war,
        attacker: id("RUS"),
        defender: me.clone(),
        attackers: vec![id("RUS")],
        defenders: vec![me.clone()],
        goal: WarGoal::Humiliate,
        started: day,
        score: 0,
        battles: vec![],
        attacker_losses: 0,
        defender_losses: 0,
        offensives: vec![],
    });
    assert!(world.budget_room(&content, &me).unwrap().suspended);
    overspend(&mut world, &content, 900);
    world.advance(&content, DaySpan::new(31)).unwrap();
    assert!(!world.budget_room(&content, &me).unwrap().broken);
    // What the war cost is not held against the peace.
    world.strategy.as_mut().unwrap().wars.clear();
    world.advance(&content, DaySpan::new(31)).unwrap();
    let room = world.budget_room(&content, &me).unwrap();
    assert!(!room.suspended && !room.broken, "{room:?}");
    assert!(room.ends.units() > day.units() + BUDGET_YEAR);
    assert!(legitimacy_memories(&world).is_empty());
}
