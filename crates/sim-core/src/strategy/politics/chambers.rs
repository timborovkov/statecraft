//! Assemblies: which houses a country has, who sits in them and what they can do.
//!
//! House names and sizes describe the year 2000 as commonly reported, rounded where
//! membership changed during the year. Benches are authored: they follow the campaign's
//! party list, and everybody outside it sits with "Others".
use super::*;

political_enum!(ChamberKind {
    Lower => "Lower house", Upper => "Upper house", Consultative => "Consultative assembly",
});
political_enum!(
    /// What a chamber can do to a bill the government wants.
    ChamberPower {
        Equal => "Must agree to every law", Delay => "Can delay a law, not stop it",
        Advisory => "Gives advice only",
    }
);
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Chamber {
    pub kind: ChamberKind,
    pub name: String,
    pub seats: i32,
    /// Largest first; seats always add up to the size of the house.
    pub benches: Vec<Bench>,
    pub power: ChamberPower,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Bench {
    pub party: PartyId,
    pub seats: i32,
}
impl Chamber {
    pub fn seats_of(&self, party: &PartyId) -> i32 {
        self.benches
            .iter()
            .find(|b| &b.party == party)
            .map_or(0, |b| b.seats)
    }
    /// Smallest number of seats that outvotes everybody else.
    pub fn majority(&self) -> i32 {
        self.seats / 2 + 1
    }
}
/// Everybody who sits outside the parties the campaign follows.
pub fn others(country: &CountryId) -> PartyId {
    PartyId(format!("{}:others", country.0))
}
/// Share whole seats by weight with the largest-remainder rule; ties go to the first row.
pub(super) fn apportion(seats: i32, weights: &[i64]) -> Vec<i32> {
    let total: i64 = weights.iter().sum::<i64>().max(1);
    let mut out: Vec<i32> = weights
        .iter()
        .map(|w| (w * i64::from(seats) / total) as i32)
        .collect();
    let mut rest: Vec<(i64, usize)> = weights
        .iter()
        .enumerate()
        .map(|(i, w)| (-(w * i64::from(seats) % total), i))
        .collect();
    rest.sort_unstable();
    let missing = seats - out.iter().sum::<i32>();
    for (_, i) in rest.into_iter().cycle().take(missing.max(0) as usize) {
        out[i] += 1;
    }
    out
}
pub(super) fn benches(seats: i32, shares: &[(PartyId, i64)]) -> Vec<Bench> {
    let weights: Vec<i64> = shares.iter().map(|(_, w)| *w).collect();
    let mut list: Vec<Bench> = shares
        .iter()
        .zip(apportion(seats, &weights))
        .filter(|(_, n)| *n > 0)
        .map(|((party, _), seats)| Bench {
            party: party.clone(),
            seats,
        })
        .collect();
    list.sort_by(|a, b| b.seats.cmp(&a.seats).then_with(|| a.party.cmp(&b.party)));
    list
}
/// One house as it opens the campaign. `shares` empty means "like the lower house list".
pub(in crate::strategy) struct House {
    pub kind: ChamberKind,
    pub name: &'static str,
    pub seats: i32,
    pub power: ChamberPower,
    /// Percent of the house outside the listed parties.
    pub others: i64,
    pub shares: &'static [(&'static str, i64)],
}
pub(in crate::strategy) const fn house(
    kind: ChamberKind,
    name: &'static str,
    seats: i32,
    power: ChamberPower,
    others: i64,
    shares: &'static [(&'static str, i64)],
) -> House {
    House {
        kind,
        name,
        seats,
        power,
        others,
        shares,
    }
}
/// Houses of each country, lower house first. An empty list is a country without one.
pub(super) fn houses(country: &str) -> &'static [House] {
    let first = || CHAMBERS.iter().find(|(code, _)| *code == country);
    power_kit(country).map_or_else(|| first().map_or(&[][..], |h| h.1), |kit| kit.houses)
}
/// Opening houses, filled from the campaign's own party list.
pub(super) fn opening_chambers(d: &CountryDefinition) -> Vec<Chamber> {
    houses(&d.id.0)
        .iter()
        .map(|h| {
            let mut shares: Vec<(PartyId, i64)> = if h.shares.is_empty() {
                d.parties
                    .iter()
                    .map(|p| (p.id.clone(), i64::from(p.seats) * (100 - h.others)))
                    .collect()
            } else {
                h.shares
                    .iter()
                    .map(|(p, v)| (PartyId((*p).into()), v * 100))
                    .collect()
            };
            if h.others > 0 {
                shares.push((others(&d.id), h.others * 100));
            }
            Chamber {
                kind: h.kind,
                name: h.name.into(),
                seats: h.seats,
                benches: benches(h.seats, &shares),
                power: h.power,
            }
        })
        .collect()
}
pub(super) fn sort_benches(chambers: &mut [Chamber]) {
    for c in chambers {
        c.benches.retain(|b| b.seats > 0);
        c.benches
            .sort_by(|a, b| b.seats.cmp(&a.seats).then_with(|| a.party.cmp(&b.party)));
    }
}
/// Members who change sides between elections.
pub(super) fn cross_floor(c: &mut Chamber, from: &PartyId, to: &PartyId, seats: i32) {
    let seats = seats.min(c.seats_of(from));
    if seats <= 0 || from == to {
        return;
    }
    for b in &mut c.benches {
        if &b.party == from {
            b.seats -= seats;
        }
    }
    c.benches.retain(|b| b.seats > 0);
    match c.benches.iter_mut().find(|b| &b.party == to) {
        Some(b) => b.seats += seats,
        None => c.benches.push(Bench {
            party: to.clone(),
            seats,
        }),
    }
}
/// Move every seat of one party to another.
pub(super) fn hand_over(c: &mut Chamber, from: &PartyId, to: &PartyId) {
    let seats = c.seats_of(from);
    if seats == 0 {
        return;
    }
    c.benches.retain(|b| &b.party != from);
    match c.benches.iter_mut().find(|b| &b.party == to) {
        Some(b) => b.seats += seats,
        None => c.benches.push(Bench {
            party: to.clone(),
            seats,
        }),
    }
    sort_benches(std::slice::from_mut(c));
}
/// Houses a system of rule keeps. Elected systems always need a lower house; a junta
/// or a personal ruler who took over an elected country sends it home.
pub(super) fn convene(d: &CountryDefinition, p: &mut Polity) {
    let elected = p.regime.competitive();
    if elected {
        if p.chambers.iter().any(|c| c.kind == ChamberKind::Lower) {
            return;
        }
        let mut list: Vec<Chamber> = opening_chambers(d)
            .into_iter()
            .filter(|c| c.kind != ChamberKind::Consultative)
            .collect();
        if list.is_empty() {
            let share: Vec<(PartyId, i64)> = p
                .parties
                .iter()
                .map(|x| (x.id.clone(), i64::from(x.support)))
                .chain([(others(&d.id), i64::from(p.unaligned()))])
                .collect();
            list.push(Chamber {
                kind: ChamberKind::Lower,
                name: "National Assembly".into(),
                seats: 300,
                benches: benches(300, &share),
                power: ChamberPower::Equal,
            });
        }
        p.chambers = list;
    } else if p.regime == Regime::Military {
        p.chambers.clear();
    }
}
impl Polity {
    /// Notables chosen by the government, who advise and pass no laws.
    pub(in crate::strategy) fn appoint_council(&mut self, party: PartyId) {
        self.chambers.push(Chamber {
            kind: ChamberKind::Consultative,
            name: "Appointed Council".into(),
            seats: 60,
            benches: vec![Bench { party, seats: 60 }],
            power: ChamberPower::Advisory,
        });
    }
    /// Open or close houses after the constitution changed. The lower house keeps its members;
    /// a new upper house starts with the same balance.
    pub(in crate::strategy) fn rebuild_houses(&mut self, d: &CountryDefinition, to: Provision) {
        if self.regime.competitive() {
            convene(d, self);
        }
        match to {
            Provision::NoHouse if !self.regime.competitive() => self.chambers.clear(),
            Provision::OneHouse => self.chambers.retain(|c| c.kind != ChamberKind::Upper),
            Provision::WeakUpper | Provision::EqualHouses
                if self.chambers.iter().all(|c| c.kind != ChamberKind::Upper) =>
            {
                // An advisory council beside the lower house becomes the upper house.
                let council = |c: &&mut Chamber| c.kind == ChamberKind::Consultative;
                if self.chambers.len() > 1
                    && let Some(c) = self.chambers.iter_mut().find(council)
                {
                    c.kind = ChamberKind::Upper;
                } else if let Some(lower) = self.chambers.first() {
                    let share = |b: &Bench| (b.party.clone(), i64::from(b.seats));
                    let shares: Vec<(PartyId, i64)> = lower.benches.iter().map(share).collect();
                    self.chambers.push(Chamber {
                        kind: ChamberKind::Upper,
                        name: "Senate".into(),
                        seats: 100,
                        benches: benches(100, &shares),
                        power: ChamberPower::Delay,
                    });
                }
            }
            _ => {}
        }
        for c in &mut self.chambers {
            if c.kind == ChamberKind::Upper {
                c.power = if to == Provision::EqualHouses {
                    ChamberPower::Equal
                } else {
                    ChamberPower::Delay
                };
            }
        }
    }
}
pub(super) fn chambers_valid(chambers: &[Chamber]) -> bool {
    chambers.len() <= 2
        && chambers.iter().all(|c| {
            c.seats > 0
                && !c.name.is_empty()
                && c.benches.iter().all(|b| b.seats > 0)
                && c.benches.iter().map(|b| b.seats).sum::<i32>() == c.seats
                && c.benches
                    .iter()
                    .enumerate()
                    .all(|(i, b)| c.benches[..i].iter().all(|x| x.party != b.party))
        })
}
impl World {
    /// Name to show for a bench, including members outside the listed parties.
    pub fn party_name(&self, content: &Content, country: &CountryId, party: &PartyId) -> String {
        if let Some(p) = self.politics_of(country).and_then(|p| p.party(party)) {
            return p.name.clone();
        }
        content
            .country(country)
            .and_then(|d| d.party(party))
            .map_or_else(|| "Independents and others".into(), |p| p.name.clone())
    }
    /// How a party's benches lean on replacing today's law with this one, from
    /// -100 (all against) to 100 (all in favour). It comes from the groups the
    /// party speaks for. Members outside the listed parties follow the country's clout.
    pub fn party_stance(&self, country: &CountryId, party: &PartyId, law: Statute) -> i32 {
        let Some(p) = self.politics_of(country) else {
            return 0;
        };
        let leanings = self.law_leanings(country, law);
        let bloc = p
            .party(party)
            .filter(|_| p.regime.competitive() || p.parties.len() > 1)
            .map_or(&[][..], |x| &x.speaks_for);
        let lean = if !bloc.is_empty() {
            leanings
                .iter()
                .filter(|l| bloc.contains(&l.group))
                .map(|l| l.lean * 45)
                .sum::<i32>()
                / bloc.len() as i32
        } else if party == &others(country) {
            leanings.iter().map(|l| l.lean * l.clout).sum::<i32>() * 45 / 100
        } else {
            // Ruling parties of closed systems speak for whoever is in power.
            leanings
                .iter()
                .filter(|l| l.governs)
                .map(|l| l.lean * 45)
                .sum::<i32>()
                / p.coalition.len().max(1) as i32
        };
        lean.clamp(-100, 100)
    }
}
