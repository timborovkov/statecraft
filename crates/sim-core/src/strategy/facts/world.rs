//! Geography, energy and trade by country. Coasts, terrain and landlocked countries are
//! facts of the map. Shares, weights and strengths are authored game values unless a table
//! names its source; a country without a row gets the usual value of its region.
use super::*;

use RouteBasin as B;

/// Waters a country ships through, in percent. A landlocked country uses its neighbour's.
#[rustfmt::skip]
pub(in crate::strategy) static COASTS: &[(&str, Coasts)] = &[
    ("USA", &[(B::WestAtlantic, 65), (B::EastPacific, 35)]),
    ("CAN", &[(B::WestAtlantic, 60), (B::EastPacific, 40)]),
    ("MEX", &[(B::WestAtlantic, 70), (B::EastPacific, 30)]),
    ("COL", &[(B::WestAtlantic, 80), (B::EastPacific, 20)]),
    ("CHL", &[(B::EastPacific, 100)]), ("PER", &[(B::EastPacific, 100)]),
    ("ECU", &[(B::EastPacific, 100)]), ("BOL", &[(B::EastPacific, 100)]),
    ("VEN", &[(B::WestAtlantic, 100)]), ("GUY", &[(B::WestAtlantic, 100)]), ("SUR", &[(B::WestAtlantic, 100)]),
    ("RUS", &[(B::BlackSea, 42), (B::Baltic, 34), (B::EastAsia, 14), (B::NorthSea, 10)]),
    ("CHN", &[(B::EastAsia, 70), (B::SouthChinaSea, 30)]),
    ("SAU", &[(B::Gulf, 85), (B::RedSea, 15)]),
    ("IRN", &[(B::Gulf, 95), (B::IndianOcean, 5)]),
    ("ARE", &[(B::Gulf, 92), (B::IndianOcean, 8)]),
    ("OMN", &[(B::IndianOcean, 100)]), ("AFG", &[(B::IndianOcean, 100)]),
    ("YEM", &[(B::IndianOcean, 70), (B::RedSea, 30)]), ("JOR", &[(B::RedSea, 100)]),
    ("ISR", &[(B::Mediterranean, 90), (B::RedSea, 10)]),
    ("LBN", &[(B::Mediterranean, 100)]), ("SYR", &[(B::Mediterranean, 100)]),
    ("TUR", &[(B::Mediterranean, 85), (B::BlackSea, 15)]),
    ("EGY", &[(B::Mediterranean, 70), (B::RedSea, 30)]),
    ("MAR", &[(B::NorthSea, 55), (B::Mediterranean, 45)]), ("SDN", &[(B::RedSea, 100)]),
    ("MRT", &[(B::SouthAtlantic, 100)]), ("ERI", &[(B::RedSea, 100)]),
    ("FRA", &[(B::NorthSea, 55), (B::Mediterranean, 45)]),
    ("DEU", &[(B::NorthSea, 75), (B::Mediterranean, 13), (B::Baltic, 12)]),
    ("ESP", &[(B::Mediterranean, 55), (B::NorthSea, 45)]),
    ("ITA", &[(B::Mediterranean, 100)]), ("GRC", &[(B::Mediterranean, 100)]),
    ("MLT", &[(B::Mediterranean, 100)]), ("CYP", &[(B::Mediterranean, 100)]),
    ("ALB", &[(B::Mediterranean, 100)]), ("HRV", &[(B::Mediterranean, 100)]),
    ("SVN", &[(B::Mediterranean, 100)]), ("BIH", &[(B::Mediterranean, 100)]),
    ("SRB", &[(B::Mediterranean, 100)]), ("MKD", &[(B::Mediterranean, 100)]),
    ("AUT", &[(B::Mediterranean, 60), (B::NorthSea, 40)]), ("HUN", &[(B::Mediterranean, 100)]),
    ("CHE", &[(B::NorthSea, 60), (B::Mediterranean, 40)]),
    ("BGR", &[(B::BlackSea, 100)]), ("ROU", &[(B::BlackSea, 100)]),
    ("DNK", &[(B::NorthSea, 55), (B::Baltic, 45)]), ("SWE", &[(B::Baltic, 55), (B::NorthSea, 45)]),
    ("FIN", &[(B::Baltic, 100)]), ("EST", &[(B::Baltic, 100)]), ("LVA", &[(B::Baltic, 100)]),
    ("LTU", &[(B::Baltic, 100)]), ("POL", &[(B::Baltic, 100)]), ("BLR", &[(B::Baltic, 100)]),
    ("MNG", &[(B::EastAsia, 100)]), ("KOR", &[(B::EastAsia, 100)]), ("PRK", &[(B::EastAsia, 100)]),
    ("JPN", &[(B::EastAsia, 100)]), ("TWN", &[(B::EastAsia, 50), (B::SouthChinaSea, 50)]),
    ("IDN", &[(B::SouthChinaSea, 80), (B::IndianOcean, 20)]),
    ("MYS", &[(B::SouthChinaSea, 70), (B::IndianOcean, 30)]),
    ("MMR", &[(B::IndianOcean, 100)]), ("IND", &[(B::IndianOcean, 100)]), ("PAK", &[(B::IndianOcean, 100)]),
    ("ZAF", &[(B::SouthAtlantic, 50), (B::IndianOcean, 50)]),
    ("BRA", &[(B::SouthAtlantic, 100)]),
];

