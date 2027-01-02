//! Turning points: what is different tonight from last night, in the player's country.
//! Everything is read from the settled state; the wording of the news plays no part.
use super::super::views::{name, target_name};
use super::*;
use std::collections::BTreeSet;

/// What the recorder knew last night.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Watch {
    day: CampaignDay,
    /// Entries dated `day` that were there already. Orders of the player are given after the
    /// look of the day and carry the same date.
    seen: Seen,
    pub regime: Regime,
    pub ruling: PartyId,
    pub coalition: Vec<PartyId>,
    executive: String,
    /// Before a vote, because a new government starts with a fresh hearing.
    pub approval: i32,
    pub legitimacy: i32,
    /// The next vote or congress that ends the term.
    pub vote: Option<(ElectedOffice, CampaignDay)>,
    upheaval: Option<UpheavalKind>,
    articles: BTreeMap<Article, Provision>,
    wars: BTreeMap<u64, WatchedWar>,
    provinces: BTreeSet<String>,
    /// Smaller states in the country's hands, and whether they are annexed.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    states: BTreeMap<String, bool>,
    money: (String, String),
    organisations: BTreeMap<u64, String>,
    federation: Option<(u64, String)>,
    overlord: Option<CountryId>,
    rescued: bool,
    clients: BTreeSet<CountryId>,
    uprisings: BTreeMap<u64, RebelStage>,
    epidemics: BTreeSet<u64>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
