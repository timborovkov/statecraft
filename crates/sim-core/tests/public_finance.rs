//! Bonds, rates, ratings, the central bank, debt trouble, rescues, loans and wealth funds.
use sim_core::*;
use std::collections::BTreeMap;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_world().unwrap();
    let mut world = World::new(&content, id(player), 2000).unwrap();
    refill(&mut world);
    (content, world)
}
fn state(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn refill(world: &mut World) {
    let me = world.player.clone();
    state(world).nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
}
fn purse<'a>(world: &'a mut World, code: &str) -> &'a mut PublicFinance {
    state(world).finance.nations.get_mut(&id(code)).unwrap()
}
fn mine(world: &World) -> &PublicFinance {
    world.public_finance(&world.player).unwrap()
}
fn action(order: FinanceOrder) -> StrategyAction {
    StrategyAction::Finance(order)
}
fn quote(world: &World, content: &Content, order: &FinanceOrder) -> Result<Quote, String> {
    world.strategy_quote(content, &world.player, &action(order.clone()))
}
fn ok(world: &mut World, content: &Content, order: FinanceOrder) -> Quote {
    let q = quote(world, content, &order).unwrap_or_else(|e| panic!("{order:?}: {e}"));
    let action = action(order);
    world.issue(content, Action::Strategy { action }).unwrap();
    world.validate(content).unwrap();
    refill(world);
    q
}
fn no(world: &mut World, content: &Content, order: FinanceOrder, reason: &str) {
    let before = world.hash();
    let action = action(order);
    let error = world
        .issue(content, Action::Strategy { action })
        .unwrap_err();
    assert!(error.contains(reason), "{error:?} should say {reason:?}");
    assert_eq!(world.hash(), before);
}
fn run(world: &mut World, content: &Content, days: u32) {
    world.advance(content, DaySpan::new(days)).unwrap();
    world.validate(content).unwrap();
}
fn round_trip(world: &World, content: &Content) {
    let bytes = persistence::encode(world, content).unwrap();
    assert_eq!(&persistence::decode(&bytes, content).unwrap(), world);
}
fn gdp(content: &Content, code: &str) -> i64 {
    content.country(&id(code)).unwrap().gdp.units()
}
fn total(world: &World, code: &str) -> i64 {
    let a = &world.countries[&id(code)].accounts;
    a.treasury.0 + a.households.0 + a.firms.0 + a.external.0
}
fn cash(world: &World, code: &str) -> i64 {
    world.countries[&id(code)].accounts.treasury.0
}
fn debt(world: &World, code: &str) -> i64 {
    world.countries[&id(code)].debt.0
}
fn sale(content: &Content, code: &str, bps: i64, term: BondTerm) -> BondPlan {
    BondPlan {
        amount: Money(gdp(content, code) * bps / 10_000),
        term,
        foreign: true,
        foreign_money: false,
        extra: 0,
    }
}
/// Everything the state owes falls due tomorrow, and nobody will swap it.
fn call_in_the_debt(world: &mut World) {
    let me = world.player.clone();
    let tomorrow = CampaignDay::new(world.day.units() + 1);
    let c = &mut **world.countries.get_mut(&me).unwrap();
    for b in &mut c.financing.as_mut().unwrap().instruments {
        b.maturity_day = Some(tomorrow);
    }
    purse(world, &me.0).office.refinance = false;
}

