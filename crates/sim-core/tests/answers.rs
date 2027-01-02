//! Every answer to every card changes the world, and the foreign minister settles only
//! small matters, only when told to.
use sim_core::*;
use std::collections::{BTreeMap, BTreeSet};

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn st(world: &World) -> &StrategyState {
    world.strategy.as_ref().unwrap()
}
fn fund(world: &mut World) {
    let me = world.player.clone();
    let nations = &mut world.strategy.as_mut().unwrap().nations;
    nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
}
fn craft(order: StatecraftOrder) -> StrategyAction {
    StrategyAction::Statecraft(order)
}
/// Every question on the desk with all its answers: number, kind, and labelled orders.
type Question = (u64, String, Vec<(String, StrategyAction)>);
fn questions(world: &World, content: &Content) -> Vec<Question> {
    let me = &world.player;
    let s = st(world);
    let mut out: Vec<Question> = vec![];
    let yes_no = |order: &dyn Fn(bool) -> StrategyAction| {
        vec![
            ("yes".to_string(), order(true)),
            ("no".to_string(), order(false)),
        ]
    };
    for d in &s.decisions {
        let card = world.decision_card(content, d).unwrap();
        let answers = card.options.iter().map(|o| {
            let order = StrategyAction::ResolveDecision {
                decision: d.id,
                option: o.index,
            };
            (o.label.clone(), order)
        });
        out.push((d.id, format!("decision {}", d.event), answers.collect()));
    }
    for p in &s.proposals {
        let mut answers = yes_no(&|accept| StrategyAction::Respond {
            proposal: p.id,
            accept,
        });
        if matches!(p.kind, ProposalKind::CallToArms { .. }) {
            let aid = StatecraftOrder::AnswerCallWithAid { proposal: p.id };
            answers.push(("aid".into(), craft(aid)));
        }
        out.push((p.id, format!("proposal {:?}", p.kind), answers));
    }
    for o in &s.statecraft.offers {
        let answers = yes_no(&|accept| {
            craft(StatecraftOrder::AnswerOffer {
                offer: o.id,
                accept,
            })
        });
        out.push((o.id, format!("offer {:?}", o.kind), answers));
    }
    for t in &s.statecraft.embassies.troubles {
        let answers = t.answers(me).iter().enumerate().map(|(option, a)| {
            let order = EmbassyOrder::Settle {
                trouble: t.id,
                option,
            };
            (a.label.to_string(), craft(StatecraftOrder::Embassy(order)))
        });
        out.push((t.id, format!("trouble {:?}", t.kind), answers.collect()));
    }
    for d in &s.statecraft.espionage.dilemmas {
        let answers = d.answers().into_iter().enumerate().map(|(option, a)| {
            let order = IntelligenceOrder::Settle {
                dilemma: d.id,
                option,
            };
            (
                a.label.to_string(),
                craft(StatecraftOrder::Intelligence(order)),
            )
        });
        out.push((d.id, format!("dilemma {}", d.title()), answers.collect()));
    }
    for r in &s.finance.requests {
        let answers = yes_no(&|accept| {
            StrategyAction::Finance(FinanceOrder::AnswerLoan {
                request: r.id,
                accept,
            })
        });
        out.push((r.id, "loan".into(), answers));
    }
    for c in &s.theatre.skirmishes {
        let answers = ClashAnswer::ALL.iter().map(|answer| {
            let order = TheatreOrder::AnswerClash {
                clash: c.id,
                answer: *answer,
            };
            (answer.label().to_string(), StrategyAction::Theatre(order))
        });
        out.push((c.id, "clash".into(), answers.collect()));
    }
    for o in &s.theatre.offers {
        let answers = yes_no(&|accept| {
            StrategyAction::Theatre(TheatreOrder::AnswerSettlement {
                offer: o.id,
                accept,
            })
        });
        out.push((o.id, "settlement".into(), answers));
    }
    for m in &s.nuclear.matters {
        let choices = world.nuclear_choices(content, m).into_iter();
        let answers = choices.map(|(choice, _)| {
            let order = NuclearOrder::Answer {
                matter: m.id,
                choice,
            };
            (choice.label().to_string(), StrategyAction::Nuclear(order))
        });
        out.push((m.id, "nuclear".into(), answers.collect()));
    }
    for m in &s.unions.matters {
        let choices = world.union_choices(content, m).into_iter();
        let answers = choices.map(|(choice, _)| {
            let order = UnionOrder::AnswerUnionMatter {
                matter: m.id,
                choice,
            };
            (format!("{choice:?}"), StrategyAction::Union(order))
        });
        out.push((m.id, "union".into(), answers.collect()));
    }
    out
}
/// Give an answer in a copy of the world. What remains is the world without the record of
/// which button was pressed: the diary, the memory of stories, and running numbers.
fn after(world: &World, content: &Content, order: &StrategyAction) -> Option<World> {
    let mut copy = world.clone();
    let action = Action::Strategy {
        action: order.clone(),
    };
    copy.issue(content, action).ok()?;
    copy.events.clear();
    let s = copy.strategy.as_mut().unwrap();
    s.stories = Default::default();
    s.next_id = 0;
    Some(copy)
}
fn same(a: &World, b: &World) -> bool {
    a.countries == b.countries && a.strategy == b.strategy
}
/// Play a campaign and return every question with two answers that lead to the same world,
/// or with fewer than two answers that can be given.
fn idle_questions(player: &str, seed: u64, days: u32) -> (BTreeMap<String, u32>, Vec<String>) {
    let content = Content::grand_strategy_world().unwrap();
    let mut world = World::new(&content, id(player), seed).unwrap();
    let mut seen = BTreeSet::new();
    let (mut kinds, mut idle) = (BTreeMap::new(), vec![]);
    for _ in 0..days {
        world.advance(&content, DaySpan::new(1)).unwrap();
        for (number, kind, answers) in questions(&world, &content) {
            if !seen.insert(number) {
                continue;
            }
            let class = kind.split_whitespace().next().unwrap().to_string();
            *kinds.entry(class).or_insert(0) += 1;
            let mut funded = world.clone();
            fund(&mut funded);
            let given: Vec<(String, World)> = (answers.iter())
                .filter_map(|(label, o)| Some((label.clone(), after(&funded, &content, o)?)))
                .collect();
            let here = format!("{player} {seed} day {}: {kind}", world.day.units());
            if given.len() < 2 {
                idle.push(format!(
                    "{here}: {} of {} answers",
                    given.len(),
                    answers.len()
                ));
            }
            for (i, (a, x)) in given.iter().enumerate() {
                for (b, y) in &given[i + 1..] {
                    if same(x, y) {
                        idle.push(format!("{here}: “{a}” and “{b}” end the same"));
                    }
                }
            }
        }
    }
    (kinds, idle)
}

