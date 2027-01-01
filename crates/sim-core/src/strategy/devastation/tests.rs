use super::*;

fn world(code: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, CountryId(code.into()), 5).unwrap();
    (content, world)
}
fn first(w: &World, code: &str) -> String {
    let mut own = w.st().provinces_of(code);
    own.next().unwrap().0.to_string()
}
fn months(content: &Content, w: &mut World, n: u32) {
    for _ in 0..n {
        w.day = CampaignDay::new(w.day.units() + 30);
        w.devastation_monthly(content);
    }
    w.devastation_validate().unwrap();
}
fn income(w: &World, code: &str) -> i32 {
    let n = w.nation(&CountryId(code.into()));
    (n.modifiers.iter())
        .filter(|m| m.source == "Devastated provinces")
        .map(|m| m.amount)
        .sum()
}
fn rebuild(w: &mut World, content: &Content, code: &str, province: &str) -> Result<Quote, String> {
    let order = ProvinceOrder::Rebuild {
        province: province.into(),
        on: true,
    };
    let id = CountryId(code.into());
    let quote = w.province_terms(content, &id, &order)?;
    w.province_apply(content, &id, &order, &quote)?;
    Ok(quote)
}
/// Rich and poor, large and small, one province or twenty: the same rules.
const VARIED: [&str; 6] = ["DEU", "IND", "CUB", "USA", "PRK", "ZAF"];

