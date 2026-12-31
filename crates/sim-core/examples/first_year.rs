//! Prints what lands on the desk of an idle government, and what it reads.
//!
//! `cargo run --release -p sim-core --example first_year -- CODE SEED DAYS [news|pacts|arms]`
use sim_core::*;
use std::collections::BTreeSet;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let id = CountryId(args[0].clone());
    let seed: u64 = args[1].parse().unwrap();
    let days: u32 = args[2].parse().unwrap();
    let mode = args.get(3).cloned().unwrap_or_default();
    let content = Content::grand_strategy_world().unwrap();
    let mut world = World::new(&content, id.clone(), seed).unwrap();
    let start = world.day.units();
    let mut seen = BTreeSet::new();
    for _ in 0..days {
        world.advance(&content, DaySpan::new(1)).unwrap();
        let s = world.strategy.as_ref().unwrap();
        let day = world.day.units() - start;
        let mut say = |id: u64, text: String| {
            if seen.insert(id) {
                println!("day {day:>4}  {text}");
            }
        };
        for d in &s.decisions {
            let card = world.decision_card(&content, d);
            say(
                d.id,
                format!(
                    "DECISION {} · {}",
                    d.event,
                    card.map_or(String::new(), |c| format!("{}: {}", c.title, c.text))
                ),
            );
        }
        for p in &s.proposals {
            say(p.id, format!("PROPOSAL {} {:?}", p.from.0, p.kind));
        }
        for o in &s.statecraft.offers {
            say(o.id, format!("OFFER {} {:?}", o.from.0, o.kind));
        }
        for t in &s.statecraft.embassies.troubles {
            say(
                t.id,
                format!(
                    "TROUBLE {:?} owner {} host {} · {}",
                    t.kind,
                    t.owner.0,
                    t.host.0,
                    t.story(&content, &id)
                ),
            );
        }
        for d in &s.statecraft.espionage.dilemmas {
            say(d.id, format!("DILEMMA {}", d.title()));
        }
        for r in &s.finance.requests {
            say(r.id, format!("LOAN {}", r.from.0));
        }
        for c in &s.theatre.skirmishes {
            say(c.id, format!("CLASH {:?}", c.kind));
        }
        for (o, m) in world.org_player_votes() {
            if o.close() {
                say(
                    m.id,
                    format!("VOTE {} · {}", o.short, m.kind.title(&content)),
                );
            }
        }
        for h in &s.statecraft.orgs.home {
            if h.who == id {
                say(h.id, "HOME VOTE".into());
            }
        }
        if mode == "news" {
            for e in world
                .events
                .iter()
                .filter(|e| e.day == world.day && e.country == id)
            {
                println!(
                    "day {day:>4}  {} {}",
                    if e.important { "!!" } else { "  " },
                    e.text
                );
            }
        }
    }
    if mode == "arms" {
        let s = world.strategy.as_ref().unwrap();
        let k = Good::Arms.index();
        for (c, n) in &s.nations {
            let i = &s.industry.nations[c];
            println!(
                "{} level {} made {} need {} exp {} imp {} gdp {} force {}",
                c.0,
                i.levels[k],
                i.made[k],
                i.need[k],
                i.exported[k],
                i.imported[k],
                content.country(c).unwrap().gdp.units(),
                n.total_force()
            );
        }
    }
    if mode == "pacts" {
        let s = world.strategy.as_ref().unwrap();
        for key in ["nato", "eu"] {
            let o = s.statecraft.orgs.find(key).unwrap();
            let m: Vec<&String> = o.members.iter().map(|m| &m.code).collect();
            let mut n = vec![];
            for (i, a) in m.iter().enumerate() {
                for b in &m[i + 1..] {
                    if s.has_pact(
                        &CountryId((*a).clone()),
                        &CountryId((*b).clone()),
                        Pact::Nonaggression,
                    ) {
                        n.push(format!("{a}-{b}"));
                    }
                }
            }
            println!(
                "{key}: {} members, {} non-aggression pairs: {}",
                m.len(),
                n.len(),
                n.join(" ")
            );
        }
    }
}
