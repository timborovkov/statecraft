//! How far each mission is from ordinary play. Too slow for every run of the tests:
//!
//! `REACH_PLAY=1 cargo test --release -p sim-core --lib how_far -- --ignored --nocapture`
//!
//! plays every country towards its missions for fifteen years at once and prints one line for
//! each condition: how far it was from its goal at first and at best, and one for each tree:
//! how much of it was finished. Without `REACH_PLAY` governments do as they please.
//! `REACH_SAVE=file` keeps the campaign, which the game can open; `REACH_PLAYER`, `REACH_SEED`
//! and `REACH_YEARS` change it.
use super::*;
use std::collections::BTreeMap;

/// One site for a good where it earns most, if anything is left to build on.
fn site_for(e: &EcoState, land: &str, good: usize) -> Option<(String, String)> {
    let t = eco_table();
    let l = e.lands.get(land)?;
    let mut best: Option<(i64, String, String)> = None;
    for p in e.places_of(land) {
        for (i, k) in t.kinds.iter().enumerate().filter(|(_, k)| k.main == good) {
            let first = &k.methods[0][0];
            let known = first.needs.is_empty() || l.known.contains(&first.needs);
            if !known || k.category == "subsistence" || p.room_for(k, &l.queue) < 100 {
                continue;
            }
            let gain = e.forecast(p, &e.new_building(p, i)).yearly_return();
            if best.as_ref().is_none_or(|b| b.0 < gain) {
                best = Some((gain, p.id.clone(), k.id.clone()));
            }
        }
    }
    best.map(|(_, p, k)| (p, k))
}
/// What the missions of a plan still ask for; every way counts where there are several.
fn open_needs(
    content: &Content,
    world: &World,
    id: &CountryId,
    plan: &'static FocusPlan,
) -> Vec<&'static FocusCondition> {
    let done = &world.nation(id).completed;
    let open = plan.focuses.iter().filter(|f| f.is_mission());
    (open.filter(|f| !done.iter().any(|c| c == f.id)))
        .flat_map(|f| f.needs)
        .filter(|c| !world.focus_check(content, id, c).met)
        .flat_map(|c| match c {
            FocusCondition::Any(list) => list.iter(),
            one => std::slice::from_ref(one).iter(),
        })
        .collect()
}
/// The goods that the missions of a plan still ask for.
fn wanted(needs: &[&'static FocusCondition]) -> Vec<usize> {
    let mut goods: Vec<usize> = (needs.iter())
        .filter_map(|c| match c {
            FocusCondition::Sells(g, _) | FocusCondition::Makes(g, _) => eco_table().good(g),
            FocusCondition::Runs(k, _) => eco_table().kind(k).map(|k| eco_table().kinds[k].main),
            // Workshops give those work who have none, or only a field.
            FocusCondition::FolkBelow(FocusFolk::Fields | FocusFolk::Idle, _) => {
                eco_table().good("clothes")
            }
            _ => None,
        })
        .collect();
    goods.sort_unstable();
    goods.dedup();
    goods
}
/// An order on the way it takes in the game: that of the player or that of another government.
fn give(content: &Content, world: &mut World, id: &CountryId, action: StrategyAction) -> bool {
    if *id != world.player {
        return world.ai_order(content, id, action);
    }
    world.strategy_quote(content, id, &action).is_ok()
        && (world.issue(content, crate::Action::Strategy { action })).is_ok()
}
/// A month of a government that works towards its missions.
fn strive(content: &Content, world: &mut World, id: &CountryId, month: usize) {
    let Some(plan) = world.focus_plan(id) else {
        return;
    };
    // A focus that waits for influence goes before new friends.
    let mut waits = false;
    if world.nation(id).agenda.is_none() {
        let roads = (plan.focuses.iter().filter(|f| f.is_mission()))
            .map(|f| world.focus_path(content, id, f.id))
            .filter(|p| p.len() > 1);
        let road = roads.min_by_key(Vec::len).unwrap_or_default();
        // Then whatever else the tree still offers, so that it is played to its end.
        let open =
            |f: &&NationalFocus| matches!(world.focus_status(content, id, f.id), FocusStatus::Open);
        let rest = plan.focuses.iter().filter(open);
        let all: Vec<String> = (road.iter().copied())
            .chain(rest.map(|f| f.id))
            .map(String::from)
            .collect();
        waits = !all.is_empty();
        for focus in all {
            let order = StrategyAction::Focus(FocusOrder::Start { focus });
            if give(content, world, id, order) {
                waits = false;
                break;
            }
        }
    }
    let needs = open_needs(content, world, id, plan);
    if !waits {
        seek_friends(content, world, id, &needs, month);
    }
    let goods = wanted(&needs);
    // Whoever wants less debt pays it back and does not build on credit.
    let saves = (needs.iter()).any(|c| matches!(c, FocusCondition::DebtBelow(_)));
    if saves {
        let order = FinanceOrder::Instruct {
            refinance: true,
            term: BondTerm::Medium,
            paydown: 300,
        };
        give(content, world, id, StrategyAction::Finance(order));
    }
    let e = &world.st().economy;
    let (Some(l), Some(b)) = (e.lands.get(&id.0), e.books.get(&id.0)) else {
        return;
    };
    let weeks = l.treasury / l.flows.outlays.max(1);
    let now = (l.works * 100 / b.first_works.max(1)) as i32;
    let ordered = l.queue.iter().filter(|q| q.ordered).count();
    let site = goods
        .get(month % goods.len().max(1))
        .and_then(|g| site_for(e, &id.0, *g));
    // A works a month that is a twentieth of what stands already.
    let levels = site.as_ref().map_or(1, |(_, kind)| {
        let k = eco_table().kind(kind).unwrap();
        let there = e.places_of(&id.0).filter_map(|p| p.building(k));
        (there.map(|b| b.size).sum::<i64>() / 2000).clamp(1, 20) as i32
    });
    if weeks > 8 && now < 200 && !saves {
        let order = EcoOrder::Works { percent: now + 10 };
        give(content, world, id, StrategyAction::Economy(order));
    }
    if let Some((place, kind)) = site.filter(|_| ordered < 8) {
        for levels in [levels, 1] {
            let (place, kind) = (place.clone(), kind.clone());
            let order = EcoOrder::Build {
                place,
                kind,
                levels,
            };
            if give(content, world, id, StrategyAction::Economy(order)) {
                break;
            }
        }
    }
}
/// An envoy and some money for one power.
fn court(code: &str) -> [StrategyAction; 2] {
    let target = CountryId(code.into());
    [
        StrategyAction::AssignEnvoy {
            target: code.into(),
        },
        StrategyAction::SendAid { target },
    ]
}
/// Envoys, aid and agreements for the missions that ask for friends.
fn seek_friends(
    content: &Content,
    world: &mut World,
    id: &CountryId,
    needs: &[&'static FocusCondition],
    month: usize,
) {
    use FocusCondition as C;
    let mut orders = vec![];
    for c in needs {
        match c {
            C::Friend(code, _) => {
                orders.extend(court(code));
            }
            C::TradePartners(_) => {
                let mut near: Vec<_> = (world.st().nations.keys())
                    .filter(|o| *o != id && !world.st().has_pact(id, o, Pact::Trade))
                    .map(|o| (world.st().opinion(o, id), o.clone()))
                    .collect();
                near.sort_by(|a, b| b.cmp(a));
                if let Some((_, target)) = near.into_iter().nth(month / 8 % 4) {
                    orders.push(StrategyAction::AssignEnvoy {
                        target: target.0.clone(),
                    });
                    orders.push(StrategyAction::SendAid {
                        target: target.clone(),
                    });
                    let pact = Pact::Trade;
                    orders.push(StrategyAction::ProposePact { target, pact });
                }
            }
            C::Sphere(_) | C::Region(..) => {
                let here = |m: &&MinorProfile| match c {
                    C::Region(r, _) => m.region == *r,
                    _ => true,
                };
                let rules = content.strategy.as_ref().unwrap();
                let mut all: Vec<_> = (rules.minors.iter().filter(here))
                    .filter_map(|m| {
                        let now = world.st().minors.get(&m.code)?.influence.get(id).copied();
                        Some((now.unwrap_or(0), m.code.clone()))
                    })
                    .collect();
                all.sort_by(|a, b| b.cmp(a));
                // Two at a time, those that already listen first.
                for (_, target) in all.into_iter().take(2) {
                    orders.push(StrategyAction::AssignEnvoy {
                        target: target.clone(),
                    });
                    orders.push(StrategyAction::Develop { target });
                }
            }
            C::Quiet(flashpoint, _) => {
                use FlashpointMove as M;
                let place = flashpoint.info();
                let stake = place.stake(id);
                let mut moves = vec![M::Mediate, M::SendObservers];
                if let Some(side) = stake.and_then(|s| s.side) {
                    moves.push(M::Deter { side });
                }
                // The most useful step first; the others follow after a rest.
                moves.rotate_left(month / 6 % 3 % stake.map_or(2, |_| 3));
                for action in moves {
                    let flashpoint = *flashpoint;
                    let order = StatecraftOrder::Flashpoint { flashpoint, action };
                    orders.push(StrategyAction::Statecraft(order));
                }
                let across = (place.powers.iter())
                    .filter(|s| stake.is_some_and(|m| m.side.is_some() && s.side != m.side));
                for power in across.filter(|s| s.side.is_some()).map(|s| s.power) {
                    orders.extend(court(power));
                }
            }
            C::NoSanctions => {
                let by = world.st().trade.against(id).map(|c| c.by.0.clone());
                orders.extend(by.flat_map(|c| court(&c)));
            }
            _ => {}
        }
    }
    for order in orders {
        give(content, world, id, order);
    }
}

#[test]
#[ignore = "plays every country for fifteen years"]
fn how_far_the_missions_are() {
    let number =
        |k: &str, other: u64| std::env::var(k).map_or(other, |v| v.parse().expect("a number"));
    let content = Content::grand_strategy_world().unwrap();
    let player = std::env::var("REACH_PLAYER").unwrap_or("GBR".into());
    let seed = number("REACH_SEED", 2000);
    let play = number("REACH_PLAY", 0) == 1;
    let mut world = World::new(&content, CountryId(player), seed).unwrap();
    let ids: Vec<CountryId> = content.countries.iter().map(|c| c.id.clone()).collect();
    // Country, mission and condition: first, best and wanted, whether it was met, and for how
    // many months the plan asked for it.
    type Seen = BTreeMap<(String, &'static str, usize), (i64, i64, i64, bool, String, u32)>;
    let mut seen: Seen = BTreeMap::new();
    let mut whole: BTreeMap<(String, &'static str), bool> = BTreeMap::new();
    for month in 0..number("REACH_YEARS", 15) as usize * 12 {
        for id in &ids {
            let Some(plan) = world.focus_plan(id) else {
                continue;
            };
            for f in plan.focuses.iter().filter(|f| f.is_mission()) {
                let mut all = f.needs.iter().enumerate().map(|(i, c)| {
                    let r = world.focus_check(&content, id, c);
                    let (now, goal) = r.progress.unwrap_or((r.met.into(), 1));
                    let key = (id.0.clone(), f.id, i);
                    let s = seen
                        .entry(key)
                        .or_insert((now, now, goal, false, r.text, 0));
                    s.5 += 1;
                    // Some conditions want little of something.
                    let closer = (now - goal).abs() < (s.1 - goal).abs() || r.met && !s.3;
                    if closer {
                        s.1 = now;
                    }
                    s.3 |= r.met;
                    r.met
                });
                let met = all.by_ref().fold(true, |a, b| a & b);
                *whole.entry((id.0.clone(), f.id)).or_default() |= met;
            }
            if play {
                strive(&content, &mut world, id, month);
            }
        }
        for _ in 0..6 {
            world.advance(&content, DaySpan::new(5)).unwrap();
        }
        if month % 12 == 11 {
            eprintln!("year {}", month / 12 + 1);
        }
    }
    for id in &ids {
        let Some(plan) = world.focus_plan(id) else {
            continue;
        };
        let [mut done, mut open, mut locked, mut closed] = [0; 4];
        for f in plan.focuses.iter() {
            *match world.focus_status(&content, id, f.id) {
                FocusStatus::Done(_) => &mut done,
                FocusStatus::Closed(_) => &mut closed,
                FocusStatus::Locked(_) => &mut locked,
                _ => &mut open,
            } += 1;
        }
        println!(
            "TREE\t{}\t{done} done\t{open} open\t{locked} locked\t{closed} closed",
            id.0
        );
    }
    for ((id, f, i), (first, best, goal, met, text, months)) in &seen {
        let done = world
            .nation(&CountryId(id.clone()))
            .completed
            .iter()
            .any(|c| c == f);
        let whole = whole[&(id.clone(), *f)];
        println!(
            "REACH\t{id}\t{f}\t{i}\t{first}\t{best}\t{goal}\t{met}\t{whole}\t{done}\t{months}\t{text}"
        );
    }
    if let Ok(to) = std::env::var("REACH_SAVE") {
        crate::persistence::save(to.as_ref(), &world, &content).unwrap();
    }
}
