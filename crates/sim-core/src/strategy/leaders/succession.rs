//! Illness, death, and who comes next under each system of rule.
use super::*;
use crate::{ExecutiveBodyKind, executive_identity::ExecutiveHolder};

/// Days a struggle for power lasts.
const STRUGGLE_DAYS: u32 = 120;
const STRUGGLE: &str = "A struggle for power";
/// A closed system whose succession is at least this settled has an heir.
pub const SETTLED: i32 = 60;

impl World {
    /// Give every government the campaign opened with its leader. Also fills in saves from
    /// before leaders were kept.
    pub(crate) fn open_leaders(&mut self, content: &Content) {
        if self.strategy.is_none() {
            return;
        }
        let ids: Vec<CountryId> = self.st().nations.keys().cloned().collect();
        for id in ids {
            self.meet_leader(content, &id);
        }
    }
    /// Record the present head of government as they stand.
    fn meet_leader(&mut self, content: &Content, id: &CountryId) {
        let c = &self.countries[id];
        let mut name = person_of(&c.executive).to_owned();
        let mut came = Arrival::Opening;
        let collective = c.government_number == GovernmentId(1)
            && matches!(
                c.executive_identity.as_ref().map(|e| &e.holder),
                Some(ExecutiveHolder::Collective { .. } | ExecutiveHolder::Vacant)
            );
        let government = c.government_number;
        let holder_since = c.executive_identity.as_ref().map(|e| e.holder_since);
        if collective || name == "Collective leadership" || name.is_empty() {
            // Nobody holds the office. Whoever leads the strongest group speaks for the rest.
            let Some(speaker) = self.next_in_line(id, Arrival::Circle, "") else {
                return;
            };
            self.move_up(id, &speaker);
            (name, came) = (speaker, Arrival::Circle);
        }
        let since = holder_since.unwrap_or(CampaignDay::new(0)).min(self.day);
        let leader = self.person(content, id, &name, government, came);
        self.ld_mut()
            .leaders
            .insert(id.clone(), Leader { since, ..leader });
    }
    fn person(
        &self,
        content: &Content,
        id: &CountryId,
        name: &str,
        government: GovernmentId,
        came: Arrival,
    ) -> Leader {
        let (mut born, mut age_known) = self.birth_of(id, name, came == Arrival::Opening);
        if self.crowned(content, id)
            && let Some(c) = self.crown(id)
        {
            (born, age_known) = (c.born, true);
        }
        Leader {
            name: name.into(),
            born,
            age_known,
            since: self.day,
            government,
            traits: self.traits_of(content, id, name),
            came,
            warm_to: None,
            wary_of: None,
            illness: None,
        }
    }
    /// Called with the other offices of a country every day, before a government is formed.
    pub(crate) fn leaders_daily(
        &mut self,
        content: &Content,
        id: &CountryId,
    ) -> Result<(), String> {
        if self.strategy.is_none() || !self.st().nations.contains_key(id) {
            return Ok(());
        }
        if self.leader_of(id).is_none() {
            self.meet_leader(content, id);
        }
        if id == &self.player
            && let Some(exit) = self.ld_mut().resigning.take()
        {
            return self.resign(content, exit);
        }
        if id == &self.player {
            self.raise_old_deeds(content);
        }
        self.settle_struggle(content, id)?;
        let Some(l) = self.leader_of(id).cloned() else {
            return Ok(());
        };
        if self.crowned(content, id) {
            let crown = self.crown(id).expect("a crowned country");
            if crown.since > l.since {
                self.succeed(content, id, Arrival::Crown)?;
            }
            return Ok(());
        }
        if let Some(i) = &l.illness {
            if i.until <= self.day {
                self.end_illness(content, id, &l)?;
            }
            return Ok(());
        }
        if self.day.units() % 30 != 17 {
            return Ok(());
        }
        let risk = mortality(self.year() - l.born);
        let draw = self.roll(&format!("life:{}", id.0), 24_000);
        if draw < risk {
            self.succeed(content, id, Arrival::Death)?;
        } else if draw < 3 * risk {
            self.fall_ill(content, id, &l);
        }
        Ok(())
    }
    fn fall_ill(&mut self, content: &Content, id: &CountryId, l: &Leader) {
        let until = self.day.units() + 60 + self.roll(&format!("illness:{}", id.0), 150) as u32;
        let since = self.day;
        self.ld_mut().leaders.get_mut(id).expect("leader").illness = Some(Illness {
            since,
            until: CampaignDay::new(until),
        });
        let open = self.open_press(id);
        let place = views::name(content, id);
        let heir = self.polity(id).succession >= SETTLED;
        let own = match (open, heir) {
            (true, _) => format!(
                "{} is taken to hospital. Doctors speak of a serious illness; deputies chair the meetings.",
                l.name
            ),
            (false, true) => format!(
                "{} is gravely ill. The country is told nothing, and the chosen heir begins to sign the papers.",
                l.name
            ),
            (false, false) => format!(
                "{} is gravely ill and no heir is agreed. The ruling circle starts to count its friends. Settle the succession while there is time.",
                l.name
            ),
        };
        self.record_politics(id, true, own);
        if self.follows(content, id) {
            let text = if open {
                format!("{} of {place} is seriously ill.", l.name)
            } else {
                format!(
                    "Rumours say {} of {place} is ill. The government denies it.",
                    l.name
                )
            };
            self.world_politics(id, &text);
        }
    }
    pub(in crate::strategy) fn open_press(&self, id: &CountryId) -> bool {
        matches!(
            self.polity(id).law(LawCategory::Speech),
            Statute::FreePress | Statute::OpenRecords
        )
    }
    fn end_illness(&mut self, content: &Content, id: &CountryId, l: &Leader) -> Result<(), String> {
        let age = self.year() - l.born;
        let elected = self.polity(id).regime.competitive();
        let draw = self.roll(&format!("outcome:{}", id.0), 100);
        // The old recover less often; elected leaders step down where others hold on.
        let dies = (15 + (age - 55).max(0)).min(55) + if elected { 0 } else { 8 };
        let leaves = if elected { 28 } else { 5 };
        if draw < dies {
            return self.succeed(content, id, Arrival::Death);
        }
        if draw < dies + leaves {
            return self.succeed(content, id, Arrival::Illness);
        }
        self.ld_mut().leaders.get_mut(id).expect("leader").illness = None;
        self.record_politics(id, false, format!("{} is back at work.", l.name));
        Ok(())
    }
    /// The office changes hands without an election.
    pub(in crate::strategy) fn succeed(
        &mut self,
        content: &Content,
        id: &CountryId,
        why: Arrival,
    ) -> Result<(), String> {
        let elected = self.polity(id).regime.competitive();
        let old = self
            .leader_of(id)
            .map(|l| l.name.clone())
            .unwrap_or_default();
        let settled = self.polity(id).succession >= SETTLED;
        let contested = !elected
            && !settled
            && matches!(
                why,
                Arrival::Death | Arrival::Illness | Arrival::Resignation
            )
            && self.open_struggle(id, &old);
        let heir = contested.then(|| self.ld().struggles[id].claimants[0].name.clone());
        self.new_mandate(content, id)?;
        if elected {
            // The party chooses; its partners and its bills stay.
            let day = self.day;
            let number = self.countries[id].government_number;
            let p = self.polity_mut(id);
            p.government = number;
            p.office_since = day;
            p.next_reshuffle = day;
        }
        self.welcome(content, id, why, heir);
        let new = self
            .leader_of(id)
            .map(|l| l.name.clone())
            .unwrap_or_default();
        let gone = match why {
            Arrival::Death => format!("{old} has died in office."),
            Arrival::Illness => format!("{old} is too ill to go on and steps down."),
            Arrival::Resignation => format!("{old} steps down."),
            Arrival::Crown => format!("The crown has passed from {old} to {new}."),
            _ => format!("{old} has left office."),
        };
        let next = if contested {
            let s = &self.ld().struggles[id];
            let names: Vec<String> = s.claimants.iter().map(|c| c.name.clone()).collect();
            format!(
                "No heir was agreed: {} all want the place. {new} holds it for now.",
                statecraft::and_list(&names)
            )
        } else if why == Arrival::Crown {
            String::new()
        } else if elected {
            let party = self.countries[id].ruling_party.clone();
            let party = self.party_name(content, id, &party);
            format!("{party} chooses {new} to finish the term.")
        } else {
            format!("{new}, the chosen heir, takes over the same day.")
        };
        if elected && why == Arrival::Death {
            self.group_remember(id, MemoryTopic::Legitimacy, 5, 200, "A country in mourning");
        }
        let text = format!("{gone} {next}").trim_end().to_owned();
        self.record_politics(id, true, text.clone());
        if self.follows(content, id) {
            let place = views::name(content, id);
            self.world_politics(id, &format!("{place}: {text}"));
        }
        Ok(())
    }
    /// A new government number with an unnamed head, by the rules of the present system.
    fn new_mandate(&mut self, content: &Content, id: &CountryId) -> Result<(), String> {
        let elected = self.polity(id).regime.competitive();
        let day = self.day;
        let party = self.countries[id].ruling_party.clone();
        let title = self.party_name(content, id, &party);
        let c = &mut **self.countries.get_mut(id).expect("country");
        let next = c
            .government_number
            .checked_add(1)
            .ok_or("Government identity exhausted")?;
        c.government_number = next;
        let (label, kind, party) = if elected {
            (
                format!("{title} cabinet {next}"),
                ExecutiveBodyKind::Cabinet,
                Some(party),
            )
        } else {
            (
                format!("Generated leadership council {next}"),
                ExecutiveBodyKind::LeadershipCouncil,
                None,
            )
        };
        c.replace_generated_executive(content, label, kind, party, None, day)
    }
    /// Follow a change of government made by an election, a coup or the ruling circle.
    pub(crate) fn leaders_follow(&mut self, content: &Content, id: &CountryId) {
        if self.strategy.is_none() {
            return;
        }
        let Some(l) = self.leader_of(id) else {
            // A country that opened under a collective gets a face with its next government.
            if self.st().nations.contains_key(id)
                && self.countries[id].government_number > GovernmentId(1)
            {
                self.welcome(content, id, self.arrival(id), None);
            }
            return;
        };
        if l.government == self.countries[id].government_number {
            return;
        }
        let mut came = self.arrival(id);
        if came == Arrival::Circle && self.crowned(content, id) {
            self.pass_crown(content, id, "The family council sets the monarch aside");
            came = Arrival::Crown;
        }
        self.welcome(content, id, came, None);
    }
    /// Backing below which the ruling circle replaces the leader this month. Every point
    /// missing to 40 adds 3% to the risk, so that angry circles do not all act on one day.
    pub(crate) fn circle_patience(&self, id: &CountryId) -> i32 {
        if self.strategy.is_none() || self.ld().dropped.contains(id) {
            return 40;
        }
        40 - self.roll(&format!("circle:{}", id.0), 100) / 3
    }
    /// The ruling circle has decided: whoever leads now goes at the next monthly review.
    pub(in crate::strategy) fn drop_leader(&mut self, id: &CountryId) {
        let c = &mut **self.countries.get_mut(id).expect("country");
        c.elite_support = c.elite_support.min(35);
        let dropped = &mut self.ld_mut().dropped;
        if !dropped.contains(id) {
            dropped.push(id.clone());
        }
    }
    fn arrival(&self, id: &CountryId) -> Arrival {
        let p = self.polity(id);
        match p.transition.as_ref().map(|t| t.cause) {
            Some(TransitionCause::Coup) => Arrival::Coup,
            Some(TransitionCause::Revolution) => Arrival::Revolution,
            Some(TransitionCause::Settlement) => Arrival::Settlement,
            None if p.regime.competitive() => Arrival::Election,
            None => Arrival::Circle,
        }
    }
    /// Seat a named person at the head of the government that has just been formed.
    pub(in crate::strategy) fn welcome(
        &mut self,
        content: &Content,
        id: &CountryId,
        came: Arrival,
        heir: Option<String>,
    ) {
        let elect = roster::president_elect(id, self.countries[id].government_number.0).is_some();
        let came = if elect { Arrival::Election } else { came };
        self.ld_mut().dropped.retain(|d| d != id);
        let old = self.ld_mut().leaders.remove(id);
        let was = old.as_ref().map(|l| l.name.clone()).unwrap_or_default();
        let number = self.countries[id].government_number;
        let name = heir
            .or_else(|| self.next_in_line(id, came, &was))
            .unwrap_or_else(|| person_of(&self.countries[id].executive).to_owned());
        let c = &mut **self.countries.get_mut(id).expect("country");
        c.name_executive(&name);
        self.move_up(id, &name);
        let mut leader = self.person(content, id, &name, number, came);
        if was != name {
            // A letter of resignation is about the person who wrote it, not the next one.
            if id == &self.player {
                self.ld_mut().resigning = None;
            }
            self.deeds_pass_on(id);
            self.take_sides(content, id, &mut leader);
        } else if let Some(l) = &old {
            leader.since = l.since;
        }
        if let Some(l) = old.filter(|l| l.name != name) {
            let until = self.day;
            let past = &mut self.ld_mut().past;
            past.push(PastLeader {
                country: id.clone(),
                name: l.name,
                since: l.since,
                until,
                left: came,
                traits: l.traits,
            });
            if past.len() > PAST {
                past.remove(0);
            }
        }
        for (other, by) in [(&leader.warm_to, 8), (&leader.wary_of, -8)] {
            if let Some(other) = other {
                self.st_mut().shift_opinion(id, other, by);
            }
        }
        self.introduce(content, id, &leader);
        self.ld_mut().leaders.insert(id.clone(), leader);
    }
    /// Which of the people already on the stage takes the office.
    pub(super) fn next_in_line(&self, id: &CountryId, came: Arrival, was: &str) -> Option<String> {
        let c = &self.countries[id];
        if roster::president_elect(id, c.government_number.0).is_some() || came == Arrival::Crown {
            return None;
        }
        let p = self.polity(id);
        if matches!(came, Arrival::Coup | Arrival::Revolution)
            && let Some(t) = &p.transition
        {
            return Some(p.group(t.leader).leader.name.clone());
        }
        let own = self.own_party(id)?;
        let mut line = vec![];
        if p.regime.competitive() {
            line.push(own.chair.clone());
        }
        let mut wings: Vec<&Faction> = own.factions.iter().collect();
        wings.sort_by_key(|f| (std::cmp::Reverse(f.weight), f.wing));
        line.extend(wings.into_iter().map(|f| f.leader.clone()));
        line.into_iter().find(|n| n != was)
    }
    /// The new leader takes the chair of the party; others step into the places left behind.
    fn move_up(&mut self, id: &CountryId, name: &str) {
        let day = self.day;
        let ruling = self.countries[id].ruling_party.clone();
        let key = |what: &str| format!("{what}:{}", day.units());
        let led = GroupKind::ALL
            .iter()
            .copied()
            .find(|k| self.polity(id).group(*k).leader.name == name);
        if let Some(kind) = led {
            let next = self.fresh_leader(id, kind);
            self.polity_mut(id).group_mut(kind).leader = next;
        }
        if let Some(x) = self.polity_mut(id).party_mut(&ruling) {
            for f in x.factions.iter_mut().filter(|f| f.leader == name) {
                f.leader = politics::invented(id, &key(f.wing.label()));
            }
            if x.chair != name {
                x.chair = name.into();
                x.chair_since = day;
            }
        }
    }
    /// New leaders rethink old friendships and quarrels, some more than others.
    fn take_sides(&self, content: &Content, id: &CountryId, l: &mut Leader) {
        use LeaderTrait::*;
        let has = |t: LeaderTrait| l.traits.contains(&t);
        let opening = 14
            + if has(Dealmaker) { 14 } else { 0 }
            + if has(Forgiving) { 16 } else { 0 }
            + if has(Cautious) { 6 } else { 0 };
        let closing = 10
            + if has(Proud) { 10 } else { 0 }
            + if has(Suspicious) { 14 } else { 0 }
            + if has(Bold) { 8 } else { 0 }
            + if has(Principled) { 6 } else { 0 };
        let (mut warm, mut wary) = (None, None);
        let rules = content.strategy.as_ref().expect("strategy rules");
        for other in self.st().nations.keys().filter(|o| *o != id) {
            let matters = other == &self.player
                || rules.adjacent(id, other)
                || !is_world_power(&other.0) && rules.neighbourhood(id, other);
            if !matters || self.st().at_war(id, other) {
                continue;
            }
            let opinion = self.st().opinion(id, other);
            let draw = self.roll(&format!("outlook:{}:{}", id.0, other.0), 100);
            if opinion <= -12 && draw < opening && warm.is_none() {
                warm = Some(other.clone());
            } else if opinion >= 15 && draw < closing && wary.is_none() {
                wary = Some(other.clone());
            }
        }
        l.warm_to = warm;
        l.wary_of = wary;
    }
    /// Tell the player who this is, if the country concerns them.
    fn introduce(&mut self, content: &Content, id: &CountryId, l: &Leader) {
        let said = traits_said(&l.traits);
        if id == &self.player {
            let text = format!("{} now leads your government: {said}.", l.name);
            self.record_politics(id, false, text);
            return;
        }
        let player = self.player.clone();
        let warm = l.warm_to.as_ref() == Some(&player);
        let wary = l.wary_of.as_ref() == Some(&player);
        if !warm && !wary && !self.follows(content, id) {
            return;
        }
        let place = views::name(content, id);
        let mut text = format!(
            "World news: {place} is now led by {}, said to be {said}.",
            l.name
        );
        if warm {
            text += " They want a fresh start with your country.";
        }
        if wary {
            text += " They have little time for your country.";
        }
        self.event(&player, warm || wary, text);
    }

