//! Who minds the answers to an occasional event of the pack. The pack fixes its own
//! effects and keeps them for older campaigns; an answer there that only brings good news
//! gets its price here, so that no answer is free of a loser.
use super::prelude::{Mood, Now, Of};
use super::*;

/// Event, number of the answer, and what it costs.
static MINDS: &[(&str, usize, &[Fx])] = &[
    ("millennium_summit", 0, &[Now(EffectKind::Approval, -1)]),
    ("athens", 0, &[Mood(Of::Civic, -3)]),
    ("strike_wave", 2, &[Mood(Of::Business, -3)]),
    ("bumper_harvest", 0, &[Mood(Of::Labour, -3)]),
    ("blackout", 1, &[Mood(Of::Business, -6)]),
    ("border_incident", 0, &[Mood(Of::Security, -4)]),
    // The loud answers cost more at home than the calm one. Cabinets everywhere draw these
    // cards, and a price on the calm answer alone would push the whole world to threats.
    ("border_incident", 1, &[Mood(Of::Civic, -5)]),
    ("border_incident", 2, &[Mood(Of::Business, -5)]),
    ("concert", 1, &[Mood(Of::Civic, -3)]),
    ("royal_visit", 0, &[Mood(Of::Labour, -4)]),
    ("hackers", 0, &[Mood(Of::Security, -4)]),
    ("hackers", 2, &[Mood(Of::Professionals, -5)]),
    ("rival_poaches", 1, &[Mood(Of::Business, -3)]),
    ("millennium_summit", 1, &[Mood(Of::Civic, -4)]),
    ("euro_cash", 0, &[Now(EffectKind::Approval, -2)]),
    ("euro_cash", 1, &[Mood(Of::Business, -3)]),
    ("athens", 1, &[Now(EffectKind::Prestige, -2)]),
    ("defector", 2, &[Mood(Of::Security, -4)]),
    ("defector", 0, &[Mood(Of::Business, -5)]),
    ("bumper_harvest", 1, &[Now(EffectKind::Approval, -2)]),
    ("bumper_harvest", 2, &[Mood(Of::Business, -4)]),
    ("laureate", 1, &[Mood(Of::Professionals, -4)]),
    ("think_tank", 1, &[Mood(Of::CivilService, -4)]),
    ("think_tank", 2, &[Mood(Of::Professionals, -4)]),
    ("concert", 0, &[Mood(Of::Labour, -3)]),
    ("concert", 2, &[Now(EffectKind::Approval, -1)]),
    ("bridge", 0, &[Now(EffectKind::Administration, -1)]),
    ("royal_visit", 1, &[Now(EffectKind::Prestige, -2)]),
    (
        "youth_wave",
        0,
        &[Mood(Of::Security, -8), Now(EffectKind::EliteSupport, -5)],
    ),
    ("youth_wave", 1, &[Mood(Of::Security, 6)]),
    ("surplus", 1, &[Now(EffectKind::Approval, -3)]),
    ("whales", 1, &[Mood(Of::Civic, -4)]),
    ("space", 1, &[Mood(Of::Professionals, -4)]),
];
/// What an answer costs beyond the effects of the pack.
pub(super) fn answer_minds(event: &str, option: usize) -> &'static [Fx] {
    (MINDS.iter())
        .find(|(id, at, _)| *id == event && *at == option)
        .map_or(&[], |(_, _, list)| *list)
}
impl World {
    pub(in crate::strategy) fn minds_tags(
        &self,
        content: &Content,
        id: &CountryId,
        event: &str,
        option: usize,
    ) -> Vec<StoryTag> {
        self.fx_tags(content, id, answer_minds(event, option))
    }
    pub(in crate::strategy) fn apply_minds(
        &mut self,
        content: &Content,
        id: &CountryId,
        event: &str,
        option: usize,
        source: &str,
    ) {
        self.apply_story(content, id, answer_minds(event, option), source, true);
    }
}

#[test]
fn every_price_belongs_to_an_answer_of_the_pack() {
    let content = Content::grand_strategy_bundled().unwrap();
    let rules = content.strategy.as_ref().unwrap();
    let mut seen = BTreeSet::new();
    for (id, option, list) in MINDS {
        let event = rules.event(id).unwrap();
        assert!(*option < event.options.len(), "{id}");
        assert!(seen.insert((id, option)) && !list.is_empty(), "{id}");
    }
}
#[test]
fn a_calm_answer_never_costs_more_than_a_loud_one() {
    let content = Content::grand_strategy_bundled().unwrap();
    let rules = content.strategy.as_ref().unwrap();
    let price = |event: &str, option: usize| -> i32 {
        (answer_minds(event, option).iter())
            .map(|f| match f {
                Mood(_, v) => -v,
                _ => 0,
            })
            .sum()
    };
    let mut seen = 0;
    for event in &rules.events {
        let heat = |option: usize| -> i32 {
            (event.options[option].effects.iter())
                .filter(|e| e.kind == EffectKind::Tension)
                .map(|e| e.amount)
                .sum()
        };
        let all = 0..event.options.len();
        for loud in all.clone().filter(|o| heat(*o) > 0) {
            for calm in all.clone().filter(|o| heat(*o) <= 0) {
                seen += 1;
                let (loud, calm) = (price(&event.id, loud), price(&event.id, calm));
                assert!(loud >= calm, "{}: {loud} against {calm}", event.id);
            }
        }
    }
    assert!(seen > 0);
}
