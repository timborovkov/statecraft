use super::*;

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
        assert!((2..=5).contains(&chain.steps.len()), "{}", chain.id);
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
    let content = Content::grand_strategy_bundled().unwrap();
    let rules = content.strategy.as_ref().unwrap();
    let power = |code: &str| rules.nation(&CountryId(code.into())).is_some();
    let marks: BTreeSet<_> = every_choice().filter_map(|(_, _, c)| c.mark).collect();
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
                Fx::Plant(_, v) => v.abs() <= 3,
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
            assert!(
                word.starts_with("place}") || word.starts_with("country}"),
                "{here}"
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
        Fx::Plant(_, v) => v * 8,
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
    let l = w.ledger_mut(&me);
    *l = StoryLedger::default();
    l.runs.push(StoryRun {
        chain: chain.id.into(),
        step: step.id.into(),
        chapter: 1,
        since: day,
        due: day,
        region,
        last: None,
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
    let content = Content::grand_strategy_bundled().unwrap();
    let mut answered = 0;
    let mut seen = BTreeSet::new();
    for n in &content.strategy.as_ref().unwrap().nations {
        let mut base = World::new(&content, n.country.clone(), 5).unwrap();
        base.advance(&content, DaySpan::new(60)).unwrap();
        for chain in chains() {
            let own = of_nation(chain, &n.country);
            // Shared stories are told once per system; one power stands for all.
            if !own && (n.country.0 != "BRA" || matches!(chain.scope, Scope::Nation(_))) {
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
                    let desk = on_the_desk(&content, &base, chain, step);
                    let pending = desk.st().decisions[0].clone();
                    let card = desk.decision_card(&content, &pending).unwrap();
                    let here = format!("{} / {} / {rule}", chain.id, step.id);
                    assert_eq!(
                        card.options.iter().filter(|o| o.silent).count(),
                        1,
                        "{here}"
                    );
                    let why = desk.why_decision(&content, &pending).unwrap();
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
                        let quote = desk.strategy_quote(&content, &desk.player, &order);
                        if c.cash == 0 {
                            quote
                                .as_ref()
                                .unwrap_or_else(|e| panic!("{here}: {}: {e}", o.label));
                        }
                        let mut after = desk.clone();
                        after.st_mut().decisions.clear();
                        after.resolve_story(&content, &pending.event, o.index, false);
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
                            assert!(
                                desk.strategy_quote(&content, &me, &order).is_err(),
                                "{here}"
                            );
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

#[test]
fn every_story_opens_with_who_is_angry_and_since_when() {
    let told: BTreeMap<&str, &str> = since::SINCE.into_iter().collect();
    assert_eq!(told.len(), since::SINCE.len(), "a story is listed twice");
    let ids: BTreeSet<&str> = chains().map(|c| c.id).collect();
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
        for c in chains() {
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
    for c in chains().filter(|c| matches!(c.scope, Scope::System(_))) {
        let text = since::since(c.id).unwrap();
        let words: Vec<&str> = text.split(|l: char| !l.is_alphabetic()).collect();
        let named =
            (names.iter()).find(|n| words.contains(n) || n.contains(' ') && text.contains(**n));
        assert_eq!(named, None, "{}: {text}", c.id);
    }
}
