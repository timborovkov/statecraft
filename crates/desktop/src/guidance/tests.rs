use super::*;
use comfort::{Stops, Watch};
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// The three kinds of start a newcomer is most likely to meet.
const STARTS: [&str; 3] = ["DEU", "CHN", "SAU"];
/// Window sizes a player can have: small, and small at 140% interface scale.
const SIZES: [(f32, f32); 2] = [(1280.0, 720.0), (1280.0 / 1.4, 720.0 / 1.4)];

fn content() -> &'static Content {
    static PACK: OnceLock<Content> = OnceLock::new();
    PACK.get_or_init(|| Content::grand_strategy_bundled().unwrap())
}
fn start(code: &str) -> World {
    World::new(content(), CountryId(code.into()), 2000).unwrap()
}
/// The first letter is answered, so nothing covers the map.
fn settled(code: &str) -> World {
    let mut world = start(code);
    answer(content(), &mut world);
    world
}
fn answer(content: &Content, world: &mut World) {
    let decision = world.first_situation().unwrap().decision.unwrap();
    let action = StrategyAction::ResolveDecision {
        decision,
        option: 3,
    };
    let action = sim_core::Action::Strategy { action };
    world.issue(content, action).unwrap();
}
fn later(code: &str, days: u32) -> World {
    let mut world = start(code);
    world.advance(content(), DaySpan::new(days)).unwrap();
    world
}
fn app(ctx: &egui::Context, world: World) -> GameApp {
    let mut app = GameApp::from_context(ctx, content().clone(), settings::Preferences::default());
    theme::install(ctx);
    app.selected = world.player.clone();
    // The opening card would cover everything these tests look at.
    app.shell.announced.insert((0, "opening".into()));
    app.world = Some(world);
    app
}
/// Countries of every size, wealth and system of rule.
const VARIED: [&str; 8] = ["GBR", "DEU", "PRK", "KEN", "SAU", "TON", "COD", "CHE"];
/// All playable countries, also those built from tables.
fn world_content() -> &'static Content {
    static WORLD: OnceLock<Content> = OnceLock::new();
    WORLD.get_or_init(|| Content::grand_strategy_world().unwrap())
}
fn anywhere(ctx: &egui::Context, code: &str) -> GameApp {
    let world = World::new(world_content(), CountryId(code.into()), 2000).unwrap();
    let mut app = app(ctx, world);
    app.content = world_content().clone().into();
    app
}
fn folder(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("statecraft-guide-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&path).unwrap();
    path
}
fn frame_with(
    ctx: &egui::Context,
    app: &mut GameApp,
    (width, height): (f32, f32),
    events: Vec<egui::Event>,
) -> Vec<(String, Rect)> {
    fn collect(shape: &egui::Shape, found: &mut Vec<(String, Rect)>) {
        match shape {
            egui::Shape::Text(t) => {
                found.push((t.galley.text().to_owned(), t.visual_bounding_rect()));
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| collect(s, found)),
            _ => {}
        }
    }
    let input = egui::RawInput {
        focused: true,
        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(width, height))),
        events,
        ..Default::default()
    };
    let output = crate::testing::frame(ctx, input, |ui| app.render(ui));
    let mut found = vec![];
    output
        .shapes
        .iter()
        .for_each(|s| collect(&s.shape, &mut found));
    found
}
fn settle(ctx: &egui::Context, app: &mut GameApp, size: (f32, f32)) -> Vec<(String, Rect)> {
    for _ in 0..4 {
        frame_with(ctx, app, size, vec![]);
    }
    frame_with(ctx, app, size, vec![])
}
fn click(ctx: &egui::Context, app: &mut GameApp, size: (f32, f32), label: &str) {
    let words = settle(ctx, app, size);
    let at = words
        .iter()
        .find(|(text, _)| text == label)
        .unwrap_or_else(|| panic!("{label:?} is not on screen: {words:?}"))
        .1
        .center();
    for pressed in [true, false] {
        let events = vec![
            egui::Event::PointerMoved(at),
            egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            },
        ];
        frame_with(ctx, app, size, events);
    }
}
fn shows(words: &[(String, Rect)], text: &str) -> bool {
    words.iter().any(|(word, _)| word.contains(text))
}

#[test]
fn every_country_has_a_brief_and_every_word_leads_somewhere() {
    for country in &content().countries {
        assert!(briefs::of(&country.id.0).is_some(), "{}", country.name);
    }
    let written = briefs::BRIEFS.iter().map(|b| b.country);
    let known: std::collections::BTreeSet<_> = written.chain(sim_core::added_powers()).collect();
    assert_eq!(known.len(), content().countries.len());
    let names: Vec<_> = glossary::TERMS.iter().map(|t| t.name).collect();
    for term in glossary::TERMS {
        assert_eq!(names.iter().filter(|n| **n == term.name).count(), 1);
        for other in term.see {
            assert!(names.contains(other), "{} leads to {other}", term.name);
        }
    }
    assert_eq!(glossary::find("envoy")[0].name, "Envoy");
    assert_eq!(glossary::find("LEGIT")[0].name, "Legitimacy");
    assert!(glossary::find("zzz").is_empty());
}

