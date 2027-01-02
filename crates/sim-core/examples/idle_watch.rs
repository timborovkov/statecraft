//! Shows what happens to a government that gives no orders at all.
//!
//! `cargo run --release -p sim-core --example idle_watch -- YEARS SEED CODE [CODE ...]`
use sim_core::*;

fn watch(content: &Content, years: u32, seed: u64, code: &str) -> String {
    let id = CountryId(code.into());
    let mut world = World::new(content, id.clone(), seed).unwrap();
    let mut lines = vec![format!("{code}, seed {seed}")];
    for half in 1..=years * 2 {
        world.advance(content, DaySpan::new(182)).unwrap();
        let p = world.politics_of(&id).unwrap();
        let nations = &world.strategy.as_ref().unwrap().nations;
        let still = nations.keys().filter(|c| world.standstill(c) > 0).count();
        lines.push(format!(
            "  {:>4.1} years: approval {:>2}, legitimacy {:>2}, unrest {:>2}, standstill {:>2} (-{}), {} parties {:?}; {still} countries at a standstill",
            f64::from(half) / 2.0,
            world.countries[&id].approval,
            p.legitimacy,
            p.unrest,
            world.standstill(&id),
            world.standstill_mood(&id),
            world.countries[&id].coalition.len(),
            p.regime,
        ));
    }
    let outlook = world.approval_outlook(content, &id).unwrap();
    lines.push(format!("  approval: {:?}", outlook.parts));
    lines.push(format!("  unrest: {:?}", world.unrest_reasons(&id)));
    for e in (world.events.iter()).filter(|e| e.country == id && e.important) {
        lines.push(format!("  day {}: {}", e.day.units(), e.text));
    }
    lines.join("\n")
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [years, seed, codes @ ..] = args.as_slice() else {
        panic!("usage: idle_watch YEARS SEED CODE [CODE ...]");
    };
    let (years, seed) = (years.parse().unwrap(), seed.parse().unwrap());
    let content = Content::grand_strategy_bundled().unwrap();
    let results: Vec<String> = std::thread::scope(|s| {
        let runs: Vec<_> = (codes.iter())
            .map(|code| s.spawn(|| watch(&content, years, seed, code)))
            .collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    println!("{}", results.join("\n"));
}
