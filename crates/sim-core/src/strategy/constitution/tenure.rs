//! How long a term lasts, and what a government gains and loses by lengthening its own.
use super::*;

/// Legitimacy lost by a government that postpones the vote on itself.
const OWN_TERM_COST: i32 = -10;

impl Provision {
    /// Years between regular votes; `None` where the text names no term.
    pub fn term_years(self) -> Option<u16> {
        Some(match self {
            Self::TermThree => 3,
            Self::TermFour => 4,
            Self::TermFive => 5,
            Self::TermSix => 6,
            Self::TermSeven => 7,
            _ => return None,
        })
    }
    pub(in crate::strategy) fn term_of(years: u16) -> Self {
        match years {
            0..=3 => Self::TermThree,
            4 => Self::TermFour,
            5 => Self::TermFive,
            6 => Self::TermSix,
            _ => Self::TermSeven,
        }
    }
}
/// The office whose term the constitution sets: a president who is elected apart from
/// parliament, otherwise parliament.
pub(in crate::strategy) fn term_office(
    id: &CountryId,
    regime: &Regime,
    answers: Provision,
) -> ElectedOffice {
    if elects_president(regime, answers)
        || *regime == Regime::Personalist && term_of_a_president(id)
    {
        ElectedOffice::Presidency
    } else {
        ElectedOffice::Lower
    }
}
/// Presidents of the tables in the last term their constitution allowed on 1 January 2000,
/// after a first full one: elected in 1993 and 1999 (Central African Republic), 1991 and
/// 1996 (Zambia, Sao Tome and Principe), 1992 and 1997 (Mali), 1994 and 1999 (Malawi,
/// Namibia, whose president also had an earlier term that was not counted).
const SECOND_TERM: &str = "CAF MLI MWI NAM STP ZMB";
/// Days a president of the tables had served by 1 January 2000, from the date of the next
/// vote; `None` where another office leads the government.
pub(in crate::strategy) fn served_before_2000(id: &CountryId, years: u16) -> Option<u32> {
    let kit = power_kit(&id.0).filter(|k| world_plans().iter().any(|p| p.code == k.code))?;
    let term = kit
        .terms
        .iter()
        .find(|t| t.office == ElectedOffice::Presidency)?;
    if !kit.facts.office.starts_with("President") || term.first == NO_DATE {
        return None;
    }
    let (year, month, day) = term.first;
    let next = crate::CivilDate::new(year, month, day)
        .and_then(crate::CivilDate::campaign_day)
        .ok()?;
    let full = u32::from(years) * 1461 / 4;
    let earlier = if SECOND_TERM.split(' ').any(|c| c == id.0) {
        full
    } else {
        0
    };
    Some(full.saturating_sub(next.units()) + earlier)
}
/// Whether voters choose a president, apart from the vote on parliament.
pub(in crate::strategy) fn elects_president(regime: &Regime, answers: Provision) -> bool {
    matches!(regime, Regime::Presidential | Regime::SemiPresidential)
        || answers == Provision::ClergyAndPresident
}
impl World {
    /// The office whose term the constitution of this country sets today.
    fn office_with_term(&self, id: &CountryId) -> ElectedOffice {
        let answers = self.provision(id, Article::Answers);
        term_office(id, &self.polity(id).regime, answers)
    }
    /// Years the constitution gives an office, if it says anything about it.
    pub(in crate::strategy) fn written_term(
        &self,
        id: &CountryId,
        office: ElectedOffice,
    ) -> Option<u16> {
        let b = self.basic_law(id)?;
        (self.office_with_term(id) == office)
            .then(|| b.provision(Article::TermLength).term_years())
            .flatten()
    }
    /// The next vote as it stands and as a longer term would move it. A shorter term counts
    /// from the next vote on, and so does a longer one once the campaign has begun.
    pub fn postponed_vote(
        &self,
        id: &CountryId,
        to: Provision,
    ) -> Option<(CampaignDay, CampaignDay)> {
        let p = self.politics_of(id)?;
        self.basic_law(id)?;
        let office = self.office_with_term(id);
        let more = to
            .term_years()?
            .checked_sub(self.written_term(id, office)?)
            .filter(|y| *y > 0)?;
        let e = &p.elections;
        if e.campaign
            .as_ref()
            .is_some_and(|c| c.offices.contains(&office))
        {
            return None;
        }
        let now = e.next(office)?;
        let last = CampaignDay::new(crate::MAX_DAY + 1460);
        let then = years_after(now, more).min(last);
        (then > now).then_some((now, then))
    }
    /// Whether an elected government would postpone the vote on itself.
    pub(in crate::strategy) fn own_term(&self, id: &CountryId, to: Provision) -> bool {
        self.polity(id).regime.competitive() && self.postponed_vote(id, to).is_some()
    }
    /// Called before the article is written, while the old term still stands.
    pub(in crate::strategy) fn postpone_vote(&mut self, id: &CountryId, to: Provision) {
        let Some((now, then)) = self.postponed_vote(id, to) else {
            return;
        };
        let resented = self.own_term(id, to);
        let office = self.office_with_term(id);
        if self.deciding_office(id) == Some(office) {
            self.countries.get_mut(id).expect("country").next_election = Some(then);
            self.sync_calendar(id);
        } else {
            let e = &mut self.polity_mut(id).elections;
            for c in e.calendar.iter_mut().filter(|c| c.office == office) {
                c.day = then;
            }
            e.calendar.sort_by_key(|c| (c.day, c.office));
        }
        if resented {
            let why = "The government lengthened its own term";
            self.group_remember(id, MemoryTopic::Legitimacy, OWN_TERM_COST, 1460, why);
            self.group_remember(id, MemoryTopic::Unrest, 5, 540, why);
            for kind in [GroupKind::Civic, GroupKind::Professionals] {
                self.group_remember(id, MemoryTopic::Group(kind), -8, 1095, why);
            }
            self.world_opinion(id, -3);
        }
        self.record_politics(
            id,
            true,
            format!(
                "The term becomes longer. The vote due on {} is now due on {}.",
                spelled(now),
                spelled(then)
            ),
        );
    }
    /// What an own longer term means, for the forecast.
    pub(in crate::strategy) fn tenure_lines(&self, id: &CountryId, to: Provision) -> Vec<String> {
        let Some((now, then)) = self.postponed_vote(id, to) else {
            return if to.article() == Article::TermLength {
                vec!["Counts from the next vote on".into()]
            } else {
                vec![]
            };
        };
        let mut out = vec![format!(
            "The vote due on {} moves to {}",
            spelled(now),
            spelled(then)
        )];
        if self.own_term(id, to) {
            out.push(format!(
                "{} legitimacy for 4 years: the government lengthens its own term",
                format!("{OWN_TERM_COST}").replace('-', "−")
            ));
        }
        out
    }
    /// Who objects to a law that breaks the constitution, for the forecast.
    pub(in crate::strategy) fn conflict_lines(&self, id: &CountryId, law: Statute) -> Vec<String> {
        let Some(article) = self.law_conflict(id, law) else {
            return vec![];
        };
        let who = [
            GroupKind::Civic,
            GroupKind::Professionals,
            GroupKind::CivilService,
        ];
        let who: Vec<String> = who.iter().map(|k| k.label().to_lowercase()).collect();
        let courts = self.conflict_risk(id, law);
        vec![
            format!(
                "Against the constitution: {}, {}",
                article.article().label().to_lowercase(),
                article.label().to_lowercase()
            ),
            format!("Objections to the breach from {}", who.join(", ")),
            "−6 legitimacy for 3 years if it comes into force".into(),
            if courts > 0 {
                format!("{courts}% risk that judges take it up")
            } else {
                "No court is able to stop it".into()
            },
        ]
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn campaign(player: &str) -> (Content, World, CountryId) {
        let content = Content::grand_strategy_bundled().unwrap();
        let me = CountryId(player.into());
        let world = World::new(&content, me.clone(), 7).unwrap();
        (content, world, me)
    }
    #[test]
    fn a_longer_term_postpones_the_vote_and_costs_trust() {
        let (content, mut world, me) = campaign("DEU");
        let before = world.countries[&me].next_election.unwrap();
        let to = Provision::TermFive;
        assert!(world.tenure_lines(&me, to)[1].starts_with("−10 legitimacy"));
        let stage = &world.amendment_road(&me, AmendRoute::Regular)[1];
        let why = world.amendment_reasons(&me, to, stage, 0);
        assert!(why.iter().any(|(l, v)| l.contains("own term") && *v < 0));
        let trust = |w: &World| -> i32 {
            let list = w.legitimacy_reasons(&me);
            list.iter().map(|(_, v)| v).sum()
        };
        let trusted = trust(&world);
        world.settle_amendment(&content, &me, to, AmendRoute::Regular);
        let after = world.countries[&me].next_election.unwrap();
        assert_eq!(after, years_after(before, 1));
        let office = world.deciding_office(&me).unwrap();
        assert_eq!(world.polity(&me).elections.next(office), Some(after));
        assert_eq!(world.next_term(&me), Some(years_after(world.day, 5)));
        assert!(trust(&world) < trusted);
        world.validate(&content).unwrap();
    }
    #[test]
    fn a_bill_goes_on_when_the_house_it_waits_for_is_abolished() {
        for code in ["USA", "GBR", "DEU", "BRA"] {
            let (content, mut world, me) = campaign(code);
            let now = world.polity(&me).law(Statute::FreePress.category());
            let mut laws = Statute::ALL.iter().copied();
            let law = laws
                .find(|l| l.category() == Statute::FreePress.category() && *l != now)
                .unwrap();
            let next = CampaignDay::new(world.day.units() + 30);
            let mut bill = Bill::new(law, world.day, next);
            bill.phase = world.bill_route(&me, &bill).len() as u8 - 1;
            world.polity_mut(&me).bill = Some(bill);
            world.validate(&content).unwrap();
            world.settle_amendment(&content, &me, Provision::OneHouse, AmendRoute::Regular);
            assert_eq!(world.polity(&me).chambers.len(), 1, "{code}");
            world.validate(&content).unwrap();
        }
    }
    #[test]
    fn an_advisory_council_becomes_the_upper_house() {
        let (content, mut world, me) = campaign("EGY");
        let council = world.polity(&me).chambers[1].clone();
        assert_eq!(council.kind, ChamberKind::Consultative);
        world.settle_amendment(&content, &me, Provision::EqualHouses, AmendRoute::Regular);
        world.validate(&content).unwrap();
        let houses = &world.polity(&me).chambers;
        assert_eq!(houses.len(), 2);
        assert_eq!(
            (houses[1].kind, houses[1].power),
            (ChamberKind::Upper, ChamberPower::Equal)
        );
        assert_eq!(
            (&houses[1].name, &houses[1].benches),
            (&council.name, &council.benches)
        );
    }
    #[test]
    fn a_shorter_term_counts_from_the_next_vote() {
        let (content, mut world, me) = campaign("FRA");
        let office = ElectedOffice::Presidency;
        let before = world.polity(&me).elections.next(office);
        assert_eq!(world.written_term(&me, office), Some(7));
        world.settle_amendment(&content, &me, Provision::TermFive, AmendRoute::Regular);
        assert_eq!(world.polity(&me).elections.next(office), before);
        assert_eq!(world.written_term(&me, office), Some(5));
        // Parliament keeps its own calendar where a president is elected.
        assert_eq!(world.written_term(&me, ElectedOffice::Lower), None);
    }
    #[test]
    fn the_five_year_reform_is_written_into_the_french_constitution() {
        let (content, mut world, me) = campaign("FRA");
        world.focus_complete(&content, &me, "fra_quinquennat");
        assert_eq!(
            world.provision(&me, Article::TermLength),
            Provision::TermFive
        );
        assert_eq!(world.written_term(&me, ElectedOffice::Presidency), Some(5));
    }
    fn elect(content: &Content, world: &mut World, id: &CountryId) -> ElectionResult {
        world.countries.get_mut(id).unwrap().next_election = Some(world.day);
        world.sync_calendar(id);
        world.hold_deciding_election(content, id).unwrap();
        world.countries.get_mut(id).unwrap().next_election = world.next_term(id);
        world.sync_calendar(id);
        let results = &world.polity(id).elections.results;
        let last = |r: &&ElectionResult| r.office == ElectedOffice::Presidency;
        results.iter().rev().find(last).unwrap().clone()
    }
    #[test]
    fn any_republic_with_a_president_can_adopt_or_drop_an_electoral_college() {
        for code in ["BRA", "RUS"] {
            let (content, mut world, me) = campaign(code);
            assert!(!elect(&content, &mut world, &me).electors);
            world.settle_amendment(&content, &me, Provision::Electors, AmendRoute::Regular);
            let result = elect(&content, &mut world, &me);
            assert!(result.electors, "{code}");
            let (first, a, _, b) = result.decider.unwrap();
            assert_eq!(first, result.winner);
            assert!(a >= b && a + b <= world.electors(&me), "{code}: {a} {b}");
            world.validate(&content).unwrap();
        }
        let (content, mut world, me) = campaign("USA");
        assert_eq!(world.electors(&me), 538);
        assert!(elect(&content, &mut world, &me).electors);
        world.settle_amendment(&content, &me, Provision::PopularVote, AmendRoute::Regular);
        assert!(!elect(&content, &mut world, &me).electors);
    }
    #[test]
    fn any_theocracy_can_have_or_abolish_an_elected_president() {
        let content = Content::grand_strategy_world().unwrap();
        let president = ElectedOffice::Presidency;
        let mut world = World::new(&content, CountryId("AFG".into()), 7).unwrap();
        let (afg, irn) = (CountryId("AFG".into()), CountryId("IRN".into()));
        assert_eq!(world.polity(&afg).elections.next(president), None);
        assert!(world.polity(&irn).elections.next(president).is_some());
        let with = Provision::ClergyAndPresident;
        world.settle_amendment(&content, &afg, with, AmendRoute::Regular);
        world.settle_amendment(&content, &irn, Provision::ToClergy, AmendRoute::Regular);
        let vote = CampaignDay::new(365);
        assert_eq!(world.polity(&afg).elections.next(president), Some(vote));
        assert!(world.polity(&afg).elections.president.is_some());
        assert_eq!(world.polity(&irn).elections.next(president), None);
        assert_eq!(world.polity(&irn).elections.president, None);
        world.validate(&content).unwrap();
        // It is a vote, though the ruler still names every assembly.
        assert!(world.appointed_house(&afg) && !world.appoints(&afg, president));
        // Hold the vote tomorrow instead of simulating a year.
        let calendar = &mut world.polity_mut(&afg).elections.calendar;
        for c in calendar.iter_mut().filter(|c| c.office == president) {
            c.day = CampaignDay::new(1);
        }
        calendar.sort_by_key(|c| (c.day, c.office));
        world.advance(&content, DaySpan::new(2)).unwrap();
        let held = &world.polity(&afg).elections.results;
        assert!(held.iter().any(|r| r.office == president), "{held:?}");
    }
    #[test]
    fn any_parliament_can_change_how_votes_become_seats() {
        let largest = |world: &World, me: &CountryId| {
            let seats = world.projected_seats(me);
            let all: i32 = seats.iter().map(|b| b.seats).sum();
            (1000 * seats[0].seats / all, seats.len())
        };
        for code in ["GBR", "DEU", "CAN", "KOR"] {
            let (content, mut world, me) = campaign(code);
            let put = |world: &mut World, to| {
                world.settle_amendment(&content, &me, to, AmendRoute::Regular);
                world.validate(&content).unwrap();
                largest(world, &me)
            };
            // A law on proportional elections comes before the article.
            if world.law_in_force(&me, LawCategory::Ballot) == Statute::ProportionalBallot {
                let bar = world.amendment_bar(&me, Provision::Districts, AmendRoute::Assembly);
                assert!(bar.unwrap_err().contains("election law"), "{code}");
                let laws = &mut world.polity_mut(&me).laws;
                laws.insert(LawCategory::Ballot, Statute::OpenBallot);
            }
            let districts = put(&mut world, Provision::Districts);
            put(&mut world, Provision::PartyLists);
            let open = put(&mut world, Provision::NoBar);
            let closed = put(&mut world, Provision::TenPercent);
            assert!(districts.0 > open.0, "{code}: {districts:?} {open:?}");
            assert!(closed.1 <= open.1, "{code}: {closed:?} {open:?}");
            assert_eq!(world.threshold(&me), 100, "{code}");
            // Lists that even out the districts give the same house as lists alone.
            assert_eq!(put(&mut world, Provision::BalancedLists), closed, "{code}");
        }
    }
    #[test]
    fn whoever_may_dismiss_the_cabinet_decides_which_vote_counts() {
        for (code, to, office) in [
            ("FRA", Provision::PresidentLeads, ElectedOffice::Presidency),
            ("RUS", Provision::ToBoth, ElectedOffice::Lower),
        ] {
            let (content, mut world, me) = campaign(code);
            assert_ne!(world.deciding_office(&me), Some(office), "{code}");
            world.settle_amendment(&content, &me, to, AmendRoute::Regular);
            assert_eq!(world.deciding_office(&me), Some(office), "{code}");
            let day = world.polity(&me).elections.next(office);
            assert_eq!(world.countries[&me].next_election, day, "{code}");
            world.validate(&content).unwrap();
        }
    }
    #[test]
    fn an_older_save_takes_the_values_that_now_describe_it() {
        let (content, mut world, me) = campaign("USA");
        let irn = CountryId("IRN".into());
        let fresh = world.clone();
        let charters = &mut world.st_mut().charters;
        charters.edition = 0;
        let mut put = |id: &CountryId, p: Provision| {
            let b = charters.countries.get_mut(id).unwrap();
            b.provisions.insert(p.article(), p);
        };
        put(&me, Provision::PopularVote);
        put(&irn, Provision::ToClergy);
        put(&CountryId("RUS".into()), Provision::ToBoth);
        put(&CountryId("UKR".into()), Provision::ToBoth);
        let bytes = crate::persistence::encode(&world, &content).unwrap();
        let loaded = crate::persistence::decode(&bytes, &content).unwrap();
        assert_eq!(loaded.hash(), fresh.hash());
    }
    #[test]
    fn terms_served_before_the_campaign_count() {
        let served = |code: &str, years| served_before_2000(&CountryId(code.into()), years);
        // Mali voted in 1992 and 1997: one full term and more than half of the second.
        let mali = served("MLI", 5).unwrap();
        assert!((1826 + 800..1826 + 1100).contains(&mali), "{mali}");
        // Bolivia's president took office in 1997 and is in the first term.
        let bolivia = served("BOL", 5).unwrap();
        assert!((800..1100).contains(&bolivia), "{bolivia}");
        // Parliaments decide elsewhere, and the first countries keep their own record.
        assert_eq!(served("SWE", 4), None);
        assert_eq!(served("USA", 4), None);
        assert_eq!(served("POL", 5), None);
    }
    #[test]
    fn a_breach_by_law_is_announced_beforehand() {
        let (_, world, me) = campaign("USA");
        let lines = world.conflict_lines(&me, Statute::StatePress);
        assert_eq!(lines.len(), 4, "{lines:?}");
        assert!(lines[1].contains("civic"), "{lines:?}");
        assert!(world.conflict_lines(&me, Statute::FreePress).is_empty());
    }
    #[test]
    fn a_new_constitution_leaves_an_announced_vote_standing() {
        for to in [
            Provision::ToBoth,
            Provision::PresidentLeads,
            Provision::TermSeven,
        ] {
            let (content, mut world, me) = campaign("UKR");
            let from = if to == Provision::ToBoth {
                Provision::PresidentLeads
            } else {
                Provision::ToBoth
            };
            world.settle_amendment(&content, &me, from, AmendRoute::Regular);
            world.advance(&content, crate::DaySpan::new(400)).unwrap();
            world.countries.get_mut(&me).unwrap().legislative_support = 70;
            world
                .issue(&content, crate::Action::RequestElection)
                .unwrap();
            world.advance(&content, crate::DaySpan::new(10)).unwrap();
            let vote = world.countries[&me].next_election.unwrap();
            let authority = world.countries[&me].electoral_authority.as_ref().unwrap();
            assert_eq!(authority.announced().unwrap().vote_day, vote);
            world.settle_amendment(&content, &me, to, AmendRoute::Regular);
            assert_eq!(world.countries[&me].next_election, Some(vote), "{to:?}");
            world.validate(&content).unwrap();
            let left = vote.units() + 5 - world.day.units();
            world.advance(&content, crate::DaySpan::new(left)).unwrap();
            world.validate(&content).unwrap();
            let authority = world.countries[&me].electoral_authority.as_ref().unwrap();
            assert!(authority.announced().is_none(), "the vote was held");
        }
    }
}
