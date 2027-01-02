//! Orders of the daily accounts that the economy of a campaign has replaced. Nothing would
//! ever carry them out, so they are refused. The tests of `strategy::economy_budget` show that a
//! campaign that gave one before that goes on.
use sim_core::*;

/// Large and small, rich and poor, market and planned economies.
const COUNTRIES: [&str; 8] = ["KEN", "CUB", "CHN", "BRA", "UKR", "SAU", "FJI", "VNM"];

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn supplies(content: &Content, country: &CountryId) -> Vec<Action> {
    let production = content.production.as_ref().unwrap();
    let quantity = ProductionQuantity(production.countries[country].construction_unit.0);
    let goods = content.industrial_trade.as_ref().unwrap().goods.keys();
    let days = NeedDays::new(1);
    goods
        .map(|good| Action::OrderIndustrialTrade {
            good: good.clone(),
            direction: IndustrialTradeDirection::Import,
            quantity,
        })
        .chain([GoodKind::Food, GoodKind::Energy].map(|good| Action::ProcureReserve { good, days }))
        .collect()
}
#[test]
fn orders_that_nothing_would_carry_out_are_refused() {
    let content = Content::grand_strategy_world().unwrap();
    let rules = content.industry.as_ref().unwrap();
    let closing = &rules.retirement.as_ref().unwrap().policies;
    let mut w = World::new(&content, id(COUNTRIES[0]), 7).unwrap();
    for country in content.countries.iter().map(|c| &c.id) {
        w.player = country.clone();
        // Nothing else stands in the way of these orders.
        let c = w.countries.get_mut(country).unwrap();
        (c.legislative_support, c.elite_support, c.council_support) = (100, 100, 100);
        let programmes = rules.policies.keys().chain(closing.keys());
        let programmes = programmes.map(|policy| Action::Enact {
            policy: policy.clone(),
            value: 1,
        });
        for action in programmes.chain(supplies(&content, country)) {
            let error = w.issue(&content, action).unwrap_err();
            assert!(error.contains("change nothing"), "{}: {error}", country.0);
        }
    }
}
