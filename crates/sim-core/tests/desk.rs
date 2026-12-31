//! What reaches the player's desk: from whom, why now, and whether it can wait.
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

/// One paper on the desk: who sent it, why it came, and whether it waits in the tray.
struct Paper {
    from: Option<CountryId>,
    why: String,
    waits: bool,
    what: String,
}
fn desk(world: &World, content: &Content) -> Vec<(u64, Paper)> {
    let me = &world.player;
    let s = st(world);
    let mut found = vec![];
    let mut add = |id, from: Option<&CountryId>, why, waits, what: String| {
        let from = from.cloned();
        found.push((
            id,
            Paper {
                from,
                why,
                waits,
                what,
            },
        ));
    };
    for d in &s.decisions {
        // Disasters and epidemics say what happened in their own text.
        if let Some(why) = world.why_decision(content, d) {
            add(d.id, None, why, world.decision_can_wait(d), d.event.clone());
        } else {
            assert!(d.event.starts_with("shock:"), "{} has no reason", d.event);
        }
    }
    for p in &s.proposals {
        let why = world.why_proposal(content, p);
        let waits = world.proposal_can_wait(content, p);
        add(p.id, Some(&p.from), why, waits, format!("{:?}", p.kind));
    }
    for o in &s.statecraft.offers {
        let why = world.why_offer(content, o);
        let waits = world.offer_can_wait(content, o);
        add(o.id, Some(&o.from), why, waits, format!("{:?}", o.kind));
    }
    for t in &s.statecraft.embassies.troubles {
        let why = world.why_trouble(content, t);
        let waits = world.trouble_can_wait(content, t);
        add(t.id, Some(t.other(me)), why, waits, format!("{:?}", t.kind));
    }
    for r in &s.finance.requests {
        let why = world.why_loan(content, r);
        let waits = world.loan_can_wait(content, r);
        add(r.id, Some(&r.from), why, waits, "loan".into());
    }
    for (o, m) in world.org_player_votes() {
        if o.close() {
            let why = world.why_vote(content, o, m);
            let waits = world.vote_can_wait(content, o, m);
            add(m.id, None, why, waits, m.kind.title(content));
        }
    }
    found
}

#[test]
fn britain_hears_from_its_neighbours_and_partners_and_reads_why() {
    let content = Content::grand_strategy_world().unwrap();
    let gbr = id("GBR");
    // Seed 3 used to bring Gambia on the first day and Haiti in July.
    let mut world = World::new(&content, gbr.clone(), 3).unwrap();
    for near in ["FRA", "USA", "IRL"] {
        let close = world.closeness(&content, &gbr, &id(near));
        assert!(world.heard(&content, &id(near)), "{near}: {close}");
        for far in ["HTI", "WSM", "SUR", "GNB", "MLI"] {
            let distant = world.closeness(&content, &gbr, &id(far));
            assert!(close > distant * 2, "{near} {close}, {far} {distant}");
            assert!(!world.heard(&content, &id(far)), "{far}: {distant}");
        }
    }
    let mut seen = BTreeSet::new();
    let mut senders: BTreeMap<String, i32> = BTreeMap::new();
    let (mut stops, mut waiting) = (0, 0);
    for _ in 0..365 {
        world.advance(&content, DaySpan::new(1)).unwrap();
        // A letter is a real question on the day it arrives: the player can say yes.
        for o in &st(&world).statecraft.offers {
            if !seen.contains(&o.id) {
                let answer = StrategyAction::Statecraft(StatecraftOrder::AnswerOffer {
                    offer: o.id,
                    accept: true,
                });
                let quote = world.strategy_quote(&content, &gbr, &answer);
                assert!(quote.is_ok(), "{:?} from {}: {quote:?}", o.kind, o.from.0);
            }
        }
        for (number, paper) in desk(&world, &content) {
            if !seen.insert(number) {
                continue;
            }
            let Paper {
                from,
                why,
                waits,
                what,
            } = paper;
            assert!(why.len() > 20 && why.ends_with('.'), "{what}: {why:?}");
            assert!(!why.contains('{') && !why.contains("  "), "{what}: {why}");
            if waits {
                waiting += 1;
            } else {
                stops += 1;
            }
            if let Some(from) = from {
                assert!(
                    world.heard(&content, &from),
                    "{what} from {}, who has nothing to do with Britain: {why}",
                    from.0
                );
                *senders.entry(from.0).or_default() += 1;
            }
        }
    }
    println!("{stops} stops, {waiting} in the tray, {senders:?}");
    assert!(stops + waiting > 0);
    world.validate(&content).unwrap();
}

