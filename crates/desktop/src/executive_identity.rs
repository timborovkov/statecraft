use crate::{screens::kit::*, theme};
use eframe::egui;
use sim_core::*;

/// The day the holder took office. A term that began before the campaign is in the table of
/// opening terms, if its holder is.
fn since(country: &CountryId, view: &ExecutiveIdentityView) -> String {
    if view.holder_since.units() > 0 {
        return theme::long_date(view.holder_since);
    }
    crate::terms_2000::since(&country.0, &view.name)
        .map_or_else(|| "before the campaign began".into(), theme::long_date_of)
}

/// Called only after the owning-country privacy guard in the Institutions screen.
pub fn show(ui: &mut egui::Ui, content: &Content, world: &World) {
    let view = match world.executive_identity_view(content, &world.player) {
        Ok(Some(view)) => view,
        Ok(None) => return,
        Err(reason) => {
            ui.line(format!("Executive profile unavailable: {reason}"));
            return;
        }
    };
    let kind = match &view.holder {
        ExecutiveHolder::Person { .. } => "Person",
        ExecutiveHolder::Collective { .. } => match &view.body_origin {
            // Named after the person who leads it: "Cabinet of ...".
            Some(ExecutiveBodyOrigin::Generated { .. }) => view.name.as_str(),
            _ => "Collective leadership",
        },
        ExecutiveHolder::Vacant => "Vacant office",
        ExecutiveHolder::Unknown => "Leader unknown",
    };
    ui.label(
        egui::RichText::new(format!(
            "{kind} · in office since {}",
            since(&world.player, &view)
        ))
        .color(theme::MUTED),
    )
    .on_hover_text(format!(
        "{} · government #{} from {}. Reference records never replace the leader in play.",
        view.name,
        view.government.0,
        theme::long_date(view.mandate_since)
    ));
    if matches!(view.holder, ExecutiveHolder::Collective { .. }) {
        let invented = matches!(
            view.body_origin,
            Some(ExecutiveBodyOrigin::Generated { .. })
        );
        if view.members.is_empty() {
            // The opening data may not know who sat on a council; an invented one has its leader.
            if !invented {
                ui.fine("Its members are not on record.");
            }
        } else {
            fact(
                ui,
                "Members",
                view.members
                    .iter()
                    .map(|(_, name)| name.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
            );
        }
    }
    Drawer::new("Past governments")
        .icon("clock")
        .aside(view.tenures.len().to_string(), theme::MUTED)
        .id_salt("executive_history")
        .show(ui, |ui| {
            for term in view.tenures.iter().rev() {
                let tenure = &term.tenure;
                entry(
                    ui,
                    &format!("#{} · {}", tenure.government.0, term.name),
                    format!(
                        "{} to {}",
                        theme::long_date(tenure.from_day),
                        tenure
                            .until_day
                            .map(date)
                            .unwrap_or_else(|| "present".into())
                    ),
                    theme::PARCHMENT,
                );
            }
            ui.fine("The oldest governments drop off this list in long campaigns.");
        });
    Drawer::new("Leadership sources")
        .icon("book")
        .id_salt("executive_source")
        .show(ui, |ui| {
            ui.line(format!("Opening reference: {}", view.opening_office_title));
            ui.line(format!(
                "Source {} / {} · {:?}",
                view.source, view.source_version, view.quality
            ));
            if let Some(term) = &view.opening_reference_term {
                ui.fine(format!("Opening reference term: {term}"));
            }
            ui.fine(format!(
                "Opening office reference: {}",
                view.opening_office.0
            ));
            match &view.holder {
                ExecutiveHolder::Person { person } => {
                    ui.fine(format!("Person reference: {}", person.0));
                }
                ExecutiveHolder::Collective { body } => {
                    ui.fine(format!("Governing-body reference: {}", body.0));
                }
                _ => {}
            }
        });
    ui.add_space(4.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_show_people_unknown_and_collective_without_mutating_at_both_scales() {
        let content = Content::from_json(include_str!(
            "../../../data/synthetic-executive-identities-test.json"
        ))
        .unwrap();
        for scale in [1.0, 1.4] {
            for (country, expected) in [
                ("AUR", "Person · in office since"),
                ("BOR", "Leader unknown · in office since"),
                ("COR", "Collective leadership · in office since"),
            ] {
                let world = World::new(&content, CountryId(country.into()), 17).unwrap();
                let before = world.clone();
                let ctx = crate::screens::kit::test_context();
                ctx.set_zoom_factor(scale);
                let output = crate::testing::frame(
                    &ctx,
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1440.0 / scale, 940.0 / scale),
                        )),
                        ..Default::default()
                    },
                    |ui| {
                        egui::CentralPanel::default().show(ui, |ui| show(ui, &content, &world));
                    },
                );
                let labels = output
                    .shapes
                    .iter()
                    .filter_map(|shape| match &shape.shape {
                        egui::Shape::Text(text) => Some(text.galley.text()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                assert!(labels.contains(expected), "{labels}");
                if country == "COR" {
                    assert!(labels.contains("Its members are not on record"));
                }
                assert_eq!(world, before);
            }
        }
    }
    /// The page of a successor names a person, not an anonymous body.
    #[test]
    fn a_successor_is_named_with_their_government() {
        let content = Content::grand_strategy_bundled().unwrap();
        let mut world = World::new(&content, CountryId("JPN".into()), 17).unwrap();
        let action = StrategyAction::Leader(LeaderOrder::Resign {
            exit: WayOut::Succession,
        });
        world.issue(&content, Action::Strategy { action }).unwrap();
        world.advance(&content, DaySpan::new(1)).unwrap();
        let name = world.leader_of(&world.player).unwrap().name.clone();
        let ctx = crate::screens::kit::test_context();
        let output = crate::testing::frame(&ctx, egui::RawInput::default(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| show(ui, &content, &world));
        });
        let labels: Vec<_> = (output.shapes.iter())
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Text(text) => Some(text.galley.text()),
                _ => None,
            })
            .collect();
        let labels = labels.join("\n");
        assert!(
            labels.contains(&format!("of {name} · in office")),
            "{labels}"
        );
        assert!(!labels.contains("not on record"), "{labels}");
    }
}
