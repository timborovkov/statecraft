//! Rules that must hold under every government of the roster, whatever its regime.
use sim_core::*;

/// Win support first where the government cannot pass the order at once.
fn with_support(w: &mut World, c: &Content, blocked: Result<(), String>) {
    if let Err(reason) = blocked {
        assert!(reason.contains("Negotiate"), "{}: {reason}", w.player.0);
        let support = w.preview(c, &w.player, &"coalition".into(), 1).unwrap();
        w.issue(
            c,
            Action::Enact {
                policy: "coalition".into(),
                value: 1,
            },
        )
        .unwrap();
        w.advance(c, support.delay).unwrap();
    }
}

fn targets(c: &Country) -> FiscalTargets {
    FiscalTargets {
        income_tax: if c.tax < 45 { c.tax + 1 } else { 44 },
        services: if c.services < 18 { c.services + 1 } else { 17 },
        welfare: if c.welfare > 0 { c.welfare - 1 } else { 1 },
    }
}

#[test]
fn each_government_can_deliver_a_funded_budget() {
    let c = Content::bundled().unwrap();
    for country in &c.countries {
        let mut w = World::new(&c, country.id.clone(), 17).unwrap();
        let t = targets(w.player_country());
        let blocked = w.preview_budget(&c, &w.player, 2000, &t).map(drop);
        with_support(&mut w, &c, blocked);
        let preview = w.preview_budget(&c, &w.player, 2000, &t).unwrap();
        let before = w.player_country().accounts.treasury;
        let id = BudgetBillId(w.next_command.0);
        w.issue(
            &c,
            Action::ProposeBudget {
                year: 2000,
                targets: t.clone(),
            },
        )
        .unwrap();
        assert_eq!(
            w.player_country().accounts.treasury.0,
            before.0 - preview.fee.0
        );
        assert_eq!(
            w.player_country().committed_cash,
            preview.implementation_cost
        );
        w.advance(
            &c,
            sim_core::DaySpan::new((preview.review_day).units() - w.day.units()),
        )
        .unwrap();
        let bill = w
            .player_country()
            .fiscal_plans
            .as_ref()
            .unwrap()
            .bills
            .iter()
            .find(|b| b.id == id)
            .unwrap();
        assert_eq!(bill.status, BudgetBillStatus::Enacted, "{}", country.id.0);
        assert_eq!(bill.programmes.len(), 3);
        let due = w
            .player_country()
            .projects
            .iter()
            .map(|p| p.due_day)
            .max()
            .unwrap();
        w.advance(&c, sim_core::DaySpan::new((due).units() - w.day.units()))
            .unwrap();
        assert_eq!(
            FiscalTargets::current(w.player_country()),
            t,
            "{}",
            country.id.0
        );
        w.validate(&c).unwrap();
        assert_eq!(persistence::replay(&w, &c).unwrap(), w);
    }
}

#[test]
fn each_government_collects_the_income_tax_it_sets() {
    let c = Content::bundled().unwrap();
    for country in &c.countries {
        let mut w = World::new(&c, country.id.clone(), 17).unwrap();
        assert!(w.player_country().income_tax_report.is_none());
        w.advance(&c, sim_core::DaySpan::new(1)).unwrap();
        let rate = if w.player_country().tax < 45 {
            w.player_country().tax + 1
        } else {
            44
        };
        let blocked = w
            .preview(&c, &w.player, &"income_tax".into(), rate)
            .map(drop);
        with_support(&mut w, &c, blocked);
        let preview = w
            .preview(&c, &w.player, &"income_tax".into(), rate)
            .unwrap();
        let settled = w.player_country().income_tax_report.clone();
        w.issue(
            &c,
            Action::Enact {
                policy: "income_tax".into(),
                value: rate,
            },
        )
        .unwrap();
        assert_eq!(w.player_country().income_tax_report, settled);
        w.advance(&c, preview.delay).unwrap();
        let country = w.player_country();
        let report = country.income_tax_report.as_ref().unwrap();
        assert_eq!(report.standard_rate, rate);
        assert_eq!(report.paid(), country.report.revenue);
        assert_eq!(
            report
                .groups
                .iter()
                .map(|g| g.assessment.gross.0)
                .sum::<i64>(),
            country.report.wages.0
        );
        let public = country
            .households
            .iter()
            .find(|h| h.id == "public")
            .unwrap();
        let assessed = report.groups.iter().find(|g| g.group == "public").unwrap();
        assert!(public.income.0 > assessed.assessment.gross.0);
        w.validate(&c).unwrap();
        assert_eq!(persistence::replay(&w, &c).unwrap(), w);
    }
}