#[test]
fn every_country_opens_with_its_own_debt_rate_and_rating() {
    let (content, world) = campaign("GBR");
    world.validate(&content).unwrap();
    assert_eq!(CREDIT_OPENINGS.len(), 15);
    let here = |o: &&CreditOpening| world.countries.contains_key(&id(o.country));
    assert_eq!(
        credit_openings().filter(here).count(),
        world.countries.len()
    );
    for o in credit_openings().filter(here) {
        let who = id(o.country);
        let share = world.debt_share(&content, &who);
        // Debt is kept in whole millions, which are more of a small economy.
        let million = 10_000 / gdp(&content, o.country);
        let off = (share - o.debt * 100).abs();
        assert!(off <= 2 + million, "{}: {share}", o.country);
        assert_eq!(o.source.url().is_none(), o.source == CreditSource::Authored);
        // The ladder adds up, and nothing is left without a due day.
        let years: i64 = world.bond_calendar(&who).iter().map(|y| y.principal).sum();
        let held: i64 = world.bond_holdings(&who).iter().map(|h| h.amount).sum();
        assert_eq!(
            (years, held),
            (debt(&world, o.country), debt(&world, o.country))
        );
    }
    let rating = |c: &str| world.public_finance(&id(c)).unwrap().rating;
    assert!(rating("USA") >= 16 && rating("DEU") >= 16);
    assert!(rating("PRK") < SAFE_GRADE && rating("CUB") < SAFE_GRADE);
    // The funds known to have existed: `data/wealth-funds-2000.json`.
    let funds: Vec<_> = world
        .finance_state()
        .unwrap()
        .nations
        .iter()
        .filter(|(_, p)| p.fund.is_some())
        .map(|(c, _)| c.0.as_str())
        .collect();
    assert_eq!(
        funds,
        [
            "AZE", "BRN", "BWA", "KWT", "MYS", "NOR", "OMN", "SAU", "SGP"
        ]
    );
}
#[test]
fn rate_and_rating_are_the_sum_of_their_reasons() {
    let (content, mut world) = campaign("BRA");
    let me = id("BRA");
    for term in BondTerm::ALL {
        let parts = world.borrowing_rate_parts(&content, &me, *term, false);
        let sum: i32 = parts.iter().map(|p| p.1).sum();
        assert_eq!(world.borrowing_rate(&content, &me, *term, false), sum);
    }
    let parts = world.credit_score_parts(&content, &me);
    let score = world.credit_score(&content, &me);
    assert_eq!(score, parts.iter().map(|p| p.1).sum::<i32>());
    assert_eq!(mine(&world).rating, credit_grade_of(score));
    let (up, down) = world.credit_advice(&content, &me);
    assert!(!up.is_empty() && !down.is_empty());
    // A worse rating, fear and missed payments all make money dearer.
    let calm = world.borrowing_rate(&content, &me, BondTerm::Medium, false);
    state(&mut world).finance.panic = 60;
    let afraid = world.borrowing_rate(&content, &me, BondTerm::Medium, false);
    purse(&mut world, "BRA").rating = 4;
    let poor = world.borrowing_rate(&content, &me, BondTerm::Medium, false);
    assert!(calm < afraid && afraid < poor, "{calm} {afraid} {poor}");
}
#[test]
fn a_bond_sale_moves_real_money_at_a_fixed_rate() {
    let (content, mut world) = campaign("GBR");
    let plan = sale(&content, "GBR", 200, BondTerm::Long);
    let q = quote(
        &world,
        &content,
        &FinanceOrder::SellBonds { plan: plan.clone() },
    )
    .unwrap();
    assert!(q.acceptance.is_some() && q.days.is_some());
    assert!(q.lines.iter().any(|l| l.contains("Expected rate")));
    let (sum, owed) = (total(&world, "GBR"), debt(&world, "GBR"));
    ok(
        &mut world,
        &content,
        FinanceOrder::SellBonds { plan: plan.clone() },
    );
    assert_eq!(debt(&world, "GBR"), owed, "nothing is owed before the sale");
    no(
        &mut world,
        &content,
        FinanceOrder::SellBonds { plan: plan.clone() },
        "already being prepared",
    );
    round_trip(&world, &content);
    run(&mut world, &content, q.days.unwrap() + 1);
    assert_eq!(total(&world, "GBR"), sum, "no money appears or vanishes");
    let bonds = &world.countries[&id("GBR")]
        .financing
        .as_ref()
        .unwrap()
        .instruments;
    let new = bonds.last().unwrap().clone();
    let (holder, term, ..) = new.bond_terms().unwrap();
    assert_eq!((holder, term), (&CreditHolder::Foreign, BondTerm::Long));
    assert_eq!(new.original_principal, plan.amount);
    let rate = new.annual_rate_bps;
    state(&mut world).finance.world_rate = 800;
    run(&mut world, &content, 40);
    let bonds = &world.countries[&id("GBR")]
        .financing
        .as_ref()
        .unwrap()
        .instruments;
    assert_eq!(
        bonds
            .iter()
            .find(|b| b.id == new.id)
            .unwrap()
            .annual_rate_bps,
        rate
    );
}
#[test]
fn lenders_can_refuse_and_a_failed_sale_raises_nothing() {
    let (content, mut world) = campaign("CUB");
    purse(&mut world, "CUB").rating = 1;
    state(&mut world).finance.panic = 90;
    let plan = sale(&content, "CUB", 1000, BondTerm::Long);
    assert!(world.expected_demand(&content, &id("CUB"), &plan) < 10);
    let day = CampaignDay::new(world.day.units() + 1);
    let owed = debt(&world, "CUB");
    purse(&mut world, "CUB").sale = Some(PendingSale {
        plan,
        sale_day: day,
    });
    run(&mut world, &content, 1);
    assert_eq!(debt(&world, "CUB"), owed);
    assert!(world.events.iter().any(|e| e.text.contains("sale fails")));
    let plan = sale(&content, "CUB", 100, BondTerm::Short);
    no(
        &mut world,
        &content,
        FinanceOrder::SellBonds { plan },
        "closed until",
    );
}
#[test]
fn bonds_that_fall_due_are_swapped_or_paid() {
    let (content, mut world) = campaign("GBR");
    let owed = debt(&world, "GBR");
    let first = world.countries[&id("GBR")]
        .financing
        .as_ref()
        .unwrap()
        .instruments[0]
        .clone();
    let due = first.maturity_day.unwrap();
    let days = due.units() - world.day.units();
    run(&mut world, &content, days);
    // A safe borrower rolls the whole bond over: same debt, new due day.
    assert_eq!(world.refinancing_share(&id("GBR")), 100);
    assert!((debt(&world, "GBR") - owed).abs() * 100 < owed);
    assert!(
        world
            .events
            .iter()
            .any(|e| e.text.contains("refinanced for 5 years"))
    );

    let (content, mut world) = campaign("GBR");
    let instruct = FinanceOrder::Instruct {
        refinance: false,
        term: BondTerm::Medium,
        paydown: 0,
    };
    ok(&mut world, &content, instruct.clone());
    no(&mut world, &content, instruct, "already");
    let c = &mut **world.countries.get_mut(&id("GBR")).unwrap();
    let b = &mut c.financing.as_mut().unwrap().instruments[0];
    let open = b.outstanding.0;
    b.maturity_day = Some(CampaignDay::new(world.day.units() + 1));
    let share = open * 100 / gdp(&content, "GBR");
    run(&mut world, &content, 1);
    let paid = owed - debt(&world, "GBR");
    assert!(paid > 0 && share < 10, "{paid} of {open}");
}
#[test]
fn early_repayment_buy_backs_and_the_brake() {
    let (content, mut world) = campaign("DEU");
    let (owed, sum) = (debt(&world, "DEU"), total(&world, "DEU"));
    let amount = Money(gdp(&content, "DEU") / 100);
    ok(&mut world, &content, FinanceOrder::BuyBack { amount });
    let after = debt(&world, "DEU");
    assert!(after < owed && total(&world, "DEU") == sum);
    world.issue(&content, Action::Repay { amount }).unwrap();
    world.validate(&content).unwrap();
    assert_eq!(debt(&world, "DEU"), after - amount.0);
    // The old four-percent loan desk is closed in this campaign.
    assert!(world.issue(&content, Action::Borrow { amount }).is_err());
    ok(
        &mut world,
        &content,
        FinanceOrder::Instruct {
            refinance: true,
            term: BondTerm::Long,
            paydown: 200,
        },
    );
    let before = debt(&world, "DEU");
    run(&mut world, &content, 120);
    assert!(
        debt(&world, "DEU") < before,
        "the sinking fund works by itself"
    );
    purse(&mut world, "DEU").office.rule = BudgetRule::Brake;
    let me = id("DEU");
    let approval = world.home_approval(&content, &me, CreditMatter::Sale);
    assert!(approval.reasons.iter().any(|r| r.0.contains("debt brake")));
}
#[test]
fn a_rebate_returns_cash_to_households_once_a_year() {
    let (content, mut world) = campaign("FRA");
    let amount = Money(gdp(&content, "FRA") / 200);
    let (sum, before) = (total(&world, "FRA"), cash(&world, "FRA"));
    ok(&mut world, &content, FinanceOrder::GiveBack { amount });
    assert_eq!(cash(&world, "FRA"), before - amount.0);
    assert_eq!(total(&world, "FRA"), sum);
    no(
        &mut world,
        &content,
        FinanceOrder::GiveBack { amount },
        "One rebate a year",
    );
}
#[test]
fn missed_payments_become_a_default_and_a_settlement_ends_it() {
    let (content, mut world) = campaign("BRA");
    run(&mut world, &content, 5);
    call_in_the_debt(&mut world);
    let sum = total(&world, "BRA");
    run(&mut world, &content, 2);
    assert!(mine(&world).missed_since.is_some());
    round_trip(&world, &content);
    run(&mut world, &content, 60);
    let plan = sale(&content, "BRA", 100, BondTerm::Short);
    no(
        &mut world,
        &content,
        FinanceOrder::SellBonds { plan },
        "missed",
    );
    run(&mut world, &content, MISSED_LIMIT_DAYS);
    assert_eq!(total(&world, "BRA"), sum);
    let me = id("BRA");
    assert!(world.in_default(&me));
    assert_eq!(credit_letters(mine(&world).rating), "D");
    assert_eq!(mine(&world).defaults.len(), 1);
    assert_eq!(world.countries[&me].arrears_external.0, 0);
    round_trip(&world, &content);
    // Holders grow tired; the campaign goes on.
    run(&mut world, &content, 400);
    refill(&mut world);
    let stopped = world.stopped_debt(&me);
    let q = quote(&world, &content, &FinanceOrder::Settle { cut: 40 }).unwrap();
    assert!(q.acceptance.as_ref().unwrap().accepted(), "{q:?}");
    let owed = debt(&world, "BRA");
    ok(&mut world, &content, FinanceOrder::Settle { cut: 40 });
    assert!(!world.in_default(&me));
    let lost = owed - debt(&world, "BRA");
    assert!(
        (lost - stopped * 40 / 100).abs() < 100,
        "{lost} of {stopped}"
    );
    assert!(world.default_memory(&me) > 80, "but nobody forgets");
    assert!(mine(&world).rating <= 3);
    run(&mut world, &content, 60);
}
#[test]
fn a_default_abroad_spares_savers_at_home() {
    let (content, mut world) = campaign("RUS");
    let me = id("RUS");
    no(
        &mut world,
        &content,
        FinanceOrder::Settle { cut: 5 },
        "between 10% and 70%",
    );
    no(
        &mut world,
        &content,
        FinanceOrder::Settle { cut: 30 },
        "no reason to give",
    );
    let reasons = world
        .home_approval(
            &content,
            &me,
            CreditMatter::Default(DefaultScope::ForeignOnly),
        )
        .reasons;
    assert!(reasons.iter().any(|r| r.0 == "There is no need for it"));
    let order = FinanceOrder::Default {
        scope: DefaultScope::ForeignOnly,
    };
    purse(&mut world, "RUS").missed_since = Some(world.day);
    world.countries.get_mut(&me).unwrap().elite_support = 100;
    world.countries.get_mut(&me).unwrap().legislative_support = 100;
    let foreign: i64 = world
        .bond_holdings(&me)
        .iter()
        .filter(|h| h.holder == CreditHolder::Foreign)
        .map(|h| h.amount)
        .sum();
    let fear = world.finance_state().unwrap().panic;
    let q = ok(&mut world, &content, order);
    assert!(q.acceptance.unwrap().accepted());
    assert_eq!(world.stopped_debt(&me), foreign);
    assert!(world.finance_state().unwrap().panic > fear, "fear spreads");
    assert!(
        world.yearly_interest(&me) > 0,
        "savers at home are still paid"
    );
}
#[test]
fn a_rescue_brings_money_and_conditions_that_bite() {
    let (content, mut world) = campaign("BRA");
    let me = id("BRA");
    no(&mut world, &content, FinanceOrder::AskRescue, "in trouble");
    purse(&mut world, "BRA").rating = 1;
    ok(&mut world, &content, FinanceOrder::AskRescue);
    let offer = mine(&world).offer.clone().expect("the lender agrees");
    round_trip(&world, &content);
    ok(
        &mut world,
        &content,
        FinanceOrder::AnswerRescue {
            answer: RescueAnswer::Bargain,
        },
    );
    let again = mine(&world).offer.clone().unwrap();
    assert!(again.bargained && again.cuts <= offer.cuts);
    no(
        &mut world,
        &content,
        FinanceOrder::AnswerRescue {
            answer: RescueAnswer::Bargain,
        },
        "last offer",
    );
    let c = &mut **world.countries.get_mut(&me).unwrap();
    c.legislative_support = 100;
    let (before, sum) = (cash(&world, "BRA"), total(&world, "BRA"));
    let q = ok(
        &mut world,
        &content,
        FinanceOrder::AnswerRescue {
            answer: RescueAnswer::Accept,
        },
    );
    assert!(q.acceptance.unwrap().accepted());
    let programme = mine(&world).rescue.clone().unwrap();
    assert_eq!(cash(&world, "BRA"), before + programme.tranche.0);
    assert_eq!(total(&world, "BRA"), sum);
    no(
        &mut world,
        &content,
        FinanceOrder::PrintMoney { amount: Money(10) },
        "forbids",
    );
    no(
        &mut world,
        &content,
        FinanceOrder::SetMandate {
            mandate: BankMandate::Controlled,
        },
        "forbids",
    );
    run(&mut world, &content, 60);
    let modifiers = &world.strategy.as_ref().unwrap().nations[&me].modifiers;
    assert!(modifiers.iter().any(|m| m.source == "Rescue programme"));
    // The books are checked: printed money breaks the deal.
    purse(&mut world, "BRA").printed = gdp(&content, "BRA") / 20;
    assert_eq!(
        world.rescue_breach(&content, &me),
        Some("money was printed")
    );
    run(&mut world, &content, 70);
    assert_eq!(mine(&world).rescue.as_ref().unwrap().strikes, 1);
    let rating = mine(&world).rating;
    ok(&mut world, &content, FinanceOrder::LeaveRescue);
    assert!(mine(&world).rescue.is_none() && mine(&world).rating <= rating);
    no(
        &mut world,
        &content,
        FinanceOrder::LeaveRescue,
        "no programme",
    );
}
#[test]
fn printing_takes_from_savers_and_drives_prices() {
    let (content, mut world) = campaign("GBR");
    let amount = Money(gdp(&content, "GBR") / 100);
    no(
        &mut world,
        &content,
        FinanceOrder::PrintMoney { amount },
        "independent",
    );
    let (content, mut world) = campaign("CHN");
    // A fixed rate would hide the fall for a while.
    let coin = &mut purse(&mut world, "CHN").money;
    (coin.regime, coin.tie) = (CurrencyRegime::Float, None);
    let amount = Money(gdp(&content, "CHN") / 50);
    let (sum, before) = (total(&world, "CHN"), cash(&world, "CHN"));
    let prices = mine(&world).inflation;
    ok(&mut world, &content, FinanceOrder::PrintMoney { amount });
    assert_eq!(cash(&world, "CHN"), before + amount.0);
    assert_eq!(
        total(&world, "CHN"),
        sum,
        "the sum of all money stays the same"
    );
    no(
        &mut world,
        &content,
        FinanceOrder::PrintMoney { amount },
        "rest until",
    );
    run(&mut world, &content, 150);
    assert!(
        mine(&world).inflation > prices + 100,
        "{}",
        mine(&world).inflation
    );
    assert!(mine(&world).currency < 10_000);
}
#[test]
fn the_central_bank_can_be_leaned_on_ordered_and_freed() {
    let (content, mut world) = campaign("USA");
    no(
        &mut world,
        &content,
        FinanceOrder::OrderRate { rate: 100 },
        "does not take orders",
    );
    run(&mut world, &content, 40);
    let free = mine(&world).bank.rate;
    ok(&mut world, &content, FinanceOrder::LeanOnBank);
    no(
        &mut world,
        &content,
        FinanceOrder::LeanOnBank,
        "already under pressure",
    );
    run(&mut world, &content, 90);
    assert!(mine(&world).bank.rate < free);
    let (content, mut world) = campaign("CHN");
    ok(&mut world, &content, FinanceOrder::OrderRate { rate: 1000 });
    run(&mut world, &content, 90);
    assert!(mine(&world).bank.rate > 500);
    no(
        &mut world,
        &content,
        FinanceOrder::SetMandate {
            mandate: BankMandate::Independent,
        },
        "No ruler gives up",
    );
}
#[test]
fn loans_between_states_are_paid_from_one_treasury_into_the_other() {
    let (content, mut world) = campaign("USA");
    let (me, them) = (id("USA"), id("BRA"));
    for r in &mut state(&mut world).relations {
        if (r.a == them && r.b == me) || (r.a == me && r.b == them) {
            r.opinion = 90;
        }
    }
    let amount = Money(gdp(&content, "BRA") / 100);
    let order = FinanceOrder::Lend {
        target: them.clone(),
        amount,
        extra: 0,
    };
    let (a, b) = (cash(&world, "USA"), cash(&world, "BRA"));
    let q = ok(&mut world, &content, order);
    assert!(q.acceptance.as_ref().unwrap().accepted(), "{q:?}");
    assert_eq!(cash(&world, "USA"), a - amount.0);
    assert_eq!(cash(&world, "BRA"), b + amount.0);
    assert_eq!(world.owed_between(&me, &them), amount.0);
    assert!(world.debt_leverage(&content, &me, &them) > 0);
    assert_eq!(world.lent_out(&me), [(them.clone(), amount.0)]);
    run(&mut world, &content, 65);
    assert!(
        world
            .ledger
            .iter()
            .any(|e| e.country == me && e.reason.contains("Interest on loans")),
        "interest comes home"
    );
    ok(
        &mut world,
        &content,
        FinanceOrder::ForgiveLoans {
            target: them.clone(),
        },
    );
    assert_eq!(world.owed_between(&me, &them), 0);
    // Other systems can turn a claim into a debt without moving cash.
    let before = cash(&world, "BRA");
    world.bond_owed_to_state(&them, &me, Money(500), 200, BondTerm::Long);
    world.validate(&content).unwrap();
    assert_eq!(cash(&world, "BRA"), before);
    assert_eq!(world.owed_between(&me, &them), 500);
}
#[test]
fn a_wealth_fund_is_founded_fed_and_drawn_on() {
    let (content, mut world) = campaign("GBR");
    let start = Money(gdp(&content, "GBR") / 50);
    let found = |amount| FinanceOrder::FoundFund {
        purpose: FundPurpose::FutureGenerations,
        risk: FundRisk::Balanced,
        source: FundSource::Reserves,
        amount,
    };
    no(&mut world, &content, found(Money(1)), "at least");
    no(
        &mut world,
        &content,
        FinanceOrder::PayIntoFund { amount: Money(1) },
        "no wealth fund",
    );
    world
        .countries
        .get_mut(&id("GBR"))
        .unwrap()
        .legislative_support = 100;
    let (before, sum) = (cash(&world, "GBR"), total(&world, "GBR"));
    ok(&mut world, &content, found(start));
    let f = mine(&world).fund.clone().unwrap();
    assert_eq!((f.value, f.paid_in), (start.0, start.0));
    assert_eq!(cash(&world, "GBR"), before - start.0);
    assert_eq!(
        total(&world, "GBR"),
        sum,
        "assets are never counted as cash"
    );
    run(&mut world, &content, 70);
    let f = mine(&world).fund.clone().unwrap();
    assert!(!f.returns.is_empty() && f.value != start.0);
    round_trip(&world, &content);
    // Raiding the savings of future generations takes time, assent and trust.
    let amount = Money(start.0 / 4);
    let q = quote(&world, &content, &FinanceOrder::TakeFromFund { amount }).unwrap();
    assert_eq!(q.days, Some(180));
    assert!(q.acceptance.is_some());
    purse(&mut world, "GBR").fund.as_mut().unwrap().purpose = FundPurpose::RainyDay;
    ok(&mut world, &content, FinanceOrder::TakeFromFund { amount });
    assert_eq!(mine(&world).fund.as_ref().unwrap().on_its_way(), amount.0);
    run(&mut world, &content, 31);
    assert_eq!(mine(&world).fund.as_ref().unwrap().paid_out, amount.0);
}
#[test]
fn sanctions_freeze_what_a_fund_keeps_abroad() {
    let (content, mut world) = campaign("IRN");
    let me = id("IRN");
    let mut fund = world
        .public_finance(&id("SAU"))
        .unwrap()
        .fund
        .clone()
        .unwrap();
    fund.purpose = FundPurpose::Stakes;
    fund.value = 3000;
    fund.stakes.insert(id("BRA"), 100);
    purse(&mut world, "IRN").fund = Some(fund);
    world.validate(&content).unwrap();
    let barred = world.credit_barred(&me);
    let (frozen, by) = world.fund_frozen(&me);
    assert_eq!(by.len(), barred);
    if barred > 0 {
        assert!(frozen > 0);
        no(
            &mut world,
            &content,
            FinanceOrder::TakeFromFund {
                amount: Money(2900),
            },
            "can be sold",
        );
    }
    assert!(world.stake_weight(&content, &me, &id("BRA")) > 0);
    ok(
        &mut world,
        &content,
        FinanceOrder::SellStake { target: id("BRA") },
    );
    no(
        &mut world,
        &content,
        FinanceOrder::BuyStake {
            target: me,
            amount: Money(10),
        },
        "another government",
    );
}
#[test]
fn every_system_of_rule_has_its_own_road_to_a_decision() {
    let content = Content::grand_strategy_world().unwrap();
    let mut roads = std::collections::BTreeSet::new();
    for n in &content.strategy.as_ref().unwrap().nations {
        let world = World::new(&content, n.country.clone(), 5).unwrap();
        let (who, days) = world.credit_route(&content, &n.country);
        assert!(days > 0);
        roads.insert(who);
        for matter in [
            CreditMatter::Sale,
            CreditMatter::FreeBank,
            CreditMatter::TieBank,
            CreditMatter::Brake,
            CreditMatter::DropBrake,
            CreditMatter::Rescue,
            CreditMatter::Default(DefaultScope::Everyone),
            CreditMatter::Fund,
            CreditMatter::RaidFund,
        ] {
            assert!(
                !world
                    .home_approval(&content, &n.country, matter)
                    .reasons
                    .is_empty()
            );
        }
    }
    for road in [
        "Parliament votes",
        "The party leadership decides",
        "The ruler decides with the council",
        "The religious council decides",
        "The military council decides",
    ] {
        assert!(roads.contains(road), "{road} missing from {roads:?}");
    }
}
#[test]
fn a_refusal_at_home_costs_trust_and_time() {
    let (content, mut world) = campaign("GBR");
    world
        .countries
        .get_mut(&id("GBR"))
        .unwrap()
        .legislative_support = 0;
    let order = FinanceOrder::SetMandate {
        mandate: BankMandate::Controlled,
    };
    let q = ok(&mut world, &content, order.clone());
    assert!(!q.acceptance.unwrap().accepted());
    assert_eq!(mine(&world).bank.mandate, BankMandate::Independent);
    no(&mut world, &content, order, "closed until");
}
#[test]
fn damaged_records_are_refused() {
    let (content, world) = campaign("GBR");
    let broken: [fn(&mut World); 7] = [
        |w| purse(w, "GBR").rating = 20,
        |w| purse(w, "GBR").inflation = LOWEST_INFLATION - 1,
        |w| purse(w, "GBR").office.paydown = 301,
        |w| state(w).finance.panic = 101,
        |w| w.countries.get_mut(&id("GBR")).unwrap().debt.0 += 1,
        |w| {
            let f = purse(w, "SAU").fund.as_mut().unwrap();
            f.stakes.insert(id("GBR"), f.value + 1);
        },
        |w| {
            let c = &mut **w.countries.get_mut(&id("GBR")).unwrap();
            c.financing.as_mut().unwrap().instruments[0].id = LoanId(3);
        },
    ];
    for (i, damage) in broken.iter().enumerate() {
        let mut w = world.clone();
        damage(&mut w);
        assert!(w.validate(&content).is_err(), "damage {i} went unnoticed");
    }
}
#[test]
fn a_busy_campaign_replays_to_the_same_world() {
    let content = Content::grand_strategy_world().unwrap();
    let mut world = World::new(&content, id("USA"), 9).unwrap();
    let issue = |world: &mut World, order| {
        let action = action(order);
        world.issue(&content, Action::Strategy { action }).unwrap();
    };
    issue(
        &mut world,
        FinanceOrder::Instruct {
            refinance: true,
            term: BondTerm::Short,
            paydown: 50,
        },
    );
    issue(
        &mut world,
        FinanceOrder::GiveBack {
            amount: Money(gdp(&content, "USA") / 1000),
        },
    );
    run(&mut world, &content, 75);
    round_trip(&world, &content);
    assert_eq!(
        persistence::replay(&world, &content).unwrap().hash(),
        world.hash()
    );
}
#[test]
fn earlier_packs_know_nothing_of_it() {
    let content = Content::bundled().unwrap();
    let player = content.countries[0].id.clone();
    let mut world = World::new(&content, player.clone(), 1).unwrap();
    assert!(world.finance_state().is_none() && world.public_finance(&player).is_none());
    assert!(!world.in_default(&player));
    world.advance(&content, DaySpan::new(40)).unwrap();
    world.validate(&content).unwrap();
    let text = serde_json::to_string(&world).unwrap();
    assert!(!text.contains("foreign_money") && !text.contains("forgiven"));
}
#[test]
fn governments_look_after_their_money_for_three_years() {
    let content = Content::grand_strategy_world().unwrap();
    let mut world = World::new(&content, id("GBR"), 21).unwrap();
    let opening = world.clone();
    // The largest output each country reached: the figures appear once a year.
    let mut largest = BTreeMap::new();
    for days in [1, 364, 365, 365] {
        run(&mut world, &content, days);
        for who in world.countries.keys() {
            let size = largest.entry(who.clone()).or_insert(0);
            *size = world.gdp(&content, who).max(*size);
        }
    }
    let mut acted = 0;
    for (who, p) in &world.finance_state().unwrap().nations {
        // Nobody borrows more than it can carry. A falling currency makes loans in foreign
        // money heavier, and a war or a crisis shrinks the output they are measured by,
        // without anybody borrowing. Both are left out here: such loans count at their
        // opening value, and against the largest output the country had on the way.
        let c = &world.countries[who];
        let abroad: i64 = (c.financing.iter().flat_map(|f| &f.instruments))
            .filter(|b| b.bond_terms().is_some_and(|(_, _, foreign, _)| foreign))
            .map(|b| b.outstanding.0)
            .sum();
        let owed = c.debt.0 - abroad + abroad * i64::from(p.currency_mark) / 10_000;
        let share = owed * 10_000 / largest[who];
        let limit = (opening.debt_share(&content, who) + 1_500).max(10_000);
        assert!(share <= limit, "{}: {share}, at most {limit}", who.0);
        let old = opening.public_finance(who).unwrap();
        if who != &world.player && (p.office != old.office || p.fund != old.fund) {
            acted += 1;
        }
        assert!(p.rate_history.len() >= 35);
    }
    assert!(acted >= 5, "only {acted} governments did anything");
}
#[test]
fn a_full_fund_stops_saving_and_starts_to_pay() {
    let (content, mut world) = campaign("GBR");
    let size = gdp(&content, "SAU");
    let fund = purse(&mut world, "SAU").fund.as_mut().unwrap();
    fund.value = size * 3 / 5;
    fund.paid_in = fund.paid_in.max(fund.value);
    fund.source = FundSource::Exports;
    fund.payout = 0;
    world.validate(&content).unwrap();
    run(&mut world, &content, 365);
    let fund = world.public_finance(&id("SAU")).unwrap().fund.as_ref();
    let fund = fund.unwrap();
    assert_eq!((fund.source, fund.payout), (FundSource::Reserves, 300));
    assert!(fund.paid_out > 0);
}

