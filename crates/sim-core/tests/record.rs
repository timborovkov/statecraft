//! The player's years in office: yearly looks, turning points and the review of each term.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn opened(content: &Content, code: &str, days: u32) -> World {
    let mut world = World::new(content, id(code), 7).unwrap();
    world.advance(content, DaySpan::new(days)).unwrap();
    world
}
fn take(world: &mut World, content: &Content, code: &str) {
    let action = StrategyAction::TakeOver { country: id(code) };
    world.issue(content, Action::Strategy { action }).unwrap();
}
fn state(world: &mut World) -> &mut StrategyState {
    world.strategy.as_mut().unwrap()
}
/// Brings the day of a vote or congress nearer, so that the real one runs soon.
fn vote_on(world: &mut World, office: ElectedOffice, day: u32) {
    let me = world.player.clone();
    let politics = &mut state(world).politics;
    let e = &mut politics.countries.get_mut(&me).unwrap().elections;
    let contest = e.calendar.iter_mut().find(|c| c.office == office);
    contest.expect("a vote in the calendar").day = CampaignDay::new(day);
    // The vote that decides who governs has a date of its own.
    if world.deciding_office(&me) == Some(office) {
        world.countries.get_mut(&me).unwrap().next_election = Some(CampaignDay::new(day));
    }
}
/// The text of every part a reader sees.
fn words(review: &TermReview) -> String {
    let p = review.page();
    let mut parts = vec![p.paper, &p.headline, &p.verdict, &p.speaker, p.rival];
    parts.extend(p.private);
    parts.join(" ")
}

#[test]
fn a_review_can_be_written_for_every_playable_country() {
    let content = Content::grand_strategy_world().unwrap();
    let world = opened(&content, "KEN", 1);
    let mut tones = std::collections::BTreeMap::new();
    for country in &content.countries {
        let code = &country.id.0;
        let now = world.rule_year(&content, &country.id);
        for m in RuleMeasure::ALL {
            assert!(now.figure(*m).is_some(), "{code} has no {}", m.label());
        }
        // The same country, once better and once worse off than it is now.
        for sign in [-1, 1] {
            let mut start = now.clone();
            start.day = CampaignDay::new(0);
            for (m, v) in &mut start.figures {
                let less = matches!(m, RuleMeasure::Jobless | RuleMeasure::Debt);
                *v -= if less { -sign } else { sign } * (*v / 4 + 5);
            }
            let reign = Reign {
                country: country.id.clone(),
                began: start.day,
                ended: None,
                years: vec![start.clone()],
                turning: vec![],
                reviews: vec![],
                term: RuleTerm {
                    began: start.day,
                    start,
                    settled: true,
                },
            };
            let review = world.look_back(&content, &reign, TermEnd::Anniversary);
            assert!((3..=5).contains(&review.changes.len()), "{code}");
            assert_eq!(review.balance() > 0, sign > 0, "{code}: {review:?}");
            let page = review.page();
            assert_eq!(page.private.is_none(), review.tone == PressTone::Free);
            assert!(!page.headline.is_empty() && page.verdict.ends_with('.'));
            let text = words(&review);
            assert!(
                !text.contains("  ") && !text.contains(".."),
                "{code}: {text}"
            );
            tones.insert(review.tone, text);
        }
    }
    assert_eq!(tones.len(), 3, "{tones:?}");
}

