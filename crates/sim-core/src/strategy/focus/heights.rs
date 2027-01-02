//! The commanding heights: who holds oil and gas, metals, and the media.
//!
//! In every country each of the three is in the hands of the state, of owners who stay close to
//! the government, or of owners who need nobody. Shares of the state come from the economy and the
//! press from the law in force; only understandings with owners are remembered here, and a new
//! government does not inherit them. A branch counts where its works sell enough to matter.
//! Nothing here knows a country by name. The figures are game design.
use super::*;

/// Sales of a branch, in percent of output, from which it is a height.
const MATTERS: i64 = 3;
/// Thousandths with which the state decides, and what it keeps when it sells.
const CONTROL: i64 = 510;
const KEPT: i64 = 200;
/// Percent of the worth that former owners get, and that friends pay.
const TAKEN: i64 = 50;
const FRIENDLY: i64 = 50;
const SOURCE: &str = "Commanding heights";

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Height {
    Energy,
    Metals,
    Media,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Holder {
    State,
    /// Private owners with an understanding with the government.
    Loyal,
    Free,
}
impl Height {
    pub const ALL: [Self; 3] = [Self::Energy, Self::Metals, Self::Media];
    pub fn label(self) -> &'static str {
        match self {
            Self::Energy => "Oil and gas",
            Self::Metals => "Metals",
            Self::Media => "Press and television",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Self::Energy => "gas_pump",
            Self::Metals => "cube",
            Self::Media => "broadcast",
        }
    }
    fn kinds(self) -> &'static [&'static str] {
        match self {
            Self::Energy => &["oil_field", "gas_field", "refinery"],
            Self::Metals => &[
                "metal_mine",
                "iron_mine",
                "copper_mine",
                "bauxite_mine",
                "gold_mine",
                "steelworks",
                "aluminium_works",
            ],
            Self::Media => &[],
        }
    }
}
impl Holder {
    pub fn label(self) -> &'static str {
        match self {
            Self::State => "the state",
            Self::Loyal => "loyal owners",
            Self::Free => "free owners",
        }
    }
    /// What works in such hands mean from month to month. For the press the law itself does that.
    pub fn effects(self) -> &'static [(EffectKind, i32)] {
        match self {
            Self::State => &[(EffectKind::InfluenceGain, 2), (EffectKind::Production, -1)],
            Self::Loyal => &[(EffectKind::InfluenceGain, 2), (EffectKind::Income, -4)],
            Self::Free => &[(EffectKind::Income, 4), (EffectKind::InfluenceGain, -2)],
        }
    }
}
/// A height as it stands today.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeightView {
    pub height: Height,
    pub holder: Holder,
    /// Percent in the hands of the state, where shares can be counted.
    pub state: Option<i64>,
}
impl World {
    /// Hundredths held by the state, if the branch sells enough to matter.
    fn height_share(&self, id: &CountryId, height: Height) -> Option<i64> {
        let e = &self.st().economy;
        let gdp = e.lands.get(&id.0)?.flows.gdp.max(1);
        let (mut sales, mut posts, mut state) = (0, 0, 0);
        for kind in height.kinds().iter().filter_map(|k| eco_table().kind(k)) {
            for b in e.places_of(&id.0).filter_map(|p| p.building(kind)) {
                sales += b.sales;
                posts += b.posts();
                state += eco_part(b.posts(), b.state, 1000);
            }
        }
        (posts > 0 && sales * 100 >= gdp * MATTERS).then(|| state * 100 / posts)
    }
    pub fn height(&self, id: &CountryId, height: Height) -> Option<HeightView> {
        let politics = self.st().politics.countries.get(id)?;
        if height == Height::Media {
            let holder = match politics.law(Statute::FreePress.category()) {
                Statute::StatePress => Holder::State,
                Statute::LicensedPress => Holder::Loyal,
                _ => Holder::Free,
            };
            return Some(HeightView {
                height,
                holder,
                state: None,
            });
        }
        let state = self.height_share(id, height)?;
        // Without a word between them, owners are as close to power as favours bring them.
        let said = self.focus_record(id).and_then(|r| r.owners.get(&height));
        let close = politics.law(Statute::QuietFavours.category()) == Statute::QuietFavours;
        let holder = match said {
            _ if state * 10 >= CONTROL - 10 => Holder::State,
            Some(loyal) if *loyal => Holder::Loyal,
            None if close => Holder::Loyal,
            _ => Holder::Free,
        };
        Some(HeightView {
            height,
            holder,
            state: Some(state),
        })
    }
    /// The heights that this country has.
    pub fn heights(&self, id: &CountryId) -> Vec<HeightView> {
        let all = Height::ALL.into_iter();
        all.filter_map(|h| self.height(id, h)).collect()
    }
    /// What the hands that hold a height mean from month to month, as a sentence.
    pub fn height_effects(&self, content: &Content, id: &CountryId, v: &HeightView) -> String {
        if v.height == Height::Media {
            return "Set by the law on the press".into();
        }
        let text = |(kind, amount): &(EffectKind, i32)| {
            let (kind, amount) = (*kind, *amount);
            let effect = Effect {
                kind,
                amount,
                days: None,
                target: None,
            };
            self.effect_text(content, id, &effect)
        };
        let all: Vec<_> = v.holder.effects().iter().map(text).collect();
        all.join(", ")
    }
    /// Shares that change hands when somebody else is to hold a height: for each works the
    /// thousandths that the state gains or gives up, and the sum it pays or gets, in millions.
    fn height_deal(
        &self,
        id: &CountryId,
        height: Height,
        to: Holder,
    ) -> (Vec<(String, usize, i64)>, i64) {
        let e = &self.st().economy;
        let (mut moves, mut sum) = (vec![], 0);
        for kind in height.kinds().iter().filter_map(|k| eco_table().kind(k)) {
            for p in e.places_of(&id.0) {
                let Some(b) = p.building(kind) else { continue };
                let goal = match to {
                    Holder::State => b.state.max(CONTROL),
                    _ => b.state.min(KEPT),
                };
                if goal != b.state {
                    let worth = eco_part(e.worth_of(&p.id, kind), goal - b.state, 1000);
                    moves.push((p.id.clone(), kind, goal - b.state));
                    sum += worth;
                }
            }
        }
        let percent = match to {
            Holder::State => TAKEN,
            Holder::Loyal => FRIENDLY,
            Holder::Free => 100,
        };
        (moves, sum * percent / 100 / ECO_MILLION)
    }
    /// What giving a height to somebody else means, as a sentence.
    pub(super) fn height_text(&self, id: &CountryId, height: Height, to: Holder) -> String {
        let what = height.label();
        let Some(now) = self.height(id, height) else {
            return format!("{what}: too small to fight over, +12 influence instead");
        };
        if height != Height::Media && now.holder == to && self.height_settled(id, height, to) {
            return format!(
                "{what} belong to {} already: +12 influence instead",
                to.label()
            );
        }
        if let Some(why) = self.height_barred(id, to) {
            return format!("{what} pass to {}. Not possible now: {why}", to.label());
        }
        let (_, sum) = self.height_deal(id, height, to);
        let money = match (to, sum) {
            (_, 0) => "No shares are traded".into(),
            (Holder::State, v) => format!("Former owners get half of the worth, {}", money_text(v)),
            (Holder::Loyal, v) => format!("They pay half of the worth, {}", money_text(-v)),
            (Holder::Free, v) => format!("They pay the full worth, {}", money_text(-v)),
        };
        format!(
            "{what} pass from {} to {}. {money}",
            now.holder.label(),
            to.label()
        )
    }
    /// The law on the economy can rule out one kind of owner.
    fn height_barred(&self, id: &CountryId, to: Holder) -> Option<&'static str> {
        let economy = self.st().politics.countries[id].law(Statute::FreeMarket.category());
        match (to, economy) {
            (Holder::State, Statute::FreeMarket) => {
                Some("the law of a free market leaves businesses to their owners")
            }
            (Holder::Loyal | Holder::Free, Statute::CommandEconomy) => {
                Some("a command economy has no private owners")
            }
            _ => None,
        }
    }
    fn height_settled(&self, id: &CountryId, height: Height, to: Holder) -> bool {
        let said = self.focus_record(id).and_then(|r| r.owners.get(&height));
        to == Holder::State || said == Some(&(to == Holder::Loyal))
    }
    /// A height changes hands. False while the Treasury cannot pay the former owners.
    pub(super) fn height_give(&mut self, id: &CountryId, height: Height, to: Holder) -> bool {
        let Some(now) = self.height(id, height) else {
            self.nation_mut(id).gain_influence(1200);
            return true;
        };
        if now.holder == to && self.height_settled(id, height, to) {
            self.nation_mut(id).gain_influence(1200);
            return true;
        }
        if self.height_barred(id, to).is_some() {
            return false;
        }
        let (moves, sum) = self.height_deal(id, height, to);
        if sum > self.countries[id].available_cash().0.max(0) {
            return false;
        }
        let why = format!("{} change hands", height.label());
        if sum > 0 {
            self.strategy_spend(id, Account::Firms, sum, &why, true);
        } else if sum < 0 {
            let got = self.pay(id, Account::Firms, Account::Treasury, -sum, &why);
            self.countries
                .get_mut(id)
                .expect("country")
                .budget
                .revenue
                .0 += got;
        }
        for (place, kind, by) in moves {
            self.st_mut().economy.move_share(&place, kind, by);
        }
        let owners = &mut self.focus_record_mut(id).owners;
        match to {
            Holder::State => owners.remove(&height),
            _ => owners.insert(height, to == Holder::Loyal),
        };
        self.heights_follow(id);
        true
    }
    /// The hands that hold the heights are felt from month to month.
    pub(super) fn heights_follow(&mut self, id: &CountryId) {
        let mut sums: BTreeMap<EffectKind, i32> = BTreeMap::new();
        for holder in [Holder::State, Holder::Loyal, Holder::Free] {
            sums.extend(holder.effects().iter().map(|e| (e.0, 0)));
        }
        for v in self.heights(id) {
            if v.height != Height::Media {
                for (kind, n) in v.holder.effects() {
                    *sums.entry(*kind).or_default() += n;
                }
            }
        }
        for (kind, v) in sums {
            self.nation_mut(id).set_modifier(SOURCE, kind, v);
        }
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
    /// One rule for all: many countries of every rule have heights, in every kind of hands.
    #[test]
    fn many_countries_have_heights_in_different_hands() {
        let (_, world) = start("NOR");
        let mut count: BTreeMap<(Height, Holder), Vec<String>> = BTreeMap::new();
        for id in world.countries.keys() {
            for v in world.heights(id) {
                count
                    .entry((v.height, v.holder))
                    .or_default()
                    .push(id.0.clone());
            }
        }
        for (what, who) in &count {
            println!("{what:?}: {} {}", who.len(), who.join(" "));
        }
        for height in Height::ALL {
            for holder in [Holder::State, Holder::Loyal, Holder::Free] {
                let n = count.get(&(height, holder)).map_or(0, Vec::len);
                assert!(n >= 2, "{height:?} {holder:?}: {n}");
            }
        }
    }
    #[test]
    fn a_height_changes_hands_at_a_price() {
        let (content, mut world) = start("NOR");
        let mut tried = 0;
        let ids: Vec<_> = world.countries.keys().cloned().collect();
        for id in ids {
            for height in [Height::Energy, Height::Metals] {
                let held = world.height(&id, height).map(|v| v.holder);
                if matches!(held, None | Some(Holder::State))
                    || world.height_barred(&id, Holder::State).is_some()
                {
                    continue;
                }
                let now = |w: &World| w.countries[&id].available_cash().0;
                let (_, sum) = world.height_deal(&id, height, Holder::State);
                let year = world.gdp(&content, &id);
                println!(
                    "{} {height:?}: {sum} of {year}, in the purse {}",
                    id.0,
                    now(&world)
                );
                assert!(sum * 100 <= year * 40, "{} {height:?}", id.0);
                world.pay(&id, Account::External, Account::Treasury, sum, "test");
                let before = now(&world);
                assert!(world.height_give(&id, height, Holder::State), "{}", id.0);
                assert_eq!(world.height(&id, height).unwrap().holder, Holder::State);
                assert_eq!(now(&world), before - sum, "{}", id.0);
                if world.height_barred(&id, Holder::Free).is_some() {
                    continue;
                }
                for to in [Holder::Loyal, Holder::Free] {
                    assert!(world.height_give(&id, height, to));
                    assert_eq!(world.height(&id, height).unwrap().holder, to, "{}", id.0);
                }
                assert!(world.height_deal(&id, height, Holder::State).1 > 0);
                let all = now(&world);
                world.pay(&id, Account::Treasury, Account::External, all, "test");
                assert!(!world.height_give(&id, height, Holder::State), "{}", id.0);
                tried += 1;
            }
        }
        assert!(tried >= 20, "{tried}");
    }
}
