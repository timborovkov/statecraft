//! Named cities on the map: which ones are in view, how large each may stand, their
//! models, names and what the pointer means. The models themselves are painted once in
//! the background by [`art`]; a frame only places finished pictures.
use super::{
    canvas::{Frame, wrap_longitude},
    field, *,
};
use crate::{grand, reference_atlas::Atlas, theme};
use art::{Plan, Style, Works, extent};
use eframe::egui::{Mesh, RichText, Shape, TextureHandle, Ui};
use sim_core::{
    CityKind, CityLook, CityRank, CityView, Good, StrategyState, city_groups, province_profile,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Mutex, OnceLock},
};

#[path = "map_city_art.rs"]
mod art;

/// Points a house plot takes for every point a degree takes.
const PLOT: f32 = 0.020;
/// Scale, in points per degree, at which the models of each rank begin to rise.
fn threshold(rank: CityRank) -> f32 {
    match rank {
        CityRank::Metropolis => 27.0,
        CityRank::City => 36.0,
        CityRank::Town => 46.0,
        CityRank::Village => 56.0,
    }
}
/// Kilometres within which a city lies on the coast.
const NEAR: i32 = 12;
/// Pictures kept in memory, and painters at work at once.
const KEPT: usize = 90;
const PAINTERS: usize = 2;

