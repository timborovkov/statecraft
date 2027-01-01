//! The two or three people at home who would replace the player.
use super::*;

pub(crate) fn show(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let list = world.home_rivals(content);
    if list.is_empty() {
        return None;
    }
    let mut outcome = None;
    theme::section(ui, "Who could replace you");
    note(
        ui,
        "Your mistakes make them stronger. From 60 they act against you, and from 70 people call them the next leader.",
    );
    let closed = (world.politics_of(&world.player)).is_some_and(|p| !p.regime.competitive());
    for r in &list {
        theme::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(46.0), Sense::hover());
                let color = match r.camp {
                    Camp::Opposition(_) => INFO,
                    Camp::Wing(_) => BRASS,
                    Camp::Minister(_) => WARN,
                    Camp::Outcast(_) => BAD,
                };
                faces::portrait(ui.painter(), rect, &r.name, &world.player.0, color);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(RichText::new(&r.name).font(bold(16.0)).color(PARCHMENT));
                    ui.label(RichText::new(&r.role).font(body(13.0)).color(MUTED));
                    ui.label(RichText::new(&r.path).font(body(12.5)).color(FAINT));
                });
            });
            let color = theme::grade(100 - r.standing, 40, 60);
            theme::meter(
                ui,
                r.standing as f32 / 100.0,
                color,
                &format!("Standing {}", r.standing),
            );
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                leaders::trait_chips(ui, &r.traits);
            });
            for n in r.notes.iter().take(3) {
                note(
                    ui,
                    format!(
                        "{}  {} · {}",
                        theme::signed(i64::from(n.by)),
                        n.text,
                        theme::long_date(n.day)
                    ),
                );
            }
            let mut choices = vec![(
                RivalOrder::Discredit {
                    name: r.name.clone(),
                },
                "Attack their record",
                "megaphone",
            )];
            if matches!(r.camp, Camp::Wing(_)) {
                choices.push((
                    RivalOrder::Invite {
                        name: r.name.clone(),
                    },
                    "Offer a ministry",
                    "user",
                ));
            }
            if closed {
                choices.push((
                    RivalOrder::Arrest {
                        name: r.name.clone(),
                    },
                    "Have them arrested",
                    "lock",
                ));
            }
            ui.columns(choices.len(), |cells| {
                for (ui, (order, label, icon)) in cells.iter_mut().zip(choices) {
                    let action = StrategyAction::Rival(order);
                    outcome =
                        order_button(ui, content, world, action, label, icon).or(outcome.take());
                }
            });
        });
    }
    outcome
}
