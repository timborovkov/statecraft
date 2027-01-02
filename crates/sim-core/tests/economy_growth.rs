//! Growth has causes: more people, more buildings, better tools that somebody pays for, and
//! buyers. Without them output per head stands still.
use sim_core::*;
use std::sync::OnceLock;

fn opening() -> &'static EcoState {
    static STATE: OnceLock<EcoState> = OnceLock::new();
    // As campaigns open: savers abroad lend what the trade of the first week needs.
    STATE.get_or_init(|| {
        let mut state = EcoState::opening(&eco_world_seeds());
        state.look_ahead();
        state
    })
}
fn run(weeks: u32, mut each: impl FnMut(&mut EcoState)) -> EcoState {
    let mut s = opening().clone();
    for _ in 0..weeks {
        each(&mut s);
        s.run_week();
    }
    s
}
fn good(id: &str) -> usize {
    eco_table().good(id).unwrap()
}
fn real(s: &EcoState, code: &str) -> i64 {
    s.lands[code].flows.real
}
fn idle(s: &EcoState, code: &str) -> i64 {
    let homes = s.places_of(code).map(|p| &s.people.0[&p.id]);
    homes.map(|h| h.folk[eco_job::IDLE].workers).sum()
}
/// People at work in one kind of building.
fn staff(s: &EcoState, code: &str, kind: &str) -> i64 {
    let at = eco_table().kind(kind).unwrap();
    let all = s.places_of(code).filter_map(|p| p.building(at));
    all.map(|b| b.staff).sum()
}
/// Nobody builds or renews anything in a country.
fn build_nothing(s: &mut EcoState, code: &str) {
    let l = s.lands.get_mut(code).unwrap();
    l.queue.clear();
    l.officials = false;
    // Homes get what the state would have spent on building.
    l.transfers += std::mem::take(&mut l.works);
    l.reinvest = 0;
    l.invest = 0;
    l.weather.invest = -1000;
    // What nobody invests goes back into use.
    l.treasury += std::mem::take(&mut l.pool);
}