#[test]
fn money_set_aside_comes_from_actual_receipts() {
    let content = Content::bundled().unwrap();
    let (mut funded, mut no_receipts) = (0, 0);
    for d in &content.countries {
        let mut w = World::new(&content, d.id.clone(), 17).unwrap();
        let rate = (w.player_country().tax + 1).min(45);
        let (policy, value) = if w
            .preview(&content, &w.player, &"income_tax".into(), rate)
            .is_ok()
        {
            ("income_tax", rate)
        } else {
            ("coalition", 1)
        };
        let cost = w
            .preview(&content, &w.player, &policy.into(), value)
            .unwrap()
            .cost;
        let available = w.player_country().available_cash();
        w.issue(&content, Action::Repay { amount: available })
            .unwrap();
        assert_eq!(w.player_country().available_cash(), Money(0));
        assert!(
            w.preview(&content, &w.player, &policy.into(), value)
                .is_err()
        );
        let request = CashHoldId(w.next_command.0);
        let cash = w.player_country().accounts.treasury;
        let debt = w.player_country().debt;
        w.issue(
            &content,
            Action::HoldCash {
                target: cost,
                days: sim_core::DaySpan::new(90),
            },
        )
        .unwrap();
        assert_eq!(w.player_country().retained_cash(), Money(0));
        assert_eq!(w.player_country().accounts.treasury, cash);
        let mut receipts = 0;
        for _ in 0..89 {
            if w.player_country().retained_cash() == cost {
                break;
            }
            w.advance(&content, sim_core::DaySpan::new(1)).unwrap();
            receipts += w.player_country().report.revenue.0;
        }
        if receipts == 0 {
            no_receipts += 1;
            assert_eq!(w.player_country().retained_cash(), Money(0));
            assert_eq!(w.player_country().available_cash(), Money(0));
            assert!(
                w.preview(&content, &w.player, &policy.into(), value)
                    .is_err()
            );
            assert!(
                w.player_country().cash_management.as_ref().unwrap().records[0]
                    .funded_notice_day
                    .is_none()
            );
            w.advance(&content, sim_core::DaySpan::new(1)).unwrap();
            assert!(
                w.player_country()
                    .cash_management
                    .as_ref()
                    .unwrap()
                    .active()
                    .is_none()
            );
            assert_eq!(w.player_country().retained_cash(), Money(0));
            assert_eq!(persistence::replay(&w, &content).unwrap(), w);
            continue;
        }
        funded += 1;
        assert_eq!(
            w.player_country().retained_cash(),
            cost,
            "{} must actually collect its decision cost",
            d.id.0
        );
        assert_eq!(w.player_country().debt, debt, "retention must not borrow");
        let available = w.player_country().available_cash();
        let arrears = w.player_country().arrears;
        w.issue(&content, Action::ReleaseCash { request }).unwrap();
        assert_eq!(
            w.player_country().available_cash(),
            Money(available.0 + cost.0)
        );
        assert_eq!(w.player_country().arrears, arrears);
        let preview = w
            .preview(&content, &w.player, &policy.into(), value)
            .unwrap();
        w.issue(
            &content,
            Action::Enact {
                policy: policy.into(),
                value,
            },
        )
        .unwrap();
        assert_eq!(
            w.player_country().committed_cash,
            Money(cost.0 - preview.upfront_payment.0)
        );
        assert_eq!(
            w.player_country().budget.expected_cash(),
            w.player_country().accounts.treasury.0
        );
        let bytes = persistence::encode(&w, &content).unwrap();
        assert_eq!(persistence::decode(&bytes, &content).unwrap(), w);
        assert_eq!(persistence::replay(&w, &content).unwrap(), w);
    }
    assert_eq!((funded, no_receipts), (14, 1));
}

