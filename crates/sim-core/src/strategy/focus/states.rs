//! Reforms that begin in some states and spread.
//!
//! Where the law leaves much to the states of a federation, a large reform starts with those that
//! are willing. Once a year it is judged: if their share of the country's jobs has held and the
//! country is calm, more states join; if not, the last to join leave again. Until then only the
//! part of its effects comes that fits the people who live with it. Where the capital decides, the
//! same reform begins everywhere at once. Nothing here knows a country by name. The figures are
//! game design.
use super::*;

/// Percent of the people who are added at each step.
const STEP: i64 = 34;
/// Unrest at which nobody follows an example any more.
const CALM: i32 = 45;
/// How much more than usual building goes to states that try something new, in percent.
const DRAW: i64 = 40;

/// How far a reform has come.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Spread {
    /// Provinces that live with it, in the order in which they joined.
    pub joined: Vec<String>,
    /// Jobs there for a thousand in the whole country, when this step began.
    pub jobs: i64,
    pub judged: CampaignDay,
}
/// A reform as the page shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpreadView {
    pub joined: usize,
    pub states: usize,
    /// Percent of the people.
    pub people: i64,
    pub next: Option<CampaignDay>,
    pub works: bool,
}
/// The part of an effect that fits so many percent of the people, rounded to the nearest.
pub(super) fn share_of(amount: i32, percent: i64) -> i32 {
    ((i64::from(amount) * percent * 2 + 100 * i64::from(amount.signum())) / 200) as i32
}
impl World {
    pub fn has_states(&self, id: &CountryId) -> bool {
        let politics = self.st().politics.countries.get(id);
        politics.is_some_and(|p| p.law(Statute::FederalStates.category()) == Statute::FederalStates)
            && self.st().provinces_of(&id.0).nth(1).is_some()
    }
    /// Provinces with the most willing first: good roads and no quarrel with the capital.
    fn willing(&self, id: &CountryId) -> Vec<(String, i64)> {
        let mut all: Vec<_> = (self.st().provinces_of(&id.0))
            .filter_map(|(p, _)| {
                let f = province_profile(p)?;
                let will = f.infrastructure - f.restive * 2;
                Some((-will, p.to_string(), i64::from(f.people.max(1))))
            })
            .collect();
        all.sort();
        all.into_iter().map(|(_, p, n)| (p, n)).collect()
    }
    /// The first states that together hold so many percent of the people.
    fn first_states(&self, id: &CountryId, percent: i64) -> Vec<String> {
        let all = self.willing(id);
        let sum: i64 = all.iter().map(|p| p.1).sum();
        let mut so_far = 0;
        // A state too many is left out when that comes closer.
        let few = all.into_iter().take_while(|(_, n)| {
            let gap = sum * percent - so_far * 100;
            let more = so_far == 0 || percent >= 100 || gap * 2 > n * 100;
            so_far += n;
            more
        });
        few.map(|p| p.0).collect()
    }
    fn people_share(&self, id: &CountryId, joined: &[String]) -> i64 {
        let (mut here, mut sum) = (0, 0);
        for (p, n) in self.willing(id) {
            sum += n;
            here += if joined.contains(&p) { n } else { 0 };
        }
        here * 100 / sum.max(1)
    }
    /// Jobs in some provinces for a thousand in the country.
    fn jobs_share(&self, id: &CountryId, joined: &[String]) -> i64 {
        let (mut here, mut sum) = (0, 0);
        for p in self.st().economy.places_of(&id.0) {
            let staff: i64 = p.buildings.iter().map(|b| b.staff).sum();
            sum += staff;
            here += if joined.contains(&p.id) { staff } else { 0 };
        }
        here * 1000 / sum.max(1)
    }
    fn spread_works(&self, id: &CountryId, s: &Spread) -> bool {
        // One in a hundred is within what a good or bad year does.
        self.jobs_share(id, &s.joined) * 100 >= s.jobs * 99 && self.polity(id).unrest < CALM
    }
    /// How far a reform of this name has come, if it runs.
    pub fn spread(&self, id: &CountryId, key: &str) -> Option<SpreadView> {
        let spirits = &self.focus_record(id)?.spirits;
        let s = spirits.iter().find(|s| s.key == key)?.spread.as_ref()?;
        let states = self.st().provinces_of(&id.0).count();
        let people = self.people_share(id, &s.joined);
        Some(SpreadView {
            joined: s.joined.len().min(states),
            states,
            people,
            next: (people < 100).then(|| CampaignDay::new(s.judged.units() + 365)),
            works: self.spread_works(id, s),
        })
    }
    /// What the start of such a reform means, as a sentence.
    pub(super) fn spread_text(&self, content: &Content, id: &CountryId, key: &str) -> String {
        let Some(s) = self.focus_plan(id).and_then(|p| p.spirit(key)) else {
            return key.into();
        };
        let effects = self.focus_spirit_text(content, id, s).join(", ");
        let end = self.focus_spirit_end(content, id, s);
        if !self.has_states(id) {
            return format!(
                "\"{}\" begins in the whole country: {effects}, {end}",
                s.name
            );
        }
        let first = self.first_states(id, STEP);
        let names: Vec<_> = (first.iter().take(3))
            .map(|p| self.province_name(content, p))
            .collect();
        let more = match first.len() - names.len() {
            0 => String::new(),
            n => format!(" and {n} more"),
        };
        format!(
            "\"{}\" begins in willing states with {}% of the people: {}{more}. More join each year while jobs there keep up and unrest is below {CALM}. In the whole country: {effects}, {end}",
            s.name,
            self.people_share(id, &first),
            names.join(", "),
        )
    }
    pub(super) fn begin_spread(&mut self, content: &Content, id: &CountryId, key: &str) {
        self.begin_focus_spirit(content, id, key);
        let percent = if self.has_states(id) { STEP } else { 100 };
        let joined = self.first_states(id, percent);
        self.keep_spread(id, key, joined);
    }
    /// Every state has to follow, whether it likes to or not. Begins the reform if need be.
    pub(super) fn whole_spread(&mut self, content: &Content, id: &CountryId, key: &str) {
        if self.spread(id, key).is_none() {
            self.begin_focus_spirit(content, id, key);
        }
        let all = self.first_states(id, 100);
        self.keep_spread(id, key, all);
    }
    fn keep_spread(&mut self, id: &CountryId, key: &str, joined: Vec<String>) {
        let (jobs, judged) = (self.jobs_share(id, &joined), self.day);
        let people = self.people_share(id, &joined);
        let Some(spirit) = self.focus_plan(id).and_then(|p| p.spirit(key)) else {
            return;
        };
        let record = self.focus_record_mut(id);
        let Some(s) = record.spirits.iter_mut().find(|s| s.key == key) else {
            return;
        };
        s.spread = Some(Spread {
            joined,
            jobs,
            judged,
        });
        for (kind, amount) in spirit.effects {
            self.nation_mut(id)
                .set_modifier(spirit.name, *kind, share_of(*amount, people));
        }
    }
    /// Once a year each reform that has not reached everybody is judged.
    pub(super) fn spreads_daily(&mut self, id: &CountryId) {
        let day = self.day.units();
        let due = |s: &NationalSpirit| {
            let s = s
                .spread
                .as_ref()
                .filter(|s| day >= s.judged.units() + 365)?;
            Some(s.clone())
        };
        let spirits = self.focus_record(id).into_iter().flat_map(|r| &r.spirits);
        let due: Vec<_> = (spirits.filter_map(|s| Some((s.key.clone(), due(s)?)))).collect();
        for (key, s) in due {
            let now = self.people_share(id, &s.joined);
            if now >= 100 {
                continue;
            }
            let works = self.spread_works(id, &s);
            let goal = match (self.has_states(id), works) {
                (false, _) => 100,
                (true, true) => (now + STEP).min(100),
                (true, false) => (now - STEP).max(STEP),
            };
            let before = s.joined.len();
            let mut next = self.first_states(id, goal);
            if goal > now && next.len() <= before {
                next = (self.first_states(id, 100).into_iter().take(before + 1)).collect();
            } else if goal < now {
                let least = self.first_states(id, STEP).len();
                next.truncate((before - 1).max(least));
            }
            let after = next.len();
            self.keep_spread(id, &key, next);
            let name = (self.focus_plan(id).and_then(|p| p.spirit(&key))).map_or("", |s| s.name);
            let people = self.spread(id, &key).map_or(0, |v| v.people);
            let text = match after.cmp(&before) {
                std::cmp::Ordering::Greater if people >= 100 => {
                    format!("{name}: every state has joined.")
                }
                std::cmp::Ordering::Greater => format!(
                    "{name}: {} more states join, with {people}% of the people now.",
                    after - before
                ),
                std::cmp::Ordering::Less => {
                    format!(
                        "{name}: {} states give up. {people}% of the people are left.",
                        before - after
                    )
                }
                std::cmp::Ordering::Equal => format!("{name}: no new state joins this year."),
            };
            if id == &self.player {
                self.event(id, false, text);
            }
        }
    }
    /// States that try something new draw builders, until it is nothing new.
    pub(super) fn spread_draws(&self, id: &CountryId) -> Vec<(String, i64)> {
        let spirits = self.focus_record(id).into_iter().flat_map(|r| &r.spirits);
        (spirits.filter_map(|s| s.spread.as_ref()))
            .filter(|s| self.people_share(id, &s.joined) < 100)
            .flat_map(|s| s.joined.iter().map(|p| (p.clone(), DRAW)))
            .collect()
    }
    pub(super) fn spread_sound(&self, s: &NationalSpirit) -> bool {
        s.spread.as_ref().is_none_or(|x| {
            let known = |p: &String| province_profile(p).is_some();
            let once = x.joined.iter().collect::<BTreeSet<_>>().len() == x.joined.len();
            once && x.joined.iter().all(known)
                && x.judged <= self.day
                && (0..=1000).contains(&x.jobs)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn start(player: &str) -> (Content, World) {
        let content = Content::grand_strategy_world().unwrap();
        let world = World::new(&content, CountryId(player.into()), 2000).unwrap();
        (content, world)
    }
    /// The rule asks for a federation with several states, and for nothing else.
    #[test]
    fn a_reform_spreads_state_by_state_in_every_federation() {
        let (content, mut world) = start("AUS");
        let ids: Vec<_> = world.countries.keys().cloned().collect();
        let (mut federal, mut central) = (vec![], 0);
        for id in ids {
            let plan = world.focus_plan(&id).unwrap();
            let Some(s) = plan
                .tree
                .all_spirits()
                .find(|s| !s.opening && !s.effects.is_empty())
            else {
                continue;
            };
            world.begin_spread(&content, &id, s.key);
            let v = world.spread(&id, s.key).unwrap();
            if !world.has_states(&id) {
                assert_eq!(v.people, 100, "{}", id.0);
                assert_eq!(v.next, None);
                central += 1;
                continue;
            }
            federal.push(id.0.clone());
            assert!(
                v.joined < v.states && (30..100).contains(&v.people),
                "{} {v:?}",
                id.0
            );
            // A good year, and a year of riots.
            let year = |w: &mut World, unrest: i32| {
                let politics = w.st_mut().politics.countries.get_mut(&id).unwrap();
                politics.unrest = unrest;
                let r = w.focus_record_mut(&id);
                let s = r.spirits.iter_mut().find(|x| x.key == s.key).unwrap();
                let s = s.spread.as_mut().unwrap();
                s.judged = CampaignDay::new(0);
                w.day = CampaignDay::new(400);
                w.spreads_daily(&id);
                w.spread(&id, s_key(w, &id)).unwrap()
            };
            fn s_key(w: &World, id: &CountryId) -> &'static str {
                let all = w.focus_plan(id).unwrap().tree.all_spirits();
                all.filter(|s| !s.opening && !s.effects.is_empty())
                    .map(|s| s.key)
                    .next()
                    .unwrap()
            }
            let more = year(&mut world, 10);
            assert!(more.people > v.people, "{}: {more:?}", id.0);
            let fewer = year(&mut world, 90);
            assert!(fewer.people < more.people, "{}: {fewer:?}", id.0);
            for _ in 0..4 {
                year(&mut world, 10);
            }
            let all = world.spread(&id, s.key).unwrap();
            assert_eq!((all.people, all.next), (100, None), "{}", id.0);
        }
        println!(
            "{} federations: {}; {central} others",
            federal.len(),
            federal.join(" ")
        );
        assert!(federal.len() >= 8 && central > 10);
    }
}
