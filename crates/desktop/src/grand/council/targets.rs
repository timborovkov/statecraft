//! Whom to press with a demand: the few governments there is a quarrel with, and a search
//! for anyone else.
use super::super::diplomacy::{Kept, found, search};
use super::*;

/// Governments offered without a search.
const LIKELY: usize = 8;

/// A government worth a demand, with the reasons, the strongest first.
pub(in crate::grand) struct Target {
    pub id: CountryId,
    pub why: Vec<String>,
}
/// Whether the rules allow any demand on this government today, whatever it costs.
fn open_to_demands(content: &Content, world: &World, target: &CountryId) -> bool {
    let me = &world.player;
    let demands = world.possible_demands(content, me, target);
    demands.into_iter().any(|demand| {
        let target = target.clone();
        let order = craft(StatecraftOrder::StartCrisis { target, demand });
        world.strategy_terms(content, me, &order).is_ok()
    })
}
/// The governments the player has most to quarrel about with, and why.
pub(in crate::grand) fn likely(content: &Content, world: &World) -> Vec<Target> {
    let (Some(state), Some(rules)) = (state(world), rules(content)) else {
        return vec![];
    };
    let me = &world.player;
    let near = rules.nearby(me);
    let mut list: Vec<(i32, Target)> = (state.nations.keys())
        .filter(|c| *c != me)
        .filter_map(|c| {
            let mut why = world.quarrel_parts(content, me, c);
            let opinion = state.opinion(me, c);
            if opinion <= -8 {
                let text = format!("{} ({opinion})", opinion_word(opinion));
                why.push((text, -opinion / 3));
            }
            if near.contains(c) && !rules.adjacent(me, c) {
                why.push(("Close to your shores".into(), 3));
            }
            why.retain(|(_, v)| *v > 0);
            why.sort_by_key(|(_, v)| std::cmp::Reverse(*v));
            let weight: i32 = why.iter().map(|(_, v)| v).sum();
            let why = why.into_iter().map(|(text, _)| text).collect();
            (weight > 0).then(|| (weight, Target { id: c.clone(), why }))
        })
        .collect();
    list.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.id.cmp(&b.1.id)));
    (list.into_iter().map(|(_, t)| t))
        .filter(|t| open_to_demands(content, world, &t.id))
        .take(LIKELY)
        .collect()
}

