use super::*;

/// Storylines a country can meet at the least.
const FITTING: usize = 6;
/// Storylines that the opening situation alone can begin in every country.
const STIRRED: usize = 3;
const RULES: [Rule; 6] = [VOTE, PARTY, CROWN, CLERGY, JUNTA, PERSON];
/// Icons the desktop client can draw.
const ICONS: &[&str] = &[
    "coins",
    "lightning",
    "grains",
    "package",
    "vault",
    "megaphone",
    "graduation",
    "users",
    "people",
    "user",
    "book",
    "scales",
    "briefcase",
    "handshake",
    "heart",
    "ear",
    "globe",
    "shield",
    "airplane",
    "anchor",
    "target",
    "crown",
    "music",
    "cpu",
    "flag",
    "factory",
    "warning",
    "trophy",
    "chart",
    "bars",
    "house",
    "map",
    "bank",
    "gavel",
    "scroll",
    "gear",
    "search",
    "clock",
    "star",
    "sword",
    "medal",
    "skull",
    "fire",
    "fist",
    "eye",
    "envelope",
    "buildings",
    "mountains",
    "smiley",
    "detective",
    "aid",
    "prohibit",
    "peace",
    "dove",
    "boat",
    "jeep",
    "path",
    "newspaper",
    "compass",
    "bell",
    "hourglass",
    "calendar",
    "rocket",
    "seal",
    "drop",
    "waves",
    "tractor",
    "medic",
    "flask",
    "atom",
    "crosshair",
    "lock",
];
fn rules_of(chain: &Chain) -> impl Iterator<Item = Rule> {
    let all = chain.rules();
    RULES.into_iter().filter(move |r| r & all != 0)
}
fn of_nation(chain: &Chain, id: &CountryId) -> bool {
    matches!(chain.scope, Scope::Nation(n) if n == id.0)
}
fn regime_of(rule: Rule) -> Regime {
    match rule {
        VOTE => Regime::Parliamentary,
        PARTY => Regime::SingleParty,
        CROWN => Regime::AbsoluteMonarchy,
        CLERGY => Regime::Theocracy,
        JUNTA => Regime::Military,
        _ => Regime::Personalist,
    }
}
fn effects_of(c: &Choice) -> impl Iterator<Item = Fx> {
    let (good, bad) = c.gamble.map_or((&[][..], &[][..]), |g| (g.good, g.bad));
    c.sure.iter().chain(good).chain(bad).copied()
}
fn every_choice() -> impl Iterator<Item = (&'static Chain, &'static Step, &'static Choice)> {
    chains().flat_map(|c| {
        c.steps
            .iter()
            .flat_map(move |s| s.choices.iter().map(move |o| (c, s, o)))
    })
}

/// The parts of a cast behind a word in a text; none for a word nobody fills in.
fn part_of(word: &str) -> Option<&'static [Part]> {
    Some(match word {
        "friend" => &[Part::Friend],
        "other" => &[Part::Other],
        "rival" => &[Part::Rival],
        "near" => &[Part::Near],
        "town" => &[Part::Town],
        "port" => &[Part::Port],
        "works" | "goods" => &[Part::Works],
        // Every country has these.
        "capital" | "house" | "circle" => &[],
        _ => return None,
    })
}
/// Everything a chain says, for looking through its words.
fn words_of(chain: &Chain) -> Vec<&'static str> {
    let mut all = vec![chain.title];
    all.extend(chain.roots.iter().chain(chain.stirs).map(|r| r.1));
    for s in chain.steps {
        all.extend([s.title, s.text]);
        all.extend(s.echoes.iter().map(|e| e.1));
        for c in s.choices {
            all.extend([c.label, c.text]);
            all.extend(c.tale);
            if let Some(g) = c.gamble {
                all.extend(g.swings.iter().map(|s| s.2));
                all.extend(g.fate.iter().flat_map(|(a, b)| [a.1, b.1]));
            }
        }
    }
    all
}

#[test]
fn every_power_and_every_system_of_rule_has_its_own_stories() {
    let content = Content::grand_strategy_bundled().unwrap();
    let rules = content.strategy.as_ref().unwrap();
    for n in &rules.nations {
        let own: Vec<_> = chains().filter(|c| of_nation(c, &n.country)).collect();
        assert!(own.len() >= 4, "{}: {}", n.country.0, own.len());
        assert!(own.iter().filter(|c| c.steps.len() >= 3).count() >= 3);
        // Something is left to tell in the second decade.
        let late = |c: &&&Chain| {
            (c.cause.iter()).any(|f| matches!(f, If::Over(Gauge::Course, y) if *y >= 7))
        };
        assert!(own.iter().any(|c| late(&c)), "{}", n.country.0);
    }
    for rule in RULES {
        let own = chains().filter(|c| matches!(c.scope, Scope::System(r) if r == rule));
        assert!(own.count() >= 2, "{rule}");
    }
    assert!(chains().filter(|c| c.scope == Scope::World).count() >= 7);
}

#[test]
fn every_chapter_is_reachable_and_every_story_ends_under_every_fitting_rule() {
    let mut ids = BTreeSet::new();
    for chain in chains() {
        assert!(ids.insert(chain.id), "{} twice", chain.id);
        let most = if chain.storyline() { 7 } else { 5 };
        assert!((2..=most).contains(&chain.steps.len()), "{}", chain.id);
        let names: BTreeSet<_> = chain.steps.iter().map(|s| s.id).collect();
        assert_eq!(names.len(), chain.steps.len(), "{}", chain.id);
        for rule in rules_of(chain) {
            // Follow every answer; steps only ever lead further down the table, so no
            // story can run in circles.
            let mut reached = BTreeSet::from([0]);
            for (at, step) in chain.steps.iter().enumerate() {
                let open: Vec<_> = step.choices.iter().filter(|c| c.rule & rule != 0).collect();
                let here = format!("{} / {} / {rule}", chain.id, step.id);
                assert!(reached.contains(&at), "{here}: nobody gets there");
                assert!(
                    (2..=4).contains(&open.len()),
                    "{here}: {} answers",
                    open.len()
                );
                assert!(
                    open.iter().any(|c| c.influence == 0 && c.cash == 0),
                    "{here}: nothing a broke government could say"
                );
                assert!(step.silence(rule).is_some());
                for c in open {
                    for (next, from, to) in [c.next, c.other].into_iter().flatten() {
                        let to_at = chain.steps.iter().position(|s| s.id == next);
                        let to_at = to_at.unwrap_or_else(|| panic!("{here}: no chapter {next}"));
                        assert!(to_at > at, "{here}: goes back to {next}");
                        assert!(from >= 30 && to > from, "{here}: {from}..{to}");
                        reached.insert(to_at);
                    }
                }
            }
        }
    }
}

