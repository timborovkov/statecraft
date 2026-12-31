//! Plays one country along a road through its national plan and prints what became of it, so
//! that two roads can be compared.
//!
//! `cargo run --release -p sim-core --example two_roads -- COUNTRY SEED YEARS AIMS FOCUS[,FOCUS ...]`
//!
//! AIMS are targets of state plans, such as `trade,science`, or `-`. The government heads for the
//! focuses in the order given, by the shortest way, claims every mission it meets, and does
//! nothing else: no orders to the economy, the forces or the embassies.
use sim_core::*;

fn give(content: &Content, world: &mut World, order: FocusOrder) -> bool {
    let action = StrategyAction::Focus(order);
    world.issue(content, Action::Strategy { action }).is_ok()
}
/// Starts the next step towards the first goal that is still open.
fn next(content: &Content, world: &mut World, me: &CountryId, goals: &[&'static str]) {
    let nation = &world.strategy.as_ref().expect("strategy").nations[me];
    if nation.agenda.is_some() {
        return;
    }
    let done = |k: &str| nation.completed.iter().any(|c| c == k);
    let mut steps = vec![];
    for goal in goals.iter().filter(|g| !done(g)) {
        let path = world.focus_path(content, me, goal);
        steps.extend(path.into_iter().filter(|k| !done(k)));
    }
    for focus in steps {
        let focus = focus.to_owned();
        if world.focus_status(content, me, &focus) == FocusStatus::Open
            && give(content, world, FocusOrder::Start { focus })
        {
            return;
        }
    }
}
fn figures(content: &Content, world: &World, me: &CountryId) -> Vec<(String, i64)> {
    let s = world.strategy.as_ref().expect("strategy");
    let (n, p) = (&s.nations[me], world.politics_of(me).expect("politics"));
    let e = &s.economy;
    let land = &e.lands[&me.0];
    let table = eco_table();
    let mut out: Vec<(String, i64)> = vec![
        (
            "GDP, billions".into(),
            world.gdp(content, me) / 1_000_000_000,
        ),
        (
            "Bought per person a week, $ thousandths".into(),
            e.books[&me.0].used_to,
        ),
        ("Approval".into(), world.countries[me].approval.into()),
        ("Unrest".into(), p.unrest.into()),
        ("Legitimacy".into(), p.legitimacy.into()),
        ("Succession settled".into(), p.succession.into()),
        ("Prestige".into(), n.prestige.into()),
        ("Army".into(), n.army.into()),
        ("Navy".into(), n.navy.into()),
        ("Air force".into(), n.air.into()),
        ("World tension".into(), s.tension.into()),
        (
            "Technologies".into(),
            world
                .national_industry(me)
                .map_or(0, |i| i.research.known.len() as i64),
        ),
    ];
    if let Some(party) = p.party(&world.countries[me].ruling_party) {
        for f in &party.factions {
            out.push((format!("Wing: {}", f.wing.label()), f.weight.into()));
        }
    }
    for g in &p.groups {
        out.push((format!("Group: {}", g.kind.label()), g.mood.into()));
    }
    for code in ["USA", "JPN", "RUS", "IND", "DEU"]
        .iter()
        .filter(|c| **c != me.0)
    {
        let them = CountryId((*code).into());
        out.push((format!("Opinion of {code}"), s.opinion(&them, me).into()));
    }
    let sold = land.exports.iter().sum::<i64>().max(1);
    for (g, good) in table.goods.iter().enumerate() {
        let r = e.good_report(&me.0, g);
        if land.exports[g] * 100 / sold >= 2 {
            out.push((
                format!("Export share %: {}", good.name),
                land.exports[g] * 100 / sold,
            ));
        }
        if [
            "chips",
            "computers",
            "electronics",
            "steel",
            "machine_tools",
            "rare_metals",
        ]
        .contains(&good.id.as_str())
        {
            let made = r.made() * 100 / r.used().max(1);
            out.push((format!("Made of use %: {}", good.name), made));
        }
    }
    for (k, kind) in table.kinds.iter().enumerate() {
        let staff: i64 = (e.places_of(&me.0))
            .filter_map(|p| p.building(k))
            .map(|b| b.staff)
            .sum();
        if staff >= 50_000 {
            out.push((format!("Thousands at work: {}", kind.name), staff / 1000));
        }
    }
    out
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [country, seed, years, aims, goals] = args.as_slice() else {
        panic!("COUNTRY SEED YEARS AIMS FOCUS[,FOCUS ...]");
    };
    let content = Content::grand_strategy_world().expect("content");
    let me = CountryId(country.clone());
    let mut world = World::new(&content, me.clone(), seed.parse().expect("a seed")).expect("world");
    let plan = world.focus_plan(&me).expect("a plan");
    let goals: Vec<&'static str> = goals
        .split(',')
        .map(|g| plan.focus(g).unwrap_or_else(|| panic!("no focus {g}")).id)
        .collect();
    let aims: Vec<StateAim> = (StateAim::ALL.iter().copied())
        .filter(|a| {
            aims.split(',')
                .any(|x| x.eq_ignore_ascii_case(&format!("{a:?}")))
        })
        .collect();
    let years: u32 = years.parse().expect("years");
    let mut seen = 0;
    for step in 0..years * 73 {
        for aim in &aims {
            if world
                .state_plan(&me)
                .is_some_and(|p| !p.draft.contains(aim))
            {
                give(
                    &content,
                    &mut world,
                    FocusOrder::Aim {
                        aim: *aim,
                        set: true,
                    },
                );
            }
        }
        for f in plan.focuses.iter().filter(|f| f.is_mission()) {
            if world.focus_status(&content, &me, f.id) == FocusStatus::Open {
                give(
                    &content,
                    &mut world,
                    FocusOrder::Claim { focus: f.id.into() },
                );
            }
        }
        next(&content, &mut world, &me, &goals);
        world.advance(&content, DaySpan::new(5)).expect("five days");
        let done = &world.strategy.as_ref().expect("strategy").nations[&me].completed;
        for k in &done[seen..] {
            let name = plan.focus(k).map_or(k.as_str(), |f| f.name);
            println!("DONE\t{}\t{k}\t{name}", date(world.day));
        }
        seen = done.len();
        if step % 73 == 72 {
            let regime = &world.politics_of(&me).expect("politics").regime;
            println!(
                "YEAR\t{}\t{regime:?}\t{:?}",
                date(world.day),
                world.state_targets(&me)
            );
        }
    }
    let p = world.politics_of(&me).expect("politics");
    println!("LAWS\t{:?}", p.laws);
    println!(
        "SPIRITS\t{:?}",
        world
            .focus_spirits(&me)
            .iter()
            .map(|(s, _)| s.name)
            .collect::<Vec<_>>()
    );
    println!("PLAN\t{:?}", world.state_plan(&me));
    for (what, v) in figures(&content, &world, &me) {
        println!("FIGURE\t{what}\t{v}");
    }
}
