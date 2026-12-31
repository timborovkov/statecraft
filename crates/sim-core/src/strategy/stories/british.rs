//! The cards a British government can be shown, for the check in `tradeoffs`.
use super::super::tradeoffs::{Answer, Part, Question, of_effect, of_group, part};
use super::*;

fn of_fx(fx: &Fx) -> Vec<Part> {
    vec![match *fx {
        Fx::Now(kind, v) => of_effect(kind, v, None),
        Fx::For(kind, v, days) => of_effect(kind, v, Some(days)),
        Fx::With("all", v) => part("Opinion", v, 60),
        Fx::With(code, v) | Fx::Trust(code, v) => part(format!("with {code}"), v, 10),
        Fx::Region(region, v) => part(format!("region {region}"), v, 30),
        Fx::Land(code, share, calm) => part(format!("with {code}"), share + calm / 3, 10),
        Fx::Mood(group, v) => of_group(group, v),
        Fx::People(folk, v) => part(format!("people {}", folk.label()), v, 10),
        Fx::Legit(v) => part("Legitimacy", v, 30),
        Fx::Unrest(v) => part("Order", -v, 20),
        Fx::Votes(v) => part("votes", v, 5),
        Fx::Infamy(v) => part("Opinion", -v, 20),
        Fx::Plant(good, v) => part(format!("industry {good:?}"), v, 60),
        Fx::Science(v) => part("science", v, 2),
        Fx::Heat(at, v) => part(format!("dispute {at:?}"), -v, 10),
        Fx::Sanction(code) => part(format!("with {code}"), -30, 10),
        Fx::Relief(code) => part(format!("with {code}"), 20, 10),
        // An elected government has no inner circle and no heir.
        Fx::Loyal(_) | Fx::Heir(_) => return vec![],
    }]
}
fn of_choice(c: &Choice) -> Answer {
    let list = |fx: &[Fx]| -> Vec<Part> { fx.iter().flat_map(of_fx).collect() };
    Answer {
        label: c.label.into(),
        sure: list(c.sure),
        odds: (c.gamble.as_ref()).map(|g| (g.percent, list(g.good), list(g.bad))),
        price: vec![
            of_effect(EffectKind::Influence, -c.influence, None),
            of_effect(EffectKind::Cash, -c.cash, None),
        ],
        closes: false,
    }
}
/// Whether a fact about land, people or the system of rule can ever hold in Britain.
fn may_hold(world: &World, content: &Content, id: &CountryId, fact: If) -> bool {
    match fact {
        If::Ruled(rule) => rule & VOTE != 0,
        If::Among(_) | If::Not(_) | If::Faithful(..) | If::Throne => {
            world.story_fact(content, id, fact)
        }
        If::Over(Gauge::Wealth | Gauge::People | Gauge::Towns | Gauge::Peoples, _)
        | If::Under(Gauge::Wealth | Gauge::People | Gauge::Towns | Gauge::Peoples, _) => {
            world.story_fact(content, id, fact)
        }
        If::No(inner) => match *inner {
            If::Among(_) | If::Not(_) | If::Faithful(..) | If::Throne => {
                world.story_fact(content, id, fact)
            }
            _ => true,
        },
        If::Either(list) => (list.iter()).any(|f| may_hold(world, content, id, *f)),
        If::NoVote | If::Opening => false,
        _ => true,
    }
}
pub(in crate::strategy) fn british_cards() -> Vec<Question> {
    let content = Content::grand_strategy_bundled().unwrap();
    let id = CountryId("GBR".into());
    let world = World::new(&content, id.clone(), 2000).unwrap();
    let mut out = vec![];
    let told = chains().filter(|c| match c.scope {
        Scope::Nation(n) => n == id.0,
        Scope::System(rule) => rule & VOTE != 0,
        Scope::World => true,
    });
    let told = told.filter(|c| (c.cause.iter()).all(|f| may_hold(&world, &content, &id, *f)));
    for chain in told {
        for step in chain.steps {
            let open = step.choices.iter().filter(|c| c.rule & VOTE != 0);
            out.push(Question {
                name: card_key(chain.id, step.id),
                answers: open.map(of_choice).collect(),
            });
        }
    }
    for e in &content.strategy.as_ref().unwrap().events {
        if story_retires(&e.id) {
            continue;
        }
        let answers = e.options.iter().enumerate().map(|(i, o)| Answer {
            label: o.label.clone(),
            sure: (o.effects.iter())
                .map(|x| match (x.kind, x.target.as_deref()) {
                    (EffectKind::Opinion, Some(code)) if code != "all" => {
                        part(format!("with {code}"), x.amount, 10)
                    }
                    (EffectKind::Opinion, _) => part("Opinion", x.amount, 60),
                    _ => of_effect(x.kind, x.amount, x.days),
                })
                .chain(minds::answer_minds(&e.id, i).iter().flat_map(of_fx))
                .collect(),
            ..Answer::default()
        });
        out.push(Question {
            name: format!("event {}", e.id),
            answers: answers.collect(),
        });
    }
    out
}
