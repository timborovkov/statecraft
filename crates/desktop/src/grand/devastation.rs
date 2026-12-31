//! Lasting damage: a part of the page of a province, the map mode and its notes.
use super::lens::{QUIET, Shade};
use super::shocks::fact;
use super::*;
use sim_core::{DEVASTATED, ProvinceOrder, REBUILD_FROM, months_text};
use std::collections::BTreeMap;

fn percent(v: i32) -> String {
    format!("{}%", (v + 5) / 10)
}
fn word(level: i32) -> &'static str {
    match level {
        ..=19 => "Hardly damaged",
        20..=99 => "Damaged",
        100..=249 => "Badly damaged",
        250..=499 => "Devastated",
        _ => "In ruins",
    }
}
/// The level, what caused it, what it costs, and the order to rebuild.
pub(super) fn section(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    province: &str,
) -> Option<Outcome> {
    let state = state(world)?;
    let level = world.devastation(province);
    let causes = world.devastation_causes(province);
    if level < 5 && causes.is_empty() {
        return None;
    }
    let book = state.devastation.get(province);
    theme::section(ui, "Devastation");
    theme::meter(
        ui,
        level as f32 / 1000.0,
        color(level),
        &format!("{}: {}", percent(level), word(level).to_lowercase()),
    )
    .on_hover_text(
        "Lasting damage to homes, plants and services. It stays after the fighting or the disaster is over.",
    );
    for (why, part) in book.iter().flat_map(|d| &d.parts) {
        fact(ui, why.label(), &percent(*part), MUTED);
    }
    for (label, v) in [
        ("Output lost", world.devastation_idle(province)),
        ("Fewer births", world.devastation_births(province)),
    ] {
        if v >= 5 {
            fact(ui, label, &percent(v), BAD);
        }
    }
    if let Some((why, step, _)) = causes.first() {
        let words = format!(
            "{} adds up to {}.{} points a month. Nothing heals until it ends.",
            why.label(),
            step / 10,
            step % 10
        );
        note(ui, words);
        return None;
    }
    let holder = state.province_holder(province);
    // Whoever lost the province pays no longer.
    let payer = (book.and_then(|d| d.payer.as_ref())).filter(|p| holder == Some(p.0.as_str()));
    let months = world.devastation_months(province, payer.is_some());
    fact(ui, "Healed in about", &months_text(months), PARCHMENT);
    if holder != Some(world.player.0.as_str()) || (payer.is_none() && level < REBUILD_FROM) {
        return None;
    }
    let price = world.rebuild_price(content, province, payer.unwrap_or(&world.player));
    let mut words = format!("Rebuilding costs {} a month", money_text(price));
    if payer.is_none() {
        let paid = months_text(world.devastation_months(province, true));
        words += &format!(" and takes about {paid}");
    }
    note(ui, words + ".");
    let on = payer.is_none();
    let action = StrategyAction::Province(ProvinceOrder::Rebuild {
        province: province.into(),
        on,
    });
    let label = if on {
        "Pay to rebuild"
    } else {
        "Stop rebuilding"
    };
    order_button(ui, content, world, action, label, "hammer")
}
pub(super) fn map_notes(world: &World, id: &str) -> Vec<(&'static str, String, Color32)> {
    match world.devastation(id) {
        ..=19 => vec![],
        v => vec![(
            "house",
            format!("Devastation {}: {}", percent(v), word(v).to_lowercase()),
            if v >= DEVASTATED { BAD } else { WARN },
        )],
    }
}

// ---- Map ---------------------------------------------------------------------

fn color(level: i32) -> Color32 {
    const STEPS: [(i32, Color32); 5] = [
        (500, Color32::from_rgb(120, 22, 26)),
        (250, Color32::from_rgb(178, 52, 40)),
        (100, Color32::from_rgb(208, 112, 52)),
        (20, Color32::from_rgb(214, 172, 92)),
        (0, Color32::from_rgb(92, 122, 104)),
    ];
    (STEPS.iter())
        .find(|(from, _)| level >= *from)
        .map_or(QUIET, |s| s.1)
}
pub(super) fn fills(world: &World) -> BTreeMap<&'static str, Color32> {
    (province_profiles().iter())
        .map(|p| (p.id.as_str(), color(world.devastation(&p.id))))
        .collect()
}
/// A country as a whole: its worst province.
fn worst<'a>(world: &'a World, code: &'a str) -> Option<(&'a str, i32)> {
    (state(world)?.provinces_of(code))
        .map(|(p, _)| (p, world.devastation(p)))
        .max_by_key(|p| p.1)
}
/// Smaller maps paint a whole country: its average, weighted by people.
fn average(world: &World, code: &str) -> Option<i32> {
    let (mut sum, mut people) = (0, 0);
    for (p, _) in state(world)?.provinces_of(code) {
        let weight = province_profile(p).map_or(1, |x| x.people.max(1));
        sum += world.devastation(p) * weight;
        people += weight;
    }
    (people > 0).then(|| sum / people)
}
pub(super) fn shade(world: &World, code: &str) -> Option<Shade> {
    let level = match state(world)?.province(code) {
        Some(_) => world.devastation(code),
        None => average(world, code)?,
    };
    Some(Shade::plain(color(level)))
}
pub(super) fn legend() -> Vec<(Color32, String)> {
    [
        (500, "50% or more"),
        (250, "from 25%"),
        (100, "from 10%"),
        (20, "from 2%"),
        (0, "below 2%"),
    ]
    .map(|(v, from)| (color(v), format!("{}: {from}", word(v))))
    .to_vec()
}
pub(super) fn hint(content: &Content, world: &World, code: &str) -> Option<String> {
    if state(world)?.province(code).is_some() {
        // Damaged places say so in every mode, among their other notes.
        let whole = map_notes(world, code).is_empty();
        return whole.then(|| match world.devastation(code) {
            ..=4 => "No lasting damage".into(),
            v => format!("Devastation {}: {}", percent(v), word(v).to_lowercase()),
        });
    }
    let (place, v) = worst(world, code)?;
    Some(if v < 5 {
        "No lasting damage".into()
    } else {
        format!(
            "Worst: {}, {}",
            world.province_name(content, place),
            percent(v)
        )
    })
}
/// The player's damaged provinces, worst first.
fn own(world: &World) -> Vec<(&str, i32)> {
    let Some(state) = state(world) else {
        return vec![];
    };
    let mut out: Vec<_> = (state.devastation.iter())
        .map(|(p, d)| (p.as_str(), d.level()))
        .filter(|(p, v)| {
            *v >= REBUILD_FROM && state.province_holder(p) == Some(world.player.0.as_str())
        })
        .collect();
    out.sort_by_key(|(_, v)| std::cmp::Reverse(*v));
    out
}
/// The worst places at home, each a way to its page. A state that is one province has no
/// such page, so its damage and the order to rebuild stand here.
pub(super) fn own_places(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let mut outcome = None;
    for (place, level) in own(world).into_iter().take(4) {
        if province_profile(place).is_none() {
            outcome = section(ui, content, world, place).or(outcome);
            continue;
        }
        let name = world.province_name(content, place);
        let label = format!("{name}: {} {}", percent(level), word(level).to_lowercase());
        let button = order_response(ui, &label, "house", &Ok(Quote::default()), Tone::Plain);
        if button.clicked() {
            outcome = Some(Outcome::SelectProvince(place.into()));
        }
    }
    outcome
}
#[cfg(test)]
mod tests;