#[test]
fn each_government_can_take_a_dated_loan_and_repay_it() {
    let content = Content::bundled().unwrap();
    for definition in &content.countries {
        let mut world = World::new(&content, definition.id.clone(), 17).unwrap();
        let amount = Money((definition.gdp.units() / 100).max(1));
        for _ in 0..4 {
            if world
                .preview_borrowing(&content, &world.player, amount)
                .is_ok()
            {
                break;
            }
            let support = world
                .preview(&content, &world.player, &"coalition".into(), 1)
                .unwrap();
            world
                .issue(
                    &content,
                    Action::Enact {
                        policy: "coalition".into(),
                        value: 1,
                    },
                )
                .unwrap();
            world.advance(&content, support.delay).unwrap();
        }
        let preview = world
            .preview_borrowing(&content, &world.player, amount)
            .unwrap();
        let id = LoanId(world.next_command.0);
        world.issue(&content, Action::Borrow { amount }).unwrap();
        world.advance(&content, preview.consent_days).unwrap();
        let loan = world
            .player_country()
            .financing
            .as_ref()
            .unwrap()
            .instruments
            .iter()
            .find(|loan| loan.id == id)
            .unwrap();
        assert_eq!(loan.issued_day, world.day);
        assert_eq!(
            loan.maturity_day,
            Some(sim_core::CampaignDay::new(world.day.units() + 365))
        );
        assert_eq!(loan.maturity_repaid, Some(Money(0)));
        assert!(
            world
                .player_country()
                .financing
                .as_ref()
                .unwrap()
                .instruments[0]
                .maturity_day
                .is_none()
        );
        world
            .advance(&content, sim_core::DaySpan::new(364))
            .unwrap();
        assert_eq!(
            world
                .player_country()
                .financing
                .as_ref()
                .unwrap()
                .instruments
                .iter()
                .find(|loan| loan.id == id)
                .unwrap()
                .outstanding,
            amount
        );
        let before = world.player_country().debt.0;
        world.advance(&content, sim_core::DaySpan::new(1)).unwrap();
        let loan = world
            .player_country()
            .financing
            .as_ref()
            .unwrap()
            .instruments
            .iter()
            .find(|loan| loan.id == id)
            .unwrap();
        let paid = loan.maturity_repaid.unwrap().0;
        assert!((0..=amount.0).contains(&paid));
        assert_eq!(loan.outstanding.0, amount.0 - paid);
        assert_eq!(world.player_country().debt.0, before - paid);
        assert_eq!(world.player_country().budget.principal_repaid, Money(paid));
        assert_eq!(
            world.player_country().budget.expected_cash(),
            world.player_country().accounts.treasury.0
        );
        world.validate(&content).unwrap();
        assert_eq!(persistence::replay(&world, &content).unwrap(), world);
    }
}

#[test]
fn interest_follows_the_days_money_was_owed() {
    let content = Content::bundled().unwrap();
    for d in &content.countries {
        let mut w = World::new(&content, d.id.clone(), 17).unwrap();
        let opening = w.player_country().debt;
        w.advance(&content, sim_core::DaySpan::new(30)).unwrap();
        let s = w
            .player_country()
            .financing
            .as_ref()
            .unwrap()
            .interest_accrual
            .as_ref()
            .unwrap();
        assert_eq!(s.principal_days, opening.0 as u64 * 30, "{}", d.id.0);
        assert_eq!(
            s.whole_assessed().0,
            s.paid.0 + w.player_country().arrears_external.0
        );
        let amount = Money(w.player_country().available_cash().0.min(100));
        assert!(amount.0 > 0);
        w.issue(&content, Action::Repay { amount }).unwrap();
        w.validate(&content).unwrap();
        let bytes = persistence::encode(&w, &content).unwrap();
        let mut resumed = persistence::decode(&bytes, &content).unwrap();
        w.advance(&content, sim_core::DaySpan::new(1)).unwrap();
        resumed
            .advance(&content, sim_core::DaySpan::new(1))
            .unwrap();
        assert_eq!(w, resumed);
        let s = w
            .player_country()
            .financing
            .as_ref()
            .unwrap()
            .interest_accrual
            .as_ref()
            .unwrap();
        assert_eq!(s.principal_days, opening.0 as u64 * 31 - amount.0 as u64);
        assert_eq!(
            s.last.as_ref().unwrap().principal,
            Money(opening.0 - amount.0)
        );
        assert_eq!(
            s.whole_assessed().0,
            s.paid.0 + w.player_country().arrears_external.0
        );
        assert_eq!(
            w.player_country().budget.expected_cash(),
            w.player_country().accounts.treasury.0
        );
        assert_eq!(persistence::replay(&w, &content).unwrap(), w);
    }
}

