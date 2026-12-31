//! Which ambitions a country's situation calls for, and what they are about there.
//!
//! Nothing here asks which country it is. Every threshold and target is an AUTHORED GAME
//! VALUE.
use super::*;

/// Yearly income a head, in international dollars, below which a country counts as poor
/// and above which it counts as rich.
const POOR: i64 = 5_000;
const RICH: i64 = 15_000;
/// Support for self-rule, and wrongs remembered, that make a movement a national question.
const RESTLESS: i32 = 30;
const WRONGED: i32 = 40;
/// Percent of all exports that one group of goods brings, and least share of GDP exported.
const ONE_EXPORT: i64 = 50;
const EXPORTING: i64 = 10;
/// Millions of people below which a country counts as small.
const SMALL: i64 = 5;
/// Powers whose quarrels everybody feels, and customers that count as important.
const GREAT_POWERS: usize = 8;
const CUSTOMERS: usize = 6;
/// Percent of the people above 65, and yearly income a head, of a country that built its
/// industry generations ago.
const LONG_INDUSTRIAL: i64 = 12;
const INDUSTRIAL: i64 = 9_000;
/// Percent above 65 where pensions weigh on everything else.
const OLD: i64 = 13;
/// Most regions one ambition looks after.
const PLACES: usize = 5;

/// A region of a country, with its output a head in percent of the national average.
struct Region<'a> {
    profile: &'a ProvinceProfile,
    wealth: i64,
}