/// African states whose trade reaches the Indian Ocean rather than the Atlantic.
#[rustfmt::skip]
pub(in crate::strategy) const EAST_COAST_OF_AFRICA: [&str; 17] = ["BDI", "COM", "DJI", "ETH", "KEN", "MDG", "MOZ", "MUS", "MWI", "RWA", "SOM", "SWZ", "SYC", "TZA", "UGA", "ZMB", "ZWE"];
/// Percent of trade that crosses land borders. Every other country has 50 in Europe and the
/// former Soviet Union and 10 elsewhere. AUTHORED.
pub(in crate::strategy) const LAND_TRADE: &[(i64, &str)] = &[
    (0, "JPN KOR TWN AUS NZL ISR CUB GBR IRL"),
    (72, "CAN"),
    (70, "MEX POL"),
    (60, "PRK"),
    (58, "DEU"),
    (55, "FRA"),
    (50, "ITA ESP UKR"),
    (45, "RUS"),
    (35, "MMR"),
    (30, "USA"),
    (25, "FIN"),
    (22, "TUR"),
    (14, "BRA ZAF IRN"),
    (7, "CHN SAU EGY PAK"),
    (3, "IND"),
];

/// Countries that ship liquefied gas, with an authored weight in the order of their
/// sales around 2000. Everyone else sells through pipelines.
#[rustfmt::skip]
pub(in crate::strategy) const LNG: [(&str, i64); 11] = [("IDN", 26), ("DZA", 20), ("MYS", 15), ("QAT", 10), ("AUS", 8),
    ("BRN", 7), ("ARE", 5), ("NGA", 4), ("OMN", 3), ("TTO", 3), ("USA", 1)];
/// Thousandths of the electricity made from each source in 2000, in the order of
/// [`PowerSource`]. World Bank, rounded so that every row sums to a thousand.
#[rustfmt::skip]
pub(in crate::strategy) static MIXES: &[(&str, [i32; POWER_SOURCES])] = &[
    ("BRA", [32, 43, 12, 17, 873, 23]),
    ("CAN", [194, 24, 55, 120, 592, 15]), ("CHN", [783, 35, 4, 12, 164, 2]),
    ("CUB", [0, 844, 87, 0, 6, 63]), ("DEU", [533, 8, 92, 297, 45, 25]),
    ("EGY", [0, 97, 723, 0, 175, 5]),
    ("FIN", [188, 8, 145, 322, 211, 126]), ("FRA", [57, 13, 21, 771, 132, 6]),
    ("GBR", [324, 22, 394, 226, 21, 13]),
    ("IND", [686, 45, 99, 30, 132, 8]), ("IRN", [4, 209, 757, 0, 30, 0]),
    ("ITA", [111, 312, 368, 0, 185, 24]),
    ("JPN", [218, 127, 243, 307, 93, 12]), ("KOR", [382, 120, 102, 377, 19, 0]),
    ("MMR", [0, 132, 484, 0, 361, 23]),
    ("PAK", [4, 380, 310, 28, 247, 31]),
    ("POL", [951, 13, 6, 0, 28, 2]), ("PRK", [433, 41, 0, 0, 526, 0]),
    ("RUS", [201, 38, 423, 149, 188, 1]), ("SAU", [0, 540, 460, 0, 0, 0]),
    ("TUR", [306, 75, 370, 0, 247, 2]), ("UKR", [300, 7, 175, 451, 67, 0]),
    ("USA", [527, 29, 158, 198, 69, 19]), ("ZAF", [918, 0, 0, 62, 19, 1]),
];