#[test]
fn the_menu_and_the_campaign_never_share_a_frame() {
    let ctx = egui::Context::default();
    let mut app = app(&ctx, start("GBR"));
    app.world = None;
    app.shell.front = menu::Front::Country;
    let size = (1440.0, 940.0);
    let words = settle(&ctx, &mut app, size);
    assert!(shows(&words, "Campaign setup"));
    let begin = "Begin as the United Kingdom";
    let at = words.iter().find(|(t, _)| t == begin).unwrap().1.center();
    let mut words = vec![];
    for pressed in [true, false] {
        let events = vec![
            egui::Event::PointerMoved(at),
            egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            },
        ];
        words = frame_with(&ctx, &mut app, size, events);
    }
    assert!(app.world.is_some());
    assert!(shows(&words, "1 January 2000"), "{words:?}");
    assert!(!shows(&words, "Campaign setup") && !shows(&words, begin));
}

#[test]
fn good_first_countries_are_easy_different_and_one_click_away() {
    let content = world_content();
    let choices = briefs::first_choices(content);
    assert_eq!(choices.len(), 6);
    let (mut situations, mut regions) = (BTreeSet::new(), BTreeSet::new());
    for c in &choices {
        let (code, game) = (&c.country, c.sentence());
        let brief = briefs::of(&code.0).unwrap();
        assert!(brief.challenge <= briefs::Challenge::Steady, "{code:?}");
        assert!(
            game.ends_with(['.', '?']) && (40..140).contains(&game.len()),
            "{game}"
        );
        // The sentence is the one that greets the player, not another promise.
        assert!(game.ends_with(sim_core::first_line(code).unwrap()));
        let opening = sim_core::opened_by(code).unwrap();
        assert!(situations.insert(opening.situation) && regions.insert(brief.region));
        assert!(!brief.region.is_empty(), "{code:?}");
    }
    let names: Vec<_> = choices.iter().map(|c| &c.name).collect();
    assert!(
        names.is_sorted(),
        "no country comes first by default: {names:?}"
    );

    let ctx = egui::Context::default();
    let mut app = app(&ctx, start("GBR"));
    app.content = content.clone().into();
    app.world = None;
    app.shell.front = menu::Front::Country;
    // A small window keeps the kind of game and room for the list of all countries.
    let (width, height) = SIZES[1];
    let words = settle(&ctx, &mut app, SIZES[1]);
    for c in &choices {
        let (_, place) = words.iter().find(|(text, _)| text == c.game).unwrap();
        assert!(
            place.right() < width && place.bottom() < height - 150.0,
            "{place:?}"
        );
    }
    let words = settle(&ctx, &mut app, (1440.0, 940.0));
    assert!(shows(&words, "Good first countries"));
    for c in &choices {
        let (_, place) = words
            .iter()
            .find(|(text, _)| *text == c.sentence())
            .unwrap();
        assert!(
            place.bottom() < 940.0 - 250.0,
            "no room for the list: {place:?}"
        );
        click(&ctx, &mut app, (1440.0, 940.0), &c.sentence());
        assert_eq!(app.selected, c.country);
    }
    // Each of them is as likely as the others to be the one that is open at the start.
    let mut opened = BTreeSet::new();
    for chance in 100..106 {
        app.suggest_country(chance);
        opened.insert(app.selected.0.clone());
    }
    assert_eq!(opened.len(), choices.len());
}
#[test]
fn the_next_country_follows_when_a_good_first_one_is_missing() {
    let codes = |c: &Content| -> Vec<_> {
        let found = briefs::first_choices(c);
        found.into_iter().map(|c| c.country).collect()
    };
    let mut content = world_content().clone();
    let before = codes(&content);
    // Whoever is on the list is there for its position: without it, the next one follows.
    content.countries.retain(|c| c.id != before[0]);
    let after = codes(&content);
    assert_eq!(after.len(), before.len());
    assert!(!after.contains(&before[0]));
}

#[test]
fn advice_is_short_reasoned_and_leaves_the_world_alone() {
    for code in STARTS {
        for days in [0, 40] {
            let world = later(code, days);
            let before = world.hash();
            let found = advisor::advice(content(), &world);
            assert!((3..=5).contains(&found.len()), "{code} {days}: {found:?}");
            for item in &found {
                assert!(!item.title.is_empty() && !item.why.is_empty());
                assert!(item.title.len() < 60, "{}", item.title);
            }
            assert_eq!(world.hash(), before);
        }
    }
    let hungry = advisor::advice(content(), &settled("SAU"));
    assert_eq!(hungry[0].go, Go::Programme("agriculture"));
}