#[test]
fn every_card_can_change_the_outcome() {
    let (kinds, idle) = idle_questions("GBR", 3, 365);
    assert!(kinds.len() >= 3, "{kinds:?}");
    assert!(idle.is_empty(), "{idle:#?}");
}

#[test]
fn a_poor_government_is_not_asked_for_what_it_cannot_pay() {
    // Pyongyang used to get requests for state visits that it could only decline.
    let (_, idle) = idle_questions("PRK", 1, 300);
    assert!(idle.is_empty(), "{idle:#?}");
}

/// A country and its content on the day before the minister's first work.
fn ministry(code: &str, seed: u64, errands: &[Errand]) -> (Content, World) {
    let content = Content::grand_strategy_world().unwrap();
    let mut world = World::new(&content, id(code), seed).unwrap();
    assert!(Errand::ALL.iter().all(|e| !world.delegated(*e)));
    for errand in errands {
        let order = StatecraftOrder::Instruct {
            errand: *errand,
            on: true,
        };
        let action = craft(order);
        world.issue(&content, Action::Strategy { action }).unwrap();
        assert!(world.delegated(*errand));
    }
    (content, world)
}
fn reports(world: &World) -> Vec<&str> {
    (world.events.iter())
        .filter(|e| e.text.starts_with(MINISTER_REPORTS))
        .map(|e| e.text.as_str())
        .collect()
}
/// Papers that wait in the tray and belong to one of the minister's errands.
fn small_papers(world: &World, content: &Content) -> usize {
    let s = st(world);
    let offers = (s.statecraft.offers.iter())
        .filter(|o| !matches!(o.kind, StatecraftOfferKind::Ally(_)))
        .filter(|o| world.offer_can_wait(content, o));
    let pacts = (s.proposals.iter()).filter(|p| world.proposal_can_wait(content, p));
    let troubles = &s.statecraft.embassies.troubles;
    let troubles = (troubles.iter()).filter(|t| world.trouble_can_wait(content, t));
    let loans = (s.finance.requests.iter()).filter(|r| world.loan_can_wait(content, r));
    offers.count() + pacts.count() + troubles.count() + loans.count()
}

