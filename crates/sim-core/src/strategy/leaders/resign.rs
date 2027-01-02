//! Stepping down, and playing on as whoever comes next.
//!
//! Who follows depends on the system: the party chooses, the voters decide soon after, an
//! agreed heir takes over, the first in line is crowned, or the ruling circle fights it out.
//! A resignation in time takes the anger with it. In the middle of a crisis it looks like
//! flight, and a second one within a few years impresses nobody.
use super::*;

/// Days within which another resignation helps less.
const AGAIN: u32 = 1_460;
/// The first months in office are too early to leave it.
const SETTLING: u32 = 180;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum WayOut {
    /// The party, the heir, the crown or the circle: whatever the system provides.
    Succession,
    /// The party names somebody, and the voters judge them within a month.
    Voters,
}
/// What stepping down today would do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Farewell {
    /// Anger that leaves with you, in points of approval and of unrest.
    pub relief: (i32, i32),
    /// Why it would look like running away.
    pub flight: Option<String>,
    pub again: bool,
}
impl Farewell {
    /// Gone in time and for the first time: people let some of it rest.
    fn excused(&self) -> bool {
        self.flight.is_none() && !self.again
    }
}
impl World {
    pub fn farewell(&self, content: &Content) -> Farewell {
        let me = &self.player;
        let (c, p) = (&self.countries[me], self.polity(me));
        let again = self
            .past_leaders(me)
            .iter()
            .any(|l| l.left == Arrival::Resignation && l.until.units() + AGAIN > self.day.units());
        let s = self.st();
        let crisis = s.statecraft.crises.iter().find_map(|x| {
            let claimant = x.leads(me)?;
            Some(x.leader(!claimant))
        });
        let war = s.wars.iter().find_map(|w| match me {
            m if *m == w.attacker => Some(&w.defender),
            m if *m == w.defender => Some(&w.attacker),
            _ => None,
        });
        let named = |foe| views::with_articles(&format!("with {}", views::name(content, foe)));
        let flight = if let Some(foe) = war {
            Some(format!("in the war {}", named(foe)))
        } else if let Some(foe) = crisis {
            Some(format!("in the crisis {}", named(foe)))
        } else if p.unrest >= 60 {
            Some("with the streets in uproar".to_owned())
        } else {
            None
        };
        // The deeper the anger, the more of it was about one person.
        let relief = (
            ((48 - c.approval) / 2).clamp(0, 14),
            ((p.unrest - 12) / 3).clamp(0, 12),
        );
        let mut f = Farewell {
            relief,
            flight,
            again,
        };
        if !f.excused() {
            f.relief = (relief.0 / 3, relief.1 / 3);
        }
        f
    }
    /// Who would take over the day after, if that can be said.
    pub fn next_leader(&self, content: &Content) -> Option<Prospect> {
        let me = &self.player;
        if self.crowned(content, me) {
            return None;
        }
        let was = &self.leader_of(me)?.name;
        let name = self.next_in_line(me, Arrival::Resignation, was)?;
        let p = self.polity(me);
        let role = if p.regime.competitive() {
            "The choice of the party"
        } else if p.succession >= SETTLED {
            "The agreed heir"
        } else {
            "Would hold the office while the ruling circle fights over it"
        };
        Some(Prospect {
            traits: self.traits_of(content, me, &name),
            role: role.into(),
            name,
        })
    }
    /// Who would take the crown today, and how surely.
    pub fn next_monarch(&self, content: &Content) -> Option<String> {
        let me = &self.player;
        let crown = self.crown(me).filter(|_| self.crowned(content, me))?;
        let age = self.year() - crown.heirs.first()?.born;
        let regent = if age < REGNAL_AGE {
            " and a regent governs for them"
        } else {
            ""
        };
        let reasons = self.succession_reasons(me);
        let safe: i32 = reasons.iter().map(|(_, v)| v).sum();
        Some(format!(
            "The first in line, aged {age}, takes the crown{regent}. {}% that the claim is disputed",
            100 - safe.clamp(5, 97)
        ))
    }
    pub(super) fn resign_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        exit: WayOut,
    ) -> Result<Quote, String> {
        if actor != &self.player {
            return Err("Other leaders decide for themselves.".into());
        }
        let l = self
            .leader_of(actor)
            .ok_or("Several people share power here; no one person can resign.")?;
        if l.came != Arrival::Opening && l.since.units() + SETTLING > self.day.units() {
            return Err(format!(
                "{} has only just taken office. Wait until {}.",
                l.name,
                spelled(CampaignDay::new(l.since.units() + SETTLING))
            ));
        }
        if self.ld().resigning.is_some() {
            return Err("Your resignation takes effect tomorrow.".into());
        }
        if self.struggle_of(actor).is_some() {
            return Err("A struggle for power is already under way.".into());
        }
        let p = self.polity(actor);
        let crowned = self.crowned(content, actor);
        let mut q = Quote::default();
        if exit == WayOut::Voters {
            if !p.regime.competitive() {
                return Err("Nobody asks the voters here.".into());
            }
            let next = self.countries[actor].next_election;
            if next.is_none_or(|d| d.units() <= self.day.units() + 45) {
                return Err("The voters decide soon in any case.".into());
            }
        }
        if crowned {
            let crown = self.crown(actor).expect("a crowned country");
            if crown.heirs.is_empty() {
                return Err("No heir is named yet, so nobody could take the crown.".into());
            }
            if crown.disputed_until.is_some() {
                return Err("Two claimants dispute the crown. It cannot be passed on now.".into());
            }
            q.lines.extend(self.next_monarch(content));
        } else if p.regime.competitive() || p.succession >= SETTLED {
            if let Some(next) = self.next_leader(content) {
                q.lines.push(format!(
                    "You go on as {}: {}",
                    next.name,
                    traits_said(&next.traits)
                ));
            }
            if exit == WayOut::Voters {
                q.lines
                    .push("Voters decide within 30 days, and may choose the opposition".into());
            }
        } else {
            q.lines.push(
                "No heir is agreed: the ruling circle fights over your place for 120 days".into(),
            );
        }
        let f = self.farewell(content);
        if f.relief.0 > 0 {
            q.lines
                .push(format!("+{} approval: the anger was about you", f.relief.0));
        }
        if f.relief.1 > 0 {
            q.lines.push(format!("−{} unrest for a year", f.relief.1));
        }
        if let Some(why) = &f.flight {
            q.lines.push(format!(
                "Leaving {why} looks like flight: −8 prestige, −8 legitimacy for a year"
            ));
        }
        if f.again {
            q.lines
                .push("The second resignation in four years: −6 legitimacy for a year".into());
        }
        q.lines
            .push("Half of your influence leaves with you".into());
        q.lines
            .push("Trust abroad and warm relations shrink by a third".into());
        q.lines
            .push("Half of what groups at home owe you, or hold against you, is forgotten".into());
        q.lines
            .extend(self.promises_left_behind(actor, f.excused()));
        q.lines.push(
            "Weaker ministers leave, and the loyalty of the others is halfway back to 40".into(),
        );
        Ok(q)
    }
    pub(super) fn resign(&mut self, content: &Content, exit: WayOut) -> Result<(), String> {
        let me = self.player.clone();
        let f = self.farewell(content);
        let old = self
            .leader_of(&me)
            .map_or(String::new(), |l| l.name.clone());
        if self.crowned(content, &me) {
            self.pass_crown(content, &me, "The monarch abdicates");
            self.succeed(content, &me, Arrival::Crown)?;
            // The crown passed on, but not by a death: another abdication would be the second.
            let past = self.ld_mut().past.iter_mut().rev();
            if let Some(l) = past.into_iter().find(|l| l.country == me) {
                l.left = Arrival::Resignation;
            }
        } else {
            self.succeed(content, &me, Arrival::Resignation)?;
        }
        self.shift_approval(&me, f.relief.0);
        if f.relief.1 > 0 {
            let topic = MemoryTopic::Unrest;
            self.group_remember(&me, topic, -f.relief.1, 365, "A leader who stepped down");
        }
        if f.flight.is_some() {
            let n = self.nation_mut(&me);
            n.prestige = (n.prestige - 8).max(0);
            self.group_remember(&me, MemoryTopic::Legitimacy, -8, 365, "A leader who fled");
        }
        if f.again {
            let why = "One leader after another";
            self.group_remember(&me, MemoryTopic::Legitimacy, -6, 365, why);
        }
        self.start_over(&me);
        if f.excused() {
            self.promises_half_forgotten(&me);
        }
        if exit == WayOut::Voters {
            self.call_early_election(&me);
        }
        let text = match f.flight {
            Some(why) => format!("{old} resigns {why}. Many call it flight."),
            None => format!("{old} resigns, and is thanked by some who had stopped listening."),
        };
        self.record_politics(&me, true, text);
        Ok(())
    }
    /// What was personal has to be earned again.
    fn start_over(&mut self, me: &CountryId) {
        let n = self.nation_mut(me);
        n.influence /= 2;
        // Fresh thanks and grudges about the farewell itself stay whole.
        let today = self.day;
        for m in &mut self.polity_mut(me).memories {
            let new =
                m.reason.starts_with("A leader who") || m.reason == "One leader after another";
            if !new && m.until > today && matches!(m.topic, MemoryTopic::Group(_)) {
                m.amount -= m.amount / 2;
            }
        }
        let others: Vec<CountryId> = self.st().nations.keys().cloned().collect();
        for o in others.iter().filter(|o| *o != me) {
            let warm = self.st().opinion(o, me);
            if warm > 0 {
                self.st_mut().shift_opinion(o, me, -(warm / 3));
            }
            let trust = self.trust(o, me);
            if trust > 0 {
                self.shift_trust(o, me, -(trust / 3));
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn campaign(player: &str) -> (Content, World) {
        let content = Content::grand_strategy_bundled().unwrap();
        let world = World::new(&content, CountryId(player.into()), 5).unwrap();
        (content, world)
    }
    #[test]
    fn a_monarch_sees_who_is_first_in_line() {
        let (c, mut w) = campaign("SAU");
        let me = w.player.clone();
        let heir = w.crown(&me).unwrap().heirs[0].clone();
        let text = w.next_monarch(&c).unwrap();
        assert!(
            text.contains(&format!("aged {}", w.year() - heir.born)),
            "{text}"
        );
        let order = StrategyAction::Leader(LeaderOrder::Resign {
            exit: WayOut::Succession,
        });
        let quote = w.strategy_quote(&c, &me, &order).unwrap();
        assert!(quote.lines.contains(&text));
        let year = w.year();
        let state = w.st_mut().charters.countries.get_mut(&me).unwrap();
        state.crown.as_mut().unwrap().heirs[0].born = year - 9;
        assert!(w.next_monarch(&c).unwrap().contains("a regent governs"));
        // Nobody inherits an elected office.
        assert_eq!(campaign("IND").1.next_monarch(&c), None);
    }
    fn go(w: &mut World, c: &Content, exit: WayOut) {
        let me = w.player.clone();
        let action = StrategyAction::Leader(LeaderOrder::Resign { exit });
        let q = w.strategy_quote(c, &me, &action).unwrap();
        assert!(q.lines.len() >= 4, "{:?}", q.lines);
        let action = Action::Strategy { action };
        w.issue(c, action.clone()).unwrap();
        assert!(w.issue(c, action).is_err());
        w.advance(c, DaySpan::new(1)).unwrap();
        w.validate(c).unwrap();
    }
    #[test]
    fn every_system_has_its_own_way_out() {
        for player in ["IND", "USA", "CHN", "SAU"] {
            let (c, mut w) = campaign(player);
            let me = w.player.clone();
            let old = w.leader_of(&me).unwrap().name.clone();
            let promised = w.next_leader(&c);
            go(&mut w, &c, WayOut::Succession);
            let new = w.leader_of(&me).unwrap();
            assert_ne!(new.name, old, "{player}");
            if let Some(p) = promised.filter(|_| w.struggle_of(&me).is_none()) {
                assert_eq!((&p.name, &p.traits), (&new.name, &new.traits));
            }
            assert_eq!(w.player, me);
        }
    }
    #[test]
    fn without_an_heir_the_circle_fights() {
        let (c, mut w) = campaign("CHN");
        let me = w.player.clone();
        w.polity_mut(&me).succession = 80;
        assert_eq!(w.next_leader(&c).unwrap().role, "The agreed heir");
        w.polity_mut(&me).succession = 20;
        assert!(w.next_leader(&c).unwrap().role.contains("fights over it"));
        go(&mut w, &c, WayOut::Succession);
        assert!(w.struggle_of(&me).is_some());
    }
    #[test]
    fn leaving_in_time_calms_people_and_leaving_a_crisis_does_not() {
        let (c, mut w) = campaign("FRA");
        let me = w.player.clone();
        w.countries.get_mut(&me).unwrap().approval = 24;
        w.polity_mut(&me).unrest = 40;
        assert_eq!(w.farewell(&c).relief, (12, 9));
        w.polity_mut(&me).unrest = 70;
        let f = w.farewell(&c);
        assert!(f.flight.is_some() && f.relief.0 < 12);
        // Whoever is well liked gains nothing by going.
        w.countries.get_mut(&me).unwrap().approval = 60;
        w.polity_mut(&me).unrest = 5;
        assert_eq!(w.farewell(&c).relief, (0, 0));
    }
    /// An election or a coup on the same day must not carry the letter over to the newcomer.
    #[test]
    fn a_newcomer_does_not_resign_for_the_one_before() {
        let (c, mut w) = campaign("CHN");
        let me = w.player.clone();
        let action = StrategyAction::Leader(LeaderOrder::Resign {
            exit: WayOut::Succession,
        });
        w.issue(&c, Action::Strategy { action }).unwrap();
        w.succeed(&c, &me, Arrival::Coup).unwrap();
        let new = w.leader_of(&me).unwrap().name.clone();
        w.advance(&c, DaySpan::new(2)).unwrap();
        assert_eq!(w.leader_of(&me).unwrap().name, new);
        assert!(w.past_leaders(&me).iter().all(|l| l.left == Arrival::Coup));
    }
    #[test]
    fn a_successor_starts_with_less() {
        let (c, mut w) = campaign("ZAF");
        let (me, them) = (w.player.clone(), CountryId("USA".into()));
        w.nation_mut(&me).influence = 8_000;
        w.shift_trust(&them, &me, 60);
        let before = (w.trust(&them, &me), w.st().opinion(&them, &me));
        go(&mut w, &c, WayOut::Voters);
        assert!((3_900..=4_300).contains(&w.nation(&me).influence));
        assert!(w.trust(&them, &me) < before.0);
        assert!(w.st().opinion(&them, &me) < before.1);
        let vote = w.countries[&me].next_election.unwrap();
        assert!(vote.units() <= w.day.units() + 30);
        // The second farewell within four years is worth little.
        w.countries.get_mut(&me).unwrap().approval = 24;
        let f = w.farewell(&c);
        assert!(f.again && f.relief.0 < 12);
    }
    fn give(w: &mut World, c: &Content, wanted: impl Fn(&PromiseOffer) -> bool) -> bool {
        let me = w.player.clone();
        let offers = w.promise_offers(c, &me);
        let Some(o) = offers.into_iter().find(|o| wanted(o)) else {
            return false;
        };
        w.promise_apply(c, &me, &o.to, &o.goal).unwrap();
        true
    }
    /// What the reasons lists say about broken promises.
    fn blame(w: &World) -> (i32, i32) {
        let me = &w.player;
        let broken = |text: &str| text.starts_with("Broke its word");
        let memories = w.polity(me).memories.iter();
        let moods = w.nation(me).modifiers.iter();
        (
            (memories.filter(|m| broken(&m.reason)))
                .map(|m| m.amount)
                .sum(),
            moods.filter(|m| broken(&m.source)).map(|m| m.amount).sum(),
        )
    }
    fn fall_due(w: &mut World, c: &Content) {
        let day = w.day;
        w.st_mut().promises.iter_mut().for_each(|p| p.due = day);
        w.promises_daily(c);
        assert!(w.st().promises.is_empty());
    }
    const HARD: fn(&PromiseOffer) -> bool =
        |o| o.to == PromiseTo::Voters && matches!(o.goal, PromiseGoal::Focus(_));
    const WING: fn(&PromiseOffer) -> bool = |o| matches!(o.to, PromiseTo::Wing(_));
    /// The word given at home counts half once its giver is gone, wherever and however people are
    /// ruled. Running away and resigning again excuse nothing.
    #[test]
    fn promises_are_half_forgotten_in_every_country_under_every_system() {
        let content = Content::grand_strategy_world().unwrap();
        let start = World::new(&content, CountryId("MLT".into()), 9).unwrap();
        let codes: Vec<&CountryId> = content.countries.iter().map(|c| &c.id).collect();
        let check = |id: &CountryId| -> usize {
            let mut w = start.clone();
            w.player = id.clone();
            let mut wings = 0;
            for regime in [
                Regime::Military,
                Regime::Parliamentary,
                Regime::SingleParty,
                Regime::Presidential,
                Regime::Personalist,
                Regime::SemiPresidential,
                Regime::Theocracy,
                Regime::AbsoluteMonarchy,
            ] {
                let at = format!("{} under {}", id.0, regime.label());
                let country = w.countries.get_mut(id).unwrap();
                country.constitution.as_mut().unwrap().regime = regime.clone();
                w.conform_regime(&content, id, regime.clone());
                w.succeed(&content, id, Arrival::Coup).unwrap();
                if w.crowned(&content, id) && w.crown(id).unwrap().heirs.is_empty() {
                    continue;
                }
                w.ld_mut().past.clear();
                w.st_mut().wars.clear();
                w.st_mut().statecraft.crises.clear();
                w.polity_mut(id).unrest = 10;
                w.polity_mut(id).memories.clear();
                w.nation_mut(id).modifiers.clear();
                w.st_mut().promises.clear();
                assert!(give(&mut w, &content, HARD), "{at}");
                let wing = give(&mut w, &content, WING);
                wings += usize::from(wing);
                let order = StrategyAction::Leader(LeaderOrder::Resign {
                    exit: WayOut::Succession,
                });
                for (excused, unrest) in [(true, 10), (false, 70)] {
                    let mut w = w.clone();
                    w.day = CampaignDay::new(w.day.units() + 200);
                    w.polity_mut(id).unrest = unrest;
                    assert_eq!(w.farewell(&content).excused(), excused, "{at}");
                    let q = w.strategy_quote(&content, id, &order).unwrap();
                    let how = if excused { "half" } else { "in full" };
                    let how = format!(" {how} for your successor");
                    let said = |l: &String| l.contains("at home") && l.ends_with(&how);
                    assert!(q.lines.iter().any(said), "{at}: {:?}", q.lines);
                    w.resign(&content, WayOut::Succession).unwrap();
                    let open = w.promises_of(id);
                    assert_eq!(open.len(), 1 + usize::from(wing), "{at}");
                    assert!(open.iter().all(|p| p.inherited == excused), "{at}");
                    fall_due(&mut w, &content);
                    let trust = if wing { -2 } else { 0 } - 8;
                    let loyalty = match wing && !regime.competitive() {
                        true => -8,
                        false => 0,
                    };
                    let whole = (trust + loyalty, -2);
                    let due = if excused {
                        (whole.0 / 2, whole.1 / 2)
                    } else {
                        whole
                    };
                    assert_eq!(blame(&w), due, "{at}, excused: {excused}");
                }
            }
            wings
        };
        let wings: usize = std::thread::scope(|s| {
            let parts: Vec<_> = (0..4)
                .map(|n| {
                    let (check, codes) = (&check, &codes);
                    s.spawn(move || {
                        codes
                            .iter()
                            .skip(n)
                            .step_by(4)
                            .map(|id| check(id))
                            .sum::<usize>()
                    })
                })
                .collect();
            parts.into_iter().map(|p| p.join().unwrap()).sum::<usize>()
        });
        assert!(wings > 500, "{wings} wings were promised something");
    }
    #[test]
    fn old_grudges_fade_and_allies_hold_the_country_to_its_word() {
        for player in ["TUR", "FRA"] {
            let (c, mut w) = campaign(player);
            let me = w.player.clone();
            w.polity_mut(&me).unrest = 10;
            assert!(give(&mut w, &c, HARD));
            fall_due(&mut w, &c);
            assert_eq!(blame(&w), (-8, -2));
            let to_ally = |o: &PromiseOffer| matches!(o.to, PromiseTo::Ally(_));
            assert!(give(&mut w, &c, to_ally), "{player}");
            let order = StrategyAction::Leader(LeaderOrder::Resign {
                exit: WayOut::Succession,
            });
            let q = w.strategy_quote(&c, &me, &order).unwrap();
            for line in [
                "Your open promise to allies still binds the country in full",
                "Half of the anger over broken promises leaves with you",
            ] {
                assert!(q.lines.iter().any(|l| l == line), "{:?}", q.lines);
            }
            go(&mut w, &c, WayOut::Succession);
            assert_eq!(blame(&w), (-4, -1));
            assert!(!w.promises_of(&me)[0].inherited);
            // Nothing is said about promises where nobody gave any.
            let (c, w) = campaign(player);
            let q = w.strategy_quote(&c, &w.player, &order).unwrap();
            assert!(q.lines.iter().all(|l| !l.contains("promise")));
        }
    }
    #[test]
    fn inherited_promises_are_saved_and_old_saves_still_load() {
        let (c, mut w) = campaign("IND");
        assert!(give(&mut w, &c, HARD));
        let old = serde_json::to_string(&w).unwrap();
        assert!(!old.contains("inherited"));
        go(&mut w, &c, WayOut::Succession);
        assert!(w.promises_of(&w.player)[0].inherited);
        let bytes = serde_json::to_string(&w).unwrap();
        let mut again: World = serde_json::from_str(&bytes).unwrap();
        assert_eq!(again, w);
        w.advance(&c, DaySpan::new(20)).unwrap();
        again.advance(&c, DaySpan::new(20)).unwrap();
        assert_eq!(again, w);
    }
}
