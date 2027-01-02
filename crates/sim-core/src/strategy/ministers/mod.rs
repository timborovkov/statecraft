//! The people at the cabinet table: seven named ministers with skill, loyalty and ambition.
//!
//! A minister's skill changes what the country gets out of their field, loyalty decides
//! whether they keep quiet, and ambition what they do when loyalty runs out. Everybody at
//! the table is invented. Only the government the player leads has a table; the rules are
//! the same under every system.
use super::*;
use crate::strategy::politics::{Wing, invented};

mod advice;
#[cfg(test)]
mod answers_check;
mod cards;
mod proposals;
mod table;
#[cfg(test)]
mod tests;
pub use advice::Advice;
#[cfg(test)]
pub(in crate::strategy) use answers_check::plans_of;
pub(in crate::strategy) use cards::is_cabinet_card;

simple_enum!(
    /// The offices at the table.
    Post { Treasury => "Treasury", Foreign => "Foreign affairs", Home => "Home affairs", Defence => "Defence", Industry => "Industry and energy", Health => "Health and welfare", Education => "Education and science" }
);
impl Post {
    pub fn icon(self) -> &'static str {
        match self {
            Self::Treasury => "coins",
            Self::Foreign => "handshake",
            Self::Home => "house",
            Self::Defence => "shield",
            Self::Industry => "factory",
            Self::Health => "first_aid",
            Self::Education => "graduation",
        }
    }
    /// What a skilled minister adds and a poor one costs: the effect, and skill points above
    /// or below 50 for each point of it.
    fn lever(self) -> (EffectKind, i32) {
        match self {
            Self::Treasury => (EffectKind::Income, 2),
            Self::Foreign => (EffectKind::InfluenceGain, 5),
            Self::Home => (EffectKind::PublicMood, 20),
            Self::Defence => (EffectKind::Combat, 10),
            Self::Industry => (EffectKind::Production, 15),
            Self::Health => (EffectKind::PublicMood, 14),
            Self::Education => (EffectKind::Research, 7),
        }
    }
    fn source(self) -> String {
        format!("Minister: {}", self.label())
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Minister {
    pub post: Post,
    pub name: String,
    pub skill: i32,
    pub loyalty: i32,
    pub ambition: i32,
    /// The wing of the ruling party or circle they stand for.
    pub wing: Wing,
    pub since: CampaignDay,
    /// Holds the desk until somebody is appointed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub acting: bool,
}
simple_enum!(
    /// What became of somebody who left the table.
    Fate { Retired => "Left politics", Opposition => "In opposition", Rebel => "Working against you", Prison => "In prison", Exile => "In exile", Turncoat => "Serves the new rulers" }
);
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Former {
    pub name: String,
    pub post: Post,
    pub fate: Fate,
    pub left: CampaignDay,
    pub ambition: i32,
}
/// One government's table.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Table {
    /// In `Post::ALL` order.
    pub ministers: Vec<Minister>,
    /// The head of government who chose them.
    pub leader: String,
    pub government: GovernmentId,
    /// Nothing new comes to a head before this day.
    pub quiet_until: CampaignDay,
    /// Appointments so far, so that no two candidates are the same person.
    pub turn: u32,
    /// Latest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub former: Vec<Former>,
    /// Days of recent dismissals; many of them make everybody nervous.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dismissals: Vec<CampaignDay>,
    /// Proposals already heard.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub heard: Vec<String>,
    /// Cards of the last years. Governments change, but the player has read them already.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cards: Vec<(String, CampaignDay)>,
}
/// Somebody who could take a post.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub name: String,
    pub skill: i32,
    pub loyalty: i32,
    pub ambition: i32,
    pub wing: Wing,
    pub note: &'static str,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CabinetOrder {
    /// Give the post to one of the candidates; whoever holds it is dismissed.
    Appoint { post: Post, candidate: usize },
}
impl Table {
    pub fn minister(&self, post: Post) -> &Minister {
        &self.ministers[post as usize]
    }
    fn minister_mut(&mut self, post: Post) -> &mut Minister {
        &mut self.ministers[post as usize]
    }
    /// Whoever is most likely to act against you, if anybody is.
    pub fn weakest_link(&self) -> Option<&Minister> {
        let mut list: Vec<&Minister> = (self.ministers.iter())
            .filter(|m| !m.acting && m.menace() > 0)
            .collect();
        list.sort_by_key(|m| std::cmp::Reverse(m.menace()));
        list.first().copied()
    }
    /// Two ministers who disagree about something in the field of `post`.
    fn critic(&self, post: Post) -> &Minister {
        let own = self.minister(post);
        let far = |m: &Minister| {
            let wing = (m.wing as i32 - own.wing as i32).abs();
            (wing, m.ambition, std::cmp::Reverse(m.post))
        };
        let others = self.ministers.iter().filter(|m| m.post != post);
        others.max_by_key(|m| far(m)).expect("seven ministers")
    }
}
impl Minister {
    /// How dangerous somebody has become: disloyal, and ambitious enough to act on it.
    pub fn menace(&self) -> i32 {
        (45 - self.loyalty).max(0) * (30 + self.ambition) / 100
    }
    /// What the field gains or loses through this person.
    pub fn yields(&self) -> (EffectKind, i32) {
        let (kind, per) = self.post.lever();
        (kind, (self.skill - 50) / per)
    }
    pub fn mood(&self) -> &'static str {
        match self.loyalty {
            70.. => "Devoted to you",
            50..=69 => "Loyal",
            35..=49 => "Has doubts",
            20..=34 => "Talks behind your back",
            _ => "Close to walking out",
        }
    }
}
