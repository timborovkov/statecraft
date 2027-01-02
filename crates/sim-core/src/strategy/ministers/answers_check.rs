//! What the cabinet puts on the desk, checked like every other choice: see
//! `strategy/tradeoffs.rs`.
use super::super::tradeoffs::{Answer, Part, Question, of_effect, part, weigh};
use super::proposals::PLANS;
use super::*;

/// The plans that fit the country the player leads in `w`.
pub(in crate::strategy) fn plans_of(w: &World, content: &Content) -> Vec<Question> {
    let whole = |list: Vec<Effect>| -> Vec<Part> {
        let parts = list.iter().map(|e| of_effect(e.kind, e.amount, e.days));
        parts.collect()
    };
    let feels = |by: i32, critic: i32| {
        [
            part("loyalty of one", by, 3),
            part("loyalty of one", critic, 3),
        ]
    };
    let answer = |label: &str, mut sure: Vec<Part>, feels: [Part; 2], price: Vec<Part>| {
        sure.extend(feels);
        sure.retain(|p| p.amount != 0);
        Answer {
            label: label.into(),
            sure,
            price,
            ..Answer::default()
        }
    };
    (PLANS.iter())
        .filter(|p| w.plan_fits(content, p.fits) && w.plan_matters(content, p))
        .map(|p| {
            for half in [false, true] {
                // A plan has a price of its own, whatever the colleagues feel about it.
                let hurts = whole(p.effects(half)).iter().any(|p| p.amount < 0);
                assert!(hurts, "{} is free (half: {half})", p.title);
            }
            Question {
                name: p.title.into(),
                answers: vec![
                    answer("Agree", whole(p.effects(false)), feels(10, -7), vec![]),
                    answer(
                        "Make them meet halfway",
                        whole(p.effects(true)),
                        feels(2, -3),
                        vec![part("influence", -8, 5)],
                    ),
                    answer("Refuse", vec![], feels(-10, 4), vec![]),
                ],
            }
        })
        .collect()
}
/// What an answer really changes: seven loyalties, influence, approval, legitimacy, whether
/// the minister is still there and whether they are an enemy now. Higher is better.
fn measured(content: &Content, w: &World, event: &str, option: usize) -> [i32; 12] {
    let me = w.player.clone();
    let price = w.cabinet_card_terms(content, event, option).unwrap();
    let mut after = w.clone();
    after.resolve_cabinet(content, event, option, false);
    let mut out = [0; 12];
    for (i, post) in Post::ALL.iter().enumerate() {
        let (a, b) = (w.minister(*post).unwrap(), after.minister(*post).unwrap());
        // Somebody new at the desk feels nothing yet about the old quarrel.
        if a.name == b.name {
            out[i] = b.loyalty - a.loyalty;
        } else {
            out[10] = -1;
        }
    }
    let legitimacy = |w: &World| -> i32 { w.legitimacy_reasons(&me).iter().map(|(_, v)| v).sum() };
    let enemies = |w: &World| {
        let former = &w.cabinet_table().unwrap().former;
        former.iter().filter(|f| f.fate == Fate::Rebel).count() as i32
    };
    out[7] = -price.influence;
    out[8] = after.countries[&me].approval - w.countries[&me].approval;
    out[9] = legitimacy(&after) - legitimacy(w);
    out[11] = enemies(w) - enemies(&after);
    out
}
#[test]
fn no_matter_at_the_table_has_a_free_or_a_perfect_answer() {
    let content = Content::grand_strategy_world().unwrap();
    for c in content.countries.iter().step_by(7) {
        let mut w = World::new(&content, c.id.clone(), 4).unwrap();
        w.countries.get_mut(&c.id).unwrap().approval = 50;
        for ambition in [20, 80] {
            for m in &mut w.table_mut().ministers {
                (m.loyalty, m.ambition, m.acting) = (40, ambition, false);
            }
            for event in ["cabinet:rift:0:1", "cabinet:leak:3", "cabinet:leaving:4"] {
                let card = w.cabinet_card(&content, event).unwrap();
                let here = format!("{} {}", c.id.0, card.title);
                assert_eq!(
                    card.options.iter().filter(|o| o.silent).count(),
                    1,
                    "{here}"
                );
                let answers = card.options.iter().map(|o| {
                    let mut results = vec![measured(&content, &w, event, o.index)];
                    // A search can also end the other way: then everybody resents it.
                    if let Some(odds) = &o.odds {
                        let e = &odds.estimate;
                        let said = format!("{} {} {}", e.hope, e.fear, e.because);
                        assert!(
                            !said.contains(|c: char| c.is_ascii_digit()),
                            "{here}: {said}"
                        );
                        assert!(e.fear != "Nothing would come of it.", "{here}");
                        for day in 1..60 {
                            let mut later = w.clone();
                            later.day = CampaignDay::new(w.day.units() + day);
                            results.push(measured(&content, &later, event, o.index));
                        }
                        results.dedup();
                        assert!(results.len() > 1, "{here}: always the same end");
                    }
                    (o.label.as_str(), results)
                });
                weigh(&here, answers.collect());
            }
        }
    }
}