    // ---- A struggle for power ------------------------------------------------

    fn open_struggle(&mut self, id: &CountryId, was: &str) -> bool {
        let Some(own) = self.own_party(id) else {
            return false;
        };
        let mut claimants: Vec<Claimant> = own
            .factions
            .iter()
            .filter(|f| f.leader != was && f.weight >= 10)
            .map(|f| Claimant {
                name: f.leader.clone(),
                wing: f.wing,
                force: f.weight + f.mood / 5,
            })
            .collect();
        claimants.sort_by_key(|c| (std::cmp::Reverse(c.force), c.wing));
        if claimants.len() < 2 {
            return false;
        }
        let since = self.day;
        self.ld_mut().struggles.insert(
            id.clone(),
            Struggle {
                since,
                until: CampaignDay::new(since.units() + STRUGGLE_DAYS),
                claimants,
                backed: None,
            },
        );
        self.group_remember(id, MemoryTopic::Unrest, 14, STRUGGLE_DAYS + 30, STRUGGLE);
        self.group_remember(id, MemoryTopic::Loyalty, -12, STRUGGLE_DAYS + 30, STRUGGLE);
        true
    }
    /// Chance of each claimant in percent, in their order.
    pub fn struggle_odds(&self, id: &CountryId) -> Vec<i32> {
        let Some(s) = self.struggle_of(id) else {
            return vec![];
        };
        let total: i32 = (0..s.claimants.len()).map(|i| s.weight(i)).sum();
        (0..s.claimants.len())
            .map(|i| s.weight(i) * 100 / total.max(1))
            .collect()
    }
    fn settle_struggle(&mut self, content: &Content, id: &CountryId) -> Result<(), String> {
        let Some(s) = self.struggle_of(id).cloned() else {
            return Ok(());
        };
        let holder = self
            .leader_of(id)
            .map(|l| l.name.clone())
            .unwrap_or_default();
        // A coup, a new constitution or a second death ends the contest.
        if holder != s.claimants[0].name || self.polity(id).regime.competitive() {
            self.ld_mut().struggles.remove(id);
            return Ok(());
        }
        if s.until > self.day {
            return Ok(());
        }
        self.ld_mut().struggles.remove(id);
        let total: i32 = (0..s.claimants.len()).map(|i| s.weight(i)).sum();
        let mut at = self.roll(&format!("struggle:{}", id.0), total);
        let winner = (0..s.claimants.len())
            .find(|i| {
                at -= s.weight(*i);
                at < 0
            })
            .unwrap_or(0);
        self.group_remember(id, MemoryTopic::Unrest, 0, 1, STRUGGLE);
        self.group_remember(id, MemoryTopic::Loyalty, 0, 1, STRUGGLE);
        let name = s.claimants[winner].name.clone();
        let place = views::name(content, id);
        // The one who wins is at least agreed upon.
        self.polity_mut(id).succession = SETTLED;
        let text = if winner == 0 {
            format!("{name} has seen off the rivals and keeps the leadership.")
        } else {
            self.new_mandate(content, id)?;
            // The contest has been fought already: nobody disputes this change again.
            let (day, number) = (self.day, self.countries[id].government_number);
            let p = self.polity_mut(id);
            p.government = number;
            p.office_since = day;
            p.next_reshuffle = day;
            self.welcome(content, id, Arrival::Struggle, Some(name.clone()));
            format!("{name} has won the struggle for power and pushes {holder} aside.")
        };
        let bitter = s
            .claimants
            .iter()
            .enumerate()
            .find(|(i, c)| *i != winner && c.wing == Wing::OldGuard && c.force >= 25);
        let mut text = text;
        if let Some((_, c)) = bitter
            && self.polity(id).loyalty < 50
            && self.polity(id).plot_since.is_none()
        {
            let day = self.day;
            self.polity_mut(id).plot_since = Some(day);
            text += &format!(
                " {} has not accepted it and still has friends in uniform.",
                c.name
            );
        }
        self.record_politics(id, true, text.clone());
        if self.follows(content, id) {
            self.world_politics(id, &format!("{place}: {text}"));
        }
        Ok(())
    }