/// Two governments can come on one day: the heir of a leader who leaves, and the winner of a vote.
#[test]
fn a_leader_may_leave_on_the_day_of_a_lost_vote() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut twice = 0;
    for (code, office) in [
        ("GBR", ElectedOffice::Lower),
        ("BRA", ElectedOffice::Presidency),
    ] {
        let mut world = opened(&content, code, 190);
        vote_on(&mut world, office, 200);
        world.advance(&content, DaySpan::new(9)).unwrap();
        let ruling = world.player_country().ruling_party.clone();
        let parties = &mut state(&mut world).politics.countries.get_mut(&id(code));
        for p in &mut parties.as_mut().unwrap().parties {
            p.support = if p.id == ruling { 1 } else { p.support.max(40) };
        }
        let before = world.player_country().government_number;
        let action = StrategyAction::Leader(LeaderOrder::Resign {
            exit: WayOut::Succession,
        });
        world.issue(&content, Action::Strategy { action }).unwrap();
        world.advance(&content, DaySpan::new(1)).unwrap();
        let c = world.player_country();
        twice += u32::from(c.government_number.0 == before.0 + 2);
        let poll = c.electoral_authority.as_ref().unwrap().polls.last();
        let poll = poll.expect("a recorded vote");
        assert_eq!(poll.day.units(), 200, "{code}");
        assert_eq!(poll.government_before.0, before.0 + 1, "{code}");
        world.validate(&content).unwrap();
        world.advance(&content, DaySpan::new(60)).unwrap();
        world.validate(&content).unwrap();
    }
    assert!(twice > 0, "nobody lost on that day");
}
#[test]
fn an_election_ends_the_term_with_a_review_that_does_not_stop_the_clock() {
    let content = Content::grand_strategy_bundled().unwrap();
    for (code, office) in [
        ("GBR", ElectedOffice::Lower),
        ("BRA", ElectedOffice::Presidency),
    ] {
        let mut world = opened(&content, code, 190);
        vote_on(&mut world, office, 200);
        world.advance(&content, DaySpan::new(9)).unwrap();
        assert!(world.reign().unwrap().reviews.is_empty(), "{code}");
        let mood = world.player_country().approval;
        world.advance(&content, DaySpan::new(1)).unwrap();
        let reign = world.reign().unwrap();
        let [review] = &reign.reviews[..] else {
            panic!("{code}: {:?}", reign.reviews)
        };
        assert_eq!((review.end, review.ended.units()), (TermEnd::Vote, 200));
        assert!(review.vote.is_some() && review.rival.is_some(), "{code}");
        assert_eq!(review.tone, PressTone::Free);
        assert!(
            reign
                .turning
                .iter()
                .any(|t| t.kind == TurningKind::Election)
        );
        // The old government is judged by the mood before the vote.
        for c in review
            .changes
            .iter()
            .filter(|c| c.measure == RuleMeasure::Approval)
        {
            assert_eq!(c.to, i64::from(mood), "{code}");
        }
        let news: Vec<&Event> = (world.events.iter())
            .filter(|e| e.text.starts_with(REVIEW_READY))
            .collect();
        assert_eq!(news.len(), 1, "{code}");
        assert!(!news[0].important, "a card would stop the clock");
        assert_eq!(reign.term.began.units(), 200);
        world.validate(&content).unwrap();
        let story = world.rule_story(&content);
        assert!(story.contains("What happened") && story.contains(&review.page().headline));
        // The next term counts from the day a government is formed.
        world.advance(&content, DaySpan::new(60)).unwrap();
        assert!(world.reign().unwrap().term.settled, "{code}");
    }
}

#[test]
fn a_congress_ends_the_term_where_no_voter_may() {
    let content = Content::grand_strategy_bundled().unwrap();
    for code in ["CHN", "CUB"] {
        let mut world = opened(&content, code, 190);
        vote_on(&mut world, ElectedOffice::Circle, 195);
        world.advance(&content, DaySpan::new(10)).unwrap();
        let review = world.reign().unwrap().reviews.last().cloned();
        let review = review.unwrap_or_else(|| panic!("{code} held no congress"));
        assert_eq!(review.end, TermEnd::Congress, "{code}");
        assert_eq!(review.tone, PressTone::Controlled, "{code}");
        assert!(review.rival.is_none() && review.vote.is_none(), "{code}");
        assert!(review.page().private.is_some());
    }
}

#[test]
fn a_ruler_whom_nobody_elects_is_reviewed_on_an_anniversary() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = opened(&content, "SAU", 1);
    let me = world.player.clone();
    // Three years, written into the basic law, instead of waiting for a longer term.
    state(&mut world)
        .charters
        .countries
        .get_mut(&me)
        .unwrap()
        .provisions
        .insert(Article::TermLength, Provision::TermThree);
    world.advance(&content, DaySpan::new(1095)).unwrap();
    assert!(world.reign().unwrap().reviews.is_empty());
    world.advance(&content, DaySpan::new(1)).unwrap();
    let reign = world.reign().unwrap();
    assert_eq!(reign.reviews.len(), 1);
    assert_eq!(reign.reviews[0].end, TermEnd::Anniversary);
    assert_eq!(reign.years.len(), 4, "the first day and three Januaries");
}

