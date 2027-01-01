//! What a new player reads and is asked in the first year has to make sense.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str, seed: u64) -> (Content, World) {
    begin(Content::grand_strategy_bundled().unwrap(), player, seed)
}
fn begin(content: Content, player: &str, seed: u64) -> (Content, World) {
    let mut world = World::new(&content, id(player), seed).unwrap();
    let nations = &mut world.strategy.as_mut().unwrap().nations;
    nations.get_mut(&id(player)).unwrap().influence = INFLUENCE_CAP;
    (content, world)
}
fn st(world: &World) -> &StrategyState {
    world.strategy.as_ref().unwrap()
}
fn advance(world: &mut World, content: &Content, days: u32) {
    world.advance(content, DaySpan::new(days)).unwrap();
}
fn arm(world: &mut World, content: &Content, flashpoint: FlashpointId, side: usize) -> String {
    let action = StrategyAction::Statecraft(StatecraftOrder::Flashpoint {
        flashpoint,
        action: FlashpointMove::Arm { side },
    });
    let me = world.player.clone();
    let quote = world.strategy_quote(content, &me, &action).unwrap();
    world.issue(content, Action::Strategy { action }).unwrap();
    let news = &world.events.last().unwrap().text;
    format!("{} / {news}", quote.lines[0])
}

