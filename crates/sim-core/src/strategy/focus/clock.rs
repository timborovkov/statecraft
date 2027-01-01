//! The population clock: what a country loses when more people stop working than begin.
//!
//! The ages of the people, their work and the cost of pensions are counted elsewhere, and missing
//! hands are missed there. This adds what leaves with those who retire: what they knew. In every
//! country where the next ten years take more workers than they bring, output per year is a
//! little lower each year. Focuses can buy time, in which the clock stands still, and newcomers,
//! births and a later pension change the ages themselves. Nothing here knows a country by name.
//! The figures are game design.
use super::*;
use crate::strategy::population::AGE_BANDS;

/// Fewer workers in ten years, for a thousand today, from which the clock runs.
pub const CLOCK_RUNS: i64 = 10;
/// Months times missing workers that cost one percent of output, and the most that is lost.
const ONE_PERCENT: i64 = 2400;
const MOST: i32 = 8;
/// A country of the young has a use for time as well: months that are worth one point of income.
const SPARE: i32 = 6;
const SOURCE: &str = "Know-how that retires";

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Clock {
    /// Months for which it has run.
    pub months: i32,
    /// It stands still before this day.
    pub still: Option<CampaignDay>,
    /// Output lost, in percent.
    pub lost: i32,
}
/// Who works, and who will begin and stop in ten years.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClockView {
    pub workers: i64,
    pub begin: i64,
    pub stop: i64,
}
impl ClockView {
    /// Fewer workers in ten years, for a thousand today.
    pub fn short(&self) -> i64 {
        (self.stop - self.begin) * 1000 / self.workers.max(1)
    }
    pub fn runs(&self) -> bool {
        self.short() >= CLOCK_RUNS
    }
}
/// People between two ages in years, from five-year groups.
fn aged(ages: &[i64; AGE_BANDS], from: i64, to: i64) -> i64 {
    let part = |i: usize| {
        let start = i as i64 * 5;
        (to.min(start + 5) - from.max(start)).clamp(0, 5)
    };
    (ages.iter().enumerate())
        .map(|(i, n)| n * part(i) / 5)
        .sum()
}
impl World {
    /// Counted from those who live in the country today, so newcomers and births are in it.
    pub fn population_clock(&self, id: &CountryId) -> ClockView {
        let ages = self.population_of(&id.0).ages;
        // People often work beyond the age at which a pension begins, and seldom beyond seventy.
        let end = self
            .pension_scheme(&id.0)
            .map_or(65, |s| i64::from(s.age) / 12);
        let end = end.clamp(60, 70);
        ClockView {
            workers: aged(&ages, 15, end),
            begin: aged(&ages, 5, 15),
            stop: aged(&ages, end - 10, end),
        }
    }
    pub fn clock(&self, id: &CountryId) -> Option<&Clock> {
        self.focus_record(id)?.clock.as_ref()
    }
    pub(super) fn clock_month(&mut self, id: &CountryId) {
        let view = self.population_clock(id);
        let day = self.day;
        let old = self.clock(id).cloned();
        if old.is_none() && !view.runs() {
            return;
        }
        let mut c = old.unwrap_or_default();
        c.still = c.still.filter(|d| *d > day);
        if !view.runs() {
            c.months -= 1;
        } else if c.still.is_none() {
            c.months += 1;
        }
        c.months = c.months.max(0);
        let short = view.short().max(CLOCK_RUNS);
        c.lost = ((i64::from(c.months) * short / ONE_PERCENT) as i32).min(MOST);
        let lost = c.lost;
        let over = c.months == 0 && !view.runs();
        self.focus_record_mut(id).clock = (!over).then_some(c);
        (self.nation_mut(id)).set_modifier(SOURCE, EffectKind::Production, -lost);
    }
    pub(super) fn time_text(&self, content: &Content, id: &CountryId, months: i32) -> String {
        if self.clock(id).is_some() {
            return format!("The population clock stands still for {months} months more");
        }
        let effect = Effect {
            kind: EffectKind::Income,
            amount: months / SPARE,
            days: None,
            target: None,
        };
        self.effect_text(content, id, &effect)
    }
    /// True if the clock of the country runs, so that time is of use.
    pub(super) fn buy_time(&mut self, id: &CountryId, months: i32) -> bool {
        let day = self.day;
        let Some(c) = &mut self.focus_record_mut(id).clock else {
            return false;
        };
        let from = c.still.map_or(day, |d| d.max(day));
        c.still = Some(CampaignDay::new(from.units() + months as u32 * 30));
        true
    }
    pub(super) const fn spare_time(months: i32) -> i32 {
        months / SPARE
    }
    pub(super) fn clock_sound(c: &Clock) -> bool {
        (0..=12_000).contains(&c.months) && (0..=MOST).contains(&c.lost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Content;

    fn start(player: &str) -> (Content, World) {
        let content = Content::grand_strategy_world().unwrap();
        let world = World::new(&content, CountryId(player.into()), 2000).unwrap();
        (content, world)
    }
    /// The rule follows the ages of the people and nothing else.
    #[test]
    fn the_clock_runs_where_more_people_stop_than_begin() {
        let (content, mut world) = start("URY");
        let ids: Vec<_> = world.countries.keys().cloned().collect();
        let mut runs = vec![];
        for id in &ids {
            let view = world.population_clock(id);
            assert!(
                view.workers > 0 && view.begin > 0 && view.stop > 0,
                "{}",
                id.0
            );
            world.clock_month(id);
            assert_eq!(world.clock(id).is_some(), view.runs(), "{}", id.0);
            if view.runs() {
                runs.push(format!("{} {}", id.0, view.short()));
            }
        }
        println!("{} clocks: {}", runs.len(), runs.join(", "));
        assert!(runs.len() >= 5 && runs.len() < ids.len() / 2);
        world.validate(&content).unwrap();
    }
    #[test]
    fn time_can_be_bought_and_the_loss_stays() {
        let (content, mut world) = start("URY");
        let ids: Vec<_> = world.countries.keys().cloned().collect();
        let old = ids
            .iter()
            .max_by_key(|id| world.population_clock(id).short());
        let old = old.unwrap().clone();
        let month = |w: &mut World| {
            w.day = CampaignDay::new(w.day.units() + 30);
            w.clock_month(&old);
            w.clock(&old).unwrap().clone()
        };
        for _ in 0..60 {
            month(&mut world);
        }
        let five = world.clock(&old).unwrap().clone();
        assert!(five.months == 60 && five.lost >= 1, "{five:?}");
        assert!(world.buy_time(&old, 12));
        for _ in 0..11 {
            assert_eq!(month(&mut world).months, 60);
        }
        month(&mut world);
        assert!(month(&mut world).months > 60);
        let lost = (world.nation(&old).modifiers.iter())
            .find(|m| m.source == SOURCE)
            .map_or(0, |m| m.amount);
        assert_eq!(lost, -world.clock(&old).unwrap().lost);
        let young = ids
            .iter()
            .min_by_key(|id| world.population_clock(id).short());
        assert!(!world.buy_time(young.unwrap(), 12));
        world.focus_validate(&content).unwrap();
    }
}
