//! Stories in a running campaign: pace, causes, choices, saves and replay.
use sim_core::*;
use std::collections::{BTreeMap, BTreeSet};

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn state(world: &World) -> &StrategyState {
    world.strategy.as_ref().unwrap()
}
fn answer(decision: u64, option: usize) -> StrategyAction {
    StrategyAction::ResolveDecision { decision, option }
}
fn story(event: &str) -> Option<(&str, &str)> {
    event.strip_prefix("story:")?.split_once(':')
}
/// Disasters and epidemics ask apart from the pace of stories.
fn nature(event: &str) -> bool {
    let event = event.strip_prefix("wait:").unwrap_or(event);
    event.starts_with("shock:") || event.starts_with("fever:")
}
/// Plays on until a card lies on the desk.
fn await_card(world: &mut World, content: &Content, days: u32) {
    let quiet = |w: &World| state(w).decisions.iter().all(|d| d.waits());
    let days = DaySpan::new(days.min(3660));
    world.advance_while(content, days, quiet).unwrap();
}
/// Answers every open card with something the government can afford, by turns.
fn settle(world: &mut World, content: &Content) -> Vec<PendingDecision> {
    let open = state(world).decisions.clone();
    for d in &open {
        let card = world
            .decision_card(content, d)
            .expect("a card for every decision");
        // Relief has five answers where the press is not free.
        let most = if nature(&d.event) { 5 } else { 4 };
        assert!((2..=most).contains(&card.options.len()), "{}", d.event);
        let legal: Vec<_> = (card.options.iter())
            .filter(|o| {
                world
                    .strategy_quote(content, &world.player, &answer(d.id, o.index))
                    .is_ok()
            })
            .collect();
        assert!(!legal.is_empty(), "{}: nothing affordable", d.event);
        let pick = legal[(d.id as usize / 7) % legal.len()].index;
        let action = answer(d.id, pick);
        world.issue(content, Action::Strategy { action }).unwrap();
    }
    open
}

#[test]
fn thirty_years_of_cards_keep_their_pace_and_their_variety() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id("CUB"), 2000).unwrap();
    // Day of each card, and whether it is about a disaster or an epidemic.
    let mut days: Vec<(u32, bool)> = vec![];
    let mut chapters: Vec<u32> = vec![];
    let mut last: BTreeMap<String, u32> = BTreeMap::new();
    let mut decades: [BTreeSet<String>; 3] = Default::default();
    let mut saved = false;
    // The first situation ends about a month after the answer, whatever the pace.
    let opening = state(&world).decisions[0].event.clone();
    let opening = &opening[..=opening.rfind(':').unwrap()];
    while world.day.units() < 30 * 365 {
        let left = 30 * 365 - world.day.units();
        await_card(&mut world, &content, left);
        if state(&world).decisions.is_empty() {
            continue;
        }
        // Once, in the middle of a story, the campaign is saved, loaded and compared.
        let middle = (state(&world).stories.nations[&world.player].runs.iter())
            .any(|r| r.chapter > 0 && state(&world).decisions[0].event.contains(&r.chain));
        if middle && !saved {
            saved = true;
            let bytes = persistence::encode(&world, &content).unwrap();
            let mut copy = persistence::decode(&bytes, &content).unwrap();
            assert_eq!(copy, world);
            let mut original = world.clone();
            for w in [&mut copy, &mut original] {
                settle(w, &content);
                w.advance(&content, DaySpan::new(40)).unwrap();
            }
            assert_eq!(copy.hash(), original.hash());
        }
        for d in settle(&mut world, &content) {
            let day = d.day.units();
            if d.waits() {
                decades[(day / 3650).min(2) as usize].insert(d.event);
                continue;
            }
            // Nature has its own limit and does not hold up a story.
            let emergency = nature(&d.event);
            // The chapters of a storyline do not wait for the yearly limit, and count towards
            // it for everybody else.
            let line = story(&d.event)
                .is_some_and(|(chain, _)| ["line_", "deed_"].iter().any(|k| chain.starts_with(k)));
            let before =
                (days.iter().rev().find(|x| !x.1).map(|x| x.0)).max(chapters.last().copied());
            if let Some(gap) = before.filter(|_| !emergency).map(|x| day - x) {
                // Dated occasions of the pack may fall close to another card.
                let ending = d.event.starts_with(opening) && gap >= 30;
                assert!(
                    gap >= if line { 7 } else { STORY_GAP } || ending || story(&d.event).is_none(),
                    "{}: {gap}",
                    d.event
                );
            }
            if line {
                chapters.push(day);
            } else {
                days.push((day, emergency));
            }
            if let Some(before) = last.insert(d.event.clone(), day) {
                assert!(
                    day - before >= 5 * 365,
                    "{} after {} days",
                    d.event,
                    day - before
                );
            }
            decades[(day / 3650).min(2) as usize].insert(d.event);
        }
    }
    world.validate(&content).unwrap();
    assert!(saved, "no story had a second chapter");
    for (i, (from, _)) in days.iter().enumerate() {
        let year = || days[i..].iter().take_while(|d| d.0 < from + 365);
        let urgent = year().filter(|d| d.1).count();
        let paced = year().count() - urgent;
        // Four, and in the first years a dated occasion on top.
        let early = usize::from(*from < 5 * 365);
        assert!(
            paced <= STORY_YEARLY + early,
            "{paced} cards in the year after day {from}"
        );
        // A disaster does not wait for its turn, but a year full of them would drown the rest.
        assert!(
            urgent <= 3,
            "{urgent} emergencies in the year after day {from}"
        );
    }
    assert!(!chapters.is_empty(), "nothing in thirty years had a story");
    for (i, from) in chapters.iter().enumerate() {
        let year = chapters[i..]
            .iter()
            .take_while(|d| **d < from + 365)
            .count();
        assert!(year <= 5, "{year} chapters in the year after day {from}");
    }
    for (i, d) in decades.iter().enumerate() {
        assert!(
            d.len() >= 15,
            "decade {}: {} different cards",
            i + 1,
            d.len()
        );
    }
    let all: BTreeSet<_> = decades.iter().flatten().collect();
    assert!(
        all.len() >= 60,
        "{} different cards in thirty years",
        all.len()
    );
}

