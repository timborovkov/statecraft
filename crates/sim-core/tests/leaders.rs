//! Leaders as people: temperament, health, death and who comes next.
use sim_core::*;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn campaign(player: &str, seed: u64) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, id(player), seed).unwrap();
    (content, world)
}
fn leader(w: &World, code: &str) -> Leader {
    w.leader_of(&id(code))
        .unwrap_or_else(|| panic!("{code}"))
        .clone()
}
fn edit<'a>(w: &'a mut World, code: &str) -> &'a mut Leader {
    let state = w.strategy.as_mut().unwrap();
    state.leaders.leaders.get_mut(&id(code)).unwrap()
}
fn polity<'a>(w: &'a mut World, code: &str) -> &'a mut Polity {
    let politics = &mut w.strategy.as_mut().unwrap().politics;
    politics.countries.get_mut(&id(code)).unwrap()
}
fn days(w: &mut World, c: &Content, n: u32) {
    for _ in 0..n {
        w.advance(c, DaySpan::new(1)).unwrap();
        w.validate(c).unwrap();
    }
}
/// An illness that ends tomorrow, for a leader too old to recover from most.
fn deathbed(w: &mut World, code: &str) {
    let day = w.day;
    let l = edit(w, code);
    l.born = 1880;
    l.illness = Some(Illness {
        since: day,
        until: CampaignDay::new(day.units() + 1),
    });
}
/// Try nearby seeds until this leader does not recover.
fn after_death(player: &str, code: &str, prepare: impl Fn(&mut World)) -> (Content, World, String) {
    for seed in 1..40 {
        let (c, mut w) = campaign(player, seed);
        prepare(&mut w);
        let old = leader(&w, code).name;
        deathbed(&mut w, code);
        days(&mut w, &c, 1);
        let past = w.past_leaders(&id(code)).first().map(|p| p.left);
        if past == Some(Arrival::Death) {
            return (c, w, old);
        }
    }
    panic!("nobody died in {code}");
}
fn reasons(a: &Acceptance, name: &str) -> i32 {
    let own = a
        .reasons
        .iter()
        .filter(|(label, _)| label.starts_with(name));
    own.map(|(_, v)| v).sum()
}