#[test]
fn what_homes_lend_leaves_their_savings_and_no_forged_purse_passes() {
    let (content, mut world) = campaign("BRA");
    let mut plan = sale(&content, "BRA", 40, BondTerm::Medium);
    plan.foreign = false;
    plan.extra = 200;
    let amount = plan.amount.0;
    let mut without = world.clone();
    let q = ok(&mut world, &content, FinanceOrder::SellBonds { plan });
    // The economy takes note of the sale at its next weekly step.
    let days = q.days.unwrap() + 8;
    run(&mut world, &content, days);
    run(&mut without, &content, days);
    let saved = |w: &World| {
        let s = w.strategy.as_ref().unwrap();
        s.economy.purses_of(&*s.population, "BRA").1 / ECO_MILLION
    };
    let lent = saved(&without) - saved(&world);
    // The two campaigns drift a little apart on the way.
    assert!(
        lent * 100 >= amount * 95 && lent <= amount,
        "{lent} of {amount}"
    );
    round_trip(&world, &content);
    // A purse that hides a part of the loan does not pass.
    let state = world.strategy.as_mut().unwrap();
    state.economy.lands.get_mut("BRA").unwrap().pool += 1;
    assert!(world.validate(&content).is_err());
}

/// The player's treasury spends all it has abroad.
fn empty_the_treasury(world: &mut World) {
    let me = world.player.clone();
    let c = &mut **world.countries.get_mut(&me).unwrap();
    let all = c.accounts.treasury.0;
    c.accounts.treasury.0 = 0;
    c.accounts.external.0 += all;
    c.budget.payments.0 += all;
}
fn news<'a>(world: &'a World, text: &str) -> Vec<&'a Event> {
    let mine = |e: &&Event| e.country == world.player && e.text.contains(text);
    world.events.iter().filter(mine).collect()
}
const ROUTINE: &str = "The debt office sells bonds";
const UNFUNDED: &str = "finds no lenders";

