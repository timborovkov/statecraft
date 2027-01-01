//! What a country is, as far as the choice of its parts asks. The countries of the table bring
//! judgements of their own about the year 2000. For every other government, and for one that
//! only came into being during a campaign, the same things are read from its provinces, its
//! people and its money.
use super::*;
use crate::strategy::roster::{
    WorldSituation, home_region, planned_before, world_area, world_plans, world_situation,
};

/// Output a head in dollars up to which a country counts as poor, lower middle and upper
/// middle: the limits of the World Bank for the year 2000.
const INCOME: [i64; 3] = [755, 2995, 9265];

pub(super) struct Ground {
    /// The situation of the first day; nothing where it has to be read from the campaign.
    pub situation: Option<WorldSituation>,
    /// Its situation if nobody fought and no oil flowed.
    pub otherwise: WorldSituation,
    pub area: &'static str,
    pub region: &'static str,
    /// Countries across a land border.
    pub near: Vec<String>,
    pub capital: String,
    /// Tenths of a degree, longitude first.
    pub capital_at: [i64; 2],
    /// 0 poor to 3 rich.
    pub wealth: usize,
    /// 0 calm to 3 at war with itself.
    pub tension: i32,
    /// Elections have long been a habit here.
    pub settled: bool,
}
impl World {
    pub(super) fn focus_ground(&self, content: &Content, id: &CountryId) -> Option<Ground> {
        match world_plans().iter().find(|p| p.code == id.0) {
            Some(p) => Some(Ground {
                situation: Some(p.situation),
                otherwise: p.otherwise,
                area: p.area,
                region: p.region,
                near: p.near.iter().map(|c| (*c).to_string()).collect(),
                capital: p.capital.to_string(),
                capital_at: p.capital_at,
                wealth: p.wealth,
                tension: p.tension,
                settled: p.settled,
            }),
            None => self.focus_ground_live(content, id),
        }
    }
    /// Read from the campaign alone.
    pub(super) fn focus_ground_live(&self, content: &Content, id: &CountryId) -> Option<Ground> {
        let s = self.st();
        let mut homes: Vec<&'static ProvinceProfile> = (s.provinces_of(&id.0))
            .filter_map(|(p, _)| province_profile(p))
            .collect();
        homes.sort_by(|a, b| a.id.cmp(&b.id));
        let seat = (seat_province(id).and_then(province_profile))
            .filter(|p| homes.iter().any(|h| h.id == p.id))
            .or_else(|| homes.iter().copied().max_by_key(|p| p.economy))?;
        let mut near: BTreeSet<String> = BTreeSet::new();
        for q in homes.iter().flat_map(|p| province_neighbours(&p.id)) {
            // A neighbour lives across a border of today, not of 2000.
            if let Some(holder) = s.province_holder(q).filter(|h| *h != id.0) {
                near.insert(holder.to_string());
            }
        }
        let at = seat.at.map(i64::from);
        // Whoever has no entry of its own lies where the nearest country with one lies.
        let place = |code: &str| Some(home_region(code)).filter(|r| !r.is_empty());
        let region = place(&id.0).or_else(|| {
            let far = |p: &[i64; 2]| {
                let round = (p[0] - at[0]).abs();
                let east = round.min(3600 - round);
                let north = p[1] - at[1];
                east * east + north * north
            };
            let closest = world_plans()
                .iter()
                .min_by_key(|p| (far(&p.capital_at), p.code));
            closest.map(|p| p.region)
        })?;
        let people: i64 = s.peopled(&id.0).map(|(_, p)| p.count()).sum();
        // Output stands in millions.
        let head = self.gdp(content, id) * 1_000_000 / people.max(1);
        let wealth = INCOME.iter().filter(|most| head > **most).count();
        let polity = self.politics_of(id)?;
        let fights = s
            .rebels
            .against(&id.0)
            .any(|r| r.stage >= RebelStage::CivilWar);
        let tension = match polity.unrest {
            _ if fights => 3,
            60.. => 2,
            40.. => 1,
            _ => 0,
        };
        let coast = homes.iter().any(|p| province_has_coast(&p.id));
        let planned = planned_before(&seat.country.0);
        Some(Ground {
            situation: fights.then_some(WorldSituation::Broken),
            otherwise: world_situation(planned, wealth, near.is_empty(), people, coast),
            area: world_area(region, at, planned),
            region,
            near: near.into_iter().collect(),
            capital: content
                .country(id)
                .map_or(seat.name.clone(), |c| c.capital.clone()),
            capital_at: at,
            wealth,
            tension,
            settled: !planned && wealth >= 2 && tension == 0 && polity.regime.competitive(),
        })
    }
}
