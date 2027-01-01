//! Nuclear facts of 1 January 2000. [`NUCLEAR_RECORD`] holds what was publicly known or
//! widely reported. The lists of members and signatories are complete: a country that is
//! not named there stood where the comment says. Postures are readings of declared policy;
//! strengths, shields and stages are authored game values.
use super::*;

const fn known(code: &'static str, text: &'static str) -> NuclearRecord {
    NuclearRecord {
        code,
        basis: RecordBasis::Known,
        text,
    }
}
const fn reported(code: &'static str, text: &'static str) -> NuclearRecord {
    NuclearRecord {
        code,
        basis: RecordBasis::Reported,
        text,
    }
}
pub const NUCLEAR_RECORD: &[NuclearRecord] = &[
    known(
        "USA",
        "A declared nuclear power with one of the two largest arsenals. Signed the test ban in 1996; its Senate voted against ratifying it in October 1999.",
    ),
    known(
        "RUS",
        "A declared nuclear power with one of the two largest arsenals. Bound with the United States by a treaty limiting long-range weapons and another limiting missile defence.",
    ),
    known(
        "GBR",
        "A declared nuclear power. Since 1998 its weapons are carried by submarines alone.",
    ),
    known(
        "FRA",
        "A declared nuclear power. It closed its land-based missiles in the 1990s and keeps submarines and aircraft.",
    ),
    known(
        "CHN",
        "A declared nuclear power that has promised never to use its weapons first.",
    ),
    known(
        "IND",
        "Tested weapons in May 1998. Never joined the non-proliferation treaty.",
    ),
    known(
        "PAK",
        "Tested weapons in May 1998, weeks after India. Never joined the non-proliferation treaty.",
    ),
    reported(
        "ISR",
        "Widely believed to hold nuclear weapons. Its governments neither confirm nor deny it. Outside the non-proliferation treaty.",
    ),
    known(
        "PRK",
        "Had tested nothing. An agreement of 1994 with the United States froze its reactor programme, and inspectors could not account for all its past work.",
    ),
    known(
        "IRN",
        "A member of the non-proliferation treaty, building a civil power station with Russian help. The United States accused it of wanting weapons; its government denied it.",
    ),
    known(
        "ZAF",
        "Announced in 1993 that it had built a small number of weapons and taken them all apart. Joined the non-proliferation treaty in 1991.",
    ),
    known(
        "BRA",
        "Ended a military research programme around 1990 and joined the non-proliferation treaty in 1998.",
    ),
    known(
        "JPN",
        "A large civil nuclear industry, no weapons, and a stated policy of never having them. Protected by its alliance with the United States.",
    ),
    known(
        "DEU",
        "A large civil nuclear industry and no weapons of its own, a promise written into the treaty on reunification.",
    ),
    reported(
        "DEU",
        "American weapons were stationed on its soil under the alliance.",
    ),
    reported(
        "GBR",
        "American weapons were stationed on its soil under the alliance.",
    ),
    reported(
        "ITA",
        "American weapons were stationed on its soil under the alliance.",
    ),
    reported(
        "TUR",
        "American weapons were stationed on its soil under the alliance.",
    ),
    reported(
        "NLD",
        "American weapons were stationed on its soil under the alliance.",
    ),
    reported(
        "BEL",
        "American weapons were stationed on its soil under the alliance.",
    ),
    known(
        "UKR",
        "Gave up the weapons left on its soil by the Soviet Union; the last were gone by 1996.",
    ),
    known(
        "KAZ",
        "Gave up the weapons left on its soil by the Soviet Union in the 1990s.",
    ),
    known(
        "BLR",
        "Gave up the weapons left on its soil by the Soviet Union in the 1990s.",
    ),
    known(
        "IRQ",
        "Inspectors took apart its weapons programme after the war of 1991. None had been in the country since December 1998.",
    ),
    known("CUB", "Had not joined the non-proliferation treaty."),
    known(
        "SAU",
        "A member of the non-proliferation treaty that had not signed the test ban.",
    ),
    known(
        "MMR",
        "A member of the non-proliferation treaty that had signed the test ban.",
    ),
];
/// The five powers the non-proliferation treaty recognises.
pub const RECOGNISED_POWERS: [&str; 5] = ["CHN", "FRA", "GBR", "RUS", "USA"];
/// Countries outside the non-proliferation treaty. Everybody else had joined. East Timor was
/// not yet a state and joined in 2003.
/// <https://en.wikipedia.org/wiki/List_of_parties_to_the_Treaty_on_the_Non-Proliferation_of_Nuclear_Weapons>
pub(in crate::strategy) const OUTSIDE_NPT: [&str; 5] = ["CUB", "IND", "ISR", "PAK", "TLS"];
/// The 51 states that had ratified the test ban.
/// <https://en.wikipedia.org/wiki/List_of_parties_to_the_Comprehensive_Nuclear-Test-Ban_Treaty>
#[rustfmt::skip]
pub(in crate::strategy) const TEST_BAN_RATIFIED: [&str; 51] = [
    "ARG", "AUS", "AUT", "AZE", "BEL", "BGR", "BOL", "BRA", "CAN", "CHE", "CZE", "DEU", "DNK", "ESP", "EST", "FIN", "FJI",
    "FRA", "FSM", "GBR", "GRC", "GRD", "HUN", "IRL", "ITA", "JOR", "JPN", "KOR", "LSO", "LUX", "MCO", "MEX", "MLI", "MNG",
    "NLD", "NOR", "NZL", "PAN", "PER", "POL", "QAT", "ROU", "SEN", "SLV", "SVK", "SVN", "SWE", "TJK", "TKM", "UZB", "ZAF",
];
/// Those that had not signed it, from the same list, and Taiwan, which the treaty has no
/// place for. Everybody else had signed and not ratified.
#[rustfmt::skip]
pub(in crate::strategy) const TEST_BAN_UNSIGNED: [&str; 40] = [
    "AFG", "BHS", "BLZ", "BRB", "BTN", "BWA", "CAF", "CMR", "CUB", "DMA", "ERI", "GMB", "GUY", "IND", "IRQ", "KIR", "KNA",
    "LBN", "LBY", "MUS", "NGA", "NIU", "NRU", "PAK", "PLW", "PRK", "RWA", "SAU", "SDN", "SLE", "SOM", "SRB", "SYR", "TLS",
    "TON", "TTO", "TUV", "TWN", "TZA", "VCT",
];
/// Countries with weapons of a guardian on their soil, as widely reported. Those in Greece
/// were withdrawn in 2001.
/// <https://en.wikipedia.org/wiki/Nuclear_sharing>
pub(in crate::strategy) const OPENING_HOSTS: [(&str, &str); 7] = [
    ("BEL", "USA"),
    ("DEU", "USA"),
    ("GBR", "USA"),
    ("GRC", "USA"),
    ("ITA", "USA"),
    ("NLD", "USA"),
    ("TUR", "USA"),
];
/// Guardians that had promised to protect allies with their weapons, and those of the
/// base pack they had promised it to. The kits say it of every other country.
pub(in crate::strategy) const UMBRELLAS: [(&str, &[&str]); 1] = [("USA", &["DEU", "GBR", "JPN"])];
/// Allies of the United States by treaty outside its Atlantic alliance.
pub(in crate::strategy) const PACIFIC_ALLIES: [&str; 1] = ["AUS"];
/// Declared doctrine where it was not the usual one: Russia's concept of 1993 kept a first
/// strike open, China (1964) and India (1999) had ruled it out.
pub(in crate::strategy) const DECLARED_DOCTRINES: [(&str, NuclearDoctrine); 3] = [
    ("RUS", NuclearDoctrine::FirstUse),
    ("CHN", NuclearDoctrine::NoFirstUse),
    ("IND", NuclearDoctrine::NoFirstUse),
];
/// How much governments told about their forces, where it was more or less than usual. AUTHORED.
pub(in crate::strategy) const OPENNESS: [(&str, NuclearOpenness); 5] = [
    ("USA", NuclearOpenness::Open),
    ("GBR", NuclearOpenness::Open),
    ("FRA", NuclearOpenness::Open),
    ("CHN", NuclearOpenness::Secret),
    ("PRK", NuclearOpenness::Secret),
];
/// The two arsenals built to fight a war, with an early missile defence, whose limits a
/// treaty set. The first signed name comes first.
pub(in crate::strategy) const LIMITED_ARSENALS: [&str; 2] = ["RUS", "USA"];
/// Strength of their missile defence. AUTHORED.
pub(in crate::strategy) const OPENING_SHIELD: i32 = 4;
/// Where the order to launch needs a minister beside the leader.
pub(in crate::strategy) const SHARED_LAUNCH_ORDERS: [&str; 1] = ["RUS"];
/// Countries that had taken their own weapons or programme apart, or given up those left on
/// their soil; see [`NUCLEAR_RECORD`].
pub(in crate::strategy) const RENOUNCED: [&str; 5] = ["BLR", "BRA", "KAZ", "UKR", "ZAF"];
/// Programmes frozen by an agreement, with their progress. AUTHORED stage.
pub(in crate::strategy) const FROZEN_PROGRAMMES: [(&str, ProgrammeStage, i32); 1] =
    [("PRK", ProgrammeStage::BuildUp, 60)];
