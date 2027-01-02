use crate::*;
#[test]
#[ignore = "a diagnosis"]
fn slump() {
    let content = Content::grand_strategy_world().unwrap();
    let seed = std::env::var("SLUMP_SEED").unwrap().parse().unwrap();
    let years: u32 = std::env::var("SLUMP_YEARS").map_or(12, |y| y.parse().unwrap());
    let player = content.countries.last().unwrap().id.clone();
    let mut world = World::new(&content, player, seed).unwrap();
    for half in 0..years * 2 {
        for _ in 0..36 {
            world.advance(&content, DaySpan::new(5)).unwrap();
        }
        let e = &world.st().economy;
        let mut low: Vec<_> = e.books.iter().map(|(k, b)| (b.grown, k.clone())).collect();
        low.sort();
        let t = &e.lands["TWN"];
        println!(
            "HALF {half} {} TWN grown {} lending {} pool {} rate {} short {} | lowest {:?}",
            crate::date(world.day),
            e.books["TWN"].grown,
            t.lending,
            t.pool / 1_000_000,
            t.rate,
            world.st().routes.grids[&CountryId("TWN".into())].shortage,
            &low[..6]
        );
        if half == years * 2 - 1 || half % 4 == 3 {
            println!(
                "DONE {:?}",
                world.nation(&CountryId("TWN".into())).completed
            );
        }
        if let Err(e) = crate::persistence::encode(&world, &content) {
            println!("SAVE {e}");
        }
    }
}
