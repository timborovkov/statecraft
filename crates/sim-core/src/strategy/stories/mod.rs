//! Stories: chains of decisions whose earlier answers matter months or years later.
//!
//! A chain belongs to one power, to a kind of regime, to any government, or to the
//! whole world. It starts because the simulated world gives it a cause, never on a
//! date, and it moves on through the same decision cards, orders and effects as every
//! other event. Governments run by the computer live through the same chains.
//!
//! **What is background and what is fiction.** The situation a national chain grows out
//! of (an economy that leans on oil, a population that ages, a border that is disputed)
//! is common knowledge about the country around 1 January 2000. Everything that happens
//! in a chain is invented: no event after that date is retold, no person, company, party
//! or armed group is named, and every price, chance and effect is an authored game value.
mod bubble_run;
mod bubbles;
mod cast;
mod effects;
mod estimate;
mod lines;
mod run;
mod since;
mod situations;
mod view;
mod why;

mod americas;
mod answers;
mod asia;
mod awaited;
#[path = "../roster/canada/stories.rs"]
mod canada;
mod character;
mod constitution;
#[path = "../roster/deeds/americas.rs"]
mod deeds_americas;
#[path = "../roster/deeds/asia.rs"]
mod deeds_asia;
#[path = "../roster/deeds/europe_east.rs"]
mod deeds_europe_east;
#[path = "../roster/deeds/europe_west.rs"]
mod deeds_europe_west;
#[path = "../roster/deeds/mideast_africa.rs"]
mod deeds_mideast_africa;
#[path = "../roster/egypt/stories.rs"]
mod egypt;
mod europe;
#[path = "../roster/finland/stories.rs"]
mod finland;
#[path = "../roster/italy/stories.rs"]
mod italy;
mod mideast_africa;
mod minds;
mod occasions;
mod openings;
#[path = "../roster/pakistan/stories.rs"]
mod pakistan;
mod places;
#[path = "../roster/poland/stories.rs"]
mod poland;
mod regimes;
mod russia;
mod shared;
#[path = "../roster/south_korea/stories.rs"]
mod south_korea;
mod threads;
mod threads_land;
mod threads_state;
mod threads_world;
#[path = "../roster/turkey/stories.rs"]
mod turkey;
#[path = "../roster/ukraine/stories.rs"]
mod ukraine;
mod world;

pub(in crate::strategy) use answers::answer_words;
pub use bubble_run::*;
pub use cast::StoryCast;
pub use lines::*;
pub use openings::{FirstSituation, Opened, first_line, opened_by};
pub use view::*;

use super::*;
use cast::Part;
use std::collections::BTreeSet;

/// Days a story's mark on groups, legitimacy, unrest and loyalty lasts.
const STORY_MEMORY_DAYS: u32 = 540;
/// Quiet days between two cards, in ordinary times and in war or crisis.
pub const STORY_GAP: u32 = 80;
pub const STORY_GAP_IN_TROUBLE: u32 = 170;
/// No story or occasion comes while this many cards lie within the last 365 days.
pub const STORY_YEARLY: usize = 4;
pub const STORY_YEARLY_IN_TROUBLE: usize = 2;
/// Chains one government lives through at the same time.
const STORY_RUNS: usize = 3;
/// A shared story is news in one country in so many at a time, and stays away from the
/// others until this many days have passed since it ended there.
const STORY_SPREAD: usize = 12;
const STORY_ELSEWHERE: u32 = 730;
const STORY_PREFIX: &str = "story:";
/// Dated events of the pack that retell disasters nobody could foresee on 1 January
/// 2000. Shared chains tell stories of the same kind, with causes and without a date.
const RETIRED_EVENTS: [&str; 4] = ["dotcom", "september", "epidemic", "tsunami"];

