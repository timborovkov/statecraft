//! First situations: the problem that lies on the desk on 1 January 2000.
//!
//! A first situation is a short story that begins with the campaign itself instead of
//! waiting for a cause, so that the first card a player sees is about the country they
//! chose. It runs on the same cards, orders and effects as every other story.
//!
//! One table, `data/first-situations-2000.json`, gives every playable country a row: the
//! story it opens with, the scene the first card begins with and the sentence that greets
//! the player. Many countries can share a story, such as one about creditors, and each
//! tells it with a scene of its own. The rules read the table and know no country by name.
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
fn openings() -> impl Iterator<Item = &'static Opening> {
    written::OPENINGS.iter().chain(situations::OPENINGS)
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
    let opening = openings().find(|o| o.chain == row.story)?;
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

/// The first situation of a campaign, for whoever greets the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FirstSituation {
    pub lead: &'static str,
    pub ahead: &'static str,
    /// The card that still waits for an answer.
    pub decision: Option<u64>,
}
impl World {
    /// Lays the first situation on the player's desk before the first day begins.
    pub(crate) fn open_first_situation(&mut self, content: &Content) {
        let player = self.player.clone();
        let Some((.., chain)) = opening_of(&player).filter(|_| self.strategy.is_some()) else {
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
    fn a_story_fits_the_position_it_is_told_for() {
        let w = play("CHE", 2000);
        for country in &WORLD.countries {
            let id = &country.id;
            let is = |fact| w.story_fact(&WORLD, id, fact);
            let fits = match opening_of(id).unwrap().2.id {
                "day_throne" => is(If::Ruled(CROWN)),
                "day_soldiers" => is(If::Ruled(JUNTA)),
                "day_circle" => is(If::Ruled(CLOSED)),
                "day_europe" => is(If::Ruled(VOTE)),
                "day_surplus" => is(If::Over(Gauge::Wealth, 9_000)) && is(If::Peace),
                "day_schools" | "day_hunger" => is(If::Under(Gauge::Wealth, 3_000)),
                "day_truce" | "day_change" => is(If::Peace),
                _ => true,
            };
            assert!(fits, "{}", id.0);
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
        for o in openings() {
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