#[test]
fn every_opening_programme_suits_the_party_in_power() {
    let content = Content::bundled().unwrap();
    let mut routes = (0, 0, 0);
    for d in &content.countries {
        let world = World::new(&content, d.id.clone(), 17).unwrap();
        let before = world.hash();
        let alignment = world
            .party_alignment_for(
                &content,
                &d.id,
                &FiscalTargets::current(world.player_country()),
            )
            .unwrap()
            .unwrap();
        assert_eq!(
            alignment.penalty, 0,
            "opening platform is aligned for {}",
            d.id.0
        );
        match alignment.metric {
            Some(PartyBackingMetric::Legislative) => {
                routes.0 += 1;
                assert_eq!(alignment.known_positions_bps.units(), 10000);
            }
            Some(PartyBackingMetric::PartyLeadership) => {
                routes.1 += 1;
                assert_eq!(alignment.known_positions_bps.units(), 10000);
            }
            None => {
                routes.2 += 1;
                assert_eq!(alignment.max_penalty, 0);
            }
        }
        assert_eq!(world.hash(), before);
    }
    assert_eq!(routes, (9, 2, 4));
}

#[test]
fn parties_weigh_in_where_the_regime_gives_them_a_say() {
    let content = Content::bundled().unwrap();
    let world = World::new(&content, CountryId("DEU".into()), 17).unwrap();
    let before = world.hash();
    let targets = FiscalTargets {
        income_tax: 45,
        services: 18,
        welfare: 12,
    };
    let alignment = world
        .party_alignment_for(&content, &world.player, &targets)
        .unwrap()
        .unwrap();
    assert!(alignment.penalty > 0);
    assert_eq!(alignment.parties.iter().filter(|p| p.weight > 0).count(), 2);
    assert_eq!(
        alignment
            .parties
            .iter()
            .find(|p| p.party.0 == "DEU:spd")
            .unwrap()
            .weight,
        45
    );
    assert_eq!(
        alignment
            .parties
            .iter()
            .find(|p| p.party.0 == "DEU:greens")
            .unwrap()
            .weight,
        10
    );
    assert!(
        world
            .preview(&content, &world.player, &"income_tax".into(), 45)
            .unwrap()
            .explanation
            .contains("monthly political reviews")
    );
    assert_eq!(world.hash(), before);
    for id in ["CHN", "CUB"] {
        let w = World::new(&content, CountryId(id.into()), 17).unwrap();
        let r = w
            .party_alignment_for(&content, &w.player, &targets)
            .unwrap()
            .unwrap();
        assert_eq!(r.metric, Some(PartyBackingMetric::PartyLeadership));
        assert!(r.penalty > 0);
        assert_eq!(r.parties.iter().filter(|p| p.weight == 1).count(), 1);
    }
    for id in ["SAU", "IRN", "PRK", "MMR"] {
        let w = World::new(&content, CountryId(id.into()), 17).unwrap();
        let r = w
            .party_alignment_for(&content, &w.player, &targets)
            .unwrap()
            .unwrap();
        assert_eq!(r.metric, None);
        assert_eq!(r.penalty, 0);
        assert!(r.parties.iter().any(|p| p.distance_bps.is_none()));
    }
}

