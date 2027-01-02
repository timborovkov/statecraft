use super::super::tests::{expect, panel};
use super::*;

/// Three years in office with a few things to remember, and two reviews.
fn busy(content: &Content, player: &str) -> World {
    let mut world = World::new(content, id(player), 7).unwrap();
    world.advance(content, DaySpan::new(200)).unwrap();
    // Leaving and coming back closes a term with a review of the real figures.
    let other = if player == "FRA" { "DEU" } else { "FRA" };
    for country in [id(other), id(player)] {
        let action = StrategyAction::TakeOver { country };
        world.issue(content, Action::Strategy { action }).unwrap();
        world.advance(content, DaySpan::new(1)).unwrap();
    }
    world
}
#[test]
fn the_page_of_the_first_days_explains_itself() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id("BRA"), 3).unwrap();
    for (days, says) in [(0, "first day in office"), (3, "too early to say")] {
        if days > 0 {
            world.advance(&content, DaySpan::new(days)).unwrap();
        }
        for width in [300.0, 420.0, 620.0] {
            let mut page = Record::default();
            let words = panel(width, |ui| page.show(ui, &content, &world));
            expect(&words, &[says]);
        }
    }
}
#[test]
fn every_government_and_its_papers_fit_the_page() {
    let content = Content::grand_strategy_bundled().unwrap();
    for player in ["GBR", "CHN", "SAU"] {
        let world = busy(&content, player);
        let reigns = &world.strategy.as_ref().unwrap().record.reigns;
        assert_eq!(reigns.len(), 3, "{player}");
        for width in [300.0, 420.0, 620.0] {
            let mut page = Record {
                reign: Some(0),
                back: 9,
            };
            let words = panel(width, |ui| page.show(ui, &content, &world));
            let review = reigns[0].reviews[0].page();
            expect(
                &words,
                &[
                    review.paper,
                    "Year by year",
                    "Turning points",
                    "Copy as text",
                ],
            );
            let private = words.iter().any(|w| w == "What people say at home");
            assert_eq!(private, review.private.is_some(), "{player}");
        }
    }
}