/// What stations and lines could carry against the demand of 2000, in thousandths, where
/// power cuts were common or there was little to spare. Every other country has 1070. AUTHORED.
pub(in crate::strategy) const GRID_STRENGTH: &[(i32, &str)] = &[
    (680, "PRK"),
    (700, "NGA"),
    (840, "MMR"),
    (880, "CUB"),
    (910, "IND"),
    (920, "PAK"),
    (1030, "CHN UKR IDN"),
];

/// Protection known to be better than income and risk suggest: the sea defences of the
/// Netherlands, civil defence and clinics of Cuba, public grain stocks of China and India
/// and the cyclone warnings of Bangladesh. AUTHORED levels.
pub(in crate::strategy) const SAFEGUARDS_OF_2000: &[(&str, Safeguard, u8)] = &[
    ("NLD", Safeguard::Dykes, 3),
    ("CUB", Safeguard::Warning, 3),
    ("CUB", Safeguard::Clinics, 3),
    ("CHN IND", Safeguard::Stores, 2),
    ("BGD", Safeguard::Warning, 1),
];

/// Smaller states without a sea; the ones on the Caspian do have ports.
pub(in crate::strategy) const INLAND: [&str; 35] = [
    "AFG", "ARM", "AUT", "BDI", "BFA", "BLR", "BOL", "BTN", "BWA", "CAF", "CHE", "CZE", "ETH",
    "HUN", "KGZ", "LAO", "LSO", "LUX", "MDA", "MKD", "MLI", "MNG", "MWI", "NER", "NPL", "PRY",
    "RWA", "SVK", "SWZ", "TCD", "TJK", "UGA", "UZB", "ZMB", "ZWE",
];

/// Provinces with the seat of government where their name does not say so.
pub(in crate::strategy) const SEATS: [&str; 10] = [
    "DEU.berlin",
    "USA.chesapeake",
    "CHN.beijing_hebei",
    "IND.delhi",
    "BRA.goias_brasilia",
    "SAU.riyadh",
    "ITA.lazio",
    "TUR.ankara",
    "PAK.islamabad",
    "UKR.kyiv",
];