/// Great powers, poor states, one-party states and islands all get the same rules.
#[test]
fn every_kind_of_country_hears_from_those_who_matter_to_it() {
    let content = Content::grand_strategy_world().unwrap();
    let players = ["USA", "RUS", "CHN", "NGA", "HTI", "PRK", "SAU", "NZL"];
    std::thread::scope(|scope| {
        for (seed, code) in players.into_iter().enumerate() {
            let content = &content;
            scope.spawn(move || {
                let mut world = World::new(content, id(code), 1 + seed as u64).unwrap();
                let mut seen = BTreeSet::new();
                for _ in 0..90 {
                    world.advance(content, DaySpan::new(1)).unwrap();
                    for o in &st(&world).statecraft.offers {
                        let StatecraftOfferKind::Treaty(d) = &o.kind else {
                            continue;
                        };
                        let lists = [
                            (&o.from, &world.player, &d.give),
                            (&world.player, &o.from, &d.want),
                        ];
                        for (giver, taker, list) in lists {
                            for a in list.iter().filter(|_| !seen.contains(&o.id)) {
                                let fits = world.sensible_article(content, giver, taker, a);
                                assert!(fits, "{code}: {a:?} from {}", giver.0);
                            }
                        }
                    }
                    for (number, p) in desk(&world, content) {
                        if seen.insert(number) {
                            assert!(
                                p.why.len() > 20 && p.why.ends_with('.'),
                                "{code}: {}",
                                p.what
                            );
                            if let Some(from) = &p.from {
                                assert!(
                                    world.heard(content, from),
                                    "{code}: {} {}",
                                    from.0,
                                    p.what
                                );
                            }
                        }
                    }
                }
            });
        }
    });
}

/// Nobody writes who has nothing at all to do with the player, however few ties there are.
#[test]
fn a_government_without_a_tie_stays_silent() {
    let content = Content::grand_strategy_world().unwrap();
    for code in ["HTI", "WSM", "MNG", "GBR"] {
        let world = World::new(&content, id(code), 1).unwrap();
        for c in world.countries.keys().filter(|c| **c != world.player) {
            let tied = !world.shared_ties(&content, &world.player, c).is_empty();
            assert!(tied || !world.heard(&content, c), "{code} and {}", c.0);
        }
    }
}

/// A paper in the tray keeps nobody else from writing.
#[test]
fn a_paper_in_the_tray_does_not_silence_the_others() {
    let content = Content::grand_strategy_world().unwrap();
    let senders = |kind: Option<StatecraftOfferKind>| {
        let mut world = World::new(&content, id("GBR"), 2).unwrap();
        let state = world.strategy.as_mut().unwrap();
        if let Some(kind) = kind {
            let number = state.next_id;
            state.next_id += 1;
            state.statecraft.offers.push(StatecraftOffer {
                id: number,
                from: id("LUX"),
                kind,
                expires: CampaignDay::new(200),
            });
        }
        let mut seen = BTreeSet::new();
        for _ in 0..60 {
            world.advance(&content, DaySpan::new(1)).unwrap();
            let offers = st(&world).statecraft.offers.iter();
            seen.extend(offers.map(|o| o.from.0.clone()));
        }
        seen.remove("LUX");
        seen
    };
    let undisturbed = senders(None);
    assert!(!undisturbed.is_empty(), "nobody writes in sixty days");
    let visit = StatecraftOfferKind::Embassy(EmbassyOffer::Visit);
    assert!(!senders(Some(visit)).is_empty());
}

