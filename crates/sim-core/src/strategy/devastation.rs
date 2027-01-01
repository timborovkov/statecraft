//! Lasting damage to provinces. Every system that destroys adds to one level per province;
//! the level lowers output, tax and births, and heals over years or faster with money.
//! The rules are the same for every country.
use super::shocks::{poverty_of, relief_care};
use super::*;

/// What laid a province waste.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ruin {
    Disaster,
    Battle,
    Occupation,
    Rebellion,
    Nuclear,
}
impl Ruin {
    pub const ALL: &'static [Self] = &[
        Self::Disaster,
        Self::Battle,
        Self::Occupation,
        Self::Rebellion,
        Self::Nuclear,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Disaster => "Disasters",
            Self::Battle => "Battles",
            Self::Occupation => "Occupation",
            Self::Rebellion => "Armed rebellion",
            Self::Nuclear => "Nuclear strikes",
        }
    }
}
/// One province. The parts add up to its level in thousandths.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Devastation {
    pub parts: BTreeMap<Ruin, i32>,
    /// The government that pays to rebuild faster.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payer: Option<CountryId>,
}
impl Devastation {
    /// Thousandths: 1000 is a wasteland.
    pub fn level(&self) -> i32 {
        self.parts.values().sum()
    }
    /// Repairs take from every cause in proportion.
    fn heal(&mut self, by: i32) {
        let all = self.level();
        let mut left = by.min(all);
        let goal = all - left;
        for v in self.parts.values_mut() {
            let share = (*v * by.min(all) / all.max(1)).min(left);
            *v -= share;
            left -= share;
        }
        while self.level() > goal {
            let most = self.parts.values_mut().max_by_key(|v| **v);
            *most.expect("a cause") -= 1;
        }
        self.parts.retain(|_, v| *v > 0);
    }
}
/// AUTHORED. Months of war add this much, up to a limit of their own, in thousandths.
const BATTLE: (i32, i32) = (30, 700);
const OCCUPATION: (i32, i32) = (8, 300);
/// The most a month of rebellion adds, and the limit for each percent the rebels hold.
const REBELLION: (i32, i32) = (15, 4);
/// Thousandths of output lost at full devastation, and of births.
const IDLE: i32 = 400;
const FEWER_BIRTHS: i32 = 300;
/// What paid rebuilding adds to a month's repairs, and its price: thousandths of a year's
/// output of the province for each month.
const REBUILD: i32 = 10;
const REBUILD_PRICE: i64 = 6;
/// Damage below this is ordinary repair work that needs no programme.
pub const REBUILD_FROM: i32 = 20;
/// From here on the news speaks of a devastated province.
pub const DEVASTATED: i32 = 250;