#[test]
fn a_suggestion_disappears_once_it_is_followed() {
    let mut world = start("DEU");
    let focus = suggest::focus(content(), &world).unwrap().id;
    let starting = |world: &World| {
        advisor::advice(content(), world)
            .iter()
            .any(|a| matches!(a.go, Go::Focus(_)))
    };
    assert!(starting(&world) && !suggest::ever(&world, Task::Focus));
    let action = suggest::begin(focus);
    world
        .issue_with_receipt(content(), Action::Strategy { action })
        .unwrap();
    assert!(!starting(&world) && suggest::ever(&world, Task::Focus));
}

#[test]
fn unpaid_bills_come_before_everything_else() {
    let mut world = later("DEU", 40);
    let me = world.player.clone();
    world.countries.get_mut(&me).unwrap().arrears.0 = 5_000;
    let found = advisor::advice(content(), &world);
    assert_eq!(found[0].go, Go::Open(Tab::Treasury));
}

#[test]
fn lessons_fit_the_system_of_rule() {
    let said = |code: &str| {
        let world = start(code);
        tour::lesson(tour::Step::Power, content(), &world, "Space")
            .unwrap()
            .text
    };
    assert!(said("DEU").contains("Voters"));
    for code in ["CHN", "SAU"] {
        assert!(said(code).contains("inner circle"), "{code}");
    }
    for code in STARTS {
        let world = start(code);
        let all = tour::Step::TOUR.into_iter().chain(tour::Step::NOTES);
        for step in all {
            let lesson = tour::lesson(step, content(), &world, "Space");
            let Some(lesson) = lesson else {
                panic!("{code} has no {step:?} lesson on the first day");
            };
            assert!(lesson.text.len() < 190, "{step:?}: {}", lesson.text);
        }
    }
}

#[test]
fn the_tour_follows_real_orders_and_can_be_left_and_resumed() {
    for size in SIZES {
        let ctx = egui::Context::default();
        let mut app = app(&ctx, settled("DEU"));
        app.tour_start(true);
        let words = settle(&ctx, &mut app, size);
        assert!(
            shows(&words, "What a decision costs"),
            "{size:?}: {words:?}"
        );
        click(&ctx, &mut app, size, "Next");
        click(&ctx, &mut app, size, "Open the focus tree");
        assert!(app.tab == Tab::Agendas);
        // The tree opens on the suggested focus. Its button gives the real order, puts
        // the tree away, and the guide moves on by itself.
        let focus = suggest::focus(content(), app.world.as_ref().unwrap())
            .unwrap()
            .id;
        let words = settle(&ctx, &mut app, size);
        assert!(
            words.iter().any(|(text, _)| text.starts_with("Begin (")),
            "{focus}: {words:?}"
        );
        app.carry_out(grand::Outcome::Order(suggest::begin(focus)));
        let words = settle(&ctx, &mut app, size);
        assert!(shows(&words, "Let time run") && shows(&words, "Well done."));
        click(&ctx, &mut app, size, "End the tour");
        app.tab = Tab::Overview;
        let words = settle(&ctx, &mut app, size);
        assert!(shows(&words, "What now?") && !shows(&words, "End the tour"));
        app.tour_start(false);
        assert!(shows(&settle(&ctx, &mut app, size), "Let time run"));
    }
}

#[test]
fn the_tour_solves_the_first_problem_of_any_country_on_the_first_day() {
    for (at, code) in VARIED.into_iter().enumerate() {
        let size = SIZES[at % 2];
        let ctx = egui::Context::default();
        let mut app = anywhere(&ctx, code);
        app.shell.announced.clear();
        let title = letter(&app);
        click(&ctx, &mut app, size, "Show me around");
        // The letter waits until its price can be read.
        let words = settle(&ctx, &mut app, size);
        assert!(shows(&words, "What a decision costs"), "{code}: {words:?}");
        assert!(!shows(&words, &title), "{code}");
        click(&ctx, &mut app, size, "Open the letter");
        let words = settle(&ctx, &mut app, size);
        assert!(shows(&words, &title), "{code}: {words:?}");
        // Set aside, the letter stays the next step.
        click(&ctx, &mut app, size, "Decide later");
        let words = settle(&ctx, &mut app, size);
        assert!(shows(&words, "Answer your first letter"), "{code}");
        click(&ctx, &mut app, size, "Open the letter");
        assert!(shows(&settle(&ctx, &mut app, size), &title), "{code}");
        let situation = app.world.as_ref().unwrap().first_situation().unwrap();
        app.carry_out(grand::Outcome::Order(StrategyAction::ResolveDecision {
            decision: situation.decision.unwrap(),
            option: 3,
        }));
        // The next step leads towards a lasting answer.
        let words = settle(&ctx, &mut app, size);
        assert!(
            shows(&words, "Choose a national focus") && shows(&words, "Well done."),
            "{code}: {words:?}"
        );
        let world = app.world.as_ref().unwrap();
        assert_eq!(world.day.units(), 0, "all of it on the first day");
        let goal = suggest::goal(world_content(), world).unwrap();
        assert!(shows(&words, goal.name), "{code}: {}", goal.name);
        let first = suggest::focus(world_content(), world).unwrap().id;
        let path = world.focus_path(world_content(), &world.player, goal.id);
        assert!(path.contains(&first), "{code}");
        app.carry_out(grand::Outcome::Order(suggest::begin(first)));
        assert!(shows(&settle(&ctx, &mut app, size), "Let time run"));
        click(&ctx, &mut app, size, "Next");
        let words = settle(&ctx, &mut app, size);
        let ahead = situation.ahead.split_whitespace().take(3);
        let ahead = ahead.collect::<Vec<_>>().join(" ");
        assert!(shows(&words, &ahead), "{code}: {words:?}");
        click(&ctx, &mut app, size, "Start governing");
        assert!(app.guidance.saved.finished && app.guidance.saved.notes);
    }
}
fn letter(app: &GameApp) -> String {
    let world = app.world.as_ref().unwrap();
    let open = &world.strategy.as_ref().unwrap().decisions[0];
    world.decision_card(&app.content, open).unwrap().title
}