#[test]
fn lost_land_and_wars_are_turning_points() {
    let content = Content::grand_strategy_bundled().unwrap();
    for (code, other) in [("UKR", "POL"), ("IND", "PAK")] {
        let mut world = opened(&content, code, 190);
        let held: Vec<String> = (state(&mut world).provinces_of(code))
            .map(|(p, _)| p.to_owned())
            .collect();
        for p in &held[..2] {
            world.transfer_province(p, other).unwrap();
        }
        world.advance(&content, DaySpan::new(1)).unwrap();
        let reign = world.reign().unwrap();
        let lost: Vec<&TurningPoint> = (reign.turning.iter())
            .filter(|t| t.kind == TurningKind::Ceded)
            .collect();
        assert_eq!(lost.len(), 1, "{code}: one line for one day's loss");
        for p in &held[..2] {
            let name = world.province_name(&content, p);
            assert!(lost[0].text.contains(&name), "{}", lost[0].text);
        }
        let review = world.look_back(&content, reign, TermEnd::Anniversary);
        let land = (review.changes.iter()).find(|c| c.measure == RuleMeasure::Provinces);
        assert!(land.unwrap().worse(), "{code}");
        assert!(review.turning.iter().any(|t| t.kind == TurningKind::Ceded));
    }
}

#[test]
fn smaller_states_taken_and_let_go_are_turning_points() {
    let content = Content::grand_strategy_bundled().unwrap();
    for code in ["EGY", "FRA"] {
        let mut world = opened(&content, code, 2);
        let place = state(&mut world).minors.keys().next().unwrap().clone();
        let order = CheatOrder::Annex {
            place: place.clone(),
        };
        let action = StrategyAction::Cheat(order);
        world.issue(&content, Action::Strategy { action }).unwrap();
        world.advance(&content, DaySpan::new(2)).unwrap();
        state(&mut world).theatre.holdings.remove(&place);
        world.advance(&content, DaySpan::new(2)).unwrap();
        // One line for each event, although the provinces of the state move with it.
        let told = world.reign().unwrap().turning.iter();
        let told: Vec<_> = told.map(|t| (t.kind, t.text.as_str())).collect();
        assert_eq!(told.len(), 2, "{code}: {told:?}");
        assert!(told[0].1.starts_with("Now part of"), "{code}: {told:?}");
    }
}

#[test]
fn what_the_player_orders_after_the_day_is_told_once() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = opened(&content, "EGY", 5);
    let day = world.day;
    let me = world.player.clone();
    // Orders carry the date of the day that the record has already looked at.
    let credit = state(&mut world).finance.nations.get_mut(&me).unwrap();
    credit.defaults.push(DefaultRecord {
        day,
        scope: DefaultScope::Everyone,
        weight: 100,
    });
    world.advance(&content, DaySpan::new(3)).unwrap();
    let told = world.reign().unwrap().turning.iter();
    let told: Vec<_> = told.filter(|t| t.text.contains("stops paying")).collect();
    assert_eq!(told.len(), 1, "{told:?}");
}

#[test]
fn taking_over_another_country_closes_one_record_and_opens_the_next() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = opened(&content, "FRA", 200);
    take(&mut world, &content, "IRN");
    world.advance(&content, DaySpan::new(20)).unwrap();
    take(&mut world, &content, "JPN");
    world.advance(&content, DaySpan::new(2)).unwrap();
    let reigns = &world.strategy.as_ref().unwrap().record.reigns;
    let led: Vec<&str> = reigns.iter().map(|r| &*r.country.0).collect();
    assert_eq!(led, ["FRA", "IRN", "JPN"]);
    assert_eq!(reigns[0].reviews[0].end, TermEnd::Left);
    assert!(reigns[1].reviews.is_empty(), "twenty days are no term");
    assert!(reigns[0].ended.is_some() && reigns[2].ended.is_none());
    let own = reigns[2].years[0].figure(RuleMeasure::Provinces);
    let real = world.rule_year(&content, &id("JPN"));
    assert_eq!(own, real.figure(RuleMeasure::Provinces));

    world.validate(&content).unwrap();
    let bytes = persistence::encode(&world, &content).unwrap();
    let loaded = persistence::decode(&bytes, &content).unwrap();
    assert_eq!(loaded.rule_story(&content), world.rule_story(&content));
    let again = persistence::replay(&world, &content).unwrap();
    assert_eq!(again.hash(), world.hash());

    // A campaign saved before the record existed goes on and starts one.
    let mut old = serde_json::to_value(&world.strategy).unwrap();
    old.as_object_mut().unwrap().remove("record").unwrap();
    world.strategy = serde_json::from_value(old).unwrap();
    assert!(world.reign().is_none() && world.rule_story(&content).is_empty());
    world.advance(&content, DaySpan::new(2)).unwrap();
    assert_eq!(world.reign().unwrap().country, id("JPN"));
}
