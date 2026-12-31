//! Drawn portraits. The same person always has the same face, and it ages with them.
//!
//! Invented people get a face from their name and country. Real heads of government are
//! drawn only where their look is written down here, as a plain stylised sketch: hair,
//! glasses, moustache and dress as widely seen around 2000. Nobody else's face is made up:
//! a real person without an entry is shown by the flag of their country.
use super::*;
use egui::epaint::EllipseShape;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Hair {
    Short,
    Swept,
    Curly,
    Long,
    Receding,
    /// Covered by a head cloth or a turban.
    Cloth,
    Turban,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Beard {
    None,
    Moustache,
    Full,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Dress {
    Suit,
    Uniform,
    Robe,
    Collar,
}
#[derive(Clone, Copy, PartialEq, Debug)]
struct Look {
    /// 0 light to 5 dark.
    skin: u8,
    hair: Hair,
    color: Color32,
    beard: Beard,
    glasses: bool,
    dress: Dress,
    /// Years, for lines in the face.
    age: i32,
}
const BLACK: Color32 = Color32::from_rgb(34, 30, 32);
const BROWN: Color32 = Color32::from_rgb(84, 60, 44);
const FAIR: Color32 = Color32::from_rgb(150, 118, 80);
const GREY: Color32 = Color32::from_rgb(138, 138, 142);
const WHITE: Color32 = Color32::from_rgb(214, 212, 208);
const SKIN: [Color32; 6] = [
    Color32::from_rgb(238, 204, 178),
    Color32::from_rgb(224, 184, 150),
    Color32::from_rgb(204, 160, 122),
    Color32::from_rgb(174, 128, 92),
    Color32::from_rgb(134, 94, 68),
    Color32::from_rgb(98, 68, 50),
];
type Known = (&'static str, u8, Hair, Color32, Beard, bool, Dress);
/// Real people, by what anybody would recognise them by.
const KNOWN: &[Known] = &[
    (
        "Tony Blair",
        0,
        Hair::Short,
        BROWN,
        Beard::None,
        false,
        Dress::Suit,
    ),
    (
        "Bill Clinton",
        0,
        Hair::Swept,
        GREY,
        Beard::None,
        false,
        Dress::Suit,
    ),
    (
        "Lionel Jospin",
        0,
        Hair::Curly,
        WHITE,
        Beard::None,
        true,
        Dress::Suit,
    ),
    (
        "Gerhard Schröder",
        0,
        Hair::Short,
        BROWN,
        Beard::None,
        false,
        Dress::Suit,
    ),
    (
        "Bertie Ahern",
        0,
        Hair::Short,
        GREY,
        Beard::None,
        false,
        Dress::Suit,
    ),
    (
        "José María Aznar",
        1,
        Hair::Short,
        BLACK,
        Beard::Moustache,
        false,
        Dress::Suit,
    ),
    (
        "Massimo D'Alema",
        1,
        Hair::Short,
        GREY,
        Beard::Moustache,
        false,
        Dress::Suit,
    ),
    (
        "Wim Kok",
        0,
        Hair::Short,
        GREY,
        Beard::None,
        false,
        Dress::Suit,
    ),
    (
        "Guy Verhofstadt",
        0,
        Hair::Swept,
        BROWN,
        Beard::None,
        false,
        Dress::Suit,
    ),
    (
        "Vladimir Putin",
        0,
        Hair::Receding,
        FAIR,
        Beard::None,
        false,
        Dress::Suit,
    ),
    (
        "Jiang Zemin",
        1,
        Hair::Swept,
        BLACK,
        Beard::None,
        true,
        Dress::Suit,
    ),
    (
        "Atal Bihari Vajpayee",
        2,
        Hair::Swept,
        WHITE,
        Beard::None,
        false,
        Dress::Collar,
    ),
    (
        "Keizō Obuchi",
        1,
        Hair::Short,
        BLACK,
        Beard::None,
        true,
        Dress::Suit,
    ),
    (
        "Jean Chrétien",
        0,
        Hair::Short,
        GREY,
        Beard::None,
        false,
        Dress::Suit,
    ),
    (
        "John Howard",
        0,
        Hair::Receding,
        GREY,
        Beard::None,
        true,
        Dress::Suit,
    ),
    (
        "Fernando de la Rúa",
        1,
        Hair::Swept,
        GREY,
        Beard::None,
        false,
        Dress::Suit,
    ),
    (
        "Thabo Mbeki",
        4,
        Hair::Short,
        GREY,
        Beard::Full,
        false,
        Dress::Suit,
    ),
    (
        "Robert Mugabe",
        5,
        Hair::Receding,
        BLACK,
        Beard::Moustache,
        true,
        Dress::Suit,
    ),
    (
        "Saddam Hussein",
        2,
        Hair::Short,
        BLACK,
        Beard::Moustache,
        false,
        Dress::Uniform,
    ),
    (
        "Slobodan Milošević",
        0,
        Hair::Swept,
        WHITE,
        Beard::None,
        false,
        Dress::Suit,
    ),
    (
        "Muammar Gaddafi",
        3,
        Hair::Curly,
        BLACK,
        Beard::None,
        false,
        Dress::Robe,
    ),
    (
        "Ali Khamenei",
        1,
        Hair::Turban,
        BLACK,
        Beard::Full,
        true,
        Dress::Robe,
    ),
    (
        "Hosni Mubarak",
        2,
        Hair::Swept,
        BLACK,
        Beard::None,
        false,
        Dress::Suit,
    ),
    (
        "Fahd bin Abdulaziz",
        2,
        Hair::Cloth,
        BLACK,
        Beard::Moustache,
        false,
        Dress::Robe,
    ),
    (
        "Bülent Ecevit",
        1,
        Hair::Swept,
        BLACK,
        Beard::Moustache,
        false,
        Dress::Suit,
    ),
    (
        "Pervez Musharraf",
        2,
        Hair::Short,
        BLACK,
        Beard::None,
        true,
        Dress::Uniform,
    ),
];
fn hash(text: &str) -> u32 {
    text.bytes().fold(2_166_136_261_u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(16_777_619)
    })
}
/// Lightest and darkest skin drawn for invented people of one family of peoples. Every range
/// is wide, because every people is mixed.
fn tones(kin: &str) -> (u8, u8) {
    match kin {
        "british" | "irish" | "german" | "nordic" | "netherlandic" | "french" | "baltic"
        | "finnic" | "west_slavic" | "east_slavic" | "south_slavic" | "magyar" | "albanian"
        | "eastern_romance" | "oceanian_european" | "other_european" => (0, 1),
        "chinese" | "japanese" | "korean" | "mongolic" | "iberian" | "italian" | "greek"
        | "jewish" | "armenian" | "caucasian" | "tatar" | "turkic_central" => (0, 2),
        "north_american" | "brazilian" => (0, 5),
        "igbo" | "yoruba" | "hausa" | "fulani" | "kwa" | "mande" | "gur" | "kru" | "mel"
        | "krio" | "kongo" | "nguni" | "shona" | "sotho_tswana" | "nilotic" | "nubian"
        | "saharan" | "senegambian" | "chadic" | "central_sudanic" | "ubangian" | "omotic"
        | "cushitic" | "habesha" | "other_african" | "west_indian" | "french_caribbean"
        | "surinamese" | "melanesian" | "aboriginal" => (3, 5),
        _ if kin.ends_with("_bantu") => (3, 5),
        "north_indian" | "western_indian" | "eastern_indian" | "dravidian" | "adivasi"
        | "sinhalese" | "indo_diaspora" | "rohingya" | "malay" | "filipino" | "austroasiatic"
        | "burmese" | "timorese" | "polynesian" | "micronesian" | "malagasy" | "nile_arab" => {
            (2, 4)
        }
        _ => (1, 3),
    }
}
/// The family of peoples an invented person comes from: drawn from the mix of the country in
/// 2000, so that a cabinet looks like the place it governs.
fn origin(home: &str, h: u32) -> &'static str {
    let all: i64 = peoples_in_2000(home).map(|(_, share)| share).sum();
    let mut left = i64::from(h % 9973) * all / 9973;
    for (people, share) in peoples_in_2000(home) {
        left -= share;
        if left < 0 {
            return &people.profile().kin;
        }
    }
    ""
}
/// Hair turns grey at an age of its own for everybody.
fn aged(natural: Color32, h: u32, age: i32) -> Color32 {
    let start = 42 + (h >> 20) as i32 % 16;
    let grey = ((age - start) as f32 / 14.0).clamp(0.0, 1.0);
    let white = ((age - start - 14) as f32 / 16.0).clamp(0.0, 1.0);
    natural
        .lerp_to_gamma(GREY, grey)
        .lerp_to_gamma(WHITE, white)
}
/// Someone the game made up. No beards: the name may be a woman's or a man's.
fn made_up(name: &str, home: &str, age: Option<i32>, uniform: bool) -> Look {
    let h = hash(name);
    let (light, dark) = tones(origin(home, h));
    let skin = light + ((h >> 3) % u32::from(dark - light + 1)) as u8;
    let age = age.unwrap_or(40 + ((h >> 14) % 26) as i32);
    let natural = match (h >> 7) % 5 {
        0 if skin == 0 => FAIR,
        1 | 2 if skin <= 2 => BROWN,
        _ => BLACK,
    };
    Look {
        skin,
        hair: [Hair::Short, Hair::Swept, Hair::Curly, Hair::Long][(h >> 10) as usize % 4],
        color: aged(natural, h, age),
        beard: Beard::None,
        glasses: (h >> 17).is_multiple_of(4) || age > 60 && (h >> 17).is_multiple_of(2),
        dress: if uniform { Dress::Uniform } else { Dress::Suit },
        age,
    }
}
fn known(name: &str, age: Option<i32>) -> Option<Look> {
    let k = KNOWN.iter().find(|k| k.0 == name)?;
    Some(Look {
        skin: k.1,
        hair: k.2,
        color: k.3,
        beard: k.4,
        glasses: k.5,
        dress: k.6,
        age: age.unwrap_or(55),
    })
}
/// A portrait of anybody in the domestic life of `home`.
pub(super) fn portrait(p: &Painter, rect: Rect, name: &str, home: &str, color: Color32) {
    let look = known(name, None).unwrap_or_else(|| made_up(name, home, None, false));
    draw(p, rect, &look, color);
}
/// The look of a head of government; nothing for a real person nobody has drawn.
fn look_of(world: &World, id: &CountryId) -> Option<Look> {
    let l = world.leader_of(id)?;
    let age = world.leader_age(l);
    // The winners of the elections of 1999 are real as well.
    let real = l.came == Arrival::Opening
        || ["Alfonso Portillo", "Jorge Batlle"].contains(&l.name.as_str());
    known(&l.name, age).or_else(|| {
        let uniform = (world.politics_of(id)).is_some_and(|x| x.regime == Regime::Military);
        (!real).then(|| made_up(&l.name, &id.0, age, uniform))
    })
}
pub(super) fn drawn(world: &World, id: &CountryId) -> bool {
    look_of(world, id).is_some()
}
/// The face of a head of government, or the flag where a real one has no picture.
pub(super) fn leader(
    ctx: &egui::Context,
    p: &Painter,
    rect: Rect,
    world: &World,
    id: &CountryId,
    color: Color32,
) {
    match look_of(world, id) {
        Some(look) => draw(p, rect, &look, color),
        None => {
            theme::plate(p, rect);
            paint_flag(ctx, p, flag_in(rect), &id.0);
        }
    }
}
fn flag_in(rect: Rect) -> Rect {
    let wide = rect.width() * 0.78;
    Rect::from_center_size(rect.center(), Vec2::new(wide, wide * 0.75))
}
fn oval(p: &Painter, at: Pos2, size: Vec2, color: Color32) {
    p.add(EllipseShape::filled(at, size, color));
}
fn draw(p: &Painter, rect: Rect, look: &Look, color: Color32) {
    let c = rect.center();
    let r = rect.width() / 2.0;
    let at = |x: f32, y: f32| c + Vec2::new(x, y) * r;
    p.circle_filled(c, r, color.lerp_to_gamma(INK, 0.62));
    // Square corners would show outside the ring; everything below stays inside it.
    let clip = p.with_clip_rect(rect.shrink(r * 0.06));
    let skin = SKIN[usize::from(look.skin.min(5))];
    let shade = skin.lerp_to_gamma(INK, 0.22);
    let hair = look.color;
    if look.hair == Hair::Long {
        let back = Rect::from_center_size(at(0.0, 0.10), Vec2::new(0.92, 0.72) * r);
        clip.rect_filled(back, r * 0.26, hair);
    }
    if look.hair == Hair::Cloth {
        let back = Rect::from_center_size(at(0.0, 0.14), Vec2::new(1.06, 0.92) * r);
        clip.rect_filled(back, r * 0.24, WHITE);
    }
    dress(&clip, &at, r, look, color);
    // Neck, ears and head.
    let neck = Rect::from_center_size(at(0.0, 0.40), Vec2::new(0.26, 0.26) * r);
    clip.rect_filled(neck, r * 0.08, shade);
    for side in [-1.0, 1.0] {
        if !matches!(look.hair, Hair::Long | Hair::Cloth) {
            oval(
                &clip,
                at(side * 0.345, 0.0),
                Vec2::new(0.06, 0.10) * r,
                shade,
            );
        }
    }
    top_of_head(&clip, &at, r, look.hair, hair);
    oval(&clip, at(0.0, 0.0), Vec2::new(0.335, 0.42) * r, skin);
    fringe(&clip, &at, r, look.hair, hair);
    if look.beard == Beard::Full {
        oval(&clip, at(0.0, 0.27), Vec2::new(0.27, 0.20) * r, hair);
        oval(&clip, at(0.0, 0.10), Vec2::new(0.24, 0.13) * r, skin);
    }
    // Lines around the mouth and on the forehead come with the years.
    let thin = (r * 0.028).max(0.6);
    if look.age >= 52 {
        let ink = shade.gamma_multiply(if look.age >= 65 { 0.95 } else { 0.55 });
        for side in [-1.0, 1.0] {
            let fold = [at(side * 0.12, 0.10), at(side * 0.17, 0.22)];
            clip.line_segment(fold, Stroke::new(thin, ink));
        }
        if look.age >= 65 && !matches!(look.hair, Hair::Cloth | Hair::Turban) {
            clip.line_segment([at(-0.14, -0.20), at(0.14, -0.20)], Stroke::new(thin, ink));
        }
    }
    for side in [-1.0, 1.0] {
        clip.circle_filled(at(side * 0.135, -0.03), (r * 0.036).max(0.8), INK);
        let brow = [at(side * 0.07, -0.115), at(side * 0.20, -0.105)];
        clip.line_segment(brow, Stroke::new(thin * 1.4, hair.lerp_to_gamma(INK, 0.25)));
        if look.glasses {
            let frame = Stroke::new((r * 0.035).max(0.7), INK);
            clip.circle_stroke(at(side * 0.135, -0.03), r * 0.105, frame);
        }
    }
    if look.glasses {
        clip.line_segment([at(-0.03, -0.03), at(0.03, -0.03)], Stroke::new(thin, INK));
    }
    clip.line_segment([at(0.0, 0.02), at(0.02, 0.10)], Stroke::new(thin, shade));
    if look.beard != Beard::None {
        oval(&clip, at(0.0, 0.155), Vec2::new(0.13, 0.035) * r, hair);
    }
    let mouth = skin.lerp_to_gamma(Color32::from_rgb(130, 50, 46), 0.55);
    clip.line_segment(
        [at(-0.08, 0.22), at(0.08, 0.22)],
        Stroke::new(thin * 1.5, mouth),
    );
    p.circle_stroke(c, r, Stroke::new((r * 0.08).max(1.0), color));
}
fn dress(p: &Painter, at: &impl Fn(f32, f32) -> Pos2, r: f32, look: &Look, color: Color32) {
    let cloth = match look.dress {
        Dress::Suit => color.lerp_to_gamma(Color32::from_rgb(30, 34, 46), 0.80),
        Dress::Uniform => Color32::from_rgb(82, 88, 60),
        Dress::Robe => Color32::from_rgb(74, 58, 46),
        Dress::Collar => Color32::from_rgb(112, 92, 70),
    };
    oval(p, at(0.0, 0.92), Vec2::new(0.74, 0.50) * r, cloth);
    let flat = |points: Vec<Pos2>, color| {
        p.add(Shape::convex_polygon(points, color, Stroke::NONE));
    };
    match look.dress {
        Dress::Suit => {
            flat(
                vec![at(-0.17, 0.46), at(0.17, 0.46), at(0.0, 0.86)],
                PARCHMENT,
            );
            let tie = color.lerp_to_gamma(INK, 0.15);
            flat(
                vec![
                    at(-0.045, 0.50),
                    at(0.045, 0.50),
                    at(0.055, 0.78),
                    at(-0.055, 0.78),
                ],
                tie,
            );
        }
        Dress::Uniform => {
            flat(
                vec![at(-0.12, 0.47), at(0.12, 0.47), at(0.0, 0.68)],
                PARCHMENT,
            );
            for side in [-1.0, 1.0] {
                let strap = [at(side * 0.36, 0.60), at(side * 0.56, 0.68)];
                p.line_segment(strap, Stroke::new(r * 0.09, BRASS));
            }
            for (i, c) in [BAD, INFO, BRASS].into_iter().enumerate() {
                let x = 0.18 + 0.09 * i as f32;
                p.line_segment([at(x, 0.80), at(x + 0.07, 0.80)], Stroke::new(r * 0.07, c));
            }
        }
        Dress::Robe => {
            flat(vec![at(-0.15, 0.46), at(0.15, 0.46), at(0.0, 0.74)], WHITE);
        }
        Dress::Collar => {
            let band = Rect::from_center_size(at(0.0, 0.50), Vec2::new(0.30, 0.10) * r);
            p.rect_filled(band, r * 0.03, cloth.lerp_to_gamma(PARCHMENT, 0.25));
            p.line_segment([at(0.0, 0.55), at(0.0, 0.96)], Stroke::new(r * 0.03, INK));
        }
    }
}
fn top_of_head(p: &Painter, at: &impl Fn(f32, f32) -> Pos2, r: f32, hair: Hair, color: Color32) {
    match hair {
        Hair::Short | Hair::Receding => {
            oval(p, at(0.0, -0.10), Vec2::new(0.37, 0.38) * r, color);
        }
        Hair::Swept | Hair::Long => oval(p, at(0.0, -0.13), Vec2::new(0.41, 0.41) * r, color),
        Hair::Curly => {
            for i in 0..9 {
                let a = std::f32::consts::PI * i as f32 / 8.0;
                let x = -a.cos() * 0.33;
                p.circle_filled(at(x, -0.12 - a.sin() * 0.27), r * 0.13, color);
            }
        }
        Hair::Cloth | Hair::Turban => {}
    }
}
/// The hairline over the forehead.
fn fringe(p: &Painter, at: &impl Fn(f32, f32) -> Pos2, r: f32, hair: Hair, color: Color32) {
    match hair {
        Hair::Short => {
            oval(p, at(0.0, -0.37), Vec2::new(0.29, 0.12) * r, color);
        }
        Hair::Swept => {
            oval(p, at(-0.06, -0.38), Vec2::new(0.30, 0.13) * r, color);
        }
        Hair::Curly => {
            for x in [-0.20, -0.07, 0.07, 0.20] {
                p.circle_filled(at(x, -0.35), r * 0.10, color);
            }
        }
        Hair::Long => {
            oval(p, at(0.10, -0.33), Vec2::new(0.25, 0.14) * r, color);
            oval(p, at(-0.17, -0.31), Vec2::new(0.14, 0.12) * r, color);
        }
        Hair::Receding => {
            oval(p, at(0.0, -0.43), Vec2::new(0.17, 0.05) * r, color);
        }
        Hair::Cloth => {
            oval(p, at(0.0, -0.33), Vec2::new(0.44, 0.24) * r, WHITE);
            let band = [at(-0.37, -0.27), at(0.37, -0.27)];
            p.line_segment(band, Stroke::new(r * 0.07, BLACK));
        }
        Hair::Turban => {
            oval(p, at(0.0, -0.36), Vec2::new(0.47, 0.25) * r, color);
            let fold = color.lerp_to_gamma(GREY, 0.35);
            p.line_segment(
                [at(-0.36, -0.30), at(0.28, -0.50)],
                Stroke::new(r * 0.03, fold),
            );
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_drawn_person_leads_a_government_in_2000() {
        let content = Content::grand_strategy_world().unwrap();
        let world = World::new(&content, CountryId("GBR".into()), 1).unwrap();
        for k in KNOWN {
            let found = (world.countries.keys())
                .filter_map(|id| world.leader_of(id))
                .any(|l| l.name == k.0);
            assert!(found, "{} is not in office", k.0);
            assert!(known(k.0, None).is_some());
        }
    }
    #[test]
    fn invented_people_look_like_the_country_they_come_from() {
        // Every playable country has peoples to draw from, and nobody a face by chance.
        let mean = |code: &str| {
            let skin = |n: i32| i32::from(made_up(&format!("Person {n}"), code, None, false).skin);
            (0..200).map(skin).sum::<i32>() * 10 / 200
        };
        for c in Content::grand_strategy_world().unwrap().countries {
            let code = &c.id.0;
            assert!(peoples_in_2000(code).next().is_some(), "{code}");
            assert!((0..=50).contains(&mean(code)), "{code}");
        }
        assert!(mean("NGA") > mean("IND") && mean("IND") > mean("JPN"));
        assert!(mean("BRA") > mean("PRT") && mean("ZAF") > mean("NLD"));
    }
    #[test]
    fn a_face_stays_the_same_and_only_the_hair_ages() {
        let young = made_up("Fiona Ashworth", "GBR", Some(40), false);
        let old = made_up("Fiona Ashworth", "GBR", Some(78), false);
        assert_eq!(young, made_up("Fiona Ashworth", "GBR", Some(40), false));
        assert_eq!((young.skin, young.hair), (old.skin, old.hair));
        assert_ne!(young.color, old.color);
        assert!(old.color.r() > GREY.r() && young.color.r() < GREY.r());
    }
}
