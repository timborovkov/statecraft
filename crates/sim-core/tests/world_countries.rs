//! The countries built from the tables: complete, full nations with a face among the
//! smaller states, and an unattended world that stays valid and calm.
use sim_core::*;
use std::collections::BTreeSet;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn content() -> Content {
    Content::grand_strategy_world().unwrap()
}

#[test]
fn every_country_of_the_tables_is_complete() {
    let content = content();
    assert_eq!(
        content.countries.len(),
        15 + added_powers().count() + world_powers().count()
    );
    assert_eq!(world_powers().count(), 151);
    let gaps: Vec<String> = (content.countries.iter())
        .flat_map(|c| roster_gaps(&content, &c.id.0))
        .collect();
    assert!(
        gaps.is_empty(),
        "incomplete countries:\n{}",
        gaps.join("\n")
    );
    // Only true small states are a single province.
    let single: Vec<_> = world_powers()
        .filter(|c| {
            province_profiles()
                .iter()
                .filter(|p| p.country == id(c))
                .count()
                == 1
        })
        .collect();
    assert!(single.len() <= 7, "{single:?}");
    for code in ["SRB", "HRV", "BIH", "SVK", "SVN", "MKD"] {
        let own = province_profiles().iter().filter(|p| p.country == id(code));
        assert!(
            own.count() >= 2,
            "{code} could not break up or be joined in parts"
        );
    }
}

#[test]
fn a_table_country_is_a_nation_and_keeps_its_face() {
    let content = content();
    let w = World::new(&content, id("FRA"), 11).unwrap();
    w.validate(&content).unwrap();
    let s = w.strategy.as_ref().unwrap();
    for code in world_powers() {
        assert!(w.is_dual(code), "{code}");
        assert!(
            !s.provinces.provinces.contains_key(code),
            "{code} is there twice"
        );
        for o in &s.statecraft.orgs.list {
            let times = o.members.iter().filter(|m| m.code == code).count();
            assert!(times <= 1, "{code} is twice in {}", o.key);
        }
    }
    for code in added_powers() {
        assert!(
            !w.is_dual(code),
            "{code} is written by hand and has no second entry"
        );
    }
    // Votes in the council are not counted twice.
    let voters: BTreeSet<_> = w
        .council_voters(&content)
        .into_iter()
        .map(|v| v.0)
        .collect();
    assert!(!voters.contains("SWE") && voters.contains("FRA"));
    let sweden = World::new(&content, id("SWE"), 11).unwrap();
    assert!(sweden.council_voters(&content).iter().any(|v| v.0 == "SWE"));
}

#[test]
fn an_order_about_a_full_nation_meets_its_government() {
    let content = content();
    let w = World::new(&content, id("SWE"), 11).unwrap();
    let me = w.player.clone();
    let refused = |action: StrategyAction| w.strategy_terms(&content, &me, &action).unwrap_err();
    assert!(
        refused(StrategyAction::Develop {
            target: "SWE".into()
        })
        .contains("your own")
    );
    assert!(
        refused(StrategyAction::Intervene {
            target: "SWE".into()
        })
        .contains("your own")
    );
    let rules = content.strategy.as_ref().unwrap();
    assert!(within_reach(rules, &me, "NOR") && !within_reach(rules, &me, "AGO"));
    // Influence abroad is still open to everybody.
    let deal = StrategyAction::Develop {
        target: "EST".into(),
    };
    assert!(w.strategy_terms(&content, &me, &deal).is_ok());
}

#[test]
fn no_country_is_held_together_and_none_is_marked_as_occupied() {
    let content = content();
    let restive = |p: &str| {
        let all = province_profiles();
        all.iter()
            .find(|x| x.id == p)
            .unwrap_or_else(|| panic!("{p}"))
            .restive
    };
    assert!(restive("SRB.montenegro") > restive("SRB.belgrade"));
    assert!(restive("SRB.pristina_and_eastern_kosovo") > restive("SRB.belgrade"));
    let w = World::new(&content, id("SRB"), 11).unwrap();
    assert!(w.strategy.as_ref().unwrap().theatre.holdings.is_empty());
}

