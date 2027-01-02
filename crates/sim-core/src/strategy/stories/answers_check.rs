//! The cards a government can be shown, for the check in `tradeoffs`.
use super::super::tradeoffs::{Answer, Part, Question, of_effect, of_group, part};
use super::*;

fn of_fx(fx: &Fx, rule: Rule) -> Vec<Part> {
    let votes = rule & VOTE != 0;
    vec![match *fx {
        Fx::Now(kind, v) => of_effect(kind, v, None),
        Fx::For(kind, v, days) => of_effect(kind, v, Some(days)),
        Fx::With("all", v) => part("Opinion", v, 60),
        Fx::With(code, v) | Fx::Trust(code, v) => part(format!("with {code}"), v, 10),
        // Two countries at once.
        Fx::Sellers(good, v) => part(format!("with the sellers of {good:?}"), 2 * v, 10),
        Fx::Region(region, v) => part(format!("region {region}"), v, 30),
        Fx::Land(code, share, calm) => part(format!("with {code}"), share + calm / 3, 10),
        Fx::Mood(group, v) => of_group(group, v),
        Fx::People(folk, v) => part(format!("people {}", folk.label()), v, 10),
        Fx::Legit(v) => part("Legitimacy", v, 30),
        Fx::Unrest(v) => part("Order", -v, 20),
        // Nobody fears the voters where nobody votes, and only a closed system has an
        // inner circle and an heir.
        Fx::Votes(v) if votes => part("votes", v, 5),
        Fx::Infamy(v) => part("Opinion", -v, 20),
        Fx::Plant(good, v) => part(format!("industry {good:?}"), v, 60),
        Fx::Works(v) => part("industry", v, 60),
        Fx::Science(v) => part("science", v, 2),
        Fx::Heat(at, v) => part(format!("dispute {at:?}"), -v, 10),
        Fx::Sanction(code) => part(format!("with {code}"), -30, 10),
        Fx::Relief(code) => part(format!("with {code}"), 20, 10),
        Fx::Loyal(v) if !votes => part("loyalty", v, 20),
        Fx::Heir(v) if !votes => part("succession", v, 10),
        Fx::Votes(_) | Fx::Loyal(_) | Fx::Heir(_) => return vec![],
    }]
}
fn of_choice(c: &Choice, rule: Rule) -> Answer {
    let list = |fx: &[Fx]| -> Vec<Part> { fx.iter().flat_map(|x| of_fx(x, rule)).collect() };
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
/// Whether a fact about land, people or the system of rule can ever hold in a country.
fn may_hold(world: &World, content: &Content, id: &CountryId, rule: Rule, fact: If) -> bool {
    let now = || world.story_fact(content, id, fact);
    match fact {
        If::Ruled(wanted) => wanted & rule != 0,
        If::Among(_)
        | If::Faithful(..)
        | If::Throne
        | If::RainFed
        | If::Port
        | If::Keeps(_)
        | If::No(
            If::Among(_) | If::Faithful(..) | If::Throne | If::RainFed | If::Port | If::Keeps(_),
        ) => now(),
        If::Over(Gauge::Wealth | Gauge::People | Gauge::Towns | Gauge::Peoples, _)
        | If::Under(Gauge::Wealth | Gauge::People | Gauge::Towns | Gauge::Peoples, _) => now(),
        If::Either(list) => (list.iter()).any(|f| may_hold(world, content, id, rule, *f)),
        If::NoVote | If::Opening => rule & VOTE == 0,
        _ => true,
    }
}
/// Every card a country can be shown under a system of rule.
pub(in crate::strategy) fn cards_of(
    world: &World,
    content: &Content,
    id: &CountryId,
    regime: &Regime,
) -> Vec<Question> {
    let rule = rule_of(regime);
    let mut out = vec![];
    let told = chains().filter(|c| match c.scope {
        Scope::Nation(n) => n == id.0,
        Scope::System(wanted) => wanted & rule != 0,
        Scope::World => true,
    });
    let told = told.filter(|c| {
        c.rules() & rule != 0 && (c.cause.iter()).all(|f| may_hold(world, content, id, rule, *f))
    });
    for chain in told {
        for step in chain.steps {
            let open = step.choices.iter().filter(|c| c.rule & rule != 0);
            out.push(Question {
                name: card_key(chain.id, step.id),
                answers: open.map(|c| of_choice(c, rule)).collect(),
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
                .chain(
                    minds::answer_minds(&e.id, i)
                        .iter()
                        .flat_map(|x| of_fx(x, rule)),
                )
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

/// Advice on a gamble has to fit whoever asks for it, in every country and under every
/// system of rule it could have.
#[test]
fn an_adviser_speaks_to_the_ruler_who_asks() {
    let content = Content::grand_strategy_world().unwrap();
    let mut world = World::new(&content, CountryId("NZL".into()), 1).unwrap();
    let all: Vec<CountryId> = world.countries.keys().cloned().collect();
    let mut asked = 0;
    for id in &all {
        let today = world.polity_of(id).regime.clone();
        for regime in super::super::tradeoffs::RULES.iter().chain([&today]) {
            let rule = rule_of(regime);
            let state = &mut world.st_mut().politics.countries;
            state.get_mut(id).unwrap().regime = regime.clone();
            for chain in chains() {
                let theirs = match chain.scope {
                    Scope::Nation(n) => n == id.0,
                    Scope::System(wanted) => wanted & rule != 0,
                    Scope::World => true,
                };
                let holds = |f: &If| may_hold(&world, &content, id, rule, *f);
                if !theirs || chain.rules() & rule == 0 || !chain.cause.iter().all(holds) {
                    continue;
                }
                let choices = chain.steps.iter().flat_map(|s| s.choices);
                for c in choices.filter(|c| c.rule & rule != 0) {
                    let Some(g) = &c.gamble else { continue };
                    let e = world.story_estimate(&content, id, g, g.percent);
                    let said = format!("{} {} {}", e.hope, e.fear, e.adviser).to_lowercase();
                    asked += 1;
                    // Every loss is named, however long the list.
                    for f in g.good.iter().chain(g.bad) {
                        if f.tag(&world, &content, id).is_some_and(|t| t.tone < 0) {
                            let loss = f.clause(&world, &content, id).unwrap();
                            let loss = super::with_articles(&loss).to_lowercase();
                            assert!(said.contains(&loss), "{} {}: {loss}", id.0, c.label);
                        }
                    }
                    if !regime.competitive() {
                        for word in ["voter", "votes", "parliament", "party managers"] {
                            assert!(!said.contains(word), "{} {}: {said}", id.0, c.label);
                        }
                    } else {
                        assert!(
                            !said.contains("inner circle"),
                            "{} {}: {said}",
                            id.0,
                            c.label
                        );
                    }
                }
            }
        }
        world
            .st_mut()
            .politics
            .countries
            .get_mut(id)
            .unwrap()
            .regime = today;
    }
    assert!(asked > 10_000, "{asked}");
}
