//! The campaign that players get, held still: what it opens with and what some weeks make
//! of it. A change that is meant to leave the game alone, such as removing old code, must
//! not move these numbers. A change to rules or figures does: run the test, check that the
//! countries still do what you expect, and copy the new numbers from the failure.
use sim_core::*;

/// Country, and the world played as that country on seed 7 after `DAYS` days.
const WORLDS: [(&str, u64); 4] = [
    ("KEN", 0xd53b31bd99522bd0),
    ("CUB", 0x1574695cf17b68b8),
    ("CHN", 0x18c392750203bd7e),
    ("FJI", 0x474e619cf945c5cc),
];
/// Long enough for five weeks of the economy and one monthly turn of the governments.
const DAYS: u32 = 36;

#[test]
fn the_played_world_has_not_moved() {
    let content = Content::grand_strategy_world().unwrap();
    let played = std::thread::scope(|scope| {
        let runs = WORLDS.map(|(code, _)| {
            let content = &content;
            scope.spawn(move || {
                let mut w = World::new(content, CountryId(code.into()), 7).unwrap();
                w.advance(content, DaySpan::new(DAYS)).unwrap();
                (code, w.hash())
            })
        });
        runs.map(|run| run.join().unwrap())
    });
    let hash = content.hash();
    assert!(
        hash == 0xee7a3935f4cf9378 && played == WORLDS,
        "content {hash:#018x}, worlds {played:#x?}"
    );
}
