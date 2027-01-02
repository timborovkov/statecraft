//! What every country could aim for on the first day, for the start of a new campaign.
//!
//! The ambitions depend on the situation of a country, so that page needs the opening world.
//! It takes a few seconds to build and is built once, away from the drawing thread.
use eframe::egui;
use sim_core::{Ambition, CountryId, Scenario, SharedContent, World};
use std::collections::BTreeMap;
use std::sync::mpsc::{self, Receiver, TryRecvError};

/// Ambitions with the line that says what each is about in this country.
type Aims = BTreeMap<CountryId, Vec<(Ambition, String)>>;

#[derive(Default)]
pub struct Openings {
    key: Option<(u64, u64, Scenario)>,
    pending: Option<Receiver<Aims>>,
    aims: Aims,
}
impl Openings {
    /// The aims of one country; none while the world is still being read.
    pub fn aims(
        &mut self,
        ctx: &egui::Context,
        content: &SharedContent,
        seed: u64,
        scenario: Scenario,
        country: &CountryId,
    ) -> Option<&[(Ambition, String)]> {
        let key = (content.pinned(|| content.hash()), seed, scenario);
        if self.key != Some(key) {
            let (sender, receiver) = mpsc::channel();
            let (content, player, ctx) = (content.clone(), country.clone(), ctx.clone());
            std::thread::spawn(move || {
                let _ = sender.send(content.pinned(|| read(&content, player, seed, scenario)));
                ctx.request_repaint();
            });
            *self = Self {
                key: Some(key),
                pending: Some(receiver),
                aims: Aims::new(),
            };
        }
        match self.pending.as_ref().map(Receiver::try_recv) {
            Some(Err(TryRecvError::Empty)) => return None,
            // A world that cannot be read leaves the general ambition of a new campaign.
            Some(read) => {
                self.aims = read.unwrap_or_default();
                self.pending = None;
            }
            None => {}
        }
        Some(self.aims.get(country).map_or(&[], Vec::as_slice))
    }
}
fn read(content: &SharedContent, player: CountryId, seed: u64, scenario: Scenario) -> Aims {
    let Ok(world) = World::new_scenario(content, player, seed, scenario) else {
        return Aims::new();
    };
    (world.countries.keys())
        .map(|id| {
            let aims = (Ambition::ALL.iter().copied())
                .filter_map(|a| {
                    let subject = world.ambition_subject(content, id, a)?;
                    Some((a, world.ambition_text(content, a, &subject)))
                })
                .collect();
            (id.clone(), aims)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_menu_offers_what_a_new_campaign_of_each_country_would() {
        let content: SharedContent = sim_core::Content::grand_strategy_bundled().unwrap().into();
        let ctx = egui::Context::default();
        let mut openings = Openings::default();
        let mut aims = |code: &str| loop {
            let country = CountryId(code.into());
            let found = openings.aims(&ctx, &content, 7, Scenario::Sandbox, &country);
            if let Some(aims) = found {
                break aims.to_vec();
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        };
        for code in ["CUB", "IND", "POL", "SAU"] {
            let country = CountryId(code.into());
            let world = World::new(&content, country.clone(), 7).unwrap();
            let offered: Vec<_> = aims(code).into_iter().map(|(a, _)| a).collect();
            assert_eq!(
                offered,
                world.ambition_choices(&content, &country),
                "{code}"
            );
            assert!(!offered[0].general(), "{code}");
        }
        assert!(aims("nowhere").is_empty());
    }
}