#[test]
fn a_government_sees_its_own_records_and_no_others() {
    let content = Content::bundled().unwrap();
    for country in &content.countries {
        let mut world = World::new(&content, country.id.clone(), 17).unwrap();
        let opening = world.clone();
        let mut wrong_content = content.clone();
        wrong_content.description.push_str(" different");
        assert!(
            world
                .advance(&wrong_content, sim_core::DaySpan::new(1))
                .is_err()
        );
        assert!(
            world
                .advance(&content, sim_core::DaySpan::new(3661))
                .is_err()
        );
        assert_eq!(world, opening);
        let action = Action::Enact {
            policy: "income_tax".into(),
            value: 30,
        };
        let _ = world.issue(&content, action);
        world.advance(&content, sim_core::DaySpan::new(60)).unwrap();
        world.validate(&content).unwrap();
        let before = world.clone();
        let view = world
            .project(&content, Viewer::Government(country.id.clone()))
            .unwrap();
        assert!(!view.own_events.as_ref().unwrap().is_empty());
        let own_events = view.own_events.unwrap();
        assert!(own_events.iter().all(|event| event.country == country.id));
        for event in own_events
            .iter()
            .take(1)
            .chain(own_events.iter().rev().take(1))
        {
            assert_eq!(event.country, country.id);
            assert_eq!(
                world
                    .event_by_reference(
                        &content,
                        Viewer::Government(country.id.clone()),
                        event.id.as_ref().unwrap()
                    )
                    .unwrap(),
                Some(event)
            );
        }
        for event in world
            .events
            .iter()
            .filter(|event| event.country != country.id)
            .take(1)
        {
            assert!(
                world
                    .event_by_reference(
                        &content,
                        Viewer::Government(country.id.clone()),
                        event.id.as_ref().unwrap()
                    )
                    .unwrap()
                    .is_none()
            );
        }
        assert!(
            world
                .project(&content, Viewer::Observer)
                .unwrap()
                .own_events
                .is_none()
        );
        assert_eq!(world, before);
        assert_eq!(world, persistence::replay(&world, &content).unwrap());
    }
}

#[test]
fn news_of_a_programme_leads_to_its_record() {
    let c = Content::bundled().unwrap();
    for country in &c.countries {
        let mut w = World::new(&c, country.id.clone(), 17).unwrap();
        let action = Action::Enact {
            policy: "income_tax".into(),
            value: 30,
        };
        let accepted = w.issue(&c, action);
        w.advance(&c, sim_core::DaySpan::new(60)).unwrap();
        w.validate(&c).unwrap();
        if accepted.is_ok() {
            assert!(w.events.iter().any(|event| event.country == w.player
                && matches!(event.context, Some(EventContext::Commitment { .. }))));
        }
        for event in w.events.iter().filter(|e| {
            e.country == w.player && matches!(e.context, Some(EventContext::Commitment { .. }))
        }) {
            let record = w
                .event_commitment(
                    &c,
                    Viewer::Government(w.player.clone()),
                    event.id.as_ref().unwrap(),
                )
                .unwrap()
                .unwrap();
            assert_eq!(record.project.policy, "income_tax");
        }
        let owner = w.project(&c, Viewer::Government(w.player.clone())).unwrap();
        assert!(
            owner
                .own_events
                .unwrap()
                .iter()
                .all(|e| e.country == w.player)
        );
        assert!(
            w.project(&c, Viewer::Observer)
                .unwrap()
                .own_events
                .is_none()
        );
    }
}

#[test]
fn a_promise_allows_enough_time_to_keep_it() {
    let c = Content::bundled().unwrap();
    for country in &c.countries {
        let mut w = World::new(&c, country.id.clone(), 17).unwrap();
        let blocked = w
            .preview(&c, &w.player, &"administration".into(), 1)
            .map(drop);
        with_support(&mut w, &c, blocked);
        w.issue(
            &c,
            Action::Enact {
                policy: "administration".into(),
                value: 1,
            },
        )
        .unwrap();
        let project = &w.player_country().projects[0];
        let p = w
            .preview_undertaking(&c, &w.player, "project-deadline", Some(project.id))
            .unwrap();
        assert!(
            p.expected_delivery.unwrap() <= p.deadline_day,
            "{} administration programme must fit the authored linked deadline",
            country.id.0
        );
    }
}

