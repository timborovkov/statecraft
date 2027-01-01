//! How well can somebody who reads only the notes on a leader's traits foresee what they do?
//! `cargo run --release -p sim-core --example leader_guess -- NER,MLT 6 1 2` plays six years
//! without orders for each country and seed and counts three things:
//! - crises between other governments: whether the one under pressure gives ground;
//! - your own proposals: of two governments that like you equally, which one is more willing;
//! - changes of leader abroad: how far the answers to your proposals move from one day to the next.
use sim_core::*;
use std::collections::{BTreeMap, BTreeSet};

/// What the note on a trait tells a reader to expect: +1 yes, −1 no, 0 nothing.
fn hint(t: LeaderTrait, ask: Option<Pact>) -> i32 {
    use LeaderTrait::*;
    match (t, ask) {
        // Under pressure in a crisis.
        (Cautious | Forgiving | Dealmaker, None) => 1,
        (Proud | Bold | Vengeful, None) => -1,
        (Cautious, Some(Pact::Nonaggression)) => 1,
        (Bold, Some(Pact::Nonaggression)) => -1,
        (Bold, Some(Pact::Alliance)) => 1,
        (Dealmaker, Some(_)) => 1,
        (Suspicious | Cautious, Some(_)) => -1,
        _ => 0,
    }
}
fn guess(traits: &[LeaderTrait], ask: Option<Pact>) -> i32 {
    traits.iter().map(|t| hint(*t, ask)).sum::<i32>().signum()
}
const ASKS: [Pact; 3] = [Pact::Trade, Pact::Nonaggression, Pact::Alliance];
/// How much a government would like each pact you could offer today.
fn answers(w: &World, content: &Content, who: &CountryId) -> Vec<(Pact, i32)> {
    let quote = |pact| {
        let action = StrategyAction::ProposePact {
            target: who.clone(),
            pact,
        };
        let q = w.strategy_quote(content, &w.player, &action).ok()?;
        Some((pact, q.acceptance?.score()))
    };
    ASKS.into_iter().filter_map(quote).collect()
}
#[derive(Default)]
struct Tally {
    /// Guess and how it ended.
    crises: BTreeMap<(i32, &'static str), u32>,
    pairs: [u32; 2],
    changes: u32,
    moved: Vec<i32>,
    flipped: u32,
    took_sides: u32,
}
fn play(content: &Content, player: &str, seed: u64, years: u32) -> Tally {
    let mut w = World::new(content, CountryId(player.into()), seed).expect("campaign");
    let mut t = Tally::default();
    // Who faces a demand, with the traits a player could read when it was made.
    let mut open: BTreeMap<(CountryId, CountryId, CampaignDay), i32> = BTreeMap::new();
    for day in 0..years * 365 {
        let before = w.clone();
        w.advance(content, DaySpan::new(1)).expect("a valid day");
        let s = w.strategy.as_ref().expect("strategy");
        for c in &s.statecraft.crises {
            let key = (c.claimant.clone(), c.target.clone(), c.started);
            if let Some(l) = w
                .leader_of(&c.target)
                .filter(|_| c.leads(&w.player).is_none())
            {
                open.entry(key).or_insert_with(|| guess(&l.traits, None));
            }
        }
        for c in &s.statecraft.settled_crises {
            let key = (c.claimant.clone(), c.target.clone(), c.started);
            if let Some(g) = open.remove(&key) {
                let how = match c.end {
                    CrisisEnd::Conceded => "gave way",
                    CrisisEnd::Compromise => "met halfway",
                    CrisisEnd::StoodDown | CrisisEnd::War => "held",
                };
                *t.crises.entry((g, how)).or_default() += 1;
            }
        }
        for (id, l) in &s.leaders.leaders {
            let old = before.leader_of(id);
            if id == &w.player || old.is_none_or(|o| o.name == l.name) {
                continue;
            }
            t.changes += 1;
            let (a, b) = (answers(&before, content, id), answers(&w, content, id));
            let mut furthest = 0;
            for (pact, now) in b {
                let Some((_, was)) = a.iter().find(|x| x.0 == pact) else {
                    continue;
                };
                furthest = furthest.max((now - was).abs());
                t.flipped += u32::from((*was >= 0) != (now >= 0));
            }
            t.moved.push(furthest);
            if l.warm_to.is_some() || l.wary_of.is_some() {
                t.took_sides += 1;
            }
        }
        if day % 365 != 200 {
            continue;
        }
        let all: Vec<_> = (s.nations.keys())
            .filter(|c| **c != w.player)
            .filter_map(|c| Some((c, &w.leader_of(c)?.traits)))
            .map(|(c, traits)| (s.opinion(&w.player, c), traits, answers(&w, content, c)))
            .collect();
        for pact in ASKS {
            let of = |x: &(i32, &Vec<LeaderTrait>, Vec<(Pact, i32)>)| {
                let score = x.2.iter().find(|a| a.0 == pact)?.1;
                Some((x.0, guess(x.1, Some(pact)), score))
            };
            let list: Vec<_> = all.iter().filter_map(of).collect();
            for yes in list.iter().filter(|x| x.1 > 0) {
                let equal = |x: &&(i32, i32, i32)| x.1 < 0 && (x.0 - yes.0).abs() <= 5;
                for no in list.iter().filter(equal) {
                    t.pairs[usize::from(yes.2 > no.2)] += 1;
                }
            }
        }
    }
    t
}
fn main() {
    let mut args = std::env::args().skip(1);
    let players = args.next().unwrap_or_else(|| "NER,MLT,CHN".into());
    let years: u32 = args.next().map_or(3, |y| y.parse().expect("years"));
    let mut seeds: BTreeSet<u64> = args.map(|s| s.parse().expect("seed")).collect();
    if seeds.is_empty() {
        seeds.insert(1);
    }
    let content = Content::grand_strategy_world().expect("bundled world");
    std::thread::scope(|scope| {
        for player in players.split(',') {
            for seed in &seeds {
                let content = &content;
                scope.spawn(move || {
                    let t = play(content, player, *seed, years);
                    let n = |g| {
                        let of = |how| t.crises.get(&(g, how)).copied().unwrap_or(0);
                        format!("{}/{}/{}", of("gave way"), of("met halfway"), of("held"))
                    };
                    let mean = t.moved.iter().sum::<i32>() / (t.moved.len() as i32).max(1);
                    println!(
                        "{player} seed {seed}, {years} years\n  \
                         crises, gave way/met halfway/held: expected to yield {}, no guess {}, expected to hold {}\n  \
                         pairs who like you equally: guessed right {}, wrong {}\n  \
                         changes of leader abroad: {}, answers moved by {mean} on average and {} at most, {} answers flipped, {} took a side abroad",
                        n(1), n(0), n(-1),
                        t.pairs[1], t.pairs[0],
                        t.changes, t.moved.iter().max().unwrap_or(&0), t.flipped, t.took_sides,
                    );
                });
            }
        }
    });
}