#[test]
fn table_countries_can_be_played_saved_and_replayed() {
    let content = content();
    // One of each situation and system of rule, from the largest to the smallest.
    for code in ["SRB", "SOM", "NOR", "TON"] {
        let mut w = World::new(&content, id(code), 77).unwrap();
        w.advance(&content, DaySpan::new(45)).unwrap();
        let mut back: World = serde_json::from_str(&serde_json::to_string(&w).unwrap()).unwrap();
        back.validate(&content).unwrap();
        w.advance(&content, DaySpan::new(30)).unwrap();
        back.advance(&content, DaySpan::new(30)).unwrap();
        w.validate(&content).unwrap();
        assert_eq!(w, back, "{code} does not replay");
    }
}

#[test]
fn governments_elected_in_1999_take_office_on_their_day() {
    let content = content();
    let mut w = World::new(&content, id("URY"), 5).unwrap();
    let head = |w: &World, code: &str| w.countries[&id(code)].executive.clone();
    assert!(head(&w, "GTM").contains("Arzú"));
    w.advance(&content, DaySpan::new(12)).unwrap();
    assert!(head(&w, "GTM").contains("Arzú"));
    w.advance(&content, DaySpan::new(1)).unwrap();
    assert!(head(&w, "GTM").contains("Alfonso Portillo"));
    assert!(w.countries[&id("GTM")].ruling_party.0.starts_with("GTM:"));
    w.validate(&content).unwrap();
    w.advance(&content, DaySpan::new(47)).unwrap();
    assert!(head(&w, "URY").contains("Jorge Batlle"));
    w.advance(&content, DaySpan::new(30)).unwrap();
    w.validate(&content).unwrap();
}

#[test]
fn a_campaign_with_all_countries_finds_its_pack_again() {
    let content = content();
    let found = Content::bundled_for_hash(content.hash()).unwrap();
    assert_eq!(found.countries.len(), content.countries.len());
}

#[test]
fn the_world_lives_through_two_unattended_years() {
    let content = content();
    let mut w = World::new(&content, id("NZL"), 2000).unwrap();
    // The money that comes home, and how many send it and how well they live.
    let sent = |w: &World| -> std::collections::BTreeMap<String, [i64; 2]> {
        let s = w.strategy.as_ref().unwrap();
        let senders = |code: &String| s.population.countries.get(code).map_or(0, |b| b.sent);
        (s.economy.lands.iter())
            .map(|(code, l)| (code.clone(), [l.sent_home, senders(code)]))
            .collect()
    };
    let mut before = std::collections::BTreeMap::new();
    let mut tension = vec![];
    for quarter in 1..=8 {
        w.advance(&content, DaySpan::new(91)).unwrap();
        w.validate(&content).unwrap();
        if quarter > 4 {
            tension.push(w.strategy.as_ref().unwrap().tension);
        }
        if quarter == 1 {
            before = sent(&w);
        }
        if quarter == 4 {
            crate::played_world::governments_govern(&content, &w);
            crate::played_world::a_saved_campaign_goes_on(&content, &w);
        }
    }
    crate::played_world::governments_govern(&content, &w);
    // What people abroad send home follows how many they are and how well they live. In two years
    // the refugees of a great war can triple it in a poor country, as those of the wars around
    // Congo do, but not in the world. Where it more than doubles, the senders account for it, and
    // nowhere does it explode because the opening tables name no community abroad.
    for (code, [now, senders]) in sent(&w) {
        let [then, fewer] = before[&code];
        // A country that got next to nothing gets a multiple of it when a few thousand flee.
        let output = w.strategy.as_ref().unwrap().economy.lands[&code].flows.gdp;
        assert!(
            now <= then * 4 || now * 200 < output,
            "{code}: {then} sent home, now {now} of {output}"
        );
        // Money lags behind when many flee at once. Nobody sends much more than the 700 dollars a year
        // of an ordinary migrant, whose living standard is 60 points.
        let a_head = now * ECO_WEEKS * 60 / senders.max(1);
        assert!(
            now <= then * 2 || now * fewer / then <= senders * 11 / 10 || a_head <= 875,
            "{code}: {then} sent home by {fewer}, now {now} by {senders}"
        );
    }
    let all = |sent: &std::collections::BTreeMap<String, [i64; 2]>| {
        sent.values().map(|s| s[0]).sum::<i64>()
    };
    let (then, now) = (all(&before), all(&sent(&w)));
    assert!(now <= then * 5 / 4, "{then} sent home, now {now}");
    let s = w.strategy.as_ref().unwrap();
    assert!(s.wars.len() <= 6, "{} wars at once", s.wars.len());
    // One shock, such as a war that ends in a nuclear standoff, may frighten the world for some
    // weeks. It must not live on edge all year.
    let usual = tension.iter().sum::<i32>() / tension.len() as i32;
    assert!((5..=75).contains(&usual), "tension {tension:?}");
    let (mut quiet, mut desperate, mut broke) = (vec![], vec![], vec![]);
    for code in world_powers() {
        let c = &w.countries[&id(code)];
        assert!(c.approval <= 92, "{code}: approval {}", c.approval);
        if c.approval < 25 {
            desperate.push(code);
        }
        if !s.finance.nations[&id(code)].defaults.is_empty() {
            broke.push(code);
        }
        if code != "NZL" && s.nations[&id(code)].completed.is_empty() {
            quiet.push(code);
        }
        // The face follows the country.
        let apart = (s.minors[code].stability - w.nation_steadiness(&id(code))).abs();
        assert!(apart <= 40, "{code}: face {apart} points away");
    }
    assert!(quiet.len() < 30, "no plan followed in {quiet:?}");
    assert!(desperate.len() <= 8, "despair in {desperate:?}");
    assert!(broke.len() <= 20, "defaults in {broke:?}");
}