/// In India and China something strikes every few weeks. It must not fill the desk, nor
/// keep stories away.
#[test]
fn thirty_years_in_a_giant_country_belong_to_its_stories() {
    let content = Content::grand_strategy_bundled().unwrap();
    std::thread::scope(|s| {
        for (code, seed) in [("IND", 7), ("CHN", 2000)] {
            let content = &content;
            s.spawn(move || {
                let mut world = World::new(content, id(code), seed).unwrap();
                let (mut stories, mut others) = (0, 0);
                let mut asked: Vec<(u32, u8)> = vec![];
                let mut waited = BTreeSet::new();
                while world.day.units() < 30 * 365 {
                    let left = 30 * 365 - world.day.units();
                    // A waiting paper lapses after 30 days, so look at the desk more often.
                    await_card(&mut world, content, left.min(20));
                    let shocks = &state(&world).shocks;
                    for d in &state(&world).decisions {
                        if d.waits() {
                            waited.insert(d.event.clone());
                            continue;
                        }
                        let struck = (d.event.strip_prefix("shock:"))
                            .and_then(|n| shocks.disaster(n.parse().unwrap()));
                        if let Some(struck) = struck {
                            assert!(struck.answer.is_none());
                            asked.push((d.day.units(), struck.size));
                        } else if nature(&d.event) {
                            let always = d.event.ends_with(":full");
                            asked.push((d.day.units(), if always { 5 } else { 0 }));
                        } else if story(&d.event).is_some() {
                            stories += 1;
                        } else {
                            others += 1;
                        }
                    }
                    settle(&mut world, content);
                }
                world.validate(content).unwrap();
                let shown = format!(
                    "{code}: {stories} stories, {others} others, {} waited, {asked:?}",
                    waited.len()
                );
                println!("{shown}");
                // As many as a middle-sized country is told, and most of the desk.
                assert!(stories >= 55, "{shown}");
                assert!(asked.len() * 3 <= stories + others, "{shown}");
                // The rest still came to the player, as papers that wait.
                assert!(waited.len() >= 50, "{shown}");
                // Nothing but a catastrophe or full hospitals goes beyond the limit.
                for (i, (day, size)) in asked.iter().enumerate() {
                    let year = asked[..i].iter().filter(|(d, _)| day - d < 365).count();
                    assert!(*size == 5 || year < CALLS_A_YEAR, "{shown}");
                }
            });
        }
    });
}

