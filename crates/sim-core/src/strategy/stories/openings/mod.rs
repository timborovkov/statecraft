//! First situations: the problem that lies on the desk on 1 January 2000.
//!
//! A first situation is a short story that begins with the campaign itself instead of
//! waiting for a cause, so that the first card a player sees is about the country they
//! chose. It runs on the same cards, orders and effects as every other story.
//!
//! Every opening has the same three parts:
//!
//! 1. A **situation** (`situations.rs`): a kind of position that any country can be in, with
//!    the facts that the world must measure for it, and shared answers and effects.
//! 2. A **row** in `data/first-situations-2000.json` for every playable country: the most
//!    pressing situation on that day, the scene the first card begins with and the sentence
//!    that greets the player.
//! 3. For some countries, **words** of their own for the situation (`written.rs`). They use
//!    the same kinds of effects, prices and sizes as the shared stories.
//!
//! The rules read these parts and know no country by name.
//!
//! **What is sourced and what is fiction.** The scene is the real position on that day; its
//! sources stand in the table. The answers, their prices and the later cards are invented.
mod situations;
mod written;

use super::*;
use crate::World;
use std::sync::OnceLock;

/// What a story needs besides its cards to open a campaign.
struct Opening {
    chain: &'static str,
    /// The focuses that answer the problem in the long run. The first one that the country
    /// has in its national plan and can still reach counts.
    goals: &'static [&'static str],
    /// What the player can look forward to once the first card is answered.
    ahead: &'static str,
}
/// A kind of position that any country can be in. Its answers and second card are shared.
struct Situation {
    /// What has to be measured in the world for a country to be in it.
    when: &'static [If],
    /// The kind of game it gives, in a word or two.
    game: &'static str,
    opening: Opening,
}
/// The words of one country for a situation that others can be in too.
struct Telling {
    /// The shared story of the situation it tells.
    of: &'static str,
    opening: Opening,
}
/// The row of one country.
#[derive(Deserialize)]
struct Row {
    code: String,
    story: String,
    scene: String,
    lead: String,
}
#[derive(Deserialize)]
struct Table {
    countries: Vec<Row>,
}
fn table() -> &'static [Row] {
    static TABLE: OnceLock<Table> = OnceLock::new();
    let read = || {
        let text = include_str!("../../../../../../data/first-situations-2000.json");
        serde_json::from_str(text).expect("the bundled first situations")
    };
    &TABLE.get_or_init(read).countries
}
fn row_of(id: &CountryId) -> Option<&'static Row> {
    table().iter().find(|r| r.code == id.0)
}
fn openings() -> impl Iterator<Item = (&'static Situation, &'static Opening)> {
    let of = |chain| {
        situations::SITUATIONS
            .iter()
            .find(|s| s.opening.chain == chain)
    };
    let told = written::TELLINGS.iter();
    told.filter_map(move |t| Some((of(t.of)?, &t.opening)))
        .chain(situations::SITUATIONS.iter().map(|s| (s, &s.opening)))
}
pub(super) fn opening_chains() -> impl Iterator<Item = &'static Chain> {
    written::CHAINS.iter().chain(situations::CHAINS)
}
/// The real position of a country on the first day, for the card that begins with it.
pub(super) fn scene_of(id: &CountryId) -> &'static str {
    row_of(id).map_or("", |r| &r.scene)
}
fn opening_of(id: &CountryId) -> Option<(&'static Row, &'static Opening, &'static Chain)> {
    let row = row_of(id)?;
    let (_, opening) = openings().find(|(_, o)| o.chain == row.story)?;
    let chain = opening_chains().find(|c| c.id == row.story)?;
    Some((row, opening, chain))
}
/// Whether a story begins with the campaign and never by a roll.
pub(super) fn opens_the_campaign(chain: &str) -> bool {
    opening_chains().any(|c| c.id == chain)
}

/// What waits for whoever starts with this country, for the start screen.
pub fn first_line(id: &CountryId) -> Option<&'static str> {
    opening_of(id).map(|(row, ..)| row.lead.as_str())
}

