//! The review of a term: when it is due, what it compares, and what people say about it.
//!
//! Only facts are stored. The sentences are made when the page is read, from the one table
//! in [`words`](super::words), so that every country is judged by the same words.
use super::watch::Watch;
use super::words::{openers, words};
use super::*;

simple_enum!(
    /// What ended a term.
    TermEnd {
        Vote => "The country voted",
        Congress => "The leadership was confirmed by its own congress",
        Anniversary => "An anniversary of your rule",
        Left => "You left this government",
    }
);
simple_enum!(
    /// What the newspapers of a country may write.
    PressTone {
        Free => "Free press",
        Licensed => "Licensed press",
        Controlled => "State press",
    }
);
/// Everything a look back on one term is made of.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TermReview {
    /// Counted from one in each country the player leads.
    pub number: u32,
    pub began: CampaignDay,
    pub ended: CampaignDay,
    pub end: TermEnd,
    pub tone: PressTone,
    pub regime: Regime,
    /// Three to five figures, the one that moved most first.
    pub changes: Vec<RuleChange>,
    /// The most important things of the term, oldest first.
    pub turning: Vec<TurningPoint>,
    pub kept: u32,
    pub broken: u32,
    /// Largest party that was not in the government, where parties may compete.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rival: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vote: Option<TermVote>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TermVote {
    pub winner: String,
    /// Tenths of a percent.
    pub share: i32,
    /// Whether the party that governed came first again.
    pub held: bool,
}
/// The review in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewPage {
    pub paper: &'static str,
    pub headline: String,
    pub verdict: String,
    /// What people say where the papers may not.
    pub private: Option<&'static str>,
    pub speaker: String,
    pub rival: &'static str,
}
const SHOWN: usize = 5;
const LEAST_SHOWN: usize = 3;
const REMEMBERED: usize = 6;

