//! A debt brake that binds. From the day it becomes law, each budget year may end only
//! so far below where it began, and a government that goes further pays in trust.
use super::*;

/// Deficit a budget year may run up, in basis points of GDP.
pub const DEFICIT_LIMIT: i64 = 300;
/// Days of a budget year, twelve monthly closings.
pub const BUDGET_YEAR: u32 = 360;
const BROKEN_RULE: &str = "The budget rule was broken";
/// Days people remember that a government broke its own rule.
const BREACH_MEMORY: u32 = 720;

/// The budget year under way.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BudgetWatch {
    pub since: CampaignDay,
    /// Cash and savings less debt when the year began.
    pub opening: i64,
    /// Broken this year.
    #[serde(default)]
    pub broken: bool,
    /// Budget years in which the rule was broken.
    #[serde(default)]
    pub breaches: u32,
    /// Broken last year: lenders wait for a year that is kept.
    #[serde(default)]
    pub doubted: bool,
}
/// Where the budget stands against the rule, for whoever wants to read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BudgetRoom {
    /// Deficit since the year began, in basis points of GDP; below zero for a surplus.
    pub deficit: i64,
    /// Money that may still be spent beyond revenue, zero once the limit is reached.
    pub left: Money,
    pub ends: CampaignDay,
    pub broken: bool,
    /// A war suspends the rule, and a new budget year begins with peace.
    pub suspended: bool,
}
impl BudgetWatch {
    pub(super) fn valid(&self, day: CampaignDay) -> bool {
        self.since <= day
    }
}
fn percent(bps: i64) -> String {
    format!("{}.{}%", bps.abs() / 100, bps.abs() % 100 / 10)
}

impl World {
    /// How far this year's budget is from the limit, or nothing where no rule binds it.
    pub fn budget_room(&self, content: &Content, id: &CountryId) -> Option<BudgetRoom> {
        let p = self.public_finance(id)?;
        let w = p.office.watch.as_ref()?;
        let size = self.gdp(content, id);
        let spent = w.opening - self.net_worth(id);
        Some(BudgetRoom {
            deficit: spent * 10_000 / size,
            left: Money((size * DEFICIT_LIMIT / 10_000 - spent).max(0)),
            ends: CampaignDay::new(w.since.units() + BUDGET_YEAR),
            broken: w.broken,
            suspended: self.wars_home(id) > 0,
        })
    }
    /// The day a steady daily deficit from `start` on breaks the rule, if that falls
    /// within this budget year.
    pub fn budget_breach_day(
        &self,
        content: &Content,
        id: &CountryId,
        start: CampaignDay,
        deficit: Money,
    ) -> Option<CampaignDay> {
        let room = self.budget_room(content, id)?;
        if deficit.0 <= 0 || room.broken || room.suspended {
            return None;
        }
        let days = u32::try_from(room.left.0 / deficit.0 + 1).ok()?;
        let day = CampaignDay::new(start.max(self.day).units().checked_add(days)?);
        (day <= room.ends).then_some(day)
    }
    /// What an order says when its price does not fit into this year's budget.
    pub(in crate::strategy) fn budget_warning(
        &self,
        content: &Content,
        id: &CountryId,
        price: i64,
    ) -> Option<String> {
        let room = self.budget_room(content, id)?;
        (price > room.left.0 && !room.broken && !room.suspended).then(|| {
            format!(
                "Breaks your budget rule: a deficit above {} of GDP this year costs trust",
                percent(DEFICIT_LIMIT)
            )
        })
    }
    pub(in crate::strategy) fn set_budget_rule(&mut self, id: &CountryId, rule: BudgetRule) {
        let (since, opening) = (self.day, self.net_worth(id));
        let office = &mut self.purse_mut(id).office;
        office.rule = rule;
        office.watch = (rule == BudgetRule::Brake).then_some(BudgetWatch {
            since,
            opening,
            broken: false,
            breaches: 0,
            doubted: false,
        });
    }
    /// The books moved because money changed its worth. Nobody spent or earned it, so the
    /// budget year is measured from a point that moves with them.
    pub(super) fn budget_revalued(&mut self, id: &CountryId, change: i64) {
        if let Some(w) = &mut self.purse_mut(id).office.watch {
            w.opening += change;
        }
    }
    /// Close the month's books against the rule.
    pub(super) fn step_budget_rule(&mut self, content: &Content, id: &CountryId) {
        if self.purse(id).office.rule == BudgetRule::Free {
            return;
        }
        // Campaigns saved before the rule was watched begin their first year now.
        let Some(room) = self.budget_room(content, id) else {
            return self.set_budget_rule(id, BudgetRule::Brake);
        };
        let (day, now) = (self.day, self.net_worth(id));
        // What a war costs is not held against the peace: a new year begins with it.
        if room.suspended {
            let watch = self.purse_mut(id).office.watch.as_mut().expect("a rule");
            watch.since = day;
            watch.opening = now;
            watch.doubted |= watch.broken;
            watch.broken = false;
            return;
        }
        if room.deficit > DEFICIT_LIMIT && !room.broken {
            self.break_budget_rule(id, room.deficit);
        }
        if day < room.ends {
            return;
        }
        let watch = self.purse_mut(id).office.watch.as_mut().expect("a rule");
        let kept = !watch.broken;
        watch.since = day;
        watch.opening = now;
        watch.doubted = watch.broken;
        watch.broken = false;
        if kept {
            self.group_remember(
                id,
                MemoryTopic::Legitimacy,
                2,
                360,
                "The budget rule was kept",
            );
        }
        if id == &self.player {
            let text = if kept {
                "The budget year ends within the rule."
            } else {
                "A new budget year begins. Lenders wait to see whether the rule is kept this time."
            };
            self.event(id, false, text);
        }
    }
    fn break_budget_rule(&mut self, id: &CountryId, deficit: i64) {
        let watch = self.purse_mut(id).office.watch.as_mut().expect("a rule");
        watch.broken = true;
        watch.breaches += 1;
        // A second breach is believed to be a habit.
        let again = (watch.breaches as i32 - 1).min(2);
        let cost = 5 + ((deficit - DEFICIT_LIMIT) / 100).clamp(0, 3) as i32 + 2 * again;
        for (topic, points) in [
            (MemoryTopic::Legitimacy, -cost),
            (MemoryTopic::Group(GroupKind::Business), -8),
            (MemoryTopic::Group(GroupKind::Professionals), -5),
        ] {
            self.group_remember(id, topic, points, BREACH_MEMORY, BROKEN_RULE);
        }
        self.event(
            id,
            true,
            format!(
                "The government breaks its own budget rule: a deficit of {} of GDP against {} allowed. −{cost} legitimacy, and lenders lose confidence.",
                percent(deficit),
                percent(DEFICIT_LIMIT)
            ),
        );
    }
}