// ---- Saved state -----------------------------------------------------------------

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct StoryState {
    pub nations: BTreeMap<CountryId, StoryLedger>,
    /// Last day each world story began.
    pub world: BTreeMap<String, CampaignDay>,
    /// Share and house prices, by government.
    #[serde(default)]
    pub bubbles: BTreeMap<CountryId, BubbleRecord>,
    /// How far the occasions agreed before the campaign have been prepared.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub awaited: BTreeMap<String, u32>,
}
/// What one government is living through and what it has done before.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct StoryLedger {
    pub runs: Vec<StoryRun>,
    /// Chain to the day it last ended.
    pub ended: BTreeMap<String, CampaignDay>,
    /// Choices that later chapters remember.
    pub marks: BTreeMap<String, CampaignDay>,
    /// Situations that hold in this country, and since when.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub situations: BTreeMap<String, CampaignDay>,
    /// Days on which cards were shown within the last year.
    pub shown: Vec<CampaignDay>,
    /// Occasional events a computer-run government has already met.
    pub met: BTreeMap<String, CampaignDay>,
    /// Stories the player has lived through, told in full, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tales: Vec<StoryTale>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StoryRun {
    pub chain: String,
    pub step: String,
    /// Chapters already answered.
    pub chapter: u8,
    pub since: CampaignDay,
    pub due: CampaignDay,
    /// Where in the world it happens, for stories that have a place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    /// What the government did that this grew out of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<StoryCause>,
    /// Who and what it is about, for stories that leave it open.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cast: Option<StoryCast>,
    /// The answers given so far.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub told: Vec<StoryBeat>,
}

// ---- The language chains are written in --------------------------------------------

/// Systems of rule as a set of bits.
type Rule = u8;
const VOTE: Rule = 0b0000_0001;
const PARTY: Rule = 0b0000_0010;
const CROWN: Rule = 0b0000_0100;
const CLERGY: Rule = 0b0000_1000;
const JUNTA: Rule = 0b0001_0000;
const PERSON: Rule = 0b0010_0000;
const CLOSED: Rule = PARTY | CROWN | CLERGY | JUNTA | PERSON;
const ANY: Rule = VOTE | CLOSED;
fn rule_of(regime: &Regime) -> Rule {
    match regime {
        Regime::Parliamentary | Regime::Presidential | Regime::SemiPresidential => VOTE,
        Regime::SingleParty => PARTY,
        Regime::AbsoluteMonarchy => CROWN,
        Regime::Theocracy => CLERGY,
        Regime::Military => JUNTA,
        Regime::Personalist => PERSON,
    }
}