impl World {
    /// The aim as it looks from this country today; none when nothing there calls for it.
    pub fn ambition_subject(
        &self,
        content: &Content,
        id: &CountryId,
        ambition: Ambition,
    ) -> Option<AmbitionSubject> {
        let state = self.strategy.as_ref()?;
        let (c, n) = (self.countries.get(id)?, state.nations.get(id)?);
        let mut out = AmbitionSubject::default();
        let debt = self.debt_share(content, id) / 100;
        let grown = self.grown(id) / 100;
        let income = land_facts(&id.0).map(|f| f.income * self.grown(id) / 10_000);
        let open = self.is_competitive(content, id);
        let more =
            |now: i32, by: i64, least: i64, most: i64| (i64::from(now) + by).clamp(least, most);
        // A dispute cools slowly, and a party to it is a poor host for talks. Below 45 the
        // two sides can sign something at last.
        let cooler = |dispute: Option<FlashpointId>, by: i32| {
            let heat = dispute.and_then(|f| Some(state.statecraft.flashpoint(f)?.heat));
            heat.map_or(vec![], |now| vec![i64::from((now - by).clamp(30, 44))])
        };
        let fits = match ambition {
            Ambition::Prosperity | Ambition::Concert | Ambition::Hegemony => true,
            Ambition::Peace => {
                let risings = (state.rebels.risings.iter()).any(|r| r.country == id.0);
                risings || state.wars_of(id).next().is_some()
            }
            Ambition::Embargo => {
                out.partners = state.trade.against(id).map(|c| c.by.clone()).collect();
                out.partners.sort();
                out.partners.dedup();
                let trade = state.partners(id, Pact::Trade).len() as i64;
                out.marks = vec![(trade + 6).max(8), grown * 115 / 100];
                !out.partners.is_empty()
            }
            Ambition::Reunion => {
                out.partners = other_halves(id)
                    .filter(|o| state.nations.contains_key(o))
                    .collect();
                out.dispute = self.shared_dispute(id, &out.partners);
                out.marks = cooler(out.dispute, 6);
                !out.partners.is_empty()
            }
            Ambition::Union => {
                let (mut strongest, mut wronged) = (0, 0);
                for m in state.independence.within(id) {
                    let support = self.self_rule_support(m);
                    let claims = self.self_rule_claims(m);
                    if claims.is_empty() || support < RESTLESS && m.memory < WRONGED {
                        continue;
                    }
                    strongest = strongest.max(support);
                    wronged = wronged.max(m.memory);
                    for claim in claims {
                        if !out.places.contains(&claim.province) {
                            out.places.push(claim.province);
                        }
                    }
                }
                let governed = self.governed(id);
                let gone = self.provinces_beyond_control(id).len() as i64;
                // Whoever has already lost a region sets out to win one back.
                out.marks = vec![
                    governed + gone.min(1),
                    more(strongest, -15, 20, 50),
                    // Wrongs fade by two points a year where nobody adds to them.
                    more(wronged, -10, 30, 90),
                ];
                !out.places.is_empty()
            }
            Ambition::Poverty => {
                out.marks = vec![more(c.administration, 30, 70, 85), debt.max(80), grown * 2];
                income.is_some_and(|v| v < POOR)
            }
            Ambition::OneExport => {
                let (good, share) = self.main_export(id)?;
                out.good = Some(good);
                out.marks = vec![
                    share - 10,
                    self.other_plants(id, good) * 125 / 100 + 2,
                    debt.max(60),
                ];
                let sold: i64 = self.national_industry(id)?.exported.iter().sum();
                share >= ONE_EXPORT
                    && good != Good::Services
                    && sold * 100 >= EXPORTING * self.gdp(content, id)
            }
            Ambition::Regime | Ambition::Opening => !open,
            Ambition::Dispute => {
                let (dispute, foes) = self.own_dispute(id)?;
                out.dispute = Some(dispute);
                out.partners = foes;
                out.marks = cooler(out.dispute, 20);
                other_halves(id).all(|o| !out.partners.contains(&o))
            }
            Ambition::OldIndustry => {
                let mut old: Vec<_> = (self.regions(id).into_iter())
                    .filter(|r| r.wealth < 96 && r.profile.specialities.iter().any(|g| works(*g)))
                    .collect();
                old.sort_by_key(|r| (-r.profile.people, r.profile.id.clone()));
                out.places = ids(&old);
                out.marks = self.renewal_marks(&out.places, debt);
                old.len() >= 2
                    && self.above_65(id) >= LONG_INDUSTRIAL
                    && income.is_some_and(|v| v >= INDUSTRIAL)
            }
            Ambition::Bridge => {
                out.partners = self.two_capitals(content, id)?;
                let coolest = (out.partners.iter())
                    .map(|p| state.opinion(id, p))
                    .min()
                    .unwrap_or(0);
                out.marks = vec![more(coolest, 20, 45, 75), more(n.prestige, 6, 20, 75)];
                out.partners.len() == 2
            }
            Ambition::Survival => {
                out.partners = self.large_friends(content, id);
                let coolest = (out.partners.iter())
                    .map(|p| state.opinion(id, p))
                    .min()
                    .unwrap_or(0);
                let deals = state.partners(id, Pact::Trade).len() as i64;
                out.marks = vec![more(coolest, 25, 40, 75), (deals + 4).max(6), debt.max(50)];
                self.people(id) < SMALL * 1_000_000 && out.partners.len() == 2
            }
            Ambition::Membership => {
                // The closest union first: it changes a country most.
                let org = (state.statecraft.orgs.list.iter())
                    .filter(|o| o.candidate(&id.0).is_some())
                    .max_by_key(|o| (o.depth(), std::cmp::Reverse(o.id)))?;
                out.org = Some(org.key.clone());
                out.marks = vec![more(c.administration, 20, 70, 90), debt.max(60)];
                true
            }
            Ambition::CatchUp => {
                out.marks = vec![
                    more(c.administration, 25, 80, 92),
                    more(self.average_infrastructure(id), 10, 45, 85),
                    debt.max(60),
                    grown * 160 / 100,
                ];
                income.is_some_and(|v| (POOR..RICH).contains(&v))
            }
            Ambition::Debt => {
                out.marks = vec![debt * 6 / 10];
                debt >= 90
            }
            Ambition::Supply => {
                out.marks = vec![
                    more(c.energy_capacity, 50, 110, 130),
                    more(c.food_capacity, 45, 100, 115),
                    debt.max(70),
                ];
                c.energy_capacity.min(c.food_capacity) < 70
            }
            Ambition::Regions => {
                let regions = self.regions(id);
                let people =
                    |r: &[Region]| r.iter().map(|r| i64::from(r.profile.people)).sum::<i64>();
                let all = people(&regions);
                let mut behind: Vec<_> = regions.into_iter().filter(|r| r.wealth < 75).collect();
                let enough = people(&behind) * 100 >= all * 12;
                behind.sort_by_key(|r| (r.wealth, r.profile.id.clone()));
                out.places = ids(&behind);
                out.marks = self.renewal_marks(&out.places, debt);
                enough && !behind.is_empty()
            }
            Ambition::Ageing => {
                let year = self.pension_year(&id.0);
                out.marks = vec![
                    i64::from(year.gap / 2).max(10),
                    year.payers * 110 / year.pensioners.max(1),
                    debt.max(60),
                ];
                self.above_65(id) >= OLD
            }
        };
        fits.then_some(out)
    }
    fn people(&self, id: &CountryId) -> i64 {
        self.population_of(&id.0).ages.iter().sum()
    }
    /// Percent of the people above 65.
    fn above_65(&self, id: &CountryId) -> i64 {
        let old: i64 = self.population_of(&id.0).ages[13..].iter().sum();
        old * 100 / self.people(id).max(1)
    }
    /// Regions a government holds, less those that a movement runs.
    pub(super) fn governed(&self, id: &CountryId) -> i64 {
        let gone = self.provinces_beyond_control(id);
        (province_profiles().iter())
            .filter(|p| &p.country == id && !gone.contains(&p.id))
            .filter(|p| self.st().province_holder(&p.id) == Some(&id.0))
            .count() as i64
    }
    /// Regions of a country with more than three of them, by their weight in 2000.
    fn regions(&self, id: &CountryId) -> Vec<Region<'static>> {
        let own: Vec<_> = (province_profiles().iter())
            .filter(|p| &p.country == id && self.st().province_holder(&p.id) == Some(&id.0))
            .collect();
        if own.len() <= 3 {
            return vec![];
        }
        let sum = |of: fn(&ProvinceProfile) -> i32| -> i64 {
            own.iter().map(|p| i64::from(of(p))).sum::<i64>().max(1)
        };
        let (people, economy) = (sum(|p| p.people), sum(|p| p.economy));
        (own.iter())
            .map(|p| Region {
                profile: p,
                wealth: i64::from(p.economy) * people * 100
                    / (economy * i64::from(p.people.max(1))),
            })
            .collect()
    }
    /// Industry in a group of regions, their weakest network and the debt worth accepting.
    fn renewal_marks(&self, places: &[String], debt: i64) -> Vec<i64> {
        let industry = self.industry_in(places);
        vec![
            industry + (industry / 2).max(places.len() as i64 * 2),
            (self.weakest_network(places) + 15).clamp(35, 85),
            debt.max(60),
        ]
    }
    pub(super) fn industry_in(&self, places: &[String]) -> i64 {
        (places.iter())
            .filter_map(|p| self.st().province(p))
            .map(|p| i64::from(p.industry()))
            .sum()
    }
    pub(super) fn weakest_network(&self, places: &[String]) -> i64 {
        (places.iter())
            .filter_map(|p| self.st().province(p))
            .map(|p| i64::from(p.infrastructure))
            .min()
            .unwrap_or(0)
    }
    pub(super) fn average_infrastructure(&self, id: &CountryId) -> i32 {
        let own = || {
            (province_profiles().iter())
                .filter(|p| self.st().province_holder(&p.id) == Some(&id.0))
                .filter_map(|p| Some((self.st().province(&p.id)?.infrastructure, p.people.max(1))))
        };
        let people: i64 = own().map(|(_, n)| i64::from(n)).sum();
        let sum: i64 = own().map(|(v, n)| i64::from(v) * i64::from(n)).sum();
        (sum / people.max(1)) as i32
    }
    /// The goods that bring most money from abroad, and their percent of all exports.
    pub(super) fn main_export(&self, id: &CountryId) -> Option<(Good, i64)> {
        let sold = &self.national_industry(id)?.exported;
        let all: i64 = sold.iter().sum();
        let good = (Good::ALL.iter().copied())
            .max_by_key(|g| (sold[g.index()], std::cmp::Reverse(g.index())))?;
        (all > 0).then(|| (good, sold[good.index()] * 100 / all))
    }
    /// Plants that make anything but one group of goods.
    pub(super) fn other_plants(&self, id: &CountryId, good: Good) -> i64 {
        self.national_industry(id).map_or(0, |n| {
            (Good::ALL.iter())
                .filter(|g| **g != good && **g != Good::Services)
                .map(|g| i64::from(n.levels[g.index()]))
                .sum()
        })
    }
    /// A dispute in which a country is a party itself, with the parties it faces.
    fn own_dispute(&self, id: &CountryId) -> Option<(FlashpointId, Vec<CountryId>)> {
        let disputes = &self.strategy.as_ref()?.statecraft.flashpoints;
        (disputes.iter())
            .filter(|f| !f.is_settled())
            .filter_map(|f| {
                let d = f.id.info();
                let (side, weight) = party(d, id)?;
                let foes: Vec<_> = (self.countries.keys())
                    .filter(|o| party(d, o).is_some_and(|(s, w)| s != side && w >= 3))
                    .filter(|o| d.covers(&id.0) || d.covers(&o.0) || self.neighbours(id, o))
                    .cloned()
                    .collect();
                (weight >= 3 && !foes.is_empty()).then_some((f.heat, f.id, foes))
            })
            .max_by_key(|(heat, id, _)| (*heat, std::cmp::Reverse(*id)))
            .map(|(_, id, foes)| (id, foes))
    }
    fn neighbours(&self, a: &CountryId, b: &CountryId) -> bool {
        super::super::theatre::by_land(a, &b.0)
    }
    /// The dispute between a country and others, if there is one.
    fn shared_dispute(&self, id: &CountryId, others: &[CountryId]) -> Option<FlashpointId> {
        (FlashpointId::ALL.iter().copied()).find(|f| {
            let d = f.info();
            party(d, id).is_some_and(|(side, _)| {
                (others.iter()).any(|o| party(d, o).is_some_and(|(s, _)| s != side))
            })
        })
    }
    /// Two great powers that matter to a country and do not see things the same way: one
    /// is a friend, the other a friend too or an important customer.
    fn two_capitals(&self, content: &Content, id: &CountryId) -> Option<Vec<CountryId>> {
        let state = self.strategy.as_ref()?;
        let mut customers: Vec<_> = (self.countries.keys())
            .filter(|o| *o != id)
            .map(|o| (std::cmp::Reverse(self.trade_value(content, id, o)), o))
            .collect();
        customers.sort();
        customers.truncate(CUSTOMERS);
        let ranking = self.power_ranking(content);
        // Nobody stands above the first power, so it stands between no others.
        if ranking.first().is_some_and(|s| &s.country == id) {
            return None;
        }
        let matters: Vec<_> = (ranking.into_iter())
            .map(|s| s.country)
            .take(GREAT_POWERS)
            .filter(|p| p != id)
            .filter(|p| {
                let view = state.opinion(id, p);
                view >= 14 || view >= -20 && customers.iter().any(|(_, o)| *o == p)
            })
            .collect();
        let union = |a: &CountryId, b: &CountryId| {
            (state.statecraft.orgs.list.iter()).any(|o| {
                o.in_force()
                    && (o.has(OrgArticle::CustomsUnion) || o.has(OrgArticle::SingleMarket))
                    && o.active(&a.0)
                    && o.active(&b.0)
            })
        };
        let mut best: Option<(i32, Vec<CountryId>)> = None;
        for (i, a) in matters.iter().enumerate() {
            for b in &matters[i + 1..] {
                let apart = state.opinion(a, b);
                let views = [state.opinion(id, a), state.opinion(id, b)];
                if apart > 25 || union(a, b) || views[0].max(views[1]) < 25 {
                    continue;
                }
                // The further apart the two are, the more a bridge is worth, above all to
                // the country next door.
                let next_door = [a, b].iter().any(|o| self.neighbours(id, o));
                let worth = views[0] + views[1] + views[0].min(views[1]) - apart
                    + if next_door { 30 } else { 0 };
                if best.as_ref().is_none_or(|(w, _)| worth > *w) {
                    best = Some((worth, vec![a.clone(), b.clone()]));
                }
            }
        }
        best.map(|(_, pair)| pair)
    }
    /// The two much larger countries that like a small one best.
    fn large_friends(&self, content: &Content, id: &CountryId) -> Vec<CountryId> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        let own = self.gdp(content, id);
        let mut all: Vec<_> = (self.countries.keys())
            .filter(|o| *o != id && self.gdp(content, o) >= own * 10)
            .collect();
        all.sort_by_key(|o| {
            let worth = (state.opinion(id, o), self.gdp(content, o));
            (std::cmp::Reverse(worth), (*o).clone())
        });
        all.into_iter().take(2).cloned().collect()
    }
}
fn ids(regions: &[Region]) -> Vec<String> {
    (regions.iter().take(PLACES))
        .map(|r| r.profile.id.clone())
        .collect()
}
/// Goods of mines, mills, yards and assembly lines.
fn works(good: Good) -> bool {
    use Good::*;
    matches!(good, Coal | Steel | Machinery | Vehicles | Consumer)
}
/// Side and weight of a country in a dispute it is part of, by a stake or by its land.
fn party(d: &FlashpointDefinition, id: &CountryId) -> Option<(usize, i32)> {
    let stake = d.stake(id).and_then(|s| Some((s.side?, s.weight)));
    let place = (d.places.iter())
        .find(|(p, _)| *p == id.0)
        .and_then(|(_, side)| Some(((*side)?, 3)));
    place.or(stake)
}