#[test]
fn a_lost_vote_is_a_chance_to_bargain_or_to_take_a_stand() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id("GBR"), 2000).unwrap();
    fund(&mut world);
    let nato = |w: &World| st(w).statecraft.orgs.find("nato").unwrap().clone();
    let org = nato(&world).id;
    let day = world.day;
    // Somebody else asks for sanctions, and other members are against it.
    let motion = {
        let state = world.strategy.as_mut().unwrap();
        let number = state.next_id;
        state.next_id += 1;
        let list = &mut state.statecraft.orgs.list;
        let o = list.iter_mut().find(|o| o.id == org).unwrap();
        o.motions.clear();
        o.motions.push(OrgMotion {
            id: number,
            kind: OrgMotionKind::Sanction { target: id("CHN") },
            sponsor: Some("USA".into()),
            vote_on: CampaignDay::new(day.units() + 30),
            pressure: BTreeMap::new(),
            lobbied: vec![],
            ballot: None,
            stand: None,
        });
        number
    };
    let outlook = |w: &World| {
        let o = nato(w);
        w.org_outlook(&content, &o, o.motion(motion).unwrap())
    };
    let press = |w: &mut World, by: i32| {
        let codes: Vec<String> = nato(w).members.iter().map(|m| m.code.clone()).collect();
        let list = &mut w.strategy.as_mut().unwrap().statecraft.orgs.list;
        let o = list.iter_mut().find(|o| o.id == org).unwrap();
        for code in codes.into_iter().filter(|c| c != "GBR") {
            o.motions[0].pressure.insert(code, by);
        }
    };
    // Everyone else agrees: under unanimity only Britain can stop it. Sanctions are worth
    // stopping the clock for, a new member is not, unless Britain is at odds with it.
    press(&mut world, 48);
    assert_eq!(outlook(&world), VoteOutlook::Veto);
    let waits = |w: &World, kind: OrgMotionKind| {
        let o = nato(w);
        let mut m = o.motion(motion).unwrap().clone();
        m.kind = kind;
        w.vote_can_wait(&content, &o, &m)
    };
    let sanction = OrgMotionKind::Sanction { target: id("CHN") };
    assert!(!waits(&world, sanction));
    for (opinion, waiting) in [(20, true), (-20, false)] {
        for r in &mut world.strategy.as_mut().unwrap().relations {
            if r.a == id("GBR") && r.b == id("IND") {
                r.opinion = opinion;
            }
        }
        let admit = OrgMotionKind::Admit { code: "IND".into() };
        assert_eq!(waits(&world, admit), waiting, "{opinion}");
    }
    // Everyone else is against it: nothing Britain says or arranges helps.
    press(&mut world, -48);
    assert_eq!(outlook(&world), VoteOutlook::Settled { passes: false });
    // One member stands in the way: talk to that one.
    press(&mut world, 48);
    let found = (-48..=48).find_map(|by| {
        let mut trial = world.clone();
        let list = &mut trial.strategy.as_mut().unwrap().statecraft.orgs.list;
        let o = list.iter_mut().find(|o| o.id == org).unwrap();
        o.motions[0].pressure.insert("FRA".into(), by);
        match outlook(&trial) {
            VoteOutlook::Open { support, voters } => Some((support, voters)),
            _ => None,
        }
    });
    assert_eq!(found, Some((true, vec!["FRA".into()])));

    // A public stand on a settled vote moves opinions and the ballot, and only once.
    press(&mut world, -48);
    let me = id("GBR");
    let take = |support| {
        StrategyAction::Statecraft(StatecraftOrder::Organisation(OrgOrder::Stand {
            org,
            motion,
            support,
        }))
    };
    let quote = world.strategy_quote(&content, &me, &take(true)).unwrap();
    assert!(quote.influence > 0 && quote.lines.len() > 1, "{quote:?}");
    let before = st(&world).opinion(&id("CHN"), &me);
    world
        .issue(&content, Action::Strategy { action: take(true) })
        .unwrap();
    assert!(st(&world).opinion(&id("CHN"), &me) < before);
    let m = nato(&world).motion(motion).unwrap().clone();
    assert_eq!((m.ballot, m.stand), (Some(Ballot::Yes), Some(true)));
    let again = world.strategy_quote(&content, &me, &take(false));
    assert!(again.unwrap_err().contains("already taken a stand"));
    // Having spoken for it, the delegation cannot be told to vote otherwise.
    for ballot in [Ballot::No, Ballot::Abstain] {
        let turn = StrategyAction::Statecraft(StatecraftOrder::Organisation(OrgOrder::Vote {
            org,
            motion,
            ballot,
        }));
        let error = world.strategy_quote(&content, &me, &turn).unwrap_err();
        assert!(error.contains("spoken for it in public"), "{error}");
    }
    world.validate(&content).unwrap();
    let text = serde_json::to_string(&world).unwrap();
    let back: World = serde_json::from_str(&text).unwrap();
    assert_eq!(back.hash(), world.hash());
}

#[test]
fn a_campaign_with_reasons_and_a_tray_replays_to_the_same_day() {
    let content = Content::grand_strategy_bundled().unwrap();
    let play = || {
        let mut world = World::new(&content, id("GBR"), 11).unwrap();
        world.advance(&content, DaySpan::new(200)).unwrap();
        world
    };
    let world = play();
    assert_eq!(world.hash(), play().hash());
    assert_eq!(persistence::replay(&world, &content).unwrap(), world);
}
