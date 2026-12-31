//! Checks over the plans that are put together from parts, for every country that has one.
use super::*;
use std::sync::OnceLock;

/// A campaign on its first day, in which every country without a tree of its own has its parts.
pub(super) fn opening() -> &'static (Content, World) {
    static WORLD: OnceLock<(Content, World)> = OnceLock::new();
    WORLD.get_or_init(|| {
        let content = Content::grand_strategy_world().unwrap();
        let world = World::new(&content, CountryId("TCD".into()), 2000).unwrap();
        (content, world)
    })
}
fn brief<'a>(world: &'a World, id: &CountryId) -> Option<&'a FocusBrief> {
    world.focus_record(id).and_then(|r| r.brief.as_ref())
}
/// The plan of every such country as it reads on that day.
pub(super) fn part_plans() -> impl Iterator<Item = (CountryId, &'static FocusPlan)> {
    let (_, world) = opening();
    default_focus_trees().iter().map(|t| {
        let id = CountryId(t.country.into());
        let plan = world.focus_plan(&id).unwrap();
        (id, plan)
    })
}
fn keys(b: &FocusBrief) -> Vec<&'static str> {
    b.modules().map(|m| m.key).collect()
}

#[test]
fn every_country_gets_parts_that_suit_it() {
    let (content, world) = opening();
    world.validate(content).unwrap();
    let mut kinds: BTreeMap<Vec<&str>, Vec<String>> = BTreeMap::new();
    let mut used: BTreeMap<&str, usize> = BTreeMap::new();
    let mut met = 0;
    for (id, plan) in part_plans() {
        let b = brief(world, &id).expect("parts");
        assert!(b.sound(content, &id), "{id:?}: {b:?}");
        let keys = keys(b);
        assert_eq!(keys.len(), 6, "{id:?}: {keys:?}");
        for slot in FocusSlot::ALL.iter().copied() {
            assert!(b.module(slot).is_some(), "{id:?} has no {slot:?}");
        }
        for k in &keys {
            *used.entry(k).or_default() += 1;
        }
        let crossed = (plan.focuses.iter()).filter(|f| f.id.starts_with("x_"));
        met += usize::from(crossed.count() > 0);
        assert!(
            (45..=62).contains(&plan.focuses.len()),
            "{id:?} has {}",
            plan.focuses.len()
        );
        if std::env::var("SHOW_PARTS").is_ok() {
            println!("{} {} {keys:?}", id.0, plan.focuses.len());
        }
        kinds.entry(keys).or_default().push(id.0);
    }
    let alike: Vec<_> = kinds.values().filter(|l| l.len() > 1).collect();
    println!(
        "{} different plans; alike: {alike:?}; {met} with a meeting; {used:?}",
        kinds.len()
    );
    // Hardly any two countries play the same parts, and no part is written for nobody.
    assert!(kinds.len() >= 115, "only {} different plans", kinds.len());
    assert!(kinds.values().all(|l| l.len() <= 3), "{alike:?}");
    assert!(met >= 50, "parts meet in {met} countries");
    let idle: Vec<_> = (trees::MODULES.into_iter().flatten())
        .filter(|m| !used.contains_key(m.key))
        .map(|m| m.key)
        .collect();
    assert!(idle.is_empty(), "nobody has {idle:?}");
}

