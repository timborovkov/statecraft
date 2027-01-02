//! Promises with a date: what a government tells voters, a wing of its own party or an
//! ally it will do. Making one helps at once, keeping it earns trust, and breaking it
//! costs more than it ever brought.
use super::*;

/// Promises one government may have open at a time.
pub const MAX_PROMISES: usize = 3;
const PROMISE_INFLUENCE: i32 = 5;
const YEAR: u32 = 365;
/// Days people remember a broken promise.
const BROKEN_MEMORY: u32 = 720;
const BROKEN: &str = "Broke its word";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum PromiseTo {
    Voters,
    /// A wing of the governing party or of the ruling circle.
    Wing(Wing),
    Ally(CountryId),
}
/// What has to be true by the date.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PromiseGoal {
    /// Finish this national focus.
    Focus(String),
    Law(Statute),
    /// Yearly price rise at or below this, in basis points.
    Prices(i64),
    /// Public debt at or below this share of GDP, in basis points.
    Debt(i64),
    /// Unrest at or below this.
    Calm(i64),
    /// Forces at or above this readiness.
    Readiness(i64),
    /// Attack nobody until the date.
    Peace,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Promise {
    pub by: CountryId,
    /// The party that gave its word; another government is not bound by it at home.
    pub party: PartyId,
    pub to: PromiseTo,
    pub goal: PromiseGoal,
    pub made: CampaignDay,
    pub due: CampaignDay,
    /// The measure on the day of the promise.
    pub start: i64,
    /// Given by a leader who has resigned since: it still binds the successor, but by half.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub inherited: bool,
}
impl Promise {
    fn at_home(&self) -> bool {
        !matches!(self.to, PromiseTo::Ally(_))
    }
}
/// Half of an effect, and never nothing.
fn half(v: i32) -> i32 {
    (v + v.signum()) / 2
}
/// Something the government could promise today.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromiseOffer {
    pub to: PromiseTo,
    pub goal: PromiseGoal,
    /// Days until the date.
    pub days: u32,
}
/// How a promise stands, for whoever wants to read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PromiseStanding {
    pub text: String,
    /// Percent of the way.
    pub done: i32,
}
fn share(bps: i64) -> String {
    let sign = if bps < 0 { "−" } else { "" };
    format!("{sign}{}.{}%", bps.abs() / 100, bps.abs() % 100 / 10)
}

impl PromiseGoal {
    fn kind(&self) -> u8 {
        match self {
            Self::Focus(_) => 0,
            Self::Law(_) => 1,
            Self::Prices(_) => 2,
            Self::Debt(_) => 3,
            Self::Calm(_) => 4,
            Self::Readiness(_) => 5,
            Self::Peace => 6,
        }
    }
    /// A promise that asks for restraint is worth less than one that asks for work.
    fn weight(&self) -> i32 {
        if *self == Self::Peace { 1 } else { 2 }
    }
    /// "finish Third Way", to follow "promise to".
    pub fn words(&self, id: &CountryId) -> String {
        match self {
            Self::Focus(key) => {
                let name = focus_plan(id)
                    .and_then(|p| p.focus(key))
                    .map_or("", |f| f.name);
                format!("finish {name}")
            }
            Self::Law(law) => format!("pass {}", law.label()),
            Self::Prices(v) => format!("bring price rises down to {} a year", share(*v)),
            Self::Debt(v) => format!("bring the debt down to {} of GDP", share(*v)),
            Self::Calm(v) => format!("bring unrest down to {v}"),
            Self::Readiness(v) => format!("raise the readiness of the forces to {v}"),
            Self::Peace => "attack no other country".into(),
        }
    }
}

