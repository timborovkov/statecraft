use super::super::tests::{expect, panel};
use super::*;

/// Japan after an earthquake at home, one abroad and an epidemic in both.
fn troubled() -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let mut world = World::new(&content, id("JPN"), 5).unwrap();
    let day = world.day;
    let s = world.strategy.as_mut().unwrap();
    let mut strike = |holder: &str, province: &str, appeal: bool| {
        let id = s.next_id;
        s.next_id += 1;
        s.shocks.disasters.push(Disaster {
            id,
            hazard: Hazard::Quake,
            day,
            holder: holder.into(),
            province: province.into(),
            places: 2,
            also: vec![],
            size: 4,
            dead: 4200,
            homeless: 90_000,
            loss: 12_000,
            ready: 700,
            over: Some(day),
            answer: Some(ReliefAnswer::Full),
            appeal: appeal.then_some(day),
            helpers: vec![],
            hidden: false,
        });
    };
    strike("JPN", "JPN.tokyo", false);
    strike("NPL", "NPL", true);
    let land = |hidden| FeverLand {
        since: day,
        dead: 1500,
        week: 300,
        known: true,
        hidden,
        jabs: 0,
        peak: 400,
        asked: false,
    };
    let id = s.next_id;
    s.next_id += 1;
    let ill = Sickness {
        now: 500_000,
        had: 4_000_000,
    };
    s.shocks.outbreaks.push(Outbreak {
        id,
        name: "Hanoi fever".into(),
        way: Spreads::Air,
        catching: 210,
        deadly: 4000,
        home: "VNM".into(),
        began: day,
        told: Some(day),
        vaccine: 340,
        over: None,
        sick: [("JPN.tokyo".to_string(), ill), ("VNM".to_string(), ill)].into(),
        lands: [
            ("JPN".to_string(), land(false)),
            ("VNM".to_string(), land(false)),
            ("CHN".to_string(), land(true)),
        ]
        .into(),
    });
    (content, world)
}
#[test]
fn the_page_shows_what_happened_and_what_can_be_done() {
    let (content, world) = troubled();
    assert!(province_profile("JPN.tokyo").is_some());
    let before = world.hash();
    for width in [380.0, 460.0, 620.0] {
        let words = panel(width, |ui| {
            page(ui, &content, &world);
        });
        expect(
            &words,
            &[
                "At home",
                "You decide about every serious disaster. From 253 dead",
                "Protection",
                "Building rules",
                "a year",
                "Prevents deaths in earthquakes",
                "In force",
                "Epidemic control",
                "Hanoi fever",
                "Vaccine 34%",
                "Lockdown",
                "Climate",
                "Carbon price",
                "Send help",
                "Risks at home",
            ],
        );
        let words = panel(width, |ui| province(ui, &world, "JPN.tokyo"));
        expect(&words, &["Natural risks", "Earthquake"]);
        let words = panel(width, |ui| {
            regional(ui, &content, &world, "NPL");
        });
        expect(&words, &["Send help"]);
    }
    assert_eq!(world.hash(), before);
}
/// The paper is on the page and among the next steps, and opens only when asked for.
#[test]
fn a_disaster_that_waits_can_be_answered_without_stopping_the_clock() {
    let (content, mut world) = troubled();
    let s = world.strategy.as_mut().unwrap();
    s.shocks.disasters[0].answer = None;
    let event = format!("wait:shock:{}", s.shocks.disasters[0].id);
    let id = s.next_id;
    s.next_id += 1;
    s.decisions = vec![PendingDecision {
        id,
        event,
        day: world.day,
        expires: CampaignDay::new(world.day.units() + 30),
        cause: None,
    }];
    let words = panel(460.0, |ui| {
        page(ui, &content, &world);
    });
    expect(&words, &["Decide what to do, 30 days left"]);
    let found = super::super::alerts::alerts(&content, &world);
    let step = (found.iter())
        .find(|a| a.target == super::super::alerts::AlertTarget::Tray)
        .unwrap();
    assert!(step.title.contains("Earthquake"), "{}", step.title);
    assert!(step.text.contains("If you do not answer, nothing is done."));
    let advice = crate::guidance::advisor::advice(&content, &world);
    assert!(advice.iter().any(|a| a.title == step.title));
    // It shares the tray with pleasant occasions and leads it, though they lapse earlier.
    let light = PendingDecision {
        id: id + 1,
        event: "whales".into(),
        day: world.day,
        expires: CampaignDay::new(world.day.units() + 5),
        cause: None,
    };
    let s = world.strategy.as_mut().unwrap();
    s.next_id += 1;
    s.decisions.insert(0, light);
    let tray = decisions::tray(&content, &world);
    let both: Vec<_> = tray.iter().map(|p| (p.id, p.grave)).collect();
    assert_eq!(both, [(id + 1, false), (id, true)]);
    let found = super::super::alerts::alerts(&content, &world);
    let trays: Vec<_> = (found.iter())
        .filter(|a| a.target == super::super::alerts::AlertTarget::Tray)
        .collect();
    assert_eq!(trays.len(), 1);
    assert_eq!(trays[0].title, step.title);
    assert!(trays[0].text.contains("One more paper waits."));
    let ctx = super::super::tests::context();
    let shown = || {
        let mut words = vec![];
        for _ in 0..3 {
            let input = super::super::tests::input(1200.0, 900.0, vec![]);
            let output = crate::testing::frame(&ctx, input, |ui| {
                decisions::popup(ui.ctx(), &content, &world);
            });
            words = super::super::tests::texts(&output);
        }
        words
    };
    assert!(!decisions::blocking(&ctx, &content, &world));
    assert!(shown().is_empty());
    decisions::open_tray(&ctx, &content, &world);
    let words: Vec<String> = shown().into_iter().map(|(t, _)| t).collect();
    expect(
        &words,
        &[
            "Earthquake in",
            "Full national relief",
            "Do nothing",
            "Half repaired in",
        ],
    );
}
#[test]
fn hazards_and_epidemics_are_on_the_map_and_among_the_alerts() {
    let (content, world) = troubled();
    let found = alerts(&content, &world);
    assert!(found.iter().any(|a| a.title.contains("Hanoi fever")));
    for lens in [Lens::Hazards, Lens::Outbreak] {
        assert!(lens.provincial());
        // The small world of the tests leaves many provinces without a holder of their own.
        let held = |p: &&sim_core::ProvinceProfile| {
            lens == Lens::Hazards || state(&world).unwrap().province_holder(&p.id).is_some()
        };
        let all = province_profiles().iter().filter(held).count();
        assert!(all > 300);
        assert_eq!(fills(lens, &world).len(), all);
        assert!(legend(lens).len() >= 5);
        assert!(hint(lens, &world, "JPN.tokyo").is_some());
    }
    assert!(shade(Lens::Outbreak, &world, "VNM").is_some());
    // Unreported and untouched countries look the same.
    assert!(shade(Lens::Outbreak, &world, "CHN").is_none());
    assert!(shade(Lens::Outbreak, &world, "NOR").is_none());
    assert!(
        hint(Lens::Hazards, &world, "JPN.tokyo")
            .unwrap()
            .contains("Earthquake")
    );
}