#[test]
fn every_consequence_names_something_that_exists() {
    let content = Content::grand_strategy_world().unwrap();
    let rules = content.strategy.as_ref().unwrap();
    let power = |code: &str| {
        rules.nation(&CountryId(code.into())).is_some()
            || part_of(code).is_some_and(|p| p.len() == 1)
    };
    let marks: BTreeSet<_> = every_choice().flat_map(|(_, _, c)| c.marks()).collect();
    let fact = |f: &If| match f {
        If::Did(m) => assert!(marks.contains(m), "mark {m} is never set"),
        If::Likes(c, _) | If::Dislikes(c, _) => assert!(power(c), "{c}"),
        _ => {}
    };
    for chain in chains() {
        if let Scope::Nation(code) = chain.scope {
            assert!(power(code), "{code}");
        }
        chain
            .cause
            .iter()
            .chain(chain.drive.iter().map(|(f, _)| f))
            .for_each(fact);
        for step in chain.steps {
            step.echoes.iter().for_each(|(f, _)| fact(f));
        }
        if chain.scope == Scope::World {
            // One story begins for everybody, so only the world itself can cause it.
            for f in chain.cause.iter().chain(chain.drive.iter().map(|(f, _)| f)) {
                let parts = match f {
                    If::Either(facts) => *facts,
                    one => std::slice::from_ref(one),
                };
                assert!(
                    parts.iter().all(|f| matches!(
                        f,
                        If::Over(Gauge::Tension, _)
                            | If::Under(Gauge::Tension, _)
                            | If::Hot(..)
                            | If::Cool(..)
                            | If::Dear(..)
                            | If::Cheap(..)
                    )),
                    "{}: {f:?}",
                    chain.id
                );
            }
        }
    }
    let mut wrong = vec![];
    for (chain, step, c) in every_choice() {
        let here = format!("{} / {} / {}", chain.id, step.id, c.label);
        assert!(
            (0..=60).contains(&c.influence) && (0..=60).contains(&c.cash),
            "{here}"
        );
        if let Some(g) = c.gamble {
            assert!((20..=80).contains(&g.percent), "{here}: {}%", g.percent);
            g.swings.iter().for_each(|(f, by, why)| {
                fact(f);
                assert!(by.abs() <= 45 && !why.is_empty(), "{here}");
            });
        }
        for fx in effects_of(c) {
            let ok = match fx {
                Fx::Sellers(_, v) => v.abs() <= 30,
                Fx::With(code, v) => {
                    (code == "all" && v.abs() <= 5) || (power(code) && v.abs() <= 30)
                }
                Fx::Trust(code, _) | Fx::Sanction(code) | Fx::Relief(code) => power(code),
                Fx::Region(r, v) => rules.regions.contains_key(r) && v.abs() <= 10,
                Fx::Land(m, ..) => rules.minor(m).is_some() || rules.is_promoted(m),
                Fx::Now(kind, v) => !kind.lasting() && v.abs() <= 90,
                Fx::For(kind, v, days) => {
                    kind.lasting() && v.abs() <= 60 && (30..=3650).contains(&days)
                }
                Fx::Plant(_, v) | Fx::Works(v) => v.abs() <= 3,
                Fx::Science(v) => (1..=150).contains(&v),
                Fx::Legit(v) | Fx::Unrest(v) | Fx::Mood(_, v) | Fx::Loyal(v) => v.abs() <= 16,
                Fx::Votes(v) => v.abs() <= 20,
                Fx::Infamy(v) => (0..=15).contains(&v),
                Fx::People(_, v) => v.abs() <= 15,
                Fx::Heir(v) | Fx::Heat(_, v) => v.abs() <= 40,
            };
            if !ok {
                wrong.push(format!("{here}: {fx:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn every_card_is_written_out_in_plain_words() {
    let sentence = |here: &str, text: &str| {
        assert!(text.len() >= 4, "{here}: {text:?}");
        assert_eq!(text, text.trim(), "{here}");
        assert!(text.ends_with(['.', '?', '!', '…']), "{here}: {text}");
        assert!(
            text.starts_with(|c: char| c.is_uppercase() || c == '{'),
            "{here}: {text}"
        );
        for bad in ["  ", "--", "—", "TODO", "_", "::", " ,", " ."] {
            assert!(!text.contains(bad), "{here}: {bad:?} in {text}");
        }
        for word in text.split('{').skip(1) {
            let word = word.split('}').next().unwrap();
            assert!(
                ["place", "country", "scene"].contains(&word) || part_of(word).is_some(),
                "{here}: {word}"
            );
        }
    };
    let title = |here: &str, text: &str| {
        assert!((3..=60).contains(&text.chars().count()), "{here}: {text}");
        assert!(!text.ends_with('.'), "{here}: {text}");
    };
    for chain in chains() {
        title(chain.id, chain.title);
        for step in chain.steps {
            let here = format!("{} / {}", chain.id, step.id);
            title(&here, step.title);
            assert!(ICONS.contains(&step.icon), "{here}: icon {}", step.icon);
            assert!(
                (80..=560).contains(&step.text.len()),
                "{here}: {}",
                step.text.len()
            );
            sentence(&here, step.text);
            step.echoes
                .iter()
                .for_each(|(_, line)| sentence(&here, line));
            if chain.scope != Scope::World {
                assert!(!step.text.contains("{place}"), "{here}");
            }
            let mut labels = BTreeSet::new();
            for c in step.choices {
                title(&here, c.label);
                sentence(&here, c.text);
                assert!(labels.insert(c.label), "{here}: {} twice", c.label);
                assert!(c.text.len() <= 160, "{here}: {}", c.text);
            }
        }
    }
}

#[test]
fn answers_are_trade_offs_and_differ_by_system_of_rule() {
    let mut presents = vec![];
    for (chain, step, c) in every_choice() {
        let here = format!("{} / {} / {}", chain.id, step.id, c.label);
        // Whatever costs something also does something.
        if c.influence > 0 || c.cash > 0 {
            assert!(effects_of(c).next().is_some(), "{here}");
        }
        // A free answer with a good side also has a bad one, or stays small.
        if c.influence == 0 && c.cash == 0 && c.gamble.is_none() && c.next.is_none() {
            let gain: i32 = c.sure.iter().map(|f| rough(*f).max(0)).sum();
            let loss: i32 = c.sure.iter().map(|f| rough(*f).min(0)).sum();
            if loss == 0 && gain > 60 {
                presents.push(format!("{here}: free gain of {gain}"));
            }
        }
    }
    assert!(presents.is_empty(), "{presents:#?}");
    let differ = |c: &&Chain| {
        c.steps
            .iter()
            .any(|s| s.choices.iter().any(|o| o.rule != ANY))
    };
    let own: BTreeSet<_> = chains()
        .filter(differ)
        .filter_map(|c| match c.scope {
            Scope::Nation(code) => Some(code),
            _ => None,
        })
        .collect();
    assert_eq!(own.len(), 15 + added_powers().count(), "{own:?}");
}
/// A crude common scale, only good enough to catch a present without a price.
fn rough(fx: Fx) -> i32 {
    match fx {
        Fx::Now(EffectKind::Tension, v) | Fx::Unrest(v) | Fx::Heat(_, v) | Fx::Infamy(v) => -v * 3,
        Fx::Now(EffectKind::Approval | EffectKind::Administration, v) => v * 5,
        Fx::Now(_, v) | Fx::For(_, v, _) => v * 2,
        Fx::Votes(v) => v,
        Fx::With("all", v) => v * 6,
        Fx::Sellers(_, v) => v * 4,
        Fx::With(_, v) | Fx::Trust(_, v) | Fx::Land(_, v, _) | Fx::Region(_, v) => v * 2,
        Fx::Legit(v) | Fx::Loyal(v) => v * 4,
        Fx::Mood(_, v) | Fx::People(_, v) | Fx::Heir(v) => v * 2,
        Fx::Plant(_, v) | Fx::Works(v) => v * 8,
        Fx::Science(v) => v / 3,
        Fx::Sanction(_) => -40,
        Fx::Relief(_) => 20,
    }
}

/// Put one chapter on the player's desk, with money for every answer.
fn on_the_desk(content: &Content, base: &World, chain: &Chain, step: &Step) -> World {
    let mut w = base.clone();
    let me = w.player.clone();
    let day = w.day;
    let region = (chain.scope == Scope::World).then(|| "africa".to_string());
    let cast = w.story_cast(content, &me, chain);
    let l = w.ledger_mut(&me);
    *l = StoryLedger::default();
    l.runs.push(StoryRun {
        chain: chain.id.into(),
        step: step.id.into(),
        chapter: 1,
        since: day,
        due: day,
        region,
        cast,
        cause: None,
        told: vec![],
    });
    w.st_mut().decisions.clear();
    w.open_story(content, chain.id, step.id);
    w
}
fn rich(w: &mut World, id: &CountryId) {
    w.nation_mut(id).influence = 20_000;
}

/// Ministers weigh what could come of a gamble in the words of the card and quote no figure
/// for it. Only what is certain stands on the card in numbers.
#[test]
fn ministers_weigh_a_gamble_in_words_and_disagree_about_it() {
    let content = Content::grand_strategy_world().unwrap();
    let (mut cards, mut split, mut named) = (0, 0, 0);
    for c in content.countries.iter().step_by(12) {
        let mut base = World::new(&content, c.id.clone(), 8).unwrap();
        rich(&mut base, &c.id);
        let rule = rule_of(&base.polity_of(&c.id).regime);
        let fits = |k: &&Chain| match k.scope {
            Scope::Nation(n) => n == c.id.0,
            Scope::System(wanted) => wanted & rule != 0,
            Scope::World => false,
        };
        for chain in chains().filter(fits) {
            for step in chain.steps {
                let w = on_the_desk(&content, &base, chain, step);
                let Some(d) = w.st().decisions.first() else {
                    continue;
                };
                let card = w.decision_card(&content, d).unwrap();
                if card.options.iter().all(|o| o.odds.is_none()) {
                    continue;
                }
                let advice = w.card_advice(d, &card);
                cards += 1;
                split += usize::from(advice.iter().any(|a| a.choice != advice[0].choice));
                for a in &advice {
                    let here = format!("{} {}: {}", c.id.0, card.title, a.words);
                    // The reason is on the card: a certain consequence or a possible one.
                    let said = a.words.replace(" will ", " could ").to_lowercase();
                    let risks = (card.options.iter())
                        .filter_map(|o| o.odds.as_ref())
                        .flat_map(|o| o.estimate.good.iter().chain(&o.estimate.bad));
                    let sure = card.options.iter().flat_map(|o| &o.tags);
                    let on = |t: &StoryTag| {
                        said.contains(
                            &with_articles(&t.text)
                                .replace(" will ", " could ")
                                .to_lowercase(),
                        )
                    };
                    let risk = risks.into_iter().any(on);
                    // Labels and names carry no figures either, so a digit would be a chance.
                    assert!(
                        !risk || !a.words.contains(|c: char| c.is_ascii_digit()),
                        "{here}"
                    );
                    assert!(risk || sure.into_iter().any(on), "{here}");
                    named += usize::from(risk);
                }
            }
        }
    }
    assert!(cards > 50 && split * 2 > cards, "{split} of {cards}");
    assert!(named > 20, "{named} reasons from gambles");
}
/// A card gives reasons of its own story. What a group holds against the government for
/// something else is not one of them.
#[test]
fn a_card_does_not_borrow_the_grievance_of_another() {
    let content = Content::grand_strategy_world().unwrap();
    for code in ["GBR", "NGA", "CHN", "SAU"] {
        let me = CountryId(code.into());
        let world = World::new(&content, me.clone(), 1).unwrap();
        for chain in chains() {
            for step in chain.steps {
                let why = world.why_chapter(&content, &me, chain, step);
                assert!(!why.is_empty(), "{} {}", chain.id, step.id);
                assert!(!why.contains("Shut out"), "{} {}: {why}", chain.id, step.id);
            }
        }
        // Tension is explained by a war, a quarrel or a dispute.
        let words = world.tension_words(&content);
        assert!(words.matches('.').count() > 1, "{words}");
    }
}
#[test]
fn every_answer_of_every_card_can_be_given_and_leads_on() {
    // The larger world is slower, so it only serves the countries that need it.
    let content = Content::grand_strategy_bundled().unwrap();
    let world = Content::grand_strategy_world().unwrap();
    let nations = |c: &Content| c.strategy.as_ref().unwrap().nations.clone();
    let known: BTreeSet<_> = nations(&content).into_iter().map(|n| n.country).collect();
    let mut told: Vec<_> = nations(&content)
        .into_iter()
        .map(|n| (&content, n))
        .collect();
    told.extend(nations(&world).into_iter().filter_map(|n| {
        let own = chains().any(|c| of_nation(c, &n.country));
        (own && !known.contains(&n.country)).then_some((&world, n))
    }));
    let mut answered = 0;
    let mut seen = BTreeSet::new();
    // One such world serves them all, with another country in the player's seat.
    let mut shared = World::new(&world, CountryId("KEN".into()), 5).unwrap();
    shared.advance(&world, DaySpan::new(60)).unwrap();
    shared.st_mut().decisions.clear();
    for (content, n) in told {
        let base = if known.contains(&n.country) {
            let mut base = World::new(content, n.country.clone(), 5).unwrap();
            base.advance(content, DaySpan::new(60)).unwrap();
            base
        } else {
            let mut base = shared.clone();
            base.player = n.country.clone();
            base
        };
        let country = n.country;
        for chain in chains() {
            let own = of_nation(chain, &country);
            // Shared stories are told once per system; one power stands for all.
            if !own && (country.0 != "BRA" || matches!(chain.scope, Scope::Nation(_))) {
                continue;
            }
            for rule in rules_of(chain) {
                let mut base = base.clone();
                let me = base.player.clone();
                rich(&mut base, &me);
                let p = base.st_mut().politics.countries.get_mut(&me).unwrap();
                if rule_of(&p.regime) != rule {
                    p.regime = regime_of(rule);
                }
                for step in chain.steps {
                    let desk = on_the_desk(content, &base, chain, step);
                    let pending = desk.st().decisions[0].clone();
                    let card = desk.decision_card(content, &pending).unwrap();
                    let here = format!("{} / {} / {rule}", chain.id, step.id);
                    // A story may be named after a town, on the card and in the chronicle.
                    let told = desk.ledger(&desk.player).unwrap().runs[0].clone();
                    let day = desk.day;
                    let mut later = desk.clone();
                    let me = later.player.clone();
                    later.ledger_mut(&me).keep_tale(told, day);
                    let names = later.story_records(content);
                    let names = names.iter().map(|r| &r.title).chain([&card.caption]);
                    for name in names {
                        assert!(!name.contains('{'), "{here}: {name}");
                    }
                    assert_eq!(
                        card.options.iter().filter(|o| o.silent).count(),
                        1,
                        "{here}"
                    );
                    let why = desk.why_decision(content, &pending).unwrap();
                    assert!(
                        why.ends_with('.') && why.contains(char::is_numeric),
                        "{here}: {why}"
                    );
                    let words = [&card.text, &why]
                        .into_iter()
                        .chain(card.options.iter().map(|o| &o.text))
                        .chain(
                            card.options
                                .iter()
                                .flat_map(|o| o.tags.iter().map(|t| &t.text)),
                        );
                    for w in words {
                        assert!(!w.is_empty() && !w.contains('{'), "{here}: {w}");
                    }
                    for o in &card.options {
                        let c = &step.choices[o.index];
                        // Everything but a plain refusal says what it does.
                        if c.influence + c.cash > 0 {
                            assert!(!o.tags.is_empty(), "{here}: {}", o.label);
                        }
                        if let Some(odds) = &o.odds {
                            assert!((5..=95).contains(&odds.percent), "{here}");
                            let e = &odds.estimate;
                            assert_ne!(e.hope, e.fear, "{here}");
                            assert_eq!(e.verdict, chance_word(odds.percent), "{here}");
                            // An estimate is said, not calculated.
                            for line in e.lines() {
                                assert!(
                                    !line.contains(['%', '+', '−', '{']) && !line.contains("  "),
                                    "{here}: {line}"
                                );
                            }
                        }
                        let order = StrategyAction::ResolveDecision {
                            decision: pending.id,
                            option: o.index,
                        };
                        let quote = desk.strategy_quote(content, &desk.player, &order);
                        if c.cash == 0 {
                            quote
                                .as_ref()
                                .unwrap_or_else(|e| panic!("{here}: {}: {e}", o.label));
                        }
                        let mut after = desk.clone();
                        after.st_mut().decisions.clear();
                        after.resolve_story(content, &pending.event, o.index, false);
                        let ends = c.next.is_none() || c.other.is_none();
                        let l = after.ledger(&me).unwrap();
                        assert_eq!(l.runs.len() + l.ended.len(), 1, "{here}");
                        assert!(ends || l.runs.len() == 1, "{here}");
                        after.stories_validate().unwrap();
                        answered += 1;
                        seen.insert((chain.id, step.id, o.index));
                    }
                    for (index, c) in step.choices.iter().enumerate() {
                        if c.rule & rule == 0 {
                            let order = StrategyAction::ResolveDecision {
                                decision: pending.id,
                                option: index,
                            };
                            assert!(desk.strategy_quote(content, &me, &order).is_err(), "{here}");
                        }
                    }
                }
            }
        }
    }
    let all = every_choice().count();
    assert_eq!(seen.len(), all, "some answers were never on a card");
    assert!(answered > all);
}

#[test]
fn a_story_ends_when_its_system_of_rule_does() {
    let content = Content::grand_strategy_bundled().unwrap();
    let base = World::new(&content, CountryId("CUB".into()), 1).unwrap();
    let chain = find_chain("party_congress").unwrap();
    let mut w = on_the_desk(&content, &base, chain, &chain.steps[1]);
    let me = w.player.clone();
    assert_eq!(w.st().decisions.len(), 1);
    w.close_misfits(&me);
    assert_eq!(w.st().decisions.len(), 1, "still a single-party state");
    w.st_mut().politics.countries.get_mut(&me).unwrap().regime = Regime::Parliamentary;
    w.close_misfits(&me);
    assert!(w.st().decisions.is_empty());
    assert!(w.ledger(&me).unwrap().runs.is_empty());
    w.stories_validate().unwrap();
}

#[test]
fn stories_about_a_place_name_countries_of_this_world_and_reach_most_of_them() {
    let content = Content::grand_strategy_world().unwrap();
    let nations = &content.strategy.as_ref().unwrap().nations;
    let mut homes: BTreeMap<&str, usize> = BTreeMap::new();
    for chain in places::CHAINS {
        let codes = match chain.cause.first() {
            Some(If::Among(codes)) => *codes,
            // Measured in the running campaign.
            Some(If::No(If::Port) | If::Output(..)) => continue,
            _ => panic!("{}: no place", chain.id),
        };
        assert!(codes.len() >= 3, "{}", chain.id);
        assert!(codes.is_sorted(), "{}", chain.id);
        for code in codes {
            let known = nations.iter().any(|n| n.country.0 == *code);
            assert!(known, "{}: {code}", chain.id);
            *homes.entry(code).or_default() += 1;
        }
    }
    // Two countries in three have a story about their own land.
    assert!(homes.len() * 3 >= nations.len() * 2, "{}", homes.len());
}

#[test]
fn a_story_about_this_kind_of_country_comes_before_one_that_fits_anybody() {
    let content = Content::grand_strategy_bundled().unwrap();
    let (mut close, mut general, mut firsts) = (0, 0, BTreeSet::new());
    for seed in 0..12 {
        for code in ["SAU", "GBR", "PAK"] {
            let mut w = World::new(&content, CountryId(code.into()), seed).unwrap();
            let me = w.player.clone();
            // The situation of the first day is not drawn by lot.
            *w.ledger_mut(&me) = StoryLedger::default();
            for day in (50..4_000).step_by(30) {
                w.day = CampaignDay::new(day);
                w.start_story(&content, &me);
                if let Some(r) = w.ledger(&me).and_then(|l| l.runs.first()) {
                    let chain = find_chain(&r.chain).unwrap();
                    let anyone = shared::CHAINS.iter().any(|c| c.id == chain.id);
                    *(if anyone { &mut general } else { &mut close }) += 1;
                    firsts.insert(format!("{code}:{}", r.chain));
                    break;
                }
            }
        }
    }
    assert!(close >= 33 && general <= 3, "{close} against {general}");
    // The same country does not open with the same story in every campaign.
    assert!(firsts.len() >= 9, "{firsts:?}");
}

#[test]
fn a_world_story_asks_only_the_governments_it_concerns() {
    let content = Content::grand_strategy_bundled().unwrap();
    for (id, facts) in world::CONCERNS {
        assert!(find_chain(id).is_some_and(|c| c.scope == Scope::World));
        assert!(!facts.is_empty(), "{id}");
    }
    let mut asked = BTreeMap::<String, usize>::new();
    for seed in 0..12 {
        let mut w = World::new(&content, CountryId("GBR".into()), seed).unwrap();
        w.st_mut().tension = 50;
        let ids: Vec<CountryId> = w.st().nations.keys().cloned().collect();
        for day in (400..1_400).step_by(30) {
            w.day = CampaignDay::new(day);
            w.start_world_story(&content, &ids);
        }
        for chain in w.st().stories.world.keys() {
            let told = |l: &&StoryLedger| l.runs.iter().any(|r| r.chain == *chain);
            let count = w.st().stories.nations.values().filter(told).count();
            assert!(count > 0, "{chain} concerns nobody");
            asked.insert(chain.clone(), count);
        }
    }
    let all = content.strategy.as_ref().unwrap().nations.len();
    assert!(asked.values().any(|n| *n < all), "{asked:?}");
}

/// A crisis pushes stories aside while it is new. One that never ends does not silence them.
#[test]
fn a_long_crisis_or_war_does_not_hold_stories_up() {
    let content = Content::grand_strategy_bundled().unwrap();
    let id = CountryId("CUB".into());
    let mut world = World::new(&content, id.clone(), 7).unwrap();
    assert!(!world.story_pause(&id));
    let opening = world.day;
    let p = world.st_mut().politics.countries.get_mut(&id).unwrap();
    (p.stage, p.crisis_since) = (UnrestStage::Crisis, Some(opening));
    for (days, paused) in [(10, true), (364, true), (365, false), (3000, false)] {
        world.day = CampaignDay::new(opening.units() + days);
        assert!(world.story_trouble(&id));
        assert_eq!(world.story_pause(&id), paused, "after {days} days");
    }
}

/// A storyline has a root in the plan of its country, and whatever is answered it runs from
/// a beginning over a turn and a climax to an aftermath that knows how the climax ended.
#[test]
fn a_storyline_has_a_cause_a_climax_and_an_aftermath_on_every_road() {
    let lines: Vec<_> = chains().filter(|c| c.storyline()).collect();
    for chain in lines {
        for (focus, link) in chain.roots {
            // A story for many countries grows out of something every plan has.
            let plans = match chain.scope {
                Scope::Nation(code) => vec![CountryId(code.into())],
                _ => (focus::focus_trees().iter())
                    .map(|t| CountryId(t.country.into()))
                    .collect(),
            };
            for id in plans {
                let plan = focus::focus_plan(&id).unwrap();
                assert!(plan.focus(focus).is_some(), "{}: {focus}", chain.id);
            }
            assert!(link.ends_with('.') && link.len() <= 120, "{link}");
        }
        for (key, link) in chain.stirs {
            assert!(situations::situation(key).is_some(), "{}: {key}", chain.id);
            assert!(link.ends_with('.') && link.len() <= 120, "{link}");
        }
        // Whatever it speaks of has been looked for before it begins, and nothing else has.
        let mut said: BTreeSet<_> = (words_of(chain).iter())
            .flat_map(|text| text.split('{').skip(1))
            .filter_map(|w| part_of(w.split('}').next()?))
            .flatten()
            .map(|p| format!("{p:?}"))
            .collect();
        for step in chain.steps {
            for fx in step.choices.iter().flat_map(effects_of) {
                said.extend(match fx {
                    Fx::With(code, _) | Fx::Trust(code, _) => (part_of(code).unwrap_or_default())
                        .iter()
                        .map(|p| format!("{p:?}"))
                        .collect(),
                    Fx::Works(_) => vec!["Works".to_string()],
                    _ => vec![],
                });
            }
        }
        let needs: BTreeSet<_> = chain.needs.iter().map(|p| format!("{p:?}")).collect();
        assert_eq!(said, needs, "{}", chain.id);
        assert_eq!(chain.steps[0].act, Some(StoryAct::Opening), "{}", chain.id);
        // Every road, as the acts it passes through.
        let mut roads = vec![(0, vec![])];
        while let Some((at, mut acts)) = roads.pop() {
            let step = &chain.steps[at];
            let here = format!("{} / {}", chain.id, step.id);
            acts.push(step.act.unwrap_or_else(|| panic!("{here}: no act")));
            for c in step.choices {
                assert!(c.tale.is_some(), "{here}: {} is not told later", c.label);
                assert!(c.gamble.is_none_or(|g| g.fate.is_some()), "{here}");
                let next: Vec<_> = [c.next, c.other].into_iter().flatten().collect();
                if next.is_empty() {
                    use StoryAct as A;
                    assert_eq!(acts.first(), Some(&A::Opening), "{here}");
                    assert!((4..=5).contains(&acts.len()), "{here}: {acts:?}");
                    assert_eq!(acts[acts.len() - 2..], [A::Climax, A::Aftermath], "{here}");
                    assert!(acts[1..acts.len() - 2].iter().all(|a| *a == A::Turn));
                }
                for (to, ..) in next {
                    let to = chain.steps.iter().position(|s| s.id == to).unwrap();
                    roads.push((to, acts.clone()));
                    // The last act remembers which way the climax went.
                    if step.act == Some(StoryAct::Climax) {
                        for mark in c.marks() {
                            let known = |(f, _): &&(If, &str)| *f == If::Did(mark);
                            let told = chain.steps[to].echoes.iter().find(known);
                            assert!(told.is_some(), "{here}: {mark} is forgotten");
                        }
                    }
                }
            }
        }
    }
}

/// Nobody is left out: whoever governs, wherever it is, several storylines fit.
#[test]
fn every_playable_country_has_several_fitting_storylines() {
    let content = Content::grand_strategy_world().unwrap();
    let me = CountryId(content.countries[0].id.0.clone());
    let mut world = World::new_scenario(&content, me, 7, crate::Scenario::Sandbox).unwrap();
    world.day = CampaignDay::new(20);
    for d in &content.countries {
        world.note_situations(&content, &d.id);
    }
    let mut poor = vec![];
    let mut idle = vec![];
    let mut homes: BTreeMap<&str, usize> = BTreeMap::new();
    for d in &content.countries {
        let rule = rule_of(&d.regime);
        let open = (chains().filter(|c| c.storyline() && c.rules() & rule != 0))
            .filter(|c| match c.scope {
                Scope::Nation(n) => n == d.id.0,
                _ => true,
            })
            .filter(|c| (c.cause.iter()).all(|f| world.story_fact(&content, &d.id, *f)));
        let mut told = vec![];
        let mut stirred = vec![];
        for chain in open {
            let Some(cast) = world.story_cast(&content, &d.id, chain) else {
                continue;
            };
            assert!(cast.known(&world));
            // Nobody plays two parts.
            let parts = [&cast.friend, &cast.other, &cast.rival, &cast.near];
            let who: Vec<_> = parts.into_iter().flatten().collect();
            let different: BTreeSet<_> = who.iter().collect();
            assert_eq!(who.len(), different.len(), "{} in {}", chain.id, d.id.0);
            // Every word is filled in, and the story is told in this country's own names.
            for text in words_of(chain) {
                let text = world.cast_words(&content, &d.id, Some(&cast), text);
                assert!(!text.contains(['{', '}']), "{}: {text}", d.id.0);
                // "the United States", and no bare name within a sentence.
                assert_eq!(with_articles(&text), text, "{} in {}", chain.id, d.id.0);
            }
            told.push(chain.id);
            let so = &world.ledger(&d.id).unwrap().situations;
            if chain.stirs.iter().any(|s| so.contains_key(s.0)) {
                stirred.push(chain.id);
            }
            *homes.entry(chain.id).or_default() += 1;
        }
        if stirred.len() < STIRRED {
            idle.push(format!("{}: {stirred:?}", d.id.0));
        }
        if told.len() < FITTING {
            poor.push(format!("{}: {told:?}", d.id.0));
        }
    }
    // Also where the government never carries out a plan.
    assert!(idle.is_empty(), "{}\n{idle:#?}", idle.len());
    assert!(poor.is_empty(), "{}\n{poor:#?}", poor.len());
    // None of the shared ones is about a single country in disguise.
    for chain in chains().filter(|c| c.storyline() && matches!(c.scope, Scope::System(_))) {
        assert!(homes.get(chain.id) >= Some(&20), "{}: {homes:?}", chain.id);
    }
}

/// A country whose focus tree was written by hand has a storyline of its own as well.
#[test]
fn every_own_focus_tree_sets_off_a_storyline_of_its_own() {
    let content = Content::grand_strategy_world().unwrap();
    let own = |code: &str| {
        chains().any(|c| c.storyline() && matches!(c.scope, Scope::Nation(n) if n == code))
    };
    let trees = focus::focus_trees();
    for tree in trees {
        assert!(own(tree.country), "{}: no storyline", tree.country);
    }
    // And each of them is a playable country of the full world.
    for chain in chains().filter(|c| c.storyline()) {
        if let Scope::Nation(code) = chain.scope {
            assert!(content.countries.iter().any(|d| d.id.0 == code), "{code}");
            assert!(trees.iter().any(|t| t.country == code), "{code}");
        }
    }
}

/// A smaller world leaves countries out, and a story that needs one of them is not told.
#[test]
fn a_storyline_waits_for_everybody_it_names() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut waiting = 0;
    for d in &content.countries {
        let own = |c: &&Chain| matches!(c.scope, Scope::Nation(n) if n == d.id.0);
        for chain in chains().filter(|c| c.storyline()).filter(own) {
            let mut w = World::new(&content, d.id.clone(), 5).unwrap();
            w.advance(&content, DaySpan::new(20)).unwrap();
            w.focus_complete(&content, &d.id, chain.roots[0].0);
            // Every other storyline is over, so this one is the only candidate.
            let day = w.day;
            for c in chains().filter(|c| c.storyline() && c.id != chain.id) {
                w.ledger_mut(&d.id).ended.insert(c.id.into(), day);
            }
            w.advance(&content, DaySpan::new(45)).unwrap();
            w.start_storyline(&content, &d.id);
            let began = w.storyline_of(&d.id).is_some_and(|r| r.chain == chain.id);
            if !w.has_everybody(chain) {
                assert!(!began, "{} in {}", chain.id, d.id.0);
                waiting += 1;
            }
            w.validate(&content).unwrap();
        }
    }
    assert!(waiting > 0, "the small world lacks nobody");
}

#[test]
fn a_busy_desk_does_not_hold_a_storyline_up_for_good() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut w = World::new(&content, CountryId("IND".into()), 5).unwrap();
    w.advance(&content, DaySpan::new(120)).unwrap();
    let chain = chains().find(|c| c.id == "line_folder").unwrap();
    let mut w = on_the_desk(&content, &w, chain, &chain.steps[0]);
    let (me, day) = (w.player.clone(), w.day);
    w.st_mut().decisions.clear();
    // Something else lay on the desk ten days ago.
    let l = w.ledger_mut(&me);
    l.shown = vec![CampaignDay::new(day.units() - 10)];
    l.runs[0].due = day;
    assert!(!w.story_room(chain.id));
    w.ledger_mut(&me).runs[0].due = CampaignDay::new(day.units() - 45);
    assert!(w.story_room(chain.id));
    // A letter that the player leaves lying does not stop it, but it is not laid out twice.
    let letter = |event: String| PendingDecision {
        id: 9_999,
        event,
        day,
        expires: CampaignDay::new(day.units() + 60),
        cause: None,
    };
    w.st_mut().decisions = vec![letter("another".into())];
    assert!(w.story_room(chain.id));
    // Nor does a crisis in the streets, once it has held the chapter up for three months.
    let p = w.st_mut().politics.countries.get_mut(&me).unwrap();
    (p.stage, p.crisis_since) = (UnrestStage::Crisis, Some(day));
    assert!(!w.story_room(chain.id));
    w.ledger_mut(&me).runs[0].due = CampaignDay::new(day.units() - 90);
    assert!(w.story_room(chain.id));
    let own = card_key(chain.id, chain.steps[0].id);
    w.st_mut().decisions.push(letter(own));
    assert!(!w.story_room(chain.id));
}

/// Neither a storyline, which a policy or a situation sets off, nor a first situation.
fn begins_by_lot(c: &&Chain) -> bool {
    !c.storyline() && !openings::opens_the_campaign(c.id)
}

/// A story that begins by lot says what it has to do with this government, and since when.
#[test]
fn every_story_at_home_names_a_dated_reason() {
    let content = Content::grand_strategy_world().unwrap();
    let me = CountryId(content.countries[0].id.0.clone());
    let mut world = World::new_scenario(&content, me, 7, crate::Scenario::Sandbox).unwrap();
    let ids: Vec<CountryId> = content.countries.iter().map(|c| c.id.clone()).collect();
    for chain in chains()
        .filter(|c| c.scope != Scope::World)
        .filter(begins_by_lot)
    {
        assert!(chain.ties.is_some(), "{} has no tie", chain.id);
        if let Scope::Nation(n) = chain.scope {
            let plan = focus_plan(&CountryId(n.into())).unwrap();
            for f in chain.ties.unwrap() {
                assert!(
                    plan.focus(f).is_some(),
                    "{}: {f} is not in the plan",
                    chain.id
                );
            }
        }
        for f in chain.ties.unwrap() {
            let known = |id: &CountryId| focus_plan(id).is_some_and(|p| p.focus(f).is_some());
            assert!(ids.iter().any(known), "{}: nobody plans {f}", chain.id);
        }
        for id in &ids {
            let fits = match chain.scope {
                Scope::Nation(n) => n == id.0,
                _ => chain.rules() & rule_of(&world.polity_of(id).regime) != 0,
            };
            if !fits {
                continue;
            }
            let cause = world.story_tie(&content, id, chain);
            let cause = cause.unwrap_or_else(|| panic!("{} in {}", chain.id, id.0));
            assert!(cause.day <= world.day && chain.may_come_of(&cause));
            let source = StorySource {
                cause: Some(&cause),
                cast: None,
            };
            let told = world.story_moments(&content, id, chain, &source, &[]);
            assert!(cause.level.is_none() || (!cause.open && cause.focus.is_empty()));
            assert!(
                told.len() == 1 && told[0].title != "Your policy",
                "{told:?}"
            );
        }
    }
    // Once the policy is carried out, the story says so.
    let chain = chains()
        .find(|c| c.ties.is_some_and(|t| t == ["energy_security"]))
        .expect("a story about power alone");
    let id = &ids[0];
    assert!(world.story_tie(&content, id, chain).unwrap().open);
    world.focus_complete(&content, id, "energy_security");
    let cause = world.story_tie(&content, id, chain).unwrap();
    assert!(!cause.open && cause.focus == "energy_security" && cause.day == world.day);
    // What another choice has ruled out, or what is already under way, does not wait.
    let mut ruled_out = 0;
    for chain in chains().filter(begins_by_lot) {
        let Scope::Nation(n) = chain.scope else {
            continue;
        };
        let id = CountryId(n.into());
        let plan = focus_plan(&id).unwrap();
        for f in chain.ties.unwrap() {
            let rivals = plan.rivals(f).iter();
            for rival in rivals.filter(|r| !chain.ties.unwrap().contains(r)) {
                let mut w = world.clone();
                w.focus_complete(&content, &id, rival);
                let cause = w.story_tie(&content, &id, chain).unwrap();
                assert!(!cause.open || cause.focus != *f, "{}: {f}", chain.id);
                ruled_out += 1;
            }
        }
    }
    assert!(
        ruled_out > 0,
        "no story hangs on a choice between two paths"
    );
}

/// A sum too small to be paid in a very poor country is left out, not shown as zero.
#[test]
fn an_answer_never_promises_nothing() {
    let content = Content::grand_strategy_world().unwrap();
    let me = content.countries[0].id.clone();
    let world = World::new_scenario(&content, me, 7, crate::Scenario::Sandbox).unwrap();
    let gdp = |id: &&CountryId| world.bps(&content, id, 10_000);
    let poorest = world.countries.keys().min_by_key(gdp).unwrap();
    let shown = |v: i32| Fx::Now(EffectKind::Cash, v).tag(&world, &content, poorest);
    assert_eq!(world.bps(&content, poorest, 1), 0);
    assert!(shown(1).is_none() && shown(-1).is_none());
    assert!(shown(10_000).is_some());
}

/// What a storyline grew out of is measured, dated and has to last. When it is gone before
/// anybody has heard of the story, so is the story.
#[test]
fn a_situation_begins_a_storyline_and_takes_it_away_again() {
    let content = Content::grand_strategy_world().unwrap();
    let id = CountryId("TCD".into());
    let mut world = World::new_scenario(&content, id.clone(), 7, crate::Scenario::Sandbox).unwrap();
    let debt = |world: &mut World, percent: i64| {
        let gdp = world.bps(&content, &id, 10_000);
        world.countries.get_mut(&id).unwrap().debt.0 = gdp * percent / 100;
    };
    let since = |world: &World| {
        let l = world.ledger(&id).unwrap();
        l.situations.get("in_debt").map(|d| d.units())
    };
    debt(&mut world, 90);
    world.day = CampaignDay::new(20);
    world.note_situations(&content, &id);
    assert_eq!(since(&world), Some(0), "so it was from the beginning");
    debt(&mut world, 10);
    world.day = CampaignDay::new(50);
    world.note_situations(&content, &id);
    assert_eq!(since(&world), None);
    debt(&mut world, 90);
    world.day = CampaignDay::new(80);
    world.note_situations(&content, &id);
    world.day = CampaignDay::new(110);
    world.note_situations(&content, &id);
    assert_eq!(since(&world), Some(80), "it began anew");
    assert_eq!(world.settled_in(&id, "in_debt"), None, "it has to last");
    world.day = CampaignDay::new(170);
    assert_eq!(world.settled_in(&id, "in_debt").unwrap().units(), 80);
    // A story out of it, of which nobody has heard.
    let chain = chains()
        .find(|c| c.stirs.iter().any(|s| s.0 == "in_debt"))
        .unwrap();
    let begin = |world: &mut World| {
        world.begin(&content, &id, chain, 20, None);
        let run = world.ledger_mut(&id).runs.last_mut().unwrap();
        run.cause = Some(StoryCause {
            focus: "in_debt".into(),
            day: CampaignDay::new(80),
            open: false,
            level: None,
        });
    };
    begin(&mut world);
    world.drop_faded(&content, &id);
    assert!(world.storyline_of(&id).is_some(), "the debt is still there");
    debt(&mut world, 10);
    world.drop_faded(&content, &id);
    assert!(world.storyline_of(&id).is_none(), "the debt is gone");
    assert!(!world.ledger(&id).unwrap().ended.contains_key(chain.id));
    // Once the player has answered, it is told to its end.
    begin(&mut world);
    let run = world.ledger_mut(&id).runs.last_mut().unwrap();
    run.told.push(StoryBeat {
        day: CampaignDay::new(170),
        step: chain.steps[0].id.into(),
        option: 0,
        won: None,
        silent: false,
    });
    world.drop_faded(&content, &id);
    assert!(world.storyline_of(&id).is_some());
}

/// A story written for one country is content on the common structure. A situation has to
/// hold for it, which it does when the campaign opens, and which is not so everywhere. When
/// it no longer holds, the story does not begin, whatever the country is called.
#[test]
fn a_national_storyline_needs_a_situation_and_not_only_a_name() {
    let content = Content::grand_strategy_world().unwrap();
    let me = content.countries[0].id.clone();
    let world = World::new_scenario(&content, me, 7, crate::Scenario::Sandbox).unwrap();
    let (mut absent, mut everywhere) = (vec![], vec![]);
    for chain in chains().filter(|c| c.storyline()) {
        let Scope::Nation(code) = chain.scope else {
            continue;
        };
        assert!(!chain.cause.is_empty(), "{} asks for nothing", chain.id);
        let holds =
            |id: &CountryId| (chain.cause.iter()).all(|f| world.story_fact(&content, id, *f));
        if !holds(&CountryId(code.into())) {
            absent.push(format!("{} {:?}", chain.id, chain.cause));
        }
        let others = content.countries.iter().filter(|c| !holds(&c.id)).count();
        if others < 20 {
            everywhere.push(format!("{} fails in {others}", chain.id));
        }
    }
    assert!(
        absent.is_empty() && everywhere.is_empty(),
        "{absent:#?} {everywhere:#?}"
    );
}

/// Four cards within a year are enough, however far apart they came.
#[test]
fn a_fifth_card_waits_until_the_year_is_over() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, CountryId("BRA".into()), 5).unwrap();
    world.day = CampaignDay::new(1000);
    let me = world.player.clone();
    let mut room = |days: &[u32]| {
        world.st_mut().decisions.clear();
        let shown = days.iter().map(|d| CampaignDay::new(1000 - d)).collect();
        world.ledger_mut(&me).shown = shown;
        world.card_room()
    };
    assert!(!room(&[350, 265, 180, 95]));
    assert!(room(&[366, 265, 180, 95]));
    assert!(!room(&[265, STORY_GAP - 1]));
}

/// A situation does not push in ahead of what the government is doing itself.
#[test]
fn a_policy_comes_before_a_situation() {
    let content = Content::grand_strategy_bundled().unwrap();
    let id = CountryId("BRA".into());
    let mut world = World::new(&content, id.clone(), 7).unwrap();
    world.day = CampaignDay::new(20);
    world.note_situations(&content, &id);
    let begun = |world: &World, day: u32| {
        let mut w = world.clone();
        w.day = CampaignDay::new(day);
        w.start_storyline(&content, &id);
        let run = w.storyline_of(&id)?;
        Some(run.cause.clone().unwrap().focus)
    };
    let found = begun(&world, 100).expect("a story out of a situation");
    assert!(situations::situation(&found).is_some(), "{found}");
    // While the plan is carried out, and in the weeks after that, it waits.
    let focus = "growth_compact";
    world.nation_mut(&id).agenda = Some(ActiveAgenda {
        id: focus.into(),
        started: CampaignDay::new(40),
        ready: CampaignDay::new(105),
    });
    assert_eq!(begun(&world, 100), None);
    world.nation_mut(&id).agenda = None;
    world.day = CampaignDay::new(105);
    world.focus_complete(&content, &id, focus);
    assert_eq!(begun(&world, 110), None);
    assert_eq!(begun(&world, 140).as_deref(), Some(focus));
}

/// The card tells its past in one box and the present in the other, and never both twice.
#[test]
fn a_chapter_tells_its_past_once_and_says_why_it_comes_now() {
    let content = Content::grand_strategy_bundled().unwrap();
    let id = CountryId("BRA".into());
    let base = World::new(&content, id.clone(), 7).unwrap();
    for chain in chains().filter(|c| c.storyline()) {
        let mut world = base.clone();
        world.begin(&content, &id, chain, 0, None);
        let first = &chain.steps[0];
        let run = world.ledger_mut(&id).runs.last_mut().unwrap();
        run.step = chain.steps[1].id.into();
        run.chapter = 1;
        run.told.push(StoryBeat {
            day: base.day,
            step: first.id.into(),
            option: 0,
            won: None,
            silent: false,
        });
        let why = world.why_chapter(&content, &id, chain, &chain.steps[1]);
        assert!(
            why.ends_with('.') && why.contains(char::is_numeric),
            "{why}"
        );
        assert!(!why.contains(first.choices[0].label), "{}: {why}", chain.id);
        assert!(!why.contains(['{', '}']), "{}: {why}", chain.id);
    }
}

/// A light paper in the tray holds no chapter up. One that stops the clock does, for a while.
#[test]
fn a_paper_in_the_tray_leaves_room_for_a_chapter() {
    let content = Content::grand_strategy_bundled().unwrap();
    let id = CountryId("BRA".into());
    let mut world = World::new(&content, id.clone(), 7).unwrap();
    world.day = CampaignDay::new(200);
    let chain = chains().find(|c| c.storyline()).unwrap();
    world.begin(&content, &id, chain, 0, None);
    let mut room = |event: &str| {
        let day = world.day;
        world.st_mut().decisions = vec![PendingDecision {
            id: 1,
            event: event.into(),
            day,
            expires: day,
            cause: None,
        }];
        world.story_room(chain.id)
    };
    assert!(room("concert"));
    assert!(!room("strike_wave"));
}

/// A figure that the card already gives as its cause is not read out twice.
#[test]
fn the_figure_a_story_began_with_is_told_once() {
    let content = Content::grand_strategy_bundled().unwrap();
    let id = CountryId("BRA".into());
    let base = World::new(&content, id.clone(), 7).unwrap();
    let mut told = 0;
    for chain in chains().filter(|c| c.ties.is_some()) {
        let mut world = base.clone();
        world.begin(&content, &id, chain, 0, None);
        let level = Some(world.story_gauge(&content, &id, chain.shown));
        let day = world.day;
        let run = world.ledger_mut(&id).runs.last_mut().unwrap();
        run.cause = None;
        let without = world.why_chapter(&content, &id, chain, &chain.steps[0]);
        world.ledger_mut(&id).runs.last_mut().unwrap().cause = Some(StoryCause {
            focus: String::new(),
            day,
            open: false,
            level,
        });
        let with = world.why_chapter(&content, &id, chain, &chain.steps[0]);
        assert!(!with.is_empty(), "{}", chain.id);
        told += usize::from(with != without);
    }
    assert!(told > 0, "no story has a figure to leave out");
}

/// A story that dates from the day the government took office names that day once.
#[test]
fn the_day_a_government_took_office_is_named_once() {
    let content = Content::grand_strategy_bundled().unwrap();
    let id = CountryId("JPN".into());
    let base = World::new(&content, id.clone(), 7).unwrap();
    let mut seen = 0;
    for chain in chains().filter(|c| c.ties.is_some_and(<[_]>::is_empty)) {
        let mut world = base.clone();
        world.begin(&content, &id, chain, 0, None);
        let cause = world.ledger(&id).unwrap().runs.last().unwrap();
        assert!(cause.cause.is_some(), "{}", chain.id);
        for step in chain.steps {
            let why = world.why_chapter(&content, &id, chain, step);
            assert!(!why.contains("has been in office since"), "{why}");
            seen += usize::from(why.contains("approve of your government"));
        }
    }
    assert!(seen > 0, "no story speaks of approval");
}

#[test]
fn every_story_opens_with_who_is_angry_and_since_when() {
    let told: BTreeMap<&str, &str> = since::SINCE.into_iter().collect();
    assert_eq!(told.len(), since::SINCE.len(), "a story is listed twice");
    // A storyline tells its cause in a box of its own, and a first situation greets with it.
    let ids: BTreeSet<&str> = chains().filter(begins_by_lot).map(|c| c.id).collect();
    let listed: BTreeSet<&str> = told.keys().copied().collect();
    let odd: Vec<_> = ids.symmetric_difference(&listed).collect();
    assert!(
        odd.is_empty(),
        "add or remove a sentence in since.rs: {odd:?}"
    );
    // A time is a year, a day of the week, or a stretch of time that has passed.
    let times = [
        "since", " ago", "last ", "years", "months", "weeks", "Thursday", "Tuesday", "Saturday",
        "Sunday", "winter",
    ];
    for (id, text) in told {
        let dated = text.contains(char::is_numeric) || times.iter().any(|t| text.contains(t));
        assert!(dated && text.ends_with('.'), "{id}: {text}");
    }
    let content = Content::grand_strategy_world().unwrap();
    let world = World::new(&content, CountryId("GBR".into()), 1).unwrap();
    let rail = find_chain("gbr_rail").unwrap();
    let why = world.why_chapter(&content, &world.player, rail, &rail.steps[0]);
    assert!(why.starts_with("British Rail was broken up"), "{why}");
    // A later card does not say it again: the first box holds the past by then.
    let mut world = world;
    let me = world.player.clone();
    world.begin(&content, &me, rail, 0, None);
    let day = world.day;
    let run = world.ledger_mut(&me).runs.last_mut().unwrap();
    run.chapter = 1;
    run.told.push(StoryBeat {
        day,
        step: rail.steps[0].id.into(),
        option: 0,
        won: None,
        silent: false,
    });
    let why = world.why_chapter(&content, &me, rail, &rail.steps[1]);
    assert!(!why.contains("British Rail was broken up"), "{why}");
}
/// Two stories do not fit every land. What keeps them away is measured, so it follows a
/// change of borders; a list of names would not.
#[test]
fn rain_and_the_pilgrimage_are_matters_of_the_land_a_country_holds() {
    let content = Content::grand_strategy_world().unwrap();
    let mut world = World::new(&content, CountryId("JOR".into()), 7).unwrap();
    let id = |c: &str| CountryId(c.into());
    let fact = |w: &World, c: &str, f: If| w.story_fact(&content, &id(c), f);
    assert!(!fact(&world, "EGY", If::RainFed), "the Nile feeds Egypt");
    for rainy in ["IND", "ETH", "BGD", "COD"] {
        assert!(fact(&world, rainy, If::RainFed), "{rainy}");
    }
    assert!(fact(&world, "SAU", If::Keeps(MECCA)));
    assert!(!fact(&world, "JOR", If::Keeps(MECCA)));
    // Jordan takes the province: from then on it is the host.
    let places = &mut world.st_mut().provinces.provinces;
    places.get_mut(MECCA).unwrap().holder = "JOR".into();
    assert!(fact(&world, "JOR", If::Keeps(MECCA)));
    assert!(!fact(&world, "SAU", If::Keeps(MECCA)));
}
#[test]
fn a_supply_contract_is_made_with_whoever_sells_most() {
    let content = Content::grand_strategy_world().unwrap();
    let mut world = World::new(&content, CountryId("JPN".into()), 7).unwrap();
    let id = |c: &str| CountryId(c.into());
    let japan = id("JPN");
    let two = vec![id("SAU"), id("RUS")];
    assert_eq!(world.main_sellers(Good::Oil, &japan), two);
    assert_eq!(world.main_sellers(Good::Oil, &two[0])[0], two[1]);
    // Nigeria overtakes both.
    let nations = &mut world.st_mut().industry.nations;
    nations.get_mut(&id("NGA")).unwrap().exported[Good::Oil.index()] = 1_000_000;
    let before = world.st().opinion(&japan, &id("NGA"));
    world.apply_story(
        &content,
        &japan,
        &[Fx::Sellers(Good::Oil, 4)],
        "Contract",
        false,
    );
    assert_eq!(world.st().opinion(&japan, &id("NGA")), before + 4);
}
#[test]
fn stories_about_ports_and_coal_follow_borders_and_mines() {
    let content = Content::grand_strategy_world().unwrap();
    let mut world = World::new(&content, CountryId("ETH".into()), 7).unwrap();
    let id = |c: &str| CountryId(c.into());
    let begins = |w: &World, c: &str, chain: &str| {
        let cause = find_chain(chain).unwrap().cause;
        cause.iter().all(|f| w.story_fact(&content, &id(c), *f))
    };
    for inland in ["ETH", "BOL", "MNG", "SVK", "MDA"] {
        assert!(begins(&world, inland, "place_transit"), "{inland}");
    }
    // Switzerland has no coast either, but no queues of lorries at its border.
    for other in ["ERI", "PER", "CHE"] {
        assert!(!begins(&world, other, "place_transit"), "{other}");
    }
    // Ethiopia takes a harbour, and Eritrea loses its last one.
    let places = &mut world.st_mut().provinces.provinces;
    for (_, p) in places.iter_mut().filter(|(_, p)| p.holder == "ERI") {
        p.holder = "ETH".into();
    }
    assert!(!begins(&world, "ETH", "place_transit"));

    for miner in ["GBR", "DEU", "POL", "CHN", "ZAF", "IND"] {
        assert!(begins(&world, miner, "place_pit"), "{miner}");
    }
    assert!(!begins(&world, "ITA", "place_pit"));
    // Britain closes its pits, and Italy opens some.
    let nations = &mut world.st_mut().industry.nations;
    nations.get_mut(&id("GBR")).unwrap().made[Good::Coal.index()] = 0;
    nations.get_mut(&id("ITA")).unwrap().made[Good::Coal.index()] = 900;
    assert!(!begins(&world, "GBR", "place_pit"));
    assert!(begins(&world, "ITA", "place_pit"));
}
/// Every story a country can come to has its reason there, one could begin on the first
/// day, and a story that several countries share names none of them in its reason.
#[test]
fn every_country_has_stories_with_a_reason_and_shared_reasons_name_no_country() {
    let content = Content::grand_strategy_world().unwrap();
    let world = World::new(&content, CountryId("GBR".into()), 1).unwrap();
    assert!(world.countries.len() >= 175);
    for id in world.countries.keys() {
        let rule = rule_of(&world.polity_of(id).regime);
        let mut told = 0;
        for c in chains().filter(begins_by_lot) {
            let here = match c.scope {
                Scope::Nation(n) => n == id.0,
                Scope::System(r) => r & rule != 0,
                Scope::World => false,
            };
            if here {
                let why = world.why_chapter(&content, id, c, &c.steps[0]);
                assert!(
                    why.starts_with(since::since(c.id).unwrap()),
                    "{id:?}: {why}"
                );
                let ready = |f: &If| world.story_fact(&content, id, *f);
                told += usize::from(c.cause.iter().all(ready));
            }
        }
        assert!(told > 0, "{id:?} has no story to begin with");
    }
    let names: Vec<&str> = content.countries.iter().map(|c| c.name.as_str()).collect();
    for c in chains()
        .filter(begins_by_lot)
        .filter(|c| matches!(c.scope, Scope::System(_)))
    {
        let text = since::since(c.id).unwrap();
        let words: Vec<&str> = text.split(|l: char| !l.is_alphabetic()).collect();
        let named =
            (names.iter()).find(|n| words.contains(n) || n.contains(' ') && text.contains(**n));
        assert_eq!(named, None, "{}: {text}", c.id);
    }
}