#[test]
fn computer_governments_live_through_stories_and_campaigns_differ() {
    let content = Content::grand_strategy_bundled().unwrap();
    let told = |seed: u64| {
        let mut world = World::new(&content, id("DEU"), seed).unwrap();
        world.advance(&content, DaySpan::new(1100)).unwrap();
        world.validate(&content).unwrap();
        state(&world).stories.clone()
    };
    let (a, b) = (told(1), told(2));
    let begun = |s: &StoryState| -> BTreeSet<(CountryId, String, CampaignDay)> {
        (s.nations.iter())
            .flat_map(|(c, l)| {
                let runs = l.runs.iter().map(|r| (c.clone(), r.chain.clone(), r.since));
                runs.collect::<Vec<_>>()
            })
            .collect()
    };
    assert!(begun(&a).len() >= 10, "{}", begun(&a).len());
    let (first, second) = (begun(&a), begun(&b));
    let same: Vec<_> = first.intersection(&second).collect();
    // Each government has one day a month on which a story may begin, and few stories to
    // choose from, so with eighteen of them one or two pairs fall together by chance.
    let all = first.len();
    assert!(
        same.len() * 8 <= all,
        "{} of {all} began on the same day twice: {same:?}",
        same.len()
    );
    let answered = |s: &StoryState| s.nations.values().filter(|l| !l.marks.is_empty()).count();
    assert!(answered(&a) >= 5, "{}", answered(&a));
    // Governments of different character do not all answer alike.
    let events: BTreeSet<_> = a.nations.values().flat_map(|l| l.met.keys()).collect();
    assert!(events.len() >= 5, "{events:?}");
}

#[test]
fn silence_has_an_answer_and_a_story_replays_exactly() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id("IND"), 7).unwrap();
    let open = loop {
        await_card(&mut world, &content, 1500);
        let first = state(&world).decisions.first().cloned();
        match first {
            Some(d) if story(&d.event).is_some() => break d,
            Some(_) => drop(settle(&mut world, &content)),
            None => assert!(world.day.units() < 1500, "no story began in four years"),
        }
    };
    let card = world.decision_card(&content, &open).unwrap();
    let silent = card.options.iter().find(|o| o.silent).unwrap();
    // The answer that comes of itself never costs money or influence.
    let order = answer(open.id, silent.index);
    let quote = world
        .strategy_quote(&content, &world.player, &order)
        .unwrap();
    assert_eq!((quote.influence, quote.cash), (0, Money(0)));
    assert!(card.options.iter().all(|o| !o.summary().is_empty()));
    // An answer the system of rule does not offer changes nothing.
    let before = world.hash();
    let bad = answer(open.id, 9);
    assert!(
        world
            .issue(&content, Action::Strategy { action: bad })
            .is_err()
    );
    assert_eq!(world.hash(), before);
    let chain = story(&open.event).unwrap().0.to_string();
    let wait = open.expires.units() - world.day.units() + 1;
    world.advance(&content, DaySpan::new(wait)).unwrap();
    assert!(state(&world).decisions.iter().all(|d| d.id != open.id));
    let ledger = &state(&world).stories.nations[&world.player];
    let moved = ledger.ended.contains_key(&chain)
        || ledger
            .runs
            .iter()
            .any(|r| r.chain == chain && r.chapter == 1);
    assert!(moved, "{chain} is stuck");
    assert_eq!(persistence::replay(&world, &content).unwrap(), world);
}

#[test]
fn campaigns_without_the_strategy_layer_have_no_stories() {
    let content = Content::bundled().unwrap();
    let mut world = World::new(&content, id("USA"), 1).unwrap();
    world.advance(&content, DaySpan::new(40)).unwrap();
    assert!(world.strategy.is_none());
    let card = PendingDecision {
        id: 1,
        event: "story:gbr_rail:cracks".into(),
        day: world.day,
        expires: world.day,
        cause: None,
    };
    assert!(world.decision_card(&content, &card).is_none());
}

#[test]
fn a_save_without_stories_still_loads() {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("FRA"), 3).unwrap();
    let mut saved = serde_json::to_value(state(&world)).unwrap();
    assert!(saved.as_object_mut().unwrap().remove("stories").is_some());
    let old: StrategyState = serde_json::from_value(saved).unwrap();
    assert_eq!(old.stories, StoryState::default());
}

/// What an idle government is shown in ten years: the titles of the cards it answered.
fn ten_years(content: &Content, code: &str, seed: u64) -> BTreeSet<String> {
    let mut world = World::new(content, id(code), seed).unwrap();
    let mut titles = BTreeSet::new();
    while world.day.units() < 3650 {
        let left = 3650 - world.day.units();
        await_card(&mut world, content, left);
        for d in &state(&world).decisions {
            titles.insert(world.decision_card(content, d).unwrap().title);
        }
        settle(&mut world, content);
    }
    titles
}