#[test]
fn the_last_step_makes_room_for_what_now_and_promises_nothing_past() {
    let size = SIZES[0];
    let ctx = egui::Context::default();
    let mut app = app(&ctx, settled("DEU"));
    app.tour_start(true);
    app.guidance.saved.step = Some(tour::Step::Farewell.key().into());
    assert!(shows(&settle(&ctx, &mut app, size), "The country is yours"));
    let world = app.world.as_mut().unwrap();
    world.advance(content(), DaySpan::new(12)).unwrap();
    let words = settle(&ctx, &mut app, size);
    assert!(shows(&words, "What now?"), "{words:?}");
    assert!(!shows(&words, "Start governing"));
    assert!(app.guidance.saved.finished && !app.guidance.saved.running);
    let ahead = "The bill for the winter";
    for (days, told) in [(0, true), (40, false)] {
        let world = later("GBR", days);
        let lesson = tour::lesson(tour::Step::Farewell, content(), &world, "Space").unwrap();
        assert_eq!(lesson.text.contains(ahead), told, "day {days}");
    }
}

#[test]
fn a_page_explains_itself_once_when_it_is_first_opened() {
    let size = SIZES[0];
    let ctx = egui::Context::default();
    let mut app = app(&ctx, settled("DEU"));
    // Players who never asked for the tour are left alone.
    app.tab = Tab::Research;
    assert!(!shows(&settle(&ctx, &mut app, size), "Got it"));
    app.guidance.saved.notes = true;
    assert!(shows(&settle(&ctx, &mut app, size), "Start research"));
    click(&ctx, &mut app, size, "Got it");
    assert!(!shows(&settle(&ctx, &mut app, size), "Got it"));
    // Politics has two notes, one after the other.
    app.tab = Tab::Factions;
    assert!(shows(&settle(&ctx, &mut app, size), "Stay in power"));
    click(&ctx, &mut app, size, "Got it");
    assert!(shows(&settle(&ctx, &mut app, size), "Propose a law"));
    click(&ctx, &mut app, size, "No more notes");
    app.tab = Tab::Industry;
    assert!(!shows(&settle(&ctx, &mut app, size), "Got it"));
    // Starting the tour again brings them all back.
    app.tour_start(true);
    assert!(app.guidance.saved.notes && app.guidance.saved.read.is_empty());
}

#[test]
fn the_welcome_names_the_first_problem_and_comes_before_its_letter() {
    for (at, code) in VARIED.into_iter().enumerate() {
        let size = SIZES[at % 2];
        let ctx = egui::Context::default();
        let mut app = anywhere(&ctx, code);
        app.shell.announced.clear();
        let title = letter(&app);
        let lead = app.world.as_ref().unwrap().first_situation().unwrap().lead;
        let words = settle(&ctx, &mut app, size);
        assert!(shows(&words, "Your mandate begins"), "{code}: {words:?}");
        assert!(shows(&words, lead), "{code}: {words:?}");
        assert!(!shows(&words, &title), "{code}");
        click(&ctx, &mut app, size, "Continue");
        let words = settle(&ctx, &mut app, size);
        assert!(shows(&words, &title), "{code}: {words:?}");
        assert!(!shows(&words, "Your mandate begins"));
    }
}

#[test]
fn the_page_for_a_new_campaign_says_what_waits_in_every_kind_of_country() {
    for code in VARIED {
        let ctx = egui::Context::default();
        let mut app = anywhere(&ctx, code);
        app.world = None;
        app.shell.front = menu::Front::Country;
        let words = settle(&ctx, &mut app, (1440.0, 940.0));
        let line = sim_core::first_line(&CountryId(code.into())).unwrap();
        assert!(shows(&words, line), "{code}: {words:?}");
    }
}