#[test]
fn the_debt_office_borrows_for_bills_unless_it_must_pay_in_cash() {
    let (content, opening) = campaign("GBR");
    let me = opening.player.clone();
    let after = |refinance: bool| {
        let mut world = opening.clone();
        empty_the_treasury(&mut world);
        if !refinance {
            let order = FinanceOrder::Instruct {
                refinance,
                term: BondTerm::Medium,
                paydown: 0,
            };
            ok(&mut world, &content, order);
        }
        // Far from the cap, where influence only grows unless it is spent.
        let influence = 100 * 100;
        state(&mut world).nations.get_mut(&me).unwrap().influence = influence;
        run(&mut world, &content, 25);
        round_trip(&world, &content);
        let now = world.strategy.as_ref().unwrap().nations[&me].influence;
        assert!(now >= influence, "routine sales cost no influence");
        world
    };
    let (on, off) = (after(true), after(false));
    assert!(mine(&on).borrowed > 0 && mine(&off).borrowed == 0);
    // It is reported, but not as important news.
    let sales = news(&on, ROUTINE);
    assert!(!sales.is_empty() && sales.iter().all(|e| !e.important));
    assert!(news(&off, ROUTINE).is_empty());
    assert_eq!(on, after(true), "the same campaign borrows the same");
}
#[test]
fn the_debt_office_borrows_ahead_of_a_deficit_but_not_against_a_debt_brake() {
    let (content, opening) = campaign("GBR");
    let sold = |yearly_deficit: i64, rule: BudgetRule| {
        let mut world = opening.clone();
        let size = gdp(&content, "GBR");
        let cash = world.countries[&id("GBR")].available_cash().0;
        // A quarter of this deficit is more than the treasury holds.
        let step = (cash * 6).max(size / 10) * yearly_deficit / 12;
        let p = purse(&mut world, "GBR");
        p.office.rule = rule;
        p.worth = (0..4).map(|m| -m * step).collect();
        run(&mut world, &content, 15);
        mine(&world).borrowed
    };
    assert_eq!(sold(0, BudgetRule::Free), 0);
    assert!(sold(1, BudgetRule::Free) > 0);
    assert_eq!(sold(1, BudgetRule::Brake), 0);
}
/// Lenders who take only part of a sale must not leave the treasury short.
#[test]
fn the_debt_office_asks_wary_lenders_for_more_than_it_needs() {
    for code in ["POL", "BRA", "EGY"] {
        let (content, mut world) = campaign(code);
        empty_the_treasury(&mut world);
        let size = gdp(&content, code);
        let p = purse(&mut world, code);
        // A long way below the grades that everybody buys.
        p.rating = 3;
        // A deficit of 8% of output: a quarter of it and the reserve make 3%.
        p.worth = (0..4).map(|m| -m * size / 150).collect();
        run(&mut world, &content, 15);
        let sales = news(&world, ROUTINE);
        assert_eq!(sales.len(), 1, "{code}");
        let raised = mine(&world).borrowed;
        // Twelve days of income and the mood of the day may lower it a little.
        let share = raised * 1000 / size;
        assert!(
            (23..=45).contains(&share),
            "{code} raised {share} thousandths"
        );
    }
}
/// Nobody lends beyond 150% of a year's output, and just below it the office sells no scraps.
#[test]
fn the_debt_office_stops_at_the_limit_of_the_debt() {
    let (content, opening) = campaign("GBR");
    let sold_with_room = |bps: i64| {
        let mut world = opening.clone();
        empty_the_treasury(&mut world);
        let size = gdp(&content, "GBR");
        let c = &mut **world.countries.get_mut(&id("GBR")).unwrap();
        let more = size * 3 / 2 - size * bps / 10_000 - c.debt.0;
        c.debt.0 += more;
        let bonds = &mut c.financing.as_mut().unwrap().instruments;
        let last = bonds.iter_mut().max_by_key(|b| b.maturity_day).unwrap();
        last.outstanding.0 += more;
        run(&mut world, &content, 15);
        mine(&world).borrowed
    };
    assert_eq!(sold_with_room(5), 0);
    assert!(sold_with_room(300) > 0);
}
#[test]
fn a_refusal_at_home_does_not_stop_routine_sales_but_a_shut_market_does() {
    let (content, opening) = campaign("GBR");
    let after = |key: &str| {
        let mut world = opening.clone();
        empty_the_treasury(&mut world);
        let until = CampaignDay::new(world.day.units() + 90);
        purse(&mut world, "GBR").rests.insert(key.into(), until);
        run(&mut world, &content, 60);
        world
    };
    let refused = after("sale");
    assert!(mine(&refused).borrowed > 0 && news(&refused, UNFUNDED).is_empty());
    let shut = after("market");
    assert_eq!(mine(&shut).borrowed, 0);
    let warnings = news(&shut, UNFUNDED);
    assert_eq!(warnings.len(), 1, "said once, not every month");
    assert!(warnings[0].important);
}
#[test]
fn a_government_that_can_pay_may_still_choose_to_default() {
    let (content, opening) = campaign("PRK");
    let me = id("PRK");
    let order = FinanceOrder::Default {
        scope: DefaultScope::Everyone,
    };
    assert!(opening.debt_trouble(&content, &me).is_none());
    // Without support the answer is no, and payments go on.
    let mut world = opening.clone();
    world.countries.get_mut(&me).unwrap().elite_support = 40;
    let q = ok(&mut world, &content, order.clone());
    assert!(!q.acceptance.unwrap().accepted());
    assert!(!world.in_default(&me) && mine(&world).defaults.is_empty());
    no(&mut world, &content, order.clone(), "closed until");

    let mut world = opening.clone();
    world.countries.get_mut(&me).unwrap().elite_support = 100;
    let prestige = world.strategy.as_ref().unwrap().nations[&me].prestige;
    let q = ok(&mut world, &content, order.clone());
    assert!(q.acceptance.unwrap().accepted());
    assert!(world.in_default(&me));
    assert_eq!((mine(&world).rating, mine(&world).defaults.len()), (0, 1));
    assert!(world.strategy.as_ref().unwrap().nations[&me].prestige < prestige);
    no(&mut world, &content, order, "stopped already");
    let plan = sale(&content, "PRK", 100, BondTerm::Medium);
    let shut = FinanceOrder::SellBonds { plan };
    no(&mut world, &content, shut, "in default");
    // The debt office finds the door shut as well.
    empty_the_treasury(&mut world);
    run(&mut world, &content, 45);
    assert_eq!(mine(&world).borrowed, 0);
    round_trip(&world, &content);
}
/// A prepared sale was measured against the output of that day; a little less output since
/// then does not damage the campaign.
#[test]
fn a_prepared_bond_sale_survives_a_fall_in_output() {
    for code in ["BRA", "DEU", "SAU"] {
        let (content, mut world) = campaign(code);
        let plan = BondPlan {
            amount: Money(world.gdp(&content, &id(code)) / 10),
            extra: 200,
            ..sale(&content, code, 100, BondTerm::Medium)
        };
        ok(&mut world, &content, FinanceOrder::SellBonds { plan });
        let book = state(&mut world).economy.books.get_mut(code).unwrap();
        book.grown = book.grown * 9 / 10;
        world.validate(&content).unwrap();
        round_trip(&world, &content);
        // The country may have been far larger when it ordered the sale.
        let book = state(&mut world).economy.books.get_mut(code).unwrap();
        book.grown /= 100;
        world.validate(&content).unwrap();
        // A sum that no campaign could have asked for is still refused.
        let all: i64 = content.countries.iter().map(|c| c.gdp.units()).sum();
        purse(&mut world, code).sale.as_mut().unwrap().plan.amount = Money(all * 10 + 1);
        assert!(world.validate(&content).is_err());
    }
}
/// The goodwill that a quote promises, in points.
fn promised(q: &Quote) -> i32 {
    let line = q.lines.iter().find(|l| l.contains(" opinion"));
    line.map_or(0, |l| {
        let at = l.find('+').unwrap() + 1;
        l[at..].split(' ').next().unwrap().parse().unwrap()
    })
}
#[test]
fn goodwill_for_a_loan_follows_its_size_and_cannot_be_farmed() {
    for (me, them) in [("USA", "BRA"), ("DEU", "POL"), ("FRA", "TUR")] {
        let (content, mut world) = campaign(me);
        for r in &mut state(&mut world).relations {
            r.opinion = 40;
        }
        let target = id(them);
        let size = world.gdp(&content, &target);
        let lend = |amount| FinanceOrder::Lend {
            target: target.clone(),
            amount: Money(amount),
            extra: 0,
        };
        let forgive = FinanceOrder::ForgiveLoans {
            target: target.clone(),
        };
        let standing = |w: &World| {
            let s = w.strategy.as_ref().unwrap();
            (s.opinion(&id(me), &target), s.nations[&id(me)].prestige)
        };
        // A token sum buys nothing.
        let before = standing(&world);
        ok(&mut world, &content, lend(1));
        assert_eq!(standing(&world), before);
        let mut small = world.clone();
        ok(&mut small, &content, forgive.clone());
        assert_eq!(standing(&small), before);
        // A real one brings what the quote says, and a larger one more.
        let q = ok(&mut world, &content, lend(size / 100));
        let first = promised(&q);
        assert!(first > 0 && q.acceptance.unwrap().accepted());
        assert_eq!(standing(&world).0, before.0 + first);
        let q = quote(&world, &content, &lend(size / 25)).unwrap();
        assert!(promised(&q) > first);
        let (opinion, prestige) = standing(&world);
        let q = ok(&mut world, &content, forgive.clone());
        assert!(promised(&q) > first);
        let now = standing(&world);
        assert_eq!(now, (opinion + promised(&q), prestige + 2));
        // The next gift of this kind has to wait a year.
        ok(&mut world, &content, lend(size / 100));
        no(&mut world, &content, forgive, "once a year");
    }
}
#[test]
fn leaving_a_rescue_never_raises_a_rating() {
    for (rating, after) in [(0, 0), (1, 1), (2, 1), (6, 4)] {
        let (content, mut world) = campaign("BRA");
        purse(&mut world, "BRA").rating = 1;
        ok(&mut world, &content, FinanceOrder::AskRescue);
        let me = id("BRA");
        let c = &mut **world.countries.get_mut(&me).unwrap();
        c.legislative_support = 100;
        ok(
            &mut world,
            &content,
            FinanceOrder::AnswerRescue {
                answer: RescueAnswer::Accept,
            },
        );
        purse(&mut world, "BRA").rating = rating;
        ok(&mut world, &content, FinanceOrder::LeaveRescue);
        assert_eq!(mine(&world).rating, after, "from {rating}");
    }
}
