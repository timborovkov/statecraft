//! Storylines: stories that grow out of what this government did or has to live with.
//!
//! Other stories begin by lot when the world gives them a cause. A storyline has a
//! *root*: a national focus the government finished, or a situation that has lasted for
//! months. Some weeks later its first card arrives and says what it comes from. One or two
//! turns follow, then a climax where something has to give, then an aftermath that depends
//! on the road taken.
//!
//! Every answer is kept with its date, so that each card can say what led to it and the
//! whole story can be read again when it is over.
use super::super::focus::{FocusStatus, focus_plan, focus_trees};
use super::situations::situation;
use super::*;

/// A focus or a situation, and one sentence on how the story follows from it.
pub(super) type Root = (&'static str, &'static str);

/// Days after its root before a storyline may begin, and after which it no longer does.
const ROOT_WAIT: u32 = 30;
const ROOT_FRESH: u32 = 1100;
/// The first card comes at most this many days after the storyline has begun.
const ROOT_SPREAD: i32 = 40;
/// Quiet days before a chapter of a storyline. It does not wait for the yearly limit:
/// a climax two years late is no climax.
pub const STORYLINE_GAP: u32 = 30;
/// The same for a chapter that has already waited a month.
pub(super) const LATE_GAP: u32 = 7;
/// Days for which a new war or crisis may hold up a chapter that is due.
const TROUBLE_WAIT: u32 = 90;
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

/// The deed or situation a storyline grew out of.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StoryCause {
    /// The key of a focus or of a situation.
    /// Empty for a story that comes from the government's time in office.
    pub focus: String,
    pub day: CampaignDay,
    /// The focus was not finished: nobody had carried out this part of the plan.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub open: bool,
    /// How things stood on that day, for a story that comes from a condition of the country.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<i32>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cast: Option<StoryCast>,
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
/// Where a story comes from and who it is about, while it runs and afterwards.
#[derive(Clone, Copy, Default)]
pub(super) struct StorySource<'a> {
    pub cause: Option<&'a StoryCause>,
    pub cast: Option<&'a StoryCast>,
}
impl Chain {
    /// The sentence that ties this story to a focus or a situation.
    pub(super) fn root(&self, key: &str) -> Option<&'static Root> {
        self.roots.iter().chain(self.stirs).find(|r| r.0 == key)
    }
}
impl StoryTale {
    fn source(&self) -> StorySource<'_> {
        StorySource {
            cause: self.cause.as_ref(),
            cast: self.cast.as_ref(),
        }
    }
}
impl StoryRun {
    pub(super) fn source(&self) -> StorySource<'_> {
        StorySource {
            cause: self.cause.as_ref(),
            cast: self.cast.as_ref(),
        }
    }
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
            cast: run.cast,
            told: run.told,
        });
    }
}
/// Tenths by which a story becomes likelier while its part of the plan is not carried out.
pub(super) const NEGLECT: i32 = 5;