#[derive(Default)]
pub(super) struct Targets {
    chosen: Option<CountryId>,
    query: String,
    likely: Kept<Vec<Target>>,
}
impl Targets {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
    ) -> Option<Outcome> {
        let likely = self.likely.get(world, || likely(content, world));
        search(ui, &mut self.query);
        let searched = !self.query.trim().is_empty();
        let rows: Vec<(CountryId, String, String)> = if searched {
            let named = state.nations.keys().filter(|c| **c != world.player);
            named
                .filter(|c| found(content, &self.query, c))
                .take(LIKELY)
                .map(|c| {
                    let v = state.opinion(&world.player, c);
                    let word = format!("{} ({})", opinion_word(v), theme::signed(v.into()));
                    (c.clone(), word.clone(), word)
                })
                .collect()
        } else {
            let line = |t: &Target| {
                let short = t.why.iter().take(2).cloned().collect::<Vec<_>>();
                (t.id.clone(), short.join(" · "), t.why.join("\n"))
            };
            likely.iter().map(line).collect()
        };
        if rows.is_empty() {
            note(
                ui,
                if searched {
                    "No country has this name."
                } else {
                    "You have no quarrel with anyone today. Search for a country to press it all the same."
                },
            );
        }
        let mut outcome = None;
        for (id, why, tip) in rows {
            let marked = self.chosen.as_ref() == Some(&id);
            if target_row(ui, content, &id, &why, marked)
                .on_hover_text(tip)
                .clicked()
            {
                self.chosen = (!marked).then(|| id.clone());
            }
            // The demands open under the government they are for.
            if self.chosen.as_ref() == Some(&id) {
                ui.indent(("demands", &id.0), |ui| {
                    outcome = demands(ui, content, world, &id).or(outcome.take());
                });
            }
        }
        outcome
    }
}
fn target_row(ui: &mut Ui, content: &Content, id: &CountryId, why: &str, marked: bool) -> Response {
    let name = name_of(content, &id.0);
    let (rect, response) = row(ui, 32.0, &name, marked);
    let p = ui.painter();
    let y = rect.center().y;
    let flag = Rect::from_center_size(Pos2::new(rect.left() + 26.0, y), Vec2::new(30.0, 21.0));
    paint_flag(ui.ctx(), p, flag, &id.0);
    let left = flag.right() + 10.0;
    let room = (rect.width() * 0.34).clamp(100.0, 190.0);
    let end = Pos2::new(rect.right() - 14.0, y);
    let caret = if marked { "caret_down" } else { "caret_right" };
    glyph(p, end, caret, 12.0, BRASS);
    line(
        p,
        Pos2::new(left, y),
        Align2::LEFT_CENTER,
        &name,
        bold(14.5),
        PARCHMENT,
        room,
    );
    line(
        p,
        Pos2::new(left + room + 10.0, y),
        Align2::LEFT_CENTER,
        why,
        body(13.0),
        MUTED,
        end.x - left - room - 24.0,
    );
    response
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::{context, expect, input, panel, press, texts};
    use super::*;

    #[test]
    fn a_few_governments_are_offered_and_each_has_a_reason() {
        let content = Content::grand_strategy_world().unwrap();
        for player in ["FJI", "PRY", "ETH", "CHN", "USA", "CUB", "UKR"] {
            let world = World::new(&content, id(player), 3).unwrap();
            let list = likely(&content, &world);
            assert!(
                (1..=LIKELY).contains(&list.len()),
                "{player}: {}",
                list.len()
            );
            for target in &list {
                assert!(!target.why.is_empty(), "{player}: {:?}", target.id);
                assert!(open_to_demands(&content, &world, &target.id));
                assert!(!state(&world).unwrap().at_war(&world.player, &target.id));
            }
        }
    }
    #[test]
    fn the_demands_open_under_the_government_that_was_clicked() {
        let content = Content::grand_strategy_world().unwrap();
        let world = World::new(&content, id("CUB"), 3).unwrap();
        let list = likely(&content, &world);
        let [first, second, ..] = &list[..] else {
            panic!("Cuba has two quarrels at the start")
        };
        let (first, second) = (
            name_of(&content, &first.id.0),
            name_of(&content, &second.id.0),
        );
        let ctx = context();
        let mut targets = Targets::default();
        let mut frame = |events| {
            let output = crate::testing::frame(&ctx, input(560.0, 3000.0, events), |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    targets.show(ui, &content, &world, state(&world).unwrap());
                });
            });
            texts(&output)
        };
        let at = |found: &[(String, Rect)], name: &str| {
            let hit = found.iter().find(|(t, _)| t == name);
            hit.unwrap_or_else(|| panic!("no {name}")).1.center()
        };
        frame(vec![]);
        let before = frame(vec![]);
        let spot = at(&before, &first);
        frame(press(spot, true));
        frame(press(spot, false));
        let after = frame(vec![]);
        let between = after.iter().filter(|(_, r)| {
            r.top() > at(&after, &first).y + 16.0 && r.bottom() < at(&after, &second).y - 16.0
        });
        assert!(between.count() > 2, "{after:?}");
        assert!(after.len() > before.len());
    }
    #[test]
    fn a_search_reaches_a_government_without_a_quarrel() {
        let content = Content::grand_strategy_world().unwrap();
        let world = World::new(&content, id("FJI"), 3).unwrap();
        let mut targets = Targets {
            query: "parag".into(),
            ..Default::default()
        };
        let words = panel(420.0, |ui| {
            targets.show(ui, &content, &world, state(&world).unwrap());
        });
        expect(&words, &["Paraguay"]);
    }
}
