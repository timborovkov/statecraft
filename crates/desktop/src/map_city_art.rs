//! Small models of cities: real walls, roofs, domes and trees seen from the south at a
//! slant, with a fixed sun and cast shadows, painted once each into a picture. No engine
//! types here: a plan goes in, pixels come out.
//!
//! Each part of the world has streets, blocks, roofs and a skyline of its own; the tables
//! are in [`looks`]. Buildings are types of their region, never copies of real landmarks.

#[path = "map_city_looks.rs"]
mod looks;
pub use looks::Style;
use looks::{Fill, Look, Roof, Skyline, Streets, Tree};

/// What decides the picture. Equal plans give equal pictures.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Plan {
    pub seed: u64,
    pub style: Style,
    /// Size of the built-up area in tenths of a house plot; see [`extent`].
    pub size: i32,
    /// The same when the campaign began. Streets, quay and plants are laid out for it.
    pub first: i32,
    /// Share of buildings in ruins, 0 through 10.
    pub ruin: i32,
    pub capital: bool,
    /// Compass bearing of the water's edge, when the city lies on one.
    pub water: Option<i32>,
    /// Course of a river through the town, in tenths of a plot from its middle.
    pub river: Vec<[i32; 2]>,
    /// Cranes and ships, 0 through 4.
    pub docks: i32,
    pub works: Works,
    /// Building sites, 0 through 3.
    pub sites: i32,
}
/// Industry around the city, each 0 through 3.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Works {
    pub halls: i32,
    pub tanks: i32,
    pub mines: i32,
    pub silos: i32,
    pub furnaces: i32,
    pub power: i32,
}
/// A finished picture at three sizes, largest first: width, height and premultiplied RGBA.
pub struct Picture {
    pub levels: Vec<(usize, usize, Vec<u8>)>,
    /// Half width and height above and below the middle of the city, in plots.
    pub half: f32,
    pub up: f32,
    pub down: f32,
    pub vents: Vec<Vent>,
    /// Course of the river through the town, east and south of its middle on screen.
    pub river: Vec<(f32, f32)>,
}
/// Where smoke or steam rises: east and south of the middle as seen on screen, in plots.
#[derive(Clone, Copy, Debug)]
pub struct Vent {
    pub at: (f32, f32),
    pub size: f32,
    pub steam: bool,
}

/// Radius of the built-up area in plots, by people.
pub fn extent(people: i64) -> f32 {
    let thousands = (people as f32 / 1000.0).max(1.0);
    (2.4 + 2.15 * thousands.powf(0.28)).clamp(4.0, 28.0)
}

/// Pixels for each plot: enough while cities are small on screen, and for a close look.
pub const COARSE: f32 = 5.0;
pub const FINE: f32 = 12.0;
const SAMPLES: usize = 2;
/// Room above the ground for the tallest tower, in plots.
const HEADROOM: f32 = 13.5;
/// Slant of the view: sine and cosine of its height above the ground.
pub const SLANT: f32 = 0.64;
const SIN: f32 = SLANT;
const COS: f32 = 0.768;
const SUN: V = V(-0.66, 0.40, 0.74);

#[derive(Clone, Copy, Debug)]
struct V(f32, f32, f32);
impl V {
    fn dot(self, o: V) -> f32 {
        self.0 * o.0 + self.1 * o.1 + self.2 * o.2
    }
    fn minus(self, o: V) -> V {
        V(self.0 - o.0, self.1 - o.1, self.2 - o.2)
    }
    fn cross(self, o: V) -> V {
        V(
            self.1 * o.2 - self.2 * o.1,
            self.2 * o.0 - self.0 * o.2,
            self.0 * o.1 - self.1 * o.0,
        )
    }
    fn unit(self) -> V {
        let n = self.dot(self).sqrt().max(1e-6);
        V(self.0 / n, self.1 / n, self.2 / n)
    }
}
type Rgb = [f32; 3];
#[derive(Clone, Copy, PartialEq)]
enum Skin {
    Plain,
    /// Rows of windows.
    Rooms,
    Glass,
    /// Courses of tiles or metal sheets.
    Tiles,
    /// Lies on the ground and fades out with it.
    Ground,
    Glow,
}
struct Face {
    at: V,
    normal: V,
    color: Rgb,
    skin: Skin,
}
struct Dice(u64);
impl Dice {
    fn new(seed: u64) -> Self {
        Self(seed ^ 0x9e37_79b9_7f4a_7c15)
    }
    /// 0 up to 1.
    fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 40) as f32 / 16_777_216.0
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.roll()
    }
    fn pick<T: Copy>(&mut self, all: &[T]) -> T {
        all[((self.roll() * all.len() as f32) as usize).min(all.len() - 1)]
    }
}
fn cell(seed: u64, i: i32, j: i32) -> Dice {
    Dice::new(
        seed ^ (i as u32 as u64).wrapping_mul(0x1000_0000_01b3)
            ^ (j as u32 as u64).wrapping_mul(0x00c2_b2ae_3d27_d4eb),
    )
}
fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}
fn times(a: Rgb, k: f32) -> Rgb {
    a.map(|v| v * k)
}
const fn hex(v: u32) -> Rgb {
    [
        ((v >> 16) & 255) as f32 / 255.0,
        ((v >> 8) & 255) as f32 / 255.0,
        (v & 255) as f32 / 255.0,
    ]
}

impl Plan {
    /// The opening radius in plots, or less for a town that has lost much of its people.
    fn core(&self) -> f32 {
        (self.first as f32).min(self.size as f32 * 1.2) / 10.0
    }
    /// How far the quay is from the middle, in plots. The town grows inland from it.
    pub fn quay(&self) -> f32 {
        self.core() * 0.56
    }
}

