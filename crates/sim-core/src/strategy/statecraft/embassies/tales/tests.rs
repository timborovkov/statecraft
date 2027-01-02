use super::*;
use std::collections::BTreeSet;

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn world(content: &Content, player: &str, seed: u64) -> World {
    World::new_scenario(content, id(player), seed, crate::Scenario::Sandbox).unwrap()
}
/// Open one incident with a fixed opinion and take it off the desk again.
fn incident(w: &mut World, c: &Content, kind: TroubleKind, owner: &str, host: &str) -> Trouble {
    w.open_trouble(c, kind, &id(owner), &id(host));
    w.em_mut().troubles.pop().expect("an incident")
}

#[test]
fn every_version_is_written_out_and_fits_a_place_that_exists() {
    let content = Content::grand_strategy_bundled().unwrap();
    let rules = content.strategy.as_ref().unwrap();
    let ids: BTreeSet<_> = TALES.iter().map(|t| t.id).collect();
    let texts: BTreeSet<_> = TALES.iter().map(|t| t.text).collect();
    assert_eq!((ids.len(), texts.len()), (TALES.len(), TALES.len()));
    for t in TALES {
        assert!(
            t.text.contains("{them}") && t.text.ends_with('.'),
            "{}",
            t.id
        );
        assert!(t.text.len() <= 260, "{} is too long for a letter", t.id);
        assert!(!t.about.is_empty() && !t.about.ends_with('.'), "{}", t.id);
        for place in t.places {
            assert!(rules.regions.contains_key(*place), "{}: {place}", t.id);
        }
    }
}

#[test]
fn every_playable_country_has_fresh_versions() {
    let content = Content::grand_strategy_world().unwrap();
    let rules = content.strategy.as_ref().unwrap();
    let mut w = world(&content, "GBR", 1);
    let all: Vec<_> = w.countries.keys().cloned().collect();
    assert!(all.len() > 150);
    for (i, me) in all.iter().enumerate() {
        let region = part_of_world(&content, &me.0).unwrap_or_default();
        assert!(rules.regions.contains_key(region), "{} in {region:?}", me.0);
        w.player = me.clone();
        for step in [1, 40, 97] {
            let them = &all[(i + step) % all.len()];
            // A quiet word is for governments that do not get on.
            for kind in TroubleKind::ALL.iter().filter(|k| **k != K::QuietWord) {
                for (owner, host) in [(me, them), (them, me)] {
                    let fresh = w.fresh_tales(&content, *kind, owner, host);
                    assert!(fresh.len() >= 2, "{kind:?}: {} in {}", owner.0, host.0);
                }
            }
        }
    }
}

#[test]
fn every_kind_has_versions_for_every_part_of_the_world() {
    let content = Content::grand_strategy_bundled().unwrap();
    let rules = content.strategy.as_ref().unwrap();
    for region in rules.regions.keys() {
        for kind in TroubleKind::ALL {
            for side in [Abroad, Home] {
                // A quiet word is for governments that do not get on.
                let quiet = *kind == K::QuietWord;
                let opinion = if quiet { -20 } else { 0 };
                let enough = if quiet { 2 } else { 3 };
                let fits = TALES.iter().filter(|t| {
                    t.kind == *kind
                        && t.side == side
                        && t.mood.fits(opinion)
                        && (t.places.is_empty() || t.places.contains(&region.as_str()))
                });
                let count = fits.count();
                assert!(count >= enough, "{region}: {kind:?} {side:?} has {count}");
            }
        }
    }
}

#[test]
fn no_version_comes_twice_within_years_and_campaigns_differ() {
    let content = Content::grand_strategy_world().unwrap();
    let mut first = vec![];
    // Large and small, free and closed, from every part of the world.
    let pairs = [
        ("GBR", "FRA"),
        ("CUB", "USA"),
        ("NGA", "GHA"),
        ("IND", "PAK"),
    ];
    for seed in 0..8 {
        let (me, host) = pairs[seed as usize % pairs.len()];
        let mut w = world(&content, me, seed);
        let mut told = vec![];
        while !w
            .fresh_tales(&content, K::Accident, &id(me), &id(host))
            .is_empty()
        {
            let t = incident(&mut w, &content, K::Accident, me, host);
            told.push(t.tale.expect("a version"));
        }
        let kinds: BTreeSet<_> = told.iter().collect();
        assert_eq!(kinds.len(), told.len(), "repeated: {told:?}");
        // With everything told, a new affair is reported without a story of its own.
        assert_eq!(incident(&mut w, &content, K::Accident, me, host).tale, None);
        first.push(told);
        // Years later they may come back.
        w.day = CampaignDay::new(w.day.units() + TALE_YEARS * 365);
        let again = incident(&mut w, &content, K::Accident, me, host);
        assert!(again.tale.is_some());
    }
    let openings: BTreeSet<_> = first.iter().map(|t| &t[0]).collect();
    assert!(openings.len() >= 3, "{openings:?}");
}

#[test]
fn place_and_relationship_decide_which_versions_fit() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut w = world(&content, "GBR", 3);
    let ids = |w: &World, kind, host: &str| -> BTreeSet<&str> {
        let list = w.fresh_tales(&content, kind, &id("GBR"), &id(host));
        list.iter().map(|t| t.id).collect()
    };
    let (france, india) = (ids(&w, K::Accident, "FRA"), ids(&w, K::Accident, "IND"));
    assert!(france.contains("car_cyclist") && !india.contains("car_cyclist"));
    assert!(india.contains("car_rickshaw") && !france.contains("car_rickshaw"));
    let mut set = |v: i32| {
        let now = w.st().opinion(&id("GBR"), &id("FRA"));
        w.st_mut().shift_opinion(&id("GBR"), &id("FRA"), v - now);
        ids(&w, K::Microphones, "FRA")
    };
    assert!(set(40).contains("mic_neighbour"));
    assert!(!set(-30).contains("mic_neighbour"));
}
