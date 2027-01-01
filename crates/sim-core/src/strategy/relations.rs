//! Relations between governments, in the order of their codes, with quick ways to one pair
//! and to all partners of one country. Whoever changes the list itself makes the index
//! stale, and the next question builds it again.
use super::{CountryId, Pact, Relation};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::ops::{Deref, DerefMut};
use std::sync::OnceLock;

/// Reads and saves exactly like the list inside.
#[derive(Clone, Debug, Default)]
pub struct Relations {
    list: crate::Shared<Vec<Relation>>,
    /// Both codes of every entry as one number in the same order, or nothing when a code
    /// does not have three letters.
    index: OnceLock<Option<Vec<u64>>>,
}
fn pair(a: &CountryId, b: &CountryId) -> Option<u64> {
    Some(u64::from(a.letters()?) << 32 | u64::from(b.letters()?))
}
impl Relations {
    #[cfg(test)]
    pub(crate) fn shares_its_list_with(&self, other: &Self) -> bool {
        self.list.is_the_same_as(&other.list)
    }
    fn index(&self) -> Option<&[u64]> {
        let built = || self.list.iter().map(|r| pair(&r.a, &r.b)).collect();
        self.index.get_or_init(built).as_deref()
    }
    /// Where the entry of `a` and `b` stands, or belongs. `a` comes first in the alphabet.
    fn place(&self, a: &CountryId, b: &CountryId) -> Result<usize, usize> {
        match (self.index(), pair(a, b)) {
            (Some(index), Some(pair)) => index.binary_search(&pair),
            _ => (self.list).binary_search_by(|r| (&r.a, &r.b).cmp(&(a, b))),
        }
    }
    pub(super) fn between(&self, x: &CountryId, y: &CountryId) -> Option<&Relation> {
        let (a, b) = if x < y { (x, y) } else { (y, x) };
        self.place(a, b).ok().map(|i| &self.list[i])
    }
    /// As `between`, with a neutral entry for two governments that had none. Its two codes
    /// must stay as they are, because the index is kept.
    pub(super) fn between_mut(&mut self, x: &CountryId, y: &CountryId) -> &mut Relation {
        let (a, b) = if x < y { (x, y) } else { (y, x) };
        let place = self.place(a, b).unwrap_or_else(|i| {
            self.insert(
                i,
                Relation {
                    a: a.clone(),
                    b: b.clone(),
                    opinion: 0,
                    pacts: vec![],
                    sanctioned_by: None,
                    truce_until: None,
                    cooldown_until: None,
                },
            );
            i
        });
        &mut self.list[place]
    }
    /// In the order of the list.
    pub(super) fn partners(&self, id: &CountryId, pact: Pact) -> Vec<CountryId> {
        let mut found = vec![];
        let mut add = |r: &Relation| {
            if r.pacts.contains(&pact) && (&r.a == id || &r.b == id) {
                found.push(if &r.a == id { &r.b } else { &r.a }.clone());
            }
        };
        let (Some(index), Some(me)) = (self.index(), id.letters()) else {
            self.list.iter().for_each(add);
            return found;
        };
        // Most groups hold no entry of the country, which one look at the numbers tells.
        const GROUP: usize = 64;
        for (pairs, group) in index.chunks(GROUP).zip(self.list.chunks(GROUP)) {
            let named = |pair: &u64| (pair >> 32) as u32 == me || *pair as u32 == me;
            if pairs.iter().fold(false, |any, pair| any | named(pair)) {
                for (_, r) in pairs.iter().zip(group).filter(|(pair, _)| named(pair)) {
                    add(r);
                }
            }
        }
        found
    }
    /// Every entry to change, except its two codes, so that the index stays.
    pub(super) fn values_mut(&mut self) -> std::slice::IterMut<'_, Relation> {
        self.list.iter_mut()
    }
    pub fn insert(&mut self, at: usize, relation: Relation) {
        let pair = pair(&relation.a, &relation.b);
        match (self.index.get_mut(), pair) {
            (Some(Some(index)), Some(pair)) => index.insert(at, pair),
            _ => drop(self.index.take()),
        }
        self.list.insert(at, relation);
    }
    pub fn push(&mut self, relation: Relation) {
        self.insert(self.list.len(), relation);
    }
}
impl PartialEq for Relations {
    fn eq(&self, other: &Self) -> bool {
        self.list == other.list
    }
}
impl Eq for Relations {}
impl From<Vec<Relation>> for Relations {
    fn from(list: Vec<Relation>) -> Self {
        Self {
            list: list.into(),
            index: OnceLock::new(),
        }
    }
}
impl FromIterator<Relation> for Relations {
    fn from_iter<I: IntoIterator<Item = Relation>>(items: I) -> Self {
        items.into_iter().collect::<Vec<_>>().into()
    }
}
impl Deref for Relations {
    type Target = [Relation];
    fn deref(&self) -> &[Relation] {
        &self.list
    }
}
impl DerefMut for Relations {
    fn deref_mut(&mut self) -> &mut [Relation] {
        self.index.take();
        &mut self.list
    }
}
impl<'a> IntoIterator for &'a Relations {
    type Item = &'a Relation;
    type IntoIter = std::slice::Iter<'a, Relation>;
    fn into_iter(self) -> Self::IntoIter {
        self.list.iter()
    }
}
impl<'a> IntoIterator for &'a mut Relations {
    type Item = &'a mut Relation;
    type IntoIter = std::slice::IterMut<'a, Relation>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}
impl Serialize for Relations {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.list.serialize(serializer)
    }
}
impl<'de> Deserialize<'de> for Relations {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Vec::deserialize(deserializer).map(Self::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(code: &str) -> CountryId {
        CountryId(code.into())
    }
    /// The index answers like a search through the list, also after the list was changed
    /// and with codes that do not have three letters.
    #[test]
    fn the_index_answers_like_the_list() {
        for codes in [["AAA", "BBB", "CCC", "DDD"], ["AAA", "B", "CCCC", "DDD"]] {
            let ids = codes.map(id);
            let mut all = Relations::default();
            all.between_mut(&ids[3], &ids[0]).opinion = 7;
            all.between_mut(&ids[1], &ids[2]).pacts = vec![Pact::Trade];
            all.between_mut(&ids[2], &ids[3]).pacts = vec![Pact::Trade];
            assert_eq!(all.between(&ids[0], &ids[3]).unwrap().opinion, 7);
            assert_eq!(all.between(&ids[0], &ids[1]), None);
            assert!(all.is_sorted_by_key(|r| (r.a.clone(), r.b.clone())));
            let friends = [ids[1].clone(), ids[3].clone()];
            assert_eq!(all.partners(&ids[2], Pact::Trade), friends);
            assert_eq!(all.partners(&ids[0], Pact::Trade), []);
            // Someone puts another country in the place of the last.
            for r in &mut all {
                if r.b == ids[3] {
                    r.b = id("ZZZ");
                }
            }
            assert_eq!(all.between(&ids[0], &ids[3]), None);
            assert_eq!(all.between(&ids[0], &id("ZZZ")).unwrap().opinion, 7);
            let saved = serde_json::to_string(&all).unwrap();
            assert_eq!(saved, serde_json::to_string(&all[..]).unwrap());
            assert_eq!(serde_json::from_str::<Relations>(&saved).unwrap(), all);
        }
    }
    /// Enough countries for several groups of the search, with partners in all of them.
    #[test]
    fn partners_are_found_in_a_long_list() {
        let ids: Vec<CountryId> = (0..30u8)
            .map(|n| {
                let letter = |n: u8| char::from(b'A' + n);
                id(&format!("{}{}X", letter(n / 26), letter(n % 26)))
            })
            .collect();
        let mut all = Relations::default();
        for (x, a) in ids.iter().enumerate() {
            for (y, b) in ids.iter().enumerate().skip(x + 1) {
                if (x + y) % 5 != 0 {
                    all.between_mut(b, a).opinion = (x * y) as i32;
                }
            }
        }
        assert!(all.len() > 300);
        assert!(all.index().is_some());
        // The index stays while the entries change.
        for r in all.values_mut().filter(|r| r.opinion % 3 == 0) {
            r.pacts.push(Pact::Trade);
        }
        assert!(all.index.get().is_some());
        for me in &ids {
            let slowly: Vec<CountryId> = (all.iter())
                .filter(|r| r.pacts.contains(&Pact::Trade))
                .filter_map(|r| match (&r.a == me, &r.b == me) {
                    (true, _) => Some(r.b.clone()),
                    (_, true) => Some(r.a.clone()),
                    _ => None,
                })
                .collect();
            assert!(!slowly.is_empty());
            assert_eq!(all.partners(me, Pact::Trade), slowly);
            assert_eq!(all.partners(me, Pact::Alliance), []);
        }
    }
}
