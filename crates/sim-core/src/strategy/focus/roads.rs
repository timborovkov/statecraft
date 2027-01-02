//! Leads one country along a chosen road through its plan and prints what became of it, so that
//! two roads can be compared. Too slow for every run of the tests:
//!
//! `ROAD=FOCUS,FOCUS,.. cargo test --release -p sim-core --lib along_a_road -- --ignored --nocapture`
//!
//! The computer governs the country as it does all others, with laws, budgets, envoys and works.
//! Only its focuses are chosen for it, by the shortest way to each in turn, and its targets for
//! the state plan. `ROAD_COUNTRY`, `ROAD_SEED`, `ROAD_YEARS` and `ROAD_AIMS=trade,science` change
//! the campaign, and `ROAD_SAVE=file` keeps it, which the game can open. Without `ROAD` the
//! government chooses by itself. With `ROAD_PLAY=1` the country is the player's, so the campaign can
//! be opened in the game. The player gives these orders, and officials do the rest as elsewhere.
//! `ROAD_REACH=1` also looks at every condition of every plan in the world once a month and lists
//! those of focuses and missions that were never met, so that several campaigns show what is out
//! of reach.
use super::*;

/// Conditions of every plan that have been met at some time.
type Reached = BTreeMap<(CountryId, &'static str, String), bool>;
fn reach(content: &Content, world: &World, all: &mut Reached) {
    for id in world.countries.keys() {
        let Some(plan) = world.focus_plan(id) else {
            continue;
        };
        for f in &plan.focuses {
            for c in f.needs {
                let met = all.entry((id.clone(), f.id, format!("{c:?}"))).or_default();
                *met = *met || world.focus_check(content, id, c).met;
            }
        }
    }
}
/// An order of the government, or of the player who leads it.
fn give(content: &Content, world: &mut World, me: &CountryId, order: FocusOrder) -> bool {
    let action = StrategyAction::Focus(order);
    if me == &world.player {
        world.issue(content, Action::Strategy { action }).is_ok()
    } else {
        world.ai_order(content, me, action)
    }
}
/// Does as the player what officials would do elsewhere: they decide on a copy, and the player
/// gives the same orders.
fn govern(content: &Content, world: &mut World, me: &CountryId, focuses: bool) {
    let mut desk = world.clone();
    desk.officials_govern(content, me);
    if focuses {
        desk.focus_ai(content, me);
    }
    let orders = desk.journal[world.journal.len()..].iter();
    for order in orders.filter(|e| &e.command.issuer == me) {
        // One order can stand in the way of the next, as for anybody.
        let _ = world.issue(content, order.command.action.clone());
    }
}
/// Starts the next step towards the first goal that is still open.
fn next(content: &Content, world: &mut World, me: &CountryId, goals: &[String]) {
    let nation = world.nation(me);
    if nation.agenda.is_some() {
        return;
    }
    let done = |k: &str| nation.completed.iter().any(|c| c == k);
    let mut steps: Vec<String> = vec![];
    for goal in goals.iter().filter(|g| !done(g)) {
        let path = world.focus_path(content, me, goal);
        steps.extend(path.iter().filter(|k| !done(k)).map(|k| k.to_string()));
    }
    for focus in steps {
        if give(content, world, me, FocusOrder::Start { focus }) {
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
        ("GDP, billions".into(), world.gdp(content, me) / 1_000),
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
    // What the directions are about: where posts are, in thousands, by trade and by place.
    let places: Vec<_> = e.places_of(&me.0).collect();
    let posts = |ids: &[&str]| -> i64 {
        let kinds = ids.iter().filter_map(|k| table.kind(k));
        let all = kinds.flat_map(|k| places.iter().filter_map(move |p| p.building(k)));
        all.map(|b| b.posts()).sum::<i64>() / 1000
    };
    for pull in FocusPull::ALL {
        if !pull.kinds().is_empty() {
            out.push((format!("Posts in {}", pull.label()), posts(pull.kinds())));
        }
        for kind in pull.kinds() {
            out.push((format!("  {kind}"), posts(&[kind])));
        }
    }
    let inside = |p: &EcoPlace| -> i64 {
        let all = p.buildings.iter().filter(|b| !b.is_informal());
        all.map(|b| b.posts()).sum::<i64>() / 1000
    };
    let coast = places.iter().filter(|p| province_has_coast(&p.id));
    let all: i64 = places.iter().map(|p| inside(p)).sum();
    let coast: i64 = coast.map(|p| inside(p)).sum();
    out.push((
        "Posts on the coast, per mille".into(),
        coast * 1000 / all.max(1),
    ));
    out
}
#[test]
#[ignore = "plays fifteen years"]
fn along_a_road() {
    let told = |k: &str, other: &str| std::env::var(k).unwrap_or(other.into());
    let list = |k: &str| -> Vec<String> {
        let text = told(k, "");
        let names = text.split(',').filter(|x| !x.is_empty());
        names.map(str::to_owned).collect()
    };
    let content = Content::grand_strategy_world().unwrap();
    let me = CountryId(told("ROAD_COUNTRY", "CHN"));
    // Somebody far away whom nobody leads.
    let player = content.countries.iter().map(|c| c.id.clone());
    let player = player.rev().find(|c| *c != me).unwrap();
    let seed = told("ROAD_SEED", "2000").parse().unwrap();
    let player = if std::env::var("ROAD_PLAY").is_ok() {
        me.clone()
    } else {
        player
    };
    let mut world = World::new(&content, player, seed).unwrap();
    let goals = list("ROAD");
    let plan = world.focus_plan(&me).unwrap();
    for g in &goals {
        assert!(plan.focus(g).is_some(), "no focus {g}");
    }
    let wanted = list("ROAD_AIMS");
    let aims: Vec<StateAim> = (StateAim::ALL.iter().copied())
        .filter(|a| {
            wanted
                .iter()
                .any(|x| x.eq_ignore_ascii_case(&format!("{a:?}")))
        })
        .collect();
    let mut seen = 0;
    let mut judged = (0, 0);
    let mut calmest = 100;
    let mut reached = Reached::new();
    let watched = std::env::var("ROAD_REACH").is_ok();
    if watched {
        reach(&content, &world, &mut reached);
        for ((id, focus, need), met) in &reached {
            println!("FIRST\t{}\t{focus}\t{need}\t{met}", id.0);
        }
    }
    for step in 0..told("ROAD_YEARS", "15").parse::<u32>().unwrap() * 73 {
        for aim in &aims {
            let order = FocusOrder::Aim {
                aim: *aim,
                set: true,
            };
            give(&content, &mut world, &me, order);
        }
        next(&content, &mut world, &me, &goals);
        if me == world.player && step % 6 == 5 {
            govern(&content, &mut world, &me, goals.is_empty());
        }
        world.advance(&content, DaySpan::new(5)).unwrap();
        calmest = world.st().tension.min(calmest);
        if watched && step % 6 == 0 {
            reach(&content, &world, &mut reached);
        }
        // A campaign that cannot be saved is of no use to anybody.
        if let Err(fault) = world.focus_validate(&content) {
            let broken = world.st().focuses.nations.iter();
            let broken = broken.filter(|(id, r)| world.focus_fault(&content, id, r).is_some());
            for (id, r) in broken {
                println!("FAULT\t{}\t{id:?}\t{r:?}", crate::date(world.day));
            }
            panic!("{fault}");
        }
        let plan = world.focus_plan(&me).unwrap();
        let done = &world.nation(&me).completed;
        for k in &done[seen.min(done.len())..] {
            let name = plan.focus(k).map_or(k.as_str(), |f| f.name);
            println!("DONE\t{}\t{k}\t{name}", crate::date(world.day));
        }
        seen = done.len();
        if let Some(p) = world.state_plan(&me) {
            let now = (p.met.values().sum::<u32>(), p.missed.values().sum::<u32>());
            if now != judged {
                println!(
                    "PLAN\t{}\tmet {:?}\tmissed {:?}",
                    crate::date(world.day),
                    p.met,
                    p.missed
                );
                judged = now;
            }
        }
        if step % 36 == 35 {
            let e = &world.st().economy;
            let mut low: Vec<_> = e.books.iter().map(|(k, b)| (b.grown, k.clone())).collect();
            low.sort();
            let t = &e.lands["TWN"];
            let saved = crate::persistence::encode(&world, &content).err();
            println!(
                "HALF {step} {} TWN grown {} lending {} pool {} rate {} save {saved:?} | lowest {:?}",
                crate::date(world.day),
                e.books["TWN"].grown,
                t.lending,
                t.pool / 1_000_000,
                t.rate,
                &low[..4]
            );
        }
        if step % 73 == 72 {
            if let Ok(to) = std::env::var("ROAD_SAVE") {
                crate::persistence::save(to.as_ref(), &world, &content).unwrap();
            }
            let (p, n) = (world.polity(&me), world.nation(&me));
            println!(
                "YEAR\t{}\t{:?}\tunrest {}\tlegitimacy {}\tapproval {}\tinfluence {}\tdone {}\ttension {calmest}-{}",
                crate::date(world.day),
                p.regime,
                p.unrest,
                p.legitimacy,
                world.countries[&me].approval,
                n.influence,
                n.completed.len(),
                world.st().tension
            );
            calmest = 100;
        }
    }
    for ((id, focus, need), met) in &reached {
        println!("REACH\t{}\t{focus}\t{need}\t{met}", id.0);
    }
    println!("LAWS\t{:?}", world.polity(&me).laws);
    let spirits = world.focus_spirits(&me);
    let spirits: Vec<_> = spirits.iter().map(|(s, _)| s.name).collect();
    println!("SPIRITS\t{spirits:?}");
    for (what, v) in figures(&content, &world, &me) {
        println!("FIGURE\t{what}\t{v}");
    }
}
