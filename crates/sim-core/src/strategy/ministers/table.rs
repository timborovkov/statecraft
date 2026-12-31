//! Who sits at the table, how they feel about it, and what a dismissal costs.
use super::*;

/// Whole influence points to put somebody new into a filled and an empty post.
const DISMISSAL: i32 = 10;
const APPOINTMENT: i32 = 3;
/// Points another minister of the same wing loses when one of theirs is thrown out.
const SOLIDARITY: i32 = 10;
/// Countries have two stocks of names, one of politicians and one of envoys. With both, a
/// table of seven, their applicants and the leaders of parties need not share a first name.
fn minister_name(id: &CountryId, key: &str) -> String {
    let h = crate::stable_hash(format!("minister:stock:{key}").as_bytes());
    if (h ^ (h >> 31)).is_multiple_of(2) {
        invented(id, key)
    } else {
        statecraft::invented_name(&id.0, key)
    }
}

impl World {
    pub fn cabinet_table(&self) -> Option<&Table> {
        self.strategy.as_ref()?.cabinets.get(&self.player)
    }
    pub fn minister(&self, post: Post) -> Option<&Minister> {
        Some(self.cabinet_table()?.minister(post))
    }
    pub(super) fn table_mut(&mut self) -> &mut Table {
        let me = self.player.clone();
        self.st_mut().cabinets.get_mut(&me).expect("a cabinet")
    }
    /// The three people who could take a post today.
    pub fn candidates(&self, post: Post) -> Vec<Candidate> {
        let Some(t) = self.cabinet_table() else {
            return vec![];
        };
        let known: Vec<String> = t.ministers.iter().map(|m| m.name.clone()).collect();
        self.applicants(post, t.turn, &known, &t.minister(post).name)
    }
    /// One who knows the field and wants yours, one who owes you everything, and one the
    /// least contented wing would thank you for.
    fn applicants(&self, post: Post, turn: u32, known: &[String], now: &str) -> Vec<Candidate> {
        let id = &self.player;
        let factions = self.own_party(id).map(|p| p.factions.clone());
        let factions = factions.unwrap_or_default();
        let by = |least: bool| {
            let f = if least {
                factions.iter().min_by_key(|f| f.mood)
            } else {
                factions.iter().max_by_key(|f| f.weight)
            };
            f.map_or(Wing::Centre, |f| f.wing)
        };
        let mut near = known.to_vec();
        near.extend(self.leader_of(id).map(|l| l.name.clone()));
        // Those who lead parties and wings are easily confused with ministers as well.
        let mut around = vec![];
        // Read together: those who apply and whoever holds the post now, or a new cabinet.
        let mut page = if now.is_empty() {
            near.clone()
        } else {
            vec![now.to_owned()]
        };
        for p in self.politics_of(id).iter().flat_map(|p| &p.parties) {
            around.push(p.chair.clone());
            around.extend(p.factions.iter().map(|f| f.leader.clone()));
        }
        ["expert", "friend", "wing"]
            .iter()
            .map(|kind| {
                let key = format!("minister:{}:{turn}:{kind}", post.label());
                let name = self.unlike(&key, &page, &near, &around);
                near.push(name.clone());
                if !now.is_empty() {
                    page.push(name.clone());
                }
                let draw =
                    |what: &str, low: i32, span: i32| low + self.person_draw(id, &key, what, span);
                let (skill, loyalty, ambition, wing, note) = match *kind {
                    "expert" => (
                        draw("skill", 72, 20),
                        draw("loyalty", 40, 14),
                        draw("ambition", 62, 32),
                        by(false),
                        "Knows the field and wants your job one day",
                    ),
                    "friend" => (
                        draw("skill", 26, 20),
                        draw("loyalty", 76, 18),
                        draw("ambition", 10, 25),
                        by(false),
                        "An old friend who owes you everything",
                    ),
                    _ => (
                        draw("skill", 46, 20),
                        draw("loyalty", 52, 16),
                        draw("ambition", 35, 30),
                        by(true),
                        "The choice of the least contented wing",
                    ),
                };
                Candidate {
                    name,
                    skill,
                    loyalty,
                    ambition,
                    wing,
                    note,
                }
            })
            .collect()
    }
    /// A name nobody could confuse with the others: those read together with it, the rest of
    /// the table, and the leaders of parties and wings. Where a country has too few names,
    /// somebody shares one with the last of these first.
    fn unlike(&self, key: &str, page: &[String], near: &[String], around: &[String]) -> String {
        let tries = |n: u32| match n {
            0 => minister_name(&self.player, key),
            n => minister_name(&self.player, &format!("{key}:{n}")),
        };
        let kin = |n: &str, from: &[String]| {
            let shared = |t: &String| t.split(' ').any(|w| n.split(' ').any(|x| x == w));
            from.iter().any(shared)
        };
        let known = |n: &String| near.contains(n) || around.contains(n);
        let first = |n: &str| n.split(' ').next().unwrap_or_default().to_owned();
        let same = |n: &str, from: &[String]| from.iter().any(|t| first(t) == first(n));
        // Nobody new carries the name of somebody who sits at the table or has left it.
        let table = self.cabinet_table();
        let met = |n: &String| {
            table.is_some_and(|t| {
                t.ministers.iter().any(|m| &m.name == n) || t.former.iter().any(|f| &f.name == n)
            })
        };
        let find = |ok: &dyn Fn(&String) -> bool| {
            let mut names = (0..120).map(tries).filter(|n| !met(n));
            names.find(|n| ok(n))
        };
        find(&|n| !kin(n, near) && !kin(n, around))
            .or_else(|| find(&|n| !kin(n, near) && !known(n)))
            .or_else(|| find(&|n| !same(n, near) && !known(n)))
            .or_else(|| find(&|n| !same(n, page) && !known(n)))
            .or_else(|| find(&|n| !known(n)))
            .unwrap_or_else(|| tries(0))
    }
    fn seat(&self, post: Post, c: Candidate) -> Minister {
        Minister {
            post,
            name: c.name,
            skill: c.skill,
            loyalty: c.loyalty,
            ambition: c.ambition,
            wing: c.wing,
            since: self.day,
            acting: false,
        }
    }
    /// A government chooses its own people: some able, some loyal, some to please a wing.
    fn first_choice(&self, post: Post, turn: u32, known: &[String]) -> Minister {
        let id = &self.player;
        let key = format!("minister:{}:{turn}", post.label());
        let pick = self.person_draw(id, &key, "kind", 3) as usize;
        let mut c = self.applicants(post, turn, known, "").swap_remove(pick);
        // Whoever has just been invited is grateful for a while.
        c.loyalty = (c.loyalty + 10).min(95);
        self.seat(post, c)
    }
    pub(crate) fn cabinet_daily(&mut self, content: &Content) {
        self.open_cabinet();
        let since = self.day.units();
        if self.cabinet_table().is_some() && since > 0 && since % 30 == 12 {
            self.cabinet_month(content);
        }
    }
    /// Open or refresh the table of the government the player leads.
    pub(in crate::strategy) fn open_cabinet(&mut self) {
        if self.strategy.is_none() {
            return;
        }
        let me = self.player.clone();
        let Some(leader) = self.leader_of(&me).cloned() else {
            return;
        };
        let government = self.countries[&me].government_number;
        match self.st().cabinets.get(&me) {
            None => self.seat_all(&leader, government),
            Some(t) if t.leader != leader.name || t.government != government => {
                self.new_table(&leader);
            }
            Some(_) => {}
        }
    }
    fn seat_all(&mut self, leader: &Leader, government: GovernmentId) {
        let me = self.player.clone();
        let mut ministers: Vec<Minister> = vec![];
        for p in Post::ALL {
            let known: Vec<String> = ministers.iter().map(|m| m.name.clone()).collect();
            // They came with the leader, also in a save from before there was a cabinet.
            let m = self.first_choice(*p, 0, &known);
            ministers.push(Minister {
                since: leader.since,
                ..m
            });
        }
        let day = self.day;
        let quiet_until = CampaignDay::new(day.units() + 30);
        let table = Table {
            ministers,
            leader: leader.name.clone(),
            government,
            quiet_until,
            turn: 1,
            cards: vec![],
            former: vec![],
            dismissals: vec![],
            heard: vec![],
        };
        self.st_mut().cabinets.insert(me, table);
        self.minister_effects();
    }
    /// What each field gives the country, renewed whenever somebody changes.
    fn minister_effects(&mut self) {
        let me = self.player.clone();
        let list: Vec<(String, EffectKind, i32)> = (self.table_mut().ministers.iter())
            .map(|m| {
                let (kind, v) = m.yields();
                (m.post.source(), kind, v)
            })
            .collect();
        let n = self.nation_mut(&me);
        for (source, kind, v) in list {
            n.set_modifier(&source, kind, v);
        }
    }
    /// A new head of government brings new people, and the old ones meet their fate.
    fn new_table(&mut self, leader: &Leader) {
        let me = self.player.clone();
        let violent = matches!(
            leader.came,
            Arrival::Coup | Arrival::Revolution | Arrival::Settlement
        );
        let own_side = matches!(
            leader.came,
            Arrival::Death
                | Arrival::Illness
                | Arrival::TermLimit
                | Arrival::Struggle
                | Arrival::Resignation
                | Arrival::Crown
                | Arrival::Circle
        );
        let old = self.table_mut().ministers.clone();
        let day = self.day;
        self.clear_cabinet_cards();
        let mut turn = self.table_mut().turn;
        let mut seats = vec![];
        let mut gone = vec![];
        for m in old {
            // A minister who now leads the government leaves a desk to somebody else.
            if m.name == leader.name {
                let known: Vec<String> = seats.iter().map(|s: &Minister| s.name.clone()).collect();
                seats.push(self.first_choice(m.post, turn, &known));
                continue;
            }
            let fate = self.person_draw(&me, &m.name, "fate", 100);
            if own_side && !m.acting {
                // The same side goes on: the useful and the harmless stay.
                if m.skill + fate / 2 >= 75 {
                    let mut m = m;
                    m.loyalty = 40 + (m.loyalty - 40) / 2;
                    seats.push(m);
                    continue;
                }
            }
            let fate = if violent {
                match (leader.came, fate) {
                    (Arrival::Settlement, 0..=69) => Fate::Opposition,
                    (Arrival::Settlement, _) => Fate::Retired,
                    (_, 0..=29) => Fate::Prison,
                    (_, 30..=59) => Fate::Exile,
                    (_, 60..=84) => Fate::Opposition,
                    _ if m.loyalty < 50 => Fate::Turncoat,
                    _ => Fate::Retired,
                }
            } else if own_side || m.ambition < 40 {
                Fate::Retired
            } else {
                Fate::Opposition
            };
            let known: Vec<String> = (seats.iter()).map(|s: &Minister| s.name.clone()).collect();
            seats.push(self.first_choice(m.post, turn, &known));
            if !m.acting {
                gone.push(Former {
                    name: m.name,
                    post: m.post,
                    fate,
                    left: day,
                    ambition: m.ambition,
                });
            }
        }
        turn += 1;
        let government = self.countries[&me].government_number;
        let count = |f: Fate| gone.iter().filter(|x| x.fate == f).count();
        let mut parts = vec![];
        for (fate, words) in [
            (Fate::Prison, "in prison"),
            (Fate::Exile, "in exile"),
            (Fate::Opposition, "in opposition"),
            (Fate::Turncoat, "serving the new rulers"),
            (Fate::Retired, "out of politics"),
        ] {
            if count(fate) > 0 {
                parts.push(format!("{} {words}", count(fate)));
            }
        }
        let text = if gone.is_empty() {
            format!("{} keeps the whole cabinet.", leader.name)
        } else {
            // Three of seven can go without anybody calling it a new cabinet.
            let most = 2 * gone.len() > seats.len();
            let how = if most {
                "brings a new cabinet"
            } else {
                "keeps most of the cabinet"
            };
            format!(
                "{} {how}. Of the old ministers: {}.",
                leader.name,
                statecraft::and_list(&parts)
            )
        };
        let t = self.table_mut();
        t.ministers = seats;
        t.leader = leader.name.clone();
        t.government = government;
        t.turn = turn;
        t.quiet_until = CampaignDay::new(day.units() + 45);
        t.dismissals.clear();
        t.heard.clear();
        gone.append(&mut t.former);
        gone.truncate(24);
        t.former = gone;
        self.minister_effects();
        self.record_politics(&me, true, text);
    }
    /// Where a minister's loyalty settles, with the reasons.
    pub fn loyalty_parts(&self, m: &Minister) -> Vec<(String, i32)> {
        let me = &self.player;
        let approval = self.countries[me].approval;
        let mut parts = vec![
            ("Colleagues in one government".to_owned(), 62),
            ("Ambition".to_owned(), -m.ambition / 3),
            (
                "Your standing with the public".to_owned(),
                (approval - 50) / 2,
            ),
        ];
        if let Some(f) =
            (self.own_party(me)).and_then(|p| p.factions.iter().find(|f| f.wing == m.wing))
        {
            parts.push(("Mood of their wing".to_owned(), (f.mood - 50) / 4));
        }
        let fear = self.recent_dismissals() * 5;
        if fear > 0 {
            parts.push(("Nobody feels safe after the dismissals".to_owned(), -fear));
        }
        parts.retain(|p| p.1 != 0);
        parts
    }
    fn recent_dismissals(&self) -> i32 {
        let today = self.day.units();
        self.cabinet_table().map_or(0, |t| {
            let recent = |d: &&CampaignDay| d.units() + 365 > today;
            t.dismissals.iter().filter(recent).count() as i32
        })
    }
    fn cabinet_month(&mut self, content: &Content) {
        let aims: Vec<i32> = (self.table_mut().ministers.clone().iter())
            .map(|m| {
                self.loyalty_parts(m)
                    .iter()
                    .map(|p| p.1)
                    .sum::<i32>()
                    .clamp(0, 100)
            })
            .collect();
        let day = self.day;
        let t = self.table_mut();
        t.dismissals.retain(|d| d.units() + 365 > day.units());
        for (m, aim) in t.ministers.iter_mut().zip(aims) {
            // Gratitude and grudges wear off slowly.
            m.loyalty += (aim - m.loyalty).clamp(-2, 2);
        }
        // Nobody leaves a ministry empty for long.
        let vacant: Vec<Post> = (t.ministers.iter())
            .filter(|m| m.acting && m.since.units() + 60 <= day.units())
            .map(|m| m.post)
            .collect();
        for post in vacant {
            let turn = self.table_mut().turn;
            let others = self.table_mut().ministers.iter();
            let known: Vec<String> = others.map(|m| m.name.clone()).collect();
            let m = self.first_choice(post, turn, &known);
            let me = self.player.clone();
            let text = format!("{} takes over: {}.", m.name, post.label());
            let t = self.table_mut();
            t.turn += 1;
            *t.minister_mut(post) = m;
            self.minister_effects();
            self.event(&me, false, text);
        }
        if self.table_mut().quiet_until <= day {
            self.cabinet_trouble(content);
        }
    }
    /// Somebody leaves; a deputy sits in until a successor is chosen.
    pub(in crate::strategy) fn vacate(&mut self, post: Post, fate: Fate) -> Minister {
        let me = self.player.clone();
        let day = self.day;
        let deputy = invented(
            &me,
            &format!("deputy:{}:{}", post.label(), self.table_mut().turn),
        );
        let t = self.table_mut();
        let m = t.minister(post).clone();
        *t.minister_mut(post) = Minister {
            post,
            name: deputy,
            skill: 38,
            loyalty: 55,
            ambition: 15,
            wing: m.wing,
            since: day,
            acting: true,
        };
        t.turn += 1;
        if !m.acting {
            t.former.insert(
                0,
                Former {
                    name: m.name.clone(),
                    post,
                    fate,
                    left: day,
                    ambition: m.ambition,
                },
            );
            t.former.truncate(24);
        }
        self.minister_effects();
        self.drop_cards_about(post);
        m
    }
    /// Give a desk to somebody who did not come from the usual list.
    pub(in crate::strategy) fn sit_down(&mut self, m: Minister) {
        let post = m.post;
        let t = self.table_mut();
        t.turn += 1;
        *t.minister_mut(post) = m;
        self.minister_effects();
    }
    /// Whoever sat at the table once and is now in a cell.
    pub(in crate::strategy) fn imprison(&mut self, name: &str) {
        let me = self.player.clone();
        if let Some(t) = self.st_mut().cabinets.get_mut(&me) {
            for f in t.former.iter_mut().filter(|f| f.name == name) {
                f.fate = Fate::Prison;
            }
        }
    }
    /// What throwing somebody out does besides losing them.
    fn dismissal_price(&self, m: &Minister) -> Vec<(i32, String)> {
        let me = &self.player;
        let mut lines = vec![];
        if m.acting {
            return lines;
        }
        if self.own_party(me).is_some() {
            lines.push((
                -1,
                format!("−{} mood: {}", wing_blow(m), m.wing.label().to_lowercase()),
            ));
        }
        let friends = |x: &&Minister| x.wing == m.wing && x.post != m.post && !x.acting;
        let friends = self
            .cabinet_table()
            .map_or(0, |t| t.ministers.iter().filter(friends).count());
        if friends > 0 {
            lines.push((
                -1,
                format!("−{SOLIDARITY} loyalty: {friends} colleagues from the same wing"),
            ));
        }
        if turns_against(m) {
            lines.push((
                -1,
                format!(
                    "{} will work against you: −{} approval for a year",
                    m.name,
                    smear(m)
                ),
            ));
        }
        if self.polity(me).unrest >= 20 {
            lines.push((
                1,
                "−5 unrest for 8 months: somebody has paid for the trouble".into(),
            ));
        }
        if self.recent_dismissals() > 0 {
            lines.push((-1, "The others begin to fear for their own posts".into()));
        }
        lines
    }
    /// The same as signed lines for the page: good is above zero.
    pub fn dismissal_lines(&self, post: Post) -> Vec<(i32, String)> {
        self.minister(post)
            .map(|m| self.dismissal_price(m))
            .unwrap_or_default()
    }
    pub(in crate::strategy) fn cabinet_terms(
        &self,
        actor: &CountryId,
        order: &CabinetOrder,
    ) -> Result<Quote, String> {
        let CabinetOrder::Appoint { post, candidate } = order;
        if actor != &self.player {
            return Err("Only your own cabinet is yours to choose.".into());
        }
        let m = self
            .minister(*post)
            .ok_or("There is no cabinet to change.")?;
        let c = self.candidates(*post);
        let c = c.get(*candidate).ok_or("Unknown candidate.")?;
        let mut q = Quote::default();
        if !m.acting {
            let ready = CampaignDay::new(m.since.units() + 60);
            if m.since.units() > 0 && ready > self.day {
                return Err(format!(
                    "{} has only just started. Wait until {}.",
                    m.name,
                    spelled(ready)
                ));
            }
        }
        q.influence = if m.acting { APPOINTMENT } else { DISMISSAL };
        let change = c.skill - m.skill;
        q.lines.push(format!(
            "Skill {} instead of {} ({change:+})",
            c.skill, m.skill
        ));
        q.lines
            .extend(self.dismissal_price(m).into_iter().map(|l| l.1));
        if self.own_party(actor).is_some() && c.wing != m.wing {
            q.lines
                .push(format!("+4 mood: {}", c.wing.label().to_lowercase()));
        }
        Ok(q)
    }
    pub(in crate::strategy) fn cabinet_apply(
        &mut self,
        order: &CabinetOrder,
    ) -> Result<(), String> {
        let CabinetOrder::Appoint { post, candidate } = order;
        let me = self.player.clone();
        let c = self.candidates(*post);
        let c = c.get(*candidate).cloned().ok_or("Unknown candidate.")?;
        let old = self
            .minister(*post)
            .cloned()
            .ok_or("There is no cabinet to change.")?;
        if old.wing != c.wing {
            self.wing_mood(c.wing, 4);
        }
        if !old.acting {
            self.throw_out(*post);
        }
        let new = self.seat(*post, c);
        let text = if old.acting {
            format!("{} joins the cabinet: {}.", new.name, post.label())
        } else {
            format!(
                "{} is dismissed. {} takes over: {}.",
                old.name,
                new.name,
                post.label()
            )
        };
        let t = self.table_mut();
        t.turn += 1;
        *t.minister_mut(*post) = new;
        self.minister_effects();
        self.record_politics(&me, true, text);
        Ok(())
    }
    /// Dismiss somebody, with everything that follows.
    pub(super) fn throw_out(&mut self, post: Post) -> Minister {
        let me = self.player.clone();
        let day = self.day;
        let m = self.minister(post).cloned().expect("a minister");
        let against = turns_against(&m);
        let trouble = self.polity(&me).unrest >= 20;
        self.wing_mood(m.wing, -wing_blow(&m));
        for x in &mut self.table_mut().ministers {
            if x.wing == m.wing && x.post != post && !x.acting {
                x.loyalty = (x.loyalty - SOLIDARITY).max(0);
            }
        }
        self.table_mut().dismissals.push(day);
        if against {
            self.smear_campaign(&m);
        }
        if trouble {
            self.group_remember(&me, MemoryTopic::Unrest, -5, 240, "A minister dismissed");
        }
        self.vacate(post, if against { Fate::Rebel } else { Fate::Retired })
    }
    /// An angry former minister with friends in the press.
    pub(super) fn smear_campaign(&mut self, m: &Minister) {
        let me = self.player.clone();
        let until = CampaignDay::new(self.day.units() + 365);
        self.nation_mut(&me).modifiers.push(Modifier {
            kind: EffectKind::PublicMood,
            amount: -smear(m),
            until: Some(until),
            source: format!("{} speaks out", m.name),
            growing_to: None,
        });
    }
    pub(in crate::strategy) fn wing_mood(&mut self, wing: Wing, by: i32) {
        let me = self.player.clone();
        let party = self.countries[&me].ruling_party.clone();
        if let Some(p) = self.polity_mut(&me).party_mut(&party) {
            for f in p.factions.iter_mut().filter(|f| f.wing == wing) {
                f.mood = (f.mood + by).clamp(0, 100);
            }
        }
    }
    pub(in crate::strategy) fn cabinets_validate(&self) -> Result<(), String> {
        for (id, t) in &self.st().cabinets {
            let share = |v: i32| (0..=100).contains(&v);
            let seats = t.ministers.iter().map(|m| m.post);
            if !self.countries.contains_key(id)
                || !seats.eq(Post::ALL.iter().copied())
                || t.former.len() > 24
                || t.ministers.iter().any(|m| {
                    m.name.trim().is_empty()
                        || !share(m.skill)
                        || !share(m.loyalty)
                        || !share(m.ambition)
                        || m.since > self.day
                })
            {
                return Err(format!("Invalid cabinet: {}", id.0));
            }
        }
        Ok(())
    }
}
/// Mood a wing loses when somebody of theirs is thrown out.
fn wing_blow(m: &Minister) -> i32 {
    6 + m.ambition / 12
}
fn smear(m: &Minister) -> i32 {
    1 + m.ambition / 40
}
/// Whether a dismissal makes an enemy.
fn turns_against(m: &Minister) -> bool {
    !m.acting && m.ambition >= cards::PROUD
}