/// Every country used to be told much the same stories. One campaign can draw many shared
/// cards by chance, so three are counted together.
#[test]
fn ten_years_read_differently_in_different_countries() {
    let content = Content::grand_strategy_bundled().unwrap();
    let codes = ["PAK", "SAU", "POL", "GBR"];
    let told = [2000, 2001, 2002].map(|seed| {
        std::thread::scope(|s| {
            let content = &content;
            codes
                .map(|c| s.spawn(move || ten_years(content, c, seed)))
                .map(|run| run.join().unwrap())
        })
    });
    for i in 0..codes.len() {
        for one in &told {
            assert!(one[i].len() >= 15, "{}: {:#?}", codes[i], one[i]);
        }
        for j in i + 1..codes.len() {
            let shared: Vec<Vec<_>> = (told.iter())
                .map(|one| one[i].intersection(&one[j]).collect())
                .collect();
            let least: usize = (told.iter())
                .map(|one| one[i].len().min(one[j].len()))
                .sum();
            assert!(
                shared.iter().map(Vec::len).sum::<usize>() * 2 < least,
                "{} and {}: {shared:#?}",
                codes[i],
                codes[j]
            );
        }
    }
}

/// A government finishes one focus and nothing else, then answers every card with `pick`.
fn storyline(content: &Content, code: &str, focus: &str, seed: u64, pick: usize) -> World {
    campaign(content, code, focus, (seed, pick), over)
}
/// The same, but only until a story has got as far as `done`.
fn campaign(
    content: &Content,
    code: &str,
    focus: &str,
    (seed, pick): (u64, usize),
    done: fn(&StoryRecord) -> bool,
) -> World {
    let mut world = World::new(content, id(code), seed).unwrap();
    let action = StrategyAction::StartAgenda {
        agenda: focus.into(),
    };
    world.issue(content, Action::Strategy { action }).unwrap();
    while world.day.units() < 1000 && !world.story_records(content).iter().any(done) {
        let left = 1000 - world.day.units();
        await_card(&mut world, content, left);
        for d in state(&world).decisions.clone() {
            let card = world.decision_card(content, &d).unwrap();
            let fits = |o: &&StoryOption| {
                (world.strategy_quote(content, &world.player, &answer(d.id, o.index))).is_ok()
            };
            let wanted = card.options.get(pick).filter(fits);
            let option = wanted.unwrap_or(card.options.iter().find(|o| o.silent).unwrap());
            let action = answer(d.id, option.index);
            world.issue(content, Action::Strategy { action }).unwrap();
        }
    }
    world
}
fn over(r: &StoryRecord) -> bool {
    r.storyline && r.ended.is_some()
}

#[test]
fn a_policy_sets_off_a_storyline_that_can_be_told_from_cause_to_aftermath() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut told = BTreeSet::new();
    // Parliaments, a kingdom and single parties; rich, poor and in between.
    let campaigns = [
        ("GBR", "growth_compact", 0),
        ("ZAF", "growth_compact", 2),
        ("SAU", "growth_compact", 1),
        ("CUB", "open_government", 0),
        ("IND", "open_government", 1),
        ("POL", "foreign_service", 2),
    ];
    for (code, focus, pick) in campaigns {
        let world = storyline(&content, code, focus, 2000, pick);
        let record = (world.story_records(&content).into_iter().find(over))
            .unwrap_or_else(|| panic!("{code}, {focus}: no storyline ended"));
        let [cause, rest @ ..] = &record.moments[..] else {
            panic!("nothing is told");
        };
        // The cause is what the player did, under the name it has in this country.
        let name = focus_plan(&world.player)
            .unwrap()
            .focus(focus)
            .unwrap()
            .name;
        assert!(cause.cause && cause.title == name, "{cause:?}");
        assert_eq!(
            world.focus_finished_on(&world.player, focus),
            Some(cause.day)
        );
        // Beginning, one or two turns, climax, aftermath, all within two and a half years.
        assert!((4..=5).contains(&rest.len()), "{code}: {rest:?}");
        let whole: String = rest.iter().map(|m| m.text.clone()).collect();
        assert!(rest.iter().all(|m| !m.cause && m.text.ends_with('.')));
        assert!(!whole.contains(['{', '}']), "{whole}");
        let days: Vec<_> = record.moments.iter().map(|m| m.day.units()).collect();
        assert!(days.is_sorted(), "{days:?}");
        assert!(days[days.len() - 1] - days[0] <= 900, "{days:?}");
        told.insert(whole);
        world.validate(&content).unwrap();
        let bytes = persistence::encode(&world, &content).unwrap();
        assert_eq!(persistence::decode(&bytes, &content).unwrap(), world);
        // One replay is enough to show that answers, marks and names come back the same.
        if told.len() == 1 {
            assert_eq!(persistence::replay(&world, &content).unwrap(), world);
        }
    }
    assert_eq!(told.len(), campaigns.len(), "every campaign tells its own");
}