fn rail(app: &GameApp) -> Vec<&'static str> {
    let all = [
        Tab::Research,
        Tab::Politics,
        Tab::Provinces,
        Tab::Military,
        Tab::Population,
        Tab::Council,
        Tab::Standing,
        Tab::Finance,
        Tab::Analysis,
    ];
    let shown = all.into_iter().filter(|tab| app.page_shown(*tab));
    shown.map(shell::tab_title).collect()
}

#[test]
fn few_pages_at_the_start_and_more_as_the_campaign_grows() {
    let size = SIZES[0];
    let ctx = egui::Context::default();
    let mut app = app(&ctx, start("GBR"));
    settle(&ctx, &mut app, size);
    assert_eq!(rail(&app), Vec::<&str>::new());
    for tab in [Tab::Agendas, Tab::Factions, Tab::Treasury, Tab::Guide] {
        assert!(app.page_shown(tab), "{}", shell::tab_title(tab));
    }
    let mut before = 0;
    for days in [20, 60, 200] {
        app.world = Some(later("GBR", days));
        settle(&ctx, &mut app, size);
        let now = rail(&app).len();
        assert!(now > before, "{days}: {:?}", rail(&app));
        before = now;
    }
    assert_eq!(before, 9);
    assert!(app.pages_to_come().is_empty());
}

#[test]
fn trouble_brings_its_page_at_once_and_every_page_can_be_opened() {
    let size = SIZES[0];
    let ctx = egui::Context::default();
    // An uprising in the Caucasus needs the army on the first day.
    let mut russia = app(&ctx, start("RUS"));
    settle(&ctx, &mut russia, size);
    assert!(russia.page_shown(Tab::Military), "{:?}", rail(&russia));

    // Debt opens the page about debt, and only then.
    let mut world = start("GBR");
    let me = world.player.clone();
    let ctx = egui::Context::default();
    let mut britain = app(&ctx, world.clone());
    assert!(!britain.page_shown(Tab::Finance));
    let output = world.countries[&me].debt.0 * 10_000 / world.debt_share(content(), &me);
    world.countries.get_mut(&me).unwrap().debt.0 = output;
    britain.world = Some(world);
    assert!(britain.page_shown(Tab::Finance));

    // A page opened by a letter, a link or the list stays; a new campaign starts small.
    let ctx = egui::Context::default();
    let mut app = app(&ctx, start("GBR"));
    app.tab = Tab::Council;
    settle(&ctx, &mut app, size);
    app.tab = Tab::Overview;
    settle(&ctx, &mut app, size);
    assert_eq!(rail(&app), ["World council"]);
    app.world = Some(start("FRA"));
    settle(&ctx, &mut app, size);
    assert!(!app.page_shown(Tab::Council));
    app.guidance.saved.pages.all = true;
    assert_eq!(rail(&app).len(), 9);
}

#[test]
fn cards_stay_inside_the_window_with_and_without_a_panel() {
    for code in ["DEU", "SAU"] {
        for size in SIZES {
            for touring in [false, true] {
                let ctx = egui::Context::default();
                let mut app = app(&ctx, later(code, 40));
                app.guidance.saved.running = touring;
                for tab in [Tab::Overview, Tab::Factions] {
                    app.tab = tab;
                    settle(&ctx, &mut app, size);
                    let slot = app.guide_slot(&ctx).expect("room for the guide");
                    assert!(slot.left() >= 0.0 && slot.right() <= size.0);
                    assert!(slot.bottom() <= size.1 && slot.width() >= 200.0);
                }
            }
        }
    }
}

#[test]
fn progress_outlives_the_session_and_bad_files_mean_a_first_visit() {
    let place = folder("progress").join("first-hour.progress");
    let mut guidance = Guidance::at(place.clone());
    assert_eq!(guidance.saved, Saved::default());
    guidance.saved.step = Some("law".into());
    guidance.saved.running = true;
    guidance.saved.stops = Stops::Answers;
    guidance.store();
    assert_eq!(Guidance::at(place.clone()).saved, guidance.saved);
    std::fs::write(&place, "{\"step\": 7").unwrap();
    assert_eq!(Guidance::at(place.clone()).saved, Saved::default());
    std::fs::remove_dir_all(place.parent().unwrap()).unwrap();
}

