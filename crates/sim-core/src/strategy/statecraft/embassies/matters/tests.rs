use super::*;
use crate::strategy::StrategyAction;
use crate::{Action, DaySpan, persistence};

fn id(code: &str) -> CountryId {
    CountryId(code.into())
}
fn desk(w: &World) -> &[Trouble] {
    &w.em().troubles
}
fn settle(w: &mut World, c: &Content, option: usize) {
    let trouble = desk(w)[0].id;
    let action = StrategyAction::Statecraft(StatecraftOrder::Embassy(EmbassyOrder::Settle {
        trouble,
        option,
    }));
    w.issue(c, Action::Strategy { action }).unwrap();
}
/// A campaign with nothing on the desk and influence for every answer.
fn start(content: &Content, player: &str, seed: u64) -> World {
    let mut w = World::new_scenario(content, id(player), seed, crate::Scenario::Sandbox).unwrap();
    w.nation_mut(&id(player)).influence = 10_000;
    w
}
/// The day after the owner of the embassy, who plays, gave `answer` to an incident.
fn after(c: &Content, seed: u64, kind: K, owner: &str, host: &str, answer: usize) -> World {
    let mut w = start(c, owner, seed);
    w.open_trouble(c, kind, &id(owner), &id(host));
    settle(&mut w, c, answer);
    w
}
/// Let time pass until the matter is back on the desk.
fn wait_for_it(w: &mut World, c: &Content) {
    for _ in 0..200 {
        w.advance(c, DaySpan::new(1)).unwrap();
        if desk(w).iter().any(|t| t.matter.is_some()) {
            w.em_mut().troubles.retain(|t| t.matter.is_some());
            return;
        }
    }
    panic!("the matter never came back");
}
fn stubborn_seed(c: &Content, kind: K, owner: &str, host: &str, answer: usize) -> u64 {
    (0..60)
        .find(|s| {
            !after(c, *s, kind, owner, host, answer)
                .em()
                .festering
                .is_empty()
        })
        .expect("a stubborn government")
}

#[test]
fn every_incident_that_can_come_back_has_a_second_card_and_a_demand() {
    let content = Content::grand_strategy_bundled().unwrap();
    let w = start(&content, "GBR", 1);
    let mut growing = 0;
    for kind in K::ALL {
        for (owner, host) in [("GBR", "RUS"), ("RUS", "GBR")] {
            let mut w = w.clone();
            w.open_trouble(&content, *kind, &id(owner), &id(host));
            let t = desk(&w)[0].clone();
            let me = id("GBR");
            let firm: Vec<_> = (0..t.answers(&me).len())
                .filter(|o| firmness(*kind, t.side(&me), *o).is_some())
                .collect();
            for option in 0..t.answers(&me).len() {
                let told = w.matter_lines(&content, &t, option);
                assert_eq!(told.is_empty(), !firm.contains(&option), "{kind:?}");
            }
            // There is always an answer that ends the matter for good.
            assert!(firm.len() < t.answers(&me).len(), "{kind:?}");
            let text = second_round(*kind, t.side(&me));
            assert_eq!(text.is_empty(), firm.is_empty(), "{kind:?}");
            if firm.is_empty() {
                continue;
            }
            growing += 1;
            assert!(text.contains("{them}") && text.contains("{about}"));
            let (a, b, demand) = quarrel_over(&t);
            assert!(t.involves(&a) && t.involves(&b) && a != b);
            // Neither demand can be planned from the crisis desk.
            if demand != CrisisDemand::HandOverDissidents {
                assert!(w.demand_legal(&content, &a, &b, &demand).is_err());
            }
        }
    }
    assert_eq!(growing, 12);
}

#[test]
fn a_prisoner_becomes_a_crisis_for_any_country_when_nobody_gives_way() {
    // Free and closed, large and small, against a neighbour and against a great power.
    let few = Content::grand_strategy_bundled().unwrap();
    for (me, them) in [("GBR", "RUS"), ("CUB", "USA"), ("IND", "PAK")] {
        grows_into_a_crisis(&few, me, them);
    }
    // A country built from the tables, in the full world.
    let all = Content::grand_strategy_world().unwrap();
    grows_into_a_crisis(&all, "KEN", "SDN");
}
fn grows_into_a_crisis(c: &Content, me: &str, them: &str) {
    let (mine, theirs) = (id(me), id(them));
    for seed in 0..80 {
        let mut w = after(c, seed, K::Prisoner, me, them, 0);
        if w.em().festering.is_empty() {
            continue;
        }
        let began = w.day;
        wait_for_it(&mut w, c);
        let back = desk(&w)[0].clone();
        let matter = back.matter.clone().unwrap();
        assert_eq!(matter.began(), began);
        assert!(w.day.units() >= began.units() + 40);
        assert!(back.story(c, &mine).contains(&matter.about));
        assert!(back.returned().unwrap().contains(&matter.about));
        w.validate(c).unwrap();
        settle(&mut w, c, STAND_FIRM);
        let Some(crisis) = w.sc().crises.iter().find(|x| x.leads(&mine).is_some()) else {
            continue;
        };
        assert_eq!((&crisis.claimant, &crisis.target), (&mine, &theirs));
        assert_eq!(crisis.demand, CrisisDemand::FreePrisoner);
        let origin = crisis.origin.clone().unwrap();
        assert_eq!(origin.began(), began);
        assert_eq!(origin.steps.len(), 4);
        let bytes = persistence::encode(&w, c).unwrap();
        assert_eq!(persistence::decode(&bytes, c).unwrap(), w);
        // The end of the crisis still knows the beginning.
        let number = crisis.id;
        w.end_crisis(c, number, CrisisEnd::Compromise);
        let settled = w.sc().settled_crises.last().unwrap();
        assert_eq!(settled.origin.as_ref(), Some(&origin));
        let news = &w.events.last().unwrap().text;
        assert!(news.contains(&origin.about), "{news}");
        // A damaged save is refused, not opened and then tripped over.
        w.validate(c).unwrap();
        let settled = w.sc_mut().settled_crises.last_mut().unwrap();
        settled.origin.as_mut().unwrap().steps.clear();
        assert!(w.validate(c).is_err());
        return;
    }
    panic!("no crisis between {me} and {them} in 80 campaigns");
}

