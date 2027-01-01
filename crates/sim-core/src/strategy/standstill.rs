//! Doing nothing has a price. A government without a national focus under way and
//! without orders of its own drifts into a standstill: voters stop waiting for results,
//! supporters lose patience and problems grow. Work clears it, faster than it came.
use super::*;

/// Months a government may rest before anybody minds.
const GRACE: i32 = 5;
const LONGEST: i32 = 36;
/// Days between two reviews.
const REVIEW: u32 = 30;
/// Months of standstill that a month of work makes up for.
const CLEARED: i32 = 3;

/// Orders that change nothing at home or abroad.
fn idle_order(action: &Action) -> bool {
    use StrategyAction as S;
    let Action::Strategy { action } = action else {
        return matches!(action, Action::Developer { .. });
    };
    matches!(
        action,
        S::Configure { .. }
            | S::TakeOver { .. }
            | S::Cheat(_)
            | S::AssignEnvoy { .. }
            | S::RecallEnvoy { .. }
            | S::Respond { .. }
            // A word is not a deed; keeping it is.
            | S::Promise { .. }
    )
}

impl World {
    /// Whole months this government has got nothing done, if anybody minds yet.
    pub fn standstill(&self, id: &CountryId) -> i32 {
        (self.strategy.as_ref())
            .and_then(|s| s.nations.get(id))
            .map_or(0, |n| (n.standstill - GRACE).max(0))
    }
    /// What the standstill takes from approval. People in a closed system expect less.
    pub fn standstill_mood(&self, id: &CountryId) -> i32 {
        let months = self.standstill(id);
        if months == 0 {
            0
        } else if self.polity(id).regime.competitive() {
            (3 + months * 3 / 4).min(16)
        } else {
            (2 + months / 3).min(8)
        }
    }
    pub(crate) fn note_deed(&mut self, id: &CountryId, action: &Action) {
        if self.strategy.is_none() || idle_order(action) {
            return;
        }
        // Writing here copies the shared state of the whole world, so it is done only
        // where the next review would see nothing else: a focus under way is enough.
        let (n, day) = (self.nation(id), self.day);
        let month = |d: CampaignDay| d.units() / REVIEW;
        if n.agenda.is_none() && n.last_deed.is_none_or(|d| month(d) != month(day)) {
            self.nation_mut(id).last_deed = Some(day);
        }
    }
    pub(super) fn standstill_monthly(&mut self, ids: &[CountryId]) {
        for id in ids {
            let today = self.day.units();
            let recent = |d: CampaignDay| today.saturating_sub(d.units()) <= REVIEW;
            let n = self.nation(id);
            let before = n.standstill;
            let works = n.agenda.is_some() || n.last_deed.is_some_and(recent);
            let now = if recent(self.polity(id).office_since) {
                0
            } else if works {
                (before - CLEARED).max(0)
            } else {
                (before + 1).min(LONGEST)
            };
            self.nation_mut(id).standstill = now;
            if now <= before {
                continue;
            }
            let text = match now - GRACE {
                1 => "Months without a decision: people ask what the government is for.",
                7 => "A year without results. Your own supporters are losing patience.",
                19 => "Two years of standstill. Problems grow, and nobody deals with them.",
                _ => continue,
            };
            self.record_politics(id, true, text.into());
        }
    }
}
