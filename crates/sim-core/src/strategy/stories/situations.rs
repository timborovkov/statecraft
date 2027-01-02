//! Situations: what a storyline can grow out of besides a policy.
//!
//! A government that follows no plan still has a country to govern. Once a month every
//! country is measured against one table: lasting troubles, laws, treaties, the last quarrel
//! abroad. The day since which a situation holds is kept, so a storyline that grows out of
//! it can say how long that has been so. The table names no country, and a storyline refers
//! to it by key. New situations are lines here, not rules of their own.
use super::*;

/// A key, what the player reads as its name, and what has to hold.
type Situation = (&'static str, &'static str, &'static [If]);

/// Days a situation must have lasted before a storyline may grow out of it.
pub(super) const SETTLED_IN: u32 = 90;
/// Days after a storyline has ended before a situation may begin the next one. What the
/// government did itself does not have to wait.
pub(super) const SITUATION_REST: u32 = 300;

pub(super) static SITUATIONS: &[Situation] = &[
    ("in_debt", "The public debt", &[If::Over(Gauge::Debt, 60)]),
    (
        "slow_offices",
        "Slow offices",
        &[If::Under(Gauge::Administration, 60)],
    ),
    (
        "short_of_power",
        "Too little power",
        &[If::Under(Gauge::Energy, 100)],
    ),
    (
        "short_of_food",
        "Too little food",
        &[If::Under(Gauge::Food, 100)],
    ),
    (
        "angry",
        "Anger in the streets",
        &[If::Over(Gauge::Unrest, 25)],
    ),
    (
        "doubted",
        "A government in doubt",
        &[If::Under(Gauge::Legitimacy, 50)],
    ),
    ("poor", "A poor country", &[If::Under(Gauge::Wealth, 9000)]),
    (
        "rich_and_calm",
        "Wealth and calm",
        &[If::Over(Gauge::Wealth, 8000), If::Under(Gauge::Unrest, 25)],
    ),
    (
        "free_press",
        "A free press",
        &[If::Either(&[
            If::Lives(Statute::FreePress),
            If::Lives(Statute::OpenRecords),
        ])],
    ),
    (
        "silent_press",
        "A silent press",
        &[If::Either(&[
            If::Lives(Statute::StatePress),
            If::Lives(Statute::LicensedPress),
        ])],
    ),
    (
        "languages",
        "More than one language",
        &[If::Over(Gauge::Tongues, 2)],
    ),
    ("bound", "A treaty", &[If::Bound]),
    ("shaken", "The last quarrel abroad", &[If::Shaken]),
    ("cold_border", "A cold border", &[If::ColdBorder(15)]),
];

pub(super) fn situation(key: &str) -> Option<&'static Situation> {
    SITUATIONS.iter().find(|s| s.0 == key)
}

/// Days for which a crisis or a war that is over still weighs on a country.
const SHAKEN_FOR: u32 = 1100;

impl World {
    /// Once a month: which situations hold, and since when.
    pub(super) fn note_situations(&mut self, content: &Content, id: &CountryId) {
        let today = self.day;
        // What holds at the first look was so when the campaign began.
        let first = today.units() < 35;
        let mut kept = (self.ledger(id)).map_or_else(BTreeMap::new, |l| l.situations.clone());
        for (key, _, facts) in SITUATIONS {
            if !facts.iter().all(|f| self.story_fact(content, id, *f)) {
                kept.remove(*key);
                continue;
            }
            let noticed = if first { CampaignDay::new(0) } else { today };
            // Treaties, crises and wars have a day of their own.
            let day = match *key {
                "bound" => self.bound_since(id),
                "shaken" => self.shaken_on(id),
                _ => None,
            };
            match day {
                Some(day) => {
                    kept.insert((*key).into(), day);
                }
                None => {
                    kept.entry((*key).into()).or_insert(noticed);
                }
            }
        }
        self.ledger_mut(id).situations = kept;
    }
    /// The day of the oldest treaty in force.
    pub(super) fn bound_since(&self, id: &CountryId) -> Option<CampaignDay> {
        let treaties = self.st().statecraft.treaties.iter();
        (treaties.filter(|t| t.binds(id)).map(|t| t.signed)).min()
    }
    /// The day on which the last crisis or war of this country ended, if it was not long ago.
    pub(super) fn shaken_on(&self, id: &CountryId) -> Option<CampaignDay> {
        let state = self.st();
        let crises = (state.statecraft.settled_crises.iter())
            .filter(|c| &c.claimant == id || &c.target == id)
            .map(|c| c.ended);
        let wars = (state.concluded.iter())
            .filter(|w| &w.attacker == id || &w.defender == id)
            .map(|w| w.ended);
        let last = crises.chain(wars).max()?;
        (self.day.units() - last.units() < SHAKEN_FOR).then_some(last)
    }
    /// Since when a storyline could have grown out of this situation.
    pub(super) fn settled_in(&self, id: &CountryId, key: &str) -> Option<CampaignDay> {
        let ledger = self.ledger(id)?;
        let day = *ledger.situations.get(key)?;
        let last = (ledger.tales.iter().map(|t| (&t.chain, t.ended)))
            .chain(ledger.ended.iter().map(|(c, d)| (c, *d)))
            .filter(|(c, _)| is_storyline(c))
            .map(|(_, d)| d.units())
            .max();
        let today = self.day.units();
        (today - day.units() >= SETTLED_IN && last.is_none_or(|d| today - d >= SITUATION_REST))
            .then_some(day)
    }
}
