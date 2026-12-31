//! Counts how often other governments quote an old deed of the player in their letters.
//! `cargo run --release -p sim-core --example deed_letters -- CHN,SAU,ZAF 10 1 2`
//! plays ten years with two seeds each. The government of the player is ruled by lot, with
//! ordinary orders only: it helps, scolds, signs, breaks, takes sides and answers its post.
//! With `WORLD=1` all playable countries take part instead of the small set. With
//! `SAVE=folder` the campaign stops at the first letter about a deed older than two years
//! (or `AGE=days`) and is saved there, to go on in the game. With `LIST=1` every such letter is shown.
use sim_core::*;
use std::collections::{BTreeMap, BTreeSet};

/// A number below `n` by lot, the same in every run.
fn lot(world: &World, key: &str, n: usize) -> usize {
    let text = format!(
        "{}:{}:{}:{key}",
        world.seed,
        world.player.0,
        world.day.units()
    );
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
    ((h ^ (h >> 31)) % n.max(1) as u64) as usize
}
fn order(world: &mut World, content: &Content, action: StrategyAction) -> bool {
    let me = world.player.clone();
    world.strategy_quote(content, &me, &action).is_ok()
        && world.issue(content, Action::Strategy { action }).is_ok()
}
/// What a government does with its post and its influence on an ordinary day.
fn govern(world: &mut World, content: &Content) {
    let me = world.player.clone();
    let s = world.strategy.as_ref().expect("strategy").clone();
    for d in &s.decisions {
        let first = lot(world, &format!("card:{}", d.id), 4);
        for i in 0..4 {
            let (decision, option) = (d.id, (first + i) % 4);
            if order(
                world,
                content,
                StrategyAction::ResolveDecision { decision, option },
            ) {
                break;
            }
        }
    }
    for p in &s.proposals {
        let accept = lot(world, &format!("offer:{}", p.id), 100) < 65;
        let proposal = p.id;
        order(world, content, StrategyAction::Respond { proposal, accept });
    }
    for o in &s.statecraft.offers {
        let accept = lot(world, &format!("treaty:{}", o.id), 100) < 65;
        let answer = StatecraftOrder::AnswerOffer {
            offer: o.id,
            accept,
        };
        order(world, content, StrategyAction::Statecraft(answer));
    }
    let day = world.day.units();
    if !day.is_multiple_of(15) {
        return;
    }
    for c in &s.statecraft.crises {
        let mine = c.claimant == me || c.target == me;
        let side = lot(world, "side", 2) == 0;
        let moves = [
            CrisisMove::OfferCompromise,
            CrisisMove::AcceptCompromise,
            CrisisMove::GiveWay,
        ];
        let action = match (mine, lot(world, &format!("crisis:{}", c.id), 4)) {
            (true, n) => moves[n % 3].clone(),
            (false, 0) => CrisisMove::Back { claimant: side },
            _ => continue,
        };
        let crisis = c.id;
        order(
            world,
            content,
            StrategyAction::Statecraft(StatecraftOrder::Crisis { crisis, action }),
        );
    }
    if !day.is_multiple_of(45) {
        return;
    }
    // Governments deal most with those they already have an opinion of.
    let mut known: Vec<(i32, CountryId)> = (world.countries.keys())
        .filter(|c| **c != me)
        .map(|c| (-s.opinion(&me, c).abs(), c.clone()))
        .collect();
    known.sort();
    let (_, target) = known[lot(world, "whom", known.len().min(12))].clone();
    let liked = s.opinion(&me, &target) > 0;
    let what = lot(world, "what", 6);
    let action = match (liked, what) {
        (true, 0 | 1) => StrategyAction::SendAid { target },
        (true, 2) => StrategyAction::ProposePact {
            target,
            pact: Pact::Trade,
        },
        (true, 3) => StrategyAction::ProposePact {
            target,
            pact: Pact::Alliance,
        },
        (true, 4) => StrategyAction::BreakPact {
            target,
            pact: Pact::Trade,
        },
        (false, 0 | 1) => StrategyAction::Denounce { target },
        (false, 2) => StrategyAction::ProposePact {
            target,
            pact: Pact::Sanctions,
        },
        (false, 3) => StrategyAction::BreakPact {
            target,
            pact: Pact::Sanctions,
        },
        _ => StrategyAction::ProposePact {
            target,
            pact: Pact::Nonaggression,
        },
    };
    order(world, content, action);
}
/// Every letter on the desk that shows its writer: number, writer, kind.
fn post(world: &World) -> Vec<(u64, CountryId, &'static str)> {
    let s = world.strategy.as_ref().expect("strategy");
    let me = &world.player;
    let mut all = vec![];
    all.extend(s.proposals.iter().map(|p| (p.id, p.from.clone(), "pact")));
    all.extend(
        s.theatre
            .offers
            .iter()
            .map(|o| (o.id, o.from.clone(), "peace")),
    );
    all.extend(
        s.statecraft
            .offers
            .iter()
            .map(|o| (o.id, o.from.clone(), "treaty")),
    );
    let t = s.statecraft.embassies.troubles.iter();
    all.extend(t.map(|t| (t.id, t.other(me).clone(), "embassy")));
    all.extend(
        s.theatre
            .skirmishes
            .iter()
            .map(|c| (c.id, c.other(me).clone(), "clash")),
    );
    let d = s.decisions.iter();
    all.extend(d.filter_map(|d| Some((d.id, deed_letter_from(&d.event)?, "the past"))));
    all.extend(
        s.finance
            .requests
            .iter()
            .map(|r| (r.id, r.from.clone(), "loan")),
    );
    all
}
fn play(content: &Content, code: &str, seed: u64, years: u32) -> String {
    let mut world = World::new(content, CountryId(code.into()), seed).expect("campaign");
    let (mut seen, mut lines) = (BTreeSet::new(), vec![]);
    let (mut letters, mut quoting, mut old, mut oldest) = (0, 0, 0, 0);
    let mut kinds: BTreeMap<&str, (u32, u32)> = BTreeMap::new();
    let mut deeds = BTreeSet::new();
    let mut remembering = 0;
    let (list, save) = (
        std::env::var_os("LIST").is_some(),
        std::env::var("SAVE").ok(),
    );
    let age_wanted = std::env::var("AGE").map_or(730, |d| d.parse().expect("days"));
    while world.day.units() < years * 365 {
        world
            .advance(content, DaySpan::new(1))
            .expect("a valid day");
        let day = world.day.units();
        for i in &world
            .strategy
            .as_ref()
            .expect("strategy")
            .statecraft
            .incidents
        {
            if i.actor == world.player && depth_of(i) != Depth::Trifle {
                deeds.insert((i.target.clone(), i.day.units(), i.text.clone()));
            }
        }
        if day.is_multiple_of(365) {
            let who = world.countries.keys().filter(|c| **c != world.player);
            remembering += who
                .filter(|c| {
                    let all = world.deeds_remembered(c, &world.player);
                    all.iter().any(|d| d.day.units() + 365 < day)
                })
                .count();
        }
        for (id, from, kind) in post(&world) {
            if from == world.player || !seen.insert(id) {
                continue;
            }
            letters += 1;
            let k = kinds.entry(kind).or_default();
            k.0 += 1;
            let Some(deed) = world.recalls(&from, &world.player) else {
                continue;
            };
            quoting += 1;
            let age = day - deed.day.units();
            if age <= 365 {
                continue;
            }
            old += 1;
            oldest = oldest.max(age / 365);
            k.1 += 1;
            if list {
                let line = world.letter_line(&from, &world.player).unwrap_or_default();
                lines.push(format!("  day {day} {kind} from {}: {line}", from.0));
            }
            if let Some(folder) = save
                .as_ref()
                .filter(|_| age > age_wanted && kind == "the past")
            {
                let path = format!("{folder}/{code}-{seed}-day-{day}.json");
                persistence::save(path.as_ref(), &world, content).expect("saved");
                return format!("{code} {seed} day {day}: {} ({kind}) saved", from.0);
            }
        }
        govern(&mut world, content);
    }
    let first = format!(
        "{code} seed {seed}: {letters} letters, {quoting} quote a deed, {old} one older than a year (oldest {oldest}); {} great deeds, on average {} governments remember an old one; {kinds:?}",
        deeds.len(),
        remembering / years as usize,
    );
    lines.insert(0, first);
    lines.join("\n")
}
fn main() {
    let mut args = std::env::args().skip(1);
    let players = args.next().unwrap_or_else(|| "CHN,SAU,ZAF,PRK".into());
    let years: u32 = args.next().map_or(10, |y| y.parse().expect("years"));
    let mut seeds: Vec<u64> = args.map(|s| s.parse().expect("seed")).collect();
    if seeds.is_empty() {
        seeds.push(1);
    }
    let content = if std::env::var_os("WORLD").is_some() {
        Content::grand_strategy_world()
    } else {
        Content::grand_strategy_bundled()
    }
    .expect("content");
    let runs: Vec<(String, u64)> = (players.split(','))
        .flat_map(|p| seeds.iter().map(move |s| (p.to_owned(), *s)))
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..4.min(runs.len()) {
            scope.spawn(|| {
                loop {
                    let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some((code, seed)) = runs.get(n) else {
                        break;
                    };
                    println!("{}", play(&content, code, *seed, years));
                }
            });
        }
    });
}