/// The kind of campaign a country opens with, for whoever compares countries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Opened {
    /// The shared situation. Two countries with the same one start in the same position.
    pub situation: &'static str,
    /// The kind of game it gives, in a word or two.
    pub game: &'static str,
    pub lead: &'static str,
}
pub fn opened_by(id: &CountryId) -> Option<Opened> {
    let row = row_of(id)?;
    let (s, _) = openings().find(|(_, o)| o.chain == row.story)?;
    Some(Opened {
        situation: s.opening.chain,
        game: s.game,
        lead: &row.lead,
    })
}

/// The first situation of a campaign, for whoever greets the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FirstSituation {
    pub lead: &'static str,
    pub ahead: &'static str,
    /// The card that still waits for an answer.
    pub decision: Option<u64>,
}
impl World {
    /// Whether the world measures the situation that the record names for a country.
    fn is_in_its_situation(&self, content: &Content, id: &CountryId) -> bool {
        let named = opened_by(id).map(|o| o.situation);
        (situations::SITUATIONS.iter())
            .filter(|s| Some(s.opening.chain) == named)
            .any(|s| s.when.iter().all(|f| self.story_fact(content, id, *f)))
    }
    /// Lays the first situation on the player's desk before the first day begins. The record
    /// says which situation is the most pressing, and the measured world has to agree.
    pub(crate) fn open_first_situation(&mut self, content: &Content) {
        let player = self.player.clone();
        let Some((.., chain)) = opening_of(&player)
            .filter(|_| self.strategy.is_some() && self.is_in_its_situation(content, &player))
        else {
            return;
        };
        self.begin(content, &player, chain, 0, None);
        self.open_story(content, chain.id, chain.steps[0].id);
    }
    /// The situation this campaign opened with, if the player's country has one.
    pub fn first_situation(&self) -> Option<FirstSituation> {
        self.strategy.as_ref()?;
        let (row, opening, chain) = opening_of(&self.player)?;
        let ledger = self.ledger(&self.player)?;
        let told = ledger.ended.contains_key(chain.id);
        if !told && !ledger.runs.iter().any(|r| r.chain == chain.id) {
            return None;
        }
        let first = card_key(chain.id, chain.steps[0].id);
        let waiting = self.st().decisions.iter().find(|d| d.event == first);
        Some(FirstSituation {
            lead: &row.lead,
            ahead: opening.ahead,
            decision: waiting.map(|d| d.id),
        })
    }
    /// The focus that answers the first situation in the long run.
    pub fn first_goal(&self, content: &Content) -> Option<&'static str> {
        self.first_situation()?;
        let (_, opening, _) = opening_of(&self.player)?;
        let plan = focus_plan(&self.player)?;
        // A system of rule or an earlier choice can close a focus: then the next one counts.
        let done = |g: &str| self.nation(&self.player).completed.iter().any(|c| c == g);
        let open = |g: &str| done(g) || !self.focus_path(content, &self.player, g).is_empty();
        let mut listed = opening.goals.iter().filter(|g| plan.focus(g).is_some());
        (listed.clone().find(|g| open(g)))
            .or_else(|| listed.next())
            .copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::LazyLock;
    static WORLD: LazyLock<Content> = LazyLock::new(|| Content::grand_strategy_world().unwrap());
    /// Rich and poor, large and tiny, at war and at peace, under every system of rule.
    const VARIED: [&str; 12] = [
        "GBR", "USA", "CHN", "PRK", "IRN", "SAU", "CIV", "KEN", "COD", "TON", "UZB", "BOL",
    ];
    fn play(code: &str, seed: u64) -> World {
        World::new(&WORLD, CountryId(code.into()), seed).unwrap()
    }
    fn first(w: &World) -> u64 {
        w.first_situation()
            .and_then(|s| s.decision)
            .expect("a card")
    }
    /// Moving the player is much faster than building another world.
    fn moved(base: &World, code: &str) -> World {
        let mut w = base.clone();
        w.st_mut().decisions.clear();
        w.ledger_mut(&base.player).runs.clear();
        w.player = CountryId(code.into());
        w.open_first_situation(&WORLD);
        w
    }
    fn answer(w: &mut World, option: usize) {
        let decision = first(w);
        let action = StrategyAction::ResolveDecision { decision, option };
        w.issue(&WORLD, Action::Strategy { action }).unwrap();
    }
    #[test]
    fn every_playable_country_opens_with_a_decision_of_its_own() {
        let (mut texts, mut leads) = (BTreeSet::new(), BTreeSet::new());
        let base = play("CHE", 2000);
        let mut shared: BTreeMap<&str, usize> = BTreeMap::new();
        for country in &WORLD.countries {
            let code = country.id.0.as_str();
            let (row, opening, chain) = opening_of(&country.id).expect(code);
            *shared.entry(chain.id).or_default() += 1;
            let w = moved(&base, code);
            assert_eq!(w.day.units(), 0);
            let card = w.decision_card(&WORLD, &w.st().decisions[0]).unwrap();
            assert_eq!(
                (w.st().decisions.len(), w.st().decisions[0].id),
                (1, first(&w))
            );
            assert!((2..=4).contains(&card.options.len()), "{code}");
            assert!(card.options.iter().any(|o| o.silent), "{code}");
            assert!(!card.text.contains(['{', '}']), "{code}: {}", card.text);
            assert!(card.text.len() < 640, "{code}: {}", card.text.len());
            // Its reason is the country's own, not a group that the answers happen to touch.
            let why = w.why_decision(&WORLD, &w.st().decisions[0]).unwrap();
            let since = "This has been on your desk since 1 January 2000.";
            assert_eq!(
                why,
                with_articles(&format!("{} {since}", row.lead)),
                "{code}"
            );
            // "the Netherlands" within a sentence, on this card and on those that follow.
            let options = card.options.iter().flat_map(|o| {
                let tags = o.tags.iter().map(|t| &t.text);
                [&o.label, &o.text].into_iter().chain(tags)
            });
            let shown = [&card.title, &card.caption, &card.text]
                .into_iter()
                .chain(options)
                .cloned();
            let later = chain.steps.iter().flat_map(|s| {
                let answers = s.choices.iter().flat_map(|c| [c.label, c.text]);
                [s.title, s.text].into_iter().chain(answers)
            });
            let later = later.map(|text| w.story_words(&WORLD, &country.id, None, text));
            for text in shown.chain(later) {
                assert_eq!(with_articles(&text), text, "{code}");
            }
            assert!(texts.insert(card.text), "{code} reads like another country");
            assert!(leads.insert(&row.lead), "{code}");
            assert!(chain.steps[0].text.starts_with("{scene}"), "{code}");
            assert!(!row.scene.is_empty(), "{code}");
            // A card written for one country is told by that country.
            let theirs = |scope| matches!(scope, Scope::Nation(n) if n != code);
            assert!(!theirs(chain.scope), "{code}: {}", chain.id);
            if chain.scope != Scope::System(ANY) {
                let plan = focus_plan(&country.id).unwrap();
                let known = opening.goals.iter().all(|g| plan.focus(g).is_some());
                assert!(known, "{code}: {:?}", opening.goals);
            }
            let goal = w.first_goal(&WORLD).unwrap();
            let path = w.focus_path(&WORLD, &w.player, goal);
            assert!(!path.is_empty(), "{code}: {} of {:?}", goal, opening.goals);
            // Only the player has one.
            assert!(
                w.st().stories.nations.iter().all(|(id, l)| *id == w.player
                    || l.runs.iter().all(|r| !opens_the_campaign(&r.chain)))
            );
        }
        assert_eq!(leads.len(), table().len(), "a row nobody can play");
        // No story becomes the text that everybody gets.
        assert!(shared.values().all(|n| *n <= 16), "{shared:?}");
        assert!(
            opening_chains().all(|c| shared.contains_key(c.id)),
            "{shared:?}"
        );
    }
    #[test]
    fn every_country_opens_with_a_situation_that_is_measured_in_it() {
        let w = play("CHE", 2000);
        let mut wrong = vec![];
        for country in &WORLD.countries {
            if !w.is_in_its_situation(&WORLD, &country.id) {
                wrong.push((&country.id.0, opened_by(&country.id).unwrap().situation));
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
        for s in situations::SITUATIONS {
            let fits = |c: &&crate::CountryDefinition| {
                (s.when.iter()).all(|f| w.story_fact(&WORLD, &c.id, *f))
            };
            let count = WORLD.countries.iter().filter(fits).count();
            // It can be true of other countries as well, and is not true of all of them.
            assert!(
                (2..WORLD.countries.len()).contains(&count),
                "{}",
                s.opening.chain
            );
            let named = |f: &If| matches!(f, If::Among(_) | If::Keeps(_));
            assert!(!s.when.iter().any(named), "{}", s.opening.chain);
        }
    }
    #[test]
    fn without_its_situation_a_country_does_not_get_the_story() {
        let base = play("SWZ", 2000);
        let mut w = base.clone();
        w.st_mut().decisions.clear();
        w.ledger_mut(&base.player).runs.clear();
        w.polity_mut(&base.player).regime = Regime::Parliamentary;
        w.open_first_situation(&WORLD);
        assert!(w.st().decisions.is_empty() && w.first_situation().is_none());
    }
    #[test]
    fn words_of_one_country_grant_nothing_that_the_shared_stories_do_not() {
        type Limits = BTreeMap<String, (i32, i32)>;
        fn measure<'a>(chains: impl Iterator<Item = &'a Chain>) -> (Limits, [i32; 2], [usize; 2]) {
            let (mut sizes, mut price, mut answers) = (Limits::new(), [0, 0], [usize::MAX, 0]);
            for step in chains.flat_map(|c| c.steps) {
                answers = [
                    answers[0].min(step.choices.len()),
                    answers[1].max(step.choices.len()),
                ];
                for c in step.choices {
                    price = [price[0].max(c.influence), price[1].max(c.cash)];
                    let g = c.gamble.iter().flat_map(|g| g.good.iter().chain(g.bad));
                    for fx in c.sure.iter().chain(g) {
                        let (kind, size) = match *fx {
                            Fx::Now(k, v) => (format!("now {k:?}"), v),
                            Fx::For(k, v, _) => (format!("for {k:?}"), v),
                            Fx::Mood(_, v) => ("mood".into(), v),
                            Fx::People(_, v) => ("people".into(), v),
                            Fx::Legit(v) => ("legitimacy".into(), v),
                            Fx::Unrest(v) => ("unrest".into(), v),
                            Fx::Votes(v) => ("votes".into(), v),
                            _ => (format!("{fx:?}"), 0),
                        };
                        let at = sizes.entry(kind).or_insert((0, 0));
                        *at = (at.0.min(size), at.1.max(size));
                    }
                }
            }
            (sizes, price, answers)
        }
        let (shared, price, answers) =
            measure(chains().filter(|c| matches!(c.scope, Scope::System(_))));
        let (own, own_price, own_answers) = measure(written::CHAINS.iter());
        let mut beyond = vec![];
        for (kind, (low, high)) in &own {
            let limit = shared.get(kind);
            if limit.is_none_or(|(l, h)| low < l || high > h) {
                beyond.push(format!("{kind} {low}..{high}, shared {limit:?}"));
            }
        }
        assert!(beyond.is_empty(), "{beyond:#?}");
        assert!(
            own_price[0] <= price[0] && own_price[1] <= price[1],
            "{own_price:?} {price:?}"
        );
        assert!(own_answers[0] >= answers[0] && own_answers[1] <= answers[1]);
        for t in written::TELLINGS {
            assert!(
                situations::SITUATIONS
                    .iter()
                    .any(|s| s.opening.chain == t.of)
            );
            let chain = written::CHAINS
                .iter()
                .find(|c| c.id == t.opening.chain)
                .unwrap();
            let free = |s: &&Step| s.choices.iter().all(|c| c.rule == ANY);
            assert!(chain.steps.iter().all(|s| free(&s)), "{}", chain.id);
        }
    }
    #[test]
    fn every_line_is_a_plain_sentence() {
        for r in table() {
            assert!(
                r.lead.len() < 130 && r.lead.ends_with(['.', '?']),
                "{}",
                r.lead
            );
            assert!(r.scene.len() < 200, "{}", r.scene);
            for text in [&r.lead, &r.scene] {
                assert!(text.starts_with(char::is_uppercase), "{text}");
                assert!(
                    !text.contains(['—', '_', '{']) && !text.contains("  "),
                    "{text}"
                );
            }
        }
        for (s, o) in openings() {
            assert!(s.game.len() < 20 && s.game.ends_with('.'), "{}", s.game);
            assert!(o.ahead.len() < 80 && o.ahead.ends_with('.'), "{}", o.ahead);
            let chain = opening_chains().find(|c| c.id == o.chain).expect(o.chain);
            assert!(chain.cause.is_empty(), "{}: it cannot wait", o.chain);
        }
        assert_eq!(openings().count(), opening_chains().count());
    }
    #[test]
    fn every_first_answer_is_remembered_by_the_second_card() {
        let base = play("CHE", 2000);
        for chain in opening_chains() {
            let row = table().iter().find(|r| r.story == chain.id).unwrap();
            let mut told = BTreeSet::new();
            let open = moved(&base, &row.code);
            for option in 0..chain.steps[0].choices.len() {
                let mut w = open.clone();
                w.nation_mut(&open.player).influence = 20_000;
                answer(&mut w, option);
                // The card is read where the story stands, without waiting for its day.
                let run = &w.ledger(&w.player).unwrap().runs[0];
                assert_eq!(run.step, chain.steps[1].id, "{}", chain.id);
                let wait = run.due.units();
                assert!((30..=45).contains(&wait), "{}: {wait}", chain.id);
                w.open_story(&WORLD, chain.id, chain.steps[1].id);
                let d = w.st().decisions.last().unwrap();
                told.insert(w.decision_card(&WORLD, d).unwrap().text);
            }
            assert_eq!(told.len(), chain.steps[0].choices.len(), "{}", chain.id);
        }
    }
    #[test]
    fn the_second_card_comes_soon_after_the_answer() {
        for code in ["KEN", "TON"] {
            let mut w = play(code, 2000);
            answer(&mut w, 3);
            let second = opening_of(&w.player).unwrap().2.steps[1];
            let day = (0..70).find_map(|_| {
                w.advance(&WORLD, DaySpan::new(1)).unwrap();
                let open = &w.st().decisions;
                open.iter()
                    .any(|d| d.event.ends_with(&format!(":{}", second.id)))
                    .then(|| w.day.units())
            });
            assert!(day.is_some_and(|d| d >= 30), "{code}: {day:?}");
        }
    }
    #[test]
    fn campaigns_with_a_first_situation_save_and_replay() {
        for code in VARIED {
            let mut w = play(code, 2000);
            assert_eq!(
                w.hash(),
                play(code, 2000).hash(),
                "{code}: same seed, same start"
            );
            assert!(w.ledger(&w.player).unwrap().shown.is_empty());
            answer(&mut w, 3);
            w.advance(&WORLD, DaySpan::new(3)).unwrap();
            let place =
                std::env::temp_dir().join(format!("opening-{code}-{}.json", std::process::id()));
            crate::persistence::save(&place, &w, &WORLD).unwrap();
            let back = crate::persistence::load(&place, &WORLD).unwrap();
            std::fs::remove_file(&place).unwrap();
            assert_eq!(back.hash(), w.hash(), "{code}");
            let again = crate::persistence::replay(&back, &WORLD).unwrap();
            assert_eq!(again.hash(), w.hash(), "{code}");
        }
    }
    #[test]
    fn a_first_situation_never_begins_by_a_roll() {
        for code in ["GBR", "KEN", "SAU"] {
            let mut w = play(code, 7);
            let me = w.player.clone();
            *w.ledger_mut(&me) = StoryLedger::default();
            for day in (50..6_000).step_by(30) {
                w.day = CampaignDay::new(day);
                w.start_story(&WORLD, &me);
                let l = w.ledger_mut(&me);
                assert!(l.runs.iter().all(|r| !opens_the_campaign(&r.chain)));
                l.runs.clear();
            }
        }
    }
}
