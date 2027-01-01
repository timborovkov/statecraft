//! Copy on write for the large parts of a campaign. Every command and every day keeps a
//! copy to fall back on; with this wrapper only what really changes is copied.
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::ops::{Deref, DerefMut};
use std::sync::Arc;

/// Reads and saves exactly like the value inside.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shared<T>(Arc<T>);

impl<T> Shared<T> {
    pub fn new(value: T) -> Self {
        Self(Arc::new(value))
    }
}
impl<T> From<T> for Shared<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}
impl<T> Deref for Shared<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
impl<T: Clone> DerefMut for Shared<T> {
    fn deref_mut(&mut self) -> &mut T {
        Arc::make_mut(&mut self.0)
    }
}
impl<'a, T> IntoIterator for &'a Shared<Vec<T>> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
impl<'a, T: Clone> IntoIterator for &'a mut Shared<Vec<T>> {
    type Item = &'a mut T;
    type IntoIter = std::slice::IterMut<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        Arc::make_mut(&mut self.0).iter_mut()
    }
}
impl<T> FromIterator<T> for Shared<Vec<T>> {
    fn from_iter<I: IntoIterator<Item = T>>(items: I) -> Self {
        Self::new(items.into_iter().collect())
    }
}
impl<T: Serialize> Serialize for Shared<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}
impl<'de, T: Deserialize<'de>> Deserialize<'de> for Shared<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        T::deserialize(deserializer).map(Self::new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Content, CountryId, DaySpan, World};

    impl<T> Shared<T> {
        pub(crate) fn is_the_same_as(&self, other: &Self) -> bool {
            Arc::ptr_eq(&self.0, &other.0)
        }
    }
    /// The copy for a rollback stays cheap only while the daily rules leave alone what
    /// they do not change. A rule that writes a value back unchanged fails here.
    #[test]
    fn a_quiet_day_copies_few_of_the_large_parts() {
        let content = Content::grand_strategy_world().unwrap();
        let mut world = World::new(&content, CountryId("FRA".into()), 7).unwrap();
        world.advance(&content, DaySpan::new(1)).unwrap();
        let (mut links, mut relations) = (0, 0);
        let (mut parties, mut elections, mut asked) = (0, 0, 0);
        for _ in 0..6 {
            let before = world.clone();
            world.advance(&content, DaySpan::new(1)).unwrap();
            let (old, new) = (before.strategy.unwrap(), world.strategy.as_ref().unwrap());
            let posts = |s: &crate::StrategyState| s.statecraft.embassies.links.clone();
            links += i32::from(posts(&old).is_the_same_as(&posts(new)));
            relations += i32::from(old.relations.shares_its_list_with(&new.relations));
            for (id, was) in &old.politics.countries {
                let is = &new.politics.countries[id];
                asked += 1;
                parties += i32::from(was.parties.is_the_same_as(&is.parties));
                elections += i32::from(was.elections.is_the_same_as(&is.elections));
            }
        }
        assert!(links > 0 && relations > 0, "{links} {relations}");
        assert!(parties * 10 > asked * 8, "{parties} of {asked}");
        assert!(elections * 10 > asked * 8, "{elections} of {asked}");
    }
}
