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
    let world = |seed| World::new(&content, id("GBR"), seed).unwrap();
    let (w, other) = (world(7), world(8));
    let state = &w.strategy.as_ref().unwrap().leaders;
    assert!(state.leaders.len() > 150);
    for l in state.leaders.values() {
        assert!((2..=3).contains(&l.traits.len()), "{}", l.name);
        for t in &l.traits {
            assert!(t.opposite().is_none_or(|o| !l.traits.contains(&o)));
        }
    }
    let blair = leader(&w, "GBR");
    assert_eq!(blair.name, "Tony Blair");
    assert_eq!(w.leader_age(&blair), Some(46));
    assert_eq!(blair.traits, [LeaderTrait::Bold, LeaderTrait::Dealmaker]);
    // Countries under a collective have no single face.
    assert!(w.leader_of(&id("SOM")).is_none());
    // Written traits do not depend on the seed, drawn ones do.
    assert_eq!(leader(&other, "IRQ").traits, leader(&w, "IRQ").traits);
    let differ = state
        .leaders
        .iter()
        .filter(|(k, l)| other.leader_of(k).is_some_and(|o| o.traits != l.traits));
    assert!(differ.count() > 60);
}

#[test]
fn a_temperament_shows_in_every_answer() {
    let (c, mut w) = campaign("GBR", 7);
    let pact = |w: &World| {
        let action = StrategyAction::ProposePact {
            target: id("CHN"),
            pact: Pact::Trade,
        };
        w.strategy_quote(&c, &id("GBR"), &action)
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
    let (c, mut w, old) = after_death("GBR", "FRA", |_| {});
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
    let (_, before) = campaign("GBR", w.seed);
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
    let (_, w, old) = after_death("GBR", "CUB", |w| polity(w, "CUB").succession = 90);
    assert_eq!(old, "Fidel Castro");
    assert!(w.struggle_of(&id("CUB")).is_none());
    assert_ne!(leader(&w, "CUB").name, old);
}

#[test]
fn a_ruling_monarch_is_followed_by_the_heir() {
    let (c, mut w) = campaign("GBR", 3);
    let me = id("SAU");
    assert!(w.crowned(&c, &me));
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
}

#[test]
fn leaders_come_and_go_and_a_campaign_repeats() {
    let run = |seed| {
        let (c, mut w) = campaign("GBR", seed);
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
    let (c, mut w) = campaign("GBR", 5);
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
    let (c, mut w) = campaign("GBR", 3);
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