#[test]
fn every_province_of_every_country_has_its_people_its_towns_and_its_power() {
    let content = content();
    let w = World::new(&content, id("SWE"), 11).unwrap();
    w.validate(&content).unwrap();
    let s = w.strategy.as_ref().unwrap();
    assert_eq!(s.population.provinces.len(), s.provinces.provinces.len());
    for (place, p) in &s.population.provinces {
        assert!(p.count() > 0, "{place} is empty");
        assert!(city_group(place).is_some(), "{place} has no town");
    }
    for (nation, c) in &w.countries {
        let code = &nation.0;
        // One owner for the number: the ledger, the provinces and the published figure agree.
        let people = w.population_of(code).people;
        assert_eq!(people, c.population.0 as i64, "{code}");
        let grid = &s.routes.grids[nation];
        assert!(grid.built.iter().all(|p| *p >= 0), "{code}: {grid:?}");
        assert!(grid.demand > 0, "{code}");
    }
    for code in world_powers() {
        let people = w.population_of(code).people;
        assert_eq!(people, land_facts(code).unwrap().people, "{code}");
    }
}

#[test]
fn peoples_live_where_they_lived_in_2000() {
    let content = content();
    let w = World::new(&content, id("SWE"), 11).unwrap();
    let share = |province: &str, people: &str| {
        let p = &w.strategy.as_ref().unwrap().population.provinces[province];
        let of = PeopleId::find(people).unwrap();
        let theirs = p.communities.iter().filter(|c| c.people == of);
        theirs.map(|c| c.count()).sum::<i64>() * 100 / p.count()
    };
    for (province, people, least) in [
        ("SRB.western_kosovo", "albanian", 75),
        ("SRB.montenegro", "montenegrin", 50),
        ("BIH.eastern_republika_srpska", "serb", 85),
        ("ROU.the_szekely_land", "hungarian", 70),
        ("MDA.gagauzia", "gagauz", 65),
        ("LKA.the_east", "sri_lankan_tamil", 35),
        ("DNK.greenland", "inuit", 60),
        ("AGO.cabinda", "kongo", 80),
        ("CYP.the_north", "turkish_cypriot", 60),
    ] {
        let found = share(province, people);
        assert!(found >= least, "{province}: {found}% {people}");
    }
    assert!(share("SRB.belgrade", "albanian") < 10);
}