#[test]
fn giving_ground_or_saying_nothing_ends_the_matter() {
    let c = Content::grand_strategy_bundled().unwrap();
    // Payment for the family is not a refusal, whatever the other side thinks.
    for seed in 0..12 {
        let w = after(&c, seed, K::Accident, "GBR", "RUS", 1);
        assert!(w.em().festering.is_empty());
    }
    // The same free answer grows only if the player gave it.
    let seed = stubborn_seed(&c, K::Accident, "GBR", "RUS", 2);
    let mut silent = start(&c, "GBR", seed);
    silent.open_trouble(&c, K::Accident, &id("GBR"), &id("RUS"));
    let number = desk(&silent)[0].id;
    silent.settle_trouble(&c, number, 2, false);
    assert!(silent.em().festering.is_empty());
    // On the second card the quiet ways out close it, and so does silence.
    let mut back = after(&c, seed, K::Accident, "GBR", "RUS", 2);
    wait_for_it(&mut back, &c);
    for option in [1, 2] {
        let mut w = back.clone();
        settle(&mut w, &c, option);
        assert!(desk(&w).is_empty() && w.em().festering.is_empty());
        assert!(w.sc().crises.iter().all(|x| x.leads(&id("GBR")).is_none()));
    }
    let number = desk(&back)[0].id;
    back.advance(&c, DaySpan::new(TROUBLE_DAYS)).unwrap();
    assert!(desk(&back).iter().all(|t| t.id != number));
    assert!(back.sc().crises.iter().all(|x| x.origin.is_none()));
}

#[test]
fn friends_are_less_stubborn_and_an_ally_is_never_threatened() {
    let c = Content::grand_strategy_bundled().unwrap();
    let mut w = start(&c, "GBR", 5);
    w.open_trouble(&c, K::Accident, &id("GBR"), &id("FRA"));
    let mut t = desk(&w)[0].clone();
    let friendly = w.stubbornness(&t);
    w.st_mut().shift_opinion(&id("GBR"), &id("FRA"), -80);
    assert!(w.stubbornness(&t) > friendly);
    // France is an ally: the worst that can happen is a cold spell.
    assert!(!w.could_escalate(&c, &t));
    t.matter = Some(SmallMatter {
        about: "the cyclist".into(),
        steps: vec![MatterStep {
            day: w.day,
            title: "It began".into(),
            text: "A reception.".into(),
        }],
    });
    let lines = w.matter_lines(&c, &t, STAND_FIRM).join(" ");
    assert!(
        lines.contains("opinion") && !lines.contains("crisis"),
        "{lines}"
    );
    w.stand_firm(&c, &t);
    assert!(w.sc().crises.is_empty());
}

/// The odds and results of every answer say "the United States", as the stories do.
#[test]
fn the_terms_of_an_answer_name_a_country_as_people_do() {
    let c = Content::grand_strategy_bundled().unwrap();
    for kind in K::ALL {
        let mut w = start(&c, "BRA", 5);
        w.open_trouble(&c, *kind, &id("BRA"), &id("USA"));
        let t = desk(&w)[0].clone();
        for option in 0..t.answers(&id("BRA")).len() {
            let order = EmbassyOrder::Settle {
                trouble: t.id,
                option,
            };
            let action = StrategyAction::Statecraft(StatecraftOrder::Embassy(order));
            let quote = w.strategy_quote(&c, &id("BRA"), &action).unwrap();
            for line in &quote.lines {
                let bare = line.replace("the United States", "");
                assert!(!bare.contains("United States"), "{line}");
            }
        }
    }
}

/// A light affair may wait in the tray. Once it has come back it stops the clock, and says
/// since when nobody has let go of it.
#[test]
fn a_matter_that_came_back_does_not_wait_in_the_tray() {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut w = start(&content, "IND", 1);
    w.open_trouble(&content, K::Accident, &id("IND"), &id("RUS"));
    let mut t = desk(&w)[0].clone();
    assert!(w.trouble_can_wait(&content, &t));
    let began = w.day;
    w.day = CampaignDay::new(began.units() + 60);
    let step = |day, title: &str| MatterStep {
        day,
        title: title.into(),
        text: title.into(),
    };
    t.matter = Some(SmallMatter {
        about: "the cyclist".into(),
        steps: vec![step(began, "It began"), step(w.day, "It came back")],
    });
    assert!(!w.trouble_can_wait(&content, &t));
    let why = w.why_trouble(&content, &t);
    assert!(why.contains(&spelled(began)), "{why}");
    assert!(!why.contains(&spelled(w.day)), "{why}");
}