/// Ground of the provinces that are not plains, in countries whose provinces were made by
/// hand. Provinces built from the tables have the usual ground of their country.
pub(in crate::strategy) const PROVINCE_TERRAIN: &[(Terrain, &[&str])] = &[
    (
        Terrain::Mountains,
        &[
            "CHN.tibet",
            "CHN.yunnan_guizhou",
            "CHN.sichuan",
            "IND.kashmir",
            "RUS.north_caucasus",
            "USA.mountains",
            "FRA.rhone_alpes",
            "GBR.scotland",
            "PRK.chagang",
            "PRK.ryanggang",
            "PRK.north_hamgyong",
            "PRK.kangwon",
            "JPN.highlands",
            "JPN.tohoku",
            "IRN.zagros",
            "IRN.kurdistan",
            "IRN.west_azerbaijan",
            "IRN.east_azerbaijan",
            "SAU.asir",
            "MMR.chin",
            "ITA.piedmont",
            "ITA.alto_adige",
            "ITA.abruzzo",
            "TUR.trabzon",
            "TUR.van",
            "TUR.diyarbakir",
            "PAK.frontier",
            "PAK.tribal",
            "PAK.azad_kashmir",
            "PAK.northern_areas",
            "UKR.carpathians",
            "KOR.gangwon",
            "KOR.north_chungcheong",
            "CAN.british_columbia",
        ],
    ),
    (
        Terrain::Jungle,
        &[
            "IND.northeast",
            "BRA.amazonas",
            "BRA.para",
            "FRA.overseas",
            "MMR.kachin",
            "MMR.shan",
            "MMR.kayah",
            "MMR.kayin",
            "MMR.sagaing",
            "MMR.tanintharyi",
            "MMR.rakhine",
        ],
    ),
    (
        Terrain::Desert,
        &[
            "CHN.xinjiang",
            "CHN.northwest",
            "IND.rajasthan",
            "USA.southwest",
            "SAU.riyadh",
            "SAU.eastern",
            "SAU.hail",
            "SAU.tabuk",
            "SAU.northern_borders",
            "SAU.najran",
            "SAU.qassim",
            "SAU.madinah",
            "IRN.kerman_yazd",
            "IRN.sistan",
            "ZAF.northern_cape",
            "PAK.balochistan",
            "EGY.sinai",
            "EGY.western_desert",
            "EGY.red_sea",
        ],
    ),
    (
        Terrain::Steppe,
        &[
            "RUS.west_siberia",
            "RUS.east_siberia",
            "RUS.yakutia",
            "RUS.tyumen",
            "RUS.north",
            "RUS.far_east",
            "CHN.inner_mongolia",
            "USA.plains",
            "USA.alaska",
            "UKR.black_sea",
            "UKR.crimea",
            "CAN.saskatchewan",
            "CAN.yukon_nwt",
            "CAN.nunavut",
        ],
    ),
];

/// Countries whose borders run through mountains.
pub(in crate::strategy) const STEEP: &str =
    "AFG ALB ARM AUT BIH BOL BTN CHE CHL COL ECU ERI ETH GEO KGZ LSO MKD NPL PER RWA TJK";

/// Fronts with a name of their own. The kits name those of their countries.
pub(in crate::strategy) const FRONTS: &[(&str, &str, Terrain, &str)] = &[
    ("DEU", "FRA", Terrain::Plains, "The Rhine front"),
    ("CHN", "RUS", Terrain::Steppe, "The Amur front"),
    ("CHN", "IND", Terrain::Mountains, "The Himalayan front"),
    ("CHN", "PRK", Terrain::Mountains, "The Yalu front"),
    ("CHN", "MMR", Terrain::Jungle, "The Yunnan front"),
    ("IND", "MMR", Terrain::Jungle, "The Naga Hills front"),
    ("ERI", "ETH", Terrain::Mountains, "The Mereb front"),
    ("COD", "RWA", Terrain::Jungle, "The Kivu front"),
    ("BDI", "COD", Terrain::Jungle, "The Kivu front"),
    ("COD", "UGA", Terrain::Jungle, "The Ituri front"),
    ("PRK", "RUS", Terrain::Mountains, "The Tumen front"),
];

/// The province millions of Muslims travel to every year.
pub(in crate::strategy) const MECCA: &str = "SAU.makkah";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provinces_built_from_the_tables_have_the_ground_of_their_country() {
        let ground = |code: &str| {
            let mut all = province_profiles().iter().filter(|p| p.country.0 == code);
            province_terrain(&all.next().unwrap().id)
        };
        assert_eq!(ground("NPL"), Terrain::Mountains);
        assert_eq!(ground("COL"), Terrain::Mountains);
        assert_eq!(ground("LBY"), Terrain::Desert);
        assert_eq!(ground("KAZ"), Terrain::Steppe);
        assert_eq!(ground("IDN"), Terrain::Jungle);
        assert_eq!(ground("BGD"), Terrain::Plains);
        assert_eq!(province_terrain("DEU.berlin"), Terrain::Plains);
        for (_, provinces) in PROVINCE_TERRAIN {
            for id in *provinces {
                assert!(province_profile(id).is_some(), "{id}");
            }
        }
    }
}
