//! States and governments on 1 January 2000: laws that income, region and regime do not
//! tell, terms already served, ties between governments, and what the world knew about them.
//! Levels and points are authored game values.
use super::*;

/// States with a federal constitution among the countries built from the tables.
/// <https://en.wikipedia.org/wiki/Federation>
pub(in crate::strategy) const FEDERAL: &str =
    "ARE ARG AUS AUT BEL BIH CHE COM ETH MEX MYS NGA SRB VEN";

/// Countries whose state had lost most of its territory or services to war.
pub(in crate::strategy) const COLLAPSED: &str = "AFG AGO COD SLE SOM";

/// Countries held by armed factions, none of which governed.
pub(in crate::strategy) const FACTIONS: &str = "SOM";

/// States that kept a command economy, a secret police and a party army without being ruled
/// by a single communist party.
pub(in crate::strategy) const STATE_SOCIALISM: &str = "BLR IRQ LBY SYR TKM UZB";

/// European countries without compulsory service: Belgium ended it on 1 March 1995, Ireland
/// and Luxembourg had volunteers. No dated source was found for the Netherlands, Malta and
/// Iceland, which therefore keep the usual law of the region.
/// <https://en.wikipedia.org/wiki/Conscription>
pub(in crate::strategy) const NO_DRAFT: &str = "BEL IRL LUX";

/// Service for nearly everyone, outside the former Soviet Union.
pub(in crate::strategy) const NATIONAL_SERVICE: &str = "CHE ERI ISR SGP TWN";

/// One rate of income tax: Estonia, Lithuania since 1995 and Latvia since 1997.
/// <https://en.wikipedia.org/wiki/Flat_tax>
pub(in crate::strategy) const FLAT_TAX: &str = "EST LTU LVA";

/// Employees sit on the boards of large companies by law.
pub(in crate::strategy) const WORKERS_ON_BOARDS: &str = "AUT DNK LUX NLD NOR SWE";

/// Health care for every resident, paid from taxes.
pub(in crate::strategy) const UNIVERSAL_CARE: &str = "DNK ISL NLD NOR SWE";

/// Health care through competing or occupational funds.
pub(in crate::strategy) const HEALTH_FUNDS: &str = "AUT BEL CHE ISR LUX NLD";

/// Pensions saved in personal accounts as the main scheme. Other countries that had begun
/// to mix such accounts with a public pension are not listed.
pub(in crate::strategy) const PENSION_ACCOUNTS: &str = "CHL KAZ MEX SGP";

/// Entry for work by skills.
pub(in crate::strategy) const SKILLED_ENTRY: &str = "AUS NZL SGP";

/// Successors of the Soviet Union that had handed most farmland to families.
pub(in crate::strategy) const PRIVATE_FARMLAND: &str = "ARM";

/// Law under which women needed a male guardian, outside the Gulf monarchies.
pub(in crate::strategy) const GUARDIANSHIP: &str = "AFG";

/// Powers that counted as closed societies. The smaller states are in `org/data.rs`.
pub(in crate::strategy) const CLOSED_POWERS: &str = "CHN IRN MMR PAK PRK SAU";

/// Laws on leaving the country, choosing where to live and forced labour, where they were
/// not free: passports by application, household registration and re-education through labour
/// in China; the exit card of Cuba (until 2013) and permits to settle in its capital since
/// 1997; work for the army and the state in Myanmar, found by an inquiry of the International
/// Labour Organization in 1998; exit visas (until 2019) and residence permits, enforced again
/// after February 1999, in Uzbekistan; residence permits in Vietnam, Belarus, Kyrgyzstan and,
/// until its court struck them down in 2001, Ukraine.
/// <https://en.wikipedia.org/wiki/Travel_visa#Exit_visas>,
/// <https://en.wikipedia.org/wiki/Propiska_in_the_Soviet_Union>,
/// <https://en.wikipedia.org/wiki/H%E1%BB%99_kh%E1%BA%A9u>
pub(in crate::strategy) const PEOPLE_LAWS: &[(&str, [Statute; 3])] = &[
    (
        "CHN",
        [
            Statute::ExitPermits,
            Statute::ResidencePermits,
            Statute::PrisonLabour,
        ],
    ),
    (
        "PRK",
        [
            Statute::NoDeparture,
            Statute::FixedResidence,
            Statute::PrisonLabour,
        ],
    ),
    (
        "CUB",
        [
            Statute::ExitPermits,
            Statute::ResidencePermits,
            Statute::FreeLabour,
        ],
    ),
    (
        "MMR",
        [
            Statute::ExitPermits,
            Statute::FreeResidence,
            Statute::PrisonLabour,
        ],
    ),
    (
        "UZB",
        [
            Statute::ExitPermits,
            Statute::ResidencePermits,
            Statute::FreeLabour,
        ],
    ),
    (
        "VNM",
        [
            Statute::FreeDeparture,
            Statute::ResidencePermits,
            Statute::FreeLabour,
        ],
    ),
    (
        "BLR",
        [
            Statute::FreeDeparture,
            Statute::ResidencePermits,
            Statute::FreeLabour,
        ],
    ),
    (
        "KGZ",
        [
            Statute::FreeDeparture,
            Statute::ResidencePermits,
            Statute::FreeLabour,
        ],
    ),
    (
        "UKR",
        [
            Statute::FreeDeparture,
            Statute::ResidencePermits,
            Statute::FreeLabour,
        ],
    ),
];