/// The figures worth telling: what moved most, and always the worst of all.
fn telling(all: Vec<RuleChange>) -> Vec<RuleChange> {
    let worst = (all.iter().copied())
        .filter(RuleChange::worse)
        .min_by_key(RuleChange::points);
    let mut list = all;
    list.sort_by_key(|c| std::cmp::Reverse(c.points().abs()));
    let moved = list.iter().filter(|c| c.better() || c.worse()).count();
    list.truncate(moved.clamp(LEAST_SHOWN, SHOWN));
    if let Some(worst) = worst
        && !list.contains(&worst)
    {
        *list.last_mut().expect("figures") = worst;
    }
    list
}
impl TermReview {
    fn best(&self) -> Option<&RuleChange> {
        (self.changes.iter())
            .filter(|c| c.better())
            .max_by_key(|c| c.points())
    }
    pub fn worst(&self) -> Option<&RuleChange> {
        (self.changes.iter())
            .filter(|c| c.worse())
            .min_by_key(|c| c.points())
    }
    /// Gains less losses, over all the figures shown.
    pub fn balance(&self) -> i64 {
        self.changes.iter().map(RuleChange::points).sum()
    }
    /// "three years", "ten months".
    pub fn length(&self) -> String {
        const WORDS: [&str; 13] = [
            "no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
            "eleven", "twelve",
        ];
        let days = self.ended.units().saturating_sub(self.began.units());
        let (n, unit) = match days {
            0..=549 => ((days + 15) / 30, "month"),
            _ => ((days + 182) / 365, "year"),
        };
        let n = n.max(1) as usize;
        let count = WORDS.get(n).map_or_else(|| n.to_string(), |w| (*w).into());
        format!("{count} {unit}{}", if n == 1 { "" } else { "s" })
    }
    /// What the papers, the people and the other side make of it.
    pub fn page(&self) -> ReviewPage {
        let mut good: Vec<_> = self.changes.iter().filter(|c| c.better()).collect();
        let mut bad: Vec<_> = self.changes.iter().filter(|c| c.worse()).collect();
        good.sort_by_key(|c| -c.points());
        bad.sort_by_key(|c| c.points());
        let clauses = |list: &[&RuleChange], better: bool| {
            let said = list.iter().take(2).map(|c| {
                let w = words(c.measure);
                if better { w.good } else { w.bad }
            });
            said.collect::<Vec<_>>().join(" and ")
        };
        let open = openers(self.tone, self.ended.units());
        let after = format!("After {}, ", self.length());
        let (best, worst) = (self.best(), self.worst());
        let headline = match (self.tone, best, worst) {
            (PressTone::Free, Some(b), Some(w)) => {
                let (up, down) = (words(b.measure).up, words(w.measure).down);
                // The larger of the two leads.
                if self.balance() >= 0 {
                    format!("{up}, but {}", lower(down))
                } else {
                    format!("{down}, though {}", lower(up))
                }
            }
            (PressTone::Free, None, Some(w)) => words(w.measure).down.into(),
            (_, Some(b), _) => words(b.measure).up.into(),
            _ => open.quiet_head.into(),
        };
        let (gains, losses) = (clauses(&good, true), clauses(&bad, false));
        let verdict = match self.tone {
            PressTone::Free => match (gains.is_empty(), losses.is_empty()) {
                (false, false) => format!("{after}{gains}. Against that, {losses}. {}", open.both),
                (false, true) => format!("{after}{gains}. {}", open.only_good),
                (true, false) => format!("{after}{losses}. {}", open.only_bad),
                (true, true) => format!("{after}{}", open.neither),
            },
            PressTone::Licensed => match (gains.is_empty(), losses.is_empty()) {
                (false, true) => format!("{after}{gains}. {}", open.only_good),
                (false, false) => format!("{after}{gains}. {}", open.both),
                (true, false) => format!("{after}{}", open.only_bad),
                (true, true) => format!("{after}{}", open.neither),
            },
            PressTone::Controlled => {
                let praise = if gains.is_empty() {
                    format!("{after}{}", open.neither)
                } else {
                    format!("{after}{gains}. {}", open.only_good)
                };
                // A loss has to be turned into a virtue.
                match worst {
                    Some(w) => format!("{praise} {}", words(w.measure).spin),
                    None => praise,
                }
            }
        };
        let private = (self.tone != PressTone::Free).then(|| {
            worst.map_or("For once, few have anything to whisper about.", |w| {
                words(w.measure).private
            })
        });
        ReviewPage {
            paper: match self.tone {
                PressTone::Free => "The morning papers",
                PressTone::Licensed => "The licensed papers",
                PressTone::Controlled => "The state newspaper",
            },
            headline,
            verdict,
            private,
            speaker: self.speaker(),
            rival: worst.map_or(
                "They were lucky with the times. We would have made more of them.",
                |w| words(w.measure).rival,
            ),
        }
    }
    /// Who speaks against the government where nobody or somebody may.
    fn speaker(&self) -> String {
        if let Some(r) = &self.rival {
            return format!("{r}, in opposition");
        }
        match self.regime {
            Regime::SingleParty => "A rival in the party leadership, in confidence",
            Regime::AbsoluteMonarchy => "A cousin at court, in confidence",
            Regime::Theocracy => "A cleric out of favour, in confidence",
            Regime::Personalist => "A former minister, from abroad",
            Regime::Military => "A general who was passed over, in confidence",
            _ => "The opposition",
        }
        .into()
    }
}
fn lower(text: &str) -> String {
    let mut chars = text.chars();
    (chars.next()).map_or_else(String::new, |c| {
        c.to_lowercase().collect::<String>() + chars.as_str()
    })
}
impl World {
    /// The vote or congress that judges whoever governs, and its date. `None` where the
    /// calendar knows none.
    pub(super) fn judging_vote(&self, id: &CountryId) -> Option<(ElectedOffice, CampaignDay)> {
        let e = self.elections_of(id)?;
        let dated = |o: ElectedOffice| Some((o, e.next(o)?));
        if let Some(o) = self.deciding_office(id) {
            return dated(o);
        }
        // An assembly says nothing about a king, and officers hold no congress.
        let regime = &self.polity(id).regime;
        if matches!(regime, Regime::AbsoluteMonarchy | Regime::Military) {
            return None;
        }
        [
            ElectedOffice::Circle,
            ElectedOffice::Presidency,
            ElectedOffice::Lower,
        ]
        .into_iter()
        .find_map(dated)
    }
    /// Whether the term ended today, and how.
    pub(super) fn term_ended(&self, id: &CountryId, before: &Watch) -> Option<TermEnd> {
        let today = self.day;
        let now = self.judging_vote(id);
        if let Some((office, day)) = &before.vote
            && *day <= today
            && now.as_ref() != before.vote.as_ref()
        {
            return Some(if *office == ElectedOffice::Circle {
                TermEnd::Congress
            } else {
                TermEnd::Vote
            });
        }
        let years = match now {
            Some(_) => LONGEST_TERM,
            None => (self.basic_law(id))
                .and_then(|b| b.provision(Article::TermLength).term_years())
                .unwrap_or(PLAIN_TERM),
        };
        let began = self.reign()?.term.began;
        // Cheap first: the calendar is only asked when it may be time.
        (today.units() >= began.units() + u32::from(years) * 365
            && today >= years_after(began, years))
        .then_some(TermEnd::Anniversary)
    }
    /// Close the term with a review and begin the next one.
    pub(super) fn end_term(
        &mut self,
        content: &Content,
        id: &CountryId,
        before: &Watch,
        end: TermEnd,
    ) {
        let began = self.reign().expect("reign").term.began;
        let long = self.day.units() >= began.units() + SHORTEST_TERM_DAYS;
        let review =
            long.then(|| self.review_term(content, self.reign().expect("reign"), before, end));
        let start = self.rule_year(content, id);
        let reign = self.st_mut().record.reigns.last_mut().expect("reign");
        reign.term = RuleTerm {
            began: start.day,
            start,
            settled: false,
        };
        if let Some(review) = review {
            let headline = review.page().headline;
            reign.reviews.push(review);
            // A line of news, not a card: it never stops the clock.
            self.event(id, false, format!("{REVIEW_READY}: \"{headline}\"."));
        }
    }
    /// A new government starts to count from the day it is formed.
    pub(super) fn settle_term(&mut self, content: &Content, id: &CountryId) {
        if (self.elections_of(id)).is_some_and(|e| e.formation.is_some()) {
            return;
        }
        let look = self.rule_year(content, id);
        let reign = self.st_mut().record.reigns.last_mut().expect("reign");
        // The first look of a campaign is taken before the country has lived a day.
        if reign.years.len() == 1 && reign.reviews.is_empty() {
            reign.years[0].figures.clone_from(&look.figures);
        }
        reign.term.start.figures = look.figures;
        reign.term.settled = true;
    }
    /// What a review of this government would say today.
    pub fn look_back(&self, content: &Content, reign: &Reign, end: TermEnd) -> TermReview {
        self.review_term(content, reign, &self.watch(&reign.country), end)
    }
    /// The look back itself. `before` is how things stood before the vote.
    fn review_term(
        &self,
        content: &Content,
        reign: &Reign,
        before: &Watch,
        end: TermEnd,
    ) -> TermReview {
        let id = &reign.country;
        let (began, today) = (reign.term.began, self.day);
        let mut now = self.rule_year(content, id);
        // A new cabinet is given a hearing on its first day. The old one is judged by the
        // mood that it left behind.
        let mood = [
            (RuleMeasure::Approval, before.approval),
            (RuleMeasure::Legitimacy, before.legitimacy),
        ];
        for (m, v) in mood {
            now.figures.insert(m, v.into());
        }
        let term = || reign.turning.iter().filter(|t| t.day >= began);
        let count = |k: TurningKind| term().filter(|t| t.kind == k).count() as u32;
        let mut turning: Vec<TurningPoint> = term()
            .filter(|t| t.kind != TurningKind::Election || t.day < today)
            .cloned()
            .collect();
        turning.sort_by_key(|t| (std::cmp::Reverse(t.weight), t.day));
        turning.truncate(REMEMBERED);
        turning.sort_by_key(|t| t.day);
        let polity = self.polity(id);
        let competitive = before.regime.competitive();
        let rival = (polity.parties.iter())
            .filter(|p| competitive && p.standing != PartyStanding::Underground)
            .filter(|p| !before.coalition.contains(&p.id) && p.id != before.ruling)
            .max_by_key(|p| (p.support, std::cmp::Reverse(&p.id)))
            .map(|p| p.name.clone());
        let judged = before.vote.as_ref().map(|v| v.0);
        let vote = (polity.elections.results.iter().rev())
            .find(|r| competitive && r.day == today && Some(r.office) == judged)
            .map(|r| TermVote {
                winner: self.party_name(content, id, &r.winner),
                share: r.votes.iter().find(|v| v.0 == r.winner).map_or(0, |v| v.1),
                held: r.winner == before.ruling,
            });
        TermReview {
            number: reign.reviews.len() as u32 + 1,
            began,
            ended: today,
            end,
            tone: match self.law_in_force(id, LawCategory::Speech) {
                Statute::StatePress => PressTone::Controlled,
                Statute::LicensedPress => PressTone::Licensed,
                _ => PressTone::Free,
            },
            regime: before.regime.clone(),
            changes: telling(reign.term.start.changes_to(&now)),
            kept: count(TurningKind::Kept),
            broken: count(TurningKind::Broken),
            turning,
            rival,
            vote,
        }
    }
}
