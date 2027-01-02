//! The first day against published figures of 2000, and who owns what.
use sim_core::*;
use std::sync::OnceLock;

fn opening() -> &'static EcoState {
    static STATE: OnceLock<EcoState> = OnceLock::new();
    STATE.get_or_init(|| EcoState::opening(&eco_world_seeds()))
}
fn staff_of(land: &str, kind: &str) -> i64 {
    let at = eco_table().kind(kind).unwrap();
    let places = opening().places_of(land);
    places.filter_map(|p| p.building(at)).map(|b| b.staff).sum()
}

#[test]
fn the_first_week_makes_what_the_powers_made_in_2000() {
    let mut e = opening().clone();
    e.run_week();
    let mut far = vec![];
    for (code, l) in &e.lands {
        let published = eco_record(code).and_then(|r| r.macros.get("gdp").copied());
        let Some(published) = published else { continue };
        let made = l.flows.real * ECO_WEEKS / 1_000_000;
        let percent = made * 100 / published;
        if !(80..=125).contains(&percent) {
            far.push((code.clone(), percent));
        }
        // The large economies are held closer. Ukraine's published output of steel and coal is
        // more than its published GDP has room for.
        if published > 200_000 {
            assert!((90..=110).contains(&percent), "{code} {percent}%");
        }
    }
    assert!(far.len() <= 14, "{far:?}");
}

#[test]
fn crops_and_ores_stand_only_where_they_were_grown_and_dug() {
    for land in ["POL", "DEU", "GBR", "FIN", "RUS"] {
        assert_eq!(staff_of(land, "coffee_estate"), 0, "{land}");
        assert_eq!(staff_of(land, "rubber_estate"), 0, "{land}");
    }
    assert!(staff_of("BRA", "coffee_estate") > 10_000);
    assert!(staff_of("THA", "rubber_estate") > 10_000);
    assert_eq!(staff_of("JPN", "bauxite_mine"), 0);
    assert!(staff_of("AUS", "bauxite_mine") > 0);
    // Nor can they be ordered there.
    let coffee = eco_table().kind("coffee_estate").unwrap();
    let room = |land: &str| -> i64 {
        let places = opening().places_of(land);
        let k = &eco_table().kinds[coffee];
        places.map(|p| p.room_for(k, &[]).min(1)).sum()
    };
    assert_eq!(room("POL"), 0);
    assert!(room("BRA") > 0);
}

#[test]
fn refineries_earn_their_keep_and_stand_where_crude_oil_is_kept() {
    let t = eco_table();
    let refinery = t.kind("refinery").unwrap();
    let good = |id: &str| t.goods.iter().position(|g| g.id == id).unwrap();
    let (oil, fuel) = (good("oil"), good("fuel"));
    let mut e = opening().clone();
    e.look_ahead();
    let (mut sales, mut at_a_loss, mut losers) = (0, 0, vec![]);
    for p in &e.places {
        if let Some(b) = p.building(refinery) {
            sales += b.sales;
            if b.profit < 0 && b.sales > 100_000 {
                at_a_loss += b.sales;
                losers.push(p.id.clone());
            }
        }
    }
    assert!(at_a_loss * 1000 < sales, "{losers:?}");
    // The list of refinery output leaves some countries out; their imports of crude show them.
    let seeds = eco_level_seeds(&eco_world_seeds());
    let mut unlisted = 0;
    for s in &seeds {
        let near = |side: usize| s.near[side].get(oil).copied().unwrap_or(0);
        let dug = s.output.get(&oil).copied().unwrap_or(0);
        let kept = dug + (s.imports[oil] - near(1)) - (s.exports[oil] - near(0));
        if s.output.contains_key(&fuel) {
            continue;
        }
        let staff = staff_of(&s.code, "refinery");
        // Some have no trade figures, or sell more fuel than they buy; it must come from somewhere.
        let burnt = s.imports[fuel] - s.exports[fuel];
        if kept <= 0 && burnt * 100 > s.gdp {
            assert!(staff <= 50, "{} refines no crude oil: {staff}", s.code);
        }
        if kept > 5_000 {
            assert!(staff > 5_000, "{}: {staff} for {kept} million", s.code);
            unlisted += 1;
        }
    }
    assert!(unlisted > 0);
    // What crosses borders between markets comes close to the customs figures.
    let published: i64 = (seeds.iter())
        .map(|s| s.exports[oil] - s.near[0].get(oil).copied().unwrap_or(0))
        .sum();
    let opened = opening()
        .lands
        .values()
        .map(|l| l.exports[oil])
        .sum::<i64>();
    let percent = opened * ECO_WEEKS / 10_000 / published;
    assert!((95..=101).contains(&percent), "{percent}%");
}