/// Presidents of the tables in the last term their constitution allowed on 1 January 2000,
/// after a first full one: elected in 1993 and 1999 (Central African Republic), 1991 and
/// 1996 (Zambia, Sao Tome and Principe), 1992 and 1997 (Mali), 1994 and 1999 (Malawi,
/// Namibia, whose president also had an earlier term that was not counted).
pub(in crate::strategy) const SECOND_TERM: &str = "CAF MLI MWI NAM STP ZMB";

/// Days the leader of 2000 had already served where the kits do not tell. Leaders took
/// office on 20 January 1993 (United States), 1 January 1995 (Brazil), 31 December 1999
/// (Russia), 14 June 1999 (South Africa), 19 July 1994 (Ukraine) and 25 February 1998
/// (South Korea). How many terms are allowed is an article of the constitution.
pub(in crate::strategy) const SERVED_BEFORE_2000: &[(&str, u32)] = &[
    ("USA", 2537),
    ("BRA", 1826),
    ("RUS", 1),
    ("ZAF", 201),
    ("UKR", 1992),
    ("KOR", 675),
];

/// Country, the party leader the content pack of 2000 names, and who led it on 1 January.
pub(in crate::strategy) const LEADER_OF_1999: (&str, &str, &str) =
    ("USA", "George W. Bush", "Dennis Hastert");

/// Host of the Olympic Games of 2004, chosen in 1997.
pub(in crate::strategy) const GAMES_HOST: &str = "GRC";

/// Governments whose "no" blocks a binding resolution.
pub const PERMANENT_MEMBERS: [&str; 5] = ["CHN", "FRA", "GBR", "RUS", "USA"];

/// Two of them whose missions the first edition of the world left out. A save begun with it
/// is read with it; see `Content::earlier_roster`.
pub(in crate::strategy) const LATER_MISSIONS: [&str; 2] = ["FRA", "RUS"];

/// Infamy each power starts with: how the others already regard its conduct.
pub(in crate::strategy) const OPENING_INFAMY: [(&str, i32); 6] = [
    ("PRK", 32),
    ("MMR", 20),
    ("IRN", 18),
    ("RUS", 14),
    ("USA", 8),
    ("CHN", 8),
];

/// Forces of 500 or more stationed abroad: active duty personnel of the United States on
/// 31 December 1999. Only allies by treaty count; troops in Bahrain, Bosnia, Egypt, Kuwait,
/// Saudi Arabia, Macedonia and Serbia served without one.
/// <https://webarchive.library.unt.edu/web/20130115094512/http://siadapp.dmdc.osd.mil/personnel/M05/hst1299.pdf>
pub(in crate::strategy) const BASES_ABROAD: &[(&str, &str)] =
    &[("USA", "BEL DEU ESP GBR ISL ITA JPN KOR NLD PRT TUR")];

/// Alliances that bind only the first side to fight for the second: the treaty of 1960
/// between Japan and the United States.
pub(in crate::strategy) const GUARANTEES: &[(&str, &str)] = &[("USA", "JPN")];

