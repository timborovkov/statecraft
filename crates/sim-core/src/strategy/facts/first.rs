//! What the fifteen countries of the base pack bring to the tables of the game.
//!
//! Every other playable country has the same entries in its [`PowerKit`], written by hand or
//! built from the tables of the year 2000. Systems ask for an entry by code and never know
//! which of the two answered. A test checks that none of the fifteen lacks one.
//!
//! Orders of battle, characters, shares and names are authored game values. Figures with a
//! source name it; the notes of 1 January 2000 are in `docs/start-of-2000.md`.
use super::*;

use BankMandate as M;
use CreditSource as S;
#[rustfmt::skip]
pub const CREDIT_OPENINGS: [CreditOpening; 15] = [
    credit_of("BRA", 65, S::CentralGovernment, 45, 60, 300, 48, 700, M::Guided),
    credit_of("CHN", 22, S::WorldEconomicOutlook, 15, 50, 290, 66, 30, M::Controlled),
    credit_of("CUB", 45, S::Authored, 70, 100, 230, 26, 300, M::Controlled),
    credit_of("DEU", 60, S::GeneralGovernment, 35, 0, 270, 88, 140, M::Independent),
    credit_of("FRA", 61, S::GeneralGovernment, 30, 0, 275, 86, 170, M::Independent),
    credit_of("GBR", 40, S::GeneralGovernment, 20, 0, 290, 84, 120, M::Independent),
    credit_of("IND", 71, S::GeneralGovernment, 15, 90, 260, 56, 400, M::Guided),
    credit_of("IRN", 22, S::WorldEconomicOutlook, 35, 100, 330, 44, 1450, M::Controlled),
    credit_of("JPN", 81, S::CentralGovernment, 8, 0, 130, 92, -70, M::Independent),
    credit_of("MMR", 90, S::Authored, 55, 100, 120, 38, -10, M::Controlled),
    credit_of("PRK", 40, S::Authored, 80, 100, 130, 24, 400, M::Controlled),
    credit_of("RUS", 62, S::WorldBank, 70, 85, 260, 65, 2080, M::Guided),
    credit_of("SAU", 95, S::Authored, 5, 0, 170, 76, -110, M::Guided),
    credit_of("USA", 59, S::GeneralGovernment, 30, 0, 285, 92, 340, M::Independent),
    credit_of("ZAF", 41, S::CentralGovernment, 20, 25, 380, 58, 530, M::Independent),
];
use CurrencySource as C;
/// Reserves were read on 23 December 2026 and rounded to a tenth of a percent of GDP.
#[rustfmt::skip]
pub const CURRENCY_OPENINGS: [CurrencyOpening; 15] = [
    currency_of("BRA", false, 610, C::WorldBank),
    currency_of("CHN", true, 1460, C::WorldBank),
    currency_of("CUB", true, 300, C::Authored),
    currency_of("DEU", false, 420, C::WorldBank),
    currency_of("FRA", false, 460, C::WorldBank),
    currency_of("GBR", false, 270, C::WorldBank),
    currency_of("IND", true, 780, C::WorldBank),
    currency_of("IRN", true, 800, C::Authored),
    currency_of("JPN", false, 630, C::WorldBank),
    currency_of("MMR", true, 390, C::WorldBank),
    currency_of("PRK", true, 200, C::Authored),
    currency_of("RUS", false, 630, C::WorldBank),
    currency_of("SAU", false, 1130, C::WorldBank),
    currency_of("USA", false, 140, C::WorldBank),
    currency_of("ZAF", false, 490, C::WorldBank),
];
use ResearchFocus as F;
use TechBranch as B;
/// AUTHORED GAME VALUES: broad tendencies, not forecasts.
#[rustfmt::skip]
pub(in crate::strategy) const CHARACTERS: [Character; 15] = [
    character_of("BRA", &[B::Food, B::Energy], &[F::StateChampions, F::BorrowAndImprove], &["engineered_crops", "deepwater_fields", "earth_observation"], &["seed_vault", "great_port"]),
    character_of("CHN", &[B::Industry, B::Transport, B::Computing], &[F::BorrowAndImprove, F::StateChampions], &["industrial_robotics", "electric_vehicles", "heavy_lift", "autonomous_factories"], &["rail_network", "great_port", "space_station", "navigation_fleet"]),
    character_of("CUB", &[B::Medicine, B::Society], &[F::Universities], &["targeted_therapies", "messenger_vaccines", "ecological_farming"], &["vaccine_programme", "seed_vault"]),
    character_of("DEU", &[B::Industry, B::Energy], &[F::StateChampions, F::Universities], &["cheap_solar", "printed_parts", "green_hydrogen"], &["fusion_experiment", "power_spine", "great_collider"]),
    character_of("FRA", &[B::Energy, B::Transport, B::Society], &[F::GrandProjects, F::Universities], &["advanced_reactors", "automated_ports", "open_networks"], &["rail_network", "fusion_experiment", "great_collider", "navigation_fleet"]),
    character_of("GBR", &[B::Medicine, B::Society, B::Strategic], &[F::Universities, F::StartupTowns], &["genome_mapping", "gene_editing", "machine_learning"], &["great_collider", "science_city", "vaccine_programme"]),
    character_of("IND", &[B::Computing, B::Space, B::Food], &[F::StartupTowns, F::BorrowAndImprove], &["cloud_platforms", "precision_farming", "earth_observation"], &["seed_vault", "vaccine_programme", "supercomputer", "navigation_fleet"]),
    character_of("IRN", &[B::Energy, B::Strategic, B::Land], &[F::ClosedInstitutes, F::DefenceLaboratories], &["unmanned_aircraft", "missile_ships", "watched_networks"], &["closed_city", "desalination_works"]),
    character_of("JPN", &[B::Industry, B::Computing, B::Medicine], &[F::StateChampions, F::StartupTowns], &["industrial_robotics", "care_robotics", "electric_vehicles"], &["supercomputer", "rail_network", "space_station"]),
    character_of("MMR", &[B::Food, B::Society, B::Energy], &[F::BorrowAndImprove], &["mass_schooling", "trunk_routes", "drip_irrigation"], &["seed_vault", "desalination_works"]),
    character_of("PRK", &[B::Land, B::Strategic, B::Space], &[F::ClosedInstitutes, F::DefenceLaboratories], &["guided_weapons", "academy_cities", "mass_reserve", "offensive_cyber"], &["closed_city", "missile_shield"]),
    character_of("RUS", &[B::Space, B::Energy, B::Land], &[F::DefenceLaboratories, F::ClosedInstitutes], &["satellite_navigation", "hypersonic_weapons", "heavy_lift"], &["navigation_fleet", "space_station", "closed_city"]),
    character_of("SAU", &[B::Energy, B::Food], &[F::GrandProjects, F::BorrowAndImprove], &["deepwater_fields", "drip_irrigation", "vertical_farms"], &["desalination_works", "great_port", "motorway_ring"]),
    character_of("USA", &[B::Computing, B::Space, B::AirSea], &[F::StartupTowns, F::DefenceLaboratories], &["cloud_platforms", "reusable_rockets", "general_ai", "carrier_groups"], &["supercomputer", "missile_shield", "space_station", "moon_base"]),
    character_of("ZAF", &[B::Medicine, B::Society, B::Food], &[F::Universities, F::StateChampions], &["universal_vaccination", "cheap_solar", "ecological_farming"], &["vaccine_programme", "power_spine", "great_port"]),
];
/// Authored and rounded. Order: workers, farmers, clerks, professionals, owners, state
/// employees, students, pensioners, soldiers and veterans, unemployed and informal.
pub(in crate::strategy) static SOCIETIES: [SocialOpening; 15] = [
    social("GBR", [19, 2, 20, 14, 8, 13, 5, 12, 2, 5], [20, 10], 62),
    social("USA", [18, 3, 22, 15, 9, 11, 5, 9, 4, 4], [45, 28], 66),
    social("FRA", [18, 5, 18, 13, 7, 16, 6, 10, 2, 5], [20, 12], 61),
    social("DEU", [22, 3, 19, 13, 7, 12, 5, 13, 1, 5], [25, 10], 63),
    social("RUS", [24, 13, 11, 10, 3, 14, 4, 11, 4, 6], [25, 20], 34),
    social("CHN", [18, 48, 7, 5, 3, 7, 2, 2, 2, 6], [15, 9], 34),
    social("IND", [12, 48, 6, 5, 6, 5, 3, 2, 1, 12], [60, 25], 27),
    social("JPN", [22, 5, 23, 13, 9, 8, 4, 12, 1, 3], [20, 5], 65),
    social("BRA", [20, 18, 12, 8, 6, 8, 4, 7, 1, 16], [50, 20], 42),
    social("ZAF", [18, 14, 11, 7, 5, 10, 4, 5, 2, 24], [50, 25], 38),
    social("SAU", [26, 9, 14, 8, 8, 17, 6, 3, 4, 5], [70, 15], 50),
    social("IRN", [18, 20, 10, 8, 10, 13, 5, 4, 5, 7], [55, 30], 39),
    social("CUB", [22, 14, 9, 12, 1, 22, 5, 9, 4, 2], [20, 15], 35),
    social("PRK", [30, 28, 5, 6, 1, 14, 3, 4, 8, 1], [5, 5], 24),
    social("MMR", [10, 56, 4, 3, 5, 6, 2, 2, 5, 7], [70, 30], 28),
];
pub(in crate::strategy) static MODERN_LAWS: [(&str, ModernLaws); 15] = [
    (
        "GBR",
        [
            Statute::LimitedReview,
            Statute::NationalHealth,
            Statute::PrivateEnergy,
            Statute::IndependentBank,
            Statute::WarrantOnly,
            Statute::OpenDonations,
            Statute::LandMarket,
            Statute::EqualRights,
            Statute::ElectedCouncils,
            Statute::StatePension,
        ],
    ),
    (
        "USA",
        [
            Statute::ConstitutionalCourt,
            Statute::PrivateCover,
            Statute::PrivateEnergy,
            Statute::IndependentBank,
            Statute::WarrantOnly,
            Statute::OpenDonations,
            Statute::LandMarket,
            Statute::EqualRights,
            Statute::FederalStates,
            Statute::LaterPension,
        ],
    ),
    (
        "FRA",
        [
            Statute::ConstitutionalCourt,
            Statute::HealthFunds,
            Statute::NationalChampion,
            Statute::IndependentBank,
            Statute::DataRights,
            Statute::PublicFunding,
            Statute::PublicHousing,
            Statute::FamilyLeave,
            Statute::ElectedCouncils,
            Statute::StatePension,
        ],
    ),
    (
        "DEU",
        [
            Statute::ConstitutionalCourt,
            Statute::HealthFunds,
            Statute::PrivateEnergy,
            Statute::IndependentBank,
            Statute::DataRights,
            Statute::PublicFunding,
            Statute::LandMarket,
            Statute::FamilyLeave,
            Statute::FederalStates,
            Statute::StatePension,
        ],
    ),
    (
        "RUS",
        [
            Statute::LimitedReview,
            Statute::HealthFunds,
            Statute::NationalChampion,
            Statute::GrowthMandate,
            Statute::BulkCollection,
            Statute::QuietFavours,
            Statute::StateLand,
            Statute::EqualRights,
            Statute::FederalStates,
            Statute::StatePension,
        ],
    ),
    (
        "CHN",
        [
            Statute::LoyalCourts,
            Statute::OutOfPocket,
            Statute::StateMonopoly,
            Statute::TreasuryBank,
            Statute::BulkCollection,
            Statute::DisciplineInspectors,
            Statute::StateLand,
            Statute::EqualRights,
            Statute::AppointedGovernors,
            Statute::StatePension,
        ],
    ),
    (
        "IND",
        [
            Statute::ConstitutionalCourt,
            Statute::OutOfPocket,
            Statute::StateMonopoly,
            Statute::GrowthMandate,
            Statute::WarrantOnly,
            Statute::OpenDonations,
            Statute::LandReform,
            Statute::TraditionalFamily,
            Statute::FederalStates,
            Statute::OldAgeAtHome,
        ],
    ),
    (
        "JPN",
        [
            Statute::IndependentCourts,
            Statute::HealthFunds,
            Statute::PrivateEnergy,
            Statute::IndependentBank,
            Statute::WarrantOnly,
            Statute::PublicFunding,
            Statute::LandMarket,
            Statute::EqualRights,
            Statute::ElectedCouncils,
            Statute::StatePension,
        ],
    ),
    (
        "BRA",
        [
            Statute::ConstitutionalCourt,
            Statute::NationalHealth,
            Statute::NationalChampion,
            Statute::GrowthMandate,
            Statute::WarrantOnly,
            Statute::OpenDonations,
            Statute::GreatEstates,
            Statute::EqualRights,
            Statute::FederalStates,
            Statute::StatePension,
        ],
    ),
    (
        "ZAF",
        [
            Statute::ConstitutionalCourt,
            Statute::PrivateCover,
            Statute::StateMonopoly,
            Statute::IndependentBank,
            Statute::WarrantOnly,
            Statute::QuietFavours,
            Statute::LandReform,
            Statute::EqualRights,
            Statute::ElectedCouncils,
            Statute::StatePension,
        ],
    ),
    (
        "SAU",
        [
            Statute::LoyalCourts,
            Statute::NationalHealth,
            Statute::StateMonopoly,
            Statute::FixedAnchor,
            Statute::BulkCollection,
            Statute::QuietFavours,
            Statute::GreatEstates,
            Statute::Guardianship,
            Statute::AppointedGovernors,
            Statute::StatePension,
        ],
    ),
    (
        "IRN",
        [
            Statute::LoyalCourts,
            Statute::HealthFunds,
            Statute::StateMonopoly,
            Statute::TreasuryBank,
            Statute::BulkCollection,
            Statute::QuietFavours,
            Statute::LandMarket,
            Statute::TraditionalFamily,
            Statute::AppointedGovernors,
            Statute::StatePension,
        ],
    ),
    (
        "CUB",
        [
            Statute::LoyalCourts,
            Statute::NationalHealth,
            Statute::StateMonopoly,
            Statute::TreasuryBank,
            Statute::BulkCollection,
            Statute::DisciplineInspectors,
            Statute::StateLand,
            Statute::FamilyLeave,
            Statute::AppointedGovernors,
            Statute::StatePension,
        ],
    ),
    (
        "PRK",
        [
            Statute::LoyalCourts,
            Statute::NationalHealth,
            Statute::StateMonopoly,
            Statute::TreasuryBank,
            Statute::BulkCollection,
            Statute::DisciplineInspectors,
            Statute::StateLand,
            Statute::EqualRights,
            Statute::CentralRule,
            Statute::StatePension,
        ],
    ),
    (
        "MMR",
        [
            Statute::LoyalCourts,
            Statute::OutOfPocket,
            Statute::Concessions,
            Statute::TreasuryBank,
            Statute::BulkCollection,
            Statute::QuietFavours,
            Statute::StateLand,
            Statute::TraditionalFamily,
            Statute::CentralRule,
            Statute::OldAgeAtHome,
        ],
    ),
];
/// Retirement age in months, contribution, benefit and cover in thousandths, savings in
/// hundredths of a percent of the economy: rounded game values for the start of 2000.
pub(in crate::strategy) const PENSIONS: [(&str, [i32; 5]); 15] = [
    ("GBR", [750, 120, 310, 900, 200]),
    ("USA", [780, 124, 390, 920, 900]),
    ("FRA", [720, 165, 520, 960, 20]),
    ("DEU", [756, 193, 460, 950, 80]),
    ("RUS", [684, 135, 290, 950, 0]),
    ("CHN", [684, 200, 550, 180, 0]),
    ("IND", [696, 120, 400, 90, 300]),
    ("JPN", [732, 173, 400, 950, 2800]),
    ("BRA", [660, 200, 550, 500, 100]),
    ("ZAF", [756, 60, 200, 600, 400]),
    ("SAU", [720, 90, 500, 300, 500]),
    ("IRN", [720, 210, 500, 350, 200]),
    ("CUB", [684, 140, 450, 950, 0]),
    ("PRK", [714, 10, 100, 900, 0]),
    ("MMR", [720, 0, 200, 50, 0]),
];
/// Houses of each country, lower house first. The junta of Myanmar governs without one.
pub(in crate::strategy) static CHAMBERS: &[(&str, &[House])] = {
    use ChamberKind::*;
    use ChamberPower::*;
    macro_rules! houses {
        ($($row:expr),* $(,)?) => {{ static H: &[House] = &[$($row),*]; H }};
    }
    &[
        (
            "GBR",
            houses![
                house(Lower, "House of Commons", 659, Equal, 5, &[]),
                house(
                    Upper,
                    "House of Lords",
                    670,
                    Delay,
                    30,
                    &[
                        ("GBR:conservative", 35),
                        ("GBR:labour", 27),
                        ("GBR:libdem", 8)
                    ]
                ),
            ],
        ),
        (
            "USA",
            houses![
                house(Lower, "House of Representatives", 435, Equal, 0, &[]),
                house(
                    Upper,
                    "Senate",
                    100,
                    Equal,
                    0,
                    &[("USA:republican", 55), ("USA:democratic", 45)]
                ),
            ],
        ),
        (
            "FRA",
            houses![
                house(Lower, "National Assembly", 577, Equal, 0, &[]),
                house(
                    Upper,
                    "Senate",
                    321,
                    Delay,
                    20,
                    &[("FRA:rpr", 38), ("FRA:ps", 25), ("FRA:udf", 17)]
                ),
            ],
        ),
        (
            "DEU",
            houses![
                house(Lower, "Bundestag", 669, Equal, 5, &[]),
                // Sixty-nine votes cast by the state governments, not elected members.
                house(
                    Upper,
                    "Bundesrat",
                    69,
                    Delay,
                    0,
                    &[
                        ("DEU:cdu", 48),
                        ("DEU:spd", 45),
                        ("DEU:greens", 4),
                        ("DEU:fdp", 3)
                    ]
                ),
            ],
        ),
        (
            "RUS",
            houses![
                house(Lower, "State Duma", 450, Equal, 15, &[]),
                house(
                    Upper,
                    "Federation Council",
                    178,
                    Delay,
                    45,
                    &[("RUS:unity", 25), ("RUS:fatherland", 18), ("RUS:cprf", 12)]
                ),
            ],
        ),
        (
            "CHN",
            houses![
                house(Lower, "National People's Congress", 2979, Equal, 28, &[]),
                house(
                    Consultative,
                    "People's Political Consultative Conference",
                    2196,
                    Advisory,
                    60,
                    &[("CHN:cpc", 40)]
                ),
            ],
        ),
        (
            "IND",
            houses![
                house(Lower, "Lok Sabha", 545, Equal, 8, &[]),
                house(
                    Upper,
                    "Rajya Sabha",
                    245,
                    Equal,
                    34,
                    &[("IND:bjp", 30), ("IND:inc", 28), ("IND:cpi", 8)]
                ),
            ],
        ),
        (
            "JPN",
            houses![
                house(Lower, "House of Representatives", 500, Equal, 6, &[]),
                house(
                    Upper,
                    "House of Councillors",
                    252,
                    Delay,
                    20,
                    &[("JPN:ldp", 48), ("JPN:dpj", 22), ("JPN:jcp", 10)]
                ),
            ],
        ),
        (
            "BRA",
            houses![
                house(Lower, "Chamber of Deputies", 513, Equal, 14, &[]),
                house(
                    Upper,
                    "Federal Senate",
                    81,
                    Equal,
                    20,
                    &[("BRA:psdb", 38), ("BRA:pmdb", 32), ("BRA:pt", 10)]
                ),
            ],
        ),
        (
            "ZAF",
            houses![
                house(Lower, "National Assembly", 400, Equal, 6, &[]),
                house(
                    Upper,
                    "National Council of Provinces",
                    90,
                    Delay,
                    8,
                    &[("ZAF:anc", 66), ("ZAF:dp", 14), ("ZAF:ifp", 12)]
                ),
            ],
        ),
        // Appointed by the crown; it reviews drafts and cannot refuse them.
        (
            "SAU",
            houses![house(
                Consultative,
                "Consultative Assembly",
                90,
                Advisory,
                0,
                &[]
            )],
        ),
        (
            "IRN",
            houses![
                house(Lower, "Islamic Consultative Assembly", 270, Equal, 10, &[]),
                // Six clerics and six jurists who review every law and every candidate.
                house(
                    Upper,
                    "Guardian Council",
                    12,
                    Equal,
                    0,
                    &[("IRN:clerical", 100)]
                ),
            ],
        ),
        (
            "CUB",
            houses![house(
                Lower,
                "National Assembly of People's Power",
                601,
                Equal,
                0,
                &[]
            )],
        ),
        (
            "PRK",
            houses![house(
                Lower,
                "Supreme People's Assembly",
                687,
                Equal,
                12,
                &[]
            )],
        ),
        ("MMR", &[]),
    ]
};
const fn names(
    given: [&'static str; 8],
    family: [&'static str; 12],
    family_first: bool,
) -> Officers {
    Officers {
        given,
        family,
        family_first,
    }
}
/// Invented combinations of ordinary names. They stand for nobody.
pub(in crate::strategy) static OFFICERS: [(&str, Officers); 15] = [
    (
        "GBR",
        names(
            [
                "Alastair", "Fiona", "Rupert", "Gareth", "Imogen", "Callum", "Hugh", "Nerys",
            ],
            [
                "Thornbury",
                "Penhallow",
                "Ashdown-Reed",
                "Macrae",
                "Wetherby",
                "Trevelyn",
                "Oakes",
                "Halloran",
                "Pryce",
                "Dunmore",
                "Lockhart",
                "Selby",
            ],
            false,
        ),
    ),
    (
        "USA",
        names(
            [
                "Walter", "Denise", "Curtis", "Elena", "Raymond", "Marcus", "Joyce", "Travis",
            ],
            [
                "Holloway",
                "Brandt",
                "Castellane",
                "Whitlock",
                "Odom",
                "Verhoeven",
                "Pruitt",
                "Lindqvist",
                "Tolliver",
                "Marchetti",
                "Kessler",
                "Yarrow",
            ],
            false,
        ),
    ),
    (
        "FRA",
        names(
            [
                "Etienne", "Solange", "Bastien", "Lucien", "Odile", "Gauthier", "Mathilde",
                "Armand",
            ],
            [
                "Delacourt",
                "Vauquelin",
                "Marchandeau",
                "Rochebrune",
                "Tessier",
                "Lavigne",
                "Castelnau",
                "Perrault",
                "Gontard",
                "Beaumanoir",
                "Sorel",
                "Fauchard",
            ],
            false,
        ),
    ),
    (
        "DEU",
        names(
            [
                "Konrad", "Annelie", "Jochen", "Matthias", "Ulrike", "Holger", "Dietmar", "Sabine",
            ],
            [
                "Reuter",
                "Hallbach",
                "Steinmetz",
                "Kruse",
                "Lindenau",
                "Vogt",
                "Brockhaus",
                "Ehlers",
                "Marbach",
                "Thiele",
                "Wendland",
                "Osterkamp",
            ],
            false,
        ),
    ),
    (
        "RUS",
        names(
            [
                "Arkady", "Viktor", "Galina", "Leonid", "Pavel", "Yegor", "Tamara", "Stepan",
            ],
            [
                "Voronin",
                "Belyakov",
                "Zimin",
                "Okhotin",
                "Ryabov",
                "Lazarenko",
                "Tikhonov",
                "Gromyshev",
                "Sorokin",
                "Drozdov",
                "Kalugin",
                "Morozenko",
            ],
            false,
        ),
    ),
    (
        "CHN",
        names(
            [
                "Guoliang", "Weimin", "Jianhua", "Lihong", "Zhiyuan", "Haifeng", "Shulan",
                "Yongkang",
            ],
            [
                "Qiao", "Shen", "Luo", "Fang", "Dong", "Meng", "Tang", "Xue", "Cheng", "Gu", "Pan",
                "Yan",
            ],
            true,
        ),
    ),
    (
        "IND",
        names(
            [
                "Arvind", "Meera", "Harish", "Vikrant", "Lakshmi", "Sanjay", "Rohit", "Devika",
            ],
            [
                "Rathore",
                "Menon",
                "Kulkarni",
                "Sandhu",
                "Chatterji",
                "Iyer",
                "Bhandari",
                "Deshmukh",
                "Nair",
                "Chauhan",
                "Mistry",
                "Gokhale",
            ],
            false,
        ),
    ),
    (
        "JPN",
        names(
            [
                "Kenji", "Haruko", "Takumi", "Shinobu", "Noboru", "Masaru", "Emi", "Isamu",
            ],
            [
                "Kurosaki",
                "Hayashida",
                "Morinaga",
                "Shiraishi",
                "Okabe",
                "Tsukino",
                "Arakawa",
                "Minamoto",
                "Ogata",
                "Fujisawa",
                "Narita",
                "Kitagawa",
            ],
            true,
        ),
    ),
    (
        "BRA",
        names(
            [
                "Renato", "Beatriz", "Otavio", "Helena", "Caio", "Murilo", "Lucia", "Anselmo",
            ],
            [
                "Tavares",
                "Figueira",
                "Monteiro",
                "Brandao",
                "Sampaio",
                "Valadares",
                "Nogueira",
                "Peixoto",
                "Rezende",
                "Quintela",
                "Aguiar",
                "Lacerda",
            ],
            false,
        ),
    ),
    (
        "ZAF",
        names(
            [
                "Themba", "Pieter", "Nomsa", "Sipho", "Anneke", "Lwazi", "Johan", "Zanele",
            ],
            [
                "Mokoena",
                "Vermaak",
                "Dlamini",
                "Nkosi",
                "Pretorius",
                "Khumalo",
                "Steyn",
                "Mabaso",
                "Radebe",
                "Coetsee",
                "Zwane",
                "Hendricks",
            ],
            false,
        ),
    ),
    (
        "SAU",
        names(
            [
                "Faisal", "Nasser", "Turki", "Khalid", "Majed", "Saad", "Yousef", "Badr",
            ],
            [
                "Al-Rumaih",
                "Al-Harthy",
                "Al-Qasim",
                "Al-Dossary",
                "Al-Zahir",
                "Al-Mutlaq",
                "Al-Shammar",
                "Al-Ghanem",
                "Al-Bassam",
                "Al-Najdi",
                "Al-Fahad",
                "Al-Subaie",
            ],
            false,
        ),
    ),
    (
        "IRN",
        names(
            [
                "Dariush", "Behrouz", "Kaveh", "Mehran", "Siavash", "Farhad", "Rostam", "Arash",
            ],
            [
                "Tehranchi",
                "Golshan",
                "Farrokhi",
                "Zandpour",
                "Kermani",
                "Rostami",
                "Sohrabi",
                "Daneshvar",
                "Moradi",
                "Yazdani",
                "Shirazi",
                "Parsa",
            ],
            false,
        ),
    ),
    (
        "CUB",
        names(
            [
                "Osvaldo", "Yadira", "Ramiro", "Leonel", "Mirta", "Evelio", "Nestor", "Caridad",
            ],
            [
                "Batista-Leal",
                "Quintana",
                "Valdivia",
                "Montero",
                "Arencibia",
                "Portal",
                "Cabrales",
                "Fonseca",
                "Ledesma",
                "Zayas",
                "Pedroso",
                "Varona",
            ],
            false,
        ),
    ),
    (
        "PRK",
        names(
            [
                "Chol-su",
                "Yong-ho",
                "Myong-guk",
                "Sun-hui",
                "Kwang-il",
                "Tae-song",
                "Jong-min",
                "Hye-ran",
            ],
            [
                "Paek", "Ryang", "Ko", "Sim", "Rim", "Om", "Chae", "Hyon", "Tak", "Pyon", "So",
                "Ma",
            ],
            true,
        ),
    ),
    (
        "MMR",
        names(
            [
                "Aung", "Khin", "Htun", "Soe", "Win", "Thida", "Zaw", "Myint",
            ],
            [
                "Naing Oo",
                "Thant Lin",
                "Kyaw Hla",
                "Maung Shein",
                "Sandar Moe",
                "Ye Htut",
                "Nyunt Wai",
                "Lwin Aye",
                "Phone Tun",
                "Hlaing Bo",
                "Min Thu",
                "Zeya Kyi",
            ],
            false,
        ),
    ),
];
/// Organisations are named after the city they were founded in.
pub(in crate::strategy) const CITIES: [(&str, &str); 15] = [
    ("BRA", "Brasília"),
    ("CHN", "Beijing"),
    ("CUB", "Havana"),
    ("DEU", "Berlin"),
    ("FRA", "Paris"),
    ("GBR", "London"),
    ("IND", "New Delhi"),
    ("IRN", "Tehran"),
    ("JPN", "Tokyo"),
    ("MMR", "Yangon"),
    ("PRK", "Pyongyang"),
    ("RUS", "Moscow"),
    ("SAU", "Riyadh"),
    ("USA", "Washington"),
    ("ZAF", "Pretoria"),
];
/// Real land borders between the powers and regional states.
pub(in crate::strategy) const LAND_BORDERS: [(&str, &[&str]); 13] = [
    ("USA", &["CAN", "MEX"]),
    ("GBR", &["IRL"]),
    ("FRA", &["ESP", "BEL", "LUX", "CHE", "ITA"]),
    (
        "DEU",
        &["POL", "CZE", "AUT", "CHE", "LUX", "BEL", "NLD", "DNK"],
    ),
    (
        "RUS",
        &[
            "NOR", "FIN", "EST", "LVA", "LTU", "POL", "BLR", "UKR", "GEO", "AZE", "KAZ", "MNG",
        ],
    ),
    (
        "CHN",
        &[
            "MNG", "KAZ", "KGZ", "TJK", "AFG", "PAK", "NPL", "BTN", "LAO", "VNM",
        ],
    ),
    ("IND", &["PAK", "NPL", "BTN", "BGD"]),
    (
        "BRA",
        &[
            "URY", "ARG", "PRY", "BOL", "PER", "COL", "VEN", "GUY", "SUR",
        ],
    ),
    ("ZAF", &["NAM", "BWA", "ZWE", "MOZ", "SWZ", "LSO"]),
    ("SAU", &["JOR", "IRQ", "KWT", "QAT", "ARE", "OMN", "YEM"]),
    ("IRN", &["IRQ", "TUR", "ARM", "AZE", "TKM", "AFG", "PAK"]),
    ("PRK", &["KOR"]),
    ("MMR", &["BGD", "THA", "LAO"]),
];
/// Authored strength of land missiles, submarines and bombers, then early warning.
pub(in crate::strategy) const NUCLEAR_FORCES: [(&str, [i32; 3], i32); 6] = [
    ("USA", [28, 44, 28], 92),
    ("RUS", [52, 26, 16], 66),
    ("FRA", [0, 14, 5], 55),
    ("GBR", [0, 13, 0], 60),
    ("CHN", [13, 1, 4], 25),
    ("IND", [2, 0, 4], 12),
];
/// Authored size of civil nuclear industry.
pub(in crate::strategy) const CIVIL_NUCLEAR: [(&str, i32); 15] = [
    ("USA", 95),
    ("RUS", 85),
    ("FRA", 95),
    ("GBR", 80),
    ("CHN", 45),
    ("IND", 50),
    ("JPN", 92),
    ("DEU", 85),
    ("BRA", 45),
    ("ZAF", 55),
    ("IRN", 24),
    ("PRK", 30),
    ("SAU", 4),
    ("CUB", 6),
    ("MMR", 2),
];
use FormationKind as K;
type Units = &'static [(FormationKind, i32)];
/// Formations of army, navy and air force with their share in percent, then the doctrine
/// and how far it is taught. Authored for 1 January 2000, not historical.
#[rustfmt::skip]
pub(in crate::strategy) static ORDERS_OF_BATTLE: [(&str, [Units; 3], Option<Doctrine>, i32); 15] = [
    ("USA", [&[(K::Armoured, 35), (K::Expeditionary, 30), (K::Infantry, 25), (K::Special, 10)], &[(K::Carrier, 60), (K::Submarine, 40)], &[(K::Fighter, 50), (K::Strike, 50)]], Some(Doctrine::Manoeuvre), 2),
    ("RUS", [&[(K::Armoured, 35), (K::Infantry, 35), (K::Infantry, 22), (K::Special, 8)], &[(K::Submarine, 60), (K::Escort, 40)], &[(K::Fighter, 50), (K::Strike, 50)]], Some(Doctrine::Firepower), 2),
    ("CHN", [&[(K::Infantry, 36), (K::Infantry, 30), (K::Armoured, 24), (K::Expeditionary, 10)], &[(K::Escort, 100)], &[(K::Fighter, 50), (K::Strike, 50)]], Some(Doctrine::Depth), 1),
    ("IND", [&[(K::Infantry, 40), (K::Armoured, 32), (K::Special, 28)], &[(K::Escort, 100)], &[(K::Strike, 100)]], None, 0),
    ("PRK", [&[(K::Infantry, 55), (K::Armoured, 25), (K::Special, 20)], &[(K::Submarine, 100)], &[(K::Fighter, 100)]], Some(Doctrine::Depth), 2),
    ("GBR", [&[(K::Expeditionary, 55), (K::Armoured, 45)], &[(K::Carrier, 100)], &[(K::Strike, 100)]], Some(Doctrine::Manoeuvre), 1),
    ("FRA", [&[(K::Expeditionary, 50), (K::Armoured, 50)], &[(K::Carrier, 100)], &[(K::Strike, 100)]], Some(Doctrine::Firepower), 1),
    ("DEU", [&[(K::Armoured, 60), (K::Infantry, 40)], &[(K::Submarine, 100)], &[(K::Fighter, 100)]], Some(Doctrine::Manoeuvre), 1),
    ("IRN", [&[(K::Infantry, 65), (K::Special, 35)], &[(K::Submarine, 100)], &[(K::Fighter, 100)]], Some(Doctrine::Depth), 1),
    ("SAU", [&[(K::Armoured, 100)], &[(K::Escort, 100)], &[(K::Strike, 100)]], Some(Doctrine::Firepower), 1),
    ("CUB", [&[(K::Infantry, 100)], &[(K::Escort, 100)], &[(K::Fighter, 100)]], Some(Doctrine::Depth), 1),
    ("JPN", [&[(K::Infantry, 100)], &[(K::Escort, 100)], &[(K::Fighter, 100)]], None, 0),
    ("BRA", [&[(K::Infantry, 100)], &[(K::Escort, 100)], &[(K::Fighter, 100)]], None, 0),
    ("ZAF", [&[(K::Infantry, 100)], &[(K::Escort, 100)], &[(K::Fighter, 100)]], None, 0),
    ("MMR", [&[(K::Infantry, 100)], &[(K::Escort, 100)], &[(K::Fighter, 100)]], None, 0),
];
/// Percent of voters who turn out in an ordinary year. AUTHORED, near recent elections.
pub(in crate::strategy) const TURNOUTS: [(&str, i32); 15] = [
    ("BRA", 78),
    ("CHN", 64),
    ("CUB", 64),
    ("DEU", 78),
    ("FRA", 64),
    ("GBR", 60),
    ("IND", 60),
    ("IRN", 64),
    ("JPN", 64),
    ("MMR", 64),
    ("PRK", 64),
    ("RUS", 64),
    ("SAU", 64),
    ("USA", 54),
    ("ZAF", 78),
];
/// Countries whose people have several given names and none that is inherited.
pub(in crate::strategy) const NO_FAMILY_NAMES: [&str; 1] = ["MMR"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_country_of_the_base_pack_lacks_a_row() {
        let codes = |rows: Vec<&str>| {
            let mut rows = rows;
            rows.sort_unstable();
            rows
        };
        let all = codes(CREDIT_OPENINGS.iter().map(|c| c.country).collect());
        assert_eq!(all.len(), 15);
        assert!(all.iter().all(|c| power_kit(c).is_none()));
        let tables = [
            codes(CURRENCY_OPENINGS.iter().map(|c| c.country).collect()),
            codes(CHARACTERS.iter().map(|c| c.id).collect()),
            codes(SOCIETIES.iter().map(|c| c.country).collect()),
            codes(MODERN_LAWS.iter().map(|c| c.0).collect()),
            codes(PENSIONS.iter().map(|c| c.0).collect()),
            codes(CHAMBERS.iter().map(|c| c.0).collect()),
            codes(OFFICERS.iter().map(|c| c.0).collect()),
            codes(CITIES.iter().map(|c| c.0).collect()),
            codes(CIVIL_NUCLEAR.iter().map(|c| c.0).collect()),
            codes(ORDERS_OF_BATTLE.iter().map(|c| c.0).collect()),
            codes(TURNOUTS.iter().map(|c| c.0).collect()),
        ];
        for rows in tables {
            assert_eq!(rows, all);
        }
    }
    #[test]
    fn names_follow_the_custom_of_every_country() {
        for code in ["CHN", "JPN", "PRK", "KOR", "VNM", "HUN"] {
            assert!(family_first(code), "{code}");
        }
        for code in ["USA", "BRA", "TUR", "MMR"] {
            assert!(!family_first(code), "{code}");
        }
    }
}