#[test]
fn without_building_output_per_head_stands_still() {
    const LANDS: [&str; 4] = ["USA", "CHN", "IND", "POL"];
    // Builders lose their work in the first year; after that nothing is left to change.
    let mut s = run(52, |s| LANDS.iter().for_each(|c| build_nothing(s, c)));
    let first = s.clone();
    for _ in 0..52 * 5 {
        LANDS.iter().for_each(|c| build_nothing(&mut s, c));
        s.run_week();
    }
    for code in LANDS {
        let years = &s.lands[code].growth.years;
        // Worn-out machines are still replaced and paid for. Who leads has nothing newer to put in
        // their place; the others get a little of what the leaders use already.
        let made: Vec<i32> = years.iter().map(|y| y.methods).collect();
        let most = if code == "USA" { 5 } else { 200 };
        assert!(
            made.iter().all(|m| (0..=most).contains(m)),
            "{code}: {made:?}"
        );
        let change = real(&s, code) * 100 / real(&first, code);
        let top = if code == "USA" { 104 } else { 110 };
        assert!((85..=top).contains(&change), "{code}: {change}%");
    }
}
#[test]
fn the_account_of_growth_adds_up() {
    let s = run(52 * 3, |_| {});
    for (code, l) in &s.lands {
        assert_eq!(l.growth.years.len(), 2, "{code}");
        for y in &l.growth.years {
            let parts = y.people + y.capacity + y.methods + y.usage;
            assert!((y.all - parts).abs() <= 2, "{code}: {y:?}");
        }
    }
}
#[test]
fn who_builds_more_eats_less_now_and_makes_more_later() {
    let saver = |s: &mut EcoState| {
        let l = s.lands.get_mut("IND").unwrap();
        l.reinvest = 9500;
    };
    let homes = |s: &EcoState| {
        let l = &s.lands["IND"];
        l.flows.homes * 1000 / l.flows.gdp
    };
    let (soon, plain) = (run(52, saver), run(52, |_| {}));
    assert!(
        homes(&soon) < homes(&plain),
        "{} {}",
        homes(&soon),
        homes(&plain)
    );
    let (late, plain) = (run(52 * 7, saver), run(52 * 7, |_| {}));
    let (more, less) = (real(&late, "IND"), real(&plain, "IND"));
    assert!(more * 100 > less * 103, "{more} against {less}");
}
#[test]
fn new_plant_is_better_than_old_plant_only_behind_the_leaders() {
    let mill = eco_table().kind("textile_mill").unwrap();
    // Open one mill a fifth larger, and compare what a worker makes in it with before.
    let better = |code: &str| {
        let mut s = opening().clone();
        let place = s.places_of(code).find(|p| p.building(mill).is_some());
        let place = place.unwrap().id.clone();
        let skill = |s: &EcoState| {
            let p = s.places_of(code).find(|p| p.id == place).unwrap();
            p.building(mill).unwrap().skill
        };
        let (before, size) = (
            skill(&s),
            s.places_of(code)
                .find(|p| p.id == place)
                .and_then(|p| p.building(mill))
                .unwrap()
                .size,
        );
        let queue = &mut s.lands.get_mut(code).unwrap().queue;
        queue.clear();
        queue.push(EcoProject {
            id: 1,
            place: place.clone(),
            kind: mill as u8,
            size: size / 5 + 1,
            renews: false,
            method: None,
            points: 1,
            done: 1,
            pace: 0,
            private: true,
            ordered: false,
        });
        s.open_ready();
        (skill(&s) - before) * 1000 / before
    };
    // In China a worker in a new mill makes about twice what one in an old mill does.
    let (china, america) = (better("CHN"), better("USA"));
    assert!((100..=300).contains(&china), "{china}");
    assert!((0..=10).contains(&america), "{america}");
}
/// A currency with which everything from abroad costs a third more.
const THIRD: i64 = ECO_ONE * 4 / 3;
/// A currency that stays below its worth, in a country that lives from trade.
fn cheaper(weeks: u32, rate: i64, stuck: i64) -> EcoState {
    run(weeks, |s| {
        let l = s.lands.get_mut("KOR").unwrap();
        l.rate = rate;
        for g in (0..ECO_GOODS).filter(|_| stuck > 0) {
            l.border.stuck.insert(g as u8, stuck);
        }
    })
}
fn sold_abroad(s: &EcoState) -> i64 {
    s.lands["KOR"].exports.iter().sum()
}
#[test]
fn a_cheaper_currency_makes_trade_dearer_without_emptying_the_shops() {
    let (plain, cheap) = (run(12, |_| {}), cheaper(12, THIRD, 0));
    let oil = good("oil");
    let at = |s: &EcoState| {
        let m = s.market_of("KOR").unwrap();
        (m.prices[oil], m.sells[oil] * 100 / m.buys[oil])
    };
    let ((before, _), (after, met)) = (at(&plain), at(&cheap));
    assert!(after * 100 > before * 115, "{before} to {after}");
    assert!(met > 90, "only {met}% of the orders for oil are met");
    // The makers of what goes abroad earn more as well.
    let ships = good("electronics");
    let price = |s: &EcoState| s.market_of("KOR").unwrap().prices[ships];
    assert!(price(&cheap) * 100 > price(&plain) * 108);
}
#[test]
fn prices_follow_a_currency_however_far_it_falls() {
    let (plain, cheap) = (run(104, |_| {}), cheaper(104, ECO_ONE * 5 / 2, 0));
    let (m, oil) = (cheap.market_of("KOR").unwrap(), good("oil"));
    assert!(m.prices[oil] > ECO_ONE * 2, "oil at {}", m.prices[oil]);
    let met = m.sells[oil] * 100 / m.buys[oil];
    assert!(met > 90, "only {met}% of the orders for oil are met");
    // So sudden a fall costs about a fifth. With a fixed ceiling no oil came and three quarters were lost.
    let (before, after) = (real(&plain, "KOR"), real(&cheap, "KOR"));
    assert!(after * 3 > before * 2, "{before} to {after}");
}
#[test]
fn one_good_that_the_world_lacks_does_not_keep_the_others_from_being_traded() {
    let rubber = good("rubber");
    let short = run(208, |s| {
        for p in &mut s.places {
            for b in &mut p.buildings {
                if eco_table().kinds[usize::from(b.kind)].main == rubber {
                    b.size = b.size.min(1);
                }
            }
        }
    });
    let plain = run(208, |_| {});
    assert!(short.world.as_ref().unwrap().prices[rubber] > ECO_ONE * 17 / 10);
    for l in ["FRA", "DEU", "GBR"] {
        let [before, after] = [&plain, &short].map(|s| s.lands[l].flows.exports);
        assert!(after * 10 > before * 9, "{l}: {before} to {after}");
    }
}
#[test]
fn a_little_cargo_left_in_port_does_not_keep_exports_from_growing() {
    let [free, little, much] = [0, 5, 200].map(|stuck| sold_abroad(&cheaper(26, THIRD, stuck)));
    assert!(little * 100 > free * 98, "{little} of {free}");
    assert!(much * 100 < free * 95, "{much} of {free}");
}
#[test]
fn lost_buyers_abroad_cost_output_and_jobs() {
    let clothes = good("clothes");
    let shut = run(52, |s| {
        for l in s.lands.values_mut() {
            l.border.no_sellers.insert(clothes as u8, 1000);
        }
    });
    let plain = run(52, |_| {});
    let made = |s: &EcoState| staff(s, "BGD", "textile_mill");
    assert!(made(&shut) * 10 < made(&plain) * 9);
    assert!(real(&shut, "BGD") < real(&plain, "BGD"));
}
#[test]
fn more_mills_without_more_buyers_lower_prices_and_staffing() {
    let at = eco_table().kind("cement_works").unwrap();
    let cement = eco_table().kinds[at].main;
    // Half a year: time to hire, but not yet to win buyers abroad for twice as much.
    let more = run(24, |s| {
        if s.week > 0 {
            return;
        }
        for p in s.places.iter_mut().filter(|p| p.land == "IND") {
            for b in p.buildings.iter_mut().filter(|b| usize::from(b.kind) == at) {
                b.size *= 2;
            }
        }
    });
    let plain = run(24, |_| {});
    let price = |s: &EcoState| s.market_of("IND").unwrap().prices[cement];
    let filled = |s: &EcoState| {
        let all = s.places_of("IND").filter_map(|p| p.building(at));
        let (n, of) = all.fold((0, 0), |(n, of), b| (n + b.staff, of + b.posts()));
        n * 1000 / of.max(1)
    };
    assert!(staff(&more, "IND", "cement_works") * 2 > staff(&plain, "IND", "cement_works") * 3);
    assert!(price(&more) * 100 < price(&plain) * 98);
    assert!(
        filled(&more) * 100 < filled(&plain) * 95,
        "{} {}",
        filled(&more),
        filled(&plain)
    );
}
#[test]
fn more_people_without_more_buildings_make_less_each() {
    let crowd = |s: &mut EcoState| {
        if s.week != 0 {
            return;
        }
        let homes: Vec<_> = s.places_of("EGY").map(|p| p.id.clone()).collect();
        for id in homes {
            let h = &s.people.0[&id];
            let (n, labour, school) = (h.people, h.labour(), h.schooling);
            s.count_people(&id, n * 6 / 5, labour * 6 / 5, school);
        }
    };
    let (more, plain) = (run(52, crowd), run(52, |_| {}));
    let heads = |s: &EcoState| s.people_in("EGY");
    assert!(real(&more, "EGY") > real(&plain, "EGY") || idle(&more, "EGY") > idle(&plain, "EGY"));
    let each = |s: &EcoState| real(s, "EGY") * 1000 / heads(s);
    assert!(each(&more) < each(&plain));
}
#[test]
fn schooling_pays_only_after_years() {
    let taught = |s: &mut EcoState| {
        if s.week != 0 {
            return;
        }
        let homes: Vec<_> = s.places_of("PAK").map(|p| p.id.clone()).collect();
        for id in homes {
            let h = &s.people.0[&id];
            let (n, labour) = (h.people, h.labour());
            s.count_people(&id, n, labour, 900);
        }
    };
    let gain = |weeks| {
        // A single week swings by more than schooling adds, so whole years are compared.
        let made = |teach: bool| {
            let mut sum = 0;
            run(weeks, |s| {
                if teach {
                    taught(s);
                }
                if s.week + 52 >= weeks {
                    sum += real(s, "PAK");
                }
            });
            sum
        };
        let (a, b) = (made(true), made(false));
        (a - b) * 1000 / b
    };
    let (soon, late) = (gain(13), gain(52 * 6));
    assert!(soon < 10, "{soon} per mille in a quarter");
    assert!(
        late > 10 && late > soon * 2,
        "{late} per mille in six years"
    );
}
#[test]
fn research_pays_only_through_machines_that_somebody_buys() {
    let offer = |s: &mut EcoState| {
        let l = s.lands.get_mut("DEU").unwrap();
        for k in 0..eco_table().kinds.len() {
            l.offers.insert(k as u8, 200_000);
        }
    };
    let idle = |s: &mut EcoState| build_nothing(s, "DEU");
    let both = |s: &mut EcoState| {
        offer(s);
        idle(s);
    };
    // Nothing in the first weeks, whatever has been found out.
    assert_eq!(real(&run(10, both), "DEU"), real(&run(10, idle), "DEU"));
    // Where nobody invests it comes in only as fast as machines wear out.
    let gain =
        |a: &EcoState, b: &EcoState| (real(a, "DEU") - real(b, "DEU")) * 1000 / real(b, "DEU");
    let slow = gain(&run(52 * 4, both), &run(52 * 4, idle));
    let fast = gain(&run(52 * 4, offer), &run(52 * 4, |_| {}));
    assert!((1..70).contains(&slow), "{slow} per mille in four years");
    assert!(fast > slow, "{fast} and {slow} per mille in four years");
}
#[test]
fn new_demand_raises_the_price_then_the_staff_then_the_mills() {
    let at = eco_table().kind("textile_mill").unwrap();
    let goods = eco_table().kinds[at].main;
    let meets = |n: &EcoNeed| n.goods.iter().any(|g| g.0 == goods);
    let need = eco_table().needs.iter().position(meets).unwrap();
    let wanted = |s: &mut EcoState| {
        if s.week == 0 {
            for l in s.lands.values_mut() {
                l.habits[need] = l.habits[need] * 3 / 2;
            }
        }
    };
    let seen = |s: &EcoState| {
        let mills = s.places.iter().filter_map(|p| p.building(at));
        let (size, staff) = mills.fold((0, 0), |(a, b), m| (a + m.size, b + m.staff));
        [s.market_of("POL").unwrap().prices[goods], staff, size]
    };
    // Thousandths above the same world without the new demand.
    let above = |weeks| {
        let (a, b) = (seen(&run(weeks, wanted)), seen(&run(weeks, |_| {})));
        [0, 1, 2].map(|i| (a[i] - b[i]) * 1000 / b[i])
    };
    let (soon, late) = (above(6), above(52 * 3));
    assert!(soon[0] > 20 && soon[2] < soon[0] / 2, "{soon:?}");
    assert!(
        late[1] > soon[1] && late[2] > soon[2] && late[2] > 20,
        "{late:?}"
    );
}
#[test]
fn a_richer_middle_class_wants_cars_appliances_and_services() {
    let richer = run(3, |s| {
        if s.week == 0 {
            for p in s.places.iter().filter(|p| p.land == "BRA") {
                for f in &mut s.people.0.get_mut(&p.id).unwrap().folk {
                    f.wealth = f.wealth * 13 / 10;
                }
            }
        }
    });
    let plain = run(3, |_| {});
    let more = |id: &str| {
        let bought = |s: &EcoState| s.market_of("BRA").unwrap().buys[good(id)];
        bought(&richer) * 1000 / bought(&plain)
    };
    let bread = more("grain").max(1000);
    for id in ["cars", "appliances"] {
        assert!(more(id) > bread + 30, "{id}: {} against {bread}", more(id));
    }
}
#[test]
fn currencies_move_against_each_other_and_not_all_the_same_way() {
    let mut e = opening().clone();
    // Gifts that nobody in the world gives lift every currency at once.
    for _ in 0..104 {
        for l in e.lands.values_mut() {
            l.aid = l.flows.imports / 20;
        }
        e.run_week();
    }
    let trade = |l: &EcoLand| (l.flows.imports + l.flows.exports) / 1000;
    let all: i64 = e.lands.values().map(trade).sum();
    let mean = e.lands.values().map(|l| l.rate * trade(l)).sum::<i64>() / all;
    assert!((9_800..=10_200).contains(&mean), "{mean}");
    assert!(e.lands.values().any(|l| (l.rate - mean).abs() > 100));
}