impl World {
    pub fn devastation(&self, province: &str) -> i32 {
        (self.strategy.as_ref())
            .and_then(|s| s.devastation.get(province))
            .map_or(0, Devastation::level)
    }
    /// Thousandths of its output that a province loses to lasting damage.
    pub fn devastation_idle(&self, province: &str) -> i32 {
        self.devastation(province) * IDLE / 1000
    }
    /// Thousandths of the children that are not born because of it.
    pub fn devastation_births(&self, province: &str) -> i32 {
        self.devastation(province) * FEWER_BIRTHS / 1000
    }
    /// Points of living that everybody there has lost.
    pub(super) fn devastation_hardship(&self, province: &str) -> i32 {
        self.devastation(province) / 60
    }
    pub(super) fn devastate(&mut self, content: &Content, province: &str, by: i32, why: Ruin) {
        let Some(holder) = self.st().province_holder(province).map(str::to_owned) else {
            return;
        };
        let before = self.devastation(province);
        let add = by.min(1000 - before);
        if add <= 0 {
            return;
        }
        let book = &mut self.st_mut().devastation;
        let d = book.entry(province.into()).or_default();
        *d.parts.entry(why).or_default() += add;
        if before < DEVASTATED && before + add >= DEVASTATED {
            let place = self.province_name(content, province);
            self.devastation_news(holder, format!("{place} lies devastated."));
        }
    }
    fn devastation_news(&mut self, holder: String, text: String) {
        let id = CountryId(holder);
        if self.st().nations.contains_key(&id) {
            self.event(&id, false, text);
        }
    }
    /// What keeps destroying a province: the cause, a month's damage and its limit.
    pub fn devastation_causes(&self, province: &str) -> Vec<(Ruin, i32, i32)> {
        let state = self.st();
        let mut out = vec![];
        if self.city_front(province) {
            out.push((Ruin::Battle, BATTLE.0, BATTLE.1));
        }
        if state.theatre.ground.contains_key(province) {
            out.push((Ruin::Occupation, OCCUPATION.0, OCCUPATION.1));
        }
        if let Some(r) = state.rebels.rising_in(province).filter(|r| r.armed()) {
            let held = r.held.get(province).copied().unwrap_or(0);
            out.push((Ruin::Rebellion, REBELLION.0, (held * REBELLION.1).max(50)));
        }
        out
    }
    /// Repairs in a month without a programme: richer countries, good roads and help after
    /// a disaster speed them up, and being left alone slows them down.
    pub fn devastation_repair(&self, province: &str) -> i32 {
        let state = self.st();
        let holder = state.province_holder(province).unwrap_or(province);
        let rich = (1000 - poverty_of(holder)) as i32;
        let roads = state.province(province).map_or(0, |p| p.infrastructure);
        let care = relief_care(state, province);
        (2 + rich * 2 / 1000 + i32::from(roads >= 50) + care.div_euclid(25)).max(1)
    }
    /// Output of a province as basis points of its holder's.
    fn devastation_worth(&self, content: &Content, province: &str, holder: &CountryId) -> i64 {
        if province_profile(province).is_some() {
            return self.province_worth(content, province, holder).into();
        }
        if province == holder.0 {
            return 10_000;
        }
        let output = land_facts(province).map_or(0, |l| l.people * l.income / 1_000_000);
        (output * 10_000 / self.gdp(content, holder)).min(10_000)
    }
    /// What the programme costs its government each month.
    pub fn rebuild_price(&self, content: &Content, province: &str, payer: &CountryId) -> i64 {
        let worth = self.devastation_worth(content, province, payer);
        (self.gdp(content, payer) * worth / 10_000 * REBUILD_PRICE / 1000).max(1)
    }
    /// Months until nothing is left if nothing new happens.
    pub fn devastation_months(&self, province: &str, paid: bool) -> i32 {
        let pace = self.devastation_repair(province) + if paid { REBUILD } else { 0 };
        (self.devastation(province) + pace - 1) / pace
    }
    pub(super) fn devastation_monthly(&mut self, content: &Content) {
        let places: Vec<String> = self.st().provinces.provinces.keys().cloned().collect();
        for id in places {
            let causes = self.devastation_causes(&id);
            for (why, step, limit) in &causes {
                // The limit is for the whole level: war cannot ruin what lies in ruins.
                let room = limit - self.devastation(&id);
                self.devastate(content, &id, (*step).min(room), *why);
            }
            // Nobody rebuilds under fire.
            if causes.is_empty() && self.st().devastation.contains_key(&id) {
                self.rebuild_month(content, &id);
            }
        }
        self.devastation_accounts(content);
    }
    fn rebuild_month(&mut self, content: &Content, province: &str) {
        let holder = self.st().province_holder(province).map(str::to_owned);
        let mut pace = self.devastation_repair(province);
        let payer = self.st().devastation[province].payer.clone();
        if let Some(payer) = &payer {
            if holder.as_ref() != Some(&payer.0) {
                // Whoever loses a province stops paying for it.
                let book = &mut self.st_mut().devastation;
                book.get_mut(province).expect("record").payer = None;
            } else {
                let price = self.rebuild_price(content, province, payer);
                if self.countries[payer].available_cash().0 >= price {
                    self.strategy_spend(payer, Account::Firms, price, "Rebuilding", true);
                    pace += REBUILD;
                }
            }
        }
        let book = &mut self.st_mut().devastation;
        let d = book.get_mut(province).expect("record");
        d.heal(pace);
        if d.level() == 0 {
            book.remove(province);
            if let (Some(_), Some(holder)) = (payer, holder) {
                let place = self.province_name(content, province);
                self.devastation_news(holder, format!("{place} is rebuilt."));
            }
        }
    }
    /// Lost taxes: three tenths of the output that does not come back. Fresh damage of
    /// disasters and occupied land have accounts of their own and are not counted twice.
    fn devastation_accounts(&mut self, content: &Content) {
        let mut lost: BTreeMap<CountryId, i64> = BTreeMap::new();
        let state = self.st();
        for province in state.devastation.keys() {
            let Some(holder) = state.province_holder(province) else {
                continue;
            };
            let id = CountryId(holder.into());
            if !state.nations.contains_key(&id) || state.theatre.ground.contains_key(province) {
                continue;
            }
            let idle = self.devastation_idle(province) - state.shocks.wound(province).wreck;
            let worth = self.devastation_worth(content, province, &id);
            *lost.entry(id).or_default() += worth * i64::from(idle.max(0));
        }
        let powers: Vec<CountryId> = state.nations.keys().cloned().collect();
        for id in powers {
            let v = lost.get(&id).copied().unwrap_or(0) * 3 / 10_000;
            let v = -(v.min(2000) as i32);
            self.nation_mut(&id)
                .set_modifier("Devastated provinces", EffectKind::Income, v);
        }
    }
    pub(super) fn rebuild_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        province: &str,
        on: bool,
    ) -> Result<Quote, String> {
        let mut q = Quote::default();
        let running = self
            .st()
            .devastation
            .get(province)
            // Whoever lost the province no longer pays, though the record stays until the
            // end of the month.
            .is_some_and(|d| d.payer.as_ref() == Some(actor));
        if running == on {
            return Err(if on {
                "Rebuilding is already under way.".into()
            } else {
                "No rebuilding is under way.".into()
            });
        }
        if !on {
            q.lines.push("Repairs go on slowly without it".into());
            return Ok(q);
        }
        if self.devastation(province) < REBUILD_FROM {
            return Err("There is too little damage for a programme.".into());
        }
        if !self.devastation_causes(province).is_empty() {
            return Err("Nobody can rebuild while the fighting or occupation lasts.".into());
        }
        let price = self.rebuild_price(content, province, actor);
        if self.countries[actor].available_cash().0 < price {
            return Err("The Treasury cannot pay for the first month.".into());
        }
        q.lines.push(format!(
            "{} a month while it lasts; nothing is paid now",
            money_text(price)
        ));
        q.lines.push(format!(
            "Rebuilt in {} instead of {}",
            months_text(self.devastation_months(province, true)),
            months_text(self.devastation_months(province, false))
        ));
        Ok(q)
    }
    pub(super) fn rebuild_apply(&mut self, content: &Content, id: &CountryId, at: &str, on: bool) {
        if let Some(d) = self.st_mut().devastation.get_mut(at) {
            d.payer = on.then(|| id.clone());
            let place = self.province_name(content, at);
            let what = if on { "begins" } else { "stops" };
            self.event(id, false, format!("Rebuilding {what} in {place}."));
        }
    }
    /// The worst place first, two at a time, and only with money to spare.
    pub(super) fn rebuild_ai(&mut self, content: &Content, id: &CountryId) {
        let state = self.st();
        let own: Vec<(&String, &Devastation)> = (state.devastation.iter())
            .filter(|(p, _)| state.province_holder(p) == Some(id.0.as_str()))
            .collect();
        let running = own.iter().filter(|(_, d)| d.payer.is_some());
        let (busy, first) = (running.clone().count(), running.clone().next());
        let broke = self.countries[id].arrears.0 > 0;
        let order = if broke {
            first.map(|(p, _)| ((*p).clone(), false))
        } else {
            let able = |p: &str| self.rebuild_terms(content, id, p, true).is_ok();
            (own.iter())
                .filter(|(p, d)| d.level() >= 60 && able(p))
                .max_by_key(|(p, d)| (d.level(), *p))
                .filter(|_| busy < 2 && self.cash_reserve(content, id, 200) > 0)
                .map(|(p, _)| ((*p).clone(), true))
        };
        if let Some((province, on)) = order {
            let order = ProvinceOrder::Rebuild { province, on };
            self.ai_order(content, id, StrategyAction::Province(order));
        }
    }
    pub(super) fn devastation_validate(&self) -> Result<(), String> {
        let state = self.st();
        let map = &state.provinces.provinces;
        let sound = |(id, d): (&String, &Devastation)| {
            (map.is_empty() || map.contains_key(id))
                && (1..=1000).contains(&d.level())
                && d.parts.values().all(|v| *v > 0)
                && (d.payer.iter()).all(|p| state.nations.contains_key(p))
        };
        if state.devastation.iter().all(sound) {
            Ok(())
        } else {
            Err("Invalid devastation".into())
        }
    }
}
/// "7 months", "2 years", "3½ years".
pub fn months_text(months: i32) -> String {
    match months {
        1 => "1 month".into(),
        ..=18 => format!("{months} months"),
        _ => match (months + 3) / 6 {
            n if n % 2 == 0 => format!("{} years", n / 2),
            n => format!("{}½ years", n / 2),
        },
    }
}
#[cfg(test)]
mod tests;
