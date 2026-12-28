//! The world going about its day: rivers run, trains and ships travel, aircraft cross the
//! sky and chimneys smoke. All of it is scenery on real courses. It follows the clock of
//! the map, not of the campaign, and says nothing about the state of a country; ships
//! alone thin out where the traffic of the campaign does.
use super::{canvas::Frame, cities, field, motion::PERIOD};
use crate::reference_atlas::Atlas;
use eframe::egui::{Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, Vec2, epaint::Vertex};
use std::{
    collections::HashMap,
    sync::{Arc, OnceLock},
};

/// Points per degree from which railways and their trains show.
const RAILS: f32 = 26.0;
/// Degrees a train and an aircraft cover in a second.
const TRAIN: f32 = 0.075;
const PLANE: f32 = 0.16;

/// A line in degrees and Miller degrees, with the way covered up to every point.
struct Course {
    points: Vec<[f32; 2]>,
    run: Vec<f32>,
    bounds: Rect,
}
impl Course {
    fn new(points: Vec<[f32; 2]>) -> Self {
        let mut run = vec![0.0];
        for w in points.windows(2) {
            let step = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
            run.push(run[run.len() - 1] + step);
        }
        let mut bounds = Rect::NOTHING;
        for p in &points {
            bounds.extend_with(Pos2::new(p[0], p[1]));
        }
        Self {
            points,
            run,
            bounds,
        }
    }
    fn long(&self) -> f32 {
        self.run.last().copied().unwrap_or(0.0)
    }
    /// The place `s` degrees from the start.
    fn at(&self, s: f32) -> [f32; 2] {
        let s = s.clamp(0.0, self.long());
        let i = self
            .run
            .partition_point(|r| *r < s)
            .clamp(1, self.points.len() - 1);
        let t = (s - self.run[i - 1]) / (self.run[i] - self.run[i - 1]).max(1e-6);
        let (a, b) = (self.points[i - 1], self.points[i]);
        [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
    }
}
/// Where something is on a way it repeats, from 0 to 1. A whole number of rounds fits into
/// the ambient period, so nothing jumps when the clock wraps.
fn round(time: f32, seconds: f32, start: f32) -> f32 {
    let rounds = (PERIOD as f32 / seconds.max(0.1)).round().max(1.0);
    (time * rounds / PERIOD as f32 + start).fract()
}
fn luck(n: usize) -> f32 {
    let v = (n as u64 + 1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    ((v ^ (v >> 29)) >> 40 & 0xffff) as f32 / 65536.0
}
/// Joins the short pieces of the atlas into long tracks, going on as straight as it can.
fn tracks(atlas: &Atlas) -> Vec<Course> {
    let lines: Vec<&Vec<[f32; 2]>> = (atlas.lines.iter())
        .filter(|l| l.kind == "rail" && l.points.len() > 1)
        .map(|l| &l.points)
        .collect();
    let node = |p: [f32; 2]| p.map(|v| (v * 500.0).round() as i32);
    let mut ends: HashMap<[i32; 2], Vec<usize>> = HashMap::new();
    for (i, l) in lines.iter().enumerate() {
        ends.entry(node(l[0])).or_default().push(i);
        ends.entry(node(l[l.len() - 1])).or_default().push(i);
    }
    let mut used = vec![false; lines.len()];
    let mut order: Vec<usize> = (0..lines.len()).collect();
    let span = |i: &usize| {
        let l = lines[*i];
        (l[0][0] - l[l.len() - 1][0]).hypot(l[0][1] - l[l.len() - 1][1])
    };
    order.sort_by(|a, b| span(b).total_cmp(&span(a)).then(a.cmp(b)));
    let mut out = vec![];
    for i in order {
        if std::mem::replace(&mut used[i], true) {
            continue;
        }
        let mut line = lines[i].clone();
        for _ in 0..2 {
            // Forwards from the end, then the same from the other one.
            loop {
                let (a, b) = (line[line.len() - 2], line[line.len() - 1]);
                let way = Vec2::new(b[0] - a[0], b[1] - a[1]).normalized();
                let mut best: Option<(f32, usize, bool)> = None;
                for k in ends.get(&node(b)).into_iter().flatten() {
                    let l = lines[*k];
                    if used[*k] {
                        continue;
                    }
                    let turned = node(l[0]) != node(b);
                    let next = if turned { l[l.len() - 2] } else { l[1] };
                    let bend = way.dot(Vec2::new(next[0] - b[0], next[1] - b[1]).normalized());
                    if bend > 0.4 && best.is_none_or(|(v, ..)| bend > v) {
                        best = Some((bend, *k, turned));
                    }
                }
                let Some((_, k, turned)) = best else { break };
                used[k] = true;
                if turned {
                    line.extend(lines[k].iter().rev().skip(1));
                } else {
                    line.extend(lines[k].iter().skip(1));
                }
            }
            line.reverse();
        }
        let line: Vec<_> = line.iter().map(|p| [p[0], field::miller(p[1])]).collect();
        let course = Course::new(line);
        if course.long() > 1.6 {
            out.push(course);
        }
    }
    out
}
/// Great circles between some of the largest cities.
fn flights() -> &'static [Course] {
    static FLIGHTS: OnceLock<Vec<Course>> = OnceLock::new();
    FLIGHTS.get_or_init(|| {
        let hubs = cities::largest(70);
        let ball = |p: &[f32; 2]| {
            let (x, y) = (p[0].to_radians(), field::unmiller(p[1]).to_radians());
            [y.cos() * x.cos(), y.cos() * x.sin(), y.sin()]
        };
        let mut out = vec![];
        for i in 0..hubs.len() * 4 {
            let from = &hubs[i % hubs.len()];
            let to = &hubs[(luck(i * 7 + 3) * hubs.len() as f32) as usize];
            let (a, b) = (ball(from), ball(to));
            let angle = (0..3)
                .map(|k| a[k] * b[k])
                .sum::<f32>()
                .clamp(-1.0, 1.0)
                .acos();
            if !(0.12..1.9).contains(&angle) {
                continue;
            }
            let mut course: Vec<[f32; 2]> = vec![];
            for s in 0..=40 {
                let t = s as f32 / 40.0;
                let (u, v) = (((1.0 - t) * angle).sin(), (t * angle).sin());
                let p: [f32; 3] = std::array::from_fn(|k| (a[k] * u + b[k] * v) / angle.sin());
                let mut x = p[1].atan2(p[0]).to_degrees();
                // Keep going the same way across the date line.
                if let Some(last) = course.last() {
                    x += ((last[0] - x) / 360.0).round() * 360.0;
                }
                course.push([x, field::miller(p[2].clamp(-1.0, 1.0).asin().to_degrees())]);
            }
            out.push(Course::new(course));
        }
        out
    })
}

#[derive(Clone, Default)]
pub(super) struct Cache {
    tracks: Option<Arc<OnceLock<Vec<Course>>>>,
}
/// Soft round puffs and other shapes in one mesh.
fn puff(mesh: &mut Mesh, at: Pos2, r: f32, color: Color32) {
    const N: u32 = 12;
    let first = mesh.vertices.len() as u32;
    let mut add = |pos, color| {
        mesh.vertices.push(Vertex {
            pos,
            uv: eframe::egui::epaint::WHITE_UV,
            color,
        });
    };
    add(at, color);
    for k in 0..N {
        let a = k as f32 / N as f32 * std::f32::consts::TAU;
        add(at + Vec2::angled(a) * r, Color32::TRANSPARENT);
    }
    for k in 0..N {
        mesh.add_triangle(first, first + 1 + k, first + 1 + (k + 1) % N);
    }
}
fn turn(v: Vec2) -> Vec2 {
    Vec2::new(-v.y, v.x)
}
/// The three copies of the world that may be in view.
fn copies(view: Rect, bounds: Rect) -> impl Iterator<Item = f32> {
    [-360.0, 0.0, 360.0]
        .into_iter()
        .filter(move |s| bounds.translate(Vec2::new(*s, 0.0)).intersects(view))
}
/// The window in degrees and Miller degrees.
fn window(frame: &Frame, margin: f32) -> Rect {
    let size = (frame.rect.size() + Vec2::splat(margin * 2.0)) / frame.scale;
    Rect::from_center_size(Pos2::new(frame.center[0], frame.center[1]), size)
}
fn place(frame: &Frame, p: [f32; 2], shift: f32) -> Pos2 {
    frame.rect.center()
        + Vec2::new(
            (p[0] + shift - frame.center[0]) * frame.scale,
            (frame.center[1] - p[1]) * frame.scale,
        )
}

/// A line with its corners cut twice.
pub(super) fn rounded(mut line: Vec<Pos2>) -> Vec<Pos2> {
    for _ in 0..2 {
        let (Some(first), Some(last)) = (line.first().copied(), line.last().copied()) else {
            return line;
        };
        let mut next = vec![first];
        for w in line.windows(2) {
            next.extend([w[0].lerp(w[1], 0.25), w[0].lerp(w[1], 0.75)]);
        }
        next.push(last);
        line = next;
    }
    line
}
/// Glints that run down a river.
pub(super) fn current(painter: &Painter, points: &[Pos2], scale: f32, time: f32) {
    let clip = painter.clip_rect();
    let gap = 26.0;
    let near = ((scale - 14.0) / 40.0).clamp(0.0, 1.0);
    let color = Color32::from_rgb(168, 212, 232).gamma_multiply(0.20 + 0.40 * near);
    let width = 0.8 + 0.7 * near + ((scale - 60.0) / 200.0).clamp(0.0, 1.0);
    for (at, along) in super::routes::beads(points, gap, round(time, gap / 11.0, 0.0)) {
        if clip.contains(at) {
            let half = along * (2.2 + 1.8 * near);
            painter.line_segment([at - half, at + half], Stroke::new(width, color));
        }
    }
}
/// Railways and the trains on them.
pub(super) fn trains(
    cache: &mut Cache,
    painter: &Painter,
    frame: &Frame,
    atlas: &Arc<Atlas>,
    drawn: bool,
    time: Option<f32>,
) {
    let scale = frame.scale;
    if scale < RAILS {
        return;
    }
    let tracks = cache.tracks.get_or_insert_with(|| {
        let (cell, atlas) = (Arc::new(OnceLock::new()), atlas.clone());
        let ready = cell.clone();
        std::thread::spawn(move || ready.set(tracks(&atlas)));
        cell
    });
    let Some(tracks) = tracks.get() else {
        painter.ctx().request_repaint();
        return;
    };
    let fade = ((scale - RAILS) / 14.0).clamp(0.0, 1.0);
    let view = window(frame, 20.0);
    let clip = painter.clip_rect().expand(20.0);
    let close = ((scale - 40.0) / 160.0).clamp(0.0, 1.0);
    let bed = Color32::from_rgb(34, 30, 30).gamma_multiply((0.42 + 0.25 * close) * fade);
    let steel = Color32::from_rgb(176, 170, 160).gamma_multiply(0.75 * fade * close);
    let mut cars: Vec<Shape> = vec![];
    for (i, track) in tracks.iter().enumerate() {
        for shift in copies(view, track.bounds) {
            if !drawn {
                // Only the stretches in view, thinned to what can be seen.
                let mut run: Vec<Pos2> = vec![];
                let flush = |run: &mut Vec<Pos2>| {
                    if run.len() > 1 {
                        let line = std::mem::take(run);
                        if close > 0.0 {
                            painter.add(Shape::line(
                                line.clone(),
                                Stroke::new(1.2 + 1.6 * close, bed),
                            ));
                            painter.add(Shape::line(line, Stroke::new(0.6 + 0.4 * close, steel)));
                        } else {
                            painter.add(Shape::line(line, Stroke::new(1.0_f32, bed)));
                        }
                    }
                    run.clear();
                };
                let mut last: Option<Pos2> = None;
                for p in &track.points {
                    let p = place(frame, *p, shift);
                    if let Some(q) = last {
                        if p.distance_sq(q) < 2.0 {
                            continue;
                        }
                        if !Rect::from_two_pos(p, q).intersects(clip) {
                            flush(&mut run);
                        }
                    }
                    run.push(p);
                    last = Some(p);
                }
                flush(&mut run);
            }
            let Some(time) = time else { continue };
            let long = track.long();
            let count = (long / 5.0).ceil() as usize;
            for k in 0..count {
                let n = i * 31 + k;
                let way = round(time, long / TRAIN, k as f32 / count as f32 + luck(n));
                let back = luck(n + 5) < 0.5;
                // Trains slip in and out where their line ends.
                let end = (way.min(1.0 - way) * long / 0.12).min(1.0);
                let s = if back { 1.0 - way } else { way } * long;
                if !clip.contains(place(frame, track.at(s), shift)) {
                    continue;
                }
                let step = (scale * 0.021).clamp(2.6, 8.5);
                let wide = (scale * 0.0085).clamp(1.5, 3.6);
                let paint = [
                    [196, 62, 48],
                    [58, 104, 168],
                    [226, 222, 210],
                    [64, 124, 86],
                    [214, 156, 52],
                ][(luck(n + 9) * 5.0) as usize % 5];
                let paint = Color32::from_rgb(paint[0], paint[1], paint[2]);
                let freight = luck(n + 2) < 0.4;
                let length = if freight { 8 } else { 5 };
                let behind = if back { step } else { -step } / scale;
                let spot = |c: f32| place(frame, track.at(s + behind * c), shift);
                for c in 0..length {
                    let c = c as f32;
                    let (a, b) = (spot(c), spot(c + 0.84));
                    let color = match (c > 0.0, freight) {
                        (true, true) if c as i32 % 3 == 1 => Color32::from_rgb(136, 84, 62),
                        (true, true) => Color32::from_rgb(112, 112, 116),
                        (true, false) => paint.lerp_to_gamma(Color32::WHITE, 0.35),
                        _ => paint,
                    };
                    let dark = Color32::from_black_alpha((150.0 * fade * end) as u8);
                    cars.push(Shape::line_segment([a, b], Stroke::new(wide + 1.3, dark)));
                    let color = color.gamma_multiply(fade * end);
                    cars.push(Shape::line_segment([a, b], Stroke::new(wide, color)));
                }
            }
        }
    }
    painter.extend(cars);
}
/// Ships on the sea lanes, each with a wake. Lanes with more traffic carry more of them.
/// Lanes are drawn for the whole world and cut a few capes: no ship shows on `land`.
pub(super) fn ships(
    painter: &Painter,
    frame: &Frame,
    traffic: &[i32],
    land: &dyn Fn(Pos2) -> bool,
    time: f32,
) {
    let fade = ((frame.scale - 7.0) / 5.0).clamp(0.0, 1.0);
    if fade <= 0.0 {
        return;
    }
    let clip = painter.clip_rect().expand(12.0);
    let long = (frame.scale * 0.075).clamp(2.6, 11.0);
    let mut wakes = Mesh::default();
    let mut hulls: Vec<Shape> = vec![];
    for (i, points) in super::routes::shipping(frame, clip, traffic) {
        let load = traffic[i] as f32 / 1000.0;
        let gap = 210.0 - 110.0 * load.sqrt().min(1.0);
        for (side, start) in [(1.0, luck(i)), (-1.0, luck(i + 90))] {
            let way = round(time, gap / 5.0, start);
            let phase = if side > 0.0 { way } else { 1.0 - way };
            for (at, along) in super::routes::beads(&points, gap, phase) {
                if !clip.contains(at) {
                    continue;
                }
                let ahead = along * side;
                let beam = turn(ahead);
                let at = at + beam * (2.0 + long * 0.5);
                if land(at) || land(at + ahead * long * 0.6) {
                    continue;
                }
                let foam = Color32::from_rgb(190, 220, 232).gamma_multiply(0.34 * fade);
                let first = wakes.vertices.len() as u32;
                let (stern, tail) = (at - ahead * long * 0.4, at - ahead * long * 3.0);
                for (pos, color) in [
                    (stern + beam * long * 0.10, foam),
                    (stern - beam * long * 0.10, foam),
                    (tail - beam * long * 0.55, Color32::TRANSPARENT),
                    (tail + beam * long * 0.55, Color32::TRANSPARENT),
                ] {
                    wakes.colored_vertex(pos, color);
                }
                wakes.add_triangle(first, first + 1, first + 2);
                wakes.add_triangle(first, first + 2, first + 3);
                let hull = [
                    ahead * 0.55,
                    ahead * 0.25 + beam * 0.13,
                    ahead * -0.45 + beam * 0.13,
                    ahead * -0.45 - beam * 0.13,
                    ahead * 0.25 - beam * 0.13,
                ];
                hulls.push(Shape::convex_polygon(
                    hull.iter().map(|v| at + *v * long).collect(),
                    Color32::from_rgb(64, 56, 58).gamma_multiply(fade),
                    Stroke::new(
                        0.7_f32,
                        Color32::from_rgb(214, 206, 190).gamma_multiply(fade),
                    ),
                ));
                if long > 6.0 {
                    let bridge = at - ahead * long * 0.32;
                    let cross = beam * long * 0.10;
                    let white = Color32::from_rgb(236, 230, 218);
                    let line = Stroke::new(long * 0.13, white);
                    hulls.push(Shape::line_segment([bridge - cross, bridge + cross], line));
                }
            }
        }
    }
    painter.add(Shape::mesh(wakes));
    painter.extend(hulls);
}
/// Smoke over the chimneys of a town, carried off by the west wind.
pub(super) fn smoke(painter: &Painter, vents: &[cities::Vent], time: f32) {
    let mut mesh = Mesh::default();
    for (n, vent) in vents.iter().enumerate() {
        const PUFFS: usize = 7;
        for k in 0..PUFFS {
            let age = round(time, 7.0, k as f32 / PUFFS as f32 + luck(n));
            let sway = (age * 5.0 + luck(n + k) * 6.0).sin() * 0.25;
            let drift = Vec2::new(4.2 * age.powf(1.25), -2.6 * age.powf(0.8) + sway * age);
            let r = vent.unit * vent.size * (0.8 + 3.2 * age);
            let grey = if vent.steam { 236 } else { 172 };
            let alpha = 0.50 * vent.alpha * (1.0 - age).powf(1.3) * (age * 9.0).min(1.0);
            let color = Color32::from_rgb(grey, grey, grey).gamma_multiply(alpha);
            puff(&mut mesh, vent.at + drift * vent.unit, r, color);
        }
    }
    if !mesh.is_empty() {
        painter.add(Shape::mesh(mesh));
    }
}
/// Aircraft on great circles, with a trail behind and a shadow far below.
pub(super) fn aircraft(painter: &Painter, frame: &Frame, time: f32) {
    let clip = painter.clip_rect().expand(16.0);
    let view = window(frame, 40.0);
    let size = (2.6 + frame.scale * 0.030).clamp(2.8, 9.0);
    // The whole world would be a swarm: far out only every fourth one flies.
    let every = if frame.scale < 9.0 { 4 } else { 1 };
    for (n, course) in flights().iter().enumerate().step_by(every) {
        for shift in copies(view, course.bounds) {
            let long = course.long();
            let way = round(time, long / PLANE, luck(n * 3 + 1));
            let s = way * long;
            let at = place(frame, course.at(s), shift);
            if !clip.contains(at) {
                continue;
            }
            let end = (way.min(1.0 - way) * long / 0.8).min(1.0);
            let back = |px: f32| place(frame, course.at(s - px / frame.scale), shift);
            let ahead = (at - back(3.0)).normalized();
            if !ahead.is_finite() || ahead == Vec2::ZERO {
                continue;
            }
            let wing = turn(ahead);
            let mut trail = Mesh::default();
            const PARTS: usize = 6;
            for k in 0..=PARTS {
                let t = k as f32 / PARTS as f32;
                let p = back(size * (0.6 + 13.0 * t));
                let white = Color32::from_white_alpha((92.0 * end * (1.0 - t)) as u8);
                trail.colored_vertex(p + wing * size * 0.10, white);
                trail.colored_vertex(p - wing * size * 0.10, white);
            }
            for k in 0..PARTS as u32 {
                trail.add_triangle(k * 2, k * 2 + 1, k * 2 + 2);
                trail.add_triangle(k * 2 + 1, k * 2 + 2, k * 2 + 3);
            }
            painter.add(Shape::mesh(trail));
            let plane = |at: Pos2, color: Color32| {
                let line = |a: Vec2, b: Vec2, w: f32| {
                    let ends = [at + a * size, at + b * size];
                    painter.line_segment(ends, Stroke::new(size * w, color));
                };
                line(ahead * 0.62, ahead * -0.55, 0.17);
                // Swept wings and tail.
                for side in [1.0, -1.0] {
                    line(ahead * 0.12, wing * 0.62 * side - ahead * 0.22, 0.15);
                    line(ahead * -0.42, wing * 0.24 * side - ahead * 0.58, 0.10);
                }
            };
            let below = Vec2::new(size * 0.9, size * 1.5);
            plane(at + below, Color32::from_black_alpha((52.0 * end) as u8));
            plane(at, Color32::from_rgb(244, 242, 236).gamma_multiply(end));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_jumps_when_the_clock_of_the_map_wraps() {
        for seconds in [2.3, 7.0, 64.0, 900.0, 5000.0] {
            let (end, start) = (round(PERIOD as f32, seconds, 0.3), round(0.0, seconds, 0.3));
            let gap = (end - start).abs();
            assert!(gap.min(1.0 - gap) < 1e-3, "{seconds}: {end} {start}");
        }
    }
    #[test]
    fn a_course_is_followed_at_an_even_pace() {
        let course = Course::new(vec![[0.0, 0.0], [1.0, 0.0], [1.0, 3.0]]);
        assert_eq!(course.long(), 4.0);
        assert_eq!(course.at(0.5), [0.5, 0.0]);
        assert_eq!(course.at(2.0), [1.0, 1.0]);
        assert_eq!(course.at(9.0), [1.0, 3.0]);
    }
    #[test]
    fn flights_join_far_cities_without_breaking_at_the_date_line() {
        assert!(flights().len() > 100);
        for course in flights() {
            for w in course.points.windows(2) {
                assert!((w[0][0] - w[1][0]).abs() < 90.0);
            }
        }
    }
}
