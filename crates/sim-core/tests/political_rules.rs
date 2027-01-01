//! Orders of the political half that could be repeated for free, outlived their reason or
//! promised what they did not do. Every case runs over several kinds of countries.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id(player), 7).unwrap();
    (content, world)
}
fn st(world: &World) -> &StrategyState {
    world.strategy.as_ref().unwrap()
}
fn st_mut(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
fn days(world: &mut World, content: &Content, n: u32) {
    world.advance(content, DaySpan::new(n)).unwrap();
    world.validate(content).unwrap();
}
fn quote(world: &World, content: &Content, action: &StrategyAction) -> Result<Quote, String> {
    world.strategy_quote(content, &world.player, action)
}
fn issue(world: &mut World, content: &Content, action: StrategyAction) -> Result<(), String> {
    let me = world.player.clone();
    st_mut(world).nations.get_mut(&me).unwrap().influence = INFLUENCE_CAP;
    world.issue(content, Action::Strategy { action })
}
fn ok(world: &mut World, content: &Content, action: StrategyAction) {
    let told = format!("{} {action:?}", world.player.0);
    issue(world, content, action).unwrap_or_else(|e| panic!("{told}: {e}"));
}
fn statecraft(order: OrgOrder) -> StrategyAction {
    StrategyAction::Statecraft(StatecraftOrder::Organisation(order))
}

// ---- Peace terms --------------------------------------------------------------

#[test]
fn a_new_war_ends_the_disarmament_that_the_old_peace_ordered() {
    for (victor, loser) in [("BRA", "TUR"), ("IND", "PAK"), ("USA", "CUB")] {
        let (content, mut world) = campaign(victor);
        let war = |goal| StrategyAction::DeclareWar {
            target: id(loser),
            goal,
        };
        ok(&mut world, &content, war(WarGoal::Disarm));
        let win = StrategyAction::Cheat(CheatOrder::EndWars { win: true });
        ok(&mut world, &content, win);
        let bound = |w: &World| st(w).nations[&id(loser)].disarmed_until;
        assert!(bound(&world).is_some(), "{loser}");
        days(&mut world, &content, 1100);
        assert!(bound(&world).is_some(), "the peace still holds for {loser}");
        ok(&mut world, &content, war(WarGoal::Humiliate));
        assert_eq!(world.clauses_of(&id(loser)).count(), 0);
        assert_eq!(bound(&world), None, "{loser} may defend itself");
    }
}

#[test]
fn a_second_victor_keeps_its_disarmament_when_the_first_peace_is_gone() {
    for (first, second, loser) in [("BRA", "DEU", "TUR"), ("IND", "CHN", "PAK")] {
        let (content, mut world) = campaign(loser);
        let until = |n| CampaignDay::new(n);
        for (at, holder, end) in [(1, first, 1500), (2, second, 1000)] {
            st_mut(&mut world).theatre.clauses.push(Clause {
                id: at,
                kind: ClauseKind::Disarmament,
                holder: id(holder),
                bound: id(loser),
                since: until(0),
                until: until(end),
                paid: 0,
                missed: 0,
            });
        }
        let me = id(loser);
        st_mut(&mut world)
            .nations
            .get_mut(&me)
            .unwrap()
            .disarmed_until = Some(until(1500));
        let tear = |clause| StrategyAction::Theatre(TheatreOrder::BreakClause { clause });
        ok(&mut world, &content, tear(1));
        let bound = |w: &World| st(w).nations[&id(loser)].disarmed_until;
        assert_eq!(bound(&world), Some(until(1000)), "{loser} and {second}");
        ok(&mut world, &content, tear(2));
        assert_eq!(bound(&world), None);
    }
}

// ---- Nuclear secrecy ----------------------------------------------------------

#[test]
fn changing_nuclear_secrecy_back_and_forth_earns_no_trust() {
    for code in ["CHN", "IND", "FRA", "USA", "PAK"] {
        let (content, mut world) = campaign(code);
        let me = id(code);
        let trust = |w: &World| -> Vec<i32> {
            w.countries
                .keys()
                .filter(|c| **c != me)
                .map(|c| w.trust(c, &me))
                .collect()
        };
        let set = |openness| StrategyAction::Nuclear(NuclearOrder::SetOpenness { openness });
        let start = st(&world).nuclear.nations[&me].policy.openness;
        let before = trust(&world);
        for _ in 0..3 {
            for o in NuclearOpenness::ALL.iter().filter(|o| **o != start) {
                ok(&mut world, &content, set(*o));
            }
            ok(&mut world, &content, set(start));
        }
        assert_eq!(trust(&world), before, "{code}");
        // The price of secrecy is paid once, and the quote names it.
        if start != NuclearOpenness::Open {
            ok(&mut world, &content, set(NuclearOpenness::Open));
        }
        let open = trust(&world);
        let q = quote(&world, &content, &set(NuclearOpenness::Secret)).unwrap();
        assert!(q.lines.iter().any(|l| l.contains("−5 trust")), "{q:?}");
        ok(&mut world, &content, set(NuclearOpenness::Secret));
        for (was, now) in open.iter().zip(trust(&world)) {
            assert_eq!(now, (was - 5).max(-100), "{code}");
        }
    }
}

// ---- Rebellions ---------------------------------------------------------------

#[test]
fn backing_a_government_again_and_again_wins_no_friends() {
    let mut tried = 0;
    for code in ["JPN", "BRA", "FRA", "EGY"] {
        let (content, mut world) = campaign(code);
        days(&mut world, &content, 30);
        let risings: Vec<(u64, CountryId)> = st(&world)
            .rebels
            .risings
            .iter()
            .filter(|r| r.country != code && world.countries.contains_key(&id(&r.country)))
            .map(|r| (r.id, id(&r.country)))
            .collect();
        for (rising, them) in risings {
            let side = RebelSide::Government;
            let back = StrategyAction::Rebellion(RebelOrder::Back { rising, side });
            let stop = StrategyAction::Rebellion(RebelOrder::StopBacking { rising });
            let opinion = |w: &World| st(w).opinion(&id(code), &them);
            let before = opinion(&world);
            if before > 90 || issue(&mut world, &content, back.clone()).is_err() {
                continue;
            }
            tried += 1;
            assert_eq!(opinion(&world), before + 8, "{code} helps {}", them.0);
            let q = quote(&world, &content, &stop).unwrap();
            assert!(q.lines.iter().any(|l| l.contains("−8 opinion")), "{q:?}");
            ok(&mut world, &content, stop.clone());
            for _ in 0..3 {
                ok(&mut world, &content, back.clone());
                ok(&mut world, &content, stop.clone());
            }
            assert_eq!(opinion(&world), before, "{code} helps {}", them.0);
        }
    }
    assert!(tried >= 3, "{tried}");
}

// ---- Campaigns for a new article ----------------------------------------------

/// The change under way, if the country may make one by this road.
fn propose(world: &mut World, content: &Content, route: AmendRoute) -> Option<Provision> {
    let me = world.player.clone();
    let to = *Provision::ALL
        .iter()
        .find(|to| world.amendment_bar(&me, **to, route).is_ok())?;
    let order = CharterOrder::Amend { to, route };
    issue(world, content, StrategyAction::Charter(order)).ok()?;
    Some(to)
}
fn swayed(world: &World, country: &CountryId) -> bool {
    let law = world.basic_law(country).unwrap();
    let a = law.amendment.as_ref().unwrap();
    world
        .amendment_road(country, a.route)
        .iter()
        .skip(a.step.into())
        .any(|s| {
            use AmendStep as S;
            matches!(s.step, S::Territories | S::Plebiscite | S::Delegates)
        })
}

#[test]
fn a_campaign_for_an_article_is_sold_only_where_a_vote_counts_it() {
    let canvass = StrategyAction::Charter(CharterOrder::Canvass);
    let (mut sold, mut refused) = (0, 0);
    for code in [
        "GBR", "TUR", "BRA", "CHN", "CUB", "SAU", "DEU", "IND", "USA",
    ] {
        for route in AmendRoute::ALL {
            let (content, mut world) = campaign(code);
            let me = id(code);
            let Some(to) = propose(&mut world, &content, *route) else {
                continue;
            };
            let counts = |w: &World| -> Vec<(String, i32)> {
                let campaign = w
                    .basic_law(&me)
                    .unwrap()
                    .amendment
                    .as_ref()
                    .unwrap()
                    .campaign;
                w.amendment_road(&me, *route)
                    .iter()
                    .map(|s| {
                        let reasons = w.amendment_reasons(&me, to, s, campaign);
                        (s.body.clone(), reasons.iter().map(|(_, v)| v).sum())
                    })
                    .collect()
            };
            if !swayed(&world, &me) {
                let e = quote(&world, &content, &canvass).expect_err(code);
                assert!(e.contains("swayed by a campaign"), "{code} {route:?}: {e}");
                refused += 1;
                continue;
            }
            for _ in 0..3 {
                let q = quote(&world, &content, &canvass).unwrap();
                let before = counts(&world);
                ok(&mut world, &content, canvass.clone());
                let gains: Vec<String> = before
                    .iter()
                    .zip(counts(&world))
                    .filter(|(was, now)| now.1 != was.1)
                    .map(|(was, now)| format!("{}: +{}", was.0, now.1 - was.1))
                    .collect();
                assert_eq!(q.lines.len(), gains.len(), "{code} {route:?}: {q:?}");
                for (line, gain) in q.lines.iter().zip(&gains) {
                    assert!(line.starts_with(gain), "{code} {route:?}: {line} {gain}");
                }
                sold += 1;
            }
        }
    }
    assert!(sold >= 6 && refused >= 6, "{sold} {refused}");
}

#[test]
fn other_governments_do_not_buy_a_campaign_that_no_vote_counts() {
    let (content, mut world) = campaign("FIN");
    let road = [
        ("GBR", AmendRoute::Regular),
        ("TUR", AmendRoute::Regular),
        ("CHN", AmendRoute::Regular),
        ("SAU", AmendRoute::Decree),
        ("USA", AmendRoute::Regular),
        ("DEU", AmendRoute::Regular),
        ("BRA", AmendRoute::Assembly),
    ];
    let far = CampaignDay::new(2000);
    for (code, route) in road {
        let to = *Provision::ALL
            .iter()
            .find(|to| world.amendment_bar(&id(code), **to, route).is_ok())
            .unwrap();
        let charters = &mut st_mut(&mut world).charters.countries;
        charters.get_mut(&id(code)).unwrap().amendment = Some(Amendment {
            to,
            route,
            started: CampaignDay::new(0),
            step: 0,
            next: far,
            campaign: 0,
            tallies: vec![],
        });
    }
    days(&mut world, &content, 540);
    let mut active = 0;
    for (code, _) in road {
        let law = world.basic_law(&id(code)).unwrap();
        let Some(a) = &law.amendment else { continue };
        if swayed(&world, &id(code)) {
            active += i32::from(a.campaign > 0);
        } else {
            assert_eq!(a.campaign, 0, "{code}");
        }
    }
    assert!(active > 0, "campaigns that count are still fought");
}

#[test]
fn postponed_elections_move_back_by_two_years() {
    for code in ["PAK", "MMR"] {
        let (content, mut world) = campaign(code);
        days(&mut world, &content, 60);
        let me = id(code);
        for answer in [InterimAnswer::Promise, InterimAnswer::Early] {
            let mut world = world.clone();
            let give = |answer| StrategyAction::Charter(CharterOrder::Interim { answer });
            let date = |w: &World| {
                let interim = w.basic_law(&me).unwrap().interim.unwrap();
                interim.promised.unwrap().units()
            };
            ok(&mut world, &content, give(answer));
            let first = date(&world);
            days(&mut world, &content, 20);
            ok(&mut world, &content, give(InterimAnswer::Delay));
            assert_eq!(date(&world), first + 720, "{code} {answer:?}");
        }
    }
}

// ---- Organisations ------------------------------------------------------------

#[test]
fn a_suspended_member_cannot_walk_back_into_a_full_seat() {
    let (_, first) = campaign("GBR");
    let suspended: Vec<(u64, String)> = st(&first)
        .statecraft
        .orgs
        .list
        .iter()
        .flat_map(|o| o.members.iter().map(move |m| (o.id, m)))
        .filter(|(_, m)| matches!(m.standing, OrgStanding::Suspended { .. }))
        .filter(|(_, m)| first.countries.contains_key(&id(&m.code)))
        .map(|(o, m)| (o, m.code.clone()))
        .collect();
    assert!(suspended.len() >= 2, "{suspended:?}");
    let mut tried = 0;
    for (org, code) in suspended {
        let (content, mut world) = campaign(&code);
        let seat = |w: &World| {
            let o = st(w).statecraft.orgs.get(org).unwrap();
            o.member(&code).unwrap().clone()
        };
        let before = seat(&world).standing;
        let route = world.org_routes(&content, &id(&code))[0];
        ok(
            &mut world,
            &content,
            statecraft(OrgOrder::Leave { org, route }),
        );
        if !matches!(seat(&world).standing, OrgStanding::Leaving { .. }) {
            continue; // The country votes on it first.
        }
        tried += 1;
        assert!(
            !seat(&world).active(),
            "{code} gains no benefits by leaving"
        );
        let bytes = persistence::encode(&world, &content).unwrap();
        let mut world = persistence::decode(&bytes, &content).unwrap();
        let stay = statecraft(OrgOrder::Stay { org });
        let q = quote(&world, &content, &stay).unwrap();
        assert!(q.lines.iter().any(|l| l.contains("suspended")), "{q:?}");
        ok(&mut world, &content, stay);
        assert_eq!(seat(&world).standing, before, "{code}");
        world.validate(&content).unwrap();
    }
    assert!(tried >= 2);
}

#[test]
fn a_full_member_on_notice_is_stored_as_before_and_can_stay_in_full() {
    for (code, key) in [("BRA", "oas"), ("IND", "commonwealth")] {
        let (content, mut world) = campaign(code);
        let orgs = &st(&world).statecraft.orgs.list;
        let org = orgs.iter().find(|o| o.key == key).unwrap().id;
        let route = world.org_routes(&content, &id(code))[0];
        ok(
            &mut world,
            &content,
            statecraft(OrgOrder::Leave { org, route }),
        );
        let seat = |w: &World| {
            let o = st(w).statecraft.orgs.get(org).unwrap();
            o.member(code).unwrap().clone()
        };
        let notice = seat(&world);
        assert!(notice.active() && !notice.full(), "{code}");
        // The form that saves had before a notice could remember a suspension.
        let stored = serde_json::to_value(&notice.standing).unwrap();
        let fields: Vec<&String> = stored["leaving"].as_object().unwrap().keys().collect();
        assert_eq!(fields, ["talks", "until"]);
        let read: OrgStanding = serde_json::from_value(stored).unwrap();
        assert_eq!(read, notice.standing);
        ok(&mut world, &content, statecraft(OrgOrder::Stay { org }));
        assert!(seat(&world).full(), "{code}");
    }
}

/// Put a country's admission before an organisation in which the player has a seat.
fn admission(world: &mut World, wait: u32) -> (u64, u64, CountryId) {
    let me = world.player.clone();
    let day = world.day;
    let powers: Vec<CountryId> = world.countries.keys().cloned().collect();
    let s = st_mut(world);
    let motion = s.next_id;
    s.next_id += 1;
    let (o, them) = s
        .statecraft
        .orgs
        .list
        .iter_mut()
        .filter(|o| o.member(&me.0).is_some_and(OrgMember::full))
        .find_map(|o| {
            let them = powers
                .iter()
                .find(|c| !o.has_member(&c.0) && o.candidate(&c.0).is_none())?
                .clone();
            Some((o, them))
        })
        .unwrap();
    o.candidates.push(OrgCandidate {
        code: them.0.clone(),
        stage: if o.light() {
            OrgStage::Applied
        } else {
            OrgStage::Talks
        },
        since: day,
        progress: 1000,
        backers: vec![],
        opponents: vec![],
    });
    o.motions.push(OrgMotion {
        id: motion,
        kind: OrgMotionKind::Admit {
            code: them.0.clone(),
        },
        sponsor: None,
        vote_on: CampaignDay::new(day.units() + wait),
        pressure: Default::default(),
        lobbied: vec![],
        ballot: None,
        stand: None,
    });
    (o.id, motion, them)
}

#[test]
fn a_vote_against_an_admission_is_held_against_a_country_once() {
    for code in ["FRA", "BRA", "CHN", "EGY"] {
        for last in [Ballot::No, Ballot::Yes] {
            let (content, mut world) = campaign(code);
            let (org, motion, them) = admission(&mut world, 5);
            let opinion = |w: &World| st(w).opinion(&id(code), &them);
            let grudges = |w: &World| {
                st(w)
                    .statecraft
                    .incidents
                    .iter()
                    .filter(|i| {
                        i.actor == id(code)
                            && i.target == them
                            && i.text == "Voted against their membership"
                    })
                    .map(|i| i.amount)
                    .collect::<Vec<_>>()
            };
            let before = opinion(&world);
            let other = if last == Ballot::No {
                Ballot::Yes
            } else {
                Ballot::No
            };
            for _ in 0..3 {
                for ballot in [other, last] {
                    let vote = OrgOrder::Vote {
                        org,
                        motion,
                        ballot,
                    };
                    ok(&mut world, &content, statecraft(vote));
                }
            }
            assert_eq!(opinion(&world), before, "{code}: nobody has voted yet");
            days(&mut world, &content, 6);
            let o = st(&world).statecraft.orgs.get(org).unwrap();
            assert!(o.motion(motion).is_none(), "{code}: the vote was held");
            let told = if last == Ballot::No { vec![-6] } else { vec![] };
            assert_eq!(grudges(&world), told, "{code} {last:?}");
        }
    }
}

#[test]
fn the_old_governments_instructions_do_not_bind_the_next_one() {
    for (code, stand) in [("FRA", false), ("BRA", true), ("IND", false)] {
        let (content, mut world) = campaign(code);
        let (org, motion, them) = admission(&mut world, 40);
        let order = if stand {
            OrgOrder::Stand {
                org,
                motion,
                support: false,
            }
        } else {
            OrgOrder::Vote {
                org,
                motion,
                ballot: Ballot::No,
            }
        };
        ok(&mut world, &content, statecraft(order));
        let o = st(&world).statecraft.orgs.get(org).unwrap();
        let heir = world
            .countries
            .keys()
            .find(|c| c.0 != code && **c != them && o.member(&c.0).is_some_and(OrgMember::full))
            .unwrap()
            .clone();
        let take = StrategyAction::TakeOver { country: heir };
        ok(&mut world, &content, take);
        let o = st(&world).statecraft.orgs.get(org).unwrap();
        let m = o.motion(motion).unwrap();
        assert_eq!((m.ballot, m.stand), (None, None), "{code}");
        let yes = OrgOrder::Vote {
            org,
            motion,
            ballot: Ballot::Yes,
        };
        ok(&mut world, &content, statecraft(yes));
    }
}

// ---- The council --------------------------------------------------------------

#[test]
fn a_ceasefire_can_come_before_the_council_again_after_nine_months() {
    for code in ["FRA", "CHN", "RUS"] {
        let (content, mut world) = campaign(code);
        days(&mut world, &content, 300);
        let war = (world.countries.keys())
            .map(|c| StrategyAction::DeclareWar {
                target: c.clone(),
                goal: WarGoal::Humiliate,
            })
            .find(|war| quote(&world, &content, war).is_ok())
            .unwrap();
        ok(&mut world, &content, war);
        let war = st(&world).wars.last().unwrap().id;
        let motion = Motion::Ceasefire { war };
        let today = world.day.units();
        st_mut(&mut world).statecraft.votes.push(VoteRecord {
            motion: motion.clone(),
            sponsor: None,
            day: CampaignDay::new(today - 269),
            ballots: Default::default(),
            yes: 0,
            no: 1,
            abstain: 0,
            vetoes: vec![],
            passed: false,
        });
        let table = StrategyAction::Statecraft(StatecraftOrder::TableMotion { motion });
        let e = quote(&world, &content, &table).unwrap_err();
        assert!(e.contains("nine months"), "{code}: {e}");
        st_mut(&mut world).statecraft.votes.last_mut().unwrap().day = CampaignDay::new(today - 270);
        quote(&world, &content, &table).unwrap_or_else(|e| panic!("{code}: {e}"));
    }
}