/// Two countries can share a part, but the page still speaks of each of them.
#[test]
fn texts_name_real_places_and_goods() {
    for (id, plan) in part_plans() {
        let (content, world) = opening();
        let b = brief(world, &id).unwrap();
        let mut named = 0;
        for f in &plan.focuses {
            for text in [f.name, f.text] {
                assert!(!text.contains(['{', '}', '@']), "{id:?} {}: {text}", f.id);
            }
            // A good in a title is written like one: "The Cotton Board".
            let small = |w: &str| w.len() > 4 && w.starts_with(char::is_lowercase);
            assert!(!f.name.split(' ').any(small), "{id:?}: {}", f.name);
            let words = FOCUS_WORDS.iter().filter(|(_, k)| *k == FocusWord::Name);
            let said = |k: &str| {
                let w = b.word(k).unwrap();
                let end = w.char_indices().nth(1).map_or(w.len(), |c| c.0);
                f.text.contains(w)
                    || f.name.to_lowercase().contains(&w.to_lowercase())
                    || f.text.contains(&w[end..])
            };
            named += usize::from(words.map(|w| w.0).any(said));
        }
        assert!(named >= 10, "{id:?} names itself {named} times");
        // Every place is one of its own, every neighbour another country.
        let own: BTreeSet<String> = (world.st().provinces_of(&id.0))
            .map(|(p, _)| world.province_name(content, p).to_lowercase())
            .collect();
        for k in ["second", "poorest", "restive"] {
            let w = b.word(k).unwrap().to_lowercase();
            assert!(own.contains(&w) || own.len() == 1, "{id:?}: {k} is {w}");
        }
        assert_ne!(b.word("near"), b.word("next"), "{id:?}");
    }
}

/// What a mission wants sold is more than today and never out of sight, for every country.
#[test]
fn a_mission_asks_for_a_little_more_than_today() {
    let (content, world) = opening();
    let mut asked = 0;
    for (id, plan) in part_plans() {
        for f in &plan.focuses {
            for need in f.needs {
                if let FocusCondition::Sells(good, goal) = *need {
                    let today = world.focus_export_share(&id, good);
                    assert!(
                        (today + 2..=today + 5).contains(&goal),
                        "{} {}: {today} to {goal}",
                        id.0,
                        f.id
                    );
                    assert!(
                        f.text.contains(&format!("{goal} percent")),
                        "{}: {}",
                        id.0,
                        f.text
                    );
                    asked += 1;
                }
            }
        }
        // The goal stays where it was set.
        let b = brief(world, &id).unwrap();
        let mut later = world.clone();
        later.focus_daily(content, std::slice::from_ref(&id));
        let goal = |b: &FocusBrief| b.word("ore_goal").map(String::from);
        assert_eq!(goal(b), goal(brief(&later, &id).unwrap()));
    }
    assert!(asked >= 40, "{asked}");
}