#[test]
fn autosaves_rotate_and_leave_other_files_alone() {
    let folder = folder("rotation");
    let world = start("DEU");
    let name = |day: &str| {
        let fixed = persistence::autosave_path(&world);
        let fixed = fixed.file_name().unwrap().to_str().unwrap().to_owned();
        fixed
            .replacen("DEU-", &format!("DEU-{day}-"), 1)
            .replace(".json", &format!("-{:x}.json", world.seed))
    };
    let own = comfort::autosave_path(&world);
    assert_eq!(
        own.file_name().unwrap().to_str(),
        Some(&*name("2000-01-01"))
    );
    let other = "autosave-GBR-2000-02-01-1-2-3-v43.json";
    for untouched in ["my campaign.json", other, "autosave-DEU-1-2-3-v43.json"] {
        std::fs::write(folder.join(untouched), "{}").unwrap();
    }
    let then = std::time::SystemTime::now() - Duration::from_secs(10_000);
    let mut minute = 0;
    for year in 2000..2006 {
        for month in ["01", "04", "07", "10"] {
            let path = folder.join(name(&format!("{year}-{month}-01")));
            let file = std::fs::File::create(&path).unwrap();
            minute += 60;
            file.set_modified(then + Duration::from_secs(minute))
                .unwrap();
            comfort::prune(&path);
        }
    }
    let mut left: Vec<String> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    left.sort();
    for untouched in ["my campaign.json", other, "autosave-DEU-1-2-3-v43.json"] {
        assert!(left.iter().any(|n| n == untouched), "{left:?}");
    }
    let days = [
        "2002-01-01",
        "2003-01-01",
        "2004-01-01",
        "2005-01-01",
        "2005-04-01",
        "2005-07-01",
        "2005-10-01",
    ];
    for day in days {
        assert!(left.contains(&name(day)), "{day} is missing in {left:?}");
    }
    assert_eq!(left.len(), 3 + days.len());
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn loading_asks_only_when_progress_would_be_lost() {
    let folder = folder("question");
    let path = folder.join("wanted.json");
    let wanted = later("CHN", 2);
    persistence::save(&path, &wanted, content()).unwrap();

    let ctx = egui::Context::default();
    let size = SIZES[1];
    let mut fresh = app(&ctx, start("DEU"));
    fresh.request_load(path.clone());
    assert_eq!(fresh.world.as_ref().unwrap().player.0, "CHN");
    // What was just loaded is on disk already.
    fresh.request_load(path.clone());
    assert!(!fresh.guidance.comfort.asking());

    let ctx = egui::Context::default();
    let mut played = app(&ctx, later("DEU", 3));
    played.request_load(path.clone());
    assert!(played.guidance.comfort.asking());
    click(&ctx, &mut played, size, "Cancel");
    assert_eq!(played.world.as_ref().unwrap().player.0, "DEU");
    assert!(!played.guidance.comfort.asking());
    played.request_load(path);
    click(&ctx, &mut played, size, "Load without saving");
    assert_eq!(played.world.as_ref().unwrap().hash(), wanted.hash());

    let entry = menu::saves(&folder).remove(0);
    assert_eq!(
        played
            .guidance
            .comfort
            .describe(content(), &entry)
            .as_deref(),
        Some("China · 3 January 2000")
    );
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn the_clock_stops_only_for_what_the_player_chose() {
    let mut world = later("DEU", 1);
    let mut watches: Vec<Watch> = [Stops::News, Stops::Danger, Stops::Answers, Stops::Never]
        .map(|s| Watch::new(s, content(), &world))
        .into();
    let mut halts = |world: &World| -> Vec<bool> {
        watches
            .iter_mut()
            .map(|w| w.halts(content(), world))
            .collect()
    };
    world.events.clear();
    assert_eq!(halts(&world), [false; 4]);
    let me = world.player.clone();
    world.countries.get_mut(&me).unwrap().arrears.0 = 10;
    assert_eq!(halts(&world), [false, true, false, false]);
    // The same trouble the next day is no news.
    assert_eq!(halts(&world), [false; 4]);
    let state = &mut **world.strategy.as_mut().unwrap();
    state.decisions.push(sim_core::PendingDecision {
        id: 99_999,
        event: "test".into(),
        day: world.day,
        expires: world.day,
        cause: None,
    });
    assert_eq!(halts(&world), [false, true, true, false]);
    // A law passed is worth reading, not worth stopping for; the fall of the cabinet is both.
    for (text, expected) in [
        (
            "A law passes against the government's wishes: Land reform.",
            [true, false, false, false],
        ),
        (
            "The government falls. A new cabinet takes over.",
            [true, true, false, false],
        ),
    ] {
        let mut event = later("DEU", 1).events.last().unwrap().clone();
        event.text = text.into();
        event.day = world.day;
        event.country = me.clone();
        event.important = true;
        world.events = vec![event].into();
        assert_eq!(halts(&world), expected, "{text}");
    }
}

#[test]
fn main_numbers_explain_themselves() {
    for code in STARTS {
        for days in [0, 40] {
            let world = later(code, days);
            let before = world.hash();
            let ctx = egui::Context::default();
            theme::install(&ctx);
            let output = crate::testing::frame(&ctx, egui::RawInput::default(), |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    explain::cash(ui, content(), &world);
                    explain::influence(ui, content(), &world);
                    explain::approval(ui, content(), &world);
                    explain::needs(ui, &world);
                    explain::rank(ui, content(), &world);
                    explain::forces(ui, &world);
                });
            });
            assert!(!output.shapes.is_empty());
            assert_eq!(world.hash(), before);
        }
    }
}

