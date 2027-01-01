//! Times each year of an unattended world and prints a hash of its complete state every
//! month, so that two builds can be compared for speed and for identical results.
//!
//! `cargo run --release -p sim-core --example campaign_speed -- YEARS SEED STEP CODE [CODE ...]`
//!
//! STEP is how many days are asked for at once: 1 as the running clock of the game does,
//! 30 as a long skip does.
//!
//! Only advancing counts towards the seconds, not hashing. Run one build at a time on an
//! otherwise idle computer.
use sim_core::*;
use std::time::{Duration, Instant};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [years, seed, step, countries @ ..] = &args[..] else {
        panic!("YEARS SEED STEP CODE [CODE ...]");
    };
    let years: u32 = years.parse().expect("YEARS is a number");
    let seed: u64 = seed.parse().expect("SEED is a number");
    let step: u32 = step.parse().expect("STEP is a number");
    assert!(step > 0, "STEP is at least one day");
    let content = Content::grand_strategy_world().expect("bundled pack");
    println!("{} countries", content.countries.len());
    for code in countries {
        let mut world = World::new(&content, CountryId(code.clone()), seed).expect("campaign");
        println!("{code} seed {seed} day 0 state {:016x}", world.hash());
        for year in 1..=years {
            let mut spent = Duration::ZERO;
            let mut left = 365;
            while left > 0 {
                let days = left.min(30);
                left -= days;
                let start = Instant::now();
                let mut month = days;
                while month > 0 {
                    let part = month.min(step);
                    month -= part;
                    world
                        .advance(&content, DaySpan::new(part))
                        .expect("valid days");
                }
                spent += start.elapsed();
                println!(
                    "{code} seed {seed} day {} state {:016x}",
                    world.day.units(),
                    world.hash()
                );
            }
            println!(
                "{code} seed {seed} year {year} took {:.2} s",
                spent.as_secs_f64()
            );
        }
    }
}
