//! Money, business and prices on 1 January 2000. Published figures name their source; the
//! rest are authored orders of size.
/// Customs unions of 1 January 2000 with a published share of trade among their members.
/// Those of southern, western and central Africa, the Andes and the Caribbean are left out:
/// no comparable figure was found. By the key of their organisation, with the thousandths of the
/// members' trade that stays among them. From the WTO's *International Trade
/// Statistics 2001*, table I.9: exports to members as a share of all exports of the members in 2000.
pub const ECO_UNIONS: [(&str, &str, i64); 2] = [
    (
        "eu",
        "AUT BEL DEU DNK ESP FIN FRA GBR GRC IRL ITA LUX NLD PRT SWE",
        618,
    ),
    ("mercosur", "ARG BRA PRY URY", 209),
];

/// Private share of GDP in the middle of 2000, in percent: European Bank for Reconstruction and
/// Development, *Transition Report 2000*, table 2.1. The bank calls these rough estimates.
pub(in crate::strategy) const PRIVATE_SHARE_OF_GDP: [(&str, i64); 26] = [
    ("ALB", 75),
    ("ARM", 60),
    ("AZE", 45),
    ("BLR", 20),
    ("BIH", 35),
    ("BGR", 70),
    ("HRV", 60),
    ("CZE", 80),
    ("EST", 75),
    ("MKD", 55),
    ("GEO", 60),
    ("HUN", 80),
    ("KAZ", 60),
    ("KGZ", 60),
    ("LVA", 65),
    ("LTU", 70),
    ("MDA", 50),
    ("POL", 70),
    ("ROU", 60),
    ("RUS", 70),
    ("SVK", 75),
    ("SVN", 55),
    ("TJK", 40),
    ("TKM", 25),
    ("UKR", 60),
    ("UZB", 45),
];

/// Value added by state businesses in percent of GDP, without offices, schools and hospitals.
/// AUTHORED: an order of size, not a statistic.
pub(in crate::strategy) const STATE_BUSINESSES: [(i64, &str); 11] = [
    (75, "CUB PRK"),
    (45, "IRQ LBY"),
    (40, "KWT QAT SAU BRN"),
    (35, "CHN DZA IRN SRB AGO"),
    (30, "VNM VEN OMN SYR ARE NGA"),
    (25, "ERI YEM GNQ GAB COG MMR LAO"),
    (18, "EGY ETH TUN SGP NOR TTO BHR"),
    (
        12,
        "IND IDN PAK BGD ZAF MYS TWN TUR ISR LKA MAR JOR ZMB BWA NAM GRC",
    ),
    (8, "FRA ITA BRA MEX KOR AUT FIN SWE PRT COL"),
    (3, "DEU JPN CAN AUS ESP BEL NLD DNK CHE NZL IRL"),
    (1, "USA GBR ARG CHL HKG"),
];

/// GDP in million dollars where neither the World Bank nor the United Nations publishes any.
/// Taiwan's is an estimate of our own that follows a published 288 billion for 1999.
pub(in crate::strategy) const GDP_ESTIMATES: [(&str, i64); 1] = [("TWN", 310_000)];

/// The countries whose own money others tie theirs to.
pub(in crate::strategy) const CURRENCY_ISSUERS: [(&str, &str); 6] = [
    ("USD", "USA"),
    ("JPY", "JPN"),
    ("GBP", "GBR"),
    ("ZAR", "ZAF"),
    ("INR", "IND"),
    ("SGD", "SGP"),
];

/// Two countries of 2000 whose treaty lets them stay out of the euro (Treaty on European
/// Union, 1992: the protocols on Denmark and on the United Kingdom).
pub(in crate::strategy) const EURO_OPT_OUTS: [&str; 2] = ["DNK", "GBR"];

/// Country that stands for whoever first knew what every laboratory knows in 2000. Later
/// finds go to the first country that has them.
pub(in crate::strategy) const EARLY_DISCOVERER: &str = "USA";

/// How far share prices had run ahead, in thousandths. Every other country has 100. AUTHORED
/// from the course of the exchanges until March 2000.
pub(in crate::strategy) const SHARE_PRICES: &[(i32, &str)] =
    &[(420, "USA"), (340, "CAN DEU FIN FRA GBR KOR"), (150, "JPN")];

/// The same for homes. Every other country has 150. AUTHORED.
pub(in crate::strategy) const HOME_PRICES: &[(i32, &str)] = &[(200, "GBR USA"), (50, "JPN")];

/// Where banks and brokers had been allowed to merge and supervise themselves: the
/// Gramm-Leach-Bliley Act of November 1999.
pub(in crate::strategy) const LIGHT_SUPERVISION: &str = "USA";