/// How a story that began by lot follows from the plan, the time in office or a condition.
fn tie_words(chain: &Chain, x: &StoryCause) -> (&'static str, String) {
    if let Some(v) = x.level {
        return match chain.shown {
            Gauge::Food => (
                "The food supply",
                format!("The country covered {v}% of its need for food when this began."),
            ),
            Gauge::Energy => (
                "The power supply",
                format!("The country covered {v}% of its need for power when this began."),
            ),
            Gauge::Debt => (
                "The public debt",
                format!("The state owed {v}% of a year's output when this began."),
            ),
            Gauge::Unrest => (
                "Unrest",
                format!("Unrest stood at {v} of 100 when this began."),
            ),
            _ => (
                "The administration",
                format!(
                    "Your administration worked at {v} of 100 when this began, and this landed on its desk."
                ),
            ),
        };
    }
    if x.focus.is_empty() {
        let text = "This government has been in office since that day, and it has made friends and enemies.";
        return ("In office", text.into());
    }
    let text = if x.open {
        "Your plan has an answer to this. It has waited since that day, and nobody has carried it out."
    } else {
        "You carried this out, and it put the matter on everybody's lips."
    };
    ("Your policy", text.into())
}
/// Whether a focus deals with the subject of a story in the plan of this country. A plan
/// written by hand fills the shared focuses with matters of its own, so a story that many
/// countries can meet relies there only on those that keep their subject everywhere.
fn tie_holds(id: &CountryId, chain: &Chain, focus: &str) -> bool {
    const SAME: [&str; 2] = ["energy_security", "harvest_guarantee"];
    let Some(f) = focus_plan(id).and_then(|p| p.focus(focus)) else {
        return false;
    };
    let own = || focus_trees().iter().any(|t| t.country == id.0);
    matches!(chain.scope, Scope::Nation(_)) || !f.shared || SAME.contains(&focus) || !own()
}
impl Chain {
    /// Whether a saved cause belongs to this story.
    pub(super) fn may_come_of(&self, x: &StoryCause) -> bool {
        (!x.open && self.root(&x.focus).is_some())
            || self.ties.is_some_and(|t| {
                (x.focus.is_empty() && (t.is_empty() || x.level.is_some()))
                    || t.iter().any(|f| *f == x.focus)
            })
    }
}
impl World {
    /// The dated reason why a story that begins by lot comes to this government: the last
    /// policy on its subject, or the closest one that is still waiting in the plan, or how
    /// the country stood in this matter today.
    pub(super) fn story_tie(
        &self,
        content: &Content,
        id: &CountryId,
        chain: &Chain,
    ) -> Option<StoryCause> {
        let ties = chain.ties?;
        let office = self.polity_of(id).office_since;
        let cause = |focus: &str, day, open| StoryCause {
            focus: focus.into(),
            day,
            open,
            level: None,
        };
        if ties.is_empty() {
            return Some(cause("", office, false));
        }
        let fits = |f: &&&str| tie_holds(id, chain, f);
        let done =
            (ties.iter().filter(fits)).filter_map(|f| Some((self.focus_finished_on(id, f)?, *f)));
        if let Some((day, focus)) = done.max() {
            return Some(cause(focus, day, false));
        }
        // One that is under way or ruled out is not waiting for anybody.
        let waits = |f: &&&str| {
            let status = self.focus_status(content, id, f);
            !matches!(status, FocusStatus::Running(..) | FocusStatus::Closed(_))
        };
        if let Some(waiting) = ties.iter().filter(fits).find(waits) {
            return Some(cause(waiting, office, true));
        }
        let level = self.story_gauge(content, id, chain.shown);
        Some(StoryCause {
            level: Some(level),
            ..cause("", self.day, false)
        })
    }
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
            return !soon && self.spare_room();
        }
        let Some(run) = self.storyline_of(&self.player) else {
            return false;
        };
        // Its own card already lies there.
        let own = card_key(&run.chain, &run.step);
        if self.st().decisions.iter().any(|d| d.event == own) {
            return false;
        }
        let quiet = |gap: u32| {
            let last = self.ledger(&self.player).and_then(|l| l.shown.last());
            last.is_none_or(|d| today - d.units() >= gap)
        };
        // A full desk or a new crisis may hold a chapter up for a while, not for good.
        let pause = self.story_pause(&self.player);
        let patience = if pause { TROUBLE_WAIT } else { STORYLINE_GAP };
        if run.due.units() + patience <= today {
            return quiet(LATE_GAP);
        }
        if pause {
            return self.card_room();
        }
        // What waits in the tray takes no room on the desk.
        let clear = (self.st().decisions.iter()).all(|d| self.decision_can_wait(d));
        clear && quiet(STORYLINE_GAP)
    }
    /// A storyline that nobody has heard of yet is dropped when what it grew out of is gone.
    /// Once the first card is answered it is told to its end.
    pub(super) fn drop_faded(&mut self, content: &Content, id: &CountryId) {
        let Some(run) = self.storyline_of(id).filter(|r| r.told.is_empty()) else {
            return;
        };
        let holds = |facts: &[If]| facts.iter().all(|f| self.story_fact(content, id, *f));
        let stands = find_chain(&run.chain).is_some_and(|c| {
            let cause = run.cause.as_ref().and_then(|x| situation(&x.focus));
            holds(c.cause) && cause.is_none_or(|s| holds(s.2))
        });
        if stands {
            return;
        }
        // What already lies on the desk stays there.
        let chain = run.chain.clone();
        let card = card_key(&chain, &run.step);
        if id == &self.player && self.st().decisions.iter().any(|d| d.event == card) {
            return;
        }
        self.ledger_mut(id).runs.retain(|r| r.chain != chain);
    }
    /// Once a month: a policy of the last years, or else a situation that has lasted, may
    /// begin to have a story of its own.
    pub(super) fn start_storyline(&mut self, content: &Content, id: &CountryId) {
        let today = self.day.units();
        if today < 45 || self.storyline_of(id).is_some() || self.story_pause(id) {
            return;
        }
        let rule = rule_of(&self.polity_of(id).regime);
        let over = |c: &Chain| self.ledger(id).is_some_and(|l| l.ended.contains_key(c.id));
        let open: Vec<_> = chains()
            .filter(|c| c.storyline() && c.rules() & rule != 0 && !over(c))
            .filter(|c| self.has_everybody(c))
            .filter(|c| match c.scope {
                Scope::Nation(n) => n == id.0,
                Scope::System(_) => true,
                Scope::World => false,
            })
            .collect();
        // A focus that is being carried out will be a deed soon.
        let running = self.nation(id).agenda.as_ref().map(|a| a.id.as_str());
        let deed = |c: &'static Chain| {
            let deeds = c.roots.iter().filter_map(|(focus, _)| {
                let soon = (running == Some(*focus)).then_some(self.day);
                let day = self.focus_finished_on(id, focus).or(soon)?;
                (today - day.units() < ROOT_FRESH).then_some((day, *focus))
            });
            deeds.min().map(|(day, focus)| (day, focus, c))
        };
        let stir = |c: &'static Chain| {
            let lasting =
                (c.stirs.iter()).filter_map(|(key, _)| Some((self.settled_in(id, key)?, *key)));
            lasting.max().map(|(day, key)| (day, key, c))
        };
        let fits = |found: Vec<(CampaignDay, &'static str, &'static Chain)>| -> Vec<_> {
            (found.into_iter())
                .filter(|(.., c)| c.cause.iter().all(|f| self.story_fact(content, id, *f)))
                .filter_map(|(day, focus, c)| {
                    Some((day, focus, c, self.story_cast(content, id, c)?))
                })
                .collect()
        };
        // The oldest deed comes first, so the player meets consequences in their order. Only
        // where no deed has a story to tell does the country itself begin one, and it does
        // not push in ahead of a deed whose story is a few weeks away.
        let mut ready = fits(open.iter().filter_map(|c| deed(c)).collect());
        match ready.iter().map(|(day, ..)| *day).min() {
            Some(first) if today - first.units() < ROOT_WAIT => return,
            Some(first) => ready.retain(|(day, ..)| *day == first),
            None => ready = fits(open.iter().filter_map(|c| stir(c)).collect()),
        }
        if ready.is_empty() {
            return;
        }
        let key = format!("story:line:{}", id.0);
        let mut ready: Vec<_> = (ready.into_iter())
            .map(|story| {
                // What was written for this country comes before what fits many.
                let own = if matches!(story.2.scope, Scope::Nation(_)) {
                    6
                } else {
                    1
                };
                (own * self.taste(id, story.2.id), story)
            })
            .collect();
        let mut at = self.roll(&format!("{key}:which"), ready.iter().map(|(w, _)| w).sum());
        let found = ready.iter().position(|(w, _)| {
            at -= w;
            at < 0
        });
        let (_, (day, focus, chain, cast)) = ready.swap_remove(found.expect("a weight"));
        let wait = self.roll(&format!("{key}:{}", chain.id), ROOT_SPREAD) as u32;
        self.begin(content, id, chain, wait, None);
        let run = self.ledger_mut(id).runs.last_mut().expect("a story");
        run.cast_as(cast);
        run.cause = Some(StoryCause {
            focus: focus.into(),
            day,
            open: false,
            level: None,
        });
    }
    /// What led to this point: the deed, then every answer and what came of it.
    pub(super) fn story_moments(
        &self,
        content: &Content,
        id: &CountryId,
        chain: &Chain,
        source: &StorySource,
        told: &[StoryBeat],
    ) -> Vec<StoryMoment> {
        let words = |text: &str| self.cast_words(content, id, source.cast, text);
        let cause = source.cause.map(|x| {
            let root = chain.root(&x.focus);
            let (else_, tie) = tie_words(chain, x);
            let link = root.map_or(tie, |r| r.1.into());
            let name = focus_plan(id)
                .and_then(|p| Some(p.focus(&x.focus)?.name))
                .or(situation(&x.focus).map(|s| s.1));
            StoryMoment {
                day: x.day,
                title: name.unwrap_or(else_).into(),
                text: words(&link),
                cause: true,
                won: None,
            }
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
                title: words(&step.title.replace("{place}", "abroad")),
                text: words(&text),
                cause: false,
                won: b.won,
            })
        });
        cause.into_iter().chain(beats).collect()
    }
    /// Every story the player has lived through or is living through, newest first.
    pub fn story_records(&self, content: &Content) -> Vec<StoryRecord> {
        let id = &self.player;
        let Some(l) = (self.strategy.as_ref()).and_then(|s| s.stories.nations.get(id)) else {
            return vec![];
        };
        let record = |chain: &str, ended, source: StorySource, told: &[StoryBeat]| {
            let chain = find_chain(chain)?;
            Some(StoryRecord {
                title: self.cast_words(content, id, source.cast, chain.title),
                ended,
                storyline: chain.storyline(),
                moments: self.story_moments(content, id, chain, &source, told),
            })
        };
        // A story nobody has heard of yet stays a surprise.
        let running = (l.runs.iter().rev())
            .filter(|r| !r.told.is_empty())
            .filter_map(|r| record(&r.chain, None, r.source(), &r.told));
        let over = (l.tales.iter().rev())
            .filter_map(|t| record(&t.chain, Some(t.ended), t.source(), &t.told));
        running.chain(over).collect()
    }
}