/// Direct lines between governments that had been announced by the end of the 1990s:
/// <https://en.wikipedia.org/wiki/Hotline>, and for the American and Chinese presidents their
/// statement of 29 October 1997,
/// <https://govinfo.gov/content/pkg/PPP-1997-book2/html/PPP-1997-book2-doc-pg1445.htm>.
/// Left out: the lines between the Koreas, cut and restored several times.
pub(in crate::strategy) const HOTLINES: [(&str, &str); 5] = [
    ("RUS", "USA"),
    ("GBR", "RUS"),
    ("FRA", "RUS"),
    ("CHN", "USA"),
    ("CHN", "RUS"),
];
/// Civil nuclear industry of countries built from the tables that had power reactors, or a
/// large research programme, at work. AUTHORED size.
pub(in crate::strategy) const REACTORS: [(i32, &str); 4] = [
    (60, "SWE BEL CHE ESP"),
    (45, "CZE SVK HUN BGR LTU TWN"),
    (32, "NLD ROU SVN ARG MEX ARM"),
    (24, "AUS ISR KAZ"),
];
/// Force of a country of the tables that never confirmed it: land missiles, submarines,
/// aircraft, then early warning. AUTHORED.
pub(in crate::strategy) const UNCONFIRMED_FORCES: [(&str, [i32; 3], i32); 1] =
    [("ISR", [1, 0, 2], 20)];
/// Weapons states where they are smaller states: strength, and whether they declared them.
pub(in crate::strategy) const SMALLER_ARSENALS: [(&str, i32, bool); 2] =
    [("PAK", 5, true), ("ISR", 9, false)];