#[test]
fn a_big_country_is_not_taken_for_a_closed_one() {
    let e = EcoState::opening(&eco_world_seeds());
    // China imports a smaller part of its GDP than the Netherlands because it is big.
    let mut china = e.lands["CHN"].clone();
    let share = china.flows.imports * 1000 / china.flows.gdp;
    assert!(china.openness() > share * 2, "{} {share}", china.openness());
    china.at_work = 2_700_000;
    assert!((china.openness() - share).abs() <= 1);
    china.at_work = 10_000;
    assert!(china.openness() < share);
    // Without trade nobody is open.
    china.at_work = 700_000_000;
    china.flows.imports = 0;
    assert_eq!(china.openness(), 0);
}

#[test]
fn a_country_that_just_learned_much_copies_less() {
    let e = EcoState::opening(&eco_world_seeds());
    let mut land = e.lands["VNM"].clone();
    let copies = |l: &EcoLand| l.copies(800);
    let opening = copies(&land);
    let year = |methods| EcoGrowthYear {
        methods,
        ..EcoGrowthYear::default()
    };
    land.growth.years = vec![year(0); 3];
    let fresh = copies(&land);
    land.growth.years = vec![year(100); 3];
    assert_eq!(copies(&land), fresh);
    // Nobody starts a campaign as if nothing had been learned before it.
    assert!(opening > 0 && opening * 3 < fresh * 2, "{opening} {fresh}");
    land.growth.years = vec![year(1150); 3];
    assert!((copies(&land) * 2 - fresh).abs() <= 2);
    // There is a most that anybody learns in a year; a quiet year or two make room again.
    land.growth.years = vec![year(2200); 3];
    assert_eq!(copies(&land), 0);
    land.growth.years = vec![year(2200), year(0), year(0)];
    assert!(copies(&land) > fresh / 2);
    // Whoever takes up paid work has everything to learn. People who leave it make no room.
    let crowd = |newcomers| EcoGrowthYear {
        newcomers,
        ..year(300)
    };
    let with = |n| {
        let mut l = land.clone();
        l.growth.years = vec![crowd(n); 3];
        copies(&l)
    };
    assert!(with(500) < with(200) && with(200) < with(0));
    assert_eq!(with(-300), with(0));
}