#[test]
fn damage_costs_output_and_tax_and_heals_faster_when_paid_for() {
    for code in VARIED {
        let (content, mut w) = world(code);
        let place = first(&w, code);
        assert_eq!(w.devastation(&place), 0, "{code}");
        w.devastate(&content, &place, 400, Ruin::Disaster);
        assert_eq!(w.devastation_idle(&place), 160, "{code}");
        w.devastation_accounts(&content);
        assert!(income(&w, code) < 0, "{code}");
        let mut alone = w.clone();
        months(&content, &mut alone, 12);
        let me = CountryId(code.into());
        let cash = w.countries[&me].available_cash();
        rebuild(&mut w, &content, code, &place).unwrap();
        assert_eq!(
            w.countries[&me].available_cash(),
            cash,
            "{code}: paid ahead"
        );
        w.devastation_monthly(&content);
        let price = w.rebuild_price(&content, &place, &me);
        assert_eq!(
            w.countries[&me].available_cash().0,
            cash.0 - price,
            "{code}"
        );
        // Whether the Treasury lasts a year is another matter.
        let left = w.devastation(&place);
        w.devastation_monthly(&content);
        assert!(left - w.devastation(&place) >= REBUILD, "{code}");
        assert!(
            (300..400).contains(&alone.devastation(&place)),
            "{code}: {}",
            alone.devastation(&place)
        );
    }
}
/// Help after a disaster speeds up the healing, and a place left alone heals slower than one
/// that no disaster struck.
#[test]
fn what_the_government_did_decides_how_fast_a_place_heals() {
    for code in VARIED {
        let (_, mut w) = world(code);
        let place = first(&w, code);
        let mut pace = |care: i32| {
            let wound = w.st_mut().shocks.wounds.entry(place.clone()).or_default();
            wound.care = care;
            w.devastation_repair(&place)
        };
        let (nothing, untouched, helped) = (pace(-15), pace(0), pace(45));
        assert!(nothing < untouched && untouched < helped, "{code}");
        assert!(nothing > 0, "{code}");
    }
}
#[test]
fn it_goes_away_and_leaves_no_trace() {
    let (content, mut w) = world("JPN");
    let place = first(&w, "JPN");
    w.devastate(&content, &place, 50, Ruin::Disaster);
    let ahead = w.devastation_months(&place, false);
    months(&content, &mut w, ahead as u32 - 1);
    assert!(w.devastation(&place) > 0);
    months(&content, &mut w, 1);
    assert!(!w.st().devastation.contains_key(&place));
    assert_eq!(income(&w, "JPN"), 0);
    // Saves without damage are written as before this system existed.
    w.st_mut().devastation.clear();
    let text = serde_json::to_string(w.st()).unwrap();
    assert!(!text.contains("\"devastation\""));
}
#[test]
fn occupation_and_rebels_destroy_to_a_limit_and_nobody_rebuilds_meanwhile() {
    for (code, enemy) in [("DEU", "FRA"), ("KOR", "PRK"), ("IND", "PAK")] {
        let (content, mut w) = world(code);
        let place = first(&w, code);
        let since = w.day;
        w.th_mut().ground.insert(
            place.clone(),
            HeldGround {
                by: CountryId(enemy.into()),
                war: 0,
                since,
                resistance: 30,
            },
        );
        w.devastate(&content, &place, 100, Ruin::Disaster);
        months(&content, &mut w, 60);
        assert_eq!(w.devastation(&place), OCCUPATION.1, "{code}");
        let why = rebuild(&mut w, &content, code, &place).unwrap_err();
        assert!(why.contains("occupation"), "{why}");
        // The occupier cannot order it either.
        assert!(rebuild(&mut w, &content, enemy, &place).is_err());
        w.th_mut().ground.clear();
        // Peace comes and the damage stays.
        months(&content, &mut w, 12);
        assert!(w.devastation(&place) > 200, "{code}");
        rebuild(&mut w, &content, code, &place).unwrap();
    }
}
#[test]
fn a_nuclear_strike_wrecks_every_province_of_its_target() {
    let (content, mut w) = world("BRA");
    let target = CountryId("FRA".into());
    w.nuclear_blow(&content, &target, 60);
    for (p, _) in w.st().provinces_of("FRA") {
        assert_eq!(w.devastation(p), 480, "{p}");
        assert_eq!(w.st().devastation[p].parts[&Ruin::Nuclear], 480);
    }
    assert!(
        w.st()
            .provinces_of("BRA")
            .all(|(p, _)| w.devastation(p) == 0)
    );
    w.nuclear_blow(&content, &target, 100);
    assert!(
        w.st()
            .provinces_of("FRA")
            .all(|(p, _)| w.devastation(p) == 1000)
    );
    w.devastation_validate().unwrap();
}
#[test]
fn whoever_loses_a_province_stops_paying_for_it() {
    let (content, mut w) = world("UKR");
    let place = first(&w, "UKR");
    w.devastate(&content, &place, 300, Ruin::Battle);
    rebuild(&mut w, &content, "UKR", &place).unwrap();
    let map = &mut w.st_mut().provinces.provinces;
    map.get_mut(&place).unwrap().holder = "POL".into();
    // The new owner may begin at once.
    rebuild(&mut w.clone(), &content, "POL", &place).unwrap();
    let cash = w.countries[&CountryId("UKR".into())].available_cash();
    months(&content, &mut w, 1);
    assert_eq!(w.countries[&CountryId("UKR".into())].available_cash(), cash);
    assert_eq!(w.st().devastation[&place].payer, None);
}
#[test]
fn healing_takes_from_every_cause_and_adds_up() {
    let mut d = Devastation {
        parts: BTreeMap::from([(Ruin::Battle, 300), (Ruin::Disaster, 7), (Ruin::Nuclear, 1)]),
        payer: None,
    };
    let mut before = d.level();
    while before > 0 {
        d.heal(13);
        assert_eq!(d.level(), (before - 13).max(0));
        before = d.level();
    }
    assert!(d.parts.is_empty());
}
#[test]
fn fewer_children_are_born_in_ruins_and_people_live_worse() {
    let (content, mut w) = world("EGY");
    let place = first(&w, "EGY");
    let run = |w: &World| {
        let mut w = w.clone();
        let mut pop = std::mem::take(&mut w.st_mut().population);
        w.population_month(&content, &mut pop);
        pop.provinces[&place].month.births
    };
    let usual = run(&w);
    let before = w
        .hardships(&w.st().population)
        .get(&place)
        .copied()
        .unwrap_or(0);
    w.devastate(&content, &place, 1000, Ruin::Battle);
    let ruined = run(&w);
    assert!(ruined * 10 < usual * 8 && ruined > 0, "{usual} {ruined}");
    let after = w.hardships(&w.st().population)[&place];
    assert!(after > before);
}
#[test]
fn computer_governments_rebuild_when_they_can_afford_it() {
    let (content, mut w) = world("BRA");
    let mut begun = 0;
    for code in ["DEU", "JPN", "CHN", "FRA", "CAN"] {
        let (id, place) = (CountryId(code.into()), first(&w, code));
        w.devastate(&content, &place, 500, Ruin::Disaster);
        w.rebuild_ai(&content, &id);
        begun += u32::from(w.st().devastation[&place].payer == Some(id));
    }
    assert!(begun >= 3, "{begun}");
}