/// Triangles waiting to be painted.
#[derive(Default)]
struct Scene {
    points: Vec<[V; 3]>,
    faces: Vec<Face>,
    owner: Vec<u32>,
}
impl Scene {
    fn polygon(&mut self, points: &[V], color: Rgb, skin: Skin) {
        let normal = points[1]
            .minus(points[0])
            .cross(points[2].minus(points[0]))
            .unit();
        let id = self.faces.len() as u32;
        self.faces.push(Face {
            at: points[0],
            normal,
            color,
            skin,
        });
        for i in 1..points.len() - 1 {
            self.points.push([points[0], points[i], points[i + 1]]);
            self.owner.push(id);
        }
    }
    /// A surface seen from above, whichever way its points run.
    fn cover(&mut self, points: &[V], color: Rgb, skin: Skin) {
        let across = points[1].minus(points[0]).cross(points[2].minus(points[0]));
        if across.2 < 0.0 {
            let back: Vec<V> = points.iter().rev().copied().collect();
            self.polygon(&back, color, skin);
        } else {
            self.polygon(points, color, skin);
        }
    }
    /// Paving, grass or water on the ground.
    fn pad(&mut self, foot: &[P], z: f32, color: Rgb) {
        let p: Vec<V> = foot.iter().map(|p| V(p.0, p.1, z)).collect();
        self.cover(&p, color, Skin::Ground);
    }
    /// A house on four corners: `a` and `b` on the street, `c` and `d` behind them.
    fn house(&mut self, [a, b, c, d]: [P; 4], h: f32, form: Roof, wall: Rgb, roof: Rgb) {
        let foot = facing([a, b, c, d]);
        self.walls(&foot, 0.0, h, wall, Skin::Rooms);
        let up = |p: P, z: f32| V(p.0, p.1, z);
        let deep = (a.0 - d.0).hypot(a.1 - d.1);
        match form {
            Roof::Flat => {
                // A parapet round a sunken roof.
                self.lid(&foot, h, times(wall, 1.05));
                let inner = shrink(&foot, 0.86);
                self.lid(&inner, h + 0.012, roof);
            }
            Roof::Mansard => {
                let top = shrink(&foot, 0.74);
                let z = h + 0.36;
                for i in 0..4 {
                    let k = (i + 1) % 4;
                    let side = [up(foot[i], h), up(foot[k], h), up(top[k], z), up(top[i], z)];
                    self.cover(&side, roof, Skin::Tiles);
                }
                self.lid(&top, z, mix(roof, hex(0xa9b0b5), 0.45));
            }
            Roof::Steep | Roof::Tiled | Roof::Sheet => {
                let pitch = match form {
                    Roof::Steep => 0.62,
                    Roof::Tiled => 0.33,
                    _ => 0.24,
                };
                let z = h + deep * pitch;
                let (u, v) = (up(half(a, d), z), up(half(b, c), z));
                self.cover(&[up(a, h), up(b, h), v, u], roof, Skin::Tiles);
                self.cover(&[up(d, h), up(c, h), v, u], roof, Skin::Tiles);
                self.gables([up(a, h), up(d, h), u], [up(b, h), up(c, h), v], wall);
            }
        }
    }
    /// The two triangles that close a roof, facing away from each other.
    fn gables(&mut self, one: [V; 3], two: [V; 3], wall: Rgb) {
        for (t, away) in [(one, two[0].minus(one[0])), (two, one[0].minus(two[0]))] {
            let n = t[1].minus(t[0]).cross(t[2].minus(t[0]));
            let t = if n.dot(away) > 0.0 {
                [t[1], t[0], t[2]]
            } else {
                t
            };
            self.polygon(&t, wall, Skin::Plain);
        }
    }
    /// Walls over any footprint, drawn so that normals point outwards.
    fn walls(&mut self, foot: &[(f32, f32)], z0: f32, z1: f32, color: Rgb, skin: Skin) {
        for i in 0..foot.len() {
            let (a, b) = (foot[i], foot[(i + 1) % foot.len()]);
            self.polygon(
                &[
                    V(a.0, a.1, z0),
                    V(a.0, a.1, z1),
                    V(b.0, b.1, z1),
                    V(b.0, b.1, z0),
                ],
                color,
                skin,
            );
        }
    }
    fn lid(&mut self, foot: &[(f32, f32)], z: f32, color: Rgb) {
        let p: Vec<V> = foot.iter().rev().map(|p| V(p.0, p.1, z)).collect();
        self.polygon(&p, color, Skin::Plain);
    }
    #[allow(clippy::too_many_arguments)]
    fn block(&mut self, b: Spot, z0: f32, h: f32, wall: Rgb, roof: Rgb, skin: Skin) {
        let foot = b.corners();
        self.walls(&foot, z0, z0 + h, wall, skin);
        self.lid(&foot, z0 + h, roof);
    }
    /// A house under a ridge along its longer side.
    fn gable(&mut self, b: Spot, h: f32, rise: f32, wall: Rgb, roof: Rgb) {
        let b = if b.w >= b.d { b } else { b.turned() };
        let foot = b.corners();
        self.walls(&foot, 0.0, h, wall, Skin::Rooms);
        let [p, q, r, s] = foot.map(|p| V(p.0, p.1, h));
        let mid = |a: V, b: V| V((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0, h + rise);
        // Corners run round the footprint; the ridge joins the two short sides.
        let (u, v) = (mid(q, r), mid(s, p));
        self.polygon(&[p, v, u, q], roof, Skin::Tiles);
        self.polygon(&[r, u, v, s], roof, Skin::Tiles);
        self.polygon(&[q, u, r], wall, Skin::Plain);
        self.polygon(&[s, v, p], wall, Skin::Plain);
    }
    /// A pyramid, spire or tent roof.
    fn peak(&mut self, b: Spot, z: f32, rise: f32, color: Rgb) {
        let foot = b.corners();
        let top = V(b.x, b.y, z + rise);
        for i in 0..4 {
            let (a, c) = (foot[i], foot[(i + 1) % 4]);
            self.polygon(&[V(a.0, a.1, z), top, V(c.0, c.1, z)], color, Skin::Plain);
        }
    }
    /// A round body with the given radius at each height.
    fn round(&mut self, x: f32, y: f32, rings: &[(f32, f32)], color: Rgb) {
        self.turned::<16>(x, y, rings, color);
    }
    fn turned<const N: usize>(&mut self, x: f32, y: f32, rings: &[(f32, f32)], color: Rgb) {
        let at = |k: usize, r: f32| {
            let a = -(k as f32) / N as f32 * std::f32::consts::TAU;
            (x + a.cos() * r, y + a.sin() * r)
        };
        for w in rings.windows(2) {
            let ((r0, z0), (r1, z1)) = (w[0], w[1]);
            for k in 0..N {
                let (a, b) = (at(k, r0), at(k + 1, r0));
                let (c, d) = (at(k + 1, r1), at(k, r1));
                self.polygon(
                    &[
                        V(a.0, a.1, z0),
                        V(d.0, d.1, z1),
                        V(c.0, c.1, z1),
                        V(b.0, b.1, z0),
                    ],
                    color,
                    Skin::Plain,
                );
            }
        }
        if let Some((r, z)) = rings.last().filter(|(r, _)| *r > 0.05) {
            let foot: Vec<_> = (0..N).map(|k| at(k, *r)).collect();
            self.lid(&foot, *z, times(color, 0.95));
        }
    }
    fn dome(&mut self, x: f32, y: f32, z: f32, r: f32, tall: f32, color: Rgb) {
        let rings: Vec<_> = (0..=5)
            .map(|i| {
                let a = i as f32 / 5.0 * std::f32::consts::FRAC_PI_2;
                (r * a.cos(), z + r * tall * a.sin())
            })
            .collect();
        self.round(x, y, &rings, color);
    }
    /// A thin beam between two points, thick enough to be seen from every side.
    fn beam(&mut self, a: V, b: V, t: f32, color: Rgb) {
        for (dx, dz) in [(t, 0.0), (0.0, t)] {
            let o = V(dx, 0.0, dz);
            let p = [
                a,
                b,
                V(b.0 + o.0, b.1 + o.1, b.2 + o.2),
                V(a.0 + o.0, a.1 + o.1, a.2 + o.2),
            ];
            let n = p[1].minus(p[0]).cross(p[2].minus(p[0]));
            // Thin things are lit on the side that is seen.
            let p = if n.1 * COS + n.2 * SIN < 0.0 {
                [p[3], p[2], p[1], p[0]]
            } else {
                p
            };
            self.polygon(&p, color, Skin::Plain);
        }
    }
}
type P = (f32, f32);
fn half(a: P, b: P) -> P {
    ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
}
fn along(a: P, b: P, t: f32) -> P {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}
fn middle(p: &[P]) -> P {
    let n = p.len().max(1) as f32;
    let sum = p.iter().fold((0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.1));
    (sum.0 / n, sum.1 / n)
}
fn shrink<const N: usize>(p: &[P; N], k: f32) -> [P; N] {
    let m = middle(p);
    p.map(|q| along(m, q, k))
}
/// Twice the area; negative for footprints whose walls face outwards.
fn area(p: &[P]) -> f32 {
    (0..p.len())
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum()
}
fn facing(p: [P; 4]) -> [P; 4] {
    if area(&p) > 0.0 {
        [p[3], p[2], p[1], p[0]]
    } else {
        p
    }
}
/// The part of a convex piece of land on the side of `at` that `n` points to.
fn clip(p: &[P], at: P, n: P) -> Vec<P> {
    let side = |q: P| (q.0 - at.0) * n.0 + (q.1 - at.1) * n.1;
    let mut out = vec![];
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        let (s, t) = (side(a), side(b));
        if s >= 0.0 {
            out.push(a);
        }
        if (s >= 0.0) != (t >= 0.0) {
            out.push(along(a, b, s / (s - t)));
        }
    }
    out
}
/// Moves every side of a convex piece of land inwards. Empty when nothing is left.
fn inset(p: &[P], by: f32) -> Vec<P> {
    let mut out = p.to_vec();
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        let l = (b.0 - a.0).hypot(b.1 - a.1);
        if l < 1e-3 {
            continue;
        }
        // Footprints run so that this points inside.
        let n = ((b.1 - a.1) / l, -(b.0 - a.0) / l);
        out = clip(&out, (a.0 + n.0 * by, a.1 + n.1 * by), n);
        if out.len() < 3 {
            return vec![];
        }
    }
    out
}
fn inside(p: &[P], q: P) -> bool {
    (0..p.len()).all(|i| {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        (b.0 - a.0) * (q.1 - a.1) - (b.1 - a.1) * (q.0 - a.0) < 0.02
    })
}
/// Distance to a line of points, the nearest point and the direction there.
fn nearest(line: &[P], q: P) -> Option<(f32, P, P)> {
    line.windows(2)
        .map(|w| {
            let d = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            let l = (d.0 * d.0 + d.1 * d.1).max(1e-6);
            let t = (((q.0 - w[0].0) * d.0 + (q.1 - w[0].1) * d.1) / l).clamp(0.0, 1.0);
            let at = along(w[0], w[1], t);
            let l = l.sqrt();
            ((q.0 - at.0).hypot(q.1 - at.1), at, (d.0 / l, d.1 / l))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
}
/// A river without the corners of its survey points.
fn smooth(course: &[[i32; 2]]) -> Vec<P> {
    let mut line: Vec<P> = (course.iter())
        .map(|p| (p[0] as f32 / 10.0, p[1] as f32 / 10.0))
        .collect();
    for _ in 0..3 {
        let mut next: Vec<P> = line.first().copied().into_iter().collect();
        for w in line.windows(2) {
            next.extend([along(w[0], w[1], 0.25), along(w[0], w[1], 0.75)]);
        }
        next.extend(line.last());
        line = next;
    }
    line
}
/// Smooth wandering between -1 and 1.
fn drift(x: f32, y: f32, seed: f32) -> f32 {
    ((x * 0.31 + seed).sin() + (y * 0.37 - seed * 1.7).sin() + ((x + y) * 0.19 + seed * 2.3).sin())
        / 3.0
}
/// A rectangle on the ground.
#[derive(Clone, Copy)]
struct Spot {
    x: f32,
    y: f32,
    w: f32,
    d: f32,
    /// Direction of its width.
    dir: (f32, f32),
}
impl Spot {
    fn corners(self) -> [(f32, f32); 4] {
        let (c, s) = self.dir;
        let (w, d) = (self.w / 2.0, self.d / 2.0);
        [(-w, -d), (-w, d), (w, d), (w, -d)]
            .map(|(u, v)| (self.x + u * c - v * s, self.y + u * s + v * c))
    }
    fn turned(self) -> Self {
        Self {
            w: self.d,
            d: self.w,
            dir: (-self.dir.1, self.dir.0),
            ..self
        }
    }
    /// A smaller rectangle inside: middle and size as shares of this one.
    fn part(self, u: f32, v: f32, w: f32, d: f32) -> Self {
        let (c, s) = self.dir;
        let (u, v) = (u * self.w, v * self.d);
        Self {
            x: self.x + u * c - v * s,
            y: self.y + u * s + v * c,
            w: self.w * w,
            d: self.d * d,
            dir: self.dir,
        }
    }
}

/// Half the width of a river.
const RIVER: f32 = 0.62;
struct Town<'a> {
    plan: &'a Plan,
    look: &'static Look,
    size: f32,
    /// Radius the plan of the town is laid out for; see [`Plan::core`].
    core: f32,
    dir: (f32, f32),
    /// Unit vector towards the water and how far the quay is.
    water: Option<((f32, f32), f32)>,
    river: Vec<P>,
    /// Direction of the industrial quarter.
    yard: (f32, f32),
    scene: Scene,
    /// Land taken by large plants: middle and radius.
    taken: Vec<(f32, f32, f32)>,
    /// Squares kept open for the seat of government and the sight of the town.
    squares: Vec<(f32, f32, f32)>,
    /// Quarters of tall buildings: middle, reach and height.
    clusters: Vec<(f32, f32, f32, f32)>,
    vents: Vec<Vent>,
}
const CONCRETE: Rgb = hex(0xa9a69e);
const STEEL: Rgb = hex(0x8d979f);
const CHAR: Rgb = hex(0x3a3532);

impl<'a> Town<'a> {
    fn new(plan: &'a Plan) -> Self {
        let mut dice = Dice::new(plan.seed);
        let angle = dice.range(0.22, 0.6) * if dice.roll() < 0.5 { -1.0 } else { 1.0 };
        let bearing = |deg: f32| {
            let a = deg.to_radians();
            (a.sin(), -a.cos())
        };
        let water = plan.water.map(|b| {
            // Never square to the view: walls seen head-on look flat.
            let off = (b + 45).rem_euclid(90) - 45;
            let turn = if off.abs() < 14 {
                14 * if off < 0 { -1 } else { 1 } - off
            } else {
                0
            };
            (bearing((b + turn) as f32), plan.quay())
        });
        // Streets of a port run along the quay.
        let dir = match water {
            Some(((u, v), _)) => {
                let quarter = std::f32::consts::FRAC_PI_2;
                let a = (v.atan2(u) + quarter / 2.0).rem_euclid(quarter) - quarter / 2.0;
                (a.cos(), a.sin())
            }
            None => (angle.cos(), angle.sin()),
        };
        let away = dice.range(-0.6, 0.6);
        let yard = match water {
            Some(((u, v), _)) => {
                let a = (-v).atan2(-u) + away;
                (a.cos(), a.sin())
            }
            None => {
                let a = dice.range(0.0, std::f32::consts::TAU);
                (a.cos(), a.sin())
            }
        };
        Self {
            plan,
            size: plan.size as f32 / 10.0,
            core: plan.core(),
            look: plan.style.look(),
            dir,
            water,
            river: smooth(&plan.river),
            yard,
            scene: Scene::default(),
            taken: vec![],
            squares: vec![],
            clusters: vec![],
            vents: vec![],
        }
    }
    fn dry(&self, x: f32, y: f32, margin: f32) -> bool {
        self.water
            .is_none_or(|((u, v), q)| x * u + y * v < q - margin)
    }
    fn free(&self, x: f32, y: f32, r: f32) -> bool {
        self.dry(x, y, r + 0.3)
            && nearest(&self.river, (x, y)).is_none_or(|n| n.0 > r + RIVER)
            && self
                .taken
                .iter()
                .all(|(a, b, s)| (a - x).hypot(b - y) > r + s)
    }
    fn edge(&self, x: f32, y: f32) -> f32 {
        let a = y.atan2(x);
        let s = (self.plan.seed % 628) as f32 / 100.0;
        let wave = 0.10 * (3.0 * a + s).sin() + 0.07 * (5.0 * a - 2.0 * s).sin();
        self.size * (0.93 + wave)
    }
    fn wall(&self, dice: &mut Dice) -> Rgb {
        times(hex(dice.pick(self.look.walls)), dice.range(0.94, 1.05))
    }
    fn tiles(&self, dice: &mut Dice) -> Rgb {
        times(hex(dice.pick(self.look.roofs)), dice.range(0.92, 1.07))
    }
    fn glass(&self, dice: &mut Dice) -> Rgb {
        times(
            hex(dice.pick(&[0x6f8ea3, 0x7f9aa9, 0x5f7f98, 0x8ea3ab, 0x6a8590, 0x9c9a90])),
            dice.range(0.85, 1.1),
        )
    }
    /// An office or block of flats in one of a few shapes.
    fn tower(&mut self, b: Spot, h: f32, dice: &mut Dice, modern: bool) {
        let (wall, skin) = if modern {
            (self.glass(dice), Skin::Glass)
        } else {
            (mix(self.wall(dice), CONCRETE, 0.25), Skin::Rooms)
        };
        let roof = mix(wall, hex(0x8a8884), 0.6);
        let shape = dice.roll();
        let s = &mut self.scene;
        if h > 4.5 && shape < 0.45 {
            // Stepping back towards the top.
            let (low, mid) = (h * dice.range(0.45, 0.6), h * dice.range(0.76, 0.86));
            s.block(b, 0.0, low, wall, roof, skin);
            s.block(
                b.part(0.0, 0.0, 0.76, 0.76),
                low,
                mid - low,
                wall,
                roof,
                skin,
            );
            s.block(b.part(0.0, 0.0, 0.5, 0.5), mid, h - mid, wall, roof, skin);
            if h > 8.0 {
                s.peak(b.part(0.0, 0.0, 0.12, 0.12), h, h * 0.2, STEEL);
            }
        } else if h > 5.0 && modern && shape < 0.6 {
            // A round tower.
            let r = b.w.min(b.d) * 0.5;
            let first = s.faces.len();
            s.round(b.x, b.y, &[(r, 0.0), (r, h * 0.94), (r * 0.8, h)], wall);
            for f in &mut s.faces[first..] {
                if f.normal.2.abs() < 0.2 {
                    f.skin = Skin::Glass;
                }
            }
        } else {
            s.block(b, 0.0, h, wall, roof, skin);
            // Lift housing on the roof.
            let up = b.part(0.12, -0.1, 0.4, 0.4);
            s.block(
                up,
                h,
                0.24,
                times(roof, 0.92),
                times(roof, 1.06),
                Skin::Plain,
            );
        }
    }
    /// What is left of a building.
    fn rubble(&mut self, b: Spot, h: f32, dice: &mut Dice) {
        let wall = mix(CHAR, self.wall(dice), 0.25);
        for (u, v) in [(-0.25, -0.25), (0.25, -0.2), (-0.2, 0.25), (0.28, 0.24)] {
            if dice.roll() < 0.75 {
                let part = b.part(u, v, 0.42, 0.42);
                let left = (h * dice.range(0.05, 0.55)).clamp(0.12, 3.0);
                self.scene.block(part, 0.0, left, wall, CHAR, Skin::Plain);
            }
        }
    }
    fn tree(&mut self, at: P, dice: &mut Dice) {
        let green = times(hex(self.look.green), dice.range(1.0, 1.4));
        let (x, y) = at;
        let k = dice.range(0.8, 1.15);
        let s = &mut self.scene;
        match self.look.tree {
            Tree::Fir if dice.roll() < 0.6 => {
                let ring = [(0.21 * k, 0.08), (0.12 * k, 0.45 * k), (0.0, 0.92 * k)];
                s.turned::<7>(x, y, &ring, times(green, 0.88));
            }
            Tree::Cypress if dice.roll() < 0.5 => {
                let ring = [(0.09, 0.05), (0.13 * k, 0.3), (0.0, 0.95 * k)];
                s.turned::<6>(x, y, &ring, times(green, 0.85));
            }
            Tree::Palm if dice.roll() < 0.6 => {
                let h = 0.62 * k;
                s.turned::<4>(x, y, &[(0.035, 0.0), (0.03, h)], hex(0x8a7352));
                s.turned::<6>(
                    x,
                    y,
                    &[(0.25 * k, h - 0.08), (0.12, h + 0.06), (0.0, h + 0.1)],
                    green,
                );
            }
            _ => {
                let r = 0.24 * k;
                let ring = [(r * 0.6, 0.1), (r, 0.3), (r * 0.72, 0.5), (0.0, 0.62)];
                s.turned::<7>(x, y, &ring, green);
            }
        }
    }
    /// Trees strewn over a piece of land.
    fn grove(&mut self, land: &[P], n: usize, dice: &mut Dice) {
        let b = frame(land);
        for _ in 0..n {
            let p = b.part(dice.range(-0.47, 0.47), dice.range(-0.47, 0.47), 1.0, 1.0);
            if inside(land, (p.x, p.y)) {
                self.tree((p.x, p.y), dice);
            }
        }
    }
    /// Joined houses along every side of a block.
    fn ring(&mut self, land: &[P], deep: f32, width: f32, h: f32, dice: &mut Dice) {
        let yard = inset(land, deep);
        if yard.len() != land.len() || area(&yard).abs() < 0.3 {
            // Too narrow for a yard: one row across the block.
            let b = frame(land);
            let n = (b.w / width).round().max(1.0);
            for i in 0..n as usize {
                let u = (i as f32 + 0.5) / n - 0.5;
                let foot = b.part(u, 0.0, 0.98 / n, 0.92).corners();
                if foot.iter().all(|p| inside(land, *p)) {
                    let h = h * dice.range(0.88, 1.1);
                    let (wall, roof) = (self.wall(dice), self.tiles(dice));
                    let [a, b, c, d] = foot;
                    self.scene
                        .house([a, d, c, b], h, self.look.roof, wall, roof);
                }
            }
            return;
        }
        let tone = self.tiles(dice);
        for i in 0..land.len() {
            let k = (i + 1) % land.len();
            let (a, b, c, d) = (land[i], land[k], yard[k], yard[i]);
            let n = ((b.0 - a.0).hypot(b.1 - a.1) / width).round().max(1.0);
            for j in 0..n as usize {
                let (s, t) = (j as f32 / n, (j + 1) as f32 / n);
                let foot = [
                    along(a, b, s),
                    along(a, b, t),
                    along(d, c, t),
                    along(d, c, s),
                ];
                let h = h * dice.range(0.88, 1.12);
                // Neighbours under one eave often share their tiles.
                let own = self.tiles(dice);
                let roof = if dice.roll() < 0.6 { tone } else { own };
                let wall = self.wall(dice);
                self.scene.house(foot, h, self.look.roof, wall, roof);
            }
        }
    }
    /// A church, mosque, temple or hall in an ordinary quarter.
    fn chapel(&mut self, b: Spot, dice: &mut Dice) {
        use Style::*;
        let s = &mut self.scene;
        let pale = hex(0xece4d3);
        match self.plan.style {
            MiddleEast | SouthAsia | CentralAsia => {
                s.block(
                    b.part(0.0, 0.0, 0.6, 0.6),
                    0.0,
                    0.8,
                    pale,
                    pale,
                    Skin::Rooms,
                );
                let blue = dice.pick(&[hex(0x4f9a9c), hex(0xd9cfae), hex(0x5b8f7c)]);
                s.dome(b.x, b.y, 0.8, 0.48, 1.1, blue);
                let p = b.part(0.38, 0.38, 1.0, 1.0);
                s.turned::<8>(
                    p.x,
                    p.y,
                    &[(0.1, 0.0), (0.08, 2.0), (0.13, 2.05), (0.0, 2.6)],
                    pale,
                );
            }
            China | Japan | SoutheastAsia => {
                for (k, z) in [(0.8, 0.0), (0.5, 0.6)] {
                    let hall = b.part(0.0, 0.0, k * 0.8, k * 0.6);
                    s.block(hall, z, 0.45, hex(0x9c3f30), pale, Skin::Plain);
                    s.peak(
                        b.part(0.0, 0.0, k * 1.1, k * 0.9),
                        z + 0.42,
                        0.42,
                        hex(0x4f5a5c),
                    );
                }
            }
            Russia => {
                s.block(
                    b.part(0.0, 0.0, 0.5, 0.5),
                    0.0,
                    1.0,
                    pale,
                    pale,
                    Skin::Plain,
                );
                onion(s, b.x, b.y, 0.32, 1.0, 1.5, hex(0xd2a83f));
            }
            _ => {
                let roof = self.look.roofs[0];
                s.gable(b.part(0.12, 0.0, 0.66, 0.3), 0.95, 0.5, pale, hex(roof));
                let t = b.part(-0.3, 0.0, 0.2, 0.2);
                s.block(t, 0.0, 1.8, pale, pale, Skin::Plain);
                s.peak(t, 1.8, 1.1, hex(0x5d7a72));
            }
        }
    }
    /// One piece of land between streets. `mid` is 1 in the centre and 0 at the edge.
    fn quarter(&mut self, land: &[P], mid: f32, dice: &mut Dice) {
        let look = self.look;
        let b = frame(land);
        let broad = b.w.min(b.d);
        let grand = ((self.size - 5.0) / 14.0).clamp(0.0, 1.25);
        // Rolled at once, so that a block keeps its houses until something replaces them.
        let [ruin, park, tall, church, inner] = [(); 5].map(|()| dice.roll());
        if ruin < self.plan.ruin as f32 / 10.0 {
            self.scene.pad(land, 0.01, hex(0x6b635a));
            for _ in 0..5 {
                let (u, v) = (dice.range(-0.32, 0.32), dice.range(-0.32, 0.32));
                let part = b.part(u, v, 0.3, 0.3);
                if inside(land, (part.x, part.y)) {
                    self.rubble(part, 0.9 + 3.0 * mid * grand, dice);
                }
            }
            return;
        }
        let grass = mix(hex(look.land), hex(look.green), 0.45);
        let paving = hex(look.paving);
        if park < look.park {
            self.scene.pad(land, 0.01, times(grass, 1.08));
            let n = (area(land).abs() * 0.5 * 1.5) as usize;
            self.grove(land, n, dice);
            return;
        }
        let m = middle(land);
        // The tallest quarter this block belongs to.
        let lift = self.clusters.iter().fold(0.0_f32, |top, (x, y, r, h)| {
            let d = (m.0 - x).hypot(m.1 - y) / r;
            top.max(h * (1.0 - d).max(0.0).powf(0.8))
        });
        if lift > 1.9 && broad > 1.0 && tall < 0.86 {
            self.scene.pad(land, 0.01, times(paving, 1.05));
            let glass = |d: &mut Dice| d.roll() < look.glass;
            let h = lift * dice.range(0.55, 1.12);
            let n = if b.w > 1.7 * broad || broad > 2.3 {
                2
            } else {
                1
            };
            for i in 0..n {
                let u = if n == 1 { 0.0 } else { i as f32 * 0.5 - 0.25 };
                let w = (0.74 / n as f32).min(1.5 / b.w);
                let part = b.part(u, 0.0, w, (1.5 / b.d).min(0.78));
                let h = if i == 0 {
                    h
                } else {
                    h * dice.range(0.35, 0.85)
                };
                let glass = glass(dice);
                self.scene.block(
                    b.part(u, 0.0, 0.92 / n as f32, 0.9),
                    0.0,
                    0.5,
                    times(paving, 1.15),
                    times(paving, 1.1),
                    Skin::Rooms,
                );
                self.tower(part, h.max(1.6), dice, glass);
            }
            return;
        }
        if church < 0.035 && broad > 1.6 {
            self.scene.pad(land, 0.01, times(paving, 1.08));
            self.chapel(
                b.part(0.0, 0.0, 2.2 / b.w.max(2.2), 2.2 / b.d.max(2.2)),
                dice,
            );
            self.grove(land, 3, dice);
            return;
        }
        let near = inner < (mid * 1.7 - 0.15).clamp(0.0, 1.0);
        let fill = dice.pick(if near { look.inner } else { look.outer });
        let (low, high) = look.height;
        let h = (low + (high - low) * mid.powf(0.7)) * (0.82 + 0.25 * grand);
        let garden = matches!(fill, Fill::Terrace | Fill::Villas | Fill::Slabs);
        let ground = if garden {
            mix(paving, grass, 0.35 + look.leaf * 0.5)
        } else {
            paving
        };
        self.scene.pad(land, 0.01, ground);
        let leaves = |n: f32, d: &mut Dice| (n * look.leaf * d.range(0.6, 1.3)).round() as usize;
        match fill {
            Fill::Closed => {
                let deep = (broad * 0.29).clamp(0.45, 0.8);
                self.ring(land, deep, 0.95, h, dice);
                let yard = inset(land, deep + 0.2);
                if yard.len() > 2 {
                    let n = leaves(2.0, dice);
                    self.grove(&yard, n, dice);
                }
            }
            Fill::Terrace => {
                self.ring(land, (broad * 0.24).clamp(0.4, 0.55), 0.55, h, dice);
                let yard = inset(land, 0.75);
                if yard.len() > 2 {
                    let n = leaves(3.0, dice);
                    self.grove(&yard, n, dice);
                }
            }
            Fill::Slabs => {
                let n = (b.d / 1.05).floor().clamp(1.0, 4.0);
                let (wall, roof) = (mix(self.wall(dice), CONCRETE, 0.35), hex(0x85847f));
                let h = 1.35 * dice.range(0.75, 1.35) * (0.8 + 0.4 * grand);
                let across = dice.roll() < 0.3;
                for i in 0..n as usize {
                    let v = (i as f32 + 0.5) / n - 0.5;
                    let row = if across {
                        b.part(v, 0.0, 0.34 / n, 0.86)
                    } else {
                        b.part(0.0, v, 0.88, 0.4 / n)
                    };
                    self.row(land, row, h * dice.range(0.92, 1.08), wall, roof);
                }
                let trees = leaves(5.0, dice);
                self.lawn(land, trees, dice);
            }
            Fill::Points => {
                let (nx, ny) = ((b.w / 1.5).round().max(1.0), (b.d / 1.4).round().max(1.0));
                for i in 0..(nx * ny) as usize {
                    let u = ((i % nx as usize) as f32 + 0.5) / nx - 0.5;
                    let v = ((i / nx as usize) as f32 + 0.5) / ny - 0.5;
                    let part = b.part(
                        u,
                        v,
                        dice.range(0.62, 0.88) / nx,
                        dice.range(0.62, 0.88) / ny,
                    );
                    if !part.corners().iter().all(|p| inside(land, *p)) {
                        continue;
                    }
                    let h = h * dice.range(0.8, 1.7) * (1.0 + 0.45 * grand);
                    self.tower(part, h, dice, false);
                }
            }
            Fill::Packed | Fill::Villas => {
                let tight = fill == Fill::Packed;
                let step = if tight { 0.68 } else { 1.02 };
                let (nx, ny) = ((b.w / step).round().max(1.0), (b.d / step).round().max(1.0));
                let empty = if tight {
                    0.05 + 0.18 * (1.0 - mid)
                } else {
                    0.12 + 0.2 * (1.0 - mid)
                };
                for i in 0..(nx * ny) as usize {
                    let u = ((i % nx as usize) as f32 + 0.5 + dice.range(-0.06, 0.06)) / nx - 0.5;
                    let v = ((i / nx as usize) as f32 + 0.5 + dice.range(-0.06, 0.06)) / ny - 0.5;
                    let (w, d) = if tight {
                        (dice.range(0.78, 0.97), dice.range(0.78, 0.97))
                    } else {
                        (dice.range(0.5, 0.68), dice.range(0.42, 0.56))
                    };
                    let mut part = b.part(u, v, w / nx, d / ny);
                    if !inside(land, (part.x, part.y)) {
                        continue;
                    }
                    if dice.roll() < empty {
                        if dice.roll() < look.leaf {
                            self.tree((part.x, part.y), dice);
                        }
                        continue;
                    }
                    if dice.roll() < 0.4 {
                        part = part.turned();
                    }
                    let [p, q, r, s] = part.corners();
                    let foot = if part.w >= part.d {
                        [p, s, r, q]
                    } else {
                        [p, q, r, s]
                    };
                    if !foot.iter().all(|p| inside(land, *p)) {
                        continue;
                    }
                    let (wall, roof) = (self.wall(dice), self.tiles(dice));
                    let h = h * dice.range(0.75, 1.25);
                    self.scene.house(foot, h, look.roof, wall, roof);
                    if look.roof == Roof::Flat && dice.roll() < 0.35 {
                        // A stair hut or a water tank on the roof.
                        let up = part.part(0.2, -0.2, 0.3, 0.3);
                        self.scene
                            .block(up, h, 0.17, times(wall, 0.96), roof, Skin::Plain);
                    }
                }
                if !tight {
                    let trees = leaves(4.0, dice);
                    self.lawn(land, trees, dice);
                }
            }
        }
    }
    /// A block of flats, cut short where the land ends.
    fn row(&mut self, land: &[P], b: Spot, h: f32, wall: Rgb, roof: Rgb) {
        for k in [1.0, 0.75, 0.5] {
            for shift in [0.0, -0.12, 0.12] {
                let part = b.part(
                    if b.w > b.d { shift } else { 0.0 },
                    if b.w > b.d { 0.0 } else { shift },
                    if b.w > b.d { k } else { 1.0 },
                    if b.w > b.d { 1.0 } else { k },
                );
                if part.corners().iter().all(|p| inside(land, *p)) {
                    self.scene.block(part, 0.0, h, wall, roof, Skin::Rooms);
                    return;
                }
            }
        }
    }
    /// Trees along the edge of a block.
    fn lawn(&mut self, land: &[P], n: usize, dice: &mut Dice) {
        for _ in 0..n {
            let i = (dice.roll() * land.len() as f32) as usize % land.len();
            let p = along(land[i], land[(i + 1) % land.len()], dice.roll());
            let p = along(p, middle(land), 0.07);
            self.tree(p, dice);
        }
    }
    /// The building a town is known by: a type of its region.
    fn sight(&mut self, b: Spot, dice: &mut Dice) {
        use Style::*;
        let stone = hex(0xe2d8c3);
        let s = &mut self.scene;
        match self.plan.style {
            // One tall slender spire over a dark roof.
            Nordic => {
                let brick = hex(0xa85d49);
                s.gable(
                    b.part(0.14, 0.0, 0.72, 0.32),
                    1.5,
                    0.95,
                    brick,
                    hex(0x3f5a55),
                );
                let t = b.part(-0.32, 0.0, 0.22, 0.22);
                s.block(t, 0.0, 2.5, brick, brick, Skin::Plain);
                s.peak(t, 2.5, 2.9, hex(0x5f9488));
            }
            // A long minster with a square tower at the crossing.
            BritishIsles => {
                s.gable(
                    b.part(0.0, 0.0, 0.96, 0.24),
                    1.4,
                    0.55,
                    stone,
                    hex(0x6a6e72),
                );
                s.gable(
                    b.part(0.1, 0.0, 0.24, 0.66),
                    1.4,
                    0.55,
                    stone,
                    hex(0x6a6e72),
                );
                let t = b.part(0.1, 0.0, 0.24, 0.24);
                s.block(t, 0.0, 3.2, stone, stone, Skin::Rooms);
                for (u, v) in [(-0.42, -0.42), (0.42, -0.42), (-0.42, 0.42), (0.42, 0.42)] {
                    s.peak(t.part(u, v, 0.2, 0.2), 3.2, 0.6, stone);
                }
                for v in [-0.14, 0.14] {
                    s.block(
                        b.part(-0.45, v, 0.11, 0.11),
                        0.0,
                        2.3,
                        stone,
                        stone,
                        Skin::Plain,
                    );
                }
            }
            // A cathedral with two towers in front.
            WestEurope | EastEurope => {
                let east = self.plan.style == EastEurope;
                let roof = hex(if east { 0xa5533e } else { 0x66717a });
                s.gable(b.part(0.12, 0.0, 0.78, 0.34), 1.7, 0.85, stone, roof);
                s.gable(b.part(0.2, 0.0, 0.22, 0.62), 1.6, 0.7, stone, roof);
                for v in [-0.13, 0.13] {
                    let t = b.part(-0.34, v, 0.19, 0.19);
                    s.block(t, 0.0, 3.0, stone, stone, Skin::Rooms);
                    if east {
                        onion(s, t.x, t.y, 0.3, 3.0, 3.1, hex(0x5f9488));
                    } else {
                        s.peak(t, 3.0, 1.7, hex(0x5a666f));
                    }
                }
            }
            // A domed basilica and a free-standing bell tower.
            Mediterranean => {
                let warm = hex(0xeedcb9);
                s.gable(b.part(0.08, 0.0, 0.72, 0.34), 1.4, 0.4, warm, hex(0xc06a4a));
                let p = b.part(0.2, 0.0, 1.0, 1.0);
                s.round(p.x, p.y, &[(0.62, 1.4), (0.62, 2.0)], warm);
                s.dome(p.x, p.y, 2.0, 0.66, 1.15, hex(0xc4694a));
                s.round(p.x, p.y, &[(0.13, 2.7), (0.13, 3.0), (0.0, 3.3)], warm);
                let t = b.part(-0.34, -0.3, 0.17, 0.17);
                s.block(t, 0.0, 3.6, warm, warm, Skin::Rooms);
                s.peak(t, 3.6, 0.8, hex(0xb95f41));
            }
            Russia => {
                let white = hex(0xf0eadd);
                s.block(
                    b.part(0.0, 0.0, 0.5, 0.5),
                    0.0,
                    1.6,
                    white,
                    hex(0x7c8a80),
                    Skin::Plain,
                );
                for (u, v, r, h) in [
                    (-0.16, -0.16, 0.3, 2.3),
                    (0.16, -0.16, 0.3, 2.3),
                    (0.0, 0.0, 0.46, 2.9),
                    (-0.16, 0.16, 0.3, 2.3),
                    (0.16, 0.16, 0.3, 2.3),
                ] {
                    let p = b.part(u, v, 1.0, 1.0);
                    onion(s, p.x, p.y, r, 1.6, h, hex(0xd2a83f));
                }
            }
            MiddleEast | CentralAsia | SouthAsia => {
                let (pale, top) = match self.plan.style {
                    CentralAsia => (hex(0xdcbf8e), hex(0x3f9aa3)),
                    SouthAsia => (hex(0xf2ece0), hex(0xf2ece0)),
                    _ => (hex(0xeee3cb), dice.pick(&[hex(0x4f8f8c), hex(0xcfa64c)])),
                };
                s.block(
                    b.part(0.0, 0.0, 0.62, 0.62),
                    0.0,
                    1.3,
                    pale,
                    pale,
                    Skin::Rooms,
                );
                s.round(b.x, b.y, &[(0.95, 1.3), (0.95, 1.7)], pale);
                s.dome(b.x, b.y, 1.7, 0.98, 1.2, top);
                s.round(b.x, b.y, &[(0.05, 2.8), (0.0, 3.4)], hex(0xcfa64c));
                for (u, v) in [(-0.22, -0.22), (0.22, 0.22), (0.22, -0.22), (-0.22, 0.22)] {
                    let p = b.part(u, v, 1.0, 1.0);
                    s.dome(p.x, p.y, 1.3, 0.34, 1.1, top);
                    let p = b.part(u * 1.9, v * 1.9, 1.0, 1.0);
                    let ring = [
                        (0.17, 0.0),
                        (0.13, 3.4),
                        (0.21, 3.5),
                        (0.11, 3.8),
                        (0.0, 4.5),
                    ];
                    s.turned::<8>(p.x, p.y, &ring, pale);
                }
            }
            // Stacked roofs on a terrace.
            China | Japan => {
                let (red, roof) = match self.plan.style {
                    China => (hex(0xa8402f), hex(0xc99a3c)),
                    _ => (hex(0xb04a36), hex(0x46535c)),
                };
                s.block(
                    b.part(0.0, 0.0, 0.9, 0.9),
                    0.0,
                    0.3,
                    stone,
                    stone,
                    Skin::Plain,
                );
                let mut z = 0.3;
                for k in [0.58, 0.48, 0.39, 0.30, 0.22] {
                    s.block(
                        b.part(0.0, 0.0, k * 0.7, k * 0.7),
                        z,
                        0.6,
                        red,
                        red,
                        Skin::Plain,
                    );
                    s.peak(b.part(0.0, 0.0, k * 1.15, k * 1.15), z + 0.52, 0.42, roof);
                    z += 0.74;
                }
                s.peak(b.part(0.0, 0.0, 0.06, 0.06), z, 1.0, hex(0xd2a83f));
            }
            // A bell-shaped stupa among small ones.
            SoutheastAsia => {
                let gold = hex(0xd9ab42);
                s.block(
                    b.part(0.0, 0.0, 0.8, 0.8),
                    0.0,
                    0.4,
                    stone,
                    stone,
                    Skin::Plain,
                );
                let bell = |s: &mut Scene, p: Spot, k: f32| {
                    let ring = [
                        (1.0, 0.0),
                        (0.92, 0.5),
                        (0.72, 0.95),
                        (0.34, 1.5),
                        (0.16, 2.1),
                        (0.0, 3.6),
                    ];
                    let ring = ring.map(|(r, z)| (r * k, 0.4 + z * k));
                    s.round(p.x, p.y, &ring, gold);
                };
                bell(s, b, 0.9);
                for (u, v) in [(-0.33, -0.33), (0.33, 0.33), (0.33, -0.33), (-0.33, 0.33)] {
                    bell(s, b.part(u, v, 1.0, 1.0), 0.28);
                }
            }
            // A white church with bell gables on the plaza.
            LatinAmerica => {
                let white = hex(0xf3ead8);
                s.gable(
                    b.part(0.12, 0.0, 0.72, 0.34),
                    1.4,
                    0.4,
                    white,
                    hex(0xb95f41),
                );
                let p = b.part(0.26, 0.0, 1.0, 1.0);
                s.dome(p.x, p.y, 1.6, 0.5, 1.1, hex(0xd2a048));
                for v in [-0.15, 0.15] {
                    let t = b.part(-0.3, v, 0.18, 0.18);
                    s.block(t, 0.0, 2.3, white, white, Skin::Rooms);
                    s.dome(t.x, t.y, 2.3, 0.26, 1.3, hex(0xd2a048));
                }
            }
            // A civic hall with columns and a clock tower.
            NorthAmerica | Oceania | Africa => {
                s.block(
                    b.part(0.0, 0.0, 0.84, 0.4),
                    0.0,
                    1.3,
                    stone,
                    times(stone, 0.92),
                    Skin::Rooms,
                );
                let t = b.part(0.0, 0.0, 0.2, 0.2);
                s.block(t, 1.3, 1.8, stone, stone, Skin::Rooms);
                s.peak(t, 3.1, 1.2, hex(0x5f8f84));
            }
        }
    }
    /// Parliament or palace on a square.
    fn seat(&mut self, b: Spot) {
        let stone = hex(0xe3dccc);
        let s = &mut self.scene;
        if let Style::China | Style::Japan | Style::SoutheastAsia = self.plan.style {
            // A broad hall under two sweeping roofs.
            let (red, roof) = match self.plan.style {
                Style::Japan => (hex(0xe9e3d6), hex(0x55636b)),
                _ => (hex(0xa8402f), hex(0xc99a3c)),
            };
            s.block(
                b.part(0.0, 0.0, 1.0, 0.7),
                0.0,
                0.35,
                stone,
                stone,
                Skin::Plain,
            );
            for (k, z) in [(1.0, 0.35), (0.72, 1.35)] {
                s.block(
                    b.part(0.0, 0.0, 0.78 * k, 0.42 * k),
                    z,
                    0.8,
                    red,
                    red,
                    Skin::Rooms,
                );
                s.peak(b.part(0.0, 0.0, 0.94 * k, 0.6 * k), z + 0.75, 0.8, roof);
            }
            return;
        }
        s.block(
            b.part(0.0, 0.0, 1.0, 0.42),
            0.0,
            1.3,
            stone,
            hex(0x8c8f90),
            Skin::Rooms,
        );
        s.block(
            b.part(0.0, 0.05, 0.36, 0.62),
            0.0,
            1.8,
            stone,
            hex(0x8c8f90),
            Skin::Rooms,
        );
        s.round(b.x, b.y, &[(0.75, 1.8), (0.75, 2.5)], stone);
        s.dome(b.x, b.y, 2.5, 0.8, 1.1, hex(0x7ea093));
        s.round(
            b.x,
            b.y,
            &[(0.12, 3.3), (0.1, 3.8), (0.0, 4.4)],
            hex(0xc9a24a),
        );
    }
    fn vent(&mut self, x: f32, y: f32, z: f32, size: f32, steam: bool) {
        let at = (x, y * SIN - z * COS);
        self.vents.push(Vent { at, size, steam });
    }
    fn chimney(&mut self, x: f32, y: f32, h: f32) {
        self.vent(x, y, h, 0.24, false);
        let red = hex(0xa85644);
        let pale = hex(0xd8d2c8);
        self.scene
            .round(x, y, &[(0.3, 0.0), (0.24, h * 0.72)], pale);
        self.scene
            .round(x, y, &[(0.245, h * 0.72), (0.23, h * 0.84)], red);
        self.scene
            .round(x, y, &[(0.235, h * 0.84), (0.21, h)], pale);
    }
    /// A plant of one kind on its own ground.
    fn plant(&mut self, kind: usize, level: i32, b: Spot, dice: &mut Dice) {
        if dice.roll() < self.plan.ruin as f32 / 10.0 {
            for (u, v) in [(-0.25, -0.2), (0.25, 0.2), (0.2, -0.25), (-0.2, 0.25)] {
                self.rubble(b.part(u, v, 0.45, 0.4), 1.6, dice);
            }
            return;
        }
        let big = level as f32;
        match kind {
            // Assembly halls under sawtooth roofs.
            0 => {
                let wall = hex(dice.pick(&[0xa7adb1, 0x9d8f84, 0xb4b2ab]));
                let n = 3 + level;
                self.scene.block(
                    b.part(0.0, 0.1, 0.96, 0.6),
                    0.0,
                    1.0,
                    wall,
                    hex(0x73797d),
                    Skin::Plain,
                );
                for i in 0..n {
                    let u = (i as f32 + 0.5) / n as f32 * 0.96 - 0.48;
                    let row = b.part(u, 0.1, 0.9 / n as f32, 0.6);
                    let f = row.corners().map(|p| V(p.0, p.1, 1.0));
                    let up = |p: V| V(p.0, p.1, 1.55);
                    self.scene.polygon(
                        &[f[0], up(f[0]), up(f[1]), f[1]],
                        hex(0x9fc0cc),
                        Skin::Glass,
                    );
                    let slope = [f[3], up(f[0]), up(f[1]), f[2]];
                    self.scene.cover(&slope, hex(0x8f979b), Skin::Tiles);
                    self.scene
                        .gables([f[1], up(f[1]), f[2]], [f[0], up(f[0]), f[3]], wall);
                }
                for i in 0..level.min(2) {
                    let p = b.part(-0.3 + 0.25 * i as f32, -0.38, 1.0, 1.0);
                    self.chimney(p.x, p.y, 4.2 + 0.5 * big);
                }
            }
            // Tanks, a column and a flare.
            1 => {
                let n = 3 + level;
                for i in 0..n {
                    let (u, v) = (-0.34 + 0.34 * (i % 3) as f32, -0.02 + 0.36 * (i / 3) as f32);
                    let p = b.part(u, v, 1.0, 1.0);
                    let r = b.w * 0.145;
                    self.scene.round(
                        p.x,
                        p.y,
                        &[(r, 0.0), (r, 0.85), (r * 0.5, 1.0)],
                        hex(dice.pick(&[0xd6d8d6, 0xc7cdd0, 0xbfc4bd])),
                    );
                }
                for (u, h) in [(-0.2, 3.0), (0.0, 3.8), (0.16, 2.4)] {
                    let p = b.part(u, -0.38, 1.0, 1.0);
                    self.scene
                        .round(p.x, p.y, &[(0.26, 0.0), (0.26, h), (0.1, h + 0.2)], STEEL);
                }
                let p = b.part(0.42, -0.4, 1.0, 1.0);
                self.scene
                    .round(p.x, p.y, &[(0.1, 0.0), (0.08, 4.6)], STEEL);
                let flame = [(0.12, 4.6), (0.24, 5.0), (0.0, 5.8)];
                let first = self.scene.faces.len();
                self.scene.round(p.x, p.y, &flame, hex(0xffa646));
                for f in &mut self.scene.faces[first..] {
                    f.skin = Skin::Glow;
                }
            }
            // Winding towers and a heap.
            2 => {
                for i in 0..level.clamp(1, 2) {
                    let p = b.part(-0.25 + 0.42 * i as f32, 0.05, 1.0, 1.0);
                    let (x, y, h) = (p.x, p.y, 3.2);
                    let iron = hex(0x7c5a4c);
                    for (a, c) in [(-0.45, -0.35), (0.45, -0.35), (-0.45, 0.35), (0.45, 0.35)] {
                        self.scene.beam(
                            V(x + a, y + c, 0.0),
                            V(x + a * 0.4, y + c * 0.4, h),
                            0.15,
                            iron,
                        );
                    }
                    self.scene
                        .beam(V(x + 1.7, y - 0.2, 0.2), V(x + 0.1, y, h), 0.17, iron);
                    let top = Spot {
                        x,
                        y,
                        w: 0.75,
                        d: 0.55,
                        dir: b.dir,
                    };
                    self.scene
                        .block(top, h, 0.42, iron, times(iron, 1.2), Skin::Plain);
                    let house = Spot {
                        x: x + 1.9,
                        y: y - 0.2,
                        w: 1.0,
                        d: 0.85,
                        dir: b.dir,
                    };
                    self.scene
                        .gable(house, 0.8, 0.35, hex(0xa3745c), hex(0x65605c));
                }
                let p = b.part(0.0, -0.36, 1.0, 1.0);
                let r = 0.9 + 0.25 * big;
                self.scene.round(
                    p.x,
                    p.y,
                    &[(r, 0.0), (r * 0.45, r * 0.62), (0.0, r * 0.85)],
                    hex(0x5b534c),
                );
            }
            // Silos with a working tower.
            3 => {
                let n = 3 + level;
                let pale = hex(0xd8d2c1);
                for i in 0..n {
                    let u = (i as f32 + 0.5) / n as f32 * 0.8 - 0.42;
                    for v in [-0.09, 0.09] {
                        let p = b.part(u, v, 1.0, 1.0);
                        let r = b.w * 0.37 / n as f32;
                        self.scene
                            .round(p.x, p.y, &[(r, 0.0), (r, 2.3), (0.05, 2.6)], pale);
                    }
                }
                let t = b.part(0.42, 0.0, 0.16, 0.3);
                self.scene
                    .block(t, 0.0, 3.4, pale, hex(0x8c8f90), Skin::Rooms);
                self.scene.gable(
                    b.part(0.0, 0.38, 0.7, 0.2),
                    0.7,
                    0.35,
                    hex(0xb89a78),
                    hex(0x8a5442),
                );
            }
            // Blast furnace, stoves and a long hall.
            4 => {
                let rust = hex(0x8a5a47);
                let p = b.part(-0.2, -0.1, 1.0, 1.0);
                self.scene.round(
                    p.x,
                    p.y,
                    &[(0.75, 0.0), (0.85, 1.3), (0.5, 2.8), (0.32, 3.5)],
                    rust,
                );
                self.scene.beam(
                    V(p.x - 1.9, p.y + 0.2, 0.1),
                    V(p.x, p.y, 3.4),
                    0.2,
                    times(rust, 0.8),
                );
                for i in 0..3 {
                    let q = b.part(0.06 + 0.13 * i as f32, -0.24, 1.0, 1.0);
                    self.scene.round(
                        q.x,
                        q.y,
                        &[(0.3, 0.0), (0.3, 2.3), (0.0, 2.6)],
                        hex(0x9a8f88),
                    );
                }
                self.scene.gable(
                    b.part(0.05, 0.3, 0.9, 0.26),
                    1.0,
                    0.4,
                    hex(0x8c8d8c),
                    hex(0x5e5a58),
                );
                let q = b.part(0.44, -0.3, 1.0, 1.0);
                self.chimney(q.x, q.y, 4.8);
            }
            // Cooling towers.
            _ => {
                for i in 0..level.clamp(1, 3) {
                    let p = b.part(-0.32 + 0.33 * i as f32, -0.1, 1.0, 1.0);
                    let ring = [(0.98, 0.0), (0.76, 1.3), (0.62, 2.3), (0.68, 3.0)];
                    self.vent(p.x, p.y, 3.0, 0.55, true);
                    self.scene.round(p.x, p.y, &ring, hex(0xcfcbc2));
                    // The dark mouth.
                    self.scene
                        .round(p.x, p.y, &[(0.56, 3.01), (0.55, 3.02)], hex(0x55524e));
                }
                self.scene.block(
                    b.part(0.0, 0.34, 0.8, 0.24),
                    0.0,
                    1.1,
                    hex(0xb0b2b0),
                    STEEL,
                    Skin::Rooms,
                );
            }
        }
    }
    fn crane(&mut self, x: f32, y: f32, h: f32) {
        let yellow = hex(0xd9a23a);
        self.scene.beam(V(x, y, 0.0), V(x, y, h), 0.17, yellow);
        self.scene.beam(
            V(x - 0.9, y, h - 0.35),
            V(x + 2.3, y, h - 0.35),
            0.16,
            yellow,
        );
        self.scene
            .beam(V(x, y, h), V(x + 2.0, y, h - 0.3), 0.07, yellow);
    }
    /// A finished frame going up under a crane.
    fn site(&mut self, b: Spot) {
        let grey = hex(0xa49e94);
        for k in 0..4 {
            let z = 0.7 * k as f32;
            self.scene.block(
                b.part(-0.1, 0.0, 0.6, 0.6),
                z + 0.5,
                0.16,
                grey,
                times(grey, 1.1),
                Skin::Plain,
            );
            for (u, v) in [(-0.36, -0.26), (0.16, -0.26), (-0.36, 0.26), (0.16, 0.26)] {
                self.scene
                    .block(b.part(u, v, 0.07, 0.07), z, 0.5, grey, grey, Skin::Plain);
            }
        }
        let p = b.part(0.36, 0.1, 1.0, 1.0);
        self.crane(p.x, p.y, 5.4);
    }
    fn harbour(&mut self, dice: &mut Dice) {
        let Some(((u, v), q)) = self.water else {
            return;
        };
        // Along the quay, and out to sea.
        let along = (-v, u);
        let at = |s: f32, out: f32| (along.0 * s + u * (q + out), along.1 * s + v * (q + out));
        let docks = self.plan.docks;
        if docks == 0 {
            return;
        }
        let reach = (self.core * self.core - q * q).max(4.0).sqrt() * 0.86;
        let hulls = [0x33475a, 0x7a3b33, 0x2f4a45, 0x4b4f55];
        let boxes = [0xa8513f, 0x3f6f8f, 0xc08a3a, 0x4f7f5c, 0x9a9f9f, 0x7a4a6a];
        let n = 1 + docks;
        for i in 0..n {
            let s = ((i as f32 + 0.5) / n as f32 * 2.0 - 1.0) * reach;
            // A pier with a gantry crane.
            let length = (2.6 + 0.35 * docks as f32).min(self.core * 0.4);
            let (x, y) = at(s, length / 2.0 - 0.2);
            let pier = Spot {
                x,
                y,
                w: length,
                d: 1.0,
                dir: (u, v),
            };
            self.scene.block(
                pier,
                0.0,
                0.22,
                CONCRETE,
                times(CONCRETE, 0.95),
                Skin::Plain,
            );
            let red = hex(dice.pick(&[0xb0503f, 0x4a7391, 0xc79340]));
            let h = 2.7;
            for w in [-0.55, 0.55] {
                for o in [0.3, 1.2] {
                    let (x, y) = at(s + w, o);
                    self.scene.beam(V(x, y, 0.2), V(x, y, h), 0.14, red);
                }
            }
            let ((x0, y0), (x1, y1)) = (at(s, -0.9), at(s, length + 0.3));
            self.scene
                .beam(V(x0, y0, h), V(x1, y1, h + 0.25), 0.22, red);
            // Containers behind the quay.
            for k in 0..3 {
                for r in 0..2 {
                    let (x, y) = at(s - 0.95 + 0.95 * k as f32, -0.75 - 0.6 * r as f32);
                    let pile = Spot {
                        x,
                        y,
                        w: 0.86,
                        d: 0.42,
                        dir: along,
                    };
                    for z in 0..=(dice.roll() * 3.0) as i32 {
                        let c = hex(dice.pick(&boxes));
                        self.scene.block(
                            pile,
                            0.34 * z as f32,
                            0.33,
                            c,
                            times(c, 1.1),
                            Skin::Plain,
                        );
                    }
                }
            }
            // A ship beside the pier.
            if self.plan.ruin < 6 && dice.roll() < 0.55 + 0.1 * docks as f32 {
                let (x, y) = at(s + 1.15, length * 0.62 + 0.4);
                let hull = Spot {
                    x,
                    y,
                    w: 3.4,
                    d: 0.86,
                    dir: (u, v),
                };
                let c = hex(dice.pick(&hulls));
                let [a, b, d, e] = hull.corners();
                let bow = hull.part(0.66, 0.0, 1.0, 1.0);
                let foot = [a, b, d, (bow.x, bow.y), e];
                self.scene.walls(&foot, 0.0, 0.5, c, Skin::Plain);
                self.scene.lid(&foot, 0.5, hex(0x8a5a48));
                let bridge = hull.part(-0.38, 0.0, 0.16, 0.8);
                let white = hex(0xe2ded4);
                self.scene
                    .block(bridge, 0.5, 0.9, white, white, Skin::Rooms);
                for k in 0..4 {
                    let c = hex(dice.pick(&boxes));
                    self.scene.block(
                        hull.part(-0.17 + 0.18 * k as f32, 0.0, 0.16, 0.74),
                        0.5,
                        0.25 + 0.3 * (dice.roll() * 2.0).floor(),
                        c,
                        times(c, 1.1),
                        Skin::Plain,
                    );
                }
            }
        }
    }
    fn build(&mut self) {
        let plan = self.plan;
        let mut dice = Dice::new(plan.seed ^ 0x51);
        self.harbour(&mut dice);
        self.centre();
        // Plants first: they need the room.
        let kinds = [
            plan.works.halls,
            plan.works.tanks,
            plan.works.mines,
            plan.works.silos,
            plan.works.furnaces,
            plan.works.power,
        ];
        let base = self.yard.1.atan2(self.yard.0);
        let mut turn = 0;
        for (kind, level) in kinds.into_iter().enumerate() {
            if level == 0 {
                continue;
            }
            let side = 4.6 + 0.5 * level as f32;
            // The next free place, walking round from the industrial quarter.
            for _ in 0..14 {
                let step = [
                    0.0, 1.0, -1.0, 2.0, -2.0, 3.0, -3.0, 4.0, -4.0, 5.0, -5.0, 6.0, -6.0, 7.0,
                ][turn % 14];
                turn += 1;
                let far = self.core * 0.80;
                let a = base + step * (side * 1.05 / far).min(0.8);
                let (x, y) = (a.cos() * far, a.sin() * far);
                if self.free(x, y, side * 0.52) {
                    let b = Spot {
                        x,
                        y,
                        w: side * 0.86,
                        d: side * 0.86,
                        dir: self.dir,
                    };
                    self.taken.push((x, y, side * 0.56));
                    self.plant(kind, level, b, &mut Dice::new(plan.seed ^ kind as u64));
                    break;
                }
            }
        }
        let ruined = plan.ruin >= 6;
        let mut sites = plan.sites;
        for ((i, j), land) in self.blocks() {
            let (x, y) = middle(&land);
            let far = x.hypot(y) / self.edge(x, y).max(1.0);
            let mut dice = cell(plan.seed ^ 0x7, i, j);
            let mid = (1.0 - far).clamp(0.0, 1.0).powf(0.8);
            // Towns fray towards the fields.
            if dice.roll() < ((far - 0.80) * 2.6).clamp(0.0, 0.7) {
                if dice.roll() < self.look.leaf {
                    self.grove(&land, 4, &mut dice);
                }
                continue;
            }
            let dug = cell(plan.seed ^ 0x8, i, j).roll() < 0.3;
            if sites > 0 && !ruined && far > 0.3 && dug {
                let b = frame(&land);
                if b.w.min(b.d) > 1.7 {
                    sites -= 1;
                    self.scene.pad(&land, 0.01, hex(0x9a8260));
                    self.site(b.part(0.0, 0.0, (2.8 / b.w).min(1.0), (2.8 / b.d).min(1.0)));
                    continue;
                }
            }
            self.quarter(&land, mid, &mut dice);
        }
        self.bridges();
        // Woods and single trees round the town.
        for k in 0..(self.size * 5.0 * self.look.leaf) as i32 {
            let mut dice = cell(plan.seed, k, 91);
            let a = dice.range(0.0, std::f32::consts::TAU);
            let (c, s) = (a.cos(), a.sin());
            let far = self.edge(c, s) * dice.range(0.93, 1.10);
            if self.free(c * far, s * far, 0.3) {
                self.tree((c * far, s * far), &mut dice);
            }
        }
    }
    /// Squares and quarters of towers, decided before any street is drawn.
    fn centre(&mut self) {
        let (plan, size, look) = (self.plan, self.size, self.look);
        let ruined = plan.ruin >= 6;
        let turn = |a: f32, r: f32| (a.cos() * r, a.sin() * r);
        let mut places = vec![];
        if size > 5.5 && !ruined {
            places.push((false, 1.75));
        }
        if plan.capital && !ruined {
            places.push((true, 1.9));
        }
        for (seat, r) in places {
            let mut dice = Dice::new(plan.seed ^ if seat { 0x52 } else { 0x53 });
            // The nearest free ground to the middle, trying farther and farther out.
            let start = dice.range(0.0, std::f32::consts::TAU);
            let spot = (0..60)
                .map(|i| turn(start + i as f32 * 2.4, 0.3 * i as f32))
                .find(|p| {
                    self.free(p.0, p.1, r)
                        && (self.squares.iter())
                            .all(|(x, y, s)| (x - p.0).hypot(y - p.1) > r + s + 1.2)
                });
            let Some((x, y)) = spot else { continue };
            self.squares.push((x, y, r));
            let b = Spot {
                x,
                y,
                w: r * 1.75,
                d: r * 1.75,
                dir: self.dir,
            };
            let paved = b.part(0.0, 0.0, 1.0, 1.0).corners();
            self.scene.pad(&paved, 0.012, times(hex(look.paving), 1.16));
            if seat {
                self.seat(b);
            } else {
                self.sight(b, &mut dice);
            }
        }
        // Tall quarters need a large town.
        let grand = ((size - 7.0) / 13.0).clamp(0.0, 1.1);
        if grand <= 0.05 {
            return;
        }
        let peak = look.peak * grand;
        let land = |t: &Self, a: f32, r: f32| {
            let all = (0..12).map(|i| turn(a + i as f32 * 0.7, r));
            all.into_iter().find(|p| t.free(p.0, p.1, 1.5))
        };
        let mut dice = Dice::new(plan.seed ^ 0x54);
        let a = dice.range(0.0, std::f32::consts::TAU);
        match look.skyline {
            Skyline::Core => {
                let (x, y) = land(self, a, self.core * 0.08).unwrap_or((0.0, 0.0));
                self.clusters.push((x, y, 2.4 + size * 0.26, peak));
            }
            Skyline::Outside => {
                if let Some((x, y)) = land(self, a, self.core * 0.58) {
                    self.clusters.push((x, y, 1.8 + size * 0.12, peak));
                }
            }
            Skyline::Many => {
                // Each stands where it stands; a growing town reaches the next.
                for i in 0..6 {
                    let k = i as f32 / 6.0;
                    let far = 1.2 + 2.1 * i as f32;
                    if i > 1 && far > size * 0.66 {
                        break;
                    }
                    if let Some((x, y)) = land(self, a + i as f32 * 2.4, far) {
                        let high = peak * (1.0 - 0.45 * k) * dice.range(0.8, 1.0);
                        self.clusters.push((x, y, 1.8 + size * 0.11, high));
                    }
                }
            }
        }
    }
    /// Pieces of land between the streets, clear of water, plants and squares.
    /// Each has a number of its own that stays the same while the town grows.
    fn blocks(&self) -> Vec<((i32, i32), Vec<P>)> {
        let look = self.look;
        let seed = (self.plan.seed % 628) as f32 / 10.0;
        let (w, d) = look.block;
        let (c, s) = self.dir;
        let mut raw: Vec<((i32, i32), [P; 4])> = vec![];
        let turn = |u: f32, v: f32| (u * c - v * s, u * s + v * c);
        if look.streets == Streets::Rings {
            // Spokes run out from the middle; rings bend with the ground.
            let spokes = 5 + (self.plan.seed % 3) as usize;
            let mut dice = Dice::new(self.plan.seed ^ 0x77);
            let base = s.atan2(c);
            let part = std::f32::consts::TAU / spokes as f32;
            let at: Vec<f32> = (0..spokes)
                .map(|i| base + part * (i as f32 + dice.range(-0.16, 0.16)))
                .collect();
            let mut r = 0.25;
            let mut ring = 0;
            while r < self.size * 1.1 {
                let next = r + d * dice.range(0.88, 1.12);
                for i in 0..spokes {
                    let (a, mut b) = (at[i], at[(i + 1) % spokes]);
                    if b < a {
                        b += std::f32::consts::TAU;
                    }
                    let n = ((b - a) * (r + next) * 0.5 / w).round().max(1.0);
                    let shift = if ring % 2 == 0 { 0.0 } else { 0.12 };
                    for k in 0..n as usize {
                        let cut = |k: usize| {
                            let t = k as f32 / n;
                            let bend = if k == 0 || k == n as usize {
                                0.0
                            } else {
                                shift / n
                            };
                            a + (b - a) * (t + bend)
                        };
                        let (p, q) = (cut(k), cut(k + 1));
                        let at = |a: f32, r: f32| {
                            let (x, y) = (a.cos() * r, a.sin() * r);
                            let k = 0.85 * (r / 6.0).min(1.0);
                            (x + k * drift(x, y, seed), y + k * drift(y, x, seed + 9.0))
                        };
                        let quad = [at(p, r), at(q, r), at(q, next), at(p, next)];
                        raw.push(((ring * 8 + i as i32, k as i32), quad));
                    }
                }
                r = next;
                ring += 1;
            }
        } else {
            let grid = look.streets == Streets::Grid;
            // Every few blocks a broad avenue.
            let every = |i: i32, size: f32| {
                let wide = if grid { look.street * 0.7 } else { 0.25 };
                i as f32 * size + i.div_euclid(4) as f32 * wide
            };
            let node = |i: i32, j: i32, broad: bool| {
                let (mut u, mut v) = (every(i, w), every(j, d));
                // The far side of a block stops short of the avenue.
                if broad {
                    (u, v) = (every(i - 1, w) + w, every(j - 1, d) + d);
                }
                if !grid {
                    let mut dice = cell(self.plan.seed, i, j);
                    let (a, b) = (dice.range(-0.32, 0.32), dice.range(-0.32, 0.32));
                    u += a + 1.3 * drift(u, v, seed);
                    v += b + 1.3 * drift(v, u, seed + 5.0);
                }
                (u, v)
            };
            let (n, m) = ((self.size / w) as i32 + 3, (self.size / d) as i32 + 3);
            for j in -m..=m {
                for i in -n..=n {
                    let (p, q) = (node(i, j, false), node(i + 1, j + 1, true));
                    let quad = if grid {
                        [p, (q.0, p.1), q, (p.0, q.1)]
                    } else {
                        [
                            p,
                            node(i + 1, j, false),
                            node(i + 1, j + 1, false),
                            node(i, j + 1, false),
                        ]
                    };
                    raw.push(((i, j), quad.map(|p| turn(p.0, p.1))));
                }
            }
        }
        let gap = look.street * 0.5;
        let mut out = vec![];
        for (id, quad) in raw {
            let mut land = facing(quad).to_vec();
            let (x, y) = middle(&land);
            if x.hypot(y) > self.edge(x, y) * 1.02 {
                continue;
            }
            land = inset(&land, gap);
            if let Some(((u, v), q)) = self.water {
                let back = q - 0.45 - if self.plan.docks > 0 { 1.5 } else { 0.0 };
                land = clip(&land, (u * back, v * back), (-u, -v));
            }
            if land.len() > 2 {
                let m = middle(&land);
                if let Some((_, at, dir)) = nearest(&self.river, m) {
                    let mut n = (-dir.1, dir.0);
                    if (m.0 - at.0) * n.0 + (m.1 - at.1) * n.1 < 0.0 {
                        n = (-n.0, -n.1);
                    }
                    let k = RIVER + 0.28;
                    land = clip(&land, (at.0 + n.0 * k, at.1 + n.1 * k), n);
                }
            }
            for (x, y, r) in self.taken.iter().chain(&self.squares) {
                if land.len() < 3 {
                    break;
                }
                let m = middle(&land);
                let l = (m.0 - x).hypot(m.1 - y).max(1e-3);
                let n = ((m.0 - x) / l, (m.1 - y) / l);
                land = clip(&land, (x + n.0 * r, y + n.1 * r), n);
            }
            // Slivers and stumps stay open.
            land.dedup_by(|a, b| (a.0 - b.0).hypot(a.1 - b.1) < 0.12);
            if land.len() > 2 && area(&land).abs() > 1.5 && inset(&land, 0.3).len() > 2 {
                out.push((id, land));
            }
        }
        out
    }
    fn bridges(&mut self) {
        let river = self.river.clone();
        let mut gone = 2.0;
        for w in river.windows(2) {
            let l = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
            let dir = (
                (w[1].1 - w[0].1) / l.max(1e-3),
                -(w[1].0 - w[0].0) / l.max(1e-3),
            );
            while gone < l {
                let (x, y) = along(w[0], w[1], gone / l);
                gone += 4.2;
                if x.hypot(y) > self.edge(x, y) * 0.92 {
                    continue;
                }
                let deck = Spot {
                    x,
                    y,
                    w: RIVER * 2.0 + 0.9,
                    d: 0.42,
                    dir,
                };
                let stone = hex(0xb7ad9a);
                self.scene
                    .block(deck, 0.16, 0.12, stone, hex(0x8b8780), Skin::Plain);
                for u in [-0.22, 0.22] {
                    self.scene.block(
                        deck.part(u, 0.0, 0.08, 1.0),
                        0.0,
                        0.16,
                        stone,
                        stone,
                        Skin::Plain,
                    );
                }
            }
            gone -= l;
        }
    }
    /// Ground under a point: colour and how much of it shows.
    fn ground(&self, x: f32, y: f32) -> (Rgb, f32) {
        let far = x.hypot(y) / self.edge(x, y).max(1.0);
        let land = hex(self.look.land);
        let rim = ((1.16 - far) / 0.34).clamp(0.0, 1.0);
        let cover = rim * rim * (3.0 - 2.0 * rim);
        let street = mix(hex(0x77746f), hex(self.look.paving), 0.35);
        let mut color = if self
            .taken
            .iter()
            .any(|(a, b, r)| (a - x).abs().max((b - y).abs()) < r * 0.96)
        {
            hex(0x8a8378)
        } else {
            mix(street, land, ((far - 0.66) / 0.3).clamp(0.0, 0.92))
        };
        color = mix(color, hex(0x2f2a27), self.plan.ruin as f32 * 0.055);
        if let Some((d, ..)) = nearest(&self.river, (x, y)) {
            if d < RIVER {
                let deep = mix(hex(0x5b93a6), hex(0x2f6a86), (1.0 - d / RIVER) * 1.4);
                return (deep, cover);
            }
            if d < RIVER + 0.2 {
                color = mix(hex(0xc9c0ab), color, ((far - 0.8) * 5.0).clamp(0.0, 1.0));
            }
        }
        if let Some(((p, q), quay)) = self.water {
            let out = x * p + y * q - quay;
            let along = (-x * q + y * p) / self.size;
            if out > 0.0 {
                // Open water, fading into the sea of the map.
                let far = (out / (self.size * 0.62)).powi(2) + (along / 1.02).powi(2);
                let soft = (1.0 - far).clamp(0.0, 1.0);
                let soft = soft * soft * (3.0 - 2.0 * soft);
                return (hex(0x2b5f7b), soft * 0.92);
            }
            if out > -1.9 && self.plan.docks > 0 && along.abs() < 0.86 {
                color = mix(CONCRETE, color, 0.25);
            }
            if out > -0.3 {
                color = hex(0xc9c2b2);
            }
        }
        (color, cover * 0.96)
    }
}
/// The rectangle round a piece of land along its longest side.
fn frame(land: &[P]) -> Spot {
    let mut best = ((1.0, 0.0), 0.0);
    for i in 0..land.len() {
        let (a, b) = (land[i], land[(i + 1) % land.len()]);
        let l = (b.0 - a.0).hypot(b.1 - a.1);
        if l > best.1 {
            best = (((b.0 - a.0) / l, (b.1 - a.1) / l), l);
        }
    }
    let (c, s) = best.0;
    let mut r = [f32::MAX, f32::MIN, f32::MAX, f32::MIN];
    for (x, y) in land {
        let (u, v) = (x * c + y * s, -x * s + y * c);
        r = [r[0].min(u), r[1].max(u), r[2].min(v), r[3].max(v)];
    }
    let (u, v) = ((r[0] + r[1]) / 2.0, (r[2] + r[3]) / 2.0);
    Spot {
        x: u * c - v * s,
        y: u * s + v * c,
        w: r[1] - r[0],
        d: r[3] - r[2],
        dir: (c, s),
    }
}
/// A drum from `z` to `h` under an onion dome.
fn onion(s: &mut Scene, x: f32, y: f32, r: f32, z: f32, h: f32, color: Rgb) {
    s.round(x, y, &[(r * 0.7, z), (r * 0.7, h)], hex(0xf0eadd));
    let ring = [
        (r * 0.7, h),
        (r * 1.1, h + r * 0.7),
        (r * 0.7, h + r * 1.5),
        (0.0, h + r * 2.8),
    ];
    s.round(x, y, &ring, color);
}

struct Buffer {
    w: usize,
    h: usize,
    depth: Vec<f32>,
    face: Vec<u32>,
}
impl Buffer {
    fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            depth: vec![f32::NEG_INFINITY; w * h],
            face: vec![u32::MAX; w * h],
        }
    }
    /// Points are pixel positions with a depth that grows towards the eye.
    fn fill(&mut self, p: [V; 3], id: u32) {
        let area = (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (p[1].1 - p[0].1);
        if area.abs() < 1e-4 {
            return;
        }
        let low = |a: f32, b: f32, c: f32| a.min(b).min(c).floor().max(0.0) as usize;
        let high =
            |a: f32, b: f32, c: f32, n: usize| (a.max(b).max(c).ceil().max(0.0) as usize).min(n);
        let (x0, x1) = (
            low(p[0].0, p[1].0, p[2].0),
            high(p[0].0, p[1].0, p[2].0, self.w),
        );
        let (y0, y1) = (
            low(p[0].1, p[1].1, p[2].1),
            high(p[0].1, p[1].1, p[2].1, self.h),
        );
        for y in y0..y1 {
            for x in x0..x1 {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let edge = |a: V, b: V| (b.0 - a.0) * (fy - a.1) - (b.1 - a.1) * (fx - a.0);
                let (a, b) = (edge(p[1], p[2]) / area, edge(p[2], p[0]) / area);
                let c = 1.0 - a - b;
                if a < -1e-4 || b < -1e-4 || c < -1e-4 {
                    continue;
                }
                let d = a * p[0].2 + b * p[1].2 + c * p[2].2;
                let k = y * self.w + x;
                if d > self.depth[k] {
                    self.depth[k] = d;
                    self.face[k] = id;
                }
            }
        }
    }
}