/// One consequence, always through a system that already exists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fx {
    /// At once.
    Now(EffectKind, i32),
    /// For a number of days.
    For(EffectKind, i32, u32),
    /// Opinion with one power, with a part of the cast, or with "all".
    With(&'static str, i32),
    /// Opinion with the two countries that sell most of a good.
    Sellers(Good, i32),
    /// How far one power trusts this government's word.
    Trust(&'static str, i32),
    /// Influence share across a region.
    Region(&'static str, i32),
    /// Influence share in one smaller state, and that state's stability.
    Land(&'static str, i32, i32),
    Mood(GroupKind, i32),
    /// Loyalists gained (or, below zero, radicals) in one social group.
    People(SocialGroup, i32),
    Legit(i32),
    Unrest(i32),
    /// Loyalty of the inner circle; closed systems only.
    Loyal(i32),
    /// How settled the succession is; closed systems only.
    Heir(i32),
    /// Tenths of a percent of the vote for the governing party; elected systems only.
    Votes(i32),
    Infamy(i32),
    /// Levels of one industry.
    Plant(Good, i32),
    /// Levels of the industry the storyline is about.
    Works(i32),
    /// Points of research.
    Science(i32),
    /// Heat in a dispute; wears off like any other recent event.
    Heat(FlashpointId, i32),
    /// This power answers with an arms embargo and technology controls.
    Sanction(&'static str),
    /// This power lifts the sanctions it has imposed.
    Relief(&'static str),
}
/// Something measurable about a country or the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Gauge {
    Approval,
    Legitimacy,
    Unrest,
    /// Debt in percent of a year's GDP.
    Debt,
    Administration,
    Prestige,
    Energy,
    Food,
    Tension,
    /// How far this government's own history has gone: one for every three national
    /// focuses finished or stories concluded, which a busy government reaches in a year.
    /// The calendar plays no part in it.
    Course,
    /// Years the present leadership has governed.
    Office,
    /// Technologies known.
    Science,
    /// Opening output per head, in dollars.
    Wealth,
    /// Millions of people.
    People,
    /// Percent who live in towns.
    Towns,
    /// Peoples with at least a twentieth of the population each.
    Peoples,
    /// Languages that at least a twentieth of the population each speak at home.
    Tongues,
    Navy,
    /// How fast prices rise, in percent a year.
    Prices,
    /// Days until the next vote; far away where nobody votes.
    Vote,
}
/// Families of faith, as the table of peoples groups them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Family {
    Islam,
    Christian,
}
/// A fact about the simulated world that a cause, a chance or a sentence depends on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum If {
    /// An earlier choice left this mark.
    Did(&'static str),
    Over(Gauge, i32),
    Under(Gauge, i32),
    Likes(&'static str, i32),
    Dislikes(&'static str, i32),
    Hot(FlashpointId, i32),
    Cool(FlashpointId, i32),
    /// Price index of a good, 100 being the opening price.
    Dear(Good, i32),
    Cheap(Good, i32),
    Makes(Good, i32),
    Happy(GroupKind, i32),
    Ruled(Rule),
    Peace,
    Sanctioned,
    Lives(Statute),
    /// Free elections, or their end, are being prepared.
    Opening,
    Closing,
    /// No border on land: the sea is all round.
    Alone,
    /// The country has a monarch.
    Throne,
    /// People expect a parliament and have none.
    NoVote,
    /// At least this percent of the people belong to a family of faith.
    Faithful(Family, i32),
    /// Most fields need rain. Farms in a desert live on rivers and wells.
    RainFed,
    /// At least one province reaches the sea.
    Port,
    /// Output of a good, million dollars a year at the prices of 2000.
    Output(Good, i64),
    /// The country governs this province.
    Keeps(&'static str),
    /// One of these countries: its land, neighbours or trade are what the story is about.
    Among(&'static [&'static str]),
    /// A treaty with another country is in force.
    Bound,
    /// A crisis or a war with another country ended not long ago.
    Shaken,
    /// At least this much ill will between this country and a neighbour.
    ColdBorder(i32),
    /// The opposite of another fact.
    No(&'static If),
    /// At least one of these.
    Either(&'static [If]),
}
/// A fact, what it adds to a chance, and how the card explains it.
type Swing = (If, i32, &'static str);
/// What a gamble leans on besides the swings written for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lean {
    /// Legitimacy: will people follow?
    Home,
    /// Administration: can the state deliver?
    Desk,
    /// Prestige: will other capitals listen?
    Abroad,
    /// Readiness: can the forces do it?
    Force,
    /// Loyalty in closed systems, approval in elected ones.
    Circle,
    /// Nobody's hand is on this die.
    Luck,
}
/// A mark later chapters remember, and one sentence that tells what happened.
type Fate = (&'static str, &'static str);
/// The next step and the days until it, earliest and latest.
type Next = (&'static str, u32, u32);
#[derive(Clone, Copy, Debug)]
struct Gamble {
    percent: i32,
    lean: Lean,
    swings: &'static [Swing],
    good: &'static [Fx],
    bad: &'static [Fx],
    /// What came of it, if it went well and if not.
    fate: Option<(Fate, Fate)>,
}
#[derive(Clone, Copy, Debug)]
struct Choice {
    label: &'static str,
    text: &'static str,
    rule: Rule,
    influence: i32,
    /// Ten-thousandths of GDP.
    cash: i32,
    sure: &'static [Fx],
    gamble: Option<Gamble>,
    mark: Option<&'static str>,
    /// One sentence that tells, in hindsight, what was done.
    tale: Option<&'static str>,
    /// Where the story goes; after a gamble, first if it went well, then if not.
    next: Option<Next>,
    other: Option<Next>,
}
#[derive(Clone, Copy, Debug)]
struct Step {
    id: &'static str,
    title: &'static str,
    icon: &'static str,
    text: &'static str,
    /// Its place in a storyline.
    act: Option<StoryAct>,
    /// Sentences added when a fact holds: how the past comes back.
    echoes: &'static [(If, &'static str)],
    choices: &'static [Choice],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scope {
    Nation(&'static str),
    /// Every government under one of these systems of rule.
    System(Rule),
    /// Reaches every government at about the same time.
    World,
}
#[derive(Clone, Copy, Debug)]
struct Chain {
    id: &'static str,
    title: &'static str,
    scope: Scope,
    /// The policies it grows out of. A chain with roots is a storyline: it never begins by
    /// lot, but always some weeks after one of these focuses was finished.
    roots: &'static [Root],
    /// For a story that begins by lot: the focuses that deal with its subject, the closest
    /// first. An empty list means that it is about the government itself and its time in
    /// office. None for stories of the whole world.
    ties: Option<&'static [&'static str]>,
    /// What the card shows where no plan deals with the subject.
    shown: Gauge,
    /// Lasting situations it can grow out of as well, whatever the plan says.
    stirs: &'static [Root],
    /// The systems of rule it makes sense under.
    under: Rule,
    /// Who and what it speaks of; a country without them does not live through it.
    needs: &'static [Part],
    /// All of these must hold before it can begin.
    cause: &'static [If],
    /// Each of these that holds makes it more likely, by so many tenths.
    drive: &'static [(If, i32)],
    /// Years before it can come back; 0 means once in a campaign.
    rest: u32,
    /// The world market feels it too.
    market: Option<(Shock, i32)>,
    steps: &'static [Step],
}
const fn chain(
    id: &'static str,
    title: &'static str,
    scope: Scope,
    cause: &'static [If],
    steps: &'static [Step],
) -> Chain {
    Chain {
        id,
        title,
        scope,
        roots: &[],
        ties: None,
        shown: Gauge::Administration,
        stirs: &[],
        under: ANY,
        needs: &[],
        cause,
        drive: &[],
        rest: 0,
        market: None,
        steps,
    }
}
impl Chain {
    const fn grows(mut self, roots: &'static [Root]) -> Self {
        self.roots = roots;
        self
    }
    const fn tied(mut self, ties: &'static [&'static str]) -> Self {
        self.ties = Some(ties);
        self
    }
    const fn shown(mut self, gauge: Gauge) -> Self {
        self.shown = gauge;
        self
    }
    const fn stirred(mut self, stirs: &'static [Root]) -> Self {
        self.stirs = stirs;
        self
    }
    const fn under(mut self, rule: Rule) -> Self {
        self.under = rule;
        self
    }
    const fn about(mut self, needs: &'static [Part]) -> Self {
        self.needs = needs;
        self
    }
    fn storyline(&self) -> bool {
        !self.roots.is_empty()
    }
    const fn driven(mut self, drive: &'static [(If, i32)]) -> Self {
        self.drive = drive;
        self
    }
    const fn again(mut self, years: u32) -> Self {
        self.rest = years;
        self
    }
    const fn shakes(mut self, shock: Shock, percent: i32) -> Self {
        self.market = Some((shock, percent));
        self
    }
    fn step(&self, id: &str) -> Option<&'static Step> {
        self.steps.iter().find(|s| s.id == id)
    }
    /// The systems of rule under which it can be told.
    fn rules(&self) -> Rule {
        self.under
            & match self.scope {
                Scope::System(rule) => rule,
                Scope::Nation(_) | Scope::World => ANY,
            }
    }
}
const fn step(
    id: &'static str,
    title: &'static str,
    icon: &'static str,
    text: &'static str,
    choices: &'static [Choice],
) -> Step {
    Step {
        id,
        title,
        icon,
        text,
        act: None,
        echoes: &[],
        choices,
    }
}
impl Step {
    const fn act(mut self, act: StoryAct) -> Self {
        self.act = Some(act);
        self
    }
    const fn echo(mut self, echoes: &'static [(If, &'static str)]) -> Self {
        self.echoes = echoes;
        self
    }
    /// What happens if nobody answers: the last open answer that costs nothing.
    fn silence(&self, rule: Rule) -> Option<usize> {
        (self.choices.iter()).rposition(|c| c.rule & rule != 0 && c.influence == 0 && c.cash == 0)
    }
}
const fn choose(label: &'static str, text: &'static str) -> Choice {
    Choice {
        label,
        text,
        rule: ANY,
        influence: 0,
        cash: 0,
        sure: &[],
        gamble: None,
        mark: None,
        tale: None,
        next: None,
        other: None,
    }
}
impl Choice {
    /// How the choice is told later.
    const fn told(mut self, tale: &'static str) -> Self {
        self.tale = Some(tale);
        self
    }
    /// How a gamble is told later, and the marks its two ends leave.
    const fn fates(mut self, good: Fate, bad: Fate) -> Self {
        if let Some(g) = &mut self.gamble {
            g.fate = Some((good, bad));
        }
        self
    }
    /// Every mark this answer can leave.
    fn marks(&self) -> impl Iterator<Item = &'static str> {
        let fate = self.gamble.and_then(|g| g.fate);
        self.mark
            .into_iter()
            .chain(fate.into_iter().flat_map(|(a, b)| [a.0, b.0]))
    }
    /// Only under these systems of rule.
    const fn only(mut self, rule: Rule) -> Self {
        self.rule = rule;
        self
    }
    const fn pay(mut self, influence: i32, cash: i32) -> Self {
        self.influence = influence;
        self.cash = cash;
        self
    }
    const fn does(mut self, sure: &'static [Fx]) -> Self {
        self.sure = sure;
        self
    }
    const fn odds(
        mut self,
        percent: i32,
        lean: Lean,
        swings: &'static [Swing],
        good: &'static [Fx],
        bad: &'static [Fx],
    ) -> Self {
        self.gamble = Some(Gamble {
            percent,
            lean,
            swings,
            good,
            bad,
            fate: None,
        });
        self
    }
    const fn mark(mut self, mark: &'static str) -> Self {
        self.mark = Some(mark);
        self
    }
    /// The next step, whatever the dice say.
    const fn then(mut self, step: &'static str, from: u32, to: u32) -> Self {
        self.next = Some((step, from, to));
        self.other = Some((step, from, to));
        self
    }
    const fn won(mut self, step: &'static str, from: u32, to: u32) -> Self {
        self.next = Some((step, from, to));
        self
    }
    const fn lost(mut self, step: &'static str, from: u32, to: u32) -> Self {
        self.other = Some((step, from, to));
        self
    }
}

/// Everything the chain modules need to write with.
mod prelude {
    pub(super) use super::EffectKind::*;
    pub(super) use super::Fx::*;
    pub(super) use super::Gauge as G;
    pub(super) use super::If::*;
    pub(super) use super::Lean::*;
    pub(super) use super::Scope::{Nation, System, World};
    pub(super) use super::cast::Part as P;
    pub(super) use super::cast::{FRIEND, NEAR, OTHER, RIVAL};
    pub(super) use super::{
        ANY, CLERGY, CLOSED, CROWN, Chain, Family, FlashpointId as At, Good, GroupKind as Of,
        JUNTA, MECCA, PARTY, PERSON, Shock, SocialGroup as Folk, Statute, StoryAct as Act, VOTE,
        chain, choose, step,
    };
}
fn chains() -> impl Iterator<Item = &'static Chain> {
    [
        europe::CHAINS,
        russia::CHAINS,
        americas::CHAINS,
        asia::CHAINS,
        mideast_africa::CHAINS,
        regimes::CHAINS,
        constitution::CHAINS,
        shared::CHAINS,
        character::CHAINS,
        places::CHAINS,
        world::CHAINS,
        threads::CHAINS,
        threads_land::CHAINS,
        threads_state::CHAINS,
        threads_world::CHAINS,
        deeds_americas::CHAINS,
        deeds_asia::CHAINS,
        deeds_europe_east::CHAINS,
        deeds_europe_west::CHAINS,
        deeds_mideast_africa::CHAINS,
        bubbles::CHAINS,
        italy::CHAINS,
        turkey::CHAINS,
        pakistan::CHAINS,
        poland::CHAINS,
        ukraine::CHAINS,
        finland::CHAINS,
        south_korea::CHAINS,
        canada::CHAINS,
        egypt::CHAINS,
    ]
    .into_iter()
    .flatten()
    .chain(openings::opening_chains())
}
/// National chains written for one power.
pub(in crate::strategy) fn own_chains(code: &str) -> usize {
    chains()
        .filter(|c| matches!(c.scope, Scope::Nation(n) if n == code))
        .count()
}
fn find_chain(id: &str) -> Option<&'static Chain> {
    chains().find(|c| c.id == id)
}
/// The event key a decision card carries for a story.
fn card_key(chain: &str, step: &str) -> String {
    format!("{STORY_PREFIX}{chain}:{step}")
}
fn read_key(key: &str) -> Option<(&'static Chain, &'static Step)> {
    let (chain, step) = key.strip_prefix(STORY_PREFIX)?.split_once(':')?;
    let chain = find_chain(chain)?;
    Some((chain, chain.step(step)?))
}
/// Whether an open decision belongs to a story rather than to the pack.
pub(super) fn is_story(event: &str) -> bool {
    event.starts_with(STORY_PREFIX)
}
/// Whether the calendar of the pack no longer announces this event.
pub(super) fn story_retires(event: &str) -> bool {
    RETIRED_EVENTS.contains(&event)
}