#[test]
fn works_stand_together_and_not_in_every_province() {
    let at = eco_table().kind("car_works").unwrap();
    for land in ["POL", "USA", "DEU", "CHN"] {
        let all = opening().places_of(land).count();
        let with = opening()
            .places_of(land)
            .filter(|p| p.building(at).is_some())
            .count();
        assert!(
            with > 0 && with * 3 <= all * 2 + 2,
            "{land}: {with} of {all}"
        );
    }
}

#[test]
fn state_businesses_have_the_size_that_was_published() {
    // Value added by the state, in percent of all: offices, bases and its part of the rest.
    let share = |land: &str| -> i64 {
        let e = opening();
        let l = &e.lands[land];
        let (mut state, mut all) = (0, 0);
        for b in e.places_of(land).flat_map(|p| &p.buildings) {
            if b.info().public() {
                state += b.wages();
                all += b.wages();
                continue;
            }
            let r = b.recipe();
            let made: i64 = r.out.iter().map(|o| o.1).sum();
            let inputs: i64 = r.uses.iter().map(|u| u.1 * l.usage[u.0] / 1000).sum();
            let added = b.sales - b.sales / 1000 * (inputs * 1000 / made.max(1));
            state += added / 1000 * b.state;
            all += added;
        }
        state * 100 / all.max(1)
    };
    for (land, private) in [
        ("POL", 70),
        ("RUS", 70),
        ("UKR", 60),
        ("CZE", 80),
        ("BLR", 20),
    ] {
        let state = share(land);
        assert!(
            (100 - private - 9..=100 - private + 9).contains(&state),
            "{land}: the state has {state}%, published {}%",
            100 - private
        );
    }
    assert!(share("PRK") > 70 && share("CHN") > 35);
    assert!(share("USA") < 25);
    for b in opening().places.iter().flat_map(|p| &p.buildings) {
        assert!((0..=1000).contains(&b.state));
    }
}

#[test]
fn no_purse_fills_or_runs_dry_in_the_first_half_year() {
    let mut e = opening().clone();
    e.look_ahead();
    let share = |e: &EcoState, code: &str| {
        let l = &e.lands[code];
        l.invest * 1000 / l.flows.gdp.max(1)
    };
    let first = e.clone();
    for _ in 0..26 {
        e.run_week();
    }
    let mut far = vec![];
    for (code, l) in &e.lands {
        // A Treasury opens with eight weeks of spending and neither hoards nor empties.
        let weeks = |e: &EcoState| {
            let l = &e.lands[code];
            l.treasury * 10 / l.flows.outlays.max(1)
        };
        assert!(
            (35..=125).contains(&weeks(&first)),
            "{code} {}",
            weeks(&first)
        );
        // Building for owners goes on at the pace of 2000, in points of a tenth of a per cent of GDP.
        let (then, now) = (share(&first, code), share(&e, code));
        let large = l.flows.gdp * ECO_WEEKS / 1_000_000 > 20_000;
        if large && !(-60..=60).contains(&(now - then)) || !(30..=160).contains(&weeks(&e)) {
            far.push((code.clone(), then, now, weeks(&e)));
        }
    }
    // Not all are solved: eight rich or oil countries build more, and two poor states spend too much.
    // With an unbalanced opening there were 44.
    assert!(far.len() <= 12, "{far:?}");
}

