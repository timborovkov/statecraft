//! What the government has given its word on, how it stands and what it could promise.
use super::super::alerts::{Alert, AlertTarget};
use super::super::council::caption;
use super::*;

/// Days before the date from which an unkept promise asks for attention.
const NEAR: u32 = 180;

fn goal_icon(goal: &PromiseGoal) -> &'static str {
    match goal {
        PromiseGoal::Focus(_) => "flag",
        PromiseGoal::Law(_) => "gavel",
        PromiseGoal::Prices(_) => "coins",
        PromiseGoal::Debt(_) => "scales",
        PromiseGoal::Calm(_) => "users_three",
        PromiseGoal::Readiness(_) => "shield",
        PromiseGoal::Peace => "dove",
    }
}
fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters
        .next()
        .map_or(String::new(), |c| c.to_uppercase().chain(letters).collect())
}
fn colour(world: &World, p: &Promise, done: i32) -> Color32 {
    let whole = (p.due.units() - p.made.units()).max(1);
    let gone = (world.day.units() - p.made.units()) * 100 / whole;
    if p.goal == PromiseGoal::Peace || done as u32 + 15 >= gone {
        GOOD
    } else if days_left(world, p.due) > NEAR {
        WARN
    } else {
        BAD
    }
}
pub(super) fn show(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    let open = world.promises_of(me);
    theme::section(
        ui,
        &format!("You gave your word ({} of {MAX_PROMISES})", open.len()),
    );
    if open.is_empty() {
        note(
            ui,
            "No promise is open. A promise helps at once, a kept one earns trust, and a broken one costs more than it ever brought.",
        );
    }
    for promise in open {
        let standing = world.promise_standing(content, promise);
        let color = colour(world, promise, standing.done);
        let title = format!(
            "{}: {}",
            world.promise_audience(content, me, &promise.to),
            promise.goal.words(me)
        );
        banner(ui, goal_icon(&promise.goal), color, &title, |ui| {
            let label = format!(
                "By {}, {} left",
                short_date(promise.due),
                span(days_left(world, promise.due))
            );
            theme::meter(ui, standing.done as f32 / 100.0, color, &label);
            note(ui, format!("{}.", standing.text));
        });
    }
    let pledges = world.own_party(me).map_or(&[][..], |x| &x.pledges);
    for g in pledges {
        let Some(due) = g.due else { continue };
        let title = format!("From the election: pass {}", g.law.label());
        banner(ui, "gavel", WARN, &title, |ui| {
            note(
                ui,
                format!(
                    "By {}, {} left.",
                    short_date(due),
                    span(days_left(world, due))
                ),
            );
        });
    }
    theme::section(ui, "What you could promise");
    let offers = world.promise_offers(content, me);
    let mut last = None;
    for offer in offers {
        if last.as_ref() != Some(&offer.to) {
            caption(ui, &world.promise_audience(content, me, &offer.to));
            if let PromiseTo::Wing(wing) = &offer.to
                && let Some(own) = world.own_party(me)
            {
                let f = own.faction(*wing);
                note(ui, format!("Led by {}, mood {}.", f.leader, f.mood));
            }
            last = Some(offer.to.clone());
        }
        let how_long = if offer.goal == PromiseGoal::Peace {
            "for"
        } else {
            "within"
        };
        let label = format!(
            "{} {how_long} {}",
            capital(&offer.goal.words(me)),
            span(offer.days).replace(".0 years", " years")
        );
        let icon = goal_icon(&offer.goal);
        let action = StrategyAction::Promise {
            to: offer.to,
            goal: offer.goal,
        };
        outcome = order_button(ui, content, world, action, &label, icon).or(outcome);
    }
    outcome
}
/// Promises whose date is near and that are not on their way.
pub(super) fn alerts(content: &Content, world: &World) -> Vec<Alert> {
    let me = &world.player;
    (world.promises_of(me).into_iter())
        .filter(|p| p.goal != PromiseGoal::Peace)
        .filter(|p| days_left(world, p.due) <= NEAR)
        .map(|p| {
            let standing = world.promise_standing(content, p);
            Alert {
                icon: "signature",
                color: if days_left(world, p.due) <= NEAR / 3 {
                    BAD
                } else {
                    WARN
                },
                title: "Your word is at stake".into(),
                text: format!(
                    "{} left to {}. {}.",
                    span(days_left(world, p.due)),
                    p.goal.words(me),
                    standing.text
                ),
                target: AlertTarget::Promises,
            }
        })
        .collect()
}
