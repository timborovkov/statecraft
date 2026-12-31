//! Painted shapes of the politics panel: wedges, arcs, portraits and reason lists.
use super::*;

pub(super) fn sum(reasons: &Reasons) -> i32 {
    reasons.iter().map(|(_, v)| v).sum()
}
/// The signed reasons behind a gauge and where it is heading.
pub(super) fn why(ui: &mut Ui, title: &str, now: i32, reasons: &Reasons, higher_is_better: bool) {
    let sign = if higher_is_better { 1 } else { -1 };
    let mut lines: Vec<(String, String, Color32)> = reasons
        .iter()
        .map(|(label, v)| {
            (
                label.clone(),
                theme::signed(i64::from(*v)),
                sign_color(i64::from(v * sign)),
            )
        })
        .collect();
    let target = sum(reasons).clamp(0, 100);
    let limit = 16;
    if lines.len() > limit {
        let rest: i32 = reasons[limit..].iter().map(|(_, v)| v).sum();
        lines.truncate(limit);
        lines.push((
            "Everything else".into(),
            theme::signed(i64::from(rest)),
            sign_color(i64::from(rest * sign)),
        ));
    }
    breakdown(
        ui,
        title,
        (
            target.to_string(),
            sign_color(i64::from((target - now) * sign)),
        ),
        &lines,
    );
    note(
        ui,
        match target - now {
            0 => format!("Steady at {now}."),
            d if d > 0 => format!("Now {now}, rising towards {target}."),
            _ => format!("Now {now}, falling towards {target}."),
        },
    );
}
/// One wedge of a ring between two angles, measured clockwise from the left.
pub(super) fn wedge(
    p: &Painter,
    center: Pos2,
    radii: (f32, f32),
    from: f32,
    to: f32,
    color: Color32,
) {
    let steps = (((to - from) * radii.1 / 5.0).ceil() as usize).max(1);
    let at = |angle: f32, r: f32| center + Vec2::new(-angle.cos(), -angle.sin()) * r;
    let shade = color.lerp_to_gamma(INK, 0.32);
    let mut mesh = egui::epaint::Mesh::default();
    for i in 0..=steps {
        let angle = from + (to - from) * i as f32 / steps as f32;
        mesh.colored_vertex(at(angle, radii.0), shade);
        mesh.colored_vertex(at(angle, radii.1), color);
        if i > 0 {
            let n = i as u32 * 2;
            mesh.add_triangle(n - 2, n - 1, n);
            mesh.add_triangle(n - 1, n + 1, n);
        }
    }
    p.add(Shape::mesh(mesh));
}
pub(super) fn arc(p: &Painter, center: Pos2, radius: f32, from: f32, to: f32, stroke: Stroke) {
    let steps = (((to - from).abs() * radius / 4.0).ceil() as usize).max(2);
    let points = (0..=steps)
        .map(|i| {
            let a = from + (to - from) * i as f32 / steps as f32;
            center + Vec2::new(-a.cos(), -a.sin()) * radius
        })
        .collect();
    p.add(Shape::line(points, stroke));
}