impl World {
    fn ledger(&self, id: &CountryId) -> Option<&StoryLedger> {
        self.st().stories.nations.get(id)
    }
    fn ledger_mut(&mut self, id: &CountryId) -> &mut StoryLedger {
        self.st_mut().stories.nations.entry(id.clone()).or_default()
    }
    pub(super) fn stories_validate(&self) -> Result<(), String> {
        let state = self.st();
        let day = self.day;
        let fail = |what: &str| Err(format!("Invalid stories: {what}"));
        if state
            .stories
            .nations
            .keys()
            .any(|id| !state.nations.contains_key(id))
        {
            return fail("unknown government");
        }
        if state
            .stories
            .world
            .iter()
            .any(|(c, d)| *d > day || find_chain(c).is_none_or(|c| c.scope != Scope::World))
        {
            return fail("world stories");
        }
        let mut open = BTreeSet::new();
        for d in &state.decisions {
            if d.event.starts_with(STORY_PREFIX) {
                let run = read_key(&d.event).and_then(|(c, s)| {
                    let runs = &self.ledger(&self.player)?.runs;
                    runs.iter().find(|r| r.chain == c.id && r.step == s.id)
                });
                if run.is_none() || !open.insert(&d.event) {
                    return fail("a card without its story");
                }
            }
        }
        for (id, l) in &state.stories.nations {
            let mut told = BTreeSet::new();
            if l.runs.len() > STORY_RUNS + 8
                || l.runs.iter().any(|r| {
                    find_chain(&r.chain).is_none_or(|c| {
                        c.step(&r.step).is_none()
                            || matches!(c.scope, Scope::Nation(n) if n != id.0)
                    }) || r.cast.as_ref().is_some_and(|c| !c.known(self))
                        || r.since > day
                        || r.due < r.since
                        || !told.insert(&r.chain)
                })
            {
                return fail(&format!("chapters of {}", id.0));
            }
            let sound = |told: &[StoryBeat], cause: &Option<StoryCause>, chain: &str| {
                find_chain(chain).is_some_and(|c| {
                    told.len() <= STORY_BEATS
                        && told.iter().all(|b| {
                            b.day <= day
                                && (c.step(&b.step))
                                    .is_some_and(|s| usize::from(b.option) < s.choices.len())
                        })
                        && cause
                            .as_ref()
                            .is_none_or(|x| x.day <= day && c.may_come_of(x))
                })
            };
            if l.runs.iter().any(|r| !sound(&r.told, &r.cause, &r.chain))
                || l.tales.len() > STORY_TALES
                || l.tales.iter().any(|t| {
                    t.ended > day || t.since > t.ended || !sound(&t.told, &t.cause, &t.chain)
                })
            {
                return fail(&format!("what is told of {}", id.0));
            }
            if l.ended
                .iter()
                .any(|(c, d)| *d > day || find_chain(c).is_none())
                || l.marks.values().chain(l.met.values()).any(|d| *d > day)
                || (l.situations.iter())
                    .any(|(s, d)| *d > day || situations::situation(s).is_none())
                || l.shown.iter().any(|d| *d > day)
                || l.shown.len() > 16
            {
                return fail(&format!("memory of {}", id.0));
            }
        }
        self.bubbles_validate()
    }
}

#[cfg(test)]
mod answers_check;
#[cfg(test)]
pub(super) use answers_check::cards_of;
#[cfg(test)]
mod tests;