#[test]
fn every_map_mode_can_be_chosen_from_the_menu() {
    let ctx = egui::Context::default();
    let size = (1600.0, 1000.0);
    let mut app = app(&ctx, settled("DEU"));
    click(&ctx, &mut app, size, "Political");
    let words = settle(&ctx, &mut app, size);
    for lens in grand::lens::Lens::ALL {
        assert!(shows(&words, lens.title()), "{} is missing", lens.title());
    }
}

/// Only decisions and grave news stop the clock; the rest passes by beside the map.
#[test]
fn far_fewer_days_stop_the_clock_than_carry_important_news() {
    for code in ["GBR", "SAU"] {
        let mut world = World::new(content(), CountryId(code.into()), 3).unwrap();
        let mut watches = [Stops::News, Stops::Danger].map(|s| Watch::new(s, content(), &world));
        let mut halts = [0, 0];
        for _ in 0..3 * 365 {
            world.advance(content(), DaySpan::new(1)).unwrap();
            for (n, w) in halts.iter_mut().zip(&mut watches) {
                *n += i32::from(w.halts(content(), &world));
            }
        }
        println!("{code}: {halts:?} stops in three years, all news and danger only");
        assert!(halts[1] >= 3, "{code}: {halts:?}");
        assert!(halts[1] * 3 < halts[0] * 2, "{code}: {halts:?}");
    }
}
#[test]
fn influence_above_the_comfortable_store_is_put_to_use() {
    let content = Content::grand_strategy_world().unwrap();
    for player in ["FJI", "PRY", "CHN", "CUB", "KEN"] {
        let mut world = World::new(&content, CountryId(player.into()), 3).unwrap();
        // The letter of the first day takes one of five places, and Cuba fills the others.
        world.strategy.as_mut().unwrap().decisions.clear();
        let me = world.player.clone();
        let advises = |world: &World| {
            let list = advisor::advice(&content, world);
            list.iter().any(|a| a.title.contains("before it fades"))
        };
        let hold = |world: &mut World, points: i32| {
            let nation = world.strategy.as_mut().unwrap().nations.get_mut(&me);
            nation.unwrap().influence = points * 100;
        };
        hold(&mut world, 40);
        assert!(!advises(&world), "{player}");
        hold(&mut world, 260);
        assert!(advises(&world), "{player}");
    }
}

#[test]
fn pages_grow_in_every_kind_of_country_and_none_stays_out_of_reach() {
    let size = SIZES[0];
    for code in VARIED {
        let ctx = egui::Context::default();
        let mut app = anywhere(&ctx, code);
        settle(&ctx, &mut app, size);
        let first = rail(&app).len();
        assert!(first <= 4, "{code}: {:?}", rail(&app));
        let nuclear =
            |ctx: &egui::Context| ctx.data(|d| d.get_temp(egui::Id::unique("military-nuclear")));
        app.world.as_mut().unwrap().day = sim_core::CampaignDay::new(180);
        settle(&ctx, &mut app, size);
        assert_eq!(rail(&app).len(), 9, "{code}");
        // The list is gone by now, so nothing may be left behind on it.
        assert!(app.pages_to_come().is_empty());
        assert_eq!(nuclear(&ctx), Some(true), "{code}");
    }
}

#[test]
fn a_page_waits_for_the_situation_and_not_for_the_name() {
    let size = SIZES[0];
    let offered = |world: World| {
        let ctx = egui::Context::default();
        let mut app = app(&ctx, start("DEU"));
        app.content = world_content().clone().into();
        app.world = Some(world);
        settle(&ctx, &mut app, size);
        let nuclear = ctx.data(|d| d.get_temp(egui::Id::unique("military-nuclear")));
        let pages = [Tab::Finance, Tab::Military].map(|tab| app.page_shown(tab));
        // A warning about a page brings it as well.
        let warned = app.shell.marks.iter().any(|(tab, _)| *tab == Tab::Finance);
        (nuclear.unwrap_or(true), pages[0], pages[1], warned)
    };
    let content = world_content();
    for code in VARIED {
        let world = World::new(content, CountryId(code.into()), 2000).unwrap();
        let me = world.player.clone();
        let owes =
            world.debt_share(content, &me) >= 6_000 || world.debt_trouble(content, &me).is_some();
        let armed = world.nuclear_power(content, &me);
        let (nuclear, finance, military, warned) = offered(world.clone());
        assert_eq!((nuclear, finance), (armed, owes || warned), "{code}");
        // The same country in the other position sees the other pages.
        let mut other = world;
        let powers = &mut other.strategy.as_mut().unwrap().nuclear.nations;
        let mut arsenal = powers.values().find(|n| n.armed()).unwrap().clone();
        if armed {
            for leg in &mut arsenal.legs {
                leg.strength = 0;
            }
        }
        powers.insert(me.clone(), arsenal);
        let output = other.countries[&me].debt.0 * 10_000 / other.debt_share(content, &me).max(1);
        let debt = &mut other.countries.get_mut(&me).unwrap().debt.0;
        *debt = output.max(*debt);
        let (nuclear, finance, same, _) = offered(other);
        assert_eq!((nuclear, finance, same), (!armed, true, military), "{code}");
    }
}

