//! Storylines: stories that grow out of what this government did.
//!
//! Other stories begin by lot when the world gives them a cause. A storyline has a
//! *root*: a national focus the government finished. Some weeks later its first card
//! arrives and says which decision it comes from. One or two turns follow, then a climax
//! where something has to give, then an aftermath that depends on the road taken.
//!
//! Every answer is kept with its date, so that each card can say what led to it and the
//! whole story can be read again when it is over.
use super::super::focus::focus_plan;
use super::*;

/// A focus, and one sentence on how the story follows from it.
pub(super) type Root = (&'static str, &'static str);

/// Days after its root before a storyline may begin, and after which it no longer does.
const ROOT_WAIT: u32 = 30;
const ROOT_FRESH: u32 = 1100;
/// The first card comes at most this many days after the storyline has begun.
const ROOT_SPREAD: i32 = 40;
/// Quiet days before a chapter of a storyline. It does not wait for the yearly limit:
/// a climax two years late is no climax.
pub const STORYLINE_GAP: u32 = 30;
/// Stories kept in full for the player to read again.
pub(super) const STORY_TALES: usize = 60;
/// Answers kept of one story, the latest ones. Most have four at the most, but prices that
/// fall a second time begin the story of a crash again before it has ended.
pub(super) const STORY_BEATS: usize = 12;

simple_enum!(StoryAct {
    Opening => "The beginning",
    Turn => "A turn",
    Climax => "The climax",
    Aftermath => "The aftermath",
});

/// The deed a storyline grew out of.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StoryCause {
    pub focus: String,
    pub day: CampaignDay,
}
/// One answer, as it is remembered.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StoryBeat {
    pub day: CampaignDay,
    pub step: String,
    pub option: u8,
    /// How a gamble ended; none if nothing was left to chance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub won: Option<bool>,
    /// Nobody answered, so the staff did.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub silent: bool,
}
/// A story that is over.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StoryTale {
    pub chain: String,
    pub since: CampaignDay,
    pub ended: CampaignDay,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<StoryCause>,
    pub told: Vec<StoryBeat>,
}
/// One line of a story told in hindsight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoryMoment {
    pub day: CampaignDay,
    /// The chapter, or the policy it all began with.
    pub title: String,
    pub text: String,
    /// Whether this is the cause rather than an answer.
    pub cause: bool,
    /// How a gamble ended.
    pub won: Option<bool>,
}
/// A story as the chronicle tells it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoryRecord {
    pub title: String,
    /// None while it is still going on.
    pub ended: Option<CampaignDay>,
    pub storyline: bool,
    pub moments: Vec<StoryMoment>,
}