/// Paints a city. Takes some milliseconds; call it away from the interface.
pub fn paint(plan: &Plan, res: f32) -> Picture {
    let size = plan.size as f32 / 10.0;
    let mut town = Town::new(plan);
    town.build();
    let half = size * 1.25 + 1.0;
    let (up, down) = (half * SIN + HEADROOM, half * SIN + 0.5);
    // Whole multiples keep the smaller pictures exact halves.
    let whole = |v: f32| ((v * res / 4.0).ceil() as usize) * 4;
    let (w, h) = (whole(half * 2.0), whole(up + down));
    let half = w as f32 / res / 2.0;
    let down = h as f32 / res - up;
    let fine = res * SAMPLES as f32;
    let mut view = Buffer::new(w * SAMPLES, h * SAMPLES);
    let eye = |p: V| {
        V(
            (p.0 + half) * fine,
            (p.1 * SIN - p.2 * COS + up) * fine,
            p.1 * COS + p.2 * SIN,
        )
    };
    // The sun looks along its own axes.
    let sun = SUN.unit();
    let side = V(-sun.1, sun.0, 0.0).unit();
    let rise = sun.cross(side);
    let reach = half * 1.5 + 6.0;
    let grain = (res * 1.8).min(2400.0 / (2.0 * reach));
    let n = (2.0 * reach * grain) as usize;
    let mut shade = Buffer::new(n, n);
    let lit = |p: V| {
        V(
            (p.dot(side) + reach) * grain,
            (p.dot(rise) + reach) * grain,
            p.dot(sun),
        )
    };
    for (t, id) in town.scene.points.iter().zip(&town.scene.owner) {
        let face = &town.scene.faces[*id as usize];
        view.fill(t.map(eye), *id);
        if !matches!(face.skin, Skin::Glow | Skin::Ground) {
            shade.fill(t.map(lit), *id);
        }
    }
    // Heights seen from above, blurred: narrow places get less sky.
    let cells = (half * 2.0 * 2.0) as usize + 1;
    let mut sky = vec![0.0_f32; cells * cells];
    let index = |x: f32, y: f32| {
        let at = |v: f32| (((v + half) * 2.0).max(0.0) as usize).min(cells - 1);
        at(y) * cells + at(x)
    };
    for t in &town.scene.points {
        let mid = V(
            (t[0].0 + t[1].0 + t[2].0) / 3.0,
            (t[0].1 + t[1].1 + t[2].1) / 3.0,
            (t[0].2 + t[1].2 + t[2].2) / 3.0,
        );
        if mid.2 < 0.05 {
            continue;
        }
        let k = index(mid.0, mid.1);
        sky[k] = sky[k].max(mid.2);
    }
    for _ in 0..2 {
        let old = sky.clone();
        for y in 1..cells - 1 {
            for x in 1..cells - 1 {
                let mut sum = 0.0;
                for dy in [cells, 0] {
                    for dx in 0..3 {
                        sum += old[y * cells + dy + x + dx - 1];
                    }
                }
                for dx in 0..3 {
                    sum += old[(y - 1) * cells + x + dx - 1];
                }
                sky[y * cells + x] = sum / 9.0;
            }
        }
    }
    let shaded = |p: V, normal: V| -> f32 {
        // Step off the surface so that it does not shade itself.
        let p = V(
            p.0 + normal.0 * 0.12 + sun.0 * 0.05,
            p.1 + normal.1 * 0.12 + sun.1 * 0.05,
            p.2 + normal.2 * 0.12 + sun.2 * 0.05,
        );
        let q = lit(p);
        let mut sum = 0.0;
        for (dx, dy) in [(0.0, 0.0), (0.8, 0.3), (-0.5, 0.8), (-0.3, -0.8)] {
            let (x, y) = (q.0 + dx, q.1 + dy);
            if x < 0.0 || y < 0.0 || x >= n as f32 || y >= n as f32 {
                continue;
            }
            let d = shade.depth[y as usize * n + x as usize];
            sum += f32::from(u8::from(d > q.2 + 0.06));
        }
        sum / 4.0
    };
    let sunlight: Rgb = [1.18, 1.08, 0.92];
    let skylight: Rgb = [0.45, 0.50, 0.57];
    // How much of the small detail shows at this size.
    let close = ((res - 3.0) / 6.0).clamp(0.0, 1.0);
    let mut out = vec![[0.0_f32; 4]; w * h];
    let share = 1.0 / (SAMPLES * SAMPLES) as f32;
    for y in 0..view.h {
        for x in 0..view.w {
            let k = y * view.w + x;
            let sx = (x as f32 + 0.5) / fine - half;
            let sy = (y as f32 + 0.5) / fine - up;
            let id = view.face[k];
            let lies = |id: u32| town.scene.faces[id as usize].skin == Skin::Ground;
            let (color, alpha) = if id == u32::MAX || lies(id) {
                let p = V(sx, sy / SIN, 0.0);
                let (mut color, cover) = town.ground(p.0, p.1);
                if id != u32::MAX {
                    color = town.scene.faces[id as usize].color;
                }
                let dark = shaded(p, V(0.0, 0.0, 1.0));
                if cover <= 0.003 && dark == 0.0 {
                    continue;
                }
                let near = (sky[index(p.0, p.1)] * 0.17).min(0.4);
                let sunny = (1.0 - dark) * sun.2;
                let light = [0, 1, 2].map(|i| sunlight[i] * sunny + skylight[i] * (1.0 - near));
                let c = [0, 1, 2].map(|i| color[i] * light[i]);
                // A shadow also falls on land outside the town.
                let alpha = cover.max(dark * 0.42 * (1.0 - cover));
                (times(c, cover / alpha.max(1e-3)), alpha)
            } else {
                let face = &town.scene.faces[id as usize];
                let d = view.depth[k];
                let p = V(sx, sy * SIN + d * COS, -sy * COS + d * SIN);
                let facing = face.normal.dot(sun).max(0.0);
                let dark = if facing > 0.0 {
                    shaded(p, face.normal)
                } else {
                    1.0
                };
                let open = (sky[index(p.0, p.1)] - p.2).max(0.0) * 0.16;
                let sunny = facing * (1.0 - dark);
                let sky = (0.72 + 0.28 * face.normal.2) * (1.0 - open.min(0.5));
                let mut base = face.color;
                let mut glow = [0.0; 3];
                match face.skin {
                    Skin::Plain | Skin::Ground => {}
                    Skin::Tiles => {
                        let row = p.2 / 0.085;
                        if row - row.floor() < 0.4 {
                            base = times(base, 1.0 - 0.10 * close);
                        }
                    }
                    Skin::Glow => glow = times(base, 1.0),
                    Skin::Rooms | Skin::Glass => {
                        let from = p.minus(face.at);
                        let across = -face.normal.1 * from.0 + face.normal.0 * from.1;
                        let tall = face.skin == Skin::Glass;
                        let (col, row) = (across / 0.27, p.2 / if tall { 0.36 } else { 0.33 });
                        let (fx, fy) = (col - col.floor(), row - row.floor());
                        let pane = if tall {
                            fy > 0.24
                        } else {
                            (0.24..0.76).contains(&fx) && (0.32..0.80).contains(&fy)
                        };
                        if pane {
                            let mut dice =
                                cell(u64::from(id), col.floor() as i32, row.floor() as i32);
                            let light = dice.roll();
                            // From afar windows melt into the wall.
                            let dark = if tall {
                                0.80 + 0.26 * light
                            } else {
                                0.52 + 0.14 * light
                            };
                            base = times(base, 1.0 - (1.0 - dark) * close);
                        }
                        if tall {
                            // Glass mirrors the sky higher up.
                            base = mix(base, hex(0xbfd3df), (p.2 * 0.035).min(0.35));
                        }
                    }
                }
                let c = [0, 1, 2]
                    .map(|i| base[i] * (sunlight[i] * sunny + skylight[i] * sky) + glow[i]);
                (c, 1.0)
            };
            let cell = &mut out[(y / SAMPLES) * w + x / SAMPLES];
            for i in 0..3 {
                // A soft shoulder keeps bright roofs from burning out.
                let v = color[i] * 0.94;
                let v = if v > 0.7 { 0.7 + (v - 0.7) * 0.45 } else { v };
                cell[i] += v.clamp(0.0, 1.0) * alpha * share;
            }
            cell[3] += alpha * share;
        }
    }
    let mut levels = vec![];
    let (mut w, mut h) = (w, h);
    for step in 0..3 {
        if step > 0 {
            let small: Vec<[f32; 4]> = (0..h / 2)
                .flat_map(|y| (0..w / 2).map(move |x| (x, y)))
                .map(|(x, y)| {
                    let at = |dx: usize, dy: usize| out[(2 * y + dy) * w + 2 * x + dx];
                    let all = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
                    [0, 1, 2, 3].map(|i| all.iter().map(|p| p[i]).sum::<f32>() / 4.0)
                })
                .collect();
            out = small;
            (w, h) = (w / 2, h / 2);
        }
        let bytes = out
            .iter()
            .flat_map(|p| p.map(|v| (v * 255.0 + 0.5) as u8))
            .collect();
        levels.push((w, h, bytes));
    }
    Picture {
        levels,
        half,
        up,
        down,
        river: (town.river.iter())
            .filter(|p| p.0.hypot(p.1) < town.edge(p.0, p.1) * 0.98)
            .map(|p| (p.0, p.1 * SIN))
            .collect(),
        vents: town.vents,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(style: Style, people: i64) -> Plan {
        Plan {
            seed: 7,
            style,
            size: (extent(people) * 10.0) as i32,
            first: (extent(people) * 10.0) as i32,
            ruin: 0,
            capital: false,
            water: None,
            river: vec![],
            docks: 0,
            works: Works::default(),
            sites: 0,
        }
    }
    #[test]
    fn every_style_paints_a_city_with_soft_edges() {
        for style in Style::ALL {
            let picture = paint(&plan(style, 400_000), COARSE);
            let (w, h, bytes) = &picture.levels[0];
            assert_eq!(bytes.len(), w * h * 4);
            let alpha = |x: usize, y: usize| bytes[(y * w + x) * 4 + 3];
            // A house, or a street between houses.
            assert!(alpha(w / 2, h * 3 / 5) > 240, "{style:?}");
            for x in 0..*w {
                assert!(alpha(x, 0) < 8 && alpha(x, h - 1) < 60, "{style:?}");
            }
            for p in bytes.as_chunks::<4>().0 {
                assert!(p[..3].iter().all(|v| *v <= p[3].saturating_add(1)));
            }
        }
    }
    #[test]
    fn growth_ruin_and_water_change_the_picture() {
        let first = plan(Style::WestEurope, 100_000);
        let same = paint(&first, COARSE).levels[0].2 == paint(&first, COARSE).levels[0].2;
        assert!(same, "a plan always gives the same picture");
        assert!(extent(5_000_000) > extent(500_000) && extent(500_000) > extent(20_000));
        let bright = |p: &Plan| -> u64 {
            let picture = paint(p, COARSE);
            picture.levels[2].2.iter().map(|v| u64::from(*v)).sum()
        };
        let ruined = Plan {
            ruin: 9,
            ..first.clone()
        };
        assert!(bright(&ruined) < bright(&first) * 9 / 10);
        let port = Plan {
            water: Some(180),
            docks: 3,
            ..first.clone()
        };
        assert_ne!(
            paint(&port, COARSE).levels[1].2,
            paint(&first, COARSE).levels[1].2
        );
    }
    /// A block that lies well inside the town is the same block in a larger town.
    #[test]
    fn a_growing_town_keeps_its_old_streets() {
        for style in Style::ALL {
            for (water, capital) in [(None, false), (Some(180), true)] {
                let old = Plan {
                    water,
                    capital,
                    docks: 2,
                    ..plan(style, 366_000)
                };
                let new = Plan {
                    size: (extent(2_000_000) * 10.0) as i32,
                    ..old.clone()
                };
                let lay = |p: &Plan| {
                    let mut town = Town::new(p);
                    town.build();
                    (town.blocks(), town.squares, town.water)
                };
                let (before, after) = (lay(&old), lay(&new));
                assert_eq!((&before.1, before.2), (&after.1, after.2), "{style:?}");
                assert!(after.0.len() > before.0.len() * 3 / 2, "{style:?}");
                for block in &before.0 {
                    assert!(after.0.contains(block), "{style:?}");
                }
            }
        }
    }
}
