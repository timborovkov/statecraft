//! A history of the player's rule: one look at the country a year, dated turning points,
//! and a review whenever a term ends.
//!
//! Nothing here acts on the world. It draws no numbers, moves no money and gives no reward:
//! it reads what the other systems have settled at the end of the day and writes it down.
//! Turning points come from comparing that state with the day before ([`Watch`]), never
//! from the wording of the news.
//!
//! Whether a government answers to voters, to a congress or to nobody is read from the
//! electoral calendar and the constitution in force, so the same rules serve every country
//! and every system of rule.
mod measure;
mod review;
mod story;
mod watch;
mod words;
pub use measure::*;
pub use review::*;
use watch::Watch;

use super::*;

/// How the news that a review is ready begins; screens offer to open it.
pub const REVIEW_READY: &str = "The papers look back on your term";
/// Years between two reviews of a government that no vote or congress judges, where its
/// constitution names no term either.
const PLAIN_TERM: u16 = 5;
/// A vote that is put off for ever does not put off the review.
const LONGEST_TERM: u16 = 10;
/// Less than this and there is nothing to look back on.
pub const SHORTEST_TERM_DAYS: u32 = 180;
/// Turning points kept for one rule. The least important go first.
const TURNING_KEPT: usize = 80;
/// Governments led in one campaign that the record remembers.
const REIGNS_KEPT: usize = 24;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct RuleRecord {
    /// Every country the player has led, oldest first. The last is the present one.
    pub reigns: Vec<Reign>,
    /// How things stood when they were last compared.
    watch: Option<Watch>,
}
/// The player at the head of one country, from taking office to leaving it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Reign {
    pub country: CountryId,
    pub began: CampaignDay,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<CampaignDay>,
    /// The first look on taking office, then one every 1 January, and one on leaving.
    pub years: Vec<RuleYear>,
    pub turning: Vec<TurningPoint>,
    pub reviews: Vec<TermReview>,
    pub term: RuleTerm,
}
/// The term now being served.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuleTerm {
    pub began: CampaignDay,
    /// What the review will compare with.
    pub start: RuleYear,
    /// False while the country still sorts itself out: on its first day, and while parties
    /// talk about a government.
    pub settled: bool,
}
/// One thing that happened under the player and that people will remember.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TurningPoint {
    pub day: CampaignDay,
    pub kind: TurningKind,
    /// From 0 to 100. The least important are forgotten first.
    pub weight: u8,
    pub text: String,
}
simple_enum!(TurningKind {
    War => "War",
    Peace => "Peace",
    Won => "Victory",
    Lost => "Defeat",
    Gained => "Land gained",
    Ceded => "Land lost",
    Government => "New government",
    Rule => "System of rule",
    Constitution => "Constitution",
    Election => "Election",
    Kept => "Promise kept",
    Broken => "Promise broken",
    Revolt => "Revolt",
    Money => "Money",
    Ties => "Ties abroad",
    Plan => "National plan",
    Ambition => "Ambition",
    Disaster => "Disaster",
    Epidemic => "Epidemic",
});

impl RuleRecord {
    pub fn is_empty(&self) -> bool {
        self.reigns.is_empty()
    }
}
impl Reign {
    fn note(&mut self, point: TurningPoint) {
        self.turning.push(point);
        if self.turning.len() > TURNING_KEPT {
            let all = self.turning.iter().enumerate();
            let least = all.min_by_key(|(_, t)| (t.weight, t.day)).map(|(i, _)| i);
            self.turning.remove(least.expect("turning points"));
        }
    }
}
impl World {
    /// The record of the country the player leads now.
    pub fn reign(&self) -> Option<&Reign> {
        let last = self.strategy.as_ref()?.record.reigns.last()?;
        (last.country == self.player && last.ended.is_none()).then_some(last)
    }
    /// What happened under the player, from a place in the rules that knows it first.
    pub(in crate::strategy) fn note_turning(
        &mut self,
        id: &CountryId,
        kind: TurningKind,
        weight: u8,
        text: String,
    ) {
        let day = self.day;
        if let Some(r) = self.st_mut().record.reigns.last_mut()
            && &r.country == id
            && r.ended.is_none()
        {
            r.note(TurningPoint {
                day,
                kind,
                weight,
                text: with_articles(&text),
            });
        }
    }
    /// The last step of every day.
    pub(in crate::strategy) fn record_daily(&mut self, content: &Content) {
        let me = self.player.clone();
        if self.reign().is_none() {
            self.close_reign(content);
            self.open_reign(content, &me);
            return;
        }
        let Some(before) = self.st_mut().record.watch.take() else {
            self.st_mut().record.watch = Some(self.watch(&me));
            return;
        };
        let now = self.watch(&me);
        for (kind, weight, text) in self.turning_points(content, &me, &before, &now) {
            self.note_turning(&me, kind, weight, text);
        }
        if let Some(end) = self.term_ended(&me, &before) {
            self.end_term(content, &me, &before, end);
        } else if !self.reign().is_some_and(|r| r.term.settled) {
            self.settle_term(content, &me);
        }
        if self.new_year() {
            let look = self.rule_year(content, &me);
            let reign = self.st_mut().record.reigns.last_mut().expect("reign");
            // A look back a few weeks after the first would only bend the lines.
            if (reign.years.last()).is_none_or(|y| look.day.units() >= y.day.units() + 90) {
                reign.years.push(look);
            }
        }
        self.st_mut().record.watch = Some(now);
    }
    fn new_year(&self) -> bool {
        date(self.day).ends_with("-01-01")
    }
    fn open_reign(&mut self, content: &Content, id: &CountryId) {
        let start = self.rule_year(content, id);
        let watch = self.watch(id);
        let record = &mut self.st_mut().record;
        record.watch = Some(watch);
        record.reigns.push(Reign {
            country: id.clone(),
            began: start.day,
            ended: None,
            years: vec![start.clone()],
            turning: vec![],
            reviews: vec![],
            term: RuleTerm {
                began: start.day,
                start,
                settled: false,
            },
        });
        if record.reigns.len() > REIGNS_KEPT {
            record.reigns.remove(0);
        }
    }
    /// The player has left for another desk: the old country gets a last look.
    fn close_reign(&mut self, content: &Content) {
        let today = self.day;
        let Some(old) = self.st().record.reigns.last() else {
            return;
        };
        if old.ended.is_some() {
            return;
        }
        let id = old.country.clone();
        let look = self.rule_year(content, &id);
        let review = (today.units() >= old.term.began.units() + SHORTEST_TERM_DAYS)
            .then(|| self.look_back(content, old, TermEnd::Left));
        let old = self.st_mut().record.reigns.last_mut().expect("reign");
        old.ended = Some(today);
        old.years.push(look);
        old.reviews.extend(review);
    }
    pub(in crate::strategy) fn record_validate(&self) -> Result<(), String> {
        let today = self.day;
        let record = &self.st().record;
        for r in &record.reigns {
            let days = r.years.iter().map(|y| y.day);
            if !self.countries.contains_key(&r.country)
                || r.years.is_empty()
                || days
                    .chain(r.turning.iter().map(|t| t.day))
                    .any(|d| d > today)
                || r.term.began < r.began
                || r.turning.len() > TURNING_KEPT
                || r.reviews
                    .iter()
                    .any(|t| t.ended <= t.began || t.ended > today)
            {
                return Err(format!("Invalid record of rule: {}", r.country.0));
            }
        }
        Ok(())
    }
}
