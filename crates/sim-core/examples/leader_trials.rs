//! Plays campaigns without a player and lists every change of leader, illness and struggle.
//! `cargo run --release -p sim-core --example leader_trials -- CHN,SAU,NER,MLT 730 1 2 3`
//! Without arguments it takes five very different countries and one seed.
//! With `SAVE=folder` every campaign is saved on its last day, to go on in the game.
//! With `SANCTIONS=IND` your government orders sanctions on that country on day 60, lifts
//! them on day 240 and then sends an envoy. With `LETTER=1` the campaign stops at the first
//! letter from somebody who still remembers what you did more than a year ago, with `PLAN=1`
//! on the day a minister brings a plan and with `TROUBLE=1` on the first day on which leaving
//! office would look like flight: in a war, in a crisis you lead or with the streets in uproar.
use sim_core::*;

fn main() {
    let mut args = std::env::args().skip(1);
    let players = args.next().unwrap_or_else(|| "CHN,SAU,NER,MLT,BRA".into());
    let days: u32 = args.next().map_or(365, |d| d.parse().expect("days"));
    let mut seeds: Vec<u64> = args.map(|s| s.parse().expect("seed")).collect();
    if seeds.is_empty() {
        seeds.push(1);
    }
    let content = Content::grand_strategy_world().expect("bundled world");
    let stop = std::env::var("LETTER").is_ok();
    let plan = std::env::var("PLAN").is_ok();
    let trouble = std::env::var("TROUBLE").is_ok();
    std::thread::scope(|scope| {
        let runs = (players.split(',')).flat_map(|p| seeds.iter().map(move |s| (p, *s)));
        for (player, seed) in runs {
            let (content, player) = (&content, CountryId(player.into()));
            scope.spawn(move || {
                let mut world = World::new(content, player, seed).expect("campaign");
                let home = world.player.0.clone();
                let mut lines = vec![];
                let mut last = world.strategy.as_ref().expect("strategy").leaders.clone();
                for _ in 0..days {
                    if let Ok(target) = std::env::var("SANCTIONS") {
                        let (target, pact) = (CountryId(target), Pact::Sanctions);
                        let action = match world.day.units() {
                            60 => Some(StrategyAction::ProposePact { target, pact }),
                            240 => Some(StrategyAction::BreakPact { target, pact }),
                            241 => {
                                let target = target.0;
                                Some(StrategyAction::AssignEnvoy { target })
                            }
                            _ => None,
                        };
                        if let Some(action) = action {
                            let order = Action::Strategy { action };
                            world.issue(content, order).expect("sanctions");
                        }
                    }
                    world
                        .advance(content, DaySpan::new(1))
                        .expect("a valid day");
                    let state = world.strategy.as_ref().expect("strategy");
                    let old_deed = state.proposals.iter().find_map(|p| {
                        let deed = world.recalls(&p.from, &world.player)?;
                        (deed.day.units() + 365 < world.day.units()).then_some((&p.from, deed))
                    });
                    if let Some((from, deed)) = old_deed.filter(|_| stop) {
                        let day = world.day.units();
                        lines.push(format!(
                            "seed {seed} day {day} {} writes: {}",
                            from.0, deed.words
                        ));
                        break;
                    }
                    let card = state.decisions.iter().find_map(|d| {
                        let own = d.event.starts_with("cabinet:plan:");
                        own.then(|| world.decision_card(content, d)).flatten()
                    });
                    if let Some(card) = card.filter(|_| plan) {
                        let day = world.day.units();
                        lines.push(format!(
                            "{home} day {day}: {}. {}",
                            card.title, card.text
                        ));
                        break;
                    }
                    let flight = trouble.then(|| world.farewell(content).flight).flatten();
                    if let Some(why) = flight {
                        let day = world.day.units();
                        lines.push(format!("{home} seed {seed} day {day}: {why}"));
                        break;
                    }
                    let now = &state.leaders;
                    if *now == last {
                        continue;
                    }
                    for (id, l) in &now.leaders {
                        let before = last.leaders.get(id);
                        let day = world.day.units();
                        if before.is_none_or(|b| b.name != l.name) {
                            let was = before.map_or("nobody", |b| b.name.as_str());
                            let side = |c: &Option<CountryId>| {
                                c.as_ref().map_or("-", |c| c.0.as_str()).to_owned()
                            };
                            lines.push(format!(
                                "{home} seed {seed} day {day} {}: {was} -> {} ({}), {:?}, warm {} wary {}",
                                id.0,
                                l.name,
                                traits_said(&l.traits),
                                l.came,
                                side(&l.warm_to),
                                side(&l.wary_of),
                            ));
                        } else if l.illness.is_some() && before.is_some_and(|b| b.illness.is_none())
                        {
                            lines.push(format!("{home} seed {seed} day {day} {}: {} ill", id.0, l.name));
                        }
                    }
                    for id in now
                        .struggles
                        .keys()
                        .filter(|k| !last.struggles.contains_key(k))
                    {
                        let day = world.day.units();
                        lines.push(format!(
                            "{home} seed {seed} day {day} {}: struggle for power",
                            id.0
                        ));
                    }
                    last = now.clone();
                }
                println!("{}", lines.join("\n"));
                if let Ok(folder) = std::env::var("SAVE") {
                    let path = format!(
                        "{folder}/{}-{seed}-day-{}.json",
                        world.player.0,
                        world.day.units()
                    );
                    persistence::save(path.as_ref(), &world, content).expect("saved");
                }
            });
        }
    });
}