impl World {
    /// Open promises of a government, the nearest date first.
    pub fn promises_of(&self, id: &CountryId) -> Vec<&Promise> {
        let mut list: Vec<&Promise> = (self.strategy.iter())
            .flat_map(|s| &s.promises)
            .filter(|p| &p.by == id)
            .collect();
        list.sort_by_key(|p| p.due);
        list
    }
    pub fn promise_audience(&self, content: &Content, id: &CountryId, to: &PromiseTo) -> String {
        let regime = &self.polity(id).regime;
        match to {
            PromiseTo::Voters if regime.competitive() => "Voters".into(),
            PromiseTo::Voters => "The people".into(),
            PromiseTo::Wing(wing) => wing_name(regime, *wing).into(),
            PromiseTo::Ally(code) => name(content, code),
        }
    }
    /// The figure a goal is measured by.
    fn promise_measure(&self, content: &Content, id: &CountryId, goal: &PromiseGoal) -> i64 {
        match goal {
            PromiseGoal::Prices(_) => self
                .public_finance(id)
                .map_or(0, |p| i64::from(p.inflation)),
            PromiseGoal::Debt(_) => self.debt_share(content, id),
            PromiseGoal::Calm(_) => i64::from(self.polity(id).unrest),
            PromiseGoal::Readiness(_) => i64::from(self.nation(id).readiness),
            _ => 0,
        }
    }
    fn promise_met(&self, content: &Content, id: &CountryId, goal: &PromiseGoal) -> bool {
        let now = self.promise_measure(content, id, goal);
        match goal {
            PromiseGoal::Focus(key) => self.nation(id).completed.contains(key),
            PromiseGoal::Law(law) => self.polity(id).law(law.category()) == *law,
            PromiseGoal::Prices(v) | PromiseGoal::Debt(v) | PromiseGoal::Calm(v) => now <= *v,
            PromiseGoal::Readiness(v) => now >= *v,
            PromiseGoal::Peace => false,
        }
    }
    /// At war on the side that began it, for its own sake or a friend's.
    fn attacks(&self, id: &CountryId) -> bool {
        self.st().wars.iter().any(|w| w.attackers.contains(id))
    }
    /// Whether nothing the government does can keep the promise any more.
    fn promise_lost(&self, content: &Content, p: &Promise) -> bool {
        match &p.goal {
            PromiseGoal::Peace => {
                // Nobody who is attacking somebody can promise this, so any attack is new.
                self.attacks(&p.by)
                    || (self.st().concluded.iter())
                        .any(|w| w.attacker == p.by && w.started >= p.made)
            }
            PromiseGoal::Focus(key) => {
                !self.nation(&p.by).completed.contains(key)
                    && self.focus_path(content, &p.by, key).is_empty()
            }
            _ => false,
        }
    }
    pub fn promise_standing(&self, content: &Content, p: &Promise) -> PromiseStanding {
        let now = self.promise_measure(content, &p.by, &p.goal);
        let way = |goal: i64| {
            let whole = (goal - p.start).abs().max(1);
            let gone = if goal < p.start {
                p.start - now
            } else {
                now - p.start
            };
            (gone * 100 / whole).clamp(0, 100) as i32
        };
        let (text, done) = match &p.goal {
            PromiseGoal::Focus(key) => {
                let path = self.focus_path(content, &p.by, key);
                let all = p.start.max(1);
                let next = path.first().and_then(|k| focus_plan(&p.by)?.focus(k));
                let text = match next {
                    Some(f)
                        if self
                            .nation(&p.by)
                            .agenda
                            .as_ref()
                            .is_some_and(|a| a.id == f.id) =>
                    {
                        format!(
                            "Under way: {}. {} left in all",
                            f.name,
                            count_focuses(path.len())
                        )
                    }
                    Some(f) => {
                        let left = count_focuses(path.len());
                        let queued = (self.focus_record(&p.by))
                            .is_some_and(|r| r.queue.iter().any(|q| q == f.id));
                        if queued {
                            format!("{} waits in the plan. {left} left", f.name)
                        } else {
                            format!("Next: begin {}. {left} left", f.name)
                        }
                    }
                    None => "No road leads there any more".into(),
                };
                (text, ((all - path.len() as i64).max(0) * 100 / all) as i32)
            }
            PromiseGoal::Law(law) => {
                let polity = self.polity(&p.by);
                match &polity.bill {
                    Some(b) if b.law == *law => ("The bill is on its way".into(), 50),
                    _ => ("The bill has not been put forward".into(), 0),
                }
            }
            PromiseGoal::Prices(v) => (format!("Prices rise by {} a year", share(now)), way(*v)),
            PromiseGoal::Debt(v) => (format!("The debt is {} of GDP", share(now)), way(*v)),
            PromiseGoal::Calm(v) => (format!("Unrest is at {now}"), way(*v)),
            PromiseGoal::Readiness(v) => (format!("Readiness is at {now}"), way(*v)),
            PromiseGoal::Peace => {
                let whole = (p.due.units() - p.made.units()).max(1);
                let gone = self.day.units().saturating_sub(p.made.units());
                ("Kept so far".into(), (gone * 100 / whole).min(100) as i32)
            }
        };
        PromiseStanding { text, done }
    }
    /// What could be promised today, and by when it would have to be done.
    pub fn promise_offers(&self, content: &Content, id: &CountryId) -> Vec<PromiseOffer> {
        let mut found: Vec<PromiseOffer> = vec![];
        if self.strategy.is_none() || !self.countries.contains_key(id) {
            return found;
        }
        let mut offer = |to: PromiseTo, goal: PromiseGoal, days: u32| {
            found.push(PromiseOffer { to, goal, days });
        };
        for (key, days) in self.promised_focuses(content, id) {
            offer(PromiseTo::Voters, PromiseGoal::Focus(key.into()), days);
        }
        let prices = self.promise_measure(content, id, &PromiseGoal::Prices(0));
        if prices > 350 {
            offer(
                PromiseTo::Voters,
                PromiseGoal::Prices((prices * 2 / 3).max(250)),
                540,
            );
        }
        let debt = self.debt_share(content, id);
        if debt > 2000 {
            // Rounded, as a politician would say it.
            let goal = (debt * 94 / 100) / 50 * 50;
            offer(PromiseTo::Voters, PromiseGoal::Debt(goal), 2 * YEAR);
        }
        let polity = self.polity(id);
        if polity.unrest > 25 {
            offer(
                PromiseTo::Voters,
                PromiseGoal::Calm(i64::from(polity.unrest / 2)),
                YEAR,
            );
        }
        let peaceful = !self.attacks(id);
        if peaceful {
            offer(PromiseTo::Voters, PromiseGoal::Peace, 3 * YEAR);
        }
        if let Some(own) = self.own_party(id) {
            for f in &own.factions {
                if polity.law(f.wants.category()) != f.wants && polity.law_open(f.wants).is_ok() {
                    offer(PromiseTo::Wing(f.wing), PromiseGoal::Law(f.wants), 2 * YEAR);
                }
            }
        }
        let readiness = i64::from(self.nation(id).readiness);
        let state = self.st();
        let mut friends: Vec<&CountryId> = (state.nations.keys())
            .filter(|c| *c != id && state.has_pact(id, c, Pact::Alliance))
            .collect();
        friends.sort_by_key(|c| (-state.opinion(id, c), (*c).clone()));
        for friend in friends.into_iter().take(3) {
            let to = PromiseTo::Ally(friend.clone());
            if readiness < 80 {
                let goal = PromiseGoal::Readiness((readiness + 15).min(90));
                offer(to, goal, YEAR);
            } else if peaceful {
                offer(to, PromiseGoal::Peace, 3 * YEAR);
            }
        }
        found
    }
    /// Focuses worth promising: some steps away, so that the plan has to be kept free.
    fn promised_focuses(&self, content: &Content, id: &CountryId) -> Vec<(&'static str, u32)> {
        let Some(plan) = focus_plan(id) else {
            return vec![];
        };
        let mut found: Vec<(u32, &'static str)> = (plan.focuses.iter())
            .filter(|f| !f.is_mission() && plan.rivals(f.id).is_empty())
            .filter(|f| (1..=3).contains(&plan.depth(f.id)))
            .filter(|f| !self.nation(id).completed.iter().any(|c| c == f.id))
            .filter_map(|f| {
                let path = self.focus_path(content, id, f.id);
                let days = (path.iter())
                    .filter_map(|k| plan.focus(k))
                    .map(|f| f.days)
                    .sum();
                (path.len() >= 2 && days >= 150).then_some((days, f.id))
            })
            .collect();
        found.sort_unstable();
        // Room for one delay, not for forgetting about it.
        (found.into_iter().take(3))
            .map(|(days, key)| (key, days * 3 / 2 + 30))
            .collect()
    }
    fn promise_offer(
        &self,
        content: &Content,
        id: &CountryId,
        to: &PromiseTo,
        goal: &PromiseGoal,
    ) -> Result<PromiseOffer, String> {
        let open = self.promises_of(id);
        if (open.iter()).any(|p| &p.to == to && p.goal.kind() == goal.kind()) {
            return Err("You have already given your word on this.".into());
        }
        if open.len() >= MAX_PROMISES {
            return Err(format!(
                "{MAX_PROMISES} open promises are as many as anybody believes."
            ));
        }
        (self.promise_offers(content, id).into_iter())
            .find(|o| &o.to == to && &o.goal == goal)
            .ok_or_else(|| "Nobody is asking for that promise today.".into())
    }
    pub(super) fn promise_terms(
        &self,
        content: &Content,
        id: &CountryId,
        to: &PromiseTo,
        goal: &PromiseGoal,
    ) -> Result<Quote, String> {
        let offer = self.promise_offer(content, id, to, goal)?;
        let due = CampaignDay::new(self.day.units() + offer.days);
        let w = goal.weight();
        let lines = match to {
            PromiseTo::Voters => [
                format!("+{w} public mood until the date"),
                format!("Keep it: +{} legitimacy, +{} approval", 3 * w, 2 * w),
                format!(
                    "Break it: −{} legitimacy, −{w} public mood for two years",
                    4 * w
                ),
            ],
            PromiseTo::Wing(_) => [
                format!("+{} mood of this wing now", 6 * w),
                format!("Keep it: +{} mood, +{w} legitimacy", 8 * w),
                if self.polity(id).regime.competitive() {
                    format!(
                        "Break it: −{} mood, −{} party unity, −{w} legitimacy",
                        16 * w,
                        4 * w
                    )
                } else {
                    format!(
                        "Break it: −{} mood, −{} loyalty in the inner circle, −{w} legitimacy",
                        16 * w,
                        4 * w
                    )
                },
            ],
            PromiseTo::Ally(_) => [
                format!("+{} opinion now", 4 * w),
                format!("Keep it: +{} trust, and they owe you a favour", 6 * w),
                format!(
                    "Break it: −{} trust, −{} opinion, and others hear of it",
                    11 * w,
                    8 * w
                ),
            ],
        };
        let mut lines = lines.to_vec();
        lines.insert(0, format!("Due by {}", spelled(due)));
        Ok(Quote {
            influence: PROMISE_INFLUENCE,
            lines,
            ..Quote::default()
        })
    }
    pub(super) fn promise_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        to: &PromiseTo,
        goal: &PromiseGoal,
    ) -> Result<(), String> {
        let offer = self.promise_offer(content, id, to, goal)?;
        let start = match goal {
            PromiseGoal::Focus(key) => self.focus_path(content, id, key).len() as i64,
            _ => self.promise_measure(content, id, goal),
        };
        let due = CampaignDay::new(self.day.units() + offer.days);
        let promise = Promise {
            by: id.clone(),
            party: self.countries[id].ruling_party.clone(),
            to: to.clone(),
            goal: goal.clone(),
            made: self.day,
            due,
            start,
            inherited: false,
        };
        let w = goal.weight();
        match to {
            PromiseTo::Voters => self.nation_mut(id).modifiers.push(Modifier {
                kind: EffectKind::PublicMood,
                amount: w,
                until: Some(due),
                source: promise_source(goal),
                growing_to: None,
            }),
            PromiseTo::Wing(wing) => self.move_wing(id, *wing, 6 * w),
            PromiseTo::Ally(ally) => {
                self.st_mut().shift_opinion(id, ally, 4 * w);
                self.remember(id, ally, "Gave its word", 4 * w);
            }
        }
        self.st_mut().promises.push(promise);
        let audience = self.promise_audience(content, id, to);
        self.event(
            id,
            false,
            format!(
                "A promise to {}: {} by {}.",
                in_sentence(&audience),
                goal.words(id),
                spelled(due)
            ),
        );
        Ok(())
    }
    fn move_wing(&mut self, id: &CountryId, wing: Wing, by: i32) {
        if self.own_party(id).is_some() {
            let f = &mut self.own_party_mut(id).factions[wing as usize];
            f.mood = (f.mood + by).clamp(0, 100);
        }
    }
    /// Promises that were kept, that can no longer be kept, or whose day has come.
    pub(super) fn promises_daily(&mut self, content: &Content) {
        if self.st().promises.is_empty() {
            return;
        }
        let all = std::mem::take(&mut self.st_mut().promises);
        let mut open = vec![];
        for p in all {
            let gone = !self.countries.contains_key(&p.by)
                || p.at_home() && self.countries[&p.by].ruling_party != p.party
                || matches!(&p.to, PromiseTo::Ally(a) if !self.st().nations.contains_key(a));
            if gone {
                // Another government is not held to it.
                if self.st().nations.contains_key(&p.by) {
                    self.drop_promise_mood(&p);
                }
                continue;
            }
            let over = p.due <= self.day;
            let kept = self.promise_met(content, &p.by, &p.goal)
                || over && p.goal == PromiseGoal::Peace && !self.promise_lost(content, &p);
            if kept {
                self.settle_promise(content, &p, true);
            } else if over || self.promise_lost(content, &p) {
                self.settle_promise(content, &p, false);
            } else {
                open.push(p);
            }
        }
        self.st_mut().promises = open;
    }
    fn drop_promise_mood(&mut self, p: &Promise) {
        if p.to == PromiseTo::Voters {
            let source = promise_source(&p.goal);
            self.nation_mut(&p.by)
                .modifiers
                .retain(|m| m.source != source);
        }
    }
    fn settle_promise(&mut self, content: &Content, p: &Promise, kept: bool) {
        self.drop_promise_mood(p);
        let (id, w) = (&p.by, p.goal.weight());
        let words = p.goal.words(id);
        let audience = self.promise_audience(content, id, &p.to);
        let reason = if kept { "Kept its word" } else { BROKEN };
        let part = |v: i32| if p.inherited { half(v) } else { v };
        let (source, days) = (format!("{reason}: {words}"), BROKEN_MEMORY);
        match (&p.to, kept) {
            (PromiseTo::Voters, true) => {
                self.group_remember(id, MemoryTopic::Legitimacy, part(3 * w), 540, &source);
                let lift = Effect {
                    kind: EffectKind::Approval,
                    amount: part(2 * w),
                    days: None,
                    target: None,
                };
                self.apply_effects(content, id, &[lift], &source);
            }
            (PromiseTo::Voters, false) => {
                self.group_remember(id, MemoryTopic::Legitimacy, part(-4 * w), days, &source);
                let until = Some(CampaignDay::new(self.day.units() + days));
                self.nation_mut(id).modifiers.push(Modifier {
                    kind: EffectKind::PublicMood,
                    amount: part(-w),
                    until,
                    source,
                    growing_to: None,
                });
            }
            (PromiseTo::Wing(wing), true) => {
                self.move_wing(id, *wing, part(8 * w));
                self.group_remember(id, MemoryTopic::Legitimacy, part(w), 540, &source);
            }
            (PromiseTo::Wing(wing), false) => {
                self.move_wing(id, *wing, part(-16 * w));
                if !self.polity(id).regime.competitive() {
                    // Who cannot trust the ruler's word looks for another ruler.
                    self.group_remember(id, MemoryTopic::Loyalty, part(-4 * w), days, &source);
                } else if self.own_party(id).is_some() {
                    let x = self.own_party_mut(id);
                    x.cohesion = (x.cohesion - part(4 * w)).max(0);
                }
                self.group_remember(id, MemoryTopic::Legitimacy, part(-w), days, &source);
            }
            (PromiseTo::Ally(ally), true) => {
                self.shift_trust(ally, id, 6 * w);
                self.owe_favour(id, ally);
                self.remember(id, ally, reason, 2 * w);
            }
            (PromiseTo::Ally(ally), false) => {
                self.shift_trust(ally, id, -11 * w);
                self.shift_world_trust(id, ally, -2 * w);
                self.st_mut().shift_opinion(id, ally, -8 * w);
                self.remember(id, ally, reason, -8 * w);
            }
        }
        let text = if kept {
            format!(
                "Promise kept. You told {} you would {words}.",
                in_sentence(&audience)
            )
        } else {
            format!("Promise broken. {audience} will not forget that you said you would {words}.")
        };
        self.event(id, true, text);
    }
    /// What a resignation does to the word of the one who leaves, for whoever weighs it. People
    /// do not let somebody off who runs away, or who tries the same again.
    pub(super) fn promises_left_behind(&self, id: &CountryId, excused: bool) -> Vec<String> {
        let (home, abroad): (Vec<&Promise>, Vec<&Promise>) =
            self.promises_of(id).into_iter().partition(|p| p.at_home());
        let many = |n: usize, what: &str| match n {
            1 => format!("Your open promise {what}"),
            n => format!("Your {n} open promises {what}"),
        };
        let mut lines = vec![];
        if !home.is_empty() {
            let verb = if home.len() == 1 { "counts" } else { "count" };
            let how = if excused { "half" } else { "in full" };
            let what = format!("at home {verb} {how} for your successor");
            lines.push(many(home.len(), &what));
        }
        if !abroad.is_empty() {
            let bind = if abroad.len() == 1 { "binds" } else { "bind" };
            let what = format!("to allies still {bind} the country in full");
            lines.push(many(abroad.len(), &what));
        }
        if excused && self.resents_broken_word(id) {
            lines.push("Half of the anger over broken promises leaves with you".into());
        }
        lines
    }
    fn resents_broken_word(&self, id: &CountryId) -> bool {
        let today = self.day;
        (self.polity(id).memories.iter()).any(|m| m.until > today && m.reason.starts_with(BROKEN))
            || (self.nation(id).modifiers.iter())
                .any(|m| m.until.is_none_or(|d| d > today) && m.source.starts_with(BROKEN))
    }
    /// The one who gave the word is gone. Allies dealt with the country and hold it to all of it.
    pub(super) fn promises_half_forgotten(&mut self, id: &CountryId) {
        let mut eased = vec![];
        for p in &mut self.st_mut().promises {
            if &p.by == id && p.at_home() && !p.inherited {
                p.inherited = true;
                if p.to == PromiseTo::Voters {
                    eased.push(promise_source(&p.goal));
                }
            }
        }
        for m in &mut self.nation_mut(id).modifiers {
            if m.source.starts_with(BROKEN) || eased.contains(&m.source) {
                m.amount = half(m.amount);
            }
        }
        for m in &mut self.polity_mut(id).memories {
            if m.reason.starts_with(BROKEN) {
                m.amount = half(m.amount);
            }
        }
    }
    pub(super) fn promises_validate(&self) -> Result<(), String> {
        let state = self.st();
        for (i, p) in state.promises.iter().enumerate() {
            let known = |c: &CountryId| state.nations.contains_key(c);
            let twice = (state.promises[..i].iter())
                .any(|o| o.by == p.by && o.to == p.to && o.goal.kind() == p.goal.kind());
            if !known(&p.by)
                || matches!(&p.to, PromiseTo::Ally(a) if !known(a) || a == &p.by)
                || p.made > self.day
                || p.due <= p.made
                || twice
            {
                return Err("Invalid promise".into());
            }
        }
        Ok(())
    }
}
fn promise_source(goal: &PromiseGoal) -> String {
    match goal {
        PromiseGoal::Peace => "A promise of peace",
        PromiseGoal::Focus(_) => "A promise of reform",
        PromiseGoal::Debt(_) => "A promise on the debt",
        PromiseGoal::Prices(_) => "A promise on prices",
        PromiseGoal::Calm(_) => "A promise of calm",
        PromiseGoal::Law(_) => "A promise of a law",
        PromiseGoal::Readiness(_) => "A promise on defence",
    }
    .into()
}
fn count_focuses(n: usize) -> String {
    match n {
        1 => "1 focus".into(),
        n => format!("{n} focuses"),
    }
}
/// Names of groups are written small inside a sentence, names of countries are not.
fn in_sentence(audience: &str) -> String {
    match audience {
        "Voters" => "voters".into(),
        "The people" => "the people".into(),
        other => other.into(),
    }
}