#[test]
fn two_promises_can_share_one_delivery() {
    let c = Content::bundled().unwrap();
    let id = CountryId("GBR".into());
    let mut w = World::new(&c, id, 17).unwrap();
    w.issue(
        &c,
        Action::DeclareUndertaking {
            template: "energy-pledge".into(),
            project: None,
        },
    )
    .unwrap();
    w.issue(
        &c,
        Action::Enact {
            policy: "energy".into(),
            value: 1,
        },
    )
    .unwrap();
    let source = w.player_country().projects[0].id;
    let due = w.player_country().projects[0].due_day;
    let initial = w.player_country().energy_capacity;
    w.issue(
        &c,
        Action::DeclareUndertaking {
            template: "project-deadline".into(),
            project: Some(source),
        },
    )
    .unwrap();
    assert_eq!(w.player_country().projects.len(), 1);
    let bytes = persistence::encode(&w, &c).unwrap();
    let mut loaded = persistence::decode(&bytes, &c).unwrap();
    w.advance(&c, sim_core::DaySpan::new((due).units()))
        .unwrap();
    loaded
        .advance(&c, sim_core::DaySpan::new((due).units()))
        .unwrap();
    assert_eq!(w, loaded);
    assert_eq!(w.player_country().energy_capacity, initial + 15);
    let state = w.player_country().undertakings.as_ref().unwrap();
    assert_eq!(state.credibility, 70);
    assert!(
        state
            .records
            .iter()
            .all(|r| r.status == UndertakingStatus::Fulfilled { evidence: source })
    );
    w.validate(&c).unwrap();
    persistence::replay(&w, &c).unwrap();
}

#[test]
fn every_country_has_regions_that_hold_all_its_people() {
    let c = Content::bundled().unwrap();
    let locals = c.subnational.as_ref().unwrap();
    let rules = c.territorial.as_ref().unwrap();
    assert_eq!(locals.charters.len(), 15);
    for country in &c.countries {
        let charter = locals.charter(&country.id).unwrap();
        assert_eq!(charter.regions.len(), 2);
        assert_eq!(
            charter
                .regions
                .iter()
                .map(|r| r.population_share_bps.units_i64())
                .sum::<i64>(),
            10000
        );
        assert_eq!(rules.ai_targets[&country.id], charter.form);
        assert_eq!(
            rules.apply_template(charter, &charter.form).unwrap(),
            charter.regions
        );
        assert!(
            charter
                .regions
                .iter()
                .all(|r| r.name.starts_with("Authored "))
        );
    }
}

#[test]
fn a_grant_to_a_region_survives_a_reload() {
    let c = Content::bundled().unwrap();
    let mut w = World::new(&c, CountryId("GBR".into()), 17).unwrap();
    let region = RegionId("region:GBR:regional".into());
    w.issue(
        &c,
        Action::RegionalOrder {
            region,
            kind: RegionalOrderKind::Grant {
                boost: 1,
                days: sim_core::DaySpan::new(30),
            },
        },
    )
    .unwrap();
    let bytes = persistence::encode(&w, &c).unwrap();
    let mut loaded = persistence::decode(&bytes, &c).unwrap();
    w.advance(&c, sim_core::DaySpan::new(14)).unwrap();
    loaded.advance(&c, sim_core::DaySpan::new(14)).unwrap();
    assert_eq!(w, loaded);
    assert_eq!(
        w.player_country().subnational.as_ref().unwrap().orders[0].status,
        RegionalOrderStatus::Implementing
    );
    persistence::replay(&w, &c).unwrap();
}