pub(super) fn is_storyline(chain: &str) -> bool {
    find_chain(chain).is_some_and(Chain::storyline)
}
impl StoryRun {
    pub(super) fn note(&mut self, beat: StoryBeat) {
        if self.told.len() >= STORY_BEATS {
            self.told.remove(0);
        }
        self.told.push(beat);
    }
}
impl StoryLedger {
    pub(super) fn keep_tale(&mut self, run: StoryRun, day: CampaignDay) {
        if self.tales.len() >= STORY_TALES {
            self.tales.remove(0);
        }
        self.tales.push(StoryTale {
            chain: run.chain,
            since: run.since,
            ended: day,
            cause: run.cause,
            told: run.told,
        });
    }
}
impl World {
    /// The storyline a government is living through. There is never more than one.
    pub(super) fn storyline_of(&self, id: &CountryId) -> Option<&StoryRun> {
        (self.ledger(id)?.runs.iter()).find(|r| is_storyline(&r.chain))
    }
    /// Whether the next chapter may be laid on the player's desk today.
    pub(super) fn story_room(&self, chain: &str) -> bool {
        let today = self.day.units();
        if !is_storyline(chain) {
            // Another story waits rather than fall between two chapters of a storyline.
            let soon = (self.storyline_of(&self.player))
                .is_some_and(|r| r.due.units() <= today + STORYLINE_GAP);
            return !soon && self.card_room();
        }
        if self.story_pause(&self.player) {
            return self.card_room();
        }
        let last = (self.ledger(&self.player)).and_then(|l| l.shown.last());
        self.st().decisions.is_empty() && last.is_none_or(|d| today - d.units() >= STORYLINE_GAP)
    }
    /// Once a month: a policy of the last years may begin to have a story of its own.
    pub(super) fn start_storyline(&mut self, content: &Content, id: &CountryId) {
        let today = self.day.units();
        if today < 45 || self.storyline_of(id).is_some() || self.story_pause(id) {
            return;
        }
        let rule = rule_of(&self.polity_of(id).regime);
        let over = |c: &Chain| self.ledger(id).is_some_and(|l| l.ended.contains_key(c.id));
        // The oldest deed comes first, so the player meets consequences in their order.
        let found = chains()
            .filter(|c| c.storyline() && c.rules() & rule != 0 && !over(c))
            .filter(|c| matches!(c.scope, Scope::Nation(n) if n == id.0))
            .filter(|c| c.cause.iter().all(|f| self.story_fact(content, id, *f)))
            .filter_map(|c| {
                let deeds = c.roots.iter().filter_map(|(focus, _)| {
                    let day = self.focus_finished_on(id, focus)?;
                    let age = today - day.units();
                    ((ROOT_WAIT..ROOT_FRESH).contains(&age)).then_some((day, *focus))
                });
                deeds.min().map(|(day, focus)| (day, focus, c))
            })
            .min_by_key(|(day, _, c)| (*day, c.id));
        let Some((day, focus, chain)) = found else {
            return;
        };
        let wait = self.roll(&format!("story:line:{}:{}", id.0, chain.id), ROOT_SPREAD) as u32;
        self.begin(id, chain, wait, None);
        let run = self.ledger_mut(id).runs.last_mut().expect("a story");
        run.cause = Some(StoryCause {
            focus: focus.into(),
            day,
        });
    }
    /// What led to this point: the deed, then every answer and what came of it.
    pub(super) fn story_moments(
        &self,
        id: &CountryId,
        chain: &Chain,
        cause: Option<&StoryCause>,
        told: &[StoryBeat],
    ) -> Vec<StoryMoment> {
        let cause = cause.and_then(|x| {
            let (_, link) = chain.roots.iter().find(|r| r.0 == x.focus)?;
            let name = focus_plan(id).and_then(|p| Some(p.focus(&x.focus)?.name));
            Some(StoryMoment {
                day: x.day,
                title: name.unwrap_or("Your policy").into(),
                text: (*link).into(),
                cause: true,
                won: None,
            })
        });
        let beats = told.iter().filter_map(|b| {
            let step = chain.step(&b.step)?;
            let c = step.choices.get(usize::from(b.option))?;
            let mut text = match c.tale {
                Some(tale) => tale.to_string(),
                None => format!("Your answer: \"{}\".", c.label),
            };
            if b.silent {
                text = format!("Nobody answered, so your staff did. {text}");
            }
            if let (Some(won), Some(g)) = (b.won, c.gamble) {
                text.push(' ');
                text.push_str(match (g.fate, won) {
                    (Some((good, _)), true) => good.1,
                    (Some((_, bad)), false) => bad.1,
                    (None, true) => "It worked.",
                    (None, false) => "It went wrong.",
                });
            }
            Some(StoryMoment {
                day: b.day,
                // Where it happened is no longer known once the story is over.
                title: step.title.replace("{place}", "abroad"),
                text,
                cause: false,
                won: b.won,
            })
        });
        cause.into_iter().chain(beats).collect()
    }
    /// Every story the player has lived through or is living through, newest first.
    pub fn story_records(&self) -> Vec<StoryRecord> {
        let id = &self.player;
        let Some(l) = (self.strategy.as_ref()).and_then(|s| s.stories.nations.get(id)) else {
            return vec![];
        };
        let record = |chain: &str, ended, cause: Option<&StoryCause>, told: &[StoryBeat]| {
            let chain = find_chain(chain)?;
            Some(StoryRecord {
                title: chain.title.into(),
                ended,
                storyline: chain.storyline(),
                moments: self.story_moments(id, chain, cause, told),
            })
        };
        // A story nobody has heard of yet stays a surprise.
        let running = (l.runs.iter().rev())
            .filter(|r| !r.told.is_empty())
            .filter_map(|r| record(&r.chain, None, r.cause.as_ref(), &r.told));
        let over = (l.tales.iter().rev())
            .filter_map(|t| record(&t.chain, Some(t.ended), t.cause.as_ref(), &t.told));
        running.chain(over).collect()
    }
}