#[test]
fn stand_ins_for_real_figures_are_known_as_such() {
    // Even the smallest economies stand as they were published; Iraq published no debt.
    let content = content();
    let of = |code: &str| content.country(&id(code)).unwrap();
    assert!(!output_is_estimated(of("TON")) && !output_is_estimated(of("SWE")));
    let owed = |code: &str| !debt_is_estimated(&content, &id(code));
    assert!(!owed("IRQ") && owed("MLI") && owed("GBR"));
    // An older save opened with a larger economy than the published one.
    let mut raised = of("TON").clone();
    raised.gdp = AnnualGdp::new(1_000).unwrap();
    assert!(output_is_estimated(&raised));
    let gdp = |code: &str| of(code).gdp.units();
    assert_eq!(
        (gdp("STP"), gdp("TON"), gdp("SWE") > 200_000),
        (76, 205, true)
    );
}

/// Sao Tome lived on 76 million dollars a year. A state that small still taxes, pays its
/// way and stays valid from the first day.
#[test]
fn the_smallest_economies_run_a_state_of_their_real_size() {
    let content = content();
    let mut sizes: Vec<_> = (content.countries.iter())
        .map(|c| (c.gdp.units(), c.id.clone()))
        .collect();
    sizes.sort();
    let mut w = World::new(&content, sizes[0].1.clone(), 5).unwrap();
    w.validate(&content).unwrap();
    w.advance(&content, DaySpan::new(360)).unwrap();
    w.validate(&content).unwrap();
    let eco = &w.strategy.as_ref().unwrap().economy;
    for (size, small) in &sizes[..12] {
        let c = &w.countries[small];
        let output = eco.lands[&small.0].flows.gdp * ECO_WEEKS / ECO_MILLION;
        assert!(
            (size / 2..=size * 2).contains(&output),
            "{}: {output} after a year from {size}",
            small.0
        );
        assert!(c.debt.0 >= 0 && c.approval > 0, "{}", small.0);
        assert!(!w.in_default(small), "{} is in default", small.0);
    }
}

/// The published debts stand in full, most of what poor countries owe at the low rates of
/// states and development banks, and nobody goes under in the first months because of them.
#[test]
fn published_debts_open_in_full_and_can_be_borne() {
    let content = content();
    let mut w = World::new(&content, id("NZL"), 9).unwrap();
    let share = |w: &World, code: &str| (w.debt_share(&content, &id(code)) + 50) / 100;
    for code in world_powers() {
        let published = credit_opening(&id(code)).debt;
        assert!((share(&w, code) - published).abs() <= 2, "{code}");
    }
    // Deep in debt at low rates, and deep in debt at the market's.
    for (code, least, most) in [("MRT", 50, 100), ("STP", 500, 400), ("BEL", 110, 800)] {
        let size = content.country(&id(code)).unwrap().gdp.units();
        let interest = w.yearly_interest(&id(code)) * 10_000 / size;
        assert!(share(&w, code) >= least, "{code}: {}", share(&w, code));
        assert!(interest <= most, "{code}: {interest} of ten thousand");
    }
    // Lenders do not count a loan that costs almost nothing at its face.
    assert!(w.debt_burden(&content, &id("STP")) < w.debt_share(&content, &id("STP")) * 3 / 4);
    assert_eq!(
        w.debt_burden(&content, &id("BEL")),
        w.debt_share(&content, &id("BEL"))
    );
    w.advance(&content, DaySpan::new(180)).unwrap();
    let broke: Vec<&str> = world_powers().filter(|c| w.in_default(&id(c))).collect();
    assert!(broke.is_empty(), "in default after half a year: {broke:?}");
}

