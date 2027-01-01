//! Counts the cards an otherwise idle government is shown, and how the world fares.
//!
//! `cargo run --release -p sim-core --example story_pace -- YEARS SEEDS CODE [CODE ...]`
//!
//! SEEDS is a number of seeds, 2000, 4000 and so on, or one seed of your own: `seed=7`.
use sim_core::*;
use std::collections::{BTreeMap, BTreeSet};

fn play(content: &Content, code: &str, seed: u64, years: u32) -> String {
    let id = CountryId(code.into());
    let mut world = World::new(content, id.clone(), seed).unwrap();
    let mut cards: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    let mut letters: BTreeMap<String, u32> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut dry = 0;
    let mut regimes = 0;
    let systems = |world: &World| -> Vec<Regime> {
        let politics = &world.strategy.as_ref().unwrap().politics;
        politics
            .countries
            .values()
            .map(|p| p.regime.clone())
            .collect()
    };
    let mut regime = systems(&world);
    let (mut tension, mut feuds) = (0_i64, 0_i64);
    while world.day.units() < years * 365 {
        // Stop whenever something new lies on the desk; count the days in between.
        let left = (years * 365 - world.day.units()).min(3650);
        world
            .advance_while(content, DaySpan::new(left), |world| {
                let state = world.strategy.as_ref().unwrap();
                tension += i64::from(state.tension);
                feuds += state.relations.iter().filter(|r| r.opinion <= -40).count() as i64;
                if world.day.units() % 30 == 0 {
                    let now = systems(world);
                    regimes += now.iter().zip(&regime).filter(|(a, b)| a != b).count();
                    regime = now;
                }
                let service = &state.statecraft;
                state.decisions.is_empty()
                    && service
                        .embassies
                        .troubles
                        .iter()
                        .all(|t| seen.contains(&t.id))
                    && service
                        .espionage
                        .dilemmas
                        .iter()
                        .all(|d| seen.contains(&d.id))
            })
            .unwrap();
        let day = world.day.units();
        let state = world.strategy.as_ref().unwrap();
        let open = state.decisions.clone();
        for t in &state.statecraft.embassies.troubles {
            if seen.insert(t.id) {
                *letters.entry(t.kind.label().into()).or_default() += 1;
            }
        }
        for d in &state.statecraft.espionage.dilemmas {
            if seen.insert(d.id) {
                *letters.entry(d.title().into()).or_default() += 1;
            }
        }
        for d in open {
            if seen.insert(d.id) {
                // Papers that wait stop no clock; they are listed apart.
                cards.entry(d.event.clone()).or_default().push(day);
            }
            // A dutiful cabinet answers the day the card arrives, by lot.
            let legal: Vec<usize> = (0..6)
                .filter(|o| {
                    let action = StrategyAction::ResolveDecision {
                        decision: d.id,
                        option: *o,
                    };
                    world.strategy_quote(content, &id, &action).is_ok()
                })
                .collect();
            if legal.is_empty() {
                dry += 1;
                continue;
            }
            let pick = legal[(d.id.wrapping_mul(2_654_435_761) >> 7) as usize % legal.len()];
            let action = Action::Strategy {
                action: StrategyAction::ResolveDecision {
                    decision: d.id,
                    option: pick,
                },
            };
            world.issue(content, action).unwrap();
        }
    }
    let state = world.strategy.as_ref().unwrap();
    let (papers, cards): (BTreeMap<_, _>, BTreeMap<_, _>) = cards
        .into_iter()
        .partition(|(event, _)| event.starts_with("wait:"));
    let waiting: usize = papers.values().map(Vec::len).sum();
    let shown: usize = cards.values().map(Vec::len).sum();
    let mut closest = u32::MAX;
    let mut busiest = 0;
    let mut days: Vec<u32> = cards.values().flatten().copied().collect();
    days.sort_unstable();
    for (i, d) in days.iter().enumerate() {
        busiest = busiest.max(days[i..].iter().take_while(|x| **x < d + 365).count());
    }
    for list in cards.values() {
        for w in list.windows(2) {
            closest = closest.min(w[1] - w[0]);
        }
    }
    let n = world.countries.len() as i64;
    let mean = |f: &dyn Fn(&CountryId, &Country) -> i64| -> i64 {
        world.countries.iter().map(|(id, c)| f(id, c)).sum::<i64>() / n
    };
    let gdp = |id: &CountryId| content.country(id).unwrap().gdp.units();
    let average = |f: &dyn Fn(&CountryId) -> i32| -> i32 {
        world.countries.keys().map(f).sum::<i32>() / n as i32
    };
    if std::env::var_os("STORY_LIST").is_some() {
        for (event, list) in &cards {
            println!("   {event}: {list:?}");
        }
    }
    // What the cards were about, and the most disasters and epidemics within a year.
    let kind = |starts: &str| -> Vec<u32> {
        let mut days: Vec<u32> = (cards.iter())
            .filter(|(event, _)| event.starts_with(starts))
            .flat_map(|(_, list)| list.iter().copied())
            .collect();
        days.sort_unstable();
        days
    };
    let (disasters, fevers, stories) = (kind("shock:"), kind("fever:"), kind("story:"));
    let mut nature: Vec<u32> = disasters.iter().chain(&fevers).copied().collect();
    nature.sort_unstable();
    let worst = (0..nature.len())
        .map(|i| (nature[i..].iter().take_while(|x| **x < nature[i] + 365)).count())
        .max()
        .unwrap_or(0);
    format!(
        "{code} seed {seed}: {shown} cards ({} disasters, {} epidemics, {} stories, {} other, {waiting} papers that waited; at most {worst} disasters and epidemics in a year), {} different, busiest year {busiest}, closest repeat {} days, {dry} without an affordable answer; {} letters of {} kinds | approval {} (own {}), legitimacy {}, unrest {}, cash {}% debt {}% of GDP, output {} per mille, tension {} on average, {} feuds, wars {}+{}, regime changes {regimes}, agendas {} (own {}), spread of agendas {:?}",
        disasters.len(),
        fevers.len(),
        stories.len(),
        shown - disasters.len() - fevers.len() - stories.len(),
        cards.len(),
        if closest == u32::MAX { 0 } else { closest },
        letters.values().sum::<u32>(),
        letters.len(),
        mean(&|_, c| i64::from(c.approval)),
        world.countries[&id].approval,
        average(&|id| state.politics.countries[id].legitimacy),
        average(&|id| state.politics.countries[id].unrest),
        mean(&|id, c| c.available_cash().0 * 100 / gdp(id)),
        mean(&|id, c| c.debt.0 * 100 / gdp(id)),
        mean(&|id, c| c.report.output.0 * 1000 * 365 / gdp(id)),
        tension / i64::from(years * 365),
        feuds / i64::from(years * 365),
        state.concluded.len(),
        state.wars.len(),
        average(&|id| state.nations[id].completed.len() as i32),
        state.nations[&id].completed.len(),
        (
            state.nations.values().map(|n| n.completed.len()).min(),
            state.nations.values().map(|n| n.completed.len()).max()
        ),
    )
}
fn main() {
    let mut args = std::env::args().skip(1);
    let years: u32 = args.next().and_then(|a| a.parse().ok()).unwrap_or(10);
    let seeds = args.next().unwrap_or_default();
    let seeds: Vec<u64> = match seeds.strip_prefix("seed=") {
        Some(one) => vec![one.parse().expect("a seed")],
        None => (1..=seeds.parse().unwrap_or(1)).map(|s| s * 2000).collect(),
    };
    let codes: Vec<String> = args.collect();
    // The countries written by hand are quicker to play; for any other the whole world plays.
    let mut content = Content::grand_strategy_bundled().unwrap();
    let known = |c: &String| World::new(&content, CountryId(c.clone()), 1).is_ok();
    if !codes.iter().all(known) {
        content = Content::grand_strategy_world().unwrap();
    }
    let jobs: Vec<(String, u64)> = codes
        .iter()
        .flat_map(|c| seeds.iter().map(move |s| (c.clone(), *s)))
        .collect();
    for batch in jobs.chunks(4) {
        std::thread::scope(|scope| {
            let runs: Vec<_> = batch
                .iter()
                .map(|(code, seed)| scope.spawn(|| play(&content, code, *seed, years)))
                .collect();
            for run in runs {
                println!("{}", run.join().unwrap());
            }
        });
    }
}
