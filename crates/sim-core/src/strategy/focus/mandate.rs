//! Mandate: what it takes to get great work through an elected assembly.
//!
//! In every country where the vote is open and a house sits, a great focus needs a majority in
//! each house that must agree. Votes that the government lacks are bought with influence. After a
//! clear win at the polls the same work is cheaper for two years. Houses, benches and results are
//! those of the politics of each country; nothing here knows a country by name. The figures are
//! game design.
use super::*;
use crate::strategy::politics::{ChamberKind, ChamberPower, years_after};

/// Longest work, in days, that an assembly lets through without a count.
const ROUTINE: u32 = 140;
/// Most influence that missing votes cost, all houses together.
const DEAR: i32 = 15;
/// Influence a clear win saves, and how many years voters are taken to have meant it.
const EASE: i32 = 10;
const FRESH: u16 = 2;
/// Lead over the next party, in tenths of a percent of the vote, that makes a win clear.
const CLEAR: i32 = 50;

/// A house that has to agree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MandateHouse {
    pub name: String,
    pub seats: i32,
    /// Seats of the parties in government, and the fewest that outvote everybody else.
    pub ours: i32,
    pub need: i32,
}
impl MandateHouse {
    pub fn short(&self) -> i32 {
        (self.need - self.ours).max(0)
    }
    /// One point of influence for each percent of the seats that is missing, begun ones too.
    fn price(&self) -> i32 {
        (self.short() * 100 + self.seats - 1) / self.seats.max(1)
    }
}
/// How free the hands of an elected government are today.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mandate {
    pub houses: Vec<MandateHouse>,
    /// The first day on which the last clear win no longer counts.
    pub clear_until: Option<CampaignDay>,
}
impl Mandate {
    pub fn majority(&self) -> bool {
        self.houses.iter().all(|h| h.short() == 0)
    }
    /// Influence that missing votes add to great work.
    pub fn votes_price(&self) -> i32 {
        self.houses.iter().map(|h| h.price()).sum::<i32>().min(DEAR)
    }
    pub fn ease(&self) -> i32 {
        if self.clear_until.is_some() { EASE } else { 0 }
    }
}
impl NationalFocus {
    /// Whether an assembly counts heads before the work begins.
    pub fn is_great(&self) -> bool {
        self.days > ROUTINE
    }
}
impl World {
    /// Nothing where nobody is elected or no house can say no.
    pub fn mandate(&self, id: &CountryId) -> Option<Mandate> {
        let p = self.politics_of(id).filter(|p| p.regime.competitive())?;
        let c = &self.countries[id];
        let governs =
            |party: &crate::PartyId| *party == c.ruling_party || c.coalition.contains(party);
        let houses: Vec<_> = (p.chambers.iter())
            .filter(|h| h.power == ChamberPower::Equal && h.kind != ChamberKind::Consultative)
            .filter(|h| h.seats > 0)
            .map(|h| MandateHouse {
                name: h.name.clone(),
                seats: h.seats,
                ours: (h.benches.iter().filter(|b| governs(&b.party)))
                    .map(|b| b.seats)
                    .sum(),
                need: h.majority(),
            })
            .collect();
        if houses.is_empty() {
            return None;
        }
        // Only the vote that chose the government counts, and only for those who won it.
        let office = self.deciding_office(id);
        let last = (p.elections.results.iter().rev()).find(|r| Some(r.office) == office);
        let clear_until = last
            .filter(|r| r.trusted && r.winner == c.ruling_party)
            .filter(|r| {
                let of = |party: &crate::PartyId| {
                    (r.votes.iter().find(|v| v.0 == *party)).map_or(0, |v| v.1)
                };
                let next = (r.votes.iter().filter(|v| v.0 != r.winner))
                    .map(|v| v.1)
                    .max();
                of(&r.winner) - next.unwrap_or(0) >= CLEAR
            })
            .map(|r| years_after(r.day, FRESH))
            .filter(|end| self.day < *end);
        Some(Mandate {
            houses,
            clear_until,
        })
    }
    /// Influence, and basis points of GDP, that this country pays when the work begins.
    pub fn focus_price(&self, id: &CountryId, f: &NationalFocus) -> (i32, i32) {
        let (influence, cash) = f.price();
        let mandate = self.mandate(id).filter(|_| f.is_great());
        let change = mandate.map_or(0, |m| m.votes_price() - m.ease());
        (influence + change, cash)
    }
    /// Why great work costs more or less than usual today.
    pub fn mandate_lines(&self, id: &CountryId) -> Vec<String> {
        let Some(m) = self.mandate(id) else {
            return vec![];
        };
        let mut out = vec![];
        let short: Vec<_> = (m.houses.iter().filter(|h| h.short() > 0))
            .map(|h| format!("{} in the {}", h.short(), h.name))
            .collect();
        if !short.is_empty() {
            out.push(format!(
                "+{} influence for missing votes: {}",
                m.votes_price(),
                short.join(", ")
            ));
        }
        if let Some(end) = m.clear_until {
            let last = CampaignDay::new(end.units() - 1);
            out.push(format!(
                "−{EASE} influence after a clear election win, until {}",
                crate::date(last)
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::strategy::politics::ElectionResult;
    use crate::{Content, PartyId};

    fn start() -> (Content, World) {
        let content = Content::grand_strategy_world().unwrap();
        let world = World::new(&content, CountryId("GBR".into()), 2000).unwrap();
        (content, world)
    }
    fn great(world: &World, id: &CountryId) -> &'static NationalFocus {
        let plan = world.focus_plan(id).unwrap();
        plan.focuses.iter().find(|f| f.is_great()).unwrap()
    }
    /// A result in which the government leads by so many tenths of a percent.
    fn win(world: &mut World, id: &CountryId, lead: i32) {
        let ours = world.countries[id].ruling_party.clone();
        let office = world.deciding_office(id).unwrap();
        let day = world.day;
        let other = PartyId(format!("{}:rival", id.0));
        world.polity_mut(id).elections.results.push(ElectionResult {
            day,
            office,
            turnout: 60,
            votes: vec![(ours.clone(), 400 + lead), (other, 400)],
            before: vec![],
            after: vec![],
            regions: vec![],
            exit_poll: vec![],
            winner: ours,
            decider: None,
            electors: false,
            trusted: true,
        });
    }

    #[test]
    fn every_elected_assembly_counts_and_no_other() {
        let (_, world) = start();
        let (mut with, mut short) = (0, 0);
        for id in world.countries.keys() {
            let p = world.politics_of(id).unwrap();
            let Some(m) = world.mandate(id) else {
                let silent = |c: &crate::strategy::Chamber| {
                    c.power != ChamberPower::Equal || c.kind == ChamberKind::Consultative
                };
                assert!(!p.regime.competitive() || p.chambers.iter().all(silent));
                let f = great(&world, id);
                assert_eq!(world.focus_price(id, f), f.price());
                continue;
            };
            with += 1;
            short += i32::from(!m.majority());
            assert!((0..=DEAR).contains(&m.votes_price()), "{id:?}: {m:?}");
            assert_eq!(m.majority(), m.votes_price() == 0, "{id:?}: {m:?}");
            for h in &m.houses {
                assert!(h.ours <= h.seats && h.need <= h.seats / 2 + 1, "{h:?}");
            }
        }
        // The rule means something in many countries, and is not the same for all of them.
        assert!(with >= 60, "{with} elected assemblies");
        assert!(short >= 10 && short < with, "{short} of {with} are short");
    }

    #[test]
    fn a_clear_win_helps_for_two_years_and_a_narrow_one_does_not() {
        let (content, mut world) = start();
        let elected: Vec<_> = (world.countries.keys())
            .filter(|id| world.mandate(id).is_some())
            .cloned()
            .collect();
        for id in elected {
            let f = great(&world, &id);
            let before = world.focus_price(&id, f);
            win(&mut world, &id, CLEAR - 1);
            assert_eq!(world.focus_price(&id, f), before, "{id:?}");
            win(&mut world, &id, CLEAR);
            assert_eq!(world.focus_price(&id, f).0, before.0 - EASE, "{id:?}");
            assert!(world.focus_price(&id, f).0 > 0);
            // Small work is nobody's business.
            let plan = world.focus_plan(&id).unwrap();
            let small = plan.focuses.iter().find(|f| !f.is_great()).unwrap();
            assert_eq!(world.focus_price(&id, small), small.price());
            let today = world.day;
            world.day = CampaignDay::new(today.units() + 731);
            assert_eq!(world.focus_price(&id, f), before, "{id:?}");
            world.day = today;
        }
        world.validate(&content).unwrap();
    }

    #[test]
    fn the_price_on_the_order_is_the_price_that_is_paid() {
        let (content, mut world) = start();
        let me = world.player.clone();
        // Half of the government benches walk out.
        let party = world.countries[&me].ruling_party.clone();
        let rest = crate::strategy::others(&me);
        for c in &mut world.polity_mut(&me).chambers {
            let Some(b) = c.benches.iter_mut().find(|b| b.party == party) else {
                continue;
            };
            let gone = b.seats / 2;
            b.seats -= gone;
            c.benches.push(crate::strategy::Bench {
                party: rest.clone(),
                seats: gone,
            });
        }
        let m = world.mandate(&me).unwrap();
        assert!(!m.majority() && m.votes_price() > 0);
        let plan = world.focus_plan(&me).unwrap();
        let f = (plan.focuses.iter())
            .filter(|f| f.is_great() && !f.is_mission())
            .find(|f| {
                f.all
                    .iter()
                    .for_each(|k| world.nation_mut(&me).completed.push((*k).into()));
                world.focus_status(&content, &me, f.id) == FocusStatus::Open
            })
            .expect("great work");
        let order = FocusOrder::Start { focus: f.id.into() };
        let q = world.focus_terms(&content, &me, &order).unwrap();
        assert_eq!(q.influence, f.price().0 + m.votes_price());
        assert!(q.lines.iter().any(|l| l.contains("missing votes")), "{q:?}");
    }
}
