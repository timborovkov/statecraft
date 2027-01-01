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
        assert_eq!(keys.len(), 7, "{id:?}: {keys:?}");
        for slot in FocusSlot::ALL.iter().copied() {
            assert!(b.module(slot).is_some(), "{id:?} has no {slot:?}");
        }
        for k in &keys {
            *used.entry(k).or_default() += 1;
        }
        let crossed = (plan.focuses.iter()).filter(|f| f.id.starts_with("x_"));
        met += usize::from(crossed.count() > 0);
        assert!(
            (50..=70).contains(&plan.focuses.len()),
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
    // No two countries play the same parts, and no part is written for nobody.
    assert!(alike.is_empty(), "{alike:?}");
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

/// A part that comes years later asks for more than the country has then, and one that stays
/// keeps the goal it was given.
#[test]
fn a_new_part_sets_its_own_goals_and_an_old_one_keeps_them() {
    let (content, world) = opening();
    let id = CountryId("TCD".into());
    let ground = world.focus_ground(content, &id).unwrap();
    let mut words: BTreeMap<String, String> = (world.focus_words(content, &id, &ground, None, &[]))
        .into_iter()
        .collect();
    for (key, _) in FOCUS_WORDS.iter().filter(|w| w.0.ends_with("_goal")) {
        words.insert((*key).into(), "7777".into());
    }
    let mut seen = 0;
    for part in focus_modules() {
        let texts: String = part.focuses.iter().map(|f| f.text).collect();
        for with in [false, true] {
            let had = if with { vec![part.key.into()] } else { vec![] };
            let now = FocusBrief::new(had, words.clone());
            let next = world.focus_words(content, &id, &ground, Some(&now), &[part.key]);
            for (key, _) in FOCUS_WORDS.iter().filter(|w| w.0.ends_with("_goal")) {
                if texts.contains(&format!("{{{key}}}")) {
                    assert_eq!(next[*key] == "7777", with, "{} {key}", part.key);
                    seen += 1;
                }
            }
        }
    }
    assert!(seen >= 20, "{seen}");
}

/// What a mission wants sold is more than today and never out of sight, for every country.
#[test]
fn a_mission_asks_for_a_little_more_than_today() {
    let (content, world) = opening();
    let mut asked = 0;
    for (id, plan) in part_plans() {
        for f in &plan.focuses {
            let ways = f.needs.iter().flat_map(|c| match c {
                FocusCondition::Any(list) => list.iter(),
                one => std::slice::from_ref(one).iter(),
            });
            for need in ways {
                let (today, goal, reach) = match *need {
                    FocusCondition::Sells(g, n) => (world.focus_export_share(&id, g), n, 1..=4),
                    FocusCondition::Makes(g, n) => {
                        let now = world.focus_home_share(&id, g);
                        (now, n, 5..=(now / 8).clamp(5, 20).max(now / 25))
                    }
                    FocusCondition::Runs(k, n) => {
                        let now = world.focus_staff(&id, k);
                        (now, n, 1..=1.max(now / 4))
                    }
                    _ => continue,
                };
                let who = format!("{} {}", id.0, f.id);
                assert!(reach.contains(&(goal - today)), "{who}: {today} to {goal}");
                assert!(f.text.contains(&goal.to_string()), "{who}: {}", f.text);
                asked += 1;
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

/// A mission that is done before it begins is none.
#[test]
fn no_mission_is_over_on_the_first_day() {
    let (content, world) = opening();
    let mut over = BTreeMap::<&str, Vec<String>>::new();
    for (id, plan) in part_plans() {
        for f in plan.focuses.iter().filter(|f| f.is_mission()) {
            let met = |c| world.focus_check(content, &id, c).met;
            if f.needs.iter().all(met) {
                over.entry(f.id).or_default().push(id.0.clone());
            }
        }
    }
    assert!(over.is_empty(), "{over:#?}");
}

/// What a mission asks for instead is set once: it does not run away from a country that grows.
#[test]
fn a_raised_goal_is_said_and_stays() {
    let (content, world) = opening();
    let said = "This much is reached already";
    let mut raised = 0;
    let mut grown = world.clone();
    for (id, plan) in part_plans() {
        grown.nation_mut(&id).prestige += 20;
        let brief = world.focus_record(&id).unwrap().brief.clone().unwrap();
        let mut next = brief.clone();
        grown.focus_set_further(content, &id, &mut next, Some(&brief));
        assert_eq!(next, brief, "{id:?}");
        raised += plan
            .focuses
            .iter()
            .filter(|f| f.text.contains(said))
            .count();
    }
    assert!(raised > 50, "{raised} missions");
}

/// Money is a share of output. In a small state too it is more than a zero on a card, and what
/// is promised for every year is what arrives.
#[test]
fn money_means_something_in_every_country() {
    let (content, world) = opening();
    let mut world = world.clone();
    let ids: Vec<CountryId> = content.countries.iter().map(|c| c.id.clone()).collect();
    for id in &ids {
        for kind in [EffectKind::Income, EffectKind::Cash] {
            for amount in [-20, -4, 7] {
                let effect = Effect {
                    kind,
                    amount,
                    days: None,
                    target: None,
                };
                let text = world.effect_text(content, id, &effect);
                let gift = kind == EffectKind::Cash && amount > 0;
                assert!(gift || !text.contains("$0"), "{id:?}: {text}");
            }
        }
        // Twenty gifts of a small share each are worth what one of the whole is.
        let before = world.strategy_income(content, id).0;
        for n in 0..20 {
            let source = format!("Gift {n}");
            world
                .nation_mut(id)
                .set_modifier(&source, EffectKind::Income, 1);
        }
        let more = world.strategy_income(content, id).0 - before;
        let whole = world.bps(content, id, 20);
        assert!(
            (whole - 1..=whole + 1).contains(&more),
            "{id:?}: {more} {whole}"
        );
    }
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
                    FocusReward::Site(kind, at, _) => {
                        let text = world.focus_reward_text(content, &id, r);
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

/// Every government with a plan written for it alone, on the first day.
fn written() -> impl Iterator<Item = CountryId> {
    focus_trees().iter().map(|t| CountryId(t.country.into()))
}
fn rule_as(world: &mut World, id: &CountryId, regime: Regime) {
    let all = &mut world.st_mut().politics.countries;
    all.get_mut(id).unwrap().regime = regime;
}

/// A plan written for one country is no exception: when the country changes, it gets the same
/// parts as everybody else, and gives them back when it changes again.
#[test]
fn a_written_plan_changes_with_its_country_too() {
    let (content, first) = opening();
    for id in written() {
        let b = brief(first, &id).expect("a brief");
        assert!(b.sound(content, &id), "{id:?}");
        assert_eq!(b.modules().count(), 0, "{id:?} begins as it was written");
        assert!(std::ptr::eq(
            first.focus_plan(&id).unwrap(),
            focus_plan(&id).unwrap()
        ));
        let mut world = first.clone();
        world.focus_review(content, &id, true);
        assert_eq!(brief(&world, &id), Some(b), "{id:?}: nothing has changed");
        let old = world.politics_of(&id).unwrap().regime.clone();
        let (new, key) = if b.told().any(|k| k == "rule_strong") {
            (Regime::Presidential, "rule_young")
        } else {
            (Regime::Military, "rule_strong")
        };
        rule_as(&mut world, &id, new);
        world.focus_review(content, &id, true);
        assert_eq!(keys(brief(&world, &id).unwrap()), [key], "{id:?}");
        let plan = world.focus_plan(&id).unwrap();
        let part = focus_module(key).unwrap();
        for f in &plan.focuses {
            for k in f.all.iter().chain(f.any).chain(f.lost) {
                assert!(plan.focus(k).is_some(), "{id:?} {}: {k}", f.id);
            }
            for text in [f.name, f.text] {
                assert!(!text.contains(['{', '}', '@']), "{id:?} {}: {text}", f.id);
            }
        }
        let open = |f: &NationalFocus| {
            !matches!(
                world.focus_status(content, &id, f.id),
                FocusStatus::Closed(_)
            )
        };
        assert!(part.focuses.iter().all(|f| plan.focus(f.id).is_some()));
        assert!(part.focuses.iter().any(open), "{id:?}: nothing to do");
        let done = part.focuses[0].id;
        world.focus_complete(content, &id, done);
        rule_as(&mut world, &id, old);
        world.focus_review(content, &id, true);
        let now = brief(&world, &id).unwrap();
        // Elections that come back are young, whatever they were before.
        let back = keys(now);
        assert!(
            back.is_empty() || back == ["rule_young"],
            "{id:?}: {back:?}"
        );
        assert!(world.focus_plan(&id).unwrap().focus(done).is_some());
        assert!(now.sound(content, &id), "{id:?}");
        world.validate(content).unwrap();
    }
}
/// A quarrel that nobody knew in 2000 brings its part to every plan.
#[test]
fn a_new_trouble_reaches_written_plans() {
    let (content, first) = opening();
    let mut reached = 0;
    for id in written() {
        if brief(first, &id)
            .unwrap()
            .told()
            .any(|k| k == "trouble_rival")
        {
            continue;
        }
        let mut world = first.clone();
        let near = world.focus_ground(content, &id).unwrap().near;
        let Some(other) = near.first().map(|c| CountryId(c.clone())) else {
            continue;
        };
        world.st_mut().shift_opinion(&id, &other, -200);
        world.focus_review(content, &id, true);
        let keys = keys(brief(&world, &id).unwrap());
        assert_eq!(keys, ["trouble_rival"], "{id:?}");
        reached += 1;
    }
    assert!(reached >= 10, "{reached}");
}

/// Nothing about the choice needs an entry in a table: provinces, people and money are enough,
/// so a country that comes into being during a campaign can have parts as well.
#[test]
fn parts_can_be_chosen_from_the_campaign_alone() {
    let (content, world) = opening();
    let mut same = [0; 4];
    let mut all = 0;
    for id in content.countries.iter().map(|c| c.id.clone()) {
        let live = world.focus_ground_live(content, &id).expect("a ground");
        let b = (world.focus_fitting_parts(content, &id, &live, None)).expect("parts");
        assert_eq!(b.modules().count(), 7, "{id:?}: {b:?}");
        assert!(b.sound(content, &id), "{id:?}: {b:?}");
        // The same parts make a whole plan for a country that no table has heard of.
        let plan = b.plan(&CountryId("NEW".into()));
        assert!(plan.focuses.len() >= 48, "{id:?}: {}", plan.focuses.len());
        for f in &plan.focuses {
            let links = f.all.iter().chain(f.any).chain(f.lost);
            assert!(
                links.into_iter().all(|k| plan.focus(k).is_some()),
                "{}",
                f.id
            );
        }
        if focus_trees().iter().any(|t| t.country == id.0) {
            continue;
        }
        let known = world.focus_ground(content, &id).unwrap();
        all += 1;
        for (i, equal) in [
            live.area == known.area,
            live.wealth == known.wealth,
            live.otherwise == known.otherwise,
            live.near.is_empty() == known.near.is_empty(),
        ]
        .into_iter()
        .enumerate()
        {
            same[i] += usize::from(equal);
        }
    }
    // What is read from the campaign agrees with the tables nearly everywhere.
    println!("{same:?} of {all}");
    assert!(
        same.iter().all(|n| n * 100 >= all * 85),
        "{same:?} of {all}"
    );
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

#[test]
fn every_choice_in_a_part_has_a_price() {
    let mut free = BTreeSet::new();
    let mut easy = BTreeSet::new();
    let large = focus_trees().iter().filter_map(|t| {
        let id = CountryId(t.country.into());
        focus_plan(&id).filter(|p| p.is_large()).map(|p| (id, p))
    });
    // What the trunk costs in a written plan is set where all its focuses are weighed (#76).
    let trunk = |f: &str| opening().0.strategy.as_ref().unwrap().agenda(f).is_some();
    for (_, plan) in part_plans().chain(large) {
        let shared = |f: &str| plan.is_large() && trunk(f);
        let (nothing, always) = tradeoffs::faults_of_plan(plan, shared);
        free.extend(nothing);
        easy.extend(always);
    }
    assert!(free.is_empty(), "these cost nothing: {free:?}");
    assert!(easy.is_empty(), "one answer is always best: {easy:#?}");
}