#[test]
fn an_early_poll_keeps_the_cabinet_and_its_programme() {
    let content = Content::bundled().unwrap();
    let mut world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
    world
        .issue(
            &content,
            Action::Appoint {
                office: OfficeId("portfolio:GBR:supply".into()),
                person: PersonId("generated:GBR:supply:professional".into()),
            },
        )
        .unwrap();
    world
        .advance(&content, sim_core::DaySpan::new(365))
        .unwrap();
    world
        .issue(
            &content,
            Action::Enact {
                policy: "energy".into(),
                value: 1,
            },
        )
        .unwrap();
    let due = world
        .player_country()
        .projects
        .iter()
        .find(|p| p.policy == "energy")
        .unwrap()
        .due_day;
    let government = world.player_country().government_number;
    world.issue(&content, Action::RequestElection).unwrap();
    world.advance(&content, sim_core::DaySpan::new(67)).unwrap();
    assert_eq!(world.player_country().government_number, government);
    assert_eq!(
        world
            .player_country()
            .electoral_authority
            .as_ref()
            .unwrap()
            .polls
            .len(),
        1
    );
    assert_eq!(
        world
            .policy_preparation_days(&content, &world.player, &"energy".into())
            .units(),
        4
    );
    assert_eq!(
        world
            .player_country()
            .projects
            .iter()
            .find(|p| p.policy == "energy")
            .unwrap()
            .due_day,
        due
    );
    assert_eq!(world.player_country().energy_capacity, 90);
    world
        .advance(
            &content,
            sim_core::DaySpan::new((due).units() - world.day.units()),
        )
        .unwrap();
    assert_eq!(world.player_country().energy_capacity, 105);
    persistence::replay(&world, &content).unwrap();
}

#[test]
fn opening_office_holders_are_people_with_records() {
    let pack = Content::bundled().unwrap();
    let identities = pack.identities.as_ref().unwrap();
    assert!(pack.at_bookmark("2000-01-02").is_err());
    let term = |office: &str| {
        identities
            .terms
            .iter()
            .find(|term| term.office.0 == office)
            .unwrap()
    };
    assert_eq!(
        term("GBR:governing-office").holder,
        term("GBR:labour:leadership").holder
    );
    assert_ne!(
        term("FRA:governing-office").holder,
        term("FRA:ps:leadership").holder
    );
    assert!(
        matches!(&term("DEU:greens:leadership").holder,OfficeHolder::Collective{name,members} if name=="Collective leadership"&&members.is_empty())
    );
    assert!(
        !identities
            .people
            .iter()
            .any(|person| person.name == "Collective leadership")
    );
    assert!(
        identities
            .terms
            .iter()
            .all(|term| term.validity.contains("2000-01-01".parse().unwrap())
                && !term.validity.contains("2000-01-02".parse().unwrap()))
    );
    for country in &pack.countries {
        let offices = pack.bookmark_offices(&country.id);
        let governing = offices
            .iter()
            .find(|office| Some(&office.id) == country.governing_office.as_ref())
            .unwrap();
        assert_eq!(governing.holder, country.executive);
    }
    // Definition order and renamed labels do not change reference identities.
    let mut renamed = pack.clone();
    let catalogue = renamed.identities.as_mut().unwrap();
    catalogue.people.reverse();
    catalogue.offices.reverse();
    catalogue.terms.reverse();
    let person = catalogue
        .people
        .iter_mut()
        .find(|person| person.id.0 == "GBR:labour:opening-person")
        .unwrap();
    person.name = "Revised display label".into();
    let renamed = Content::from_json(&serde_json::to_string(&renamed).unwrap()).unwrap();
    assert_eq!(
        renamed.country(&CountryId("GBR".into())).unwrap().executive,
        "Revised display label"
    );
    assert_eq!(
        renamed
            .identities
            .as_ref()
            .unwrap()
            .terms
            .iter()
            .find(|term| term.office.0 == "GBR:governing-office")
            .unwrap()
            .holder,
        term("GBR:governing-office").holder
    );
}