#[test]
fn no_economy_falls_apart_in_its_first_year() {
    let mut e = opening().clone();
    e.look_ahead();
    e.run_week();
    let first = e.clone();
    let mut far = vec![];
    for week in 1..=52 {
        e.run_week();
        if week != 6 && week != 52 {
            continue;
        }
        for (code, l) in &e.lands {
            let then = &first.lands[code].flows;
            let made = l.flows.real * 100 / then.real;
            let built = l.flows.building * 100 / then.building.max(1);
            // Six weeks are too short for a boom or a bust in building anywhere.
            let quiet = week == 52 || (80..=125).contains(&built);
            if !(90..=112).contains(&made) || !quiet {
                far.push((week, code.clone(), made, built));
            }
        }
    }
    // Two very small countries grow into land and mines that opened half empty. The Maldives lose
    // work: more power stations take longer than a year to build.
    let (worst, best) = (far.iter().map(|f| f.2).min(), far.iter().map(|f| f.2).max());
    assert!(far.len() <= 4, "{far:?}");
    assert!(
        worst.is_none_or(|v| v >= 80) && best.is_none_or(|v| v <= 135),
        "{far:?}"
    );
}

/// The smallest works have a handful of people. When they hire or lose money, a small country must
/// not be left without power, nor its factories without what only comes from abroad.
#[test]
fn small_markets_keep_what_everybody_needs() {
    let power = (eco_table().goods.iter())
        .position(|g| g.id == "electricity")
        .unwrap();
    let mut e = opening().clone();
    e.look_ahead();
    let start = e.clone();
    let made = |e: &EcoState, code: &str| e.market_of(code).unwrap().sells[power];
    let mut dark = vec![];
    for week in 0..40 {
        e.run_week();
        for code in e.lands.keys() {
            if week > 4 && made(&e, code) * 3 < made(&start, code) {
                dark.push((week, code.clone()));
            }
        }
    }
    assert!(dark.is_empty(), "{dark:?}");
    // Cotton is what the clothing factories of a country without fields run on. One where nobody
    // brought any yet gets it within a quarter.
    let cotton = (eco_table().goods.iter())
        .position(|g| g.id == "fibres")
        .unwrap();
    let mut e = start;
    let without: Vec<String> = (e.lands.iter())
        .filter(|(code, l)| l.market == **code && l.imports[cotton] > 1000)
        .filter(|(code, l)| {
            let m = e.market_of(code).unwrap();
            m.buys[cotton] < l.imports[cotton] * 11 / 10
        })
        .map(|(code, _)| code.clone())
        .collect();
    assert!(without.len() > 20, "{without:?}");
    for code in &without {
        e.lands.get_mut(code).unwrap().imports[cotton] = 0;
    }
    for _ in 0..13 {
        e.run_week();
    }
    for code in &without {
        let m = e.market_of(code).unwrap();
        let met = m.sells[cotton] * 100 / m.buys[cotton].max(1);
        assert!(met >= 60, "{code}: {met}% of its cotton after a quarter");
    }
}

/// Growth, costs and limits of debt are counted from the first day. If it showed the published
/// output and not what this economy makes, a week would look like years of boom or slump.
#[test]
fn the_first_day_shows_what_the_first_week_makes() {
    let mut e = opening().clone();
    e.look_ahead();
    let first = e.clone();
    e.run_week();
    for (code, l) in &e.lands {
        let then = &first.lands[code].flows;
        for (now, then) in [(l.flows.real, then.real), (l.flows.gdp, then.gdp)] {
            let change = (now - then) * 1000 / then;
            assert!(change.abs() <= 10, "{code}: {then} then {now}");
        }
    }
}
/// Relatives abroad sent home in 2000 what was published, unless a country bought hardly more than
/// it sold. Loans do not take the place of that money.
#[test]
fn relatives_abroad_send_home_what_was_published() {
    let (mut told, mut less) = (0, vec![]);
    for (code, l) in &opening().lands {
        let published = land_facts(code).map_or(0, |f| i64::from(f.remitted));
        let short = l.flows.imports - l.flows.exports - l.flows.near;
        let known = (l.flows.gdp * published / ECO_ONE).min(short);
        if known > l.flows.gdp / 200 {
            told += 1;
            if l.sent_home * 10 < known * 8 {
                less.push((
                    code,
                    l.sent_home * 1000 / l.flows.gdp,
                    known * 1000 / l.flows.gdp,
                ));
            }
        }
    }
    assert!(told > 20, "only {told} countries");
    // Where the planned trade is nearly balanced and that of the first week is not, loans pay for
    // the difference. That is so in a few.
    assert!(less.len() * 5 <= told, "{} of {told}: {less:?}", less.len());
}
