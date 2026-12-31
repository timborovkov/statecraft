//! Treaty partners bargain back, ask for what they need, and may leave the table.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(seed: u64) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id("GBR"), seed).unwrap();
    (content, world)
}
fn act(world: &mut World, content: &Content, order: StatecraftOrder) {
    let action = Action::Strategy {
        action: StrategyAction::Statecraft(order),
    };
    world.issue(content, action).unwrap();
    world.validate(content).unwrap();
}
fn craft(world: &World) -> &StatecraftState {
    &world.strategy.as_ref().unwrap().statecraft
}
fn treaties(world: &World, them: &CountryId) -> usize {
    (craft(world).treaties.iter())
        .filter(|t| t.binds(them) && t.binds(&world.player))
        .count()
}
/// A draft that the partner answers with a score in this range.
fn draft(
    world: &World,
    content: &Content,
    range: std::ops::Range<i32>,
) -> (CountryId, TreatyDraft) {
    use TreatyArticle as A;
    let gifts = [
        A::Investment,
        A::TradeAccess,
        A::TechnologySharing,
        A::JointResearch,
    ];
    let wishes = [
        A::CouncilSupport,
        A::TradeAccess,
        A::Investment,
        A::EnergySupply,
    ];
    // Something small for something dear makes a partner hesitate.
    let gifts: Vec<_> = gifts.into_iter().chain([A::Cash { size: 1 }]).collect();
    let wishes: Vec<_> = (wishes.into_iter())
        .chain([A::TechnologySharing, A::BasingRights])
        .collect();
    for code in [
        "FRA", "DEU", "IND", "JPN", "ITA", "TUR", "POL", "BRA", "EGY",
    ] {
        for g in &gifts {
            for w in &wishes {
                let d = TreatyDraft {
                    give: vec![g.clone()],
                    want: vec![w.clone()],
                    years: 5,
                    favour: false,
                };
                let them = id(code);
                let order = StrategyAction::Statecraft(StatecraftOrder::ProposeTreaty {
                    target: them.clone(),
                    draft: d.clone(),
                });
                let Ok(q) = world.strategy_quote(content, &world.player, &order) else {
                    continue;
                };
                if range.contains(&q.acceptance.unwrap().score()) {
                    return (them, d);
                }
            }
        }
    }
    panic!("no draft scores {range:?}");
}
fn propose(world: &mut World, content: &Content, them: &CountryId, d: &TreatyDraft) {
    act(
        world,
        content,
        StatecraftOrder::ProposeTreaty {
            target: them.clone(),
            draft: d.clone(),
        },
    );
}

#[test]
fn a_partner_that_gains_little_asks_for_what_it_needs() {
    let (content, mut world) = campaign(42);
    let (them, d) = draft(&world, &content, 0..EAGER);
    let wishes = world.treaty_wishes(&content, &world.player, &them);
    propose(&mut world, &content, &them, &d);
    assert_eq!(treaties(&world, &them), 0, "nothing is signed yet");
    let offer = craft(&world).offers.last().unwrap().clone();
    let StatecraftOfferKind::Counter {
        draft,
        yours,
        round,
    } = &offer.kind
    else {
        panic!("{offer:?}");
    };
    assert_eq!((yours, *round), (&d, 1));
    let extra: Vec<_> = (draft.want.iter())
        .filter(|x| !d.give.contains(x))
        .collect();
    assert_eq!(extra.len(), 1, "one demand at a time");
    assert!(wishes.iter().any(|(x, _)| x == extra[0]));
    assert!(
        !matches!(extra[0], TreatyArticle::Nuclear(_)),
        "a fair demand"
    );
    let words = world.counter_reason(&content, &offer).unwrap();
    assert!(
        words.contains("asks for") && words.contains("It says that"),
        "{words}"
    );
    // A save keeps the talks, and taking their terms signs their draft.
    let bytes = serde_json::to_vec(&world).unwrap();
    let copy: World = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(copy.hash(), world.hash());
    let extra = extra[0].clone();
    act(
        &mut world,
        &content,
        StatecraftOrder::AnswerOffer {
            offer: offer.id,
            accept: true,
        },
    );
    assert!(craft(&world).offers.is_empty());
    let signed = (craft(&world).treaties.iter())
        .any(|t| t.binds(&them) && t.gives(&world.player).contains(&extra));
    // A parliament may have to vote on a trade deal first.
    assert!(signed || extra.immediate() || matches!(extra, TreatyArticle::Trade(_)));
}
#[test]
fn holding_firm_wins_ends_in_last_terms_or_breaks_the_talks() {
    let (mut won, mut last, mut left) = (0, 0, 0);
    let mut willing = 0;
    for (range, seeds) in [(0..EAGER, 1..9), (-24..-6, 1..17)] {
        if range.start < 0 {
            willing = won;
        }
        for seed in seeds {
            let (content, mut world) = campaign(seed);
            let (them, d) = draft(&world, &content, range.clone());
            propose(&mut world, &content, &them, &d);
            let Some(offer) = craft(&world).offers.last().cloned() else {
                continue;
            };
            let before = world
                .strategy
                .as_ref()
                .unwrap()
                .opinion(&world.player, &them);
            act(
                &mut world,
                &content,
                StatecraftOrder::HoldFirm { offer: offer.id },
            );
            match craft(&world).offers.last() {
                Some(o) => {
                    assert!(matches!(
                        o.kind,
                        StatecraftOfferKind::Counter { round: 2, .. }
                    ));
                    // Last terms are last.
                    let again =
                        StrategyAction::Statecraft(StatecraftOrder::HoldFirm { offer: o.id });
                    let error = world
                        .strategy_quote(&content, &world.player, &again)
                        .unwrap_err();
                    assert!(error.contains("last terms"), "{error}");
                    last += 1;
                }
                None if treaties(&world, &them) > 0 => won += 1,
                None => {
                    let now = world
                        .strategy
                        .as_ref()
                        .unwrap()
                        .opinion(&world.player, &them);
                    assert!(now < before);
                    left += 1;
                }
            }
        }
    }
    println!("{willing} of 8 willing partners gave way; {won} {last} {left}");
    assert!(won > 0 && last > 0 && left > 0, "{won} {last} {left}");
    // The ambassador says "probably" to a draft that they would sign as it is.
    assert!(willing >= 6, "{willing} of 8");
}
#[test]
fn an_eager_partner_signs_at_once() {
    let (content, mut world) = campaign(42);
    let (them, d) = draft(&world, &content, EAGER..90);
    propose(&mut world, &content, &them, &d);
    assert!(craft(&world).offers.is_empty());
}