#[test]
fn a_reserve_explains_why_it_does_not_fill() {
    let mut content = Content::bundled().unwrap();
    for c in &mut content.countries {
        c.energy = Percent::new(40);
        c.food = Percent::new(40);
    }
    let mut world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
    world
        .issue(
            &content,
            Action::ProcureReserve {
                good: GoodKind::Energy,
                days: sim_core::NeedDays::new(1),
            },
        )
        .unwrap();
    world.advance(&content, sim_core::DaySpan::new(15)).unwrap();
    let before = world.clone();
    for good in [GoodKind::Energy, GoodKind::Food] {
        let s = world
            .reserve_supply(&content, &world.player, good)
            .unwrap()
            .unwrap();
        assert_eq!(s.day, world.day);
        assert!(s.civilian_supply < s.physical_need);
        assert!(s.explanation().contains("physical needs were not covered"));
        assert_eq!(
            s.spare_import_capacity,
            s.import_capacity - s.civilian_imports
        );
    }
    assert_eq!(
        world.player_country().reserves.as_ref().unwrap().orders[0].filled,
        0
    );
    assert_eq!(world, before);
    let mut wrong = content.clone();
    wrong.reserves.as_mut().unwrap().fee_bps = BasisPoints::new(2);
    assert!(
        world
            .reserve_supply(&wrong, &world.player, GoodKind::Food)
            .is_err()
    );
    let mut quota_content = Content::from_json(include_str!(
        "../../../data/synthetic-national-reserves-test.json"
    ))
    .unwrap();
    for c in &mut quota_content.countries {
        c.energy = Percent::new(75);
        c.food = Percent::new(65);
    }
    let seed = (0..100)
        .find(|seed| !stable_hash(format!("{seed}:AUR:0:supply-v2").as_bytes()).is_multiple_of(3))
        .unwrap();
    let mut quota_world = World::new(&quota_content, CountryId("AUR".into()), seed).unwrap();
    quota_world
        .advance(&quota_content, sim_core::DaySpan::new(1))
        .unwrap();
    for good in [GoodKind::Energy, GoodKind::Food] {
        let s = quota_world
            .reserve_supply(&quota_content, &quota_world.player, good)
            .unwrap()
            .unwrap();
        assert_eq!(s.civilian_supply, s.physical_need);
        assert_eq!(s.spare_import_capacity, 0);
        assert_eq!(s.civilian_imports, s.import_capacity);
        assert!(s.explanation().contains("full import capacity"));
    }
    let mut spare_content = quota_content.clone();
    for c in &mut spare_content.countries {
        c.energy = Percent::new(90);
        c.food = Percent::new(90);
    }
    let mut spare_world = World::new(&spare_content, CountryId("AUR".into()), seed).unwrap();
    spare_world
        .advance(&spare_content, sim_core::DaySpan::new(1))
        .unwrap();
    let s = spare_world
        .reserve_supply(&spare_content, &spare_world.player, GoodKind::Energy)
        .unwrap()
        .unwrap();
    assert!(s.spare_import_capacity > 0);
    assert!(
        s.explanation()
            .contains("Spare import capacity was available")
    );
    assert_eq!(world, persistence::replay(&world, &content).unwrap());
}

#[test]
fn a_country_without_the_technology_cannot_order_the_programme() {
    let content = Content::bundled().unwrap();
    for d in &content.countries {
        let current = World::new(&content, d.id.clone(), 17).unwrap();
        for policy in ["energy", "agriculture"] {
            assert!(
                current
                    .policy_technology_eligibility(&content, &current.player, &policy.into())
                    .unwrap()
                    .iter()
                    .all(TechnologyEligibility::available)
            );
        }
    }
    let mut restricted = content.clone();
    let country = restricted.countries[0].id.clone();
    restricted.technologies.as_mut().unwrap().definitions[0]
        .eligible_countries
        .retain(|id| id != &country);
    restricted.validate().unwrap();
    let mut world = World::new(&restricted, country, 17).unwrap();
    let hash = world.hash();
    assert!(
        world
            .preview(&restricted, &world.player, &"energy".into(), 1)
            .unwrap_err()
            .contains("not eligible")
    );
    assert!(
        world
            .policy_funding_plan(&restricted, &"energy".into(), 1)
            .is_err()
    );
    assert!(
        world
            .issue(
                &restricted,
                Action::Enact {
                    policy: "energy".into(),
                    value: 1
                }
            )
            .is_err()
    );
    assert_eq!(world.hash(), hash);
}