struct Seen {
    defaults: usize,
    crises: usize,
    strikes: usize,
    uprisings: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct WatchedWar {
    attacker: CountryId,
    defender: CountryId,
    started: CampaignDay,
    attacking: bool,
}
impl WatchedWar {
    /// Leader of the player's side, and of the other.
    fn sides(&self) -> (&CountryId, &CountryId) {
        if self.attacking {
            (&self.attacker, &self.defender)
        } else {
            (&self.defender, &self.attacker)
        }
    }
}
pub(super) type Found = (TurningKind, u8, String);

/// Entries of a list kept by date that are newer than the last look.
fn fresh<T>(
    list: &[T],
    day: impl Fn(&T) -> CampaignDay,
    since: CampaignDay,
    seen: usize,
) -> impl Iterator<Item = &T> {
    list[list.partition_point(|t| day(t) < since)..]
        .iter()
        .skip(seen)
}
/// "A, B and C", or "A, B, C and 4 more".
fn listed(mut names: Vec<String>) -> String {
    let rest = names.len().saturating_sub(3);
    names.truncate(3);
    let last = match rest {
        0 => names.pop().unwrap_or_default(),
        n => format!("{n} more"),
    };
    if names.is_empty() {
        last
    } else {
        format!("{} and {last}", names.join(", "))
    }
}
impl World {
    pub(super) fn watch(&self, id: &CountryId) -> Watch {
        let state = self.st();
        let c = &self.countries[id];
        let p = self.polity(id);
        let n = &state.nations[id];
        let wars = state.wars_of(id).map(|w| {
            let seen = WatchedWar {
                attacker: w.attacker.clone(),
                defender: w.defender.clone(),
                started: w.started,
                attacking: w.side(id) == Some(true),
            };
            (w.id, seen)
        });
        let risings = state.rebels.risings.iter();
        let outbreaks = state.shocks.outbreaks.iter();
        let money = self.money_unit(id);
        let today = self.day;
        let finance = self.public_finance(id);
        let defaults = finance.map_or(&[][..], |f| &f.defaults);
        let crises = finance.map_or(&[][..], |f| &f.money.crises);
        Watch {
            day: today,
            seen: Seen {
                defaults: fresh(defaults, |d| d.day, today, 0).count(),
                crises: fresh(crises, |c| c.day, today, 0).count(),
                strikes: fresh(&state.nuclear.strikes, |s| s.day, today, 0).count(),
                uprisings: fresh(&state.rebels.records, |r| r.ended, today, 0).count(),
            },
            regime: p.regime.clone(),
            ruling: c.ruling_party.clone(),
            coalition: c.coalition.clone(),
            executive: c.executive.clone(),
            approval: c.approval,
            legitimacy: p.legitimacy,
            vote: self.judging_vote(id),
            upheaval: p.upheaval.as_ref().map(|u| u.kind),
            articles: self
                .basic_law(id)
                .map_or_else(BTreeMap::new, |b| b.provisions.clone()),
            wars: wars.collect(),
            provinces: (state.provinces_of(&id.0))
                .map(|(p, _)| p.to_owned())
                .collect(),
            states: (self.th().held_by(id))
                .map(|(state, h)| (state.to_owned(), h.annexed))
                .collect(),
            money: (money.code, money.name),
            organisations: (state.statecraft.orgs.of(&id.0))
                .map(|o| (o.id, o.name.clone()))
                .collect(),
            federation: self.federation_of(id).map(|f| (f.id, f.title.clone())),
            overlord: n.overlord.clone(),
            rescued: finance.is_some_and(|f| f.rescue.is_some()),
            clients: state.clients(id).cloned().collect(),
            uprisings: risings
                .filter(|r| r.country == id.0)
                .map(|r| (r.id, r.stage))
                .collect(),
            epidemics: outbreaks
                .filter(|o| o.lands.get(&id.0).is_some_and(|l| self.deadly_here(id, l)))
                .map(|o| o.id)
                .collect(),
        }
    }
    /// An epidemic that the whole country will remember: one death in fifty thousand.
    fn deadly_here(&self, id: &CountryId, land: &FeverLand) -> bool {
        let people = self.countries[id].population.0 as i64;
        land.known && land.dead >= (people / 50_000).clamp(20, 20_000)
    }
    pub(super) fn turning_points(
        &self,
        content: &Content,
        id: &CountryId,
        before: &Watch,
        now: &Watch,
    ) -> Vec<Found> {
        let mut out = vec![];
        self.turns_of_war(content, id, before, now, &mut out);
        self.turns_of_land(content, before, now, &mut out);
        self.turns_of_states(content, id, before, now, &mut out);
        self.turns_of_power(content, id, before, now, &mut out);
        self.turns_of_revolt(content, id, before, now, &mut out);
        self.turns_of_money(content, id, before, now, &mut out);
        self.turns_abroad(content, before, now, &mut out);
        self.turns_of_fate(content, id, before, now, &mut out);
        self.turns_of_plan(content, id, &mut out);
        out
    }
    fn turns_of_war(
        &self,
        content: &Content,
        id: &CountryId,
        before: &Watch,
        now: &Watch,
        out: &mut Vec<Found>,
    ) {
        for (war, w) in now
            .wars
            .iter()
            .filter(|(k, _)| !before.wars.contains_key(k))
        {
            let (own, foe) = w.sides();
            let them = name(content, foe);
            let goes = (self.st().war(*war)).is_some_and(|x| x.started >= before.day);
            let text = if own != id {
                format!(
                    "You enter the war against {them} beside {}.",
                    name(content, own)
                )
            } else if !goes {
                format!("You enter the war against {them}.")
            } else if w.attacking {
                format!("You go to war against {them}.")
            } else {
                format!("{them} goes to war against you.")
            };
            out.push((TurningKind::War, 70, text));
        }
        for (war, w) in before
            .wars
            .iter()
            .filter(|(k, _)| !now.wars.contains_key(k))
        {
            let (own, foe) = w.sides();
            let them = name(content, foe);
            if self.st().war(*war).is_some() {
                let text = format!("You leave the war against {them} before it is over.");
                out.push((TurningKind::Peace, 55, text));
                continue;
            }
            let end = self.st().concluded.iter().rev().find(|c| {
                (&c.attacker, &c.defender, c.started) == (&w.attacker, &w.defender, w.started)
            });
            let side = if own == id {
                String::new()
            } else {
                format!(" beside {}", name(content, own))
            };
            out.push(match end.and_then(|c| c.winner.as_ref()) {
                Some(x) if x == own => (
                    TurningKind::Won,
                    85,
                    format!("You win the war against {them}{side}."),
                ),
                Some(_) => (
                    TurningKind::Lost,
                    88,
                    format!("You lose the war against {them}{side}."),
                ),
                None => (
                    TurningKind::Peace,
                    65,
                    format!("The war against {them}{side} ends without a winner."),
                ),
            });
        }
        let strikes = &self.st().nuclear.strikes;
        for s in fresh(strikes, |s| s.day, before.day, before.seen.strikes) {
            let dead = thousands(s.dead as i64);
            if &s.target == id {
                let by = name(content, &s.by);
                let text = format!("{by} strikes you with nuclear weapons. {dead} people die.");
                out.push((TurningKind::War, 100, text));
            } else if &s.by == id {
                let at = name(content, &s.target);
                let text = format!("You strike {at} with nuclear weapons. {dead} people die.");
                out.push((TurningKind::War, 100, text));
            }
        }
    }
    fn turns_of_land(&self, content: &Content, before: &Watch, now: &Watch, out: &mut Vec<Found>) {
        // The map is drawn on the first days of a campaign.
        if before.provinces.is_empty() || before.provinces == now.provinces {
            return;
        }
        let named = |list: Vec<&String>| {
            listed(
                list.iter()
                    .map(|p| self.province_name(content, p))
                    .collect(),
            )
        };
        // A smaller state that changes hands brings its provinces: `turns_of_states` tells it.
        // Without a finer map, the state is one province under its own code.
        let told = |p: &&String| {
            let state = province_profile(p).map_or(p.as_str(), |x| &x.country.0);
            before.states.contains_key(state) != now.states.contains_key(state)
        };
        let gained: Vec<&String> = (now.provinces.difference(&before.provinces))
            .filter(|p| !told(p))
            .collect();
        if !gained.is_empty() {
            let text = format!("You gain {}.", named(gained));
            out.push((TurningKind::Gained, 72, text));
        }
        let mut lost: BTreeMap<&str, Vec<&String>> = BTreeMap::new();
        for p in (before.provinces.difference(&now.provinces)).filter(|p| !told(p)) {
            let to = self.st().province_holder(p).unwrap_or_default();
            // A province that rules itself is its own holder.
            let to = if to == p { "" } else { to };
            lost.entry(to).or_default().push(p);
        }
        for (to, places) in lost {
            let places = named(places);
            let text = if to.is_empty() {
                format!("You lose {places}. From now on it is ruled from there.")
            } else {
                format!("You lose {places} to {}.", target_name(content, to))
            };
            out.push((TurningKind::Ceded, 80, text));
        }
    }
    /// Smaller states taken, annexed or let go. They are held whole, not by province.
    fn turns_of_states(
        &self,
        content: &Content,
        id: &CountryId,
        before: &Watch,
        now: &Watch,
        out: &mut Vec<Found>,
    ) {
        for (state, annexed) in &now.states {
            let place = target_name(content, state);
            out.push(match (before.states.get(state), annexed) {
                (Some(false) | None, true) => {
                    let text = format!("Now part of your country: {place}.");
                    (TurningKind::Gained, 74, text)
                }
                (None, false) => (TurningKind::Gained, 70, format!("You occupy {place}.")),
                _ => continue,
            });
        }
        for state in before.states.keys() {
            if now.states.contains_key(state) {
                continue;
            }
            let place = target_name(content, state);
            let minor = self.st().minors.get(state);
            out.push(if let Some((to, _)) = self.holder_of(state) {
                let text = format!("You lose {place} to {}.", name(content, &to));
                (TurningKind::Ceded, 76, text)
            } else if minor.is_some_and(|m| m.sphere.as_ref() == Some(id)) {
                let text = format!("Now your protectorate: {place}.");
                (TurningKind::Gained, 50, text)
            } else {
                let text = format!("You no longer hold {place}.");
                (TurningKind::Ceded, 66, text)
            });
        }
    }
    fn turns_of_power(
        &self,
        content: &Content,
        id: &CountryId,
        before: &Watch,
        now: &Watch,
        out: &mut Vec<Found>,
    ) {
        let results = self.elections_of(id).map_or(&[][..], |e| &e.results);
        let judged = before.vote.as_ref().map(|v| v.0);
        for r in results.iter().filter(|r| r.day == self.day) {
            if before.regime.competitive() && Some(r.office) == judged {
                let winner = self.party_name(content, id, &r.winner);
                let share = r.votes.iter().find(|(p, _)| *p == r.winner);
                let share = share.map_or_else(String::new, |(_, v)| {
                    format!(" with {}.{}% of the vote", v / 10, v % 10)
                });
                let text = format!("Election: {winner} comes first{share}.");
                out.push((TurningKind::Election, 50, text));
            }
        }
        if before.regime != now.regime {
            let text = format!(
                "The system of rule changes: {} gives way to {}.",
                lower(before.regime.label()),
                lower(now.regime.label())
            );
            out.push((TurningKind::Rule, 92, text));
        } else if before.ruling != now.ruling {
            let text = format!(
                "{} takes over the government from {}.",
                self.party_name(content, id, &now.ruling),
                self.party_name(content, id, &before.ruling)
            );
            out.push((TurningKind::Government, 60, text));
        } else if before.executive != now.executive {
            // Where no voter chooses, a new face at the top is the larger event.
            let weight = if now.regime.competitive() { 30 } else { 58 };
            let (new, old) = (person(&now.executive), person(&before.executive));
            let text = format!("{new} follows {old} at the top.");
            out.push((TurningKind::Government, weight, text));
        }
        // A new system of rule brings its own constitution, told in one line above.
        if before.regime == now.regime {
            let changed: Vec<(&Article, &Provision)> = (now.articles.iter())
                .filter(|(a, p)| before.articles.get(a).is_some_and(|old| old != *p))
                .collect();
            let text = match changed[..] {
                [] => return,
                [(a, p)] => format!(
                    "New constitution article. {}: {}.",
                    a.label(),
                    lower(p.label())
                ),
                _ => format!("{} articles of the constitution change.", changed.len()),
            };
            out.push((TurningKind::Constitution, 52, text));
        }
    }
    fn turns_of_revolt(
        &self,
        content: &Content,
        id: &CountryId,
        before: &Watch,
        now: &Watch,
        out: &mut Vec<Found>,
    ) {
        match (before.upheaval, now.upheaval) {
            (None, Some(UpheavalKind::Coup)) => {
                out.push((
                    TurningKind::Revolt,
                    74,
                    "Officers try to seize power.".into(),
                ));
            }
            (None, Some(UpheavalKind::Revolution)) => {
                let text = "Crowds rise against the government.".into();
                out.push((TurningKind::Revolt, 74, text));
            }
            (Some(kind), None)
                if (&before.regime, &before.ruling, &before.executive)
                    == (&now.regime, &now.ruling, &now.executive) =>
            {
                let what = match kind {
                    UpheavalKind::Coup => "the attempted coup",
                    UpheavalKind::Revolution => "the uprising in the streets",
                };
                let text = format!("Your government survives {what}.");
                out.push((TurningKind::Revolt, 70, text));
            }
            _ => {}
        }
        for (rising, stage) in &now.uprisings {
            let was = before.uprisings.get(rising).copied();
            let Some(r) = self.st().rebels.rising(*rising) else {
                continue;
            };
            if *stage < RebelStage::Rebellion || was.is_some_and(|w| w >= *stage) {
                continue;
            }
            let place = self.province_name(content, &r.home);
            out.push(if *stage == RebelStage::CivilWar {
                let text = format!("The rebellion in {place} becomes a civil war.");
                (TurningKind::Revolt, 82, text)
            } else {
                (
                    TurningKind::Revolt,
                    66,
                    format!("Rebellion breaks out in {place}."),
                )
            });
        }
        let ended = &self.st().rebels.records;
        for r in fresh(ended, |r| r.ended, before.day, before.seen.uprisings) {
            if r.country == id.0 && r.peak >= RebelStage::Rebellion {
                let place = self.province_name(content, &r.home);
                let text = format!(
                    "The rebellion in {place} is over: {}.",
                    lower(r.ending.label())
                );
                out.push((TurningKind::Revolt, 64, text));
            }
        }
    }
    fn turns_of_money(
        &self,
        content: &Content,
        id: &CountryId,
        before: &Watch,
        now: &Watch,
        out: &mut Vec<Found>,
    ) {
        if before.money.0 != now.money.0 {
            let text = format!("The {} replaces the {}.", now.money.1, before.money.1);
            out.push((TurningKind::Money, 62, text));
        }
        let Some(p) = self.public_finance(id) else {
            return;
        };
        for d in fresh(&p.defaults, |d| d.day, before.day, before.seen.defaults) {
            let agreed = d.weight < 100;
            let text = if agreed {
                "Lenders agree to be paid back less than they are owed.".into()
            } else {
                let owed = self.countries[id].debt.0 * 100 / self.gdp(content, id);
                format!("The state stops paying its debts. It owes {owed}% of a year's output.")
            };
            out.push((TurningKind::Money, if agreed { 58 } else { 86 }, text));
        }
        for c in fresh(&p.money.crises, |c| c.day, before.day, before.seen.crises) {
            let text = format!(
                "The {} loses {}% of its value at once.",
                now.money.1,
                c.drop / 100
            );
            out.push((TurningKind::Money, 60, text));
        }
        if now.rescued && !before.rescued {
            let text = "The state lives on a rescue loan and the lenders set conditions.".into();
            out.push((TurningKind::Money, 56, text));
        }
    }
    fn turns_abroad(&self, content: &Content, before: &Watch, now: &Watch, out: &mut Vec<Found>) {
        for (_, org) in
            (now.organisations.iter()).filter(|(k, _)| !before.organisations.contains_key(k))
        {
            out.push((
                TurningKind::Ties,
                48,
                format!("Your country becomes a member: {org}."),
            ));
        }
        for (k, org) in
            (before.organisations.iter()).filter(|(k, _)| !now.organisations.contains_key(k))
        {
            let gone = self.st().statecraft.orgs.get(*k).is_none();
            out.push(if gone {
                (
                    TurningKind::Ties,
                    40,
                    format!("An organisation you belonged to is dissolved: {org}."),
                )
            } else {
                (
                    TurningKind::Ties,
                    52,
                    format!("Your country is no longer a member: {org}."),
                )
            });
        }
        let (was, is) = (&before.federation, &now.federation);
        if was.as_ref().map(|f| f.0) != is.as_ref().map(|f| f.0) {
            if let Some((_, title)) = was {
                let text = format!("Your country is no longer part of {title}.");
                out.push((TurningKind::Ties, 84, text));
            }
            if let Some((_, title)) = is {
                let text = format!("Your country becomes part of {title}.");
                out.push((TurningKind::Ties, 84, text));
            }
        }
        if before.overlord != now.overlord {
            out.push(match (&now.overlord, &before.overlord) {
                (Some(lord), _) => {
                    let text = format!("Your country becomes a client of {}.", name(content, lord));
                    (TurningKind::Lost, 86, text)
                }
                (None, old) => {
                    let old = old.as_ref().map_or_else(String::new, |o| name(content, o));
                    let text = format!("Your country is free of the tutelage of {old}.");
                    (TurningKind::Won, 84, text)
                }
            });
        }
        for c in now.clients.difference(&before.clients) {
            let text = format!("{} becomes your client.", name(content, c));
            out.push((TurningKind::Won, 68, text));
        }
        for c in before.clients.difference(&now.clients) {
            let text = format!("{} is no longer your client.", name(content, c));
            out.push((TurningKind::Lost, 60, text));
        }
    }
    fn turns_of_fate(
        &self,
        content: &Content,
        id: &CountryId,
        before: &Watch,
        now: &Watch,
        out: &mut Vec<Found>,
    ) {
        let today = Some(self.day);
        let shocks = &self.st().shocks;
        for d in shocks.disasters.iter() {
            if d.holder != id.0 || d.over != today || d.size < 4 && !d.newsworthy() {
                continue;
            }
            let place = self.province_name(content, &d.province);
            let toll = match d.dead {
                0 => String::new(),
                n => format!(" It kills {} people.", thousands(n)),
            };
            let what = if d.hazard == Hazard::Drought {
                format!("A long drought around {place} ends.")
            } else {
                format!("{} in {place}.", d.hazard.label())
            };
            let weight = 36 + 8 * d.size.min(5);
            out.push((TurningKind::Disaster, weight, format!("{what}{toll}")));
        }
        for o in &shocks.outbreaks {
            let dead = o.lands.get(&id.0).map_or(0, |l| l.dead);
            if now.epidemics.contains(&o.id) && !before.epidemics.contains(&o.id) {
                let text = format!(
                    "An epidemic reaches you: {} kills its first {} people.",
                    o.name,
                    thousands(dead)
                );
                out.push((TurningKind::Epidemic, 62, text));
            }
            if o.over == today && now.epidemics.contains(&o.id) {
                let text = format!(
                    "{} is over. It killed {} people in your country.",
                    o.name,
                    thousands(dead)
                );
                out.push((TurningKind::Epidemic, 64, text));
            }
        }
    }
    fn turns_of_plan(&self, content: &Content, id: &CountryId, out: &mut Vec<Found>) {
        let state = self.st();
        if state.ambition_won == Some(self.day) {
            let text = format!("Ambition fulfilled: {}.", state.ambition.label());
            out.push((TurningKind::Ambition, 96, text));
        }
        let (Some(plan), Some(record)) = (self.focus_plan(id), self.focus_record(id)) else {
            return;
        };
        for (focus, _) in record.finished.iter().filter(|(_, f)| f.day == self.day) {
            let Some(f) = plan.focus(focus) else { continue };
            // Missions, and the longest quarter of the works in this country's own plan.
            let quicker = plan.focuses.iter().filter(|o| o.days < f.days).count();
            if f.is_mission() || quicker * 4 >= plan.focuses.len() * 3 {
                let weight = if f.is_mission() {
                    46
                } else {
                    24 + (f.days / 12).min(20) as u8
                };
                let title = self.focus_title(content, id, focus);
                out.push((
                    TurningKind::Plan,
                    weight,
                    format!("National plan: {title}."),
                ));
            }
        }
    }
}
/// Who leads an executive body, without the name of the body.
fn person(executive: &str) -> &str {
    ["Cabinet of ", "Leadership of ", "Transitional rule of "]
        .iter()
        .find_map(|body| executive.strip_prefix(body))
        .unwrap_or(executive)
}
fn lower(label: &str) -> String {
    let mut chars = label.chars();
    (chars.next()).map_or_else(String::new, |c| {
        c.to_lowercase().collect::<String>() + chars.as_str()
    })
}