#[test]
fn the_foreign_minister_settles_small_matters_only_when_told_to() {
    let (content, mut alone) = ministry("GBR", 3, &[]);
    let (_, mut world) = ministry("GBR", 3, Errand::ALL);
    let (mut waited, mut left) = (0, 0);
    for day in 1..=365 {
        alone.advance(&content, DaySpan::new(1)).unwrap();
        world.advance(&content, DaySpan::new(1)).unwrap();
        waited += small_papers(&alone, &content);
        left += small_papers(&world, &content);
        if day == 120 {
            // The minister's orders repeat themselves from the player's own.
            assert!(!reports(&world).is_empty());
            assert!(persistence::replay(&world, &content).unwrap() == world);
        }
    }
    assert!(reports(&alone).is_empty(), "{:?}", reports(&alone));
    let told = reports(&world);
    assert!(
        !told.is_empty() && left * 10 < waited,
        "{left} of {waited}: {told:?}"
    );
    // Every report names what was done; an acceptance or refusal also says why.
    for text in told {
        assert!(text.ends_with('.') || text.ends_with(")."), "{text}");
    }
    // The instruction survives saving, can be taken back once, and does not follow the
    // player into another government.
    let saved = persistence::encode(&world, &content).unwrap();
    let back = persistence::decode(&saved, &content).unwrap();
    assert!(back == world && back.delegated(Errand::Votes));
    let stop = Action::Strategy {
        action: craft(StatecraftOrder::Instruct {
            errand: Errand::Votes,
            on: false,
        }),
    };
    world.issue(&content, stop.clone()).unwrap();
    assert!(!world.delegated(Errand::Votes));
    assert!(world.issue(&content, stop).is_err());
    let country = id("IRL");
    let action = StrategyAction::TakeOver { country };
    world.issue(&content, Action::Strategy { action }).unwrap();
    assert!(Errand::ALL.iter().all(|e| !world.delegated(*e)));
}

/// Whether to help after a disaster is the player's own decision, whatever its size.
#[test]
fn the_minister_never_answers_for_the_player_after_a_disaster() {
    let (content, mut world) = ministry("IND", 1, Errand::ALL);
    let cards = |world: &World| -> Vec<PendingDecision> {
        (st(world).decisions.iter())
            .filter(|d| {
                let about = ["wait:", "shock:", "fever:"];
                about.iter().any(|start| d.event.starts_with(start))
            })
            .cloned()
            .collect()
    };
    let mut seen = BTreeSet::new();
    for _ in 0..120 {
        let before = cards(&world);
        world.advance(&content, DaySpan::new(1)).unwrap();
        let after = cards(&world);
        for card in before {
            // A card leaves the desk only when its time is up.
            assert!(
                card.expires <= world.day || after.contains(&card),
                "{card:?}"
            );
        }
        seen.extend(after.into_iter().map(|c| c.event));
    }
    assert!(!seen.is_empty(), "no disaster to decide on");
    let me = &world.player;
    for entry in (world.journal.iter()).filter(|e| e.ai && &e.command.issuer == me) {
        let Action::Strategy { action } = &entry.command.action else {
            panic!("{entry:?}");
        };
        assert!(
            !matches!(
                action,
                StrategyAction::ResolveDecision { .. } | StrategyAction::Shock(_)
            ),
            "{entry:?}"
        );
    }
}

/// The minister works for every country alike: a visit is proposed and a little money is
/// asked for, and the next day both are settled and reported. What is little is measured
/// by the country's own output, so in the very smallest the loan is left to the player.
#[test]
fn the_foreign_minister_works_for_every_country() {
    let content = Content::grand_strategy_world().unwrap();
    assert!(content.countries.len() >= 175);
    let (mut wrong, mut lenders) = (vec![], 0);
    for country in &content.countries {
        let me = country.id.clone();
        let mut world = World::new(&content, me.clone(), 1).unwrap();
        let from = id(if me == id("IRL") { "NOR" } else { "IRL" });
        let expires = CampaignDay::new(world.day.units() + 30);
        let state = world.strategy.as_mut().unwrap();
        let number = state.next_id;
        state.next_id += 2;
        state.statecraft.standing.extend(Errand::ALL);
        state.statecraft.offers.push(StatecraftOffer {
            id: number,
            from: from.clone(),
            kind: StatecraftOfferKind::Embassy(EmbassyOffer::Visit),
            expires,
        });
        state.finance.requests.push(LoanRequest {
            id: number + 1,
            from,
            amount: Money(1),
            rate: 500,
            expires,
        });
        let small = world.loan_can_wait(&content, &st(&world).finance.requests[0]);
        lenders += usize::from(small);
        world.advance(&content, DaySpan::new(1)).unwrap();
        let s = st(&world);
        let visit = s.statecraft.offers.iter().any(|o| o.id == number);
        let loan = s.finance.requests.iter().any(|r| r.id == number + 1);
        let told = reports(&world);
        if visit || loan == small || told.len() < 1 + usize::from(small) {
            wrong.push((me, visit, loan, told.join(" ")));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert!(lenders > 150, "{lenders}");
}
