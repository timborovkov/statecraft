//! Rivals at home: two or three named people who would replace you, and who grow when you
//! slip. Who they are follows from the system of rule: the head of the opposition, the
//! leader of another wing, a minister with plans of their own, or somebody you threw out.
use super::*;
use crate::strategy::politics::{Wing, invented, wing_name};

const DISCREDIT: i32 = 15;
const INVITE: i32 = 8;
const ARREST: i32 = 20;
/// Standing at which people speak of a rival as the next leader.
pub const NEXT_LEADER: i32 = 70;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Camp {
    Opposition(PartyId),
    Wing(Wing),
    Minister(Post),
    Outcast(Fate),
}
/// One rival as the player sees them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HomeRival {
    pub name: String,
    pub camp: Camp,
    /// Who they are, in words.
    pub role: String,
    /// How they would come to power.
    pub path: String,
    pub traits: Vec<LeaderTrait>,
    /// 0 nobody listens to 100 everybody waits for them.
    pub standing: i32,
    /// What moved them lately, newest first.
    pub notes: Vec<RivalNote>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RivalNote {
    pub day: CampaignDay,
    pub text: String,
    pub by: i32,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Standing {
    pub points: i32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<RivalNote>,
}
/// How the government stood a month ago; rivals live on the difference.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Snapshot {
    pub approval: i32,
    pub unrest: i32,
    pub prestige: i32,
    pub legitimacy: i32,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct RivalBook {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub people: BTreeMap<String, Standing>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last: Option<Snapshot>,
    /// First day of the next move against anybody.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ready: Option<CampaignDay>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RivalOrder {
    /// Go after their record and their friends.
    Discredit { name: String },
    /// Keep them close: a seat at the cabinet table.
    Invite { name: String },
    /// Where no court would object.
    Arrest { name: String },
}
impl World {
    /// Everybody at home who could replace the player, the strongest first.
    pub fn home_rivals(&self, content: &Content) -> Vec<HomeRival> {
        let me = &self.player;
        let Some(p) = self.politics_of(me) else {
            return vec![];
        };
        let now = self
            .leader_of(me)
            .map(|l| l.name.clone())
            .unwrap_or_default();
        let mut found: Vec<(String, Camp, String, String)> = vec![];
        if p.regime.competitive()
            && let Some(x) = self.main_rival(me)
        {
            found.push((
                x.chair.clone(),
                Camp::Opposition(x.id.clone()),
                format!("Leads {}", x.name),
                "Takes office if you lose the next election".into(),
            ));
        }
        let table = self.cabinet_table();
        if let Some(own) = self.own_party(me) {
            let mut wings: Vec<&Faction> =
                own.factions.iter().filter(|f| f.leader != now).collect();
            wings.sort_by_key(|f| (std::cmp::Reverse(f.weight + 100 - f.mood), f.wing));
            let wanted = if p.regime.competitive() { 1 } else { 2 };
            for f in wings.into_iter().take(wanted) {
                let wing = wing_name(&p.regime, f.wing).to_lowercase();
                found.push((
                    f.leader.clone(),
                    Camp::Wing(f.wing),
                    format!("Speaks for the {wing}"),
                    match p.regime {
                        Regime::SingleParty => {
                            "Has friends in the central committee, which could choose them instead"
                        }
                        Regime::AbsoluteMonarchy => {
                            "The family council could ask you to make way for them"
                        }
                        Regime::Theocracy => "The clerical council listens to them",
                        Regime::Military => "Commands soldiers who would follow them against you",
                        Regime::Personalist => "Knows everybody who keeps you in power",
                        _ => "Could be chosen by your own party in your place",
                    }
                    .into(),
                ));
            }
        }
        let schemer = table.and_then(|t| {
            (t.ministers.iter())
                .filter(|m| !m.acting && m.ambition >= 60)
                // Whoever also leads a wing is on the list already.
                .filter(|m| found.iter().all(|f| f.0 != m.name))
                .max_by_key(|m| (m.ambition, m.post))
        });
        if let Some(m) = schemer {
            found.push((
                m.name.clone(),
                Camp::Minister(m.post),
                format!("Your minister: {}", m.post.label().to_lowercase()),
                "Waits at your own table".into(),
            ));
        } else if let Some(f) = table.and_then(|t| {
            let angry = |f: &&Former| matches!(f.fate, Fate::Rebel | Fate::Exile);
            // Nobody is their own ally: the leader of a wing is on the list already.
            let new = |f: &&Former| found.iter().all(|x| x.0 != f.name);
            t.former.iter().filter(new).find(angry)
        }) {
            found.push((
                f.name.clone(),
                Camp::Outcast(f.fate),
                format!("Once your minister: {}", f.post.label().to_lowercase()),
                "Collects everybody who is angry with you".into(),
            ));
        }
        found.retain(|f| f.0 != now);
        let book = self.st().rivals.get(me);
        let mut list: Vec<HomeRival> = (found.into_iter())
            .map(|(name, camp, role, path)| {
                let s = book.and_then(|b| b.people.get(&name));
                HomeRival {
                    traits: self.traits_of(content, me, &name),
                    standing: s.map_or_else(|| self.first_standing(&name), |s| s.points),
                    notes: s.map(|s| s.notes.clone()).unwrap_or_default(),
                    name,
                    camp,
                    role,
                    path,
                }
            })
            .collect();
        list.sort_by_key(|r| std::cmp::Reverse(r.standing));
        list
    }
    fn first_standing(&self, name: &str) -> i32 {
        28 + self.person_draw(&self.player, name, "standing", 15)
    }
    fn book_mut(&mut self) -> &mut RivalBook {
        let me = self.player.clone();
        self.st_mut().rivals.entry(me).or_default()
    }
    fn move_rival(&mut self, name: &str, by: i32, text: &str) {
        let start = self.first_standing(name);
        let day = self.day;
        let s = self
            .book_mut()
            .people
            .entry(name.into())
            .or_insert(Standing {
                points: start,
                notes: vec![],
            });
        s.points = (s.points + by).clamp(0, 100);
        if by != 0 {
            s.notes.insert(
                0,
                RivalNote {
                    day,
                    text: text.into(),
                    by,
                },
            );
            s.notes.truncate(6);
        }
    }
    /// What went wrong, or right, since last month.
    fn slips(&self, last: &Snapshot) -> Vec<(String, i32)> {
        let me = &self.player;
        let (c, p, n) = (&self.countries[me], self.polity(me), &self.st().nations[me]);
        let mut list = vec![];
        let fell = last.approval - c.approval;
        if fell >= 2 {
            list.push((format!("Your approval fell by {fell}"), (fell * 2).min(12)));
        } else if fell <= -2 {
            list.push((
                format!("Your approval rose by {}", -fell),
                (fell * 2).max(-10),
            ));
        }
        let rose = p.unrest - last.unrest;
        if rose >= 4 {
            list.push(("Trouble in the streets".into(), (rose / 2).min(8)));
        }
        let lost = last.prestige - n.prestige;
        if lost >= 4 {
            list.push(("A humiliation abroad".into(), (lost / 2 + 2).min(10)));
        }
        if last.legitimacy - p.legitimacy >= 3 {
            list.push(("Doubts about your right to govern".into(), 4));
        }
        let month = self.day.units().saturating_sub(30);
        let recent = |d: &&CampaignDay| d.units() > month;
        let dismissed = self
            .cabinet_table()
            .map_or(0, |t| t.dismissals.iter().filter(recent).count());
        if dismissed > 0 {
            list.push(("You threw out a minister".into(), 3 * dismissed as i32));
        }
        list
    }
    /// Where a rival's standing rests when nothing happens: the people who follow them anyway.
    /// It stays below 60, so that nobody becomes dangerous without your mistakes.
    fn following(&self, r: &HomeRival) -> i32 {
        let of_party = |id: &PartyId| self.polity(&self.player).party(id);
        let base = match &r.camp {
            Camp::Opposition(id) => of_party(id).map_or(25, |p| p.support / 10),
            Camp::Wing(wing) => (self.own_party(&self.player))
                .and_then(|p| p.factions.iter().find(|f| f.wing == *wing))
                .map_or(25, |f| 10 + f.weight / 2 + (100 - f.mood) / 10),
            Camp::Minister(post) => (self.cabinet_table())
                .and_then(|t| t.ministers.iter().find(|m| m.post == *post))
                .map_or(25, |m| m.ambition / 2),
            Camp::Outcast(_) => 25,
        };
        base.clamp(15, 50)
    }
    /// Once a month rivals take stock of you.
    pub(crate) fn rivals_daily(&mut self, content: &Content) {
        if self.strategy.is_none() || self.day.units() % 30 != 18 {
            return;
        }
        let me = self.player.clone();
        let (c, p, n) = (
            &self.countries[&me],
            self.polity(&me),
            &self.st().nations[&me],
        );
        let today = Snapshot {
            approval: c.approval,
            unrest: p.unrest,
            prestige: n.prestige,
            legitimacy: p.legitimacy,
        };
        let list = self.home_rivals(content);
        let slips = self
            .book_mut()
            .last
            .replace(today)
            .map(|last| self.slips(&last));
        for r in &list {
            for (why, by) in slips.iter().flatten() {
                // The bold and the proud push harder; a quiet month helps nobody.
                let eager = r
                    .traits
                    .iter()
                    .any(|t| matches!(t, LeaderTrait::Bold | LeaderTrait::Proud));
                let by = by + i32::from(eager && *by > 0);
                self.move_rival(&r.name, by, why);
            }
            // A calm month takes them back to where they stand without your help.
            let calm = (slips.as_ref()).is_some_and(|s| s.iter().all(|x| x.1 <= 0));
            let now = (self.book_mut().people.get(&r.name)).map_or(r.standing, |s| s.points);
            let rest = self.following(r);
            if calm && now > rest {
                let by = (rest - now).max(-2);
                self.move_rival(&r.name, by, "A month without mistakes");
            } else if calm && now < rest {
                let by = (rest - now).min(3);
                self.move_rival(&r.name, by, "Their own people stand by them");
            }
        }
        let known: Vec<String> = list.iter().map(|r| r.name.clone()).collect();
        self.book_mut().people.retain(|n, _| known.contains(n));
        for r in self.home_rivals(content) {
            if r.standing >= 60 {
                self.rival_acts(&r);
            }
            let before = list
                .iter()
                .find(|x| x.name == r.name)
                .map_or(0, |x| x.standing);
            if r.standing >= NEXT_LEADER && before < NEXT_LEADER {
                self.record_politics(
                    &me,
                    true,
                    format!(
                        "More and more people speak of {} as the next leader.",
                        r.name
                    ),
                );
            }
        }
    }
    /// A strong rival is felt every month.
    fn rival_acts(&mut self, r: &HomeRival) {
        let me = self.player.clone();
        match &r.camp {
            Camp::Opposition(party) => {
                if let Some(x) = self.polity_mut(&me).party_mut(party) {
                    x.appeal = (x.appeal + 1).min(90);
                }
            }
            Camp::Wing(wing) => {
                self.focus_shift_wing(&me, *wing, 2);
                self.wing_mood(*wing, -1);
            }
            Camp::Minister(post) => self.table_feels(*post, -2),
            Camp::Outcast(_) => {
                self.group_remember(&me, MemoryTopic::Unrest, 2, 60, "An angry former minister");
            }
        }
    }
    fn discredit_odds(&self, r: &HomeRival) -> i32 {
        let approval = self.countries[&self.player].approval;
        (50 + (approval - 50) / 2 + (45 - r.standing) / 2).clamp(10, 85)
    }
    /// The desk an invited rival would get: an empty one, or the weakest minister's.
    fn seat_for_rival(&self) -> Option<&Minister> {
        let t = self.cabinet_table()?;
        t.ministers
            .iter()
            .min_by_key(|m| (!m.acting, m.skill, m.post))
    }
    fn post_of(&self, name: &str) -> Option<Post> {
        let mut seats = self.cabinet_table()?.ministers.iter();
        seats.find(|m| m.name == name).map(|m| m.post)
    }
    fn rival(&self, content: &Content, name: &str) -> Result<HomeRival, String> {
        let list = self.home_rivals(content);
        let r = list.into_iter().find(|r| r.name == name);
        r.ok_or_else(|| "They are no rival of yours.".to_owned())
    }
    pub(in crate::strategy) fn rival_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &RivalOrder,
    ) -> Result<Quote, String> {
        if actor != &self.player {
            return Err("Other governments deal with their own rivals.".into());
        }
        if let Some(d) = (self.st().rivals.get(actor))
            .and_then(|b| b.ready)
            .filter(|d| *d > self.day)
        {
            return Err(format!(
                "People would notice a second move so soon. Wait until {}.",
                spelled(d)
            ));
        }
        let mut q = Quote::default();
        match order {
            RivalOrder::Discredit { name } => {
                let r = self.rival(content, name)?;
                let odds = self.discredit_odds(&r);
                q.influence = DISCREDIT;
                q.lines = vec![
                    format!("{odds}% chance: −16 standing for {name}"),
                    format!("{}% chance: +10 standing, −2 approval for you", 100 - odds),
                ];
            }
            RivalOrder::Invite { name } => {
                let r = self.rival(content, name)?;
                if !matches!(r.camp, Camp::Wing(_)) {
                    return Err("Only somebody from your own side would accept a ministry.".into());
                }
                if self.post_of(name).is_some() {
                    return Err(format!("{name} already sits in your cabinet."));
                }
                let seat = self
                    .seat_for_rival()
                    .ok_or("There is no cabinet to join.")?;
                q.influence = INVITE;
                q.lines = vec![
                    format!(
                        "{name} joins the cabinet: {}",
                        seat.post.label().to_lowercase()
                    ),
                    "−12 standing, and +8 mood in their wing".into(),
                    "They bring skill, little loyalty and great ambition".into(),
                ];
                if !seat.acting {
                    q.lines.push(format!("{} has to make room", seat.name));
                }
            }
            RivalOrder::Arrest { name } => {
                if self.polity(actor).regime.competitive() {
                    return Err("The courts would never allow it.".into());
                }
                let r = self.rival(content, name)?;
                q.influence = ARREST;
                q.lines = vec![
                    format!("{name} disappears into prison"),
                    "+6 unrest for 8 months, −5 legitimacy for a year".into(),
                ];
                if matches!(r.camp, Camp::Wing(_)) {
                    q.lines.push("−25 mood in their wing".into());
                }
                q.lines.push("Every minister loses 6 loyalty".into());
            }
        }
        Ok(q)
    }
    pub(in crate::strategy) fn rival_apply(
        &mut self,
        content: &Content,
        order: &RivalOrder,
    ) -> Result<(), String> {
        let me = self.player.clone();
        let day = self.day;
        let text = match order {
            RivalOrder::Discredit { name } => {
                let r = self.rival(content, name)?;
                if self.roll(&format!("rival:{name}"), 100) < self.discredit_odds(&r) {
                    self.move_rival(name, -16, "Their record came under fire");
                    if self.open_press(&me) {
                        format!("The newspapers take {name} apart.")
                    } else {
                        format!("Every office hears what {name} is said to have done.")
                    }
                } else {
                    self.move_rival(name, 10, "Your attack made them a victim");
                    self.shift_approval(&me, -2);
                    format!("The attack on {name} looks petty and comes back at you.")
                }
            }
            RivalOrder::Invite { name } => {
                let r = self.rival(content, name)?;
                let Camp::Wing(wing) = r.camp else {
                    return Err("Only somebody from your own side would accept a ministry.".into());
                };
                let post = self
                    .seat_for_rival()
                    .ok_or("There is no cabinet to join.")?
                    .post;
                self.move_rival(name, -12, "They joined your cabinet");
                self.vacate(post, Fate::Retired);
                let draw = |key, low, span| low + self.person_draw(&me, name, key, span);
                let m = Minister {
                    post,
                    name: name.clone(),
                    skill: draw("skill", 58, 25),
                    loyalty: 42,
                    ambition: draw("ambition", 72, 22),
                    wing,
                    since: day,
                    acting: false,
                };
                self.sit_down(m);
                self.wing_mood(wing, 8);
                format!("{name} joins your cabinet: {}.", post.label())
            }
            RivalOrder::Arrest { name } => {
                let r = self.rival(content, name)?;
                match r.camp {
                    Camp::Wing(wing) => {
                        self.wing_mood(wing, -25);
                        let heir = invented(&me, &format!("after:{name}:{}", day.units()));
                        let party = self.countries[&me].ruling_party.clone();
                        if let Some(x) = self.polity_mut(&me).party_mut(&party) {
                            for f in x.factions.iter_mut().filter(|f| &f.leader == name) {
                                f.leader = heir.clone();
                            }
                        }
                        // In a struggle for power the wing puts up the next one.
                        if let Some(s) = self.st_mut().leaders.struggles.get_mut(&me) {
                            for c in s.claimants.iter_mut().filter(|c| &c.name == name) {
                                c.name = heir.clone();
                            }
                        }
                    }
                    Camp::Minister(_) | Camp::Outcast(_) | Camp::Opposition(_) => {}
                }
                // The leader of a wing may hold a ministry as well.
                if let Some(post) = self.post_of(name) {
                    self.vacate(post, Fate::Prison);
                }
                self.imprison(name);
                self.group_remember(&me, MemoryTopic::Unrest, 6, 240, "A rival arrested");
                self.group_remember(&me, MemoryTopic::Legitimacy, -5, 365, "A rival arrested");
                self.all_feel(-6);
                self.book_mut().people.remove(name);
                format!("{name} is arrested at night. No charge is named.")
            }
        };
        self.book_mut().ready = Some(CampaignDay::new(day.units() + 90));
        self.record_politics(&me, true, text);
        Ok(())
    }
    pub(in crate::strategy) fn rivals_validate(&self) -> Result<(), String> {
        let bad = self.st().rivals.iter().any(|(id, b)| {
            !self.countries.contains_key(id)
                || b.people.iter().any(|(n, s)| {
                    n.is_empty() || !(0..=100).contains(&s.points) || s.notes.len() > 6
                })
        });
        if bad {
            Err("Invalid rivals at home".into())
        } else {
            Ok(())
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn campaign(player: &str) -> (Content, World) {
        let content = Content::grand_strategy_bundled().unwrap();
        let world = World::new(&content, CountryId(player.into()), 9).unwrap();
        (content, world)
    }
    fn month(w: &mut World, c: &Content, n: u32) {
        w.day = CampaignDay::new(18 + 30 * n);
        w.rivals_daily(c);
    }
    #[test]
    fn every_system_has_two_or_three_named_rivals() {
        for player in ["ZAF", "USA", "CHN", "PRK", "SAU"] {
            let (content, w) = campaign(player);
            let list = w.home_rivals(&content);
            assert!((2..=3).contains(&list.len()), "{player}: {}", list.len());
            let me = w.leader_of(&w.player).unwrap();
            assert!(list.iter().all(|r| r.name != me.name), "{player}");
        }
    }
    #[test]
    fn rivals_grow_on_mistakes_and_shrink_in_quiet_months() {
        let (content, mut w) = campaign("BRA");
        let me = w.player.clone();
        month(&mut w, &content, 1);
        let strongest = |w: &World| {
            w.home_rivals(&content)
                .iter()
                .map(|r| r.standing)
                .sum::<i32>()
        };
        let start = strongest(&w);
        // Loud rivals lose their hold in quiet months, but nobody is forgotten.
        for r in w.home_rivals(&content) {
            w.move_rival(&r.name, 20, "A great speech");
        }
        let loud = strongest(&w);
        assert!(loud > start);
        month(&mut w, &content, 2);
        assert!(strongest(&w) < loud);
        for r in w.home_rivals(&content) {
            w.move_rival(&r.name, -100, "Forgotten");
        }
        for n in 3..23 {
            month(&mut w, &content, n);
        }
        for r in w.home_rivals(&content) {
            assert!((15..60).contains(&r.standing), "{r:?}");
            assert_eq!(r.standing, w.following(&r));
        }
        let quiet = strongest(&w);
        w.countries.get_mut(&me).unwrap().approval -= 8;
        month(&mut w, &content, 23);
        assert!(strongest(&w) > quiet + 20);
        let r = &w.home_rivals(&content)[0];
        assert!(r.notes[0].text.starts_with("Your approval fell"), "{r:?}");
        w.rivals_validate().unwrap();
    }
    #[test]
    fn a_strong_opposition_leader_is_felt_in_the_polls() {
        let (content, mut w) = campaign("IND");
        let r = (w.home_rivals(&content).into_iter())
            .find(|r| matches!(r.camp, Camp::Opposition(_)))
            .unwrap();
        let Camp::Opposition(party) = r.camp.clone() else {
            unreachable!()
        };
        month(&mut w, &content, 1);
        w.move_rival(&r.name, 60, "A great speech");
        let appeal = |w: &World| {
            w.politics_of(&w.player)
                .unwrap()
                .party(&party)
                .unwrap()
                .appeal
        };
        let was = appeal(&w);
        month(&mut w, &content, 2);
        assert_eq!(appeal(&w), was + 1);
    }
    #[test]
    fn each_move_against_a_rival_does_what_it_says() {
        let (content, mut w) = campaign("CHN");
        let me = w.player.clone();
        w.nation_mut(&me).influence = 9_000;
        let r = (w.home_rivals(&content).into_iter())
            .find(|r| matches!(r.camp, Camp::Wing(_)))
            .unwrap();
        let go = |w: &World, order: RivalOrder| {
            let mut w = w.clone();
            let action = StrategyAction::Rival(order);
            let q = w.strategy_quote(&content, &me, &action).unwrap();
            assert!(q.influence > 0 && !q.lines.is_empty());
            w.apply_strategy(&content, &me, &action).unwrap();
            assert!(w.strategy_quote(&content, &me, &action).is_err());
            w.validate(&content).unwrap();
            w
        };
        let name = r.name.clone();
        let seated = go(&w, RivalOrder::Invite { name: name.clone() });
        let t = seated.cabinet_table().unwrap();
        assert!(t.ministers.iter().any(|m| m.name == name));
        let jailed = go(&w, RivalOrder::Arrest { name: name.clone() });
        assert!(jailed.home_rivals(&content).iter().all(|r| r.name != name));
        // The same person is one rival, not two, and leaves the desk for the cell.
        let mut later = seated.clone();
        later.book_mut().ready = None;
        let same = |w: &World| {
            let list = w.home_rivals(&content);
            list.iter().filter(|r| r.name == name).count()
        };
        assert_eq!(same(&later), 1);
        let again = StrategyAction::Rival(RivalOrder::Invite { name: name.clone() });
        assert!(later.strategy_quote(&content, &me, &again).is_err());
        let gone = go(&later, RivalOrder::Arrest { name: name.clone() });
        assert_eq!(same(&gone), 0);
        let t = gone.cabinet_table().unwrap();
        assert!(t.ministers.iter().all(|m| m.name != name));
        assert_eq!(t.former[0].fate, Fate::Prison);
        // Whoever moves up from the table to the top does not keep the desk.
        let mut risen = seated.clone();
        risen.welcome(&content, &me, Arrival::Circle, Some(name.clone()));
        risen.cabinet_daily(&content);
        let t = risen.cabinet_table().unwrap();
        assert!(t.ministers.iter().all(|m| m.name != name));
        assert!(t.former.iter().all(|f| f.name != name));
        // Thrown out of the cabinet, they still lead their wing and are still one person.
        let mut thrown = seated.clone();
        let post = thrown.post_of(&name).unwrap();
        thrown.vacate(post, Fate::Rebel);
        assert_eq!(same(&thrown), 1);
        // Nobody wins a struggle for power from a cell.
        let mut torn = w.clone();
        torn.polity_mut(&me).succession = 20;
        torn.succeed(&content, &me, Arrival::Death).unwrap();
        let claims = |w: &World, who: &str| {
            let s = w.struggle_of(&me).unwrap();
            s.claimants.iter().any(|c| c.name == who)
        };
        let other = torn.struggle_of(&me).unwrap().claimants[1].name.clone();
        let arrest = StrategyAction::Rival(RivalOrder::Arrest {
            name: other.clone(),
        });
        let mut locked = torn.clone();
        locked.apply_strategy(&content, &me, &arrest).unwrap();
        assert!(claims(&torn, &other) && !claims(&locked, &other));
        go(&w, RivalOrder::Discredit { name });
        // Where courts are free, nobody can be locked up for ambition.
        let (content, w) = campaign("JPN");
        let name = w.home_rivals(&content)[0].name.clone();
        let action = StrategyAction::Rival(RivalOrder::Arrest { name });
        assert!(
            w.strategy_quote(&content, &w.player.clone(), &action)
                .is_err()
        );
    }
}