/// Measures one government had in force against another.
pub(in crate::strategy) struct SanctionsOf2000 {
    pub by: &'static str,
    pub target: &'static str,
    pub measures: &'static [SanctionMeasure],
    pub reason: SanctionReason,
    pub demand: SanctionDemand,
}
pub(in crate::strategy) fn sanctions_of_2000(a: &str, b: &str) -> Option<&'static SanctionsOf2000> {
    let mut all = SANCTIONS_OF_2000.iter();
    all.find(|s| (s.by, s.target) == (a, b) || (s.target, s.by) == (a, b))
}
const fn sanctions(
    by: &'static str,
    target: &'static str,
    measures: &'static [SanctionMeasure],
    reason: SanctionReason,
    demand: SanctionDemand,
) -> SanctionsOf2000 {
    SanctionsOf2000 {
        by,
        target,
        measures,
        reason,
        demand,
    }
}
/// Measures the first edition of the world left out, like [`LATER_MISSIONS`].
pub(in crate::strategy) const LATER_SANCTIONS: [(&str, &str); 6] = [
    ("AFG", "USA"),
    ("GBR", "IRQ"),
    ("IRQ", "USA"),
    ("LBY", "USA"),
    ("SDN", "USA"),
    ("SRB", "USA"),
];
use SanctionDemand as D;
use SanctionMeasure as M;
use SanctionReason as R;
/// Bans on trade, investment or arms. Comprehensive American embargoes: Cuba (1962), Iran
/// (1995), North Korea (1950), Libya (1986), Sudan (1997), Serbia (1999) and the part of
/// Afghanistan under the Taliban (1999). Those of the United Nations bind every state: the
/// embargo on Iraq (1990) is carried here by the two that enforced it. The United Nations
/// had suspended theirs on Libya in April 1999. Arms embargoes of the European Union and of
/// the United Nations on parties to civil wars are left out: a case closes most dealings
/// between two governments, which those did not. Packages follow the sources; reasons and
/// demands are authored.
/// <https://www.sipri.org/databases/embargoes>,
/// <https://uu.se/en/department/peace-and-conflict-research/research/spits/the-spits-sanctions-list/terminated-sanctions>,
/// <https://en.wikipedia.org/wiki/Libya%E2%80%93United_States_relations>,
/// <https://en.wikipedia.org/wiki/Sudan%E2%80%93United_States_relations>,
/// <https://en.wikipedia.org/wiki/International_sanctions_against_Yugoslavia>,
/// <https://en.wikipedia.org/wiki/United_Nations_Security_Council_Resolution_1267>
#[rustfmt::skip]
static SANCTIONS_OF_2000: [SanctionsOf2000; 11] = [
    sanctions("USA", "IRN", M::ALL, R::Hostility, D::HaltProgramme),
    sanctions("USA", "PRK", M::ALL, R::Hostility, D::HaltProgramme),
    sanctions("USA", "CUB", M::ALL, R::Repression, D::Reform),
    sanctions("USA", "MMR", &[M::Travel, M::Arms, M::Finance], R::Repression, D::Reform),
    sanctions("GBR", "MMR", &[M::Travel, M::Arms], R::Repression, D::Reform),
    sanctions("USA", "IRQ", M::ALL, R::Aggression, D::HaltProgramme),
    sanctions("GBR", "IRQ", M::ALL, R::Aggression, D::HaltProgramme),
    sanctions("USA", "LBY", M::ALL, R::Hostility, D::MendRelations),
    sanctions("USA", "SDN", M::ALL, R::Hostility, D::MendRelations),
    sanctions("USA", "SRB", M::ALL, R::Repression, D::Reform),
    sanctions("USA", "AFG", M::ALL, R::Hostility, D::MendRelations),
];

