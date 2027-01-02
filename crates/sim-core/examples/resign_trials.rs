//! Asks when it pays to resign. Every campaign runs without a player until unrest at home
//! reaches 50, and goes on from that day three ways: the leader stays, leaves at once, or
//! holds out and leaves when it already looks like flight.
//! `cargo run --release -p sim-core --example resign_trials -- IND,PAK,SDN 900 1 2`
//! Each line gives unrest after 30, 180 and 365 days, prestige and influence on the last
//! day, and how often a coup or a revolution ended a government in that year.
use sim_core::*;

const ANGRY: i32 = 50;

fn unrest(w: &World) -> i32 {
    w.politics_of(&w.player).map_or(0, |p| p.unrest)
}
fn resign(w: &mut World, content: &Content) -> bool {
    let action = StrategyAction::Leader(LeaderOrder::Resign {
        exit: WayOut::Succession,
    });
    w.issue(content, Action::Strategy { action }).is_ok()
}
fn year(mut w: World, content: &Content, how: &str) -> String {
    let start = w.day.units();
    let mut left = None;
    let mut seen = vec![];
    for day in 0..365 {
        let go = match how {
            "leaves in time" => day == 0,
            "leaves too late" => w.farewell(content).flight.is_some(),
            _ => false,
        };
        if go && left.is_none() && resign(&mut w, content) {
            left = Some(day);
        }
        w.advance(content, DaySpan::new(1)).expect("a valid day");
        if [30, 180, 365].contains(&(day + 1)) {
            seen.push(unrest(&w).to_string());
        }
    }
    let fallen = (w.past_leaders(&w.player).iter())
        .filter(|l| l.until.units() > start)
        .filter(|l| matches!(l.left, Arrival::Coup | Arrival::Revolution))
        .count();
    let n = &w.strategy.as_ref().expect("strategy").nations[&w.player];
    let when = left.map_or(String::new(), |d| format!(" (day {d})"));
    format!(
        "  {how}{when}: unrest {}, prestige {}, influence {}, overthrown {fallen}",
        seen.join(", "),
        n.prestige,
        n.influence / 100
    )
}
fn main() {
    let mut args = std::env::args().skip(1);
    let players = args.next().unwrap_or_else(|| "IND,PAK,SDN".into());
    let days: u32 = args.next().map_or(900, |d| d.parse().expect("days"));
    let mut seeds: Vec<u64> = args.map(|s| s.parse().expect("seed")).collect();
    if seeds.is_empty() {
        seeds.push(1);
    }
    let content = Content::grand_strategy_world().expect("bundled world");
    std::thread::scope(|scope| {
        let runs = (players.split(',')).flat_map(|p| seeds.iter().map(move |s| (p, *s)));
        for (player, seed) in runs {
            let content = &content;
            scope.spawn(move || {
                let mut w = World::new(content, CountryId(player.into()), seed).expect("campaign");
                while w.day.units() < days && unrest(&w) < ANGRY {
                    w.advance(content, DaySpan::new(1)).expect("a valid day");
                }
                let mut lines = vec![format!(
                    "{player} seed {seed}: unrest {} on day {}",
                    unrest(&w),
                    w.day.units()
                )];
                if unrest(&w) >= ANGRY {
                    for how in ["stays", "leaves in time", "leaves too late"] {
                        lines.push(year(w.clone(), content, how));
                    }
                }
                println!("{}", lines.join("\n"));
            });
        }
    });
}
