//! The people at the top: a card for a head of government, who could follow them, and a
//! struggle for power while it lasts.
use super::*;

fn trait_look(t: LeaderTrait) -> (&'static str, Color32) {
    match t {
        LeaderTrait::Proud => ("crown_simple", BRASS_BRIGHT),
        LeaderTrait::Cautious => ("shield", INFO),
        LeaderTrait::Bold => ("lightning", WARN),
        LeaderTrait::Vengeful => ("sword", BAD),
        LeaderTrait::Forgiving => ("hand_heart", GOOD),
        LeaderTrait::Dealmaker => ("handshake", GOOD),
        LeaderTrait::Principled => ("scales", INFO),
        LeaderTrait::Suspicious => ("eye", WARN),
    }
}
/// One chip for each trait; what to expect stands in the tip.
pub(crate) fn trait_chips(ui: &mut Ui, traits: &[LeaderTrait]) {
    for t in traits {
        let (icon, color) = trait_look(*t);
        chip(ui, icon, t.label(), color).on_hover_text(t.note());
    }
}
/// "47 years old · in office since 2 May 1997" and how they got there.
fn career(world: &World, l: &Leader) -> String {
    let mut parts = vec![];
    if let Some(age) = world.leader_age(l) {
        parts.push(format!("{age} years old"));
    }
    if l.came != Arrival::Opening {
        parts.push(format!("in office since {}", short_date(l.since)));
        parts.push(lower_first(l.came.label()));
    }
    let mut text = parts.join(" · ");
    if let Some(first) = text.get(..1) {
        let first = first.to_uppercase();
        text.replace_range(..1, &first);
    }
    text
}
fn lower_first(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map_or_else(String::new, |c| c.to_lowercase().chain(chars).collect())
}
/// Name, age, temperament and what they feel about the player's country.
pub(crate) fn leader_card(ui: &mut Ui, content: &Content, world: &World, id: &CountryId) {
    let title = world.office_title(content, id);
    let Some(l) = world.leader_of(id) else {
        let (_, who) = government(content, world, id);
        ui.label(RichText::new(who).font(bold(15.0)).color(PARCHMENT));
        note(
            ui,
            "Several people share power here, so no one temperament decides.",
        );
        return;
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(72.0), Sense::hover());
        let color = l.traits.first().map_or(BRASS, |t| trait_look(*t).1);
        faces::leader(ui.ctx(), ui.painter(), rect, world, id, color);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(RichText::new(title).font(body(12.5)).color(MUTED));
            ui.label(
                RichText::new(&l.name)
                    .font(display(22.0))
                    .color(BRASS_BRIGHT),
            );
            let career = career(world, l);
            if !career.is_empty() {
                note(ui, career);
            }
        });
    });
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        trait_chips(ui, &l.traits);
        if l.illness.is_some() {
            chip(ui, "first_aid", "Seriously ill", BAD)
                .on_hover_text("Recovery, resignation or worse: it will be clear within months.");
        }
        if world.struggle_of(id).is_some() {
            chip(ui, "swap", "Struggle for power", BAD)
                .on_hover_text("Nobody is sure who will lead this country next.");
        }
        for (who, warm) in [(&l.warm_to, true), (&l.wary_of, false)] {
            let Some(who) = who else { continue };
            let them = if who == &world.player {
                "you".to_owned()
            } else {
                name_of(content, &who.0)
            };
            let (icon, text, color) = if warm {
                (
                    "handshake",
                    sim_core::with_articles(&format!("Wants a fresh start with {them}")),
                    GOOD,
                )
            } else {
                (
                    "x_circle",
                    sim_core::with_articles(&format!("Has little time for {them}")),
                    BAD,
                )
            };
            chip(ui, icon, &text, color);
        }
    });
    for t in &l.traits {
        note(ui, format!("{}: {}", t.label(), t.note()));
    }
}
/// What the leader has to say about your conduct, in their words.
pub(crate) fn letter_words(ui: &mut Ui, world: &World, from: &CountryId) {
    let Some(line) = world.letter_line(from, &world.player) else {
        return;
    };
    let good = world
        .recalls(from, &world.player)
        .is_some_and(|r| r.left > 0);
    let color = if good { GOOD } else { WARN };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let (mark, _) = ui.allocate_exact_size(Vec2::new(3.0, 20.0), Sense::hover());
        ui.painter().rect_filled(mark, 1.0, color);
        let text = RichText::new(format!("\u{201c}{line}\u{201d}"));
        ui.add(egui::Label::new(text.font(body(14.5)).italics().color(PARCHMENT)).wrap());
    });
}
/// Everything they still remember of you, and for how long that kind of deed counts.
pub(crate) fn remembered(ui: &mut Ui, world: &World, them: &CountryId) {
    let list = world.deeds_remembered(them, &world.player);
    if list.is_empty() {
        note(ui, "Nothing you did is on their mind.");
    }
    for r in list.iter().take(5) {
        let color = if r.left > 0 { GOOD } else { BAD };
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(&r.words).font(body(14.0)).color(PARCHMENT));
            ui.label(
                RichText::new(theme::signed(i64::from(r.left)))
                    .font(bold(14.0))
                    .color(color),
            );
        });
        note(
            ui,
            format!("{} · {}", theme::long_date(r.day), r.depth.label()),
        );
    }
}
/// The people who might take over, with their temperament, so that an election abroad can
/// be judged before it is held.
pub(crate) fn who_next(ui: &mut Ui, content: &Content, world: &World, id: &CountryId) {
    let list = world.prospects(content, id);
    if list.is_empty() {
        if world.crowned(content, id) {
            note(
                ui,
                "The crown passes to the first in line, not to the people below.",
            );
        }
        return;
    }
    let vote = world.countries.get(id).and_then(|c| c.next_election);
    if let Some(day) = vote {
        note(ui, format!("Next election by {}.", short_date(day)));
    }
    for p in list {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
            ui.label(RichText::new(&p.name).font(bold(14.0)).color(PARCHMENT));
            ui.label(RichText::new(&p.role).font(body(13.0)).color(MUTED));
            trait_chips(ui, &p.traits);
        });
    }
}
/// The contest inside a ruling circle, with a button behind each claimant.
pub(crate) fn struggle(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let me = &world.player;
    let s = world.struggle_of(me)?;
    let mut outcome = None;
    theme::section(ui, "Struggle for power");
    note(
        ui,
        format!(
            "No heir was agreed. The ruling circle decides in {}. You go on governing through whoever wins.",
            span(days_left(world, s.until))
        ),
    );
    let odds = world.struggle_odds(me);
    for (i, c) in s.claimants.iter().enumerate() {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
            ui.label(RichText::new(&c.name).font(bold(15.0)).color(BRASS_BRIGHT));
            let place = if i == 0 {
                "holds the office"
            } else {
                "claimant"
            };
            ui.label(
                RichText::new(format!("{place} · {}% likely", odds[i]))
                    .font(body(13.0))
                    .color(MUTED),
            );
            trait_chips(ui, &world.traits_of(content, me, &c.name));
        });
        if s.backed == Some(i) {
            note(ui, "Your government stands behind them.");
        } else if s.backed.is_none() {
            let action = StrategyAction::Leader(LeaderOrder::Back { claimant: i });
            let label = format!("Back {}", c.name);
            outcome =
                order_button(ui, content, world, action, &label, "hand_fist").or(outcome.take());
        }
        ui.add_space(3.0);
    }
    outcome
}