/// Pairs that did not simply keep embassies on 1 January 2000. The levels simplify
/// well-known facts: where one side had an office and the other did not, or where an
/// ambassador covered the country from a neighbour, one level stands for both.
/// `Mission` entries are an authored judgement about size, not a record.
pub(in crate::strategy) const DIPLOMATIC_TIES: &[(&str, &str, Ties, &str)] = &[
    (
        "BRA",
        "MMR",
        Ties::Charge,
        "Relations exist, but the ambassadors cover the country from a neighbouring capital.",
    ),
    (
        "BRA",
        "PRK",
        Ties::Severed,
        "No diplomatic relations have ever been established.",
    ),
    (
        "CUB",
        "MMR",
        Ties::Charge,
        "Relations exist, but the ambassadors cover the country from a neighbouring capital.",
    ),
    (
        "CUB",
        "SAU",
        Ties::Charge,
        "Relations exist, but neither keeps a resident ambassador.",
    ),
    (
        "CUB",
        "USA",
        Ties::Interests,
        "No embassies since 1961. Each has kept an interests section in the other capital since 1977.",
    ),
    (
        "DEU",
        "FRA",
        Ties::Mission,
        "One of the closest working relationships between any two governments.",
    ),
    (
        "DEU",
        "PRK",
        Ties::Interests,
        "No full relations yet. Germany keeps an office in Pyongyang under another flag.",
    ),
    (
        "DEU",
        "USA",
        Ties::Mission,
        "A very large mission on both sides since the Cold War.",
    ),
    (
        "FRA",
        "PRK",
        Ties::Severed,
        "France has never established diplomatic relations with the government in Pyongyang.",
    ),
    (
        "GBR",
        "PRK",
        Ties::Severed,
        "No diplomatic relations have been established yet.",
    ),
    (
        "GBR",
        "USA",
        Ties::Mission,
        "Among the largest missions either country runs.",
    ),
    (
        "IRN",
        "MMR",
        Ties::Charge,
        "Relations exist, but the ambassadors cover the country from a neighbouring capital.",
    ),
    (
        "IRN",
        "USA",
        Ties::Interests,
        "Relations were broken in 1980. Switzerland and Pakistan look after each side's interests.",
    ),
    (
        "JPN",
        "PRK",
        Ties::Severed,
        "No diplomatic relations have ever been established.",
    ),
    (
        "JPN",
        "USA",
        Ties::Mission,
        "A very large mission on both sides since the alliance was signed.",
    ),
    (
        "MMR",
        "PRK",
        Ties::Severed,
        "Myanmar broke off relations after the Rangoon bombing of 1983.",
    ),
    (
        "MMR",
        "SAU",
        Ties::Severed,
        "No diplomatic relations have been established yet.",
    ),
    (
        "MMR",
        "USA",
        Ties::Charge,
        "The United States has sent no ambassador since 1990, only a chargé d'affaires.",
    ),
    (
        "MMR",
        "ZAF",
        Ties::Charge,
        "Relations are new, and the ambassadors cover the country from elsewhere.",
    ),
    (
        "PRK",
        "SAU",
        Ties::Severed,
        "No diplomatic relations have ever been established.",
    ),
    (
        "PRK",
        "USA",
        Ties::Severed,
        "The two have never had diplomatic relations. A back channel runs through New York.",
    ),
    (
        "PRK",
        "ZAF",
        Ties::Charge,
        "Relations date from 1998 and neither keeps a resident ambassador.",
    ),
    (
        "GBR",
        "IRN",
        Ties::Embassy,
        "Ambassadors returned to both capitals only in 1999.",
    ),
    (
        "CHN",
        "ZAF",
        Ties::Embassy,
        "Full relations began in 1998, when South Africa moved its embassy from Taipei to Beijing.",
    ),
];

/// Pairs without ordinary relations in the smaller states: one country, the others, and why.
/// Not settled by the sources and therefore left to the opinion of the two: Britain with
/// Iraq and Libya, Armenia with Azerbaijan, Eritrea with Ethiopia, both Koreas, and the
/// states that recognised Taiwan.
/// <https://en.wikipedia.org/wiki/International_recognition_of_Israel>,
/// <https://en.wikipedia.org/wiki/Serbia%E2%80%93United_States_relations>,
/// <https://en.wikipedia.org/wiki/Iraq%E2%80%93United_States_relations>,
/// <https://en.wikipedia.org/wiki/Libya%E2%80%93United_States_relations>,
/// <https://en.wikipedia.org/wiki/Afghanistan%E2%80%93United_States_relations>,
/// <https://en.wikipedia.org/wiki/Bhutan%E2%80%93United_States_relations>,
/// <https://en.wikipedia.org/wiki/Armenia%E2%80%93Turkey_relations>,
/// <https://en.wikipedia.org/wiki/Cyprus%E2%80%93Turkey_relations>
pub(in crate::strategy) const DISTANT_TIES: &[(&str, &str, Ties, &str)] = &[
    (
        "ISR",
        "AFG BGD BRN COM DJI DZA IDN IRQ KWT LBN LBY MYS PAK PRK SAU SDN SOM SYR YEM ARE BHR BTN",
        Ties::Severed,
        "No diplomatic relations have been established.",
    ),
    (
        "ISR",
        "CUB GIN IRN MDV MLI NER TCD",
        Ties::Severed,
        "Diplomatic relations were broken off and have not been restored.",
    ),
    (
        "ISR",
        "MAR OMN QAT TUN",
        Ties::Interests,
        "Small liaison or trade offices have been open since the middle of the 1990s.",
    ),
    (
        "USA",
        "IRQ",
        Ties::Severed,
        "Relations were broken off after the invasion of Kuwait in 1990.",
    ),
    (
        "USA",
        "SRB",
        Ties::Severed,
        "Relations were broken off on 23 March 1999.",
    ),
    (
        "USA",
        "LBY",
        Ties::Severed,
        "The American embassy staff left Tripoli after December 1979.",
    ),
    (
        "USA",
        "AFG",
        Ties::Severed,
        "The American embassy in Kabul closed in January 1989.",
    ),
    (
        "USA",
        "BTN",
        Ties::Severed,
        "The two have no formal diplomatic relations.",
    ),
    (
        "TUR",
        "ARM",
        Ties::Severed,
        "Turkey recognised Armenia in 1991 but established no relations.",
    ),
    (
        "TUR",
        "CYP",
        Ties::Severed,
        "No relations since the division of the island in 1974.",
    ),
];