/// Nothing asks for a building or a good that the country cannot have.
#[test]
fn what_a_part_promises_is_possible() {
    let (content, world) = opening();
    let table = eco_table();
    let mut wrong = vec![];
    for (id, plan) in part_plans() {
        let e = &world.st().economy;
        let coast = e.places_of(&id.0).any(|p| province_has_coast(&p.id));
        for f in &plan.focuses {
            for r in f.rewards() {
                let ok = match *r {
                    FocusReward::Site(kind, at, size) => {
                        let text = world.focus_reward_text(content, &id, r);
                        let _ = size;
                        !text.starts_with("No room")
                            && (at != FocusPlace::Coast || coast)
                            && table.kind(kind).is_some()
                    }
                    FocusReward::Method(kind, way) => {
                        let k = &table.kinds[table.kind(kind).unwrap()];
                        k.methods.iter().flatten().any(|m| m.name == way)
                            && e.places_of(&id.0)
                                .any(|p| p.building(table.kind(kind).unwrap()).is_some())
                    }
                    FocusReward::Investors(kind, _) => {
                        let k = table.kind(kind).unwrap();
                        e.places_of(&id.0).any(|p| p.building(k).is_some())
                    }
                    FocusReward::Duty(good, ..) | FocusReward::Reserve(good, _) => {
                        table.good(good).is_some()
                    }
                    _ => true,
                };
                if !ok {
                    wrong.push(format!("{} {}: {r:?}", id.0, f.id));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}: {wrong:#?}", wrong.len());
}

#[test]
fn a_coup_brings_other_work_and_keeps_what_was_done() {
    let (content, world) = opening();
    let mut turned = 0;
    for (id, plan) in part_plans() {
        let b = brief(world, &id).unwrap();
        let rule = b.module(FocusSlot::Government).unwrap();
        if !["rule_young", "rule_settled"].contains(&rule.key) {
            continue;
        }
        turned += 1;
        if turned % 12 != 0 {
            continue;
        }
        let mut world = world.clone();
        let first = rule.focuses[0].id;
        world.focus_complete(content, &id, first);
        world.focus_daily(content, std::slice::from_ref(&id));
        world
            .st_mut()
            .politics
            .countries
            .get_mut(&id)
            .unwrap()
            .regime = Regime::Military;
        world.focus_daily(content, std::slice::from_ref(&id));
        let now = brief(&world, &id).unwrap();
        assert_eq!(
            now.module(FocusSlot::Government).unwrap().key,
            "rule_strong"
        );
        let new = world.focus_plan(&id).unwrap();
        assert!(new.focus(first).is_some(), "what was finished stays");
        assert!(new.focus("gl_circle").is_some() && plan.focus("gl_circle").is_none());
        // And the elections that follow bring back a democracy, a young one this time.
        world
            .st_mut()
            .politics
            .countries
            .get_mut(&id)
            .unwrap()
            .regime = Regime::Presidential;
        world.focus_daily(content, std::slice::from_ref(&id));
        let now = brief(&world, &id).unwrap();
        assert_eq!(now.module(FocusSlot::Government).unwrap().key, "rule_young");
        assert!(world.focus_brief_sound(content, &id));
    }
    assert!(turned > 24);
}

#[test]
fn a_new_living_and_a_new_trouble_change_the_plan() {
    let (content, world) = opening();
    let mut world = world.clone();
    let id = (part_plans().map(|(id, _)| id))
        .find(|id| {
            let keys = keys(brief(&world, id).unwrap());
            !keys.contains(&"lives_oil") && !keys.contains(&"trouble_war")
        })
        .unwrap();
    // Nothing changed, so nothing is exchanged, whatever the day of the year.
    let before = brief(&world, &id).cloned();
    world.focus_review(content, &id, true);
    assert_eq!(brief(&world, &id).cloned(), before);
    // Oil is found, and most of what the country sells is oil from now on.
    let oil = eco_table().good("oil").unwrap();
    let land = world.st_mut().economy.lands.get_mut(&id.0).unwrap();
    land.exports[oil] = land.exports.iter().sum::<i64>() * 9;
    world.focus_review(content, &id, true);
    let keys = keys(brief(&world, &id).unwrap());
    assert!(
        keys.contains(&"lives_oil") && keys.contains(&"oil"),
        "{keys:?}"
    );
    assert!(world.focus_brief_sound(content, &id));
}

/// Old saves have no parts. They keep the shared plan they were played with.
#[test]
fn campaigns_without_parts_keep_the_old_plan() {
    let (content, world) = opening();
    let mut world = world.clone();
    let id = world.player.clone();
    let record = world.focus_record_mut(&id);
    record.brief = None;
    record.spirits.clear();
    world.nation_mut(&id).completed = vec!["home_schools".into(), "home_roads".into()];
    world.validate(content).unwrap();
    let plan = world.focus_plan(&id).unwrap();
    assert!(plan.focus("home_schools").is_some());
    world.focus_review(content, &id, true);
    assert!(brief(&world, &id).is_none());
}

// ---- Every choice costs something ------------------------------------------------------

type Weights = Vec<(&'static str, i64)>;
/// What a reward touches, by how much, and what it is worth in rough points. The measures are
/// those of the review of costly choices (#76); money for the thing itself counts apart.
fn parts_of(plan: &FocusPlan, reward: &FocusReward) -> Vec<(String, i64)> {
    use EffectKind as E;
    use FocusReward as R;
    let effect = |kind: E, v: i32, days: Option<u32>| -> (String, i64) {
        let v = i64::from(v);
        let span = days.map_or(6, |d| i64::from((d / 180).clamp(1, 6)));
        let points = match kind {
            E::Approval | E::Administration => v * 40,
            E::EliteSupport | E::Cash | E::Opinion => v * 10,
            E::LegislativeSupport => v * 20,
            E::EnergyCapacity | E::FoodCapacity | E::Prestige | E::RegionInfluence => v * 30,
            E::Influence => v * 5,
            E::Tension => -v * 10,
            E::Readiness => v * 8,
            E::Army | E::Navy | E::Air => v * 15,
            E::EnvoySlots => v * 200,
            E::InfluenceGain | E::Procurement | E::EnvoyEffect | E::Covert => v * span,
            E::Income => v * span * 2,
            E::PublicMood => v * span * 10,
            E::Combat | E::Research | E::Production => v * span * 3,
        };
        let what = match kind {
            E::Income | E::Cash => "treasury".into(),
            E::Influence | E::InfluenceGain => "influence".into(),
            k => format!("{k:?}"),
        };
        (what, points)
    };
    let one = |what: String, v: i32, unit: i64| vec![(what, i64::from(v) * unit)];
    match *reward {
        R::Gain(k, v) => vec![effect(k, v, None)],
        R::Toward(c, v) | R::Foothold(c, v) => one(format!("with {c}"), v, 10),
        R::World(v) => one("Opinion".into(), v, 60),
        R::Region(c, v) => one(format!("region {c}"), v, 30),
        R::Spirit(key) | R::EndSpirit(key) => {
            let s = plan.spirit(key).unwrap();
            let sign = if matches!(reward, R::Spirit(_)) {
                1
            } else {
                -1
            };
            (s.effects.iter())
                .map(|(k, v)| effect(*k, *v * sign, None))
                .collect()
        }
        R::Law(law) => {
            let d = law.definition();
            let mut out: Vec<_> = (GroupKind::ALL.iter().zip(d.stances))
                .map(|(g, v)| (format!("group {}", g.label()), i64::from(v) * 40))
                .collect();
            out.extend(d.effects.iter().map(|(k, v)| effect(*k, *v, None)));
            out.push(("Order".into(), i64::from(d.order) * 10));
            out.push(("Legitimacy".into(), i64::from(d.legitimacy) * 30));
            out
        }
        R::Factory(g) => one(format!("industry {g:?}"), 1, 60),
        R::Skill(g, v) => one(format!("skill {g:?}"), v, 10),
        R::Research(v) => one("science".into(), v, 2),
        R::Service(b, v) => one(format!("service {b:?}"), v, 10),
        R::Group(g, v) => one(format!("group {}", g.label()), v, 10),
        R::Wing(w, v) => one(format!("wing {w:?}"), v, 5),
        R::Party(v) => one("votes".into(), v, 5),
        R::Legitimacy(v) => one("Legitimacy".into(), v, 30),
        R::Unrest(v) => one("Order".into(), -v, 20),
        R::Loyalty(v) => one("loyalty".into(), v, 20),
        R::Succession(v) => one("succession".into(), v, 10),
        R::Infamy(v) => one("Opinion".into(), -v, 20),
        // The state pays for a site, and gets it: the bill and the work are both real.
        R::Site(kind, _, v) => vec![
            (format!("works {kind}"), i64::from(v) * 12),
            ("treasury".into(), -i64::from(v) * 10),
        ],
        R::Method(kind, _) => one(format!("works {kind}"), 1, 120),
        R::Reserve(good, days) => one(format!("store {good}"), days, 1),
        R::Duty(good, come, leave) => {
            vec![(format!("trade {good}"), i64::from(come.max(leave)) * 4)]
        }
        // Cash today, and a part of the profits gone for good.
        R::Investors(kind, v) => vec![
            ("treasury".into(), i64::from(v) * 3),
            (format!("profits {kind}"), -i64::from(v) * 2),
        ],
        R::Tech(k) => one(format!("technology {k}"), 1, 60),
        _ => vec![],
    }
}
fn list(
    plan: &FocusPlan,
    rewards: impl Iterator<Item = &'static FocusReward>,
) -> Vec<(String, i64)> {
    rewards.flat_map(|r| parts_of(plan, r)).collect()
}
/// What a government can need most.
fn needs() -> Vec<Weights> {
    let mut out: Vec<Weights> = vec![
        vec![],
        vec![("treasury", 5)],
        vec![("Approval", 4), ("votes", 6), ("PublicMood", 3)],
        vec![
            ("LegislativeSupport", 6),
            ("EliteSupport", 6),
            ("votes", 4),
            ("wing", 6),
        ],
        vec![("Legitimacy", 5)],
        vec![("Order", 6), ("Security", 3)],
        vec![("Administration", 6), ("influence", 4)],
        vec![("Prestige", 4), ("Opinion", 4), ("with", 4), ("region", 4)],
        vec![
            ("Tension", 6),
            ("Readiness", 6),
            ("Navy", 4),
            ("Air", 4),
            ("Army", 4),
        ],
        vec![("loyalty", 6), ("succession", 6)],
        vec![
            ("EnergyCapacity", 5),
            ("FoodCapacity", 5),
            ("industry", 4),
            ("store", 4),
        ],
    ];
    out.extend(GroupKind::ALL.iter().map(|g| vec![(g.label(), 5)]));
    out
}
/// The answer that is best whatever a government needs, if there is one.
fn champion(answers: &[(String, Vec<(String, i64)>)]) -> Option<String> {
    let mut best: Option<usize> = None;
    for need in needs() {
        let weight = |what: &str| {
            let (kind, name) = what.split_once(' ').unwrap_or((what, ""));
            (need.iter())
                .find(|(k, _)| *k == what || *k == kind || *k == name)
                .map_or(1, |w| w.1)
        };
        let value = |parts: &[(String, i64)]| -> i64 {
            parts.iter().map(|(what, v)| v * weight(what)).sum()
        };
        let values: Vec<i64> = answers.iter().map(|a| value(&a.1)).collect();
        let top = values.iter().max().copied()?;
        let now = values.iter().position(|v| *v == top);
        if values.iter().filter(|v| **v == top).count() > 1 || best.is_some() && best != now {
            return None;
        }
        best = now;
    }
    best.map(|i| answers[i].0.clone())
}
#[test]
fn every_choice_in_a_part_has_a_price() {
    let mut free = BTreeSet::new();
    let mut easy = BTreeMap::new();
    for (_, plan) in part_plans() {
        for f in plan.focuses.iter().filter(|f| !f.is_mission()) {
            let rivals = plan.rivals(f.id);
            let mine = list(plan, f.rewards());
            if rivals.is_empty() {
                let money = |w: &str| w == "treasury" || w == "influence";
                let bill: i64 = (mine.iter())
                    .filter(|(w, v)| *v < 0 && money(w))
                    .map(|p| p.1)
                    .sum();
                let hurts = mine.iter().any(|(w, v)| *v < 0 && !money(w));
                if !hurts && bill > -100 {
                    free.insert(f.id);
                }
                continue;
            }
            let mut answers = vec![(f.id.to_string(), mine)];
            for r in rivals.iter().filter_map(|r| plan.focus(r)) {
                answers.push((r.id.to_string(), list(plan, r.rewards())));
            }
            if let Some(best) = champion(&answers) {
                easy.insert(f.id.to_string(), best);
            }
        }
        for l in plan.tree.all_letters() {
            let answers: Vec<_> = (l.answers.iter())
                .map(|(label, rewards)| (label.to_string(), list(plan, rewards.iter())))
                .collect();
            if let Some(best) = champion(&answers) {
                easy.insert(l.key.to_string(), best);
            }
        }
    }
    assert!(free.is_empty(), "these cost nothing: {free:?}");
    assert!(easy.is_empty(), "one answer is always best: {easy:#?}");
}