#[test]
fn everybody_who_leads_has_a_temperament() {
    let content = Content::grand_strategy_world().unwrap();
    let world = |player, seed| World::new(&content, id(player), seed).unwrap();
    let (w, other) = (world("NER", 7), world("MLT", 8));
    let leaders = &w.strategy.as_ref().unwrap().leaders.leaders;
    // Every playable country has a face. Where nobody holds the office, the head of the
    // strongest group speaks for it.
    for c in &content.countries {
        let nobody = c.executive == "Collective leadership";
        let came = leader(&w, &c.id.0).came;
        assert_eq!(came == Arrival::Circle, nobody, "{}", c.id.0);
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut ageless = 0;
    for (k, l) in leaders {
        assert!((2..=3).contains(&l.traits.len()), "{}", l.name);
        for t in &l.traits {
            assert!(t.opposite().is_none_or(|o| !l.traits.contains(&o)));
        }
        if l.came == Arrival::Circle {
            continue;
        }
        ageless += i32::from(!l.age_known);
        // The people of 2000 are the same in every campaign.
        assert_eq!(other.leader_of(k).unwrap().traits, l.traits, "{}", l.name);
        seen.insert(l.traits.clone());
    }
    // A few years of birth are not on record here; nobody else may be without one.
    assert!(seen.len() > 25 && ageless <= 5, "{} {ageless}", seen.len());
    // Those who come later are drawn anew.
    let differ = (leaders.keys()).filter(|k| {
        let next = |w: &World| w.prospects(&content, k).first().map(|p| p.traits.clone());
        next(&w) != next(&other)
    });
    assert!(differ.count() > 80);
}

/// A trait has to say something about the country, whichever one it is.
#[test]
fn temperament_follows_from_the_system_of_rule() {
    let content = Content::grand_strategy_world().unwrap();
    let w = World::new(&content, id("BOL"), 7).unwrap();
    let share = |wanted: LeaderTrait, competitive: bool| {
        let all: Vec<&Leader> = (w.strategy.as_ref().unwrap().leaders.leaders.iter())
            .filter(|(k, _)| content.country(k).unwrap().regime.competitive() == competitive)
            .map(|(_, l)| l)
            .collect();
        let with = all.iter().filter(|l| l.traits.contains(&wanted)).count();
        with * 100 / all.len()
    };
    assert!(share(LeaderTrait::Dealmaker, true) > share(LeaderTrait::Dealmaker, false));
    assert!(share(LeaderTrait::Forgiving, true) > share(LeaderTrait::Forgiving, false));
    assert!(share(LeaderTrait::Suspicious, false) > share(LeaderTrait::Suspicious, true));
}

#[test]
fn a_temperament_shows_in_every_answer() {
    let (c, mut w) = campaign("BRA", 7);
    let pact = |w: &World| {
        let action = StrategyAction::ProposePact {
            target: id("CHN"),
            pact: Pact::Trade,
        };
        w.strategy_quote(&c, &id("BRA"), &action)
            .unwrap()
            .acceptance
            .unwrap()
    };
    edit(&mut w, "CHN").traits = vec![LeaderTrait::Dealmaker];
    let open = pact(&w);
    edit(&mut w, "CHN").traits = vec![LeaderTrait::Suspicious];
    let shut = pact(&w);
    let name = leader(&w, "CHN").name;
    assert!(reasons(&open, &name) > 0 && reasons(&shut, &name) < 0);
    assert_eq!(
        open.score() - shut.score(),
        reasons(&open, &name) - reasons(&shut, &name)
    );
}

#[test]
fn a_president_who_dies_is_followed_by_the_party() {
    let (c, mut w, old) = after_death("ZAF", "FRA", |_| {});
    let me = id("FRA");
    let new = leader(&w, "FRA");
    assert_ne!(new.name, old);
    assert_eq!(new.came, Arrival::Death);
    let country = &w.countries[&me];
    assert_eq!(country.executive, format!("Cabinet of {}", new.name));
    assert_eq!(country.government_number, GovernmentId(2));
    // The party stays, and so do its partners; the new head also leads the party.
    assert_eq!(country.ruling_party, c.country(&me).unwrap().ruling_party);
    assert_eq!(
        w.politics_of(&me)
            .unwrap()
            .party(&country.ruling_party)
            .unwrap()
            .chair,
        new.name
    );
    assert!(w.struggle_of(&me).is_none());
    // Nobody unexpected: the player could read the name, and the temperament, in advance.
    let (_, before) = campaign("ZAF", w.seed);
    let known = before.prospects(&c, &me);
    let p = known.iter().find(|p| p.name == new.name).expect(&new.name);
    assert_eq!(p.traits, new.traits);
    // The player hears of it.
    assert!(
        w.events
            .iter()
            .any(|e| e.text.contains(&old) && e.text.contains("died"))
    );
    days(&mut w, &c, 40);
}

#[test]
fn a_dictator_without_an_heir_leaves_a_struggle_for_power() {
    let (c, mut w, old) = after_death("PRK", "PRK", |w| polity(w, "PRK").succession = 20);
    let me = id("PRK");
    assert_eq!(old, "Kim Jong Il");
    let s = w.struggle_of(&me).unwrap().clone();
    assert!(s.claimants.len() >= 2);
    assert_eq!(leader(&w, "PRK").name, s.claimants[0].name);
    assert_eq!(w.struggle_odds(&me).len(), s.claimants.len());
    // The government can back a side, once, and it helps.
    let before = w.struggle_odds(&me)[1];
    let back = |claimant| Action::Strategy {
        action: StrategyAction::Leader(LeaderOrder::Back { claimant }),
    };
    w.strategy
        .as_mut()
        .unwrap()
        .nations
        .get_mut(&me)
        .unwrap()
        .influence = 10_000;
    w.issue(&c, back(1)).unwrap();
    assert!(w.struggle_odds(&me)[1] > before);
    assert!(w.issue(&c, back(0)).is_err());
    days(&mut w, &c, 125);
    assert!(w.struggle_of(&me).is_none());
    let names: Vec<&str> = s.claimants.iter().map(|c| c.name.as_str()).collect();
    assert!(names.contains(&leader(&w, "PRK").name.as_str()));
}

#[test]
fn a_settled_succession_passes_quietly() {
    let (_, w, old) = after_death("IND", "CUB", |w| polity(w, "CUB").succession = 90);
    assert_eq!(old, "Fidel Castro");
    assert!(w.struggle_of(&id("CUB")).is_none());
    assert_ne!(leader(&w, "CUB").name, old);
}

/// Whoever wins the contest is agreed upon: the change at the top is not disputed once more.
#[test]
fn a_challenger_who_wins_settles_the_succession() {
    let (c, mut w, _) = after_death("PRK", "PRK", |w| polity(w, "PRK").succession = 20);
    let me = id("PRK");
    let held = leader(&w, "PRK").name.clone();
    let struggles = &mut w.strategy.as_mut().unwrap().leaders.struggles;
    let s = struggles.get_mut(&me).unwrap();
    s.claimants[0].force = 0;
    s.claimants[1].force = 100_000;
    for _ in 0..130 {
        if w.struggle_of(&me).is_none() {
            break;
        }
        days(&mut w, &c, 1);
    }
    assert_eq!(leader(&w, "PRK").came, Arrival::Struggle);
    assert_ne!(leader(&w, "PRK").name, held);
    assert!(polity(&mut w, "PRK").succession >= SETTLED);
    days(&mut w, &c, 1);
    assert!(polity(&mut w, "PRK").succession >= SETTLED);
}

#[test]
fn a_ruling_monarch_is_followed_by_the_heir() {
    let (c, mut w) = campaign("SAU", 3);
    let me = id("SAU");
    assert!(w.crowned(&c, &me));
    assert!(w.office_title(&c, &me).contains("King"));
    days(&mut w, &c, 2);
    let day = w.day;
    let charters = &mut w.strategy.as_mut().unwrap().charters;
    let crown = charters
        .countries
        .get_mut(&me)
        .unwrap()
        .crown
        .as_mut()
        .unwrap();
    crown.since = day;
    crown.born = crown.heirs.remove(0).born;
    let born = crown.born;
    days(&mut w, &c, 1);
    let new = leader(&w, "SAU");
    assert_eq!((new.came, new.born), (Arrival::Crown, born));
    assert_ne!(new.name, "Fahd bin Abdulaziz");
    // The heir is invented, and their name does not say king or queen.
    let title = w.office_title(&c, &me);
    assert!(
        title.contains("Monarch") && !title.contains("King"),
        "{title}"
    );
}

#[test]
fn leaders_come_and_go_and_a_campaign_repeats() {
    let run = |seed| {
        let (c, mut w) = campaign("IND", seed);
        w.advance(&c, DaySpan::new(900)).unwrap();
        w.validate(&c).unwrap();
        w
    };
    let (w, again) = std::thread::scope(|s| {
        let (a, b) = (s.spawn(|| run(11)), s.spawn(|| run(11)));
        (a.join().unwrap(), b.join().unwrap())
    });
    assert_eq!(w.hash(), again.hash());
    let state = &w.strategy.as_ref().unwrap().leaders;
    assert!(!state.past.is_empty());
    for (code, l) in &state.leaders {
        assert_eq!(person_of(&w.countries[code].executive), l.name);
    }
}

#[test]
fn saves_from_before_leaders_are_filled_in() {
    let (c, mut w) = campaign("TUR", 5);
    w.strategy.as_mut().unwrap().leaders = LeaderState::default();
    let text = serde_json::to_string(&w).unwrap();
    assert!(!text.contains("\"leaders\":"));
    let mut w: World = serde_json::from_str(&text).unwrap();
    w.validate(&c).unwrap();
    days(&mut w, &c, 1);
    assert_eq!(leader(&w, "USA").name, "Bill Clinton");
}

#[test]
fn angry_ruling_circles_do_not_all_act_on_one_day() {
    let (c, mut w) = campaign("CHN", 3);
    let closed: Vec<CountryId> = (w.countries.keys())
        .filter(|k| w.politics_of(k).is_some_and(|p| !p.regime.competitive()))
        .cloned()
        .collect();
    for k in &closed {
        w.countries.get_mut(k).unwrap().elite_support = 22;
    }
    let changed = |w: &World| {
        closed
            .iter()
            .filter(|k| !w.past_leaders(k).is_empty())
            .count()
    };
    days(&mut w, &c, 30);
    let first = changed(&w);
    assert!(first < closed.len(), "{first} of {}", closed.len());
    days(&mut w, &c, 150);
    assert!(changed(&w) > first, "{first} of {}", closed.len());
}