/// Workers of a province that changes hands knew their trade before. The year in which a border
/// moves counts as many newcomers to paid work as both countries would have had without that.
#[test]
fn a_moved_border_makes_no_newcomers() {
    let mut plain = run(100, |_| {});
    let mut moved = plain.clone();
    let biggest = plain.places_of("THA").max_by_key(|p| p.people);
    let place = biggest.unwrap().id.clone();
    moved.hand_over(&place, "VNM");
    let hired = |s: &EcoState| s.lands["VNM"].hired;
    assert!(
        hired(&moved) * 100 > hired(&plain) * 105,
        "a large province"
    );
    let years = |s: &EcoState| s.lands["VNM"].growth.years.len();
    let before = years(&plain);
    while years(&plain) == before {
        plain.run_week();
        moved.run_week();
    }
    let newcomers =
        |s: &EcoState, code: &str| i64::from(s.lands[code].growth.years.last().unwrap().newcomers);
    // What the province brings along are workers of Thailand, with the newcomers of Thailand.
    let (own, all) = (hired(&plain), hired(&moved));
    let joined = all - own;
    let mixed = (newcomers(&plain, "VNM") * own + newcomers(&plain, "THA") * joined) / all;
    for (code, then) in [("THA", newcomers(&plain, "THA")), ("VNM", mixed)] {
        let now = newcomers(&moved, code);
        assert!((now - then).abs() <= 150, "{code}: {then} {now}");
    }
}