#[test]
fn a_party_to_a_dispute_arms_itself_and_not_its_own_capital() {
    for (player, dispute, side) in [
        ("ISR", FlashpointId::Levant, 0),
        ("CHN", FlashpointId::Taiwan, 1),
        ("CHN", FlashpointId::SouthChinaSea, 1),
        ("IND", FlashpointId::Kashmir, 0),
        ("PAK", FlashpointId::Kashmir, 1),
        ("IRN", FlashpointId::Gulf, 1),
        ("SAU", FlashpointId::Gulf, 0),
        ("PRK", FlashpointId::Korea, 1),
    ] {
        assert_eq!(dispute.info().own_side(player), Some(side), "{player}");
        let (content, mut world) = begin(Content::grand_strategy_world().unwrap(), player, 1);
        let text = arm(&mut world, &content, dispute, side);
        assert!(text.contains("your own weapons"), "{player}: {text}");
        assert!(text.contains("moves more weapons"), "{player}: {text}");
        assert!(!text.contains("sends arms"), "{player}: {text}");
    }
    // A friend still sends them, and the name of the side fits into the sentence.
    let (content, mut world) = campaign("USA", 1);
    let text = arm(&mut world, &content, FlashpointId::Gulf, 0);
    assert!(
        text.contains("sends arms to the Gulf monarchies."),
        "{text}"
    );
}
#[test]
fn members_of_nato_and_the_union_sign_no_pacts_against_fighting_each_other() {
    let (content, mut world) = campaign("GBR", 1);
    let pledged = |w: &World, a: &str, b: &str| {
        let orgs = &st(w).statecraft.orgs;
        orgs.pledged(a, b).map(|o| o.key.clone())
    };
    assert_eq!(pledged(&world, "GBR", "TUR").as_deref(), Some("nato"));
    assert_eq!(pledged(&world, "FIN", "ITA").as_deref(), Some("eu"));
    assert_eq!(pledged(&world, "GBR", "RUS"), None);
    let offer = |target| StrategyAction::ProposePact {
        target: id(target),
        pact: Pact::Nonaggression,
    };
    let error = world
        .strategy_quote(&content, &id("GBR"), &offer("FIN"))
        .unwrap_err();
    assert!(error.contains("members of the European Union"), "{error}");
    let quote = world.strategy_quote(&content, &id("GBR"), &offer("IND"));
    assert!(quote.is_ok(), "{quote:?}");

    // The promise binds: neither can attack the other.
    for (a, b) in [("GBR", "FIN"), ("FIN", "ITA")] {
        let war = StrategyAction::DeclareWar {
            target: id(b),
            goal: WarGoal::Humiliate,
        };
        let error = world.strategy_quote(&content, &id(a), &war).unwrap_err();
        assert!(error.contains("already promised"), "{error}");
    }
    // An offer from a save of before is overtaken, not signed.
    let mut old = world.clone();
    let day = old.day;
    let state = old.strategy.as_mut().unwrap();
    let number = state.next_id;
    state.next_id += 1;
    state.proposals.push(Proposal {
        id: number,
        from: id("FIN"),
        kind: ProposalKind::Pact(Pact::Nonaggression),
        expires: CampaignDay::new(day.units() + 30),
    });
    let accept = StrategyAction::Respond {
        proposal: number,
        accept: true,
    };
    old.issue(&content, Action::Strategy { action: accept })
        .unwrap();
    let said: Vec<&str> = old.events.iter().map(|e| e.text.as_str()).collect();
    assert!(
        said.iter().any(|t| t.contains("overtaken the offer")),
        "{said:?}"
    );
    assert!(!said.iter().any(|t| t.contains("signed with Finland")));

    // A country that joins in the middle of a month keeps no older pact with a member.
    let (gbr, ukr) = (id("GBR"), id("UKR"));
    let mut joined = world.clone();
    advance(&mut joined, &content, 9);
    let state = joined.strategy.as_mut().unwrap();
    let between = |r: &&mut Relation| r.a == gbr && r.b == ukr;
    let r = state.relations.iter_mut().find(between).unwrap();
    r.pacts = vec![Pact::Nonaggression];
    let nato = (state.statecraft.orgs.list.iter_mut()).find(|o| o.key == "nato");
    let members = &mut nato.unwrap().members;
    let mut seat = members.iter().find(|m| m.code == "GBR").unwrap().clone();
    seat.code = "UKR".into();
    members.push(seat);
    members.sort_by(|a, b| a.code.cmp(&b.code));
    assert!(pledged(&joined, "GBR", "UKR").is_some());
    advance(&mut joined, &content, 1);
    assert!(!st(&joined).has_pact(&gbr, &ukr, Pact::Nonaggression));
    joined.validate(&content).unwrap();

    // A save from before this rule may hold such a pact; it lapses as well.
    let state = world.strategy.as_mut().unwrap();
    for r in &mut state.relations {
        if r.a == id("CAN") && r.b == id("FRA") {
            r.pacts.push(Pact::Nonaggression);
            r.pacts.sort();
        }
    }
    assert!(st(&world).has_pact(&id("CAN"), &id("FRA"), Pact::Nonaggression));
    advance(&mut world, &content, 365);
    world.validate(&content).unwrap();
    for r in &st(&world).relations {
        assert!(
            !r.pacts.contains(&Pact::Nonaggression) || pledged(&world, &r.a.0, &r.b.0).is_none(),
            "{} and {}",
            r.a.0,
            r.b.0
        );
    }
}
#[test]
fn only_makers_sell_arms_and_only_to_those_who_need_them() {
    use TreatyArticle as A;
    let (content, mut world) = campaign("GBR", 1);
    let fits = |w: &World, giver: &str, taker: &str, article: &A| {
        w.sensible_article(&content, &id(giver), &id(taker), article)
    };
    // Turkey has works of its own, but Britain makes most of what it needs.
    assert!(!fits(&world, "TUR", "GBR", &A::ArmsSales));
    assert!(!fits(&world, "SAU", "EGY", &A::ArmsSales), "no maker");
    assert!(fits(&world, "USA", "SAU", &A::ArmsSales));
    assert!(fits(&world, "GBR", "SAU", &A::ArmsSales));
    // Britain sells more fuel than it buys in 2000, and pays its debts.
    assert!(!fits(&world, "ZAF", "GBR", &A::EnergySupply));
    assert!(fits(&world, "RUS", "DEU", &A::EnergySupply));
    assert!(!fits(&world, "GBR", "ITA", &A::DebtRelief));

    // Nothing else reaches the desk in the first year.
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..365 {
        advance(&mut world, &content, 1);
        for o in &st(&world).statecraft.offers {
            if !seen.insert(o.id) {
                continue;
            }
            let StatecraftOfferKind::Treaty(d) = &o.kind else {
                continue;
            };
            for x in &d.give {
                assert!(fits(&world, &o.from.0, "GBR", x), "{o:?}");
            }
            for x in &d.want {
                assert!(fits(&world, "GBR", &o.from.0, x), "{o:?}");
            }
        }
    }
}