/// Fixed facts about one hub: where it stands and which atlas dot it replaces.
struct Site {
    province: &'static str,
    kind: CityKind,
    /// Longitude and Miller latitude.
    at: [f32; 2],
    /// Points per kilometre for every point per degree.
    stretch: f32,
    atlas: Option<&'static str>,
    people: i32,
    /// This hub is a district of a larger one and is drawn as part of it.
    part: bool,
}
fn sites() -> &'static [Site] {
    static SITES: OnceLock<Vec<Site>> = OnceLock::new();
    SITES.get_or_init(|| {
        let mut out = vec![];
        for g in city_groups() {
            for h in &g.hubs {
                let [x, y] = h.at.map(|v| v as f32 / 1000.0);
                let near = |o: &sim_core::CityProfile| {
                    let d = (o.at[0] - h.at[0]).abs().max((o.at[1] - h.at[1]).abs());
                    o.kind != h.kind && d < 130 && (o.people, h.kind) > (h.people, o.kind)
                };
                out.push(Site {
                    province: &g.province,
                    kind: h.kind,
                    at: [x, field::miller(y)],
                    stretch: 1.0 / (111.2 * y.to_radians().cos().max(0.2)),
                    atlas: h.source.strip_prefix("ne:"),
                    people: h.people,
                    part: g.hubs.iter().any(near),
                });
            }
        }
        // Large cities get their room first.
        out.sort_by_key(|s| (-s.people, s.province, s.kind));
        out
    })
}
type Key = (&'static str, CityKind);

#[derive(Clone)]
struct Slot {
    plan: Plan,
    /// Pixels for each plot in the largest picture.
    res: f32,
    levels: Vec<TextureHandle>,
    half: f32,
    up: f32,
    down: f32,
    vents: Vec<art::Vent>,
    river: Vec<(f32, f32)>,
    /// Second at which it first appeared.
    born: f64,
    used: u64,
}
#[derive(Default)]
struct Desk {
    done: Vec<(Key, Plan, f32, art::Picture)>,
    busy: BTreeSet<Key>,
}
#[derive(Clone, Default)]
pub struct Cache {
    /// Day and number of orders the views were made for.
    stamp: (u32, usize),
    views: BTreeMap<&'static str, Arc<Vec<CityView>>>,
    slots: BTreeMap<Key, Slot>,
    desk: Arc<Mutex<Desk>>,
    rivers: Option<Arc<Rivers>>,
    frame: u64,
}
/// A chimney on screen.
pub struct Vent {
    pub at: Pos2,
    /// Points for each plot.
    pub unit: f32,
    pub size: f32,
    pub steam: bool,
    pub alpha: f32,
}
/// The largest cities of the world in degrees and Miller degrees.
pub fn largest(n: usize) -> Vec<[f32; 2]> {
    let mut out: Vec<[f32; 2]> = vec![];
    for site in sites().iter().filter(|s| !s.part) {
        let apart = |p: &[f32; 2]| (p[0] - site.at[0]).hypot(p[1] - site.at[1]) > 2.0;
        if out.len() < n && out.iter().all(apart) {
            out.push(site.at);
        }
    }
    out
}
/// One city on screen this frame.
pub struct Shown {
    pub view: CityView,
    /// Ground the model covers, for the pointer and for other labels.
    pub body: Rect,
    middle: Pos2,
    /// How far it has faded in.
    alpha: f32,
    model: bool,
    pub label: Rect,
    pub vents: Vec<Vent>,
    /// The river through the town, on screen.
    pub river: Vec<Pos2>,
}
impl Shown {
    pub fn hit(&self, p: Pos2) -> bool {
        let d = (p - self.body.center()) / (self.body.size() * 0.5).max(Vec2::splat(7.0));
        d.length_sq() < 1.0 || self.label.contains(p)
    }
}

/// How a town is built. The look of its part of the world decides, refined by country:
/// the land it was built on, not who holds it today.
fn style(look: CityLook, province: &str) -> Style {
    let country = province.split('.').next().unwrap_or("");
    match look {
        CityLook::Europe => match country {
            "NOR" | "SWE" | "FIN" | "DNK" | "ISL" | "EST" | "LVA" => Style::Nordic,
            "GBR" | "IRL" | "NLD" | "BEL" => Style::BritishIsles,
            "ESP" | "PRT" | "ITA" | "GRC" | "MLT" | "CYP" | "HRV" | "ALB" | "MKD" => {
                Style::Mediterranean
            }
            "POL" | "CZE" | "SVK" | "HUN" | "ROU" | "BGR" | "SRB" | "BIH" | "LTU" => {
                Style::EastEurope
            }
            _ => Style::WestEurope,
        },
        CityLook::Eurasia => match country {
            "UKR" | "BLR" | "MDA" => Style::EastEurope,
            "RUS" | "KAZ" => Style::Russia,
            _ => Style::CentralAsia,
        },
        CityLook::NorthAmerica => match country {
            "USA" | "CAN" => Style::NorthAmerica,
            _ => Style::LatinAmerica,
        },
        CityLook::EastAsia => match country {
            "JPN" | "KOR" => Style::Japan,
            _ => Style::China,
        },
        CityLook::LatinAmerica => Style::LatinAmerica,
        CityLook::Africa => Style::Africa,
        CityLook::MiddleEast => Style::MiddleEast,
        CityLook::SouthAsia => Style::SouthAsia,
        CityLook::SoutheastAsia => Style::SoutheastAsia,
        CityLook::Oceania => Style::Oceania,
    }
}
/// Rivers of the atlas that pass close to a city, in plots from its middle: east, south.
type Rivers = BTreeMap<Key, Vec<[f32; 2]>>;
/// Plots within which a river belongs to a city.
const BANK: f32 = 6.0;
fn rivers(atlas: &Atlas) -> Rivers {
    let mut out: BTreeMap<Key, (f32, Vec<[f32; 2]>)> = BTreeMap::new();
    let lines: Vec<_> = atlas.lines.iter().filter(|l| l.kind == "rivers").collect();
    for site in sites().iter().filter(|s| !s.part) {
        let lat = field::unmiller(site.at[1]);
        let local = |p: &[f32; 2]| {
            [
                (p[0] - site.at[0]) / PLOT,
                (site.at[1] - field::miller(p[1])) / (PLOT * art::SLANT),
            ]
        };
        for line in &lines {
            let [west, south, east, north] = line.bounds;
            let near = 0.3;
            if site.at[0] < west - near
                || site.at[0] > east + near
                || lat < south - near
                || lat > north + near
            {
                continue;
            }
            let points: Vec<[f32; 2]> = line.points.iter().map(local).collect();
            // How close each stretch comes to the middle.
            let gap = |w: &[[f32; 2]]| {
                let d = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
                let l = (d[0] * d[0] + d[1] * d[1]).max(1e-6);
                let t = (-(w[0][0] * d[0] + w[0][1] * d[1]) / l).clamp(0.0, 1.0);
                (w[0][0] + d[0] * t).hypot(w[0][1] + d[1] * t)
            };
            let Some((at, best)) = points
                .windows(2)
                .map(gap)
                .enumerate()
                .min_by(|a, b| a.1.total_cmp(&b.1))
            else {
                continue;
            };
            let key = (site.province, site.kind);
            if best > BANK || out.get(&key).is_some_and(|(d, _)| *d <= best) {
                continue;
            }
            // From there up and down stream until it has left the town.
            let away = |p: &[f32; 2]| p[0].hypot(p[1]) > 40.0;
            let mut course: Vec<[f32; 2]> = vec![];
            for p in points[..=at].iter().rev() {
                course.push(*p);
                if away(p) {
                    break;
                }
            }
            course.reverse();
            for p in &points[at + 1..] {
                course.push(*p);
                if away(p) {
                    break;
                }
            }
            out.insert(key, (best, course));
        }
    }
    out.into_iter().map(|(k, (_, line))| (k, line)).collect()
}
fn seed(key: Key) -> u64 {
    let text = key.0.bytes().chain(key.1.key().bytes());
    text.fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}
/// The picture a city deserves today. Small changes give the same plan.
fn plan(v: &CityView, harbour: Option<&CityView>, river: Option<&[[f32; 2]]>) -> Plan {
    let kind = v.kind();
    let level = |goods: &[Good]| {
        let these = v.industry.iter().filter(|(g, _)| goods.contains(g));
        let sum: i32 = these.map(|(_, n)| n).sum();
        match sum {
            0 => 0,
            1..=2 => 1,
            3..=5 => 2,
            _ => 3,
        }
    };
    let works = Works {
        halls: level(&[
            Good::Machinery,
            Good::Vehicles,
            Good::Electronics,
            Good::Consumer,
            Good::Arms,
            Good::Pharma,
        ])
        .min(if kind == CityKind::Works { 3 } else { 2 })
        .max(i32::from(kind == CityKind::Works)),
        tanks: level(&[Good::Oil, Good::Gas, Good::Chemicals]),
        mines: level(&[Good::Coal, Good::Metals]),
        silos: level(&[Good::Grain]),
        furnaces: level(&[Good::Steel]),
        power: if kind == CityKind::Works {
            (v.infrastructure / 30).min(3)
        } else {
            0
        },
    };
    let port = harbour.unwrap_or(v);
    let docks = if port.kind() == CityKind::Port {
        (2 + port.port).min(4)
    } else {
        i32::from(kind == CityKind::Main && v.profile.shore <= NEAR && v.profile.sea.is_some())
    };
    let seed = seed((v.province, kind));
    let size = |people: i64| (extent(people) * 2.0).round() as i32 * 5;
    let harbour = port.kind() == CityKind::Port;
    let coast = port
        .profile
        .sea
        .filter(|_| harbour || port.profile.shore <= NEAR);
    // A port without a sea lies on its river, or on a basin where the atlas knows none.
    let basin = harbour && river.is_none();
    let water = coast.or(basin.then_some((seed % 360) as i32));
    let course = river.filter(|_| water.is_none()).unwrap_or_default();
    Plan {
        seed,
        style: style(v.look, v.province),
        size: size(v.people),
        first: size(i64::from(v.profile.people) * 1000),
        ruin: (v.ruin + 5) / 10,
        capital: v.capital,
        // A river port has its basin on a side of its own.
        water,
        river: (course.iter())
            .map(|p| p.map(|v| (v * 10.0).round() as i32))
            .collect(),
        docks,
        works,
        sites: v.building.len().min(3) as i32,
    }
}
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Cache {
    fn views(
        &mut self,
        content: &Content,
        world: &World,
        province: &'static str,
    ) -> Arc<Vec<CityView>> {
        let stamp = (world.day.units(), world.journal.len());
        if self.stamp != stamp {
            self.stamp = stamp;
            self.views.clear();
        }
        self.views
            .entry(province)
            .or_insert_with(|| Arc::new(world.city_views(content, province)))
            .clone()
    }
    /// Takes finished pictures from the painters.
    fn collect(&mut self, ctx: &egui::Context, now: f64) {
        let done = {
            let Ok(mut desk) = self.desk.lock() else {
                return;
            };
            // Two uploads a frame at most.
            let n = desk.done.len().min(2);
            let rest = desk.done.split_off(n);
            let done = std::mem::replace(&mut desk.done, rest);
            for (key, ..) in &done {
                desk.busy.remove(key);
            }
            if !desk.done.is_empty() {
                ctx.request_repaint();
            }
            done
        };
        for (key, plan, res, picture) in done {
            let levels = picture
                .levels
                .iter()
                .map(|(w, h, bytes)| {
                    ctx.load_texture(
                        format!("city-{}-{}-{w}", key.0, key.1.key()),
                        egui::ColorImage::from_rgba_premultiplied([*w, *h], bytes),
                        egui::TextureOptions::LINEAR,
                    )
                })
                .collect();
            let born = self.slots.get(&key).map_or(now, |s| s.born);
            self.slots.insert(
                key,
                Slot {
                    plan,
                    res,
                    levels,
                    half: picture.half,
                    up: picture.up,
                    down: picture.down,
                    vents: picture.vents,
                    river: picture.river,
                    born,
                    used: self.frame,
                },
            );
        }
        if self.slots.len() > KEPT {
            let mut ages: Vec<(u64, Key)> = self.slots.iter().map(|(k, s)| (s.used, *k)).collect();
            ages.sort();
            for (used, key) in ages.into_iter().take(self.slots.len() - KEPT) {
                if used + 2 < self.frame {
                    self.slots.remove(&key);
                }
            }
        }
    }
    fn order(&self, ctx: &egui::Context, key: Key, plan: Plan, res: f32) {
        let Ok(mut desk) = self.desk.lock() else {
            return;
        };
        if desk.busy.len() >= PAINTERS || !desk.busy.insert(key) {
            return;
        }
        let (desk, ctx) = (self.desk.clone(), ctx.clone());
        std::thread::spawn(move || {
            let picture = art::paint(&plan, res);
            if let Ok(mut desk) = desk.lock() {
                desk.done.push((key, plan, res, picture));
            }
            ctx.request_repaint();
        });
    }
    /// Places every city in view and paints the models. Names follow in `labels`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn paint(
        &mut self,
        ui: &Ui,
        painter: &egui::Painter,
        frame: &Frame,
        content: &Content,
        world: &World,
        atlas: Option<&Atlas>,
        still: bool,
    ) -> Vec<Shown> {
        let mut out: Vec<Shown> = vec![];
        if frame.scale < threshold(CityRank::Metropolis) {
            return out;
        }
        let ctx = ui.ctx();
        let now = ui.input(|i| i.time);
        self.frame += 1;
        self.collect(ctx, now);
        let rivers = (self.rivers)
            .get_or_insert_with(|| Arc::new(atlas.map(rivers).unwrap_or_default()))
            .clone();
        let mut placed: Vec<(Pos2, f32)> = vec![];
        let mut meshes: Vec<(f32, Mesh)> = vec![];
        let half = frame.rect.size() * 0.5 / frame.scale + Vec2::splat(1.6);
        for site in sites().iter().filter(|s| !s.part) {
            let dx = wrap_longitude(site.at[0] - frame.center[0]).abs();
            if dx > half.x || (site.at[1] - frame.center[1]).abs() > half.y {
                continue;
            }
            let views = self.views(content, world, site.province);
            let Some(view) = views.iter().find(|v| v.kind() == site.kind) else {
                continue;
            };
            let grown = (frame.scale - threshold(view.rank)) / 9.0;
            if grown <= 0.0 {
                continue;
            }
            let p = frame.place(site.at, site.at[0]);
            let harbour = (view.kind() != CityKind::Port)
                .then(|| {
                    let port = views.iter().find(|v| v.kind() == CityKind::Port)?;
                    let mut all = sites().iter();
                    all.any(|s| s.part && s.province == site.province && s.kind == CityKind::Port)
                        .then_some(port)
                })
                .flatten();
            let key = (site.province, site.kind);
            let plan = plan(view, harbour, rivers.get(&key).map(Vec::as_slice));
            let size = plan.size as f32 / 10.0;
            let mut unit = (frame.scale * PLOT).min(14.0);
            // Neighbours share the ground: the smaller one gives way.
            for (q, r) in &placed {
                let d = Vec2::new(p.x - q.x, (p.y - q.y) / art::SLANT).length();
                unit = unit.min((d - r * 0.86) / (size * 0.95));
            }
            let fits = unit >= frame.scale * PLOT * 0.42 && unit > 0.5;
            let mut shown = Shown {
                view: view.clone(),
                body: Rect::from_center_size(p, Vec2::splat(6.0)),
                middle: p,
                alpha: smooth(grown),
                model: false,
                label: Rect::NOTHING,
                vents: vec![],
                river: vec![],
            };
            if !fits {
                out.push(shown);
                continue;
            }
            // Models rise a little as they appear.
            let unit = unit * (0.82 + 0.18 * smooth(grown));
            let radius = size * unit;
            placed.push((p, radius));
            // The quay belongs at the water, not in the middle of the bay.
            let mut middle = p;
            if let Some(bearing) = plan.water {
                let port = harbour.unwrap_or(view);
                let km = if port.profile.sea.is_some() && port.profile.shore <= 2 * NEAR {
                    port.profile.shore as f32
                } else {
                    0.0
                };
                let a = (bearing as f32).to_radians();
                let quay = plan.quay() * unit;
                let back = (km * site.stretch * frame.scale - quay).clamp(-quay, radius * 0.35);
                middle += Vec2::new(a.sin(), -a.cos() * art::SLANT) * back;
            }
            shown.middle = middle;
            shown.body = Rect::from_center_size(
                middle - Vec2::new(0.0, radius * 0.06),
                Vec2::new(radius * 1.9, radius * 1.3),
            );
            // A quick picture first; a fine one once the city is large on screen.
            let res = if unit * ctx.pixels_per_point() > art::COARSE * 1.15 {
                art::FINE
            } else {
                art::COARSE
            };
            let slot = self.slots.get(&key);
            let wrong = slot.is_none_or(|s| s.plan != plan || s.res < res);
            if wrong && frame.rect.expand(40.0).intersects(shown.body) {
                self.order(ctx, key, plan, res);
            }
            if let Some(slot) = self.slots.get_mut(&key) {
                slot.used = self.frame;
                let age = ((now - slot.born) / 0.35) as f32;
                let fresh = if still { 1.0 } else { smooth(age) };
                if fresh < 1.0 {
                    ctx.request_repaint();
                }
                shown.alpha = smooth(grown) * fresh;
                shown.model = shown.alpha > 0.0;
                let place = Rect::from_min_max(
                    middle - Vec2::new(slot.half, slot.up) * unit,
                    middle + Vec2::new(slot.half, slot.down) * unit,
                );
                let need = place.width() * ctx.pixels_per_point() * 0.9;
                let texture = slot
                    .levels
                    .iter()
                    .rev()
                    .find(|t| t.resolution()[0] as f32 >= need)
                    .unwrap_or(&slot.levels[0]);
                let mut mesh = Mesh::with_texture(texture.id());
                mesh.add_rect_with_uv(
                    place,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::from_white_alpha((shown.alpha * 255.0) as u8),
                );
                meshes.push((middle.y, mesh));
                let local = |p: (f32, f32)| middle + Vec2::new(p.0, p.1) * unit;
                if unit > 2.2 && shown.alpha > 0.5 {
                    shown.river = slot.river.iter().map(|p| local(*p)).collect();
                    shown.vents = (slot.vents.iter())
                        .map(|v| Vent {
                            at: local(v.at),
                            unit,
                            size: v.size,
                            steam: v.steam,
                            alpha: shown.alpha,
                        })
                        .collect();
                }
            }
            out.push(shown);
        }
        // What lies further south stands in front.
        meshes.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, mesh) in meshes {
            painter.add(Shape::mesh(mesh));
        }
        out
    }
}
/// Atlas dots these cities replace.
pub fn replaced(shown: &[Shown]) -> BTreeSet<&'static str> {
    let mut out = BTreeSet::new();
    for s in shown.iter().filter(|s| s.model && s.alpha >= 0.5) {
        for site in sites().iter().filter(|x| x.province == s.view.province) {
            if site.kind == s.view.kind() || site.part {
                out.extend(site.atlas);
            }
        }
    }
    out
}
/// Atlas dots whose city now has another name.
pub fn renamed(state: &StrategyState) -> BTreeMap<&'static str, &str> {
    let mut out = BTreeMap::new();
    for (province, row) in &state.cities.changed {
        for (kind, change) in row {
            let profile = sim_core::city_profile(province, *kind);
            if let (Some(name), Some(p)) = (&change.name, profile)
                && let Some(id) = p.source.strip_prefix("ne:")
            {
                out.insert(id, name.as_str());
            }
        }
    }
    out
}
/// Names under the models, largest city first, and small marks where no model fits.
pub fn labels(painter: &egui::Painter, clip: Rect, shown: &mut [Shown], occupied: &mut Vec<Rect>) {
    // Names keep off the houses of every city, not only of their own.
    occupied.extend(
        shown
            .iter()
            .filter(|s| s.model && s.alpha >= 0.5)
            .map(|s| s.body.shrink2(s.body.size() * 0.14)),
    );
    for s in shown.iter_mut() {
        let atlas = s.view.profile.source.starts_with("ne:");
        if s.alpha < 0.5 || (!s.model && atlas) || !clip.contains(s.middle) {
            continue;
        }
        let great = s.view.rank >= CityRank::Metropolis || s.view.capital;
        let color = if s.view.capital {
            theme::BRASS_BRIGHT
        } else {
            theme::PARCHMENT
        }
        .gamma_multiply(s.alpha);
        let size = if great { 13.5 } else { 12.0 };
        let galley = painter.layout_no_wrap(s.view.name.clone(), theme::place(size, great), color);
        let size = galley.size();
        let (body, gap) = (s.body, 1.0);
        let at = [
            Pos2::new(body.center().x - size.x * 0.5, body.bottom() + gap - 3.0),
            Pos2::new(
                body.center().x - size.x * 0.5,
                body.top() - size.y - gap - 4.0,
            ),
            Pos2::new(body.right() + 3.0, body.center().y - size.y * 0.5),
            Pos2::new(body.left() - size.x - 3.0, body.center().y - size.y * 0.5),
        ];
        let room = at
            .map(|p| Rect::from_min_size(p, size))
            .into_iter()
            .find(|r| {
                clip.contains_rect(*r) && !occupied.iter().any(|o| o.intersects(r.shrink(1.0)))
            });
        let dark = theme::INK;
        if !s.model {
            if room.is_none() {
                continue;
            }
            painter.circle_filled(s.middle, 3.0, dark.gamma_multiply(0.8 * s.alpha));
            painter.circle_filled(s.middle, 1.9, color);
        }
        let Some(r) = room else { continue };
        for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (0.8, 1.2)] {
            painter.galley_with_override_text_color(
                r.min + Vec2::new(dx, dy),
                galley.clone(),
                dark.gamma_multiply(0.5 * s.alpha),
            );
        }
        painter.galley(r.min, galley, color);
        occupied.push(r);
        s.label = r;
    }
}
/// The city under the pointer, if any.
pub fn under(shown: &[Shown], p: Pos2) -> Option<&Shown> {
    shown
        .iter()
        .filter(|s| (s.model && s.alpha >= 0.5 || s.label.is_positive()) && s.hit(p))
        .min_by(|a, b| {
            let d = |s: &Shown| s.middle.distance_sq(p);
            d(a).total_cmp(&d(b))
        })
}
/// What a city is and does, for the tooltip on the map.
pub fn explain(ui: &mut Ui, v: &CityView) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(theme::icon_text(grand::cities::icon(v), 15.0, theme::BRASS));
        ui.label(
            RichText::new(&v.name)
                .font(theme::bold(15.0))
                .color(theme::PARCHMENT),
        );
    });
    for (name, text, color) in grand::cities::facts(v) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.label(theme::icon_text(name, 14.0, theme::BRASS));
            ui.label(RichText::new(text).font(theme::body(13.5)).color(color));
        });
    }
    if province_profile(v.province).is_some() {
        ui.label(
            RichText::new("Click to open the province")
                .font(theme::body(12.5))
                .color(theme::MUTED),
        );
    }
}

#[cfg(test)]
#[path = "map_cities_tests.rs"]
mod tests;
