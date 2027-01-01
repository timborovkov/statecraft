//! Text that had to be shortened shows in full while the pointer rests on it.
use crate::theme;
use eframe::egui::{
    Color32, Galley, Id, LayerId, Order, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2, vec2,
};

/// Call after painting a line. It stands above the line, out of the way of the tooltip the
/// row itself may have below it.
pub fn reveal(painter: &Painter, rect: Rect, galley: &Galley, text: &str) {
    if !galley.elided {
        return;
    }
    let ctx = painter.ctx();
    let Some(at) = ctx.pointer_hover_pos() else {
        return;
    };
    let seen = rect.expand2(vec2(2.0, 5.0)).intersect(painter.clip_rect());
    // Nothing under another window answers the pointer.
    let covered = (ctx.layer_id_at(at)).is_some_and(|layer| layer != painter.layer_id());
    if !seen.contains(at) || covered {
        return;
    }
    let p = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("cut text")));
    let screen = ctx.content_rect().shrink(4.0);
    let full = p.layout(
        text.to_owned(),
        theme::body(14.0),
        theme::PARCHMENT,
        screen.width().min(340.0),
    );
    let size = full.size() + Vec2::splat(12.0);
    let left = rect.left().min(screen.right() - size.x).max(screen.left());
    let mut top = rect.top() - size.y - 4.0;
    if top < screen.top() {
        top = rect.bottom() + 4.0;
    }
    let plate = Rect::from_min_size(Pos2::new(left, top), size);
    p.rect(
        plate,
        theme::R,
        theme::PANEL,
        Stroke::new(1.0_f32, theme::BRASS_DIM),
        StrokeKind::Inside,
    );
    p.galley(plate.min + Vec2::splat(6.0), full, Color32::WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{self, Align2, Shape};

    #[test]
    fn a_cut_line_shows_in_full_under_the_pointer_and_a_whole_one_does_not() {
        let ctx = crate::screens::kit::themed_context();
        let text = "Ministry of Posts and Telecommunications";
        let shown = |room: f32| {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(600.0, 300.0))),
                events: vec![egui::Event::PointerMoved(Pos2::new(30.0, 100.0))],
                ..Default::default()
            };
            let mut output = Default::default();
            for _ in 0..2 {
                output = crate::testing::frame(&ctx, input.clone(), |ui| {
                    egui::CentralPanel::default().show(ui, |ui| {
                        let at = Pos2::new(20.0, 100.0);
                        let (font, ink) = (theme::body(14.0), theme::PARCHMENT);
                        crate::screens::kit::clipped(
                            ui,
                            at,
                            Align2::LEFT_CENTER,
                            text,
                            font,
                            ink,
                            room,
                        );
                    });
                });
            }
            let output: egui::FullOutput = output;
            let whole = |s: &egui::epaint::ClippedShape| matches!(&s.shape, Shape::Text(t) if !t.galley.elided && t.galley.text() == text);
            output.shapes.iter().filter(|s| whole(s)).count()
        };
        assert_eq!(shown(80.0), 1, "only the plate has it in full");
        assert_eq!(shown(500.0), 1, "only the line itself");
    }
}