#[test]
fn a_government_without_a_plan_meets_storylines_out_of_its_situation() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut causes = BTreeSet::new();
    // A kingdom, a single party, officers, a rich democracy and a poorer one.
    for code in ["SAU", "CUB", "MMR", "JPN", "BRA"] {
        let mut world = World::new(&content, id(code), 2000).unwrap();
        let told = |w: &World| w.story_records(&content).into_iter().find(over);
        while world.day.units() < 900 && told(&world).is_none() {
            let left = 900 - world.day.units();
            await_card(&mut world, &content, left);
            settle(&mut world, &content);
        }
        assert!(
            world
                .focus_record(&id(code))
                .is_none_or(|r| r.finished.is_empty())
        );
        let record = told(&world).unwrap_or_else(|| panic!("{code}: no storyline"));
        let cause = &record.moments[0];
        assert!(cause.cause && cause.text.ends_with('.'), "{cause:?}");
        // It had lasted for a while when the first answer was asked for.
        assert!(record.moments[1].day.units() >= cause.day.units() + 90);
        causes.insert(cause.title.clone());
        world.validate(&content).unwrap();
        let bytes = persistence::encode(&world, &content).unwrap();
        assert_eq!(persistence::decode(&bytes, &content).unwrap(), world);
    }
    assert!(causes.len() >= 3, "{causes:?}");
}

#[test]
fn each_chapter_says_what_led_to_it() {
    let content = Content::grand_strategy_bundled().unwrap();
    for code in ["GBR", "CUB"] {
        let mut world = World::new(&content, id(code), 2000).unwrap();
        let action = StrategyAction::StartAgenda {
            agenda: "growth_compact".into(),
        };
        world.issue(&content, Action::Strategy { action }).unwrap();
        let mut lengths = vec![];
        while world.day.units() < 1000 {
            let left = 1000 - world.day.units();
            await_card(&mut world, &content, left);
            for d in &state(&world).decisions {
                let card = world.decision_card(&content, d).unwrap();
                if let Some(act) = card.act {
                    assert!(card.so_far[0].cause, "{:?}", card.so_far);
                    lengths.push((act, card.so_far.len()));
                }
            }
            settle(&mut world, &content);
        }
        // A second storyline can follow the first. Each begins with the deed alone and
        // grows by one line a card.
        let starts = |w: &&[(StoryAct, usize)]| w[0].0 == StoryAct::Opening;
        let tales: Vec<_> = (lengths.chunk_by(|_, b| b.0 != StoryAct::Opening)).collect();
        assert!(!tales.is_empty() && tales.iter().all(starts), "{code}");
        for tale in &tales {
            assert!(
                tale.iter().map(|t| t.1).eq(1..=tale.len()),
                "{code}: {lengths:?}"
            );
        }
        assert!(tales[0].len() >= 4, "{code}: {lengths:?}");
        for tale in &tales[..tales.len() - 1] {
            assert_eq!(tale.last().unwrap().0, StoryAct::Aftermath, "{code}");
        }
        let first = tales[0].last().unwrap().0;
        assert_eq!(first, StoryAct::Aftermath, "{code}: {lengths:?}");
    }
}

/// The same policy in the same country does not always lead to the same town.
#[test]
fn two_campaigns_of_one_country_tell_a_storyline_about_different_places() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut casts = BTreeSet::new();
    for seed in 0..6 {
        let world = campaign(&content, "BRA", "growth_compact", (seed, 2), |r| {
            r.storyline
        });
        let told = &state(&world).stories.nations[&world.player];
        let running = told.runs.iter().find_map(|r| r.cast.as_ref());
        let cast = running.expect("a storyline that has begun");
        casts.insert(format!("{cast:?}"));
    }
    assert!(casts.len() >= 3, "{casts:?}");
}
