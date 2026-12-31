//! Heads of government as people: temperament, age, health and how they came to office.
//!
//! Each leader has two or three traits. A trait moves the same numbers everywhere: how
//! assertive a government is, and a named reason in every answer it gives, so the player
//! can read a leader before making an offer. Traits depend only on the seed, the country
//! and the name, so the leader of an opposition party can be judged before the election.
//! The rules are the same for elected leaders and dictators; who follows them is not.
mod deeds;
mod known;
mod letters;
mod resign;
mod succession;
use super::*;
pub use deeds::*;
pub use letters::*;
pub use resign::*;
pub use succession::*;

simple_enum!(
    LeaderTrait {
        Proud => "Proud", Cautious => "Cautious", Bold => "Bold", Vengeful => "Vengeful",
        Forgiving => "Forgiving", Dealmaker => "Dealmaker", Principled => "Principled",
        Suspicious => "Suspicious",
    }
);
simple_enum!(
    /// How somebody came to office, or how the one before them left it.
    Arrival {
        Opening => "In office when the campaign began", Election => "Won an election",
        TermLimit => "The term limit was reached", Party => "Chosen by the party",
        Death => "The leader before died", Illness => "The leader before fell ill",
        Coup => "Took power in a coup", Revolution => "Carried in by a revolution",
        Settlement => "Agreed in a constitutional settlement", Circle => "Put forward by the ruling circle",
        Struggle => "Won a struggle for power", Crown => "Inherited the crown",
        Resignation => "The leader before resigned",
    }
);
/// The questions on which a leader's temperament counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Matter {
    Treaty,
    Pact(Pact),
    GiveWay,
    Compromise,
    Peace,
    Bases,
}
impl LeaderTrait {
    /// Lower case, to go after "is": "proud", "a dealmaker".
    pub fn said(self) -> &'static str {
        match self {
            Self::Proud => "proud",
            Self::Cautious => "cautious",
            Self::Bold => "bold",
            Self::Vengeful => "vengeful",
            Self::Forgiving => "forgiving",
            Self::Dealmaker => "a dealmaker",
            Self::Principled => "principled",
            Self::Suspicious => "suspicious",
        }
    }
    /// What the player should expect.
    pub fn note(self) -> &'static str {
        match self {
            Self::Proud => {
                "Hates to back down in public. Press them hard in a crisis and they dig in; ask for bases and they are insulted."
            }
            Self::Cautious => {
                "Avoids risk. Gives way sooner in a crisis and likes pacts that rule out war, but signs new promises slowly."
            }
            Self::Bold => {
                "Takes risks. Starts more quarrels, joins alliances readily and seldom gives way."
            }
            Self::Vengeful => {
                "Never lets an insult go. Will not split the difference with somebody who has crossed them."
            }
            Self::Forgiving => "Lets old quarrels rest and prefers a compromise to a victory.",
            Self::Dealmaker => {
                "Will sign almost anything with something in it for them. Offer a compromise and it is usually taken."
            }
            Self::Principled => {
                "Judges others by their conduct. A clean record is worth something; a bad one is hard to talk away."
            }
            Self::Suspicious => {
                "Looks for the trap in every offer. New treaties and alliances take more trust than usual."
            }
        }
    }
    /// Added to how assertive a government is, on a scale of 0 to 100.
    pub fn drive(self) -> i32 {
        match self {
            Self::Proud => 6,
            Self::Cautious => -12,
            Self::Bold => 14,
            Self::Vengeful => 4,
            Self::Forgiving => -6,
            Self::Dealmaker => -3,
            Self::Principled => 0,
            Self::Suspicious => 3,
        }
    }
    pub fn opposite(self) -> Option<Self> {
        match self {
            Self::Cautious => Some(Self::Bold),
            Self::Bold => Some(Self::Cautious),
            Self::Vengeful => Some(Self::Forgiving),
            Self::Forgiving => Some(Self::Vengeful),
            Self::Dealmaker => Some(Self::Suspicious),
            Self::Suspicious => Some(Self::Dealmaker),
            _ => None,
        }
    }
    /// Points for or against saying yes.
    fn leaning(self, on: Matter) -> i32 {
        use Matter::*;
        match (self, on) {
            (Self::Proud, GiveWay | Bases) => -8,
            (Self::Proud, Peace) => -6,
            (Self::Proud, Compromise) => -5,
            (Self::Cautious, GiveWay | Pact(super::Pact::Nonaggression)) => 8,
            (Self::Cautious, Compromise) => 4,
            (Self::Cautious, Peace) => 6,
            (Self::Cautious, Treaty | Pact(_)) => -6,
            (Self::Bold, GiveWay) => -6,
            (Self::Bold, Peace) => -5,
            (Self::Bold, Pact(super::Pact::Alliance)) => 6,
            (Self::Bold, Pact(super::Pact::Nonaggression)) => -6,
            (Self::Vengeful, GiveWay) => -3,
            (Self::Vengeful, Compromise | Peace) => -6,
            (Self::Forgiving, GiveWay) => 2,
            (Self::Forgiving, Compromise) => 6,
            (Self::Forgiving, Peace | Pact(super::Pact::Nonaggression)) => 4,
            (Self::Dealmaker, GiveWay) => 3,
            (Self::Dealmaker, Compromise) => 10,
            (Self::Dealmaker, Treaty) => 8,
            (Self::Dealmaker, Peace | Bases) => 5,
            (Self::Dealmaker, Pact(_)) => 6,
            (Self::Suspicious, Treaty | Pact(super::Pact::Trade | super::Pact::Alliance)) => -7,
            (Self::Suspicious, Pact(_) | Bases) => -4,
            _ => 0,
        }
    }
}
/// "proud and cautious", "bold, proud and vengeful".
pub fn traits_said(traits: &[LeaderTrait]) -> String {
    let words: Vec<String> = traits.iter().map(|t| t.said().to_owned()).collect();
    statecraft::and_list(&words)
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Illness {
    pub since: CampaignDay,
    /// The day it becomes clear how this ends.
    pub until: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Leader {
    pub name: String,
    /// Year of birth. Drawn, and shown as unknown, where `age_known` is false.
    pub born: i32,
    pub age_known: bool,
    pub since: CampaignDay,
    pub government: GovernmentId,
    pub traits: Vec<LeaderTrait>,
    pub came: Arrival,
    /// A government this leader wants closer ties with. Only leaders who took over in play
    /// have one: the opinions of 2000 already belong to the leaders of 2000.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warm_to: Option<CountryId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wary_of: Option<CountryId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub illness: Option<Illness>,
}
/// Somebody who has left office.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PastLeader {
    pub country: CountryId,
    pub name: String,
    pub since: CampaignDay,
    pub until: CampaignDay,
    pub left: Arrival,
    pub traits: Vec<LeaderTrait>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Claimant {
    pub name: String,
    pub wing: Wing,
    /// Weight in the ruling circle; the odds follow it.
    pub force: i32,
}
/// A death without a settled heir: the ruling circle fights over who comes next.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Struggle {
    pub since: CampaignDay,
    pub until: CampaignDay,
    /// The first of them holds the office for now.
    pub claimants: Vec<Claimant>,
    pub backed: Option<usize>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct LeaderState {
    pub leaders: BTreeMap<CountryId, Leader>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub struggles: BTreeMap<CountryId, Struggle>,
    /// The player has announced their resignation. It takes effect with the next day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resigning: Option<WayOut>,
    /// Oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub past: Vec<PastLeader>,
    /// Great deeds of the player that others have already written about, oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub raised: Vec<Raised>,
    /// Closed systems whose ruling circle has already dropped the leader.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dropped: Vec<CountryId>,
}
impl LeaderState {
    pub fn is_empty(&self) -> bool {
        self.leaders.is_empty() && self.past.is_empty() && self.dropped.is_empty()
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum LeaderOrder {
    /// Put the weight of the government behind one side of a struggle for power.
    Back { claimant: usize },
    /// Step down and go on as whoever follows.
    Resign { exit: WayOut },
}
/// Somebody who could take over, and what they would be like.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prospect {
    pub name: String,
    pub role: String,
    pub traits: Vec<LeaderTrait>,
}
const PAST: usize = 400;
const BACKING_COST: i32 = 30;
const BACKING_FORCE: i32 = 25;
const PREFIXES: [&str; 3] = ["Cabinet of ", "Leadership of ", "Transitional rule of "];

/// A number below `n` that belongs to one person.
fn draw_for(seed: u64, id: &CountryId, name: &str, key: &str, n: i32) -> i32 {
    let h = crate::stable_hash(format!("{seed}:person:{}:{name}:{key}", id.0).as_bytes());
    let mixed = (h ^ (h >> 29)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    ((mixed >> 33) % u64::from(n.unsigned_abs().max(1))) as i32
}
/// How well a trait serves somebody who wants to lead this country.
fn climate(content: &Content, id: &CountryId, t: LeaderTrait) -> i32 {
    use LeaderTrait::*;
    let rules = content.strategy.as_ref();
    let drive = (rules.and_then(|s| s.nation(id))).map_or(30, |n| n.assertiveness);
    let ties = rules.map_or(&[][..], |s| &s.relations);
    let (mut friends, mut foes) = (0, 0);
    for r in ties.iter().filter(|r| &r.a == id || &r.b == id) {
        friends += i32::from(r.opinion >= 40);
        foes += i32::from(r.opinion <= -30);
    }
    // Whoever knows the whole world has enemies too; friends make up for them.
    let foes = (foes - friends / 2).clamp(0, 6);
    let friends = friends.min(6);
    let drive = drive - 15;
    let usual = match t {
        Proud => 10 + drive / 5,
        Cautious => 11 - drive / 4,
        Bold => 9 + drive / 4 + foes,
        Vengeful => 5 + drive / 8 + 2 * foes,
        Forgiving => 10 - drive / 5 + friends - 2 * foes,
        Dealmaker => 10 + friends - foes,
        Principled => 10,
        Suspicious => 6 + drive / 6 + 2 * foes - friends,
    };
    let Some(system) = content.country(id).map(|c| &c.regime) else {
        return usual;
    };
    let suits = match (system, t) {
        (Regime::Parliamentary, Dealmaker) => 4,
        (Regime::Parliamentary, Forgiving) => 2,
        (Regime::Parliamentary, Proud) => -2,
        (Regime::Presidential, Bold | Proud) => 2,
        (Regime::SemiPresidential, Cautious | Principled) => 2,
        (Regime::SingleParty, Cautious) => 5,
        (Regime::SingleParty, Suspicious) => 4,
        (Regime::SingleParty, Principled) => 3,
        (Regime::AbsoluteMonarchy, Proud) => 5,
        (Regime::AbsoluteMonarchy, Dealmaker) => 4,
        (Regime::AbsoluteMonarchy, Cautious) => 3,
        (Regime::AbsoluteMonarchy, Forgiving) => -2,
        (Regime::Theocracy, Principled) => 12,
        (Regime::Theocracy, Suspicious) => 6,
        (Regime::Personalist, Suspicious) => 6,
        (Regime::Personalist, Proud | Vengeful) => 5,
        (Regime::Military, Bold | Suspicious) => 6,
        (r, Forgiving) if !r.competitive() => -6,
        _ => 0,
    };
    usual + suits
}

/// The person behind an executive label.
pub fn person_of(executive: &str) -> &str {
    PREFIXES
        .iter()
        .find_map(|p| executive.strip_prefix(p))
        .unwrap_or(executive)
}
impl World {
    fn ld(&self) -> &LeaderState {
        &self.st().leaders
    }
    fn ld_mut(&mut self) -> &mut LeaderState {
        &mut self.st_mut().leaders
    }
    pub fn leader_of(&self, id: &CountryId) -> Option<&Leader> {
        self.strategy.as_ref()?.leaders.leaders.get(id)
    }
    pub fn struggle_of(&self, id: &CountryId) -> Option<&Struggle> {
        self.strategy.as_ref()?.leaders.struggles.get(id)
    }
    pub fn past_leaders(&self, id: &CountryId) -> Vec<&PastLeader> {
        self.strategy.as_ref().map_or(vec![], |s| {
            let all = s.leaders.past.iter().rev();
            all.filter(|p| &p.country == id).collect()
        })
    }
    /// Only the year of birth is kept, so everybody has their birthday in the middle of it.
    pub fn leader_age(&self, leader: &Leader) -> Option<i32> {
        let early = i32::from(self.day.units() * 100 % 36_525 * 2 < 36_525);
        leader.age_known.then(|| self.year() - leader.born - early)
    }
    /// A draw about one person that never changes.
    pub(super) fn person_draw(&self, id: &CountryId, name: &str, key: &str, n: i32) -> i32 {
        draw_for(self.seed, id, name, key, n)
    }
    /// The temperament of anybody who leads or might lead a country. Every country has the
    /// same rule: its system of rule, how assertive it is and whether it had more friends or
    /// enemies in 2000 say which traits get people to the top there. The leader of 2000 is the
    /// same in every campaign and close to that picture; those who come later may well differ.
    pub fn traits_of(&self, content: &Content, id: &CountryId, name: &str) -> Vec<LeaderTrait> {
        let opening = content
            .country(id)
            .is_some_and(|c| person_of(&c.executive) == name);
        let (seed, spread) = if opening { (0, 90) } else { (self.seed, 220) };
        let draw = |key: &str, n: i32| draw_for(seed, id, name, key, n);
        let mut ranked: Vec<(i32, LeaderTrait)> = (LeaderTrait::ALL.iter())
            .map(|t| {
                let luck = 100 + draw(t.label(), spread);
                (climate(content, id, *t).max(1) * luck, *t)
            })
            .collect();
        ranked.sort_by_key(|(score, t)| (std::cmp::Reverse(*score), *t));
        let count = if draw("count", 4) == 0 { 3 } else { 2 };
        let mut traits: Vec<LeaderTrait> = vec![];
        for (_, t) in ranked {
            let clash = t.opposite().is_some_and(|o| traits.contains(&o));
            if traits.len() < count && !clash {
                traits.push(t);
            }
        }
        traits.sort_unstable();
        traits
    }
    /// Year of birth and whether it is known. People invented by the game have a certain one.
    fn birth_of(&self, id: &CountryId, name: &str, opening: bool) -> (i32, bool) {
        if let Some(k) = known::known(name) {
            return (k.born, true);
        }
        let age = 44 + self.person_draw(id, name, "age", 22);
        (self.year() - age, !opening)
    }
    /// How far the person at the top moves a government from its usual course.
    pub(super) fn leader_drive(&self, id: &CountryId) -> i32 {
        let Some(l) = self.ld().leaders.get(id) else {
            return 0;
        };
        let mut drive: i32 = l.traits.iter().map(|t| t.drive()).sum();
        if l.illness.is_some() {
            drive -= 6;
        }
        if self.ld().struggles.contains_key(id) {
            drive -= 12;
        }
        drive
    }
    /// The temperament of the one who answers, as reasons the player can read.
    pub(super) fn leader_answers(
        &self,
        from: &CountryId,
        to: &CountryId,
        on: Matter,
        a: &mut Acceptance,
    ) {
        let Some(l) = self.ld().leaders.get(to) else {
            return;
        };
        for t in &l.traits {
            let mut points = t.leaning(on);
            if *t == LeaderTrait::Principled && matches!(on, Matter::Treaty | Matter::Pact(_)) {
                points = if self.infamy(from) >= 20 { -9 } else { 3 };
            }
            a.add(format!("{} is {}", l.name, t.said()), points);
        }
        if self.ld().struggles.contains_key(to) && matches!(on, Matter::Treaty | Matter::Pact(_)) {
            a.add("Nobody is sure who will be in charge there", -10);
        }
    }
    /// The reputation of the one who asks.
    pub(super) fn leader_asks(&self, from: &CountryId, on: Matter, a: &mut Acceptance) {
        let Some(l) = self.ld().leaders.get(from) else {
            return;
        };
        for t in &l.traits {
            let points = match (t, on) {
                (LeaderTrait::Dealmaker, Matter::Treaty | Matter::Pact(_)) => 4,
                (LeaderTrait::Bold, Matter::GiveWay) => 4,
                (LeaderTrait::Vengeful, Matter::GiveWay) => 2,
                (LeaderTrait::Cautious | LeaderTrait::Forgiving, Matter::GiveWay) => -3,
                _ => 0,
            };
            a.add(format!("They know {} is {}", l.name, t.said()), points);
        }
    }
    /// What a leader who came to office in play feels about one other government.
    pub(super) fn leader_outlook(&self, a: &CountryId, b: &CountryId) -> Vec<(String, i32)> {
        let mut parts = vec![];
        for (who, other) in [(a, b), (b, a)] {
            let Some(l) = self.ld().leaders.get(who) else {
                continue;
            };
            if l.warm_to.as_ref() == Some(other) {
                parts.push((format!("{} wants a fresh start", l.name), 16));
            }
            if l.wary_of.as_ref() == Some(other) {
                parts.push((format!("{} is hostile to the relationship", l.name), -18));
            }
        }
        parts
    }
    /// Who could lead the country next, most likely first.
    pub fn prospects(&self, content: &Content, id: &CountryId) -> Vec<Prospect> {
        let Some(p) = self.politics_of(id) else {
            return vec![];
        };
        let now = self
            .leader_of(id)
            .map(|l| l.name.clone())
            .unwrap_or_default();
        let make = |name: &str, role: String| Prospect {
            name: name.into(),
            role,
            traits: self.traits_of(content, id, name),
        };
        if self.crowned(content, id) {
            return vec![];
        }
        let ruling = &self.countries[id].ruling_party;
        let mut list = vec![];
        if p.regime.competitive() {
            let mut rest: Vec<&Party> = p.parties.iter().filter(|x| &x.id != ruling).collect();
            rest.sort_by_key(|x| (std::cmp::Reverse(x.support), &x.id));
            for x in rest.into_iter().take(2) {
                list.push(make(&x.chair, format!("if {} wins an election", x.name)));
            }
        }
        if let Some(own) = self.own_party(id) {
            if p.regime.competitive() && own.chair != now {
                list.push(make(
                    &own.chair,
                    format!("if {} needs a new leader", own.name),
                ));
            }
            let mut wings: Vec<&Faction> = own.factions.iter().collect();
            wings.sort_by_key(|f| (std::cmp::Reverse(f.weight), f.wing));
            for f in wings.into_iter().filter(|f| f.leader != now).take(2) {
                let wing = wing_name(&p.regime, f.wing).to_lowercase();
                list.push(make(&f.leader, format!("from the {wing}")));
            }
        }
        list
    }
    /// The monarch rules in person, so the crown decides who leads.
    pub fn crowned(&self, content: &Content, id: &CountryId) -> bool {
        self.crown(id).is_some()
            && self.charter(id).has(Provision::RulingCrown)
            && self
                .governing_regime(content, id)
                .is_ok_and(|r| *r == Regime::AbsoluteMonarchy)
    }
    /// Governments whose leaders the player has reason to follow.
    pub fn follows(&self, content: &Content, id: &CountryId) -> bool {
        let me = &self.player;
        let Some(rules) = content.strategy.as_ref() else {
            return false;
        };
        let s = self.st();
        id == me
            || rules.adjacent(me, id)
            || rules.neighbourhood(me, id)
            || s.relation(me, id)
                .is_some_and(|r| !r.pacts.is_empty() || r.opinion.abs() >= 25)
            || s.statecraft.is_rival(me, id)
            || s.statecraft.is_rival(id, me)
            || s.at_war(me, id)
            || !is_world_power(&id.0)
    }
    pub(super) fn leaders_validate(&self) -> Result<(), String> {
        let state = self.ld();
        let fail = |what: &str| Err(format!("Invalid leaders: {what}"));
        for (id, l) in &state.leaders {
            let Some(c) = self.countries.get(id) else {
                return fail("country");
            };
            if l.name.trim().is_empty()
                || l.since > self.day
                || l.government > c.government_number
                || !(2..=3).contains(&l.traits.len())
                || !l.traits.is_sorted_by(|a, b| a != b)
                || l.warm_to.as_ref() == Some(id)
                || l.wary_of.as_ref() == Some(id)
                || l.illness.as_ref().is_some_and(|i| i.since > self.day)
            {
                return fail(&id.0);
            }
            // The speaker of an opening collective holds no office.
            let speaks = l.came == Arrival::Circle && l.government == GovernmentId(1);
            let named = person_of(&c.executive) == l.name;
            if l.government == c.government_number && !named && !speaks {
                return fail("a leader is not the head of the government");
            }
        }
        for (id, s) in &state.struggles {
            if !state.leaders.contains_key(id)
                || s.since > self.day
                || s.claimants.len() < 2
                || s.backed.is_some_and(|b| b >= s.claimants.len())
            {
                return fail("struggle");
            }
        }
        if state.past.len() > PAST || state.past.iter().any(|p| p.until > self.day) {
            return fail("history");
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authored_people_are_plausible() {
        for p in known::people() {
            assert!((1915..=1972).contains(&p.born), "{}", p.name);
            assert_eq!(
                known::people().iter().filter(|q| q.name == p.name).count(),
                1
            );
        }
    }
    /// Two places add up what governments think of each other; neither may forget the leaders.
    #[test]
    fn a_new_leader_moves_both_the_reasons_and_the_level_of_a_relationship() {
        let content = Content::grand_strategy_bundled().unwrap();
        for (one, two) in [("BRA", "ZAF"), ("CHN", "IND"), ("SAU", "TUR")] {
            let (one, two) = (CountryId(one.into()), CountryId(two.into()));
            let mut w = World::new(&content, one.clone(), 4).unwrap();
            let at = (w.st().relations.iter())
                .position(|r| (r.a == one && r.b == two) || (r.a == two && r.b == one))
                .unwrap();
            let before = w.conduct_levels()[at];
            w.ld_mut().leaders.get_mut(&two).unwrap().warm_to = Some(one.clone());
            assert_eq!(w.conduct_levels()[at], before + 16);
            let parts = w.opinion_parts(&content, &one, &two);
            assert!(
                parts
                    .iter()
                    .any(|p| p.0.ends_with("wants a fresh start") && p.1 == 16)
            );
            w.ld_mut().leaders.get_mut(&one).unwrap().wary_of = Some(two.clone());
            assert_eq!(w.conduct_levels()[at], before - 2);
        }
    }
}
