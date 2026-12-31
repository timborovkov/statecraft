//! What a plan knows about the people of a country: how old they are, what they do, how much
//! schooling they have, where they come from and how they are spread. Everything is counted
//! from those who live there today, so it holds for any government with people, new ones too.
use super::*;

simple_enum!(
    /// A figure about the people that a mission can ask for, in percent.
    FocusFolk {
        Idle => "Without work, % of the workforce",
        Fields => "At work in the fields, % of the workforce",
        Taught => "Finished school, % of grown-ups",
    }
);
impl FocusFolk {
    pub fn key(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Fields => "fields",
            Self::Taught => "taught",
        }
    }
    /// What a mission asks for where the share is `now`, in percent.
    pub(super) fn goal(self, now: i64) -> i64 {
        let goal = match self {
            Self::Idle => (now - (now / 5).max(1)).max(4),
            Self::Fields => now - (now / 14).max(2),
            Self::Taught => now + (now / 5).clamp(2, 8),
        };
        goal.clamp(1, 99)
    }
}
/// Thousandths of the people, of the workforce or of the grown-ups.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FolkFacts {
    pub young: i64,
    pub old: i64,
    pub foreign: i64,
    pub towns: i64,
    /// Those who live in the largest province.
    pub largest: i64,
    pub idle: i64,
    pub fields: i64,
    pub taught: i64,
    /// Grown-ups who can read, as last published for the place they live in.
    pub literate: i64,
}
impl FolkFacts {
    /// How strongly each part about the people suits a country. Every score is the distance
    /// from what is common in the world, so the part follows from what stands out most.
    pub(super) fn scores(&self) -> Vec<(&'static str, i64)> {
        let unread = (970 - self.literate) * 4;
        vec![
            // Cities usually mean smaller families.
            ("folk_young", (self.young - 500 + self.towns * 3 / 10) * 5),
            ("folk_old", (self.old - 110) * 6),
            (
                "folk_foreign",
                if self.foreign >= 30 {
                    ((self.foreign - 50) * 2).min(450)
                } else {
                    -900
                },
            ),
            ("folk_idle", (self.idle - 90) * 2),
            ("folk_fields", (self.fields - 600) * 2),
            // Cities usually mean longer schooling.
            (
                "folk_school",
                ((self.towns * 6 / 10 - self.taught - 90) * 4)
                    .min(unread)
                    .min(420),
            ),
            (
                "folk_city",
                (self.largest * self.towns / 1000 - 300) * 11 / 10,
            ),
        ]
    }
}
impl World {
    pub fn focus_folk(&self, id: &CountryId) -> FolkFacts {
        let [mut all, mut young, mut old, mut foreign] = [0; 4];
        let [mut hands, mut idle, mut fields, mut taught] = [0; 4];
        let [mut largest, mut towns, mut readers] = [0; 3];
        for (place, p) in self.st().peopled(&id.0) {
            let here = p.count();
            all += here;
            largest = largest.max(here);
            towns += p.town_people();
            hands += p.labour();
            idle += p.doing(PopJob::Idle);
            fields += p.doing(PopJob::Farm);
            let home = province_profile(place).map_or(place, |x| x.country.0.as_str());
            readers += here * land_facts(home).map_or(1000, |f| i64::from(f.literate));
            for c in &p.communities {
                let [children, between, late] = c.bands();
                young += children;
                old += late;
                taught += (between + late) * i64::from(c.schooling);
                if c.papers != PopPapers::Citizen {
                    foreign += c.count();
                }
            }
        }
        let share = |part: i64, of: i64| part * 1000 / of.max(1);
        FolkFacts {
            young: share(young, all),
            old: share(old, all),
            foreign: share(foreign, all),
            towns: share(towns, all),
            largest: share(largest, all),
            idle: share(idle, hands),
            fields: share(fields, hands),
            taught: taught / (all - young).max(1),
            literate: readers / all.max(1),
        }
    }
    /// One figure about the people in whole percent, rounded.
    pub(super) fn focus_folk_share(&self, id: &CountryId, what: FocusFolk) -> i64 {
        let f = self.focus_folk(id);
        let n = match what {
            FocusFolk::Idle => f.idle,
            FocusFolk::Fields => f.fields,
            FocusFolk::Taught => f.taught,
        };
        (n + 5) / 10
    }
}
