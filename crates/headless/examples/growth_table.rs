//! What every country grew by, and from what, one JSON line for each country and year.
//!
//! `cargo run --release -p headless --example growth_table -- PLAYER SEED YEARS [good|spend|bad] > run.jsonl`
//! `plain` in place of the player runs the economy alone, without governments, births or wars.
//! A fourth argument plays the country with orders that a player can give: `good` orders the
//! sites that earn most and builds with what the Treasury has over, `spend` builds twice as much whatever
//! it costs, `bad` builds nothing and shuts foreign goods out.
//! `scripts/growth_table.py` turns several such files into the tables of `docs/economy-design.md`.
#![recursion_limit = "256"]
use sim_core::*;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn part(a: i64, b: i64) -> f64 {
    a as f64 / b.max(1) as f64
}
fn write_year(e: &EcoState, wars: usize, year: u32) {
    for (code, l) in &e.lands {
        let f = &l.flows;
        let (mut worth, mut profit, mut own, mut posts, mut staff) = (0, 0, 0, 0, 0);
        let (mut people, mut spare, mut tight, mut tools, mut lost) = (0, 0, 0, 0.0, 0);
        for p in e.places_of(code) {
            people += p.people;
            spare += if p.spare { p.people } else { 0 };
            tight += if p.access() < 1000 { p.people } else { 0 };
            for b in &p.buildings {
                if b.is_informal() {
                    own += b.staff;
                    continue;
                }
                posts += b.posts();
                staff += b.staff;
                if !b.info().public() {
                    let w = b.level_cost(l.cost) * b.size / 100;
                    worth += w;
                    profit += b.profit;
                    tools += l.tools_cost(p, b) as f64 * w as f64;
                    lost += (-b.profit).max(0);
                }
            }
        }
        let y = l.growth.years.last().copied().unwrap_or_default();
        let trade = e.market_of(code).expect("a market");
        let row = serde_json::json!({
            "year": year, "land": code, "real": f.real, "gdp": f.gdp, "work": l.at_work,
            "own": own, "posts": posts, "staff": staff, "people": people,
            "spare": part(spare, people), "tight": part(tight, people),
            "account": [y.all, y.people, y.capacity, y.methods, y.usage],
            "worth": worth, "yield": part(profit * 52, worth), "tools": tools / worth.max(1) as f64,
            "lost": part(lost, f.gdp), "building": part(f.building, f.gdp),
            "sites": part(f.sites, f.gdp), "invest": part(l.invest, f.gdp), "pool": part(l.pool, f.gdp),
            "dividends": part(f.dividends, f.gdp), "pooled": part(f.pooled, f.gdp),
            "put_back": l.put_back, "reinvest": l.reinvest, "lending": l.lending,
            "exports": part(f.exports, f.gdp), "imports": part(f.imports, f.gdp),
            "near": part(f.near, f.gdp), "rate": l.rate, "level": l.price_level, "fee": l.fee,
            "wages": part(f.wages, f.gdp), "homes": part(f.homes, f.gdp),
            "treasury": part(l.treasury, f.outlays), "taxes": part(f.revenue(), f.gdp),
            "outlays": part(f.outlays, f.gdp), "sent": part(l.sent_home, f.gdp),
            "points": trade.prices[ECO_POINTS], "stance": l.stance, "cost": l.cost,
            "pays": l.pays, "auto": l.auto_taxes, "wars": wars,
        });
        println!("{row}");
    }
}
/// Every quarter: the output of the world, and what runs short where a big country lost a tenth.
fn write_quarter(e: &EcoState, last: &mut std::collections::BTreeMap<String, i64>, day: u32) {
    let world: i64 = e.lands.values().map(|l| l.flows.real / 1_000_000).sum();
    eprintln!("day {day} world {world}");
    for (code, l) in &e.lands {
        let before = last.insert(code.clone(), l.flows.real).unwrap_or(0);
        if l.flows.real * 10 < before * 9 && before > world * 1_000_000 / 100 {
            let m = e.market_of(code).expect("a market");
            let mut short: Vec<_> = (0..eco_table().goods.len().min(m.buys.len()))
                .filter(|&g| m.buys[g] > m.sells[g])
                .map(|g| (m.sells[g] * 100 / m.buys[g], &eco_table().goods[g].id))
                .collect();
            short.sort();
            short.truncate(8);
            let fell = l.flows.real * 100 / before;
            eprintln!("  {code} at {fell}%, per cent of orders met: {short:?}");
        }
    }
}
/// The orders of one quarter. What the game refuses is left out, as a player would have to.
fn play(world: &mut World, content: &Content, how: &str) -> usize {
    let land = world.player.0.clone();
    let mut orders = vec![];
    let e = &world.strategy.as_ref().expect("strategy").economy;
    if how != "bad" {
        let l = &e.lands[&land];
        let weeks = l.treasury / l.flows.outlays.max(1);
        let percent = match how {
            "good" => (100 + (weeks - 6) * 15).clamp(50, 200) as i32,
            _ => 200,
        };
        orders.push(EcoOrder::Works { percent });
        orders.push(EcoOrder::Officials { on: true });
        let mut sites = vec![];
        for p in e.places_of(&land) {
            for b in &p.buildings {
                let k = b.info();
                if !k.public() && !b.is_informal() && b.sold > 950 && b.size > 500 {
                    let build = EcoOrder::Build {
                        place: p.id.clone(),
                        kind: k.id.clone(),
                        levels: 5,
                    };
                    sites.push((e.forecast(p, b).yearly_return(), build));
                }
            }
        }
        sites.sort_by_key(|s| -s.0);
        orders.extend(sites.into_iter().take(8).map(|s| s.1));
    } else {
        orders.push(EcoOrder::Works { percent: 0 });
        orders.push(EcoOrder::Officials { on: false });
        for g in &eco_table().goods {
            orders.push(EcoOrder::Border {
                good: g.id.clone(),
                import: 100,
                export: 100,
            });
        }
    }
    let mut taken = 0;
    for order in orders {
        let action = Action::Strategy {
            action: StrategyAction::Economy(order),
        };
        taken += usize::from(world.issue(content, action).is_ok());
    }
    taken
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let text = |i: usize, other: &str| args.get(i).cloned().unwrap_or(other.into());
    let seed: u64 = text(1, "2000").parse().expect("seed");
    let years: u32 = text(2, "11").parse().expect("years");
    if text(0, "NZL") == "plain" {
        // The economy alone, with a steady number of people and no governments: quick trials.
        let mut e = EcoState::opening(&eco_world_seeds());
        e.look_ahead();
        e.run_week();
        write_year(&e, 0, 0);
        for year in 1..=years {
            (0..52).for_each(|_| e.run_week());
            write_year(&e, 0, year);
        }
        return;
    }
    let content = Content::grand_strategy_world().expect("bundled pack");
    let mut world = World::new(&content, CountryId(text(0, "NZL")), seed).expect("campaign");
    world.advance(&content, DaySpan::new(7)).expect("a week");
    let how = text(3, "");
    let write = |world: &World, year: u32| {
        let s = world.strategy.as_ref().expect("strategy");
        write_year(&s.economy, s.wars.len(), year);
    };
    write(&world, 0);
    let mut last = Default::default();
    for year in 1..=years {
        for five in 0..73 {
            if !how.is_empty() && five % 18 == 0 {
                let taken = play(&mut world, &content, &how);
                eprintln!("year {year} day {}: {taken} orders taken", five * 5);
            }
            world
                .advance(&content, DaySpan::new(5))
                .expect("a valid day");
            if five % 18 == 17 {
                let e = &world.strategy.as_ref().expect("strategy").economy;
                write_quarter(e, &mut last, (year - 1) * 365 + five * 5 + 5);
            }
        }
        write(&world, year);
        eprintln!("{} seed {seed} year {year}", text(0, "NZL"));
    }
}