/// Unions that treaties in force on 1 January 2000 rule out: the state, the powers
/// (none means everybody) and the treaty.
pub(in crate::strategy) const FORBIDDEN_UNIONS: [(&str, &[&str], &str); 2] = [
    (
        "AUT",
        &["DEU"],
        "The State Treaty of 1955 forbids a union with Germany",
    ),
    (
        "CYP",
        &[],
        "The Treaty of Guarantee of 1960 forbids a union with any state",
    ),
];

/// Close ties that existed on 1 January 2000. The step is a game reading of them.
pub(in crate::strategy) const ASSOCIATED_STATES: [(&str, &str); 6] = [
    // Treaty on the Creation of a Union State, signed on 8 December 1999.
    ("BLR", "RUS"),
    // Treaty of Friendship of 1949: Bhutan is guided by India in its external relations.
    ("BTN", "IND"),
    // Southern African Customs Union.
    ("BWA", "ZAF"),
    ("LSO", "ZAF"),
    ("NAM", "ZAF"),
    ("SWZ", "ZAF"),
];

/// Order in which members took the chair of the Council of the European Union, from the
/// first half of 2000.
pub(in crate::strategy) const CHAIR_ORDER: [&str; 15] = [
    "PRT", "FRA", "SWE", "BEL", "ESP", "DNK", "GRC", "ITA", "IRL", "NLD", "LUX", "GBR", "AUT",
    "FIN", "DEU",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_of_2000_reach_every_playable_country_they_name() {
        let content = Content::grand_strategy_world().unwrap();
        let world = World::new(&content, CountryId("BRA".into()), 7).unwrap();
        let state = world.strategy.as_ref().unwrap();
        for s in &SANCTIONS_OF_2000 {
            let (by, target) = (CountryId(s.by.into()), CountryId(s.target.into()));
            assert!(
                state.has_pact(&by, &target, Pact::Sanctions),
                "{by:?} {target:?}"
            );
            let r = state.relation(&by, &target).unwrap();
            assert_eq!(r.sanctioned_by.as_ref(), Some(&by));
            let cases = &state.trade.sanctions;
            let case = cases.iter().find(|c| c.by == by && c.target == target);
            assert_eq!(case.unwrap().measures, s.measures);
        }
        let pacts = state.relations.iter();
        let count = pacts.filter(|r| r.pacts.contains(&Pact::Sanctions)).count();
        assert_eq!(count, SANCTIONS_OF_2000.len());
    }
    #[test]
    fn allies_host_the_forces_that_were_there() {
        let content = Content::grand_strategy_world().unwrap();
        let world = World::new(&content, CountryId("BRA".into()), 7).unwrap();
        let usa = CountryId("USA".into());
        let sc = &world.strategy.as_ref().unwrap().statecraft;
        let mut hosts: Vec<&str> = sc.bases_of(&usa).map(|c| c.0.as_str()).collect();
        hosts.sort_unstable();
        assert_eq!(hosts.join(" "), BASES_ABROAD[0].1);
        let japan = sc.bond(&usa, &CountryId("JPN".into())).unwrap();
        assert_eq!(japan.terms, AllianceTerms::Guarantee { by: usa });
    }
    #[test]
    fn every_pair_of_ties_is_named_once() {
        let mut pairs: Vec<(&str, &str)> = DIPLOMATIC_TIES.iter().map(|t| (t.0, t.1)).collect();
        for (a, others, _, _) in DISTANT_TIES {
            pairs.extend(
                others
                    .split(' ')
                    .map(|b| if *a < b { (*a, b) } else { (b, *a) }),
            );
        }
        let count = pairs.len();
        pairs.sort_unstable();
        pairs.dedup();
        assert_eq!(pairs.len(), count);
        let ties = |a: &str, b: &str| opening_ties(&CountryId(a.into()), &CountryId(b.into()));
        assert_eq!(ties("SRB", "USA"), Ties::Severed);
        assert_eq!(ties("ISR", "MAR"), Ties::Interests);
        assert_eq!(ties("EGY", "ISR"), Ties::Embassy);
    }
}
