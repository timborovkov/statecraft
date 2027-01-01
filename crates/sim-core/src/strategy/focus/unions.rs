//! Two unions: how close a country is to the customs union it belongs to, and how united it is at
//! home. The two pull on each other.
//!
//! The rule works in every country that sits in a close customs union and has a people at home that
//! asks for self-rule. Going far towards the union or far away from it strains the country, since
//! some of its peoples want the one and some the other. And a country that quarrels at home
//! drifts back to the middle abroad. Nothing here knows a country, a union or a people by name.
//! The figures are game design.
use super::*;

const MIDDLE: i32 = 50;
/// Unity that a country in the middle settles at.
const SETTLED: i32 = 72;
const LOOSE: i32 = 35;
const CLOSE: i32 = 65;
const SOURCE: &str = "Two unions";

/// Both scales run from 0 to 100.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TwoUnions {
    /// Closeness to the customs union.
    pub abroad: i32,
    /// Unity at home.
    pub home: i32,
}
impl TwoUnions {
    /// Where unity at home is heading at this closeness.
    pub fn heading(&self) -> i32 {
        SETTLED - (self.abroad - MIDDLE).abs()
    }
    fn effects(&self) -> [(EffectKind, i32); 4] {
        let (close, far) = (self.abroad >= CLOSE, self.abroad <= LOOSE);
        let (one, torn) = (self.home >= CLOSE, self.home < LOOSE);
        let pick = |a: bool, x: i32, b: bool, y: i32| if a { x } else { i32::from(b) * y };
        [
            (EffectKind::Income, pick(close, 4, far, -4)),
            (EffectKind::EnvoyEffect, pick(close, -3, far, 5)),
            (EffectKind::InfluenceGain, pick(one, 2, torn, -2)),
            (EffectKind::PublicMood, pick(one, 0, torn, -1)),
        ]
    }
}
impl World {
    fn asks_at_home(&self, id: &CountryId) -> usize {
        self.ind().within(id).count()
    }
    fn in_customs_union(&self, id: &CountryId) -> bool {
        (self.st().statecraft.orgs.of(&id.0))
            .any(|o| o.field == OrgField::Economic && o.close() && o.active(&id.0))
    }
    pub fn two_unions(&self, id: &CountryId) -> Option<TwoUnions> {
        self.focus_record(id)?.unions
    }
    fn unions_set(&mut self, id: &CountryId, now: Option<TwoUnions>) {
        self.focus_record_mut(id).unions = now;
        let effects = now.map_or([(EffectKind::Income, 0); 4], |u| u.effects());
        let n = self.nation_mut(id);
        for kind in [
            EffectKind::Income,
            EffectKind::EnvoyEffect,
            EffectKind::InfluenceGain,
            EffectKind::PublicMood,
        ] {
            let amount = effects.iter().filter(|e| e.0 == kind).map(|e| e.1).sum();
            n.set_modifier(SOURCE, kind, amount);
        }
    }
    pub(super) fn unions_month(&mut self, id: &CountryId) {
        let asks = self.asks_at_home(id);
        let inside = self.in_customs_union(id);
        let now = match self.two_unions(id) {
            // Without a people that asks for self-rule there is one union less.
            _ if asks == 0 => None,
            None if inside => Some(TwoUnions {
                abroad: MIDDLE,
                home: (SETTLED - 4 * asks as i32).max(45),
            }),
            None => None,
            Some(mut u) => {
                // Whoever has left is far away, whatever was said before.
                if !inside {
                    u.abroad = u.abroad.min(LOOSE - 5);
                }
                u.home += (u.heading() - u.home).signum();
                if u.home < LOOSE && inside {
                    u.abroad += (MIDDLE - u.abroad).signum();
                }
                Some(u)
            }
        };
        if now != self.two_unions(id) {
            self.unions_set(id, now);
        }
    }
    /// True if the country has both unions, so that a focus can move them.
    pub(super) fn unions_move(&mut self, id: &CountryId, abroad: i32, home: i32) -> bool {
        let Some(mut u) = self.two_unions(id) else {
            return false;
        };
        u.abroad = (u.abroad + abroad).clamp(0, 100);
        u.home = (u.home + home).clamp(0, 100);
        self.unions_set(id, Some(u));
        true
    }
    /// What the two scales mean from month to month.
    pub fn unions_text(&self, content: &Content, id: &CountryId, u: &TwoUnions) -> String {
        let all: Vec<_> = (u.effects().into_iter())
            .filter(|(_, amount)| *amount != 0)
            .map(|(kind, amount)| {
                let effect = Effect {
                    kind,
                    amount,
                    days: None,
                    target: None,
                };
                self.effect_text(content, id, &effect)
            })
            .collect();
        if all.is_empty() {
            "The country lives with both as usual".into()
        } else {
            all.join(", ")
        }
    }
    pub(super) fn unions_sound(u: &TwoUnions) -> bool {
        (0..=100).contains(&u.abroad) && (0..=100).contains(&u.home)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Content;

    #[test]
    fn two_unions_pull_on_each_other_in_every_country_that_has_both() {
        let content = Content::grand_strategy_world().unwrap();
        let mut world = World::new(&content, CountryId("URY".into()), 2000).unwrap();
        let ids: Vec<_> = world.countries.keys().cloned().collect();
        for id in &ids {
            // The page shows both scales from the first day.
            let both = world.asks_at_home(id) > 0 && world.in_customs_union(id);
            assert_eq!(world.two_unions(id).is_some(), both, "{}", id.0);
        }
        let with: Vec<_> = (ids.iter())
            .filter(|id| world.two_unions(id).is_some())
            .cloned()
            .collect();
        println!("{} countries: {with:?}", with.len());
        assert!(with.len() >= 3);
        for id in &with {
            // Close to the union: unity falls, and then the country drifts back.
            assert!(world.unions_move(id, 45, 0));
            let first = world.two_unions(id).unwrap();
            for _ in 0..60 {
                world.unions_month(id);
            }
            let later = world.two_unions(id).unwrap();
            assert!(
                later.home < first.home && later.abroad < first.abroad,
                "{}: {later:?}",
                id.0
            );
        }
        let without = ids.iter().find(|id| !with.contains(id)).unwrap();
        assert!(!world.unions_move(without, 10, 10));
        world.validate(&content).unwrap();
    }
}