/// A country that makes almost nothing copies less than one that is a little less far behind, and
/// one near the leaders has little left to copy.
#[test]
fn catching_up_is_slowest_at_the_very_bottom_and_near_the_top() {
    let e = EcoState::opening(&eco_world_seeds());
    let mut land = e.lands["VNM"].clone();
    // Trade follows output here, so that openness stays the same.
    let trade = land.flows.imports * 1000 / land.flows.gdp;
    let mut copies = |each: i64| {
        land.flows.real = each * land.at_work / ECO_WEEKS;
        land.flows.gdp = land.flows.real;
        land.flows.imports = land.flows.gdp * trade / 1000;
        land.copies(800)
    };
    let (poorest, poor, rich) = (copies(200), copies(4_000), copies(60_000));
    assert!(poorest * 3 < poor * 2, "{poorest} {poor}");
    assert!(rich * 3 < poor, "{rich} {poor}");
}

#[test]
fn schools_multiply_what_a_country_can_copy() {
    let e = EcoState::opening(&eco_world_seeds());
    let mut land = e.lands["VNM"].clone();
    land.flows.imports = 0;
    let closed = [0, 100, 900].map(|s| land.copies(s));
    land.flows.imports = land.flows.gdp;
    let open = [0, 100, 900].map(|s| land.copies(s));
    assert!(closed[0] * 3 / 2 < closed[1] && closed[1] < closed[2]);
    // Trade is worth more where people can read the manual.
    assert!(open[2] - closed[2] > (open[0] - closed[0]) * 2);
}
/// Where the records of old capital are thin, past growth tells how much there is to replace: what
/// grew fast has young buildings, so more of its building adds to what stands.
#[test]
fn past_growth_tells_what_has_to_be_replaced_where_records_are_thin() {
    let mut lands: Vec<(i64, i64)> = eco_world_seeds()
        .iter()
        .filter_map(|l| {
            let facts = &eco_record(&l.code)?.macros;
            let thin = facts.get("wear")? * 1000 < 400 * facts.get("inv")?;
            thin.then_some((*facts.get("growth9500")?, l.wear))
        })
        .collect();
    assert!(lands.len() > 20, "{} countries", lands.len());
    lands.sort_unstable();
    let third = lands.len() / 3;
    let mean = |part: &[(i64, i64)]| part.iter().map(|l| l.1).sum::<i64>() / part.len() as i64;
    let slow = mean(&lands[..third]);
    let fast = mean(&lands[lands.len() - third..]);
    assert!(fast + 20 < slow, "{fast} against {slow}");
}
/// A slump must not drive out the savings that could end it: who has nothing left to lend lends less.
#[test]
fn savers_without_money_at_home_lend_less_abroad() {
    let lenders: Vec<String> = opening()
        .lands
        .iter()
        .filter(|(_, l)| l.lending < -60_000)
        .map(|(c, _)| c.clone())
        .collect();
    assert!(lenders.len() > 20, "{} lenders", lenders.len());
    // The state takes most of what is saved, and businesses earn nothing that could keep it there.
    let s = run(52, |s| {
        for code in &lenders {
            let l = s.lands.get_mut(code).unwrap();
            let taken = l.pool.max(0) * 3 / 4;
            l.pool -= taken;
            l.treasury += taken;
        }
    });
    for code in &lenders {
        let (then, now) = (opening().lands[code].lending, s.lands[code].lending);
        // What others earn and the slow fading of all lending could do a tenth of it alone.
        assert!(now > then * 85 / 100, "{code}: {then} to {now}");
    }
}