    // ---- Orders --------------------------------------------------------------

    pub(in crate::strategy) fn leader_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &LeaderOrder,
    ) -> Result<Quote, String> {
        let mut q = Quote::default();
        match order {
            LeaderOrder::Resign { exit } => return self.resign_terms(content, actor, *exit),
            LeaderOrder::Back { claimant } => {
                let s = self
                    .struggle_of(actor)
                    .ok_or("Nobody is fighting over the leadership.")?;
                let c = s.claimants.get(*claimant).ok_or("Unknown claimant.")?;
                if s.backed.is_some() {
                    return Err("You have taken a side already.".into());
                }
                let total: i32 = (0..s.claimants.len()).map(|i| s.weight(i)).sum();
                let (own, all) = (s.weight(*claimant), total.max(1));
                q.influence = BACKING_COST;
                q.lines.push(format!(
                    "{}'s chances: {}% to {}%",
                    c.name,
                    own * 100 / all,
                    (own + BACKING_FORCE) * 100 / (all + BACKING_FORCE)
                ));
                q.lines.push(format!("Decided on {}", spelled(s.until)));
                q.lines
                    .push("You cannot change sides, and the losers will remember".into());
            }
        }
        Ok(q)
    }
    pub(in crate::strategy) fn leader_apply(
        &mut self,
        id: &CountryId,
        order: &LeaderOrder,
    ) -> Result<(), String> {
        match order {
            LeaderOrder::Resign { exit } => {
                self.ld_mut().resigning = Some(*exit);
                let who = self.leader_of(id).map_or("", |l| &l.name);
                let text = format!("{who} announces their resignation. It takes effect tomorrow.");
                self.record_politics(id, true, text);
            }
            LeaderOrder::Back { claimant } => {
                let s = self
                    .ld_mut()
                    .struggles
                    .get_mut(id)
                    .ok_or("Nobody is fighting over the leadership.")?;
                s.backed = Some(*claimant);
                let c = s.claimants[*claimant].clone();
                let ruling = self.countries[id].ruling_party.clone();
                if let Some(x) = self.polity_mut(id).party_mut(&ruling) {
                    for f in &mut x.factions {
                        let by = if f.wing == c.wing { 15 } else { -10 };
                        f.mood = (f.mood + by).clamp(0, 100);
                    }
                }
                self.record_politics(
                    id,
                    false,
                    format!(
                        "The machinery of government quietly lines up behind {}.",
                        c.name
                    ),
                );
            }
        }
        Ok(())
    }
}
impl Struggle {
    /// What one claimant can bring to bear; holding the office helps.
    fn weight(&self, i: usize) -> i32 {
        self.claimants[i].force
            + if i == 0 { 10 } else { 0 }
            + if self.backed == Some(i) {
                BACKING_FORCE
            } else {
                0
            }
    }
}
impl Country {
    /// Put a name to a government formed in play. The label keeps its form.
    pub(crate) fn name_executive(&mut self, who: &str) {
        let Some(prefix) = PREFIXES.iter().find(|p| self.executive.starts_with(**p)) else {
            return;
        };
        let label = format!("{prefix}{who}");
        if let Some(state) = &mut self.executive_identity
            && let ExecutiveHolder::Collective { body } = &state.holder
            && let Some(body) = state.bodies.get_mut(body)
        {
            body.name.clone_from(&label);
        }
        self.executive = label;
    }
}
