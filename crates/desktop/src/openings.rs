//! What every country could aim for on the first day, for the main menu.
//!
//! The ambitions depend on the situation of a country, so the menu needs the opening world.
//! It takes a few seconds to build and is built once, away from the drawing thread.
use eframe::egui;
use sim_core::{Ambition, CountryId, Scenario, SharedContent, World};
use std::collections::BTreeMap;
use std::sync::mpsc::{self, Receiver};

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
        if let Some(aims) = self.pending.as_ref().and_then(|r| r.try_recv().ok()) {
            self.aims = aims;
            self.pending = None;
        }
        self.aims.get(country).map(Vec::as_slice)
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