/// Stepping down: what it would change, and who the player would be the day after.
pub(crate) fn step_down(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let me = &world.player;
    let l = world.leader_of(me)?;
    let voted = (world.politics_of(me)).is_some_and(|p| p.regime.competitive());
    let mut outcome = None;
    theme::section(ui, "Step down");
    theme::card(ui, |ui| {
        let f = world.farewell(content);
        let advice = match (&f.flight, f.relief) {
            (Some(why), _) => format!("Leaving {why} would look like flight."),
            (None, (a, u)) if a + u >= 8 => {
                format!(
                    "Much of the anger is about {}. It would leave with them.",
                    l.name
                )
            }
            _ => "Nothing would be calmer for it today.".to_owned(),
        };
        note(
            ui,
            format!("You stay with your country and go on as the next leader. {advice}"),
        );
        if let Some(next) = world.next_leader(content) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(46.0), Sense::hover());
                faces::portrait(ui.painter(), rect, &next.name, &me.0, BRASS);
                ui.vertical(|ui| {
                    ui.label(RichText::new(&next.name).font(bold(15.0)).color(PARCHMENT));
                    ui.label(RichText::new(&next.role).font(body(13.0)).color(MUTED));
                    ui.horizontal_wrapped(|ui| trait_chips(ui, &next.traits));
                });
            });
        }
        if let Some(text) = world.next_monarch(content) {
            note(ui, format!("{text}."));
        }
        let ways = [
            (
                WayOut::Succession,
                if voted {
                    "Let the party choose"
                } else {
                    "Hand over power"
                },
            ),
            (WayOut::Voters, "Resign and call a vote"),
        ];
        for (exit, label) in ways
            .into_iter()
            .filter(|w| voted || w.0 == WayOut::Succession)
        {
            let action = StrategyAction::Leader(LeaderOrder::Resign { exit });
            let warning = format!(
                "{} leaves office tomorrow. This cannot be taken back.",
                l.name
            );
            outcome =
                confirm_order_button(ui, content, world, action, label, "door_open", &warning)
                    .or(outcome.take());
        }
    });
    outcome
}
