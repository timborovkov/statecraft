use sim_core::*;

fn gap_content() -> (Content, CountryId, i32) {
    let mut content = Content::from_json(include_str!(
        "../../../data/synthetic-national-fiscal-ai-test.json"
    ))
    .unwrap();
    for d in &mut content.countries {
        d.energy = Percent::new(120);
        d.food = Percent::new(120);
    }
    content.constitutions.as_mut().unwrap().ai_targets.clear();
    content.territorial.as_mut().unwrap().ai_targets.clear();
    let foreign = CountryId("BOR".into());
    let rate = (10..=45)
        .find(|rate| {
            content
                .countries
                .iter_mut()
                .find(|d| d.id == foreign)
                .unwrap()
                .tax = Percent::try_from(*rate).unwrap();
            let probe = World::new(&content, foreign.clone(), 17).unwrap();
            let forecast = probe.player_country().forecast(
                content.country(&foreign).unwrap(),
                content.income_taxes.as_ref(),
            );
            forecast.daily_revenue.0 > forecast.daily_spending.0 + forecast.daily_interest.0
                && probe
                    .funding_outlook(&content, 0, None)
                    .unwrap()
                    .daily_balance
                    .0
                    < 0
        })
        .expect("authored national gap beneath a consolidated surplus");
    (content, foreign, rate)
}

#[test]
fn fiscal_ai_responds_to_national_obligations_without_spending_local_cash_or_duplicating_programmes()
 {
    let (content, foreign, rate) = gap_content();
    let mut world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
    let targets = FiscalTargets {
        income_tax: (rate + 2).min(45),
        services: 8,
        welfare: 3,
    };
    world
        .preview_budget(&content, &foreign, 2000, &targets)
        .unwrap();
    world.advance(&content, sim_core::DaySpan::new(30)).unwrap();
    let country = &world.countries[&foreign];
    let bills = &country.fiscal_plans.as_ref().unwrap().bills;
    assert_eq!(
        bills.len(),
        1,
        "a consolidated surplus must not hide a national funding gap"
    );
    assert_eq!(bills[0].status, BudgetBillStatus::Pending);
    assert_eq!(bills[0].targets, targets);
    assert_eq!(
        country.tax, rate,
        "submission must not operate the new rate instantly"
    );
    assert_eq!(
        country.fiscal_plans.as_ref().unwrap().reserved_cash(),
        bills[0].implementation_cost
    );
    assert!(
        country.committed_cash.0 >= bills[0].implementation_cost.0,
        "other concurrent programmes keep their own reservations"
    );
    assert!(world.journal.iter().any(|e| e.ai
        && e.command.issuer == foreign
        && matches!(e.command.action, Action::ProposeBudget { .. })));
    world.advance(&content, sim_core::DaySpan::new(30)).unwrap();
    let country = &world.countries[&foreign];
    assert_eq!(
        country.fiscal_plans.as_ref().unwrap().bills.len(),
        1,
        "funded fiscal programmes must prevent duplicate packages"
    );
    assert_eq!(
        country.fiscal_plans.as_ref().unwrap().bills[0].status,
        BudgetBillStatus::Enacted
    );
    assert_eq!(
        country.tax, rate,
        "funding still precedes the ordinary delivery date"
    );
    assert_eq!(persistence::snapshot_schema(&world), 15);
    let bytes = persistence::encode(&world, &content).unwrap();
    assert_eq!(persistence::decode(&bytes, &content).unwrap(), world);
    let mut old_envelope: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    old_envelope["schema"] = 14.into();
    assert!(
        persistence::decode(&serde_json::to_vec(&old_envelope).unwrap(), &content)
            .unwrap_err()
            .contains("15")
    );
    world.validate(&content).unwrap();
    assert_eq!(persistence::replay(&world, &content).unwrap(), world);
}

#[test]
fn national_fiscal_ai_cannot_bypass_legal_backing_or_implementation_cash() {
    for block_backing in [true, false] {
        let (mut content, foreign, rate) = gap_content();
        if !block_backing {
            for policy in &mut content.policies {
                if matches!(policy.id.as_str(), "income_tax" | "services" | "welfare") {
                    policy.cost_bps = BasisPoints::new(1000);
                }
            }
            content.validate().unwrap();
        }
        let mut world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
        if block_backing {
            for field in [
                DeveloperField::LegislativeSupport,
                DeveloperField::EliteSupport,
                DeveloperField::CouncilSupport,
            ] {
                world
                    .issue_developer(&content, foreign.clone(), DeveloperEdit { field, value: 0 })
                    .unwrap();
            }
        }
        let targets = FiscalTargets {
            income_tax: (rate + 2).min(45),
            services: 8,
            welfare: 3,
        };
        assert!(
            world
                .preview_budget(&content, &foreign, 2000, &targets)
                .is_err()
        );
        world.advance(&content, sim_core::DaySpan::new(30)).unwrap();
        assert!(
            world.countries[&foreign]
                .fiscal_plans
                .as_ref()
                .unwrap()
                .bills
                .is_empty()
        );
        assert!(!world.journal.iter().any(|e| e.ai
            && e.command.issuer == foreign
            && matches!(e.command.action, Action::ProposeBudget { .. })));
        world.validate(&content).unwrap();
        assert_eq!(persistence::replay(&world, &content).unwrap(), world);
    }
}
