//! Prints what lands on the desk of an idle government, why it has come now, whether it
//! stops the clock or waits in the tray (`~`), and what the government reads.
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
    let (mut heavy, mut light) = (0, 0);
    for _ in 0..days {
        world.advance(&content, DaySpan::new(1)).unwrap();
        let s = world.strategy.as_ref().unwrap();
        let day = world.day.units() - start;
        let mut say = |id: u64, waits: bool, why: String, text: String| {
            if seen.insert(id) {
                println!("day {day:>4} {} {text}", if waits { '~' } else { '!' });
                println!("           why: {why}");
                if waits { light += 1 } else { heavy += 1 }
            }
        };
        for d in &s.decisions {
            let card = world.decision_card(&content, d);
            say(
                d.id,
                world.decision_can_wait(d),
                world.why_decision(&content, d).unwrap_or_default(),
                format!(
                    "DECISION {} · {}",
                    d.event,
                    card.map_or(String::new(), |c| format!("{}: {}", c.title, c.text))
                ),
            );
        }
        for p in &s.proposals {
            say(
                p.id,
                world.proposal_can_wait(&content, p),
                world.why_proposal(&content, p),
                format!("PROPOSAL {} {:?}", p.from.0, p.kind),
            );
        }
        for o in &s.statecraft.offers {
            say(
                o.id,
                world.offer_can_wait(&content, o),
                world.why_offer(&content, o),
                format!("OFFER {} {:?}", o.from.0, o.kind),
            );
        }
        for t in &s.statecraft.embassies.troubles {
            say(
                t.id,
                world.trouble_can_wait(&content, t),
                world.why_trouble(&content, t),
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
            say(
                d.id,
                false,
                world.why_dilemma(&content, d),
                format!("DILEMMA {}", d.title()),
            );
        }
        for r in &s.finance.requests {
            say(
                r.id,
                world.loan_can_wait(&content, r),
                world.why_loan(&content, r),
                format!("LOAN {}", r.from.0),
            );
        }
        for c in &s.theatre.skirmishes {
            say(
                c.id,
                false,
                world.why_quarrel(&content, c.other(&id)),
                format!("CLASH {:?}", c.kind),
            );
        }
        for (o, m) in world.org_player_votes() {
            if o.close() {
                say(
                    m.id,
                    world.org_outlook(&content, o, m).settled(),
                    world.why_vote(&content, o, m),
                    format!(
                        "VOTE {} · {} · {:?}",
                        o.short,
                        m.kind.title(&content),
                        world.org_outlook(&content, o, m)
                    ),
                );
            }
        }
        for h in &s.statecraft.orgs.home {
            if h.who == id {
                say(h.id, false, world.why_home(&content, h), "HOME VOTE".into());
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
    println!("{heavy} papers stopped the clock, {light} waited in the tray");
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