#[test]
fn every_country_opens_under_its_own_system_of_rule() {
    let content = content();
    let w = World::new(&content, id("SWE"), 11).unwrap();
    let law = |code: &str| w.basic_law(&id(code)).unwrap_or_else(|| panic!("{code}"));
    for c in &content.countries {
        let b = law(&c.id.0);
        assert!((0..=100).contains(&b.freedom()), "{:?}", c.id);
        assert_eq!(b.crown.is_some(), b.crowned(), "{:?}", c.id);
        let ruling = b.has(Provision::RulingCrown);
        assert_eq!(ruling, c.regime == Regime::AbsoluteMonarchy, "{:?}", c.id);
        let party = b.has(Provision::PartyState);
        assert_eq!(party, c.regime == Regime::SingleParty, "{:?}", c.id);
        let army = b.has(Provision::ArmyState);
        assert_eq!(army, c.regime == Regime::Military, "{:?}", c.id);
    }
    // A parliament under a monarch, or a monarch who rules: each with a family of its own.
    for code in "AUS BEL BHS BLZ DNK ESP JAM KHM LSO LUX MYS NLD NOR NPL NZL PNG SLB SWE THA"
        .split_whitespace()
    {
        assert!(law(code).has(Provision::ConstitutionalCrown), "{code}");
    }
    for code in "ARE BHR BRN BTN JOR KWT MAR OMN QAT SWZ TON".split_whitespace() {
        assert!(law(code).has(Provision::RulingCrown), "{code}");
    }
    for c in &content.countries {
        if let Some(crown) = &law(&c.id.0).crown {
            assert_ne!(crown.house, "Reigning house", "{:?}", c.id);
        }
    }
    for code in ["ISL", "SRB", "WSM"] {
        assert!(law(code).has(Provision::Republic), "{code}");
    }
    assert!(law("VNM").has(Provision::PartyState) && law("SDN").has(Provision::ArmyState));
    // Culture and capacity are the country's own, not the average of its system.
    let elections = |code: &str| law(code).culture.value(CultureAxis::ALL[0]);
    assert!(elections("SWE") > elections("HTI"));
    assert!(law("NOR").capacity.reach > law("LBR").capacity.reach);
    assert!(law("BLZ").capacity.courts != 500 && law("BRN").capacity.reach != 400);
}
/// The articles that are plain facts, on 1 January 2000.
#[test]
fn small_countries_open_with_the_articles_of_their_own_constitutions() {
    use Provision as P;
    let content = content();
    let s = World::new(&content, id("CHE"), 7).unwrap();
    let has = |codes: &str, value: P| {
        for code in codes.split(' ') {
            assert!(s.basic_law(&id(code)).unwrap().has(value), "{code}");
        }
    };
    has("SWE KHM AGO URY", P::DeathAbolished);
    has("ISR LVA BOL GRC", P::DeathWartime);
    has("JAM ZWE KAZ TGO", P::DeathRetained);
    has("AUT BEL BIH CHE ARE", P::FederalState);
    has("DNK PRT TTO", P::DevolvedState);
    has("CHE NLD URY LBR", P::EqualHouses);
    has("IRL JAM CZE", P::WeakUpper);
    has("SWE PRT ZWE BWA", P::OneHouse);
    has("NOR MLT KHM JOR", P::EstablishedChurch);
    has("SWE IRL SEN", P::Secular);
    has("CHL ZWE", P::TermSix);
    has("NZL", P::TermThree);
    has("SEN BFA", P::TermSeven);
    has("GTM TJK", P::OneTerm);
    has("AUT IRL", P::PopularVote);
    // A second chamber exists where the text has one, with the power it gives.
    let upper = |code: &str| {
        let c = &s.politics_of(&id(code)).unwrap().chambers;
        c.iter()
            .find(|c| c.kind == ChamberKind::Upper)
            .map(|c| c.power)
    };
    assert_eq!(upper("CHE"), Some(ChamberPower::Equal));
    assert_eq!(upper("KGZ"), Some(ChamberPower::Equal));
    assert_eq!(upper("CZE"), Some(ChamberPower::Delay));
    assert_eq!(upper("BWA"), Some(ChamberPower::Advisory));
    assert_eq!(upper("SWE"), None);
}