#[test]
fn warnings_of_one_campaign_bring_no_pages_to_the_next() {
    let ctx = egui::Context::default();
    let mut app = app(&ctx, start("GBR"));
    app.shell.marks = vec![(Tab::Council, theme::WARN)];
    app.shell.fresh_pages = vec![Tab::Council];
    app.shell.forget_campaign();
    app.world = Some(start("FRA"));
    settle(&ctx, &mut app, SIZES[0]);
    assert!(!app.page_shown(Tab::Council) && app.shell.fresh_pages.is_empty());
}

#[test]
fn showing_every_page_can_be_undone_in_the_guide() {
    let ctx = egui::Context::default();
    let mut app = app(&ctx, settled("DEU"));
    app.guidance.saved.pages.all = true;
    app.tab = Tab::Guide;
    click(&ctx, &mut app, SIZES[0], "Show pages step by step");
    assert!(!app.guidance.saved.pages.all);
}

#[test]
fn an_envoy_is_said_to_win_only_a_state_that_could_follow() {
    let content = world_content();
    let (mut promises, mut plain) = (0, 0);
    let mut world = World::new(content, CountryId("DEU".into()), 2000).unwrap();
    for country in &content.countries {
        world.player = country.id.clone();
        let Some(suggest::Posting { code, follows }) = suggest::posting(content, &world) else {
            continue;
        };
        let card = tour::lesson(tour::Step::Envoy, content, &world, "").unwrap();
        assert_eq!(card.text.contains("follow your lead"), follows.is_some());
        let Some(months) = follows else {
            plain += 1;
            continue;
        };
        promises += 1;
        assert!(months > 0, "{} would win {code} at once", country.name);
        let target = CountryId(code.clone());
        let state = world.strategy.as_ref().unwrap();
        assert!(!state.has_pact(&country.id, &target, Pact::Alliance));
        if let Some(other) = content.country(&target) {
            assert!(
                other.gdp.units() * 5 <= country.gdp.units()
                    && other.population.0 <= country.population.0,
                "{} would lead {}",
                country.name,
                other.name
            );
        }
    }
    // Both wordings are met, by large and by small countries.
    assert!(promises > 0 && plain > 0, "{promises} {plain}");
}

/// Draw until the camera rests.
fn let_camera_rest(ctx: &egui::Context, app: &mut GameApp, clock: &mut f64) {
    for n in 0..200 {
        *clock += 0.05;
        let _ = crate::testing::frame(
            ctx,
            egui::RawInput {
                time: Some(*clock),
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1440.0, 900.0),
                )),
                ..Default::default()
            },
            |ui| app.render(ui),
        );
        // The first frames learn how much of the map the panels cover.
        if n >= 2 && app.map.at_rest() {
            return;
        }
    }
    panic!("the camera never rests");
}

#[test]
fn a_campaign_opens_and_loads_with_its_country_in_view() {
    let dir = std::env::temp_dir().join(format!("statecraft-opening-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // Large and tiny, on both sides of the map, and without the detailed atlas.
    for (code, atlas) in [("CAN", true), ("FJI", true), ("STP", false)] {
        let ctx = egui::Context::default();
        let mut clock = 0.0;
        let mut app = GameApp::from_context(
            &ctx,
            world_content().clone(),
            settings::Preferences::default(),
        );
        theme::install(&ctx);
        if atlas {
            app.map.use_atlas();
        }
        app.save_path = dir
            .join(format!("{code}-{atlas}.json"))
            .display()
            .to_string();
        let me = CountryId(code.into());
        let mut setup = new_game::Setup::new(world_content(), &me, 7, true).unwrap();
        setup.save_path = app.save_path.clone();
        app.begin_new_campaign(&setup, false).unwrap();
        app.shell.announced.insert((0, "opening".into()));
        let home = app.content.country(&me).unwrap();
        let (longitude, latitude) = (home.longitude as f32, home.latitude as f32);
        let_camera_rest(&ctx, &mut app, &mut clock);
        let (at, open) = app.map.on_screen(longitude, latitude);
        assert!(open.contains(at), "{code} opens at {at:?} of {open:?}");
        // Close enough to read the country, not the whole world.
        let zoom = app.map.camera.zoom;
        assert!(zoom >= 1.6, "{code}: {zoom}");

        app.save();
        app.map.camera = Default::default();
        app.load();
        let_camera_rest(&ctx, &mut app, &mut clock);
        let (at, open) = app.map.on_screen(longitude, latitude);
        assert!(open.contains(at), "{code} loads at {at:?} of {open:?}");
        assert!((app.map.camera.zoom - zoom).abs() < 0.1, "{code}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
