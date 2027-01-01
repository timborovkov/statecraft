//! What sets the plans of the countries with a tree of their own apart at the root: where the
//! shared focuses stand, which of them a country does without, and one chain of missions about
//! the goods it really makes, sells and buys.
//!
//! A mission that runs out of time opens a second way on, so that no chain ends in a loss.
//! Names, choices and effects are authored; the shares that missions ask for were set against
//! the trade of the opening day.
use super::super::{FocusFrame, FocusLimb, FocusMove};
use super::short::*;

/// A focus that hangs elsewhere: its part of the plan, then all and any of what comes first.
pub(super) const fn at(
    id: &'static str,
    limb: FocusLimb,
    all: &'static [&'static str],
    any: &'static [&'static str],
) -> FocusMove {
    FocusMove { id, limb, all, any }
}

#[rustfmt::skip]
pub(in crate::strategy::focus) const FRAMES: &[FocusFrame] = &[
    FocusFrame { country: "ARG", without: &[("listening_posts", "force_review"), ("joint_command", "force_review")], moved: &[
        at("harvest_guarantee", ECO, &["export_offensive"], &[]), at("arg_memory", SOC, &["social_contract"], &[]), at("arg_closed_file", SOC, &["social_contract"], &[]),
    ], chain: &[
        focus("arg_silos", ECO, "Silos on the Parana", "grains", 130, "Farmers can wait for a better price. Traders at the port lose their bargains.").all(&["harvest_guarantee"])
            .gives(&[R::Reserve("grain", 45), R::Site("food_works", P::Usual, 20), R::Group(G::Business, -4)]).lean(6),
        mission("arg_full_ships", ECO, "Full Ships of Grain", "package", "Grain makes up a quarter of all exports, or 850 thousand people work on grain farms.").all(&["arg_silos"])
            .needs(&[C::Any(&[C::Sells("grain", 25), C::Runs("grain_farm", 850)])]).within(1800).gives(&[R::Gain(E::Income, 8), R::Group(G::Farmers, 5)]),
        focus("arg_beef", ECO, "Beef for Better Prices", "storefront", 140, "Grain alone did not fill the ships. Herds are vaccinated and the meat carries a seal.").lost(&["arg_full_ships"])
            .gives(&[R::Method("ranch", "Modern farming"), R::Gain(E::Income, 4), R::Group(G::Labour, -4)]).lean(10),
        mission("arg_mill_first", ECO, "Milled Before It Is Shipped", "factory", "Prepared food makes up at least an eighth of all exports.").any(&["arg_full_ships", "arg_beef"])
            .needs(&[C::Sells("groceries", 13)]).gives(&[R::Gain(E::Income, 7), R::Group(G::Labour, 5)]),
        mission("arg_own_tractors", ECO, "Tractors Made Here", "tractor", "Works at home make at least 85 percent of the machine tools the country uses.").all(&["arg_mill_first", "arg_industry"])
            .needs(&[C::Makes("machine_tools", 85)]).gives(&[R::Gain(E::Production, 2), R::Gain(E::Prestige, 5)]),
    ] },
    FocusFrame { country: "BRA", without: &[("summit_circuit", "foreign_service")], moved: &[
        at("listening_posts", ECO, &["energy_security"], &[]), at("harvest_guarantee", ECO, &["growth_compact"], &[]), at("joint_command", ARM, &[], &["bra_peacekeepers", "bra_hard_border"]),
    ], chain: &[
        focus("bra_ore_price", ECO, "A Fair Price for Ore", "scales", 120, "An export duty on iron ore pays for railways and rewards those who smelt at home. Mining firms object.").all(&["export_offensive"])
            .gives(&[R::Duty("iron_ore", 0, 8), R::Site("haulage", P::Poorest, 20), R::Group(G::Business, -6)]).lean(4),
        mission("bra_steel_abroad", ECO, "Steel Instead of Ore", "factory", "Steel makes up at least seven percent of all exports.").all(&["bra_ore_price"])
            .needs(&[C::Sells("steel", 7)]).within(2000).gives(&[R::Gain(E::Income, 9), R::Group(G::Labour, 5)]),
        focus("bra_scrap", ECO, "Furnaces That Eat Scrap", "swap", 150, "The old furnaces were too dear. Electric ones melt scrap and need fewer hands.").lost(&["bra_steel_abroad"])
            .gives(&[R::Method("steelworks", "Electric arc furnaces"), R::World(2), R::Group(G::Labour, -5)]).lean(10),
        mission("bra_wings", ECO, "Aircraft Over Every Continent", "airplane", "Aircraft make up at least five percent of all exports.").all(&["export_offensive"])
            .needs(&[C::Sells("aircraft", 5)]).gives(&[R::Gain(E::Prestige, 6), R::Gain(E::Research, 4)]),
        mission("bra_maker", ECO, "More Than Raw Materials", "star", "Works at home cover four fifths of the machine tools and of the engines the country uses.").all(&["bra_wings"]).any(&["bra_steel_abroad", "bra_scrap"])
            .needs(&[C::Makes("machine_tools", 80), C::Makes("engines", 80)]).gives(&[R::Gain(E::Production, 3), R::Gain(E::Prestige, 4)]),
    ] },
    FocusFrame { country: "COD", without: &[("export_offensive", "growth_compact"), ("listening_posts", "force_review")], moved: &[
        at("civil_service", STA, &["growth_compact"], &[]), at("force_review", ARM, &["cod_2"], &[]),
    ], chain: &[
        mission("cod_open_river", ECO, "Boats on the River Again", "sailboat", "Unrest falls below thirty-five, so that goods can travel.").all(&["cod_railway"])
            .needs(&[C::UnrestBelow(35)]).within(1500).gives(&[R::Site("port", P::Usual, 15), R::Gain(E::Income, 6)]),
        focus("cod_airstrips", ECO, "Supplies by Air", "airplane", 120, "The river stayed closed. Small aircraft carry seed, medicine and mail at a high price.").lost(&["cod_open_river"])
            .gives(&[R::Gain(E::Cash, -20), R::Unrest(-5), R::Site("airport", P::Poorest, 10)]).lean(12),
        mission("cod_second_leg", ECO, "Not Only From the Mines", "coins", "Coffee brings in at least five percent of export earnings.").any(&["cod_open_river", "cod_airstrips"])
            .needs(&[C::Sells("coffee", 5)]).gives(&[R::Group(G::Farmers, 7), R::Gain(E::Income, 7)]),
        mission("cod_own_fuel", ECO, "Fuel That Stays", "gas_pump", "Refineries at home make at least half of the fuel the country burns.").all(&["cod_refinery", "cod_second_leg"])
            .needs(&[C::Makes("fuel", 50)]).gives(&[R::Gain(E::EnergyCapacity, 6), R::Gain(E::Prestige, 5)]),
        focus("cod_refinery", ECO, "A Refinery at the Coast", "factory", 160, "The country sells crude and buys petrol. A refinery ends that, and the traders in between protest.").all(&["energy_security"])
            .gives(&[R::Site("refinery", P::Coast, 35), R::Duty("oil", 0, 5), R::Group(G::Business, -5)]).lean(4),
    ] },
    FocusFrame { country: "CUB", without: &[("civil_service", "open_government"), ("listening_posts", "force_review")], moved: &[
        at("export_offensive", ECO, &["foreign_service"], &[]), at("harvest_guarantee", SOC, &[], &[]), at("joint_command", ARM, &[], &["cub_hedgehog", "cub_barracks_business"]),
    ], chain: &[
        mission("cub_cigars", ECO, "A Label Everyone Knows", "star", "Tobacco makes up a tenth of all exports, or 360 thousand people work on its fields.").all(&["export_offensive"])
            .needs(&[C::Any(&[C::Sells("tobacco", 10), C::Runs("tobacco_estate", 360)])]).within(1600).gives(&[R::Gain(E::Income, 7), R::Gain(E::Prestige, 3)]),
        focus("cub_bottles", ECO, "Rum for New Markets", "storefront", 120, "Cigars alone did not pay the bills. Distilleries get new stills and the best rum leaves the island.").lost(&["cub_cigars"])
            .gives(&[R::Site("drinks_works", P::Usual, 20), R::Gain(E::Income, 4), R::Gain(E::PublicMood, -1)]).lean(10),
        mission("cub_medicine_chest", SOC, "The Medicine Chest", "pill", "Home laboratories make a fifth more medicine than the country uses.").all(&["cub_vaccine_lab", "cub_1"])
            .needs(&[C::Makes("medicines", 120)]).gives(&[R::Gain(E::PublicMood, 2), R::World(3)]),
        mission("cub_lights_on", ECO, "A Year Without Blackouts", "lightning", "Medicines make up at least five percent of all exports, and 55 percent of the fuel is refined at home.").any(&["cub_cigars", "cub_bottles"]).all(&["cub_medicine_chest", "energy_security"])
            .needs(&[C::Sells("medicines", 5), C::Makes("fuel", 55)]).gives(&[R::Gain(E::EnergyCapacity, 8), R::Loyalty(6)]),
        mission("cub_ration_book", SOC, "More Than the Ration Book", "storefront", "A target for the standard of living is met in a state plan.").all(&["harvest_guarantee"]).open(&[C::PlansEconomy])
            .needs(&[C::Met(StateAim::Living, 1)]).gives(&[R::Gain(E::PublicMood, 1), R::Legitimacy(5)]),
    ] },
    FocusFrame { country: "ETH", without: &[("summit_circuit", "foreign_service"), ("listening_posts", "force_review")], moved: &[
        at("harvest_guarantee", SOC, &[], &[]), at("social_contract", SOC, &["harvest_guarantee"], &[]), at("export_offensive", ECO, &["harvest_guarantee"], &[]),
    ], chain: &[
        focus("eth_washing", ECO, "Washing Stations", "drop", 120, "Washed coffee fetches a better price. Buyers who mixed good and bad beans lose their trade.").all(&["export_offensive"])
            .gives(&[R::Site("coffee_estate", P::Usual, 20), R::Group(G::Farmers, 6), R::Group(G::Business, -4), R::Gain(E::Cash, -10)]).lean(6),
        mission("eth_origin", ECO, "The Home of Coffee", "star", "Coffee makes up at least three tenths of all exports.").all(&["eth_washing"])
            .needs(&[C::Sells("coffee", 30)]).within(1700).gives(&[R::Gain(E::Income, 8), R::Gain(E::Prestige, 3)]),
        focus("eth_flowers", ECO, "Flowers and Vegetables by Air", "leaf", 140, "Coffee prices fell. Greenhouses near the airport grow roses on land that fed villages.").lost(&["eth_origin"])
            .gives(&[R::Site("garden_farm", P::Capital, 25), R::Gain(E::Income, 5), R::Group(G::Farmers, -5)]).lean(10),
        mission("eth_reserve", SOC, "No Hungry Year", "grains", "The country grows a little more grain than it uses, and unrest stays below forty.").all(&["social_contract", "eth_school_all"])
            .needs(&[C::Makes("grain", 105), C::UnrestBelow(40)]).within(3000).gives(&[R::Gain(E::PublicMood, 2), R::Gain(E::FoodCapacity, 5)]),
        focus("eth_food_bank", SOC, "Grain Bought in Time", "package", 110, "Rains failed again. The state buys grain abroad before prices rise.").lost(&["eth_reserve"])
            .gives(&[R::Reserve("grain", 60), R::Unrest(-4), R::Gain(E::Cash, -20)]).lean(14),
        mission("eth_cloth", ECO, "Cloth From Our Own Cotton", "factory", "Clothes make up at least an eighth of all exports.").any(&["eth_origin", "eth_flowers"]).all(&["eth_factories"])
            .needs(&[C::Sells("clothes", 12)]).gives(&[R::Gain(E::Income, 9), R::Group(G::Labour, 5)]),
    ] },
    FocusFrame { country: "GRC", without: &[("listening_posts", "force_review"), ("civil_service", "open_government")], moved: &[
        at("export_offensive", ECO, &["foreign_service"], &[]), at("harvest_guarantee", ECO, &["export_offensive"], &[]), at("grc_forests", SOC, &["social_contract"], &[]),
    ], chain: &[
        focus("grc_flag", ECO, "Ships Under the Home Flag", "anchor", 130, "Lower fees bring ships home to the register. The Treasury gives up income it counted on.").all(&["export_offensive"])
            .gives(&[R::Site("shipyard", P::Coast, 20), R::Group(G::Business, 6), R::Gain(E::Income, -4)]).lean(6),
        mission("grc_table", ECO, "Oil, Wine and Fruit", "storefront", "Food makes up six percent of all exports, or sixty thousand people work in food factories.").all(&["harvest_guarantee"])
            .needs(&[C::Any(&[C::Sells("groceries", 6), C::Runs("food_works", 60)])]).within(1800).gives(&[R::Group(G::Farmers, 7), R::Gain(E::Income, 5)]),
        focus("grc_co_ops", ECO, "Co-operatives Learn to Sell", "users", 120, "Good oil left the country in unmarked barrels. Growers bottle it together; the old dealers fight it.").lost(&["grc_table"])
            .gives(&[R::Site("food_works", P::Usual, 20), R::Group(G::Farmers, 4), R::Group(G::Business, -5)]).lean(10),
        mission("grc_sun_and_sea", ECO, "A Living on Every Island", "suitcase", "Low unrest, debt below 45 percent of output, and nine tenths of prepared food made at home.").all(&["grc_flag"]).any(&["grc_table", "grc_co_ops"])
            .needs(&[C::UnrestBelow(30), C::DebtBelow(45), C::Makes("groceries", 90)]).gives(&[R::Gain(E::Income, 8), R::Gain(E::Prestige, 4)]),
    ] },
    FocusFrame { country: "IDN", without: &[("joint_command", "force_review")], moved: &[
        at("harvest_guarantee", ECO, &["growth_compact"], &[]), at("listening_posts", WOR, &["summit_circuit"], &[]), at("idn_transmigrants", SOC, &["social_contract"], &[]),
    ], chain: &[
        focus("idn_logs", ECO, "No More Round Logs", "tree", 120, "Raw timber may no longer leave the islands cheaply. Furniture makers gain, loggers lose.").all(&["export_offensive"])
            .gives(&[R::Duty("timber", 0, 20), R::Site("furniture_works", P::Usual, 25), R::Group(G::Business, -6)]).lean(4),
        mission("idn_workshops", ECO, "Chairs for the World", "storefront", "Furniture makes up at least three percent of all exports.").all(&["idn_logs"])
            .needs(&[C::Sells("furniture", 3)]).within(1600).gives(&[R::Gain(E::Income, 7), R::Group(G::Labour, 5)]),
        focus("idn_rubber", ECO, "Tyres From Our Own Rubber", "engine", 140, "Furniture did not sell. Rubber growers get new trees and a buyer at home.").lost(&["idn_workshops"])
            .gives(&[R::Method("rubber_estate", "Tractors and fertiliser"), R::Site("car_works", P::Usual, 20), R::Group(G::Labour, -4)]).lean(10),
        mission("idn_rice", SOC, "Rice Without Ships", "grains", "Fields at home grow at least 85 percent of the grain the country uses.").all(&["harvest_guarantee"])
            .needs(&[C::Makes("grain", 85)]).within(2400).gives(&[R::Gain(E::PublicMood, 1), R::Group(G::Farmers, 6)]),
        focus("idn_rice_ships", SOC, "Rice Bought in Good Years", "package", 100, "The harvest was not enough. The agency buys rice while it is cheap, and farmers complain.").lost(&["idn_rice"])
            .gives(&[R::Reserve("grain", 45), R::Unrest(-4), R::Group(G::Farmers, -6)]).lean(12),
        mission("idn_archipelago", ECO, "One Market of Islands", "sailboat", "Electronics: seven percent of exports, or 370 thousand people at work on them. Unrest below forty.").any(&["idn_workshops", "idn_rubber"])
            .needs(&[C::Any(&[C::Sells("electronics", 7), C::Runs("electronics_works", 370)]), C::UnrestBelow(40)]).gives(&[R::Gain(E::Production, 2), R::Gain(E::Prestige, 4)]),
    ] },
    FocusFrame { country: "IRN", without: &[("harvest_guarantee", "social_contract")], moved: &[
        at("listening_posts", STA, &["open_government"], &[]), at("social_contract", SOC, &["open_government"], &[]), at("export_offensive", ECO, &["energy_security"], &[]),
    ], chain: &[
        focus("irn_reinjection", ECO, "Pressure for Tired Wells", "drop", 150, "Gas is pressed back into old oil fields. It cannot be sold twice.").all(&["energy_security"])
            .gives(&[R::Method("oil_field", "Water and gas injection"), R::Gain(E::Income, 5), R::Gain(E::Cash, -20)]).lean(6),
        mission("irn_own_petrol", ECO, "Petrol From Our Own Refineries", "gas_pump", "Refineries at home make a third more fuel than the country burns.").all(&["irn_refineries"])
            .needs(&[C::Makes("fuel", 133)]).within(2200).gives(&[R::Gain(E::Income, 7), R::Gain(E::Prestige, 4)]),
        focus("irn_cards", ECO, "Petrol on a Card", "receipt", 100, "The refineries fell short. Each driver gets a cheap ration and pays the full price beyond it.").lost(&["irn_own_petrol"])
            .gives(&[R::Reserve("fuel", 30), R::Gain(E::Income, 6), R::Unrest(6)]).lean(10),
        mission("irn_beyond_crude", ECO, "More Than Crude", "factory", "Chemicals make up three percent of all exports, or three thousand people work in chemical works.").all(&["irn_reinjection"]).any(&["irn_own_petrol", "irn_cards"])
            .needs(&[C::Any(&[C::Sells("chemicals", 3), C::Runs("chemical_works", 3)])]).gives(&[R::Gain(E::Income, 9), R::Group(G::Business, 5)]),
        mission("irn_own_steel", ECO, "Steel for Our Own Bridges", "hammer", "Furnaces at home make at least 45 percent of the steel the country uses.").all(&["irn_beyond_crude"])
            .needs(&[C::Makes("steel", 45)]).gives(&[R::Gain(E::Production, 2), R::Group(G::Labour, 5)]),
    ] },
    FocusFrame { country: "KAZ", without: &[("harvest_guarantee", "social_contract"), ("listening_posts", "force_review")], moved: &[
        at("force_review", ARM, &["foreign_service"], &[]), at("export_offensive", ECO, &["energy_security"], &[]),
    ], chain: &[
        mission("kaz_virgin_fields", ECO, "Wheat Trains South", "grains", "Grain makes up at least five percent of all exports.").all(&["growth_compact"])
            .needs(&[C::Sells("grain", 5)]).within(1500).gives(&[R::Group(G::Farmers, 7), R::Gain(E::Income, 5)]),
        focus("kaz_fallow", ECO, "Grass on Tired Fields", "leaf", 120, "The steppe was ploughed too far. Poor fields go back to grass and herds.").lost(&["kaz_virgin_fields"])
            .gives(&[R::Site("ranch", P::Usual, 25), R::Gain(E::FoodCapacity, 5), R::Group(G::Farmers, -4)]).lean(10),
        focus("kaz_smelt", ECO, "Metal, Not Ore", "hammer", 150, "A licence on raw copper and new furnaces keep the better-paid work in the country.").all(&["export_offensive"])
            .gives(&[R::Duty("copper", 0, 10), R::Site("steelworks", P::Usual, 25), R::Group(G::Business, -6)]).lean(4),
        mission("kaz_metal_belt", ECO, "The Metal Belt", "factory", "Steel makes up at least a tenth of all exports.").all(&["kaz_smelt"])
            .needs(&[C::Sells("steel", 10)]).gives(&[R::Gain(E::Income, 8), R::Group(G::Labour, 6)]),
        mission("kaz_machine_yard", ECO, "Our Own Machines", "engine", "Six thousand people work in machine works, or four trade agreements bring machines from everywhere.").all(&["kaz_metal_belt"]).any(&["kaz_virgin_fields", "kaz_fallow"])
            .needs(&[C::Any(&[C::Runs("machine_works", 6), C::TradePartners(4)])]).gives(&[R::Gain(E::Production, 2), R::Gain(E::Prestige, 5)]),
    ] },
    FocusFrame { country: "MEX", without: &[("listening_posts", "force_review"), ("joint_command", "force_review")], moved: &[
        at("export_offensive", ECO, &["foreign_service"], &[]), at("harvest_guarantee", SOC, &["growth_compact"], &[]),
    ], chain: &[
        focus("mex_parts", ECO, "Parts Made at Home", "wrench", 140, "Assembly plants must buy more of their parts here. Some owners look for cheaper countries.").all(&["export_offensive"])
            .gives(&[R::Site("engine_works", P::Usual, 25), R::Site("plastics_works", P::Usual, 15), R::Group(G::Business, -6)]).lean(6),
        mission("mex_whole_car", ECO, "The Whole Car", "car", "Cars make up at least fifteen percent of all exports.").all(&["mex_parts"])
            .needs(&[C::Sells("cars", 15)]).within(2000).gives(&[R::Gain(E::Income, 9), R::Group(G::Labour, 5)]),
        focus("mex_harness", ECO, "Cables and Switches", "circuitry", 130, "The car makers went elsewhere. Their halls make electrical goods, for lower pay.").lost(&["mex_whole_car"])
            .gives(&[R::Site("electrical_works", P::Usual, 30), R::Gain(E::Income, 4), R::Group(G::Labour, -5)]).lean(10),
        mission("mex_maize", SOC, "Maize From the Village", "grains", "Fields at home grow at least nine tenths of the grain the country uses.").all(&["harvest_guarantee"])
            .needs(&[C::Makes("grain", 90)]).gives(&[R::Group(G::Farmers, 8), R::Unrest(-4)]),
        mission("mex_two_legs", ECO, "Fields and Factories", "star", "Plants at home cover three quarters of the electrical goods the country uses.").all(&["mex_maize"]).any(&["mex_whole_car", "mex_harness"])
            .needs(&[C::Makes("electrical", 75)]).gives(&[R::Gain(E::Production, 3), R::Gain(E::Prestige, 4)]),
    ] },
    FocusFrame { country: "MMR", without: &[("summit_circuit", "foreign_service"), ("civil_service", "open_government")], moved: &[
        at("listening_posts", STA, &["open_government"], &[]), at("harvest_guarantee", ECO, &[], &[]), at("export_offensive", ECO, &["harvest_guarantee"], &[]), at("mmr_storm", SOC, &["social_contract"], &[]),
    ], chain: &[
        mission("mmr_rice_bowl", ECO, "The Rice Bowl Refilled", "grains", "Grain makes up four percent of all exports, or fields grow a fifth more than the country uses.").all(&["harvest_guarantee"])
            .needs(&[C::Any(&[C::Sells("grain", 4), C::Makes("grain", 120)])]).within(1500).gives(&[R::Group(G::Farmers, 8), R::Gain(E::Income, 5)]),
        focus("mmr_ponds", ECO, "Ponds and Prawns", "boat", 120, "Rice stayed cheap. Fields near the coast become ponds, and the soil turns salty.").lost(&["mmr_rice_bowl"])
            .gives(&[R::Site("fishery", P::Coast, 25), R::Gain(E::Income, 5), R::Gain(E::FoodCapacity, -3)]).lean(10),
        focus("mmr_log_ban", ECO, "Teak Leaves as Furniture", "tree", 130, "A duty on raw teak feeds joiners in the towns. Officers with logging rights lose money.").all(&["export_offensive"])
            .gives(&[R::Duty("timber", 0, 20), R::Site("furniture_works", P::Usual, 20), R::Loyalty(-5)]).lean(2),
        mission("mmr_joiners", ECO, "Work for the Joiners", "hammer", "Furniture makes up two percent of all exports, or 100 thousand people work in joineries.").all(&["mmr_log_ban"]).any(&["mmr_rice_bowl", "mmr_ponds"])
            .needs(&[C::Any(&[C::Sells("furniture", 2), C::Runs("furniture_works", 100)])]).gives(&[R::Gain(E::Income, 7), R::World(3)]),
    ] },
    FocusFrame { country: "NLD", without: &[("joint_command", "force_review"), ("export_offensive", "growth_compact")], moved: &[
        at("harvest_guarantee", ECO, &["energy_security"], &[]), at("listening_posts", ARM, &["summit_circuit"], &[]), at("nld_river_room", SOC, &["social_contract"], &[]), at("nld_dikes", SOC, &["social_contract"], &[]),
    ], chain: &[
        focus("nld_glass", ECO, "Greenhouses That Give Heat", "leaf", 130, "Growers warm their glass with waste heat from factories. The pipes are dear, and growers pay in.").all(&["harvest_guarantee"])
            .gives(&[R::Method("garden_farm", "Modern farming"), R::Gain(E::EnergyCapacity, 5), R::Group(G::Farmers, -5)]).lean(6),
        mission("nld_dairy", ECO, "Butcher to the Neighbours", "storefront", "Meat makes up at least five percent of all exports.").all(&["nld_glass"])
            .needs(&[C::Sells("meat", 5)]).within(1600).gives(&[R::Group(G::Farmers, 6), R::Gain(E::Income, 5)]),
        focus("nld_fewer_herds", ECO, "Fewer Pigs, Cleaner Water", "drop", 120, "The market is full and the ditches are green. The state buys out farmers who want to stop.").lost(&["nld_dairy"])
            .gives(&[R::World(3), R::Gain(E::PublicMood, 1), R::Gain(E::Cash, -20)]).lean(8),
        mission("nld_light_on_glass", ECO, "The Machines Behind the Chips", "circuitry", "Machine tools make up at least nine percent of all exports.").all(&["nld_knowledge"])
            .needs(&[C::Sells("machine_tools", 9)]).gives(&[R::Gain(E::Research, 5), R::Gain(E::Income, 6)]),
        mission("nld_gateway", ECO, "Gateway of a Continent", "anchor", "Chemicals make up at least a tenth of all exports and debt stays below half of a year's output.").all(&["nld_light_on_glass"]).any(&["nld_dairy", "nld_fewer_herds"])
            .needs(&[C::Sells("chemicals", 10), C::DebtBelow(50)]).gives(&[R::Gain(E::Income, 7), R::Gain(E::Prestige, 5)]),
    ] },
    FocusFrame { country: "PRK", without: &[("summit_circuit", "foreign_service"), ("export_offensive", "growth_compact")], moved: &[
        at("harvest_guarantee", ECO, &[], &[]), at("civil_service", STA, &["harvest_guarantee"], &[]), at("listening_posts", ARM, &["joint_command"], &[]),
    ], chain: &[
        focus("prk_goats", SOC, "Goats on the Hillsides", "leaf", 110, "Schools and army units keep goats and rabbits on land too steep for the plough. The hills lose their trees.").all(&["harvest_guarantee"])
            .gives(&[R::Site("ranch", P::Poorest, 25), R::Gain(E::FoodCapacity, 5), R::Gain(E::Income, -3)]).lean(8),
        mission("prk_full_bowl", SOC, "A Full Bowl", "grains", "Fields at home grow at least 95 percent of the grain the country uses.").all(&["prk_goats", "prk_3"])
            .needs(&[C::Makes("grain", 95)]).within(2000).gives(&[R::Gain(E::PublicMood, 2), R::Loyalty(5)]),
        focus("prk_arduous", SOC, "Two Meals a Day", "users", 90, "The harvest failed the plan. Rations are cut again and the state buys what it can.").lost(&["prk_full_bowl"])
            .gives(&[R::Reserve("grain", 30), R::Gain(E::PublicMood, -1), R::Gain(E::Cash, -10), R::Unrest(-3)]).lean(14),
        mission("prk_coal_trains", ECO, "Coal for the Neighbour", "truck", "Mines at home cover all the coal the country burns, and unrest stays below fifty.").any(&["prk_full_bowl", "prk_arduous"])
            .needs(&[C::Makes("coal", 100), C::UnrestBelow(50)]).gives(&[R::Gain(E::Income, 8), R::Toward("CHN", 4)]),
        mission("prk_own_ore", ECO, "Steel Without Foreign Ore", "factory", "Mines at home supply nine tenths of the iron ore.").all(&["prk_juche_steel", "prk_coal_trains"])
            .needs(&[C::Makes("iron_ore", 90)]).gives(&[R::Gain(E::Production, 2), R::Gain(E::Procurement, 4)]),
        mission("prk_by_calendar", ECO, "Steel by the Calendar", "target", "A target for heavy industry is met in a state plan.").all(&["growth_compact"]).open(&[C::PlansEconomy])
            .needs(&[C::Met(StateAim::Industry, 1)]).gives(&[R::Gain(E::Prestige, 4), R::Loyalty(5)]),
    ] },
    FocusFrame { country: "SAU", without: &[("harvest_guarantee", "energy_security"), ("listening_posts", "force_review")], moved: &[
        at("summit_circuit", SOC, &["social_contract"], &[]), at("energy_security", ECO, &[], &[]), at("sau_1", ECO, &["energy_security"], &[]),
    ], chain: &[
        focus("sau_flares", ECO, "Gas for the Factories", "fire", 140, "Gas that was burnt at the wells is piped to new works. Ministries lose the income of cheap crude.").all(&["sau_1"])
            .gives(&[R::Method("oil_field", "Gas is collected"), R::Site("plastics_works", P::Coast, 25), R::Gain(E::Income, -4)]).lean(6),
        mission("sau_plastics", ECO, "From Barrels to Beads", "flask", "Plastics make up three percent of all exports, or sixteen thousand people work in plastics works.").all(&["sau_flares"])
            .needs(&[C::Any(&[C::Sells("plastics", 3), C::Runs("plastics_works", 16)])]).within(1800).gives(&[R::Gain(E::Income, 8), R::Group(G::Professionals, 5)]),
        focus("sau_fuel_ships", ECO, "Sell Petrol, Not Crude", "gas_pump", 150, "The plastics works ran at a loss. New refineries are a safer way to earn more from each barrel.").lost(&["sau_plastics"])
            .gives(&[R::Site("refinery", P::Coast, 35), R::Gain(E::Income, 4), R::World(-2)]).lean(10),
        mission("sau_first_ton", ECO, "Earning From Something Else", "star", "Chemicals make up six percent of all exports, or thirty thousand people work in chemical works.").any(&["sau_plastics", "sau_fuel_ships"])
            .needs(&[C::Any(&[C::Sells("chemicals", 6), C::Runs("chemical_works", 30)])]).gives(&[R::Gain(E::Income, 8), R::Gain(E::Prestige, 5)]),
        mission("sau_own_hands", SOC, "Work for the Young", "graduation", "At least 55 thousand people work in machine works.").all(&["sau_first_ton"])
            .needs(&[C::Runs("machine_works", 55)]).gives(&[R::Gain(E::PublicMood, 2), R::Unrest(-5)]),
    ] },
    FocusFrame { country: "ZAF", without: &[("listening_posts", "force_review"), ("joint_command", "force_review")], moved: &[
        at("civil_service", STA, &["social_contract"], &[]), at("export_offensive", ECO, &["energy_security"], &[]),
    ], chain: &[
        focus("zaf_shafts", ECO, "Safer Shafts", "hard_hat", 140, "Machines and inspectors go underground. Fewer miners die, and fewer are hired.").all(&["growth_compact"])
            .gives(&[R::Method("gold_mine", "Mechanised mining"), R::Gain(E::Income, 5), R::Group(G::Labour, -6)]).lean(6),
        mission("zaf_platinum", ECO, "The Metal in Every Exhaust", "star", "Ores of rare metals make up at least a fifth of all exports.").all(&["zaf_shafts"])
            .needs(&[C::Sells("rare_metals", 20)]).within(1700).gives(&[R::Gain(E::Income, 8), R::Gain(E::Prestige, 3)]),
        focus("zaf_after_gold", ECO, "Towns After the Mine", "house", 150, "Shafts close for good. Their towns get workshops, and wait for customers.").lost(&["zaf_platinum"])
            .gives(&[R::Site("machine_works", P::Usual, 25), R::Unrest(-3), R::Gain(E::Cash, -20)]).lean(12),
        mission("zaf_car_belt", ECO, "Cars for Two Oceans", "car", "Cars make up at least six percent of all exports.").all(&["export_offensive"])
            .needs(&[C::Sells("cars", 6)]).gives(&[R::Gain(E::Income, 7), R::Group(G::Labour, 6)]),
        mission("zaf_more_than_ore", ECO, "More Than What Lies Below", "factory", "Works at home cover four fifths of the machine tools the country uses.").all(&["zaf_car_belt"]).any(&["zaf_platinum", "zaf_after_gold"])
            .needs(&[C::Makes("machine_tools", 80)]).gives(&[R::Gain(E::Production, 2), R::Unrest(-5)]),
    ] },
    FocusFrame { country: "ESP", without: &[("listening_posts", "force_review")], moved: &[
        at("harvest_guarantee", ECO, &[], &[]), at("social_contract", SOC, &["growth_compact"], &[]), at("joint_command", ARM, &["summit_circuit"], &[]), at("esp_ebro", SOC, &["harvest_guarantee"], &[]), at("esp_coast_water", SOC, &["harvest_guarantee"], &[]),
    ], chain: &[
        focus("esp_drip", ECO, "Every Drop Counted", "drop", 130, "Orchards change from ditches to drip pipes. Farmers with old water rights lose them.").all(&["harvest_guarantee"])
            .gives(&[R::Method("garden_farm", "Modern farming"), R::Gain(E::FoodCapacity, 4), R::Group(G::Farmers, -5)]).lean(6),
        mission("esp_orchard", ECO, "Orchard of a Continent", "leaf", "Fruit and vegetables make up at least four percent of all exports.").all(&["esp_drip"])
            .needs(&[C::Sells("produce", 4)]).within(1600).gives(&[R::Group(G::Farmers, 7), R::Gain(E::Income, 5)]),
        focus("esp_jars", ECO, "Oil in Small Bottles", "storefront", 120, "Cheap fruit came from elsewhere. Mills bottle their own oil under the name of the village.").lost(&["esp_orchard"])
            .gives(&[R::Site("food_works", P::Usual, 20), R::Group(G::Farmers, 4), R::Group(G::Business, -4)]).lean(10),
        mission("esp_assembly", ECO, "Third Shift at the Car Works", "car", "Cars make up fifteen percent of all exports, or 200 thousand people work in the car works.").all(&["export_offensive"])
            .needs(&[C::Any(&[C::Sells("cars", 15), C::Runs("car_works", 200)])]).within(2200).gives(&[R::Gain(E::Income, 8), R::Group(G::Labour, 6)]),
        focus("esp_next_model", ECO, "The Next Model", "engine", 160, "The plant lost a model to another country. The state pays part of the new line.").lost(&["esp_assembly"])
            .gives(&[R::Method("car_works", "Robots"), R::Gain(E::Cash, -25), R::Group(G::Labour, -4)]).lean(10),
        mission("esp_own_brand", ECO, "Known by Our Own Name", "star", "Machine tools make up at least eight percent of all exports.").any(&["esp_orchard", "esp_jars", "esp_assembly", "esp_next_model"])
            .needs(&[C::Sells("machine_tools", 8)]).gives(&[R::Gain(E::Production, 2), R::Gain(E::Prestige, 5)]),
    ] },
    FocusFrame { country: "SWE", without: &[("harvest_guarantee", "social_contract")], moved: &[
        at("energy_security", ECO, &[], &[]), at("listening_posts", ARM, &["joint_command"], &[]), at("export_offensive", ECO, &["energy_security"], &[]),
    ], chain: &[
        focus("swe_long_forest", ECO, "Two Trees for Each One", "tree", 120, "Owners must replant what they cut and leave the oldest woods alone.").all(&["energy_security"])
            .gives(&[R::Method("logging", "Harvesters"), R::World(2), R::Group(G::Farmers, -4)]).lean(6),
        mission("swe_paper", ECO, "Paper From the North", "package", "Paper makes up a tenth of all exports, or 88 thousand people work in paper mills.").all(&["swe_long_forest"])
            .needs(&[C::Any(&[C::Sells("paper", 10), C::Runs("paper_mill", 88)])]).within(1800).gives(&[R::Gain(E::Income, 7), R::Group(G::Labour, 4)]),
        focus("swe_board", ECO, "Boxes Instead of Newspapers", "wrench", 140, "Fewer people buy newspapers. The mills change to cardboard and need fewer hands.").lost(&["swe_paper"])
            .gives(&[R::Method("paper_mill", "Large mills"), R::Gain(E::Income, 4), R::Group(G::Labour, -5)]).lean(10),
        mission("swe_phone_calls", ECO, "A Voice in Every Pocket", "circuitry", "Electronics make up twelve percent of all exports, or 104 thousand people work in electronics works.").any(&["swe_paper", "swe_board"]).all(&["export_offensive"])
            .needs(&[C::Any(&[C::Sells("electronics", 12), C::Runs("electronics_works", 104)])]).gives(&[R::Gain(E::Income, 8), R::Gain(E::Research, 3)]),
        mission("swe_medicine", ECO, "Medicine for the World", "pill", "Medicines make up six percent of all exports, or 33 thousand people work in medicine works.").all(&["swe_exports"])
            .needs(&[C::Any(&[C::Sells("medicines", 6), C::Runs("medicine_works", 33)])]).gives(&[R::Gain(E::Research, 5), R::Gain(E::Prestige, 4)]),
    ] },
    FocusFrame { country: "VNM", without: &[("listening_posts", "force_review"), ("civil_service", "open_government")], moved: &[
        at("harvest_guarantee", ECO, &[], &[]), at("export_offensive", ECO, &["harvest_guarantee"], &[]), at("growth_compact", ECO, &["harvest_guarantee"], &[]), at("vnm_faith", SOC, &["social_contract"], &[]),
    ], chain: &[
        focus("vnm_robusta", ECO, "Coffee in the Highlands", "leaf", 130, "Families from the lowlands plant coffee in the hills. The people who live there are not asked.").all(&["export_offensive"])
            .gives(&[R::Site("coffee_estate", P::Usual, 30), R::Gain(E::Income, 4), R::Unrest(5)]).lean(6),
        mission("vnm_cups", ECO, "A Cup in Every Kitchen", "star", "Coffee makes up at least six percent of all exports.").all(&["vnm_robusta"])
            .needs(&[C::Sells("coffee", 6)]).within(1500).gives(&[R::Group(G::Farmers, 6), R::Gain(E::Income, 6)]),
        focus("vnm_shrimp", ECO, "Shrimp Instead", "boat", 120, "Too many planted the same tree. Farmers near the sea dig ponds with state credit.").lost(&["vnm_cups"])
            .gives(&[R::Site("fishery", P::Coast, 25), R::Group(G::Farmers, 4), R::Gain(E::Cash, -12)]).lean(10),
        mission("vnm_own_cloth", ECO, "Shirts From Our Own Mills", "factory", "Clothes make up 28 percent of all exports, or 1.4 million people work in clothing works.").all(&["vnm_zones"])
            .needs(&[C::Any(&[C::Sells("clothes", 28), C::Runs("textile_mill", 1400)])]).gives(&[R::Gain(E::Income, 7), R::Group(G::Labour, 5)]),
        mission("vnm_fuel", ECO, "Our Own Oil in Our Own Engines", "gas_pump", "Refineries at home make three tenths of the fuel the country burns.").all(&["vnm_refinery"]).any(&["vnm_cups", "vnm_shrimp"])
            .needs(&[C::Makes("fuel", 30)]).gives(&[R::Gain(E::EnergyCapacity, 6), R::Gain(E::Prestige, 5)]),
        focus("vnm_refinery", ECO, "A Refinery in the Centre", "hard_hat", 170, "It would be cheaper elsewhere, but the centre needs the work.").all(&["energy_security"])
            .gives(&[R::Site("refinery", P::Poorest, 40), R::Unrest(-3), R::Gain(E::Income, -4)]).lean(4),
        mission("vnm_hills", ECO, "The Hills Catch Up", "mountains", "A target for the poorer provinces is met in a state plan.").all(&["vnm_refinery"]).open(&[C::PlansEconomy])
            .needs(&[C::Met(StateAim::Interior, 1)]).gives(&[R::Legitimacy(5), R::Unrest(-4)]),
    ] },
    FocusFrame { country: "SRB", without: &[("energy_security", "growth_compact"), ("listening_posts", "force_review")], moved: &[
        at("summit_circuit", WOR, &[], &[]), at("force_review", ARM, &["open_government"], &[]), at("harvest_guarantee", ECO, &["export_offensive"], &[]), at("srb_minorities", SOC, &["social_contract"], &[]),
    ], chain: &[
        focus("srb_copper", ECO, "The Mine at Bor", "hammer", 130, "The state clears the debts of the copper basin before anyone else will touch it.").all(&["growth_compact"])
            .gives(&[R::Method("copper_mine", "Mechanised mining"), R::Group(G::Labour, 6), R::Gain(E::Cash, -20)]).lean(6),
        mission("srb_metals", ECO, "Metal Pays for Winter", "coins", "Copper makes up at least seven percent of all exports.").all(&["srb_copper"])
            .needs(&[C::Sells("copper", 7)]).within(1500).gives(&[R::Gain(E::Income, 7), R::Gain(E::EnergyCapacity, 4)]),
        focus("srb_raspberries", ECO, "Raspberries for the Freezers", "leaf", 110, "The basin did not recover. Hill farms earn more from berries, but only for a few weeks.").lost(&["srb_metals"])
            .gives(&[R::Site("garden_farm", P::Usual, 20), R::Group(G::Farmers, 6), R::Group(G::Labour, -5)]).lean(10),
        mission("srb_warm", SOC, "Warm in February", "house", "Mines at home cover all the coal the country burns and unrest stays below forty-five.").all(&["social_contract"]).any(&["srb_metals", "srb_raspberries"])
            .needs(&[C::Makes("coal", 100), C::UnrestBelow(45)]).gives(&[R::Gain(E::PublicMood, 2), R::Legitimacy(4)]),
    ] },
    FocusFrame { country: "CAN", without: &[("listening_posts", "force_review"), ("civil_service", "open_government")], moved: &[
        at("energy_security", ECO, &[], &[]), at("harvest_guarantee", ECO, &["export_offensive"], &[]), at("can_cod", SOC, &["social_contract"], &[]),
    ], chain: &[
        mission("can_mills", ECO, "Paper for Three Oceans", "package", "Paper makes up at least seven percent of all exports.").all(&["export_offensive"])
            .needs(&[C::Sells("paper", 7)]).within(1500).gives(&[R::Gain(E::Income, 6), R::Group(G::Labour, 5)]),
        focus("can_mill_towns", SOC, "Mill Towns Look Ahead", "house", 140, "The mill lost its orders. Its town gets a college and a workshop, and some families still leave.").lost(&["can_mills"])
            .gives(&[R::Site("furniture_works", P::Usual, 20), R::Site("school", P::Usual, 10), R::Gain(E::Cash, -20)]).lean(10),
        focus("can_dams", ECO, "Rivers of the North", "lightning", 170, "New dams light the cities. Hunters lose their valleys.").all(&["energy_security"])
            .gives(&[R::Site("hydro_power", P::Usual, 30), R::Gain(E::EnergyCapacity, 4), R::Unrest(4)]).lean(4),
        mission("can_smelters", ECO, "Cheap Power, Light Metal", "factory", "Aluminium makes up two percent of all exports, or 21 thousand people work in its smelters.").all(&["can_dams"])
            .needs(&[C::Any(&[C::Sells("aluminium", 2), C::Runs("aluminium_works", 21)])]).within(2200).gives(&[R::Gain(E::Income, 7), R::Gain(E::Production, 1)]),
        focus("can_wires_south", ECO, "Power for the Neighbour", "lightning", 120, "The smelters did not come. The spare power goes south over new lines, on the buyer's terms.").lost(&["can_smelters"])
            .gives(&[R::Gain(E::Income, 6), R::Toward("USA", 4), R::Gain(E::Prestige, -2)]).lean(10),
        mission("can_not_only_south", ECO, "Not Only Next Door", "globe", "Six trade agreements, and cars make up at least fifteen percent of exports.").any(&["can_mills", "can_mill_towns"])
            .needs(&[C::TradePartners(6), C::Sells("cars", 15)]).gives(&[R::Gain(E::Income, 6), R::Gain(E::Prestige, 5)]),
    ] },
    FocusFrame { country: "EGY", without: &[("joint_command", "force_review"), ("listening_posts", "open_government"), ("summit_circuit", "foreign_service"), ("energy_security", "growth_compact")], moved: &[
        at("harvest_guarantee", SOC, &["growth_compact"], &[]), at("export_offensive", ECO, &["foreign_service"], &[]),
    ], chain: &[
        focus("egy_long_staple", ECO, "Long Cotton, Short Supply", "leaf", 130, "Farmers may plant the finest cotton again. Fields for bread get smaller.").all(&["growth_compact"])
            .gives(&[R::Site("fibre_estate", P::Usual, 25), R::Group(G::Farmers, 6), R::Gain(E::FoodCapacity, -4)]).lean(4),
        mission("egy_shirts", ECO, "Shirts Worth Their Name", "storefront", "Clothes make up at least a tenth of all exports.").all(&["egy_long_staple"])
            .needs(&[C::Sells("clothes", 10)]).within(1700).gives(&[R::Gain(E::Income, 8), R::Group(G::Labour, 5)]),
        focus("egy_pipes_and_tiles", ECO, "Cement, Glass and Tiles", "hammer", 140, "Buyers wanted cheaper cotton. Kilns sell to builders in the region and darken the air.").lost(&["egy_shirts"])
            .gives(&[R::Site("cement_works", P::Usual, 25), R::Gain(E::Income, 5), R::Gain(E::PublicMood, -1)]).lean(10),
        mission("egy_two_banks", ECO, "Work on Both Banks", "star", "Fuel makes up at least seven percent of all exports, and unrest stays below thirty-five.").any(&["egy_shirts", "egy_pipes_and_tiles"]).all(&["egy_gas"])
            .needs(&[C::Sells("fuel", 7), C::UnrestBelow(35)]).gives(&[R::Gain(E::Income, 8), R::Gain(E::Prestige, 4)]),
    ] },
    FocusFrame { country: "FIN", without: &[("listening_posts", "force_review"), ("joint_command", "force_review"), ("harvest_guarantee", "social_contract")], moved: &[
        at("export_offensive", ECO, &[], &[]), at("growth_compact", ECO, &["export_offensive"], &[]), at("civil_service", STA, &["social_contract"], &[]),
    ], chain: &[
        focus("fin_wood_school", ECO, "The Whole Tree", "tree", 130, "Bark, chips and liquor from the mills become heat and power. Small sawmills cannot follow.").all(&["export_offensive"])
            .gives(&[R::Site("paper_mill", P::Usual, 25), R::Gain(E::EnergyCapacity, 4), R::Group(G::Business, -4)]).lean(6),
        mission("fin_green_gold", ECO, "Green Gold", "leaf", "Paper makes up more than a fifth of all exports, or 97 thousand people work in paper mills.").all(&["fin_wood_school"])
            .needs(&[C::Any(&[C::Sells("paper", 21), C::Runs("paper_mill", 97)])]).within(1800).gives(&[R::Gain(E::Income, 8), R::Group(G::Farmers, 4)]),
        focus("fin_mill_closed", ECO, "When the Mill Falls Silent", "wrench", 140, "The last paper machine stops. Its hall gets lifts and engines, and older workers get a pension.").lost(&["fin_green_gold"])
            .gives(&[R::Site("machine_works", P::Usual, 30), R::Gain(E::Cash, -20), R::Group(G::Labour, 3)]).lean(10),
        mission("fin_lifts", ECO, "Lifts, Cranes and Engines", "engine", "Machine tools make up at least fifteen percent of all exports.").any(&["fin_green_gold", "fin_mill_closed"])
            .needs(&[C::Sells("machine_tools", 15)]).within(2400).gives(&[R::Gain(E::Income, 7), R::Gain(E::Production, 1)]),
        focus("fin_second_try", ECO, "Service Engineers Abroad", "suitcase", 120, "Others build cheaper machines. Someone has to keep them running, far from home.").lost(&["fin_lifts"])
            .gives(&[R::Gain(E::Income, 5), R::World(2), R::Group(G::Labour, -4)]).lean(10),
    ] },
    FocusFrame { country: "ITA", without: &[("listening_posts", "force_review"), ("harvest_guarantee", "social_contract"), ("joint_command", "force_review")], moved: &[
        at("summit_circuit", WOR, &[], &[]), at("energy_security", ECO, &["export_offensive"], &[]),
    ], chain: &[
        focus("ita_label", ECO, "Made Where It Says", "seal", 120, "Only goods really made here may carry the name. Firms that sew abroad are furious.").all(&["export_offensive"])
            .gives(&[R::Site("fashion_house", P::Usual, 25), R::Gain(E::Prestige, 3), R::Group(G::Business, -6)]).lean(6),
        mission("ita_catwalk", ECO, "The Season Begins Here", "star", "Clothes make up a tenth of all exports, or 600 thousand people work in clothing works.").all(&["ita_label"])
            .needs(&[C::Any(&[C::Sells("clothes", 10), C::Runs("textile_mill", 600)])]).within(1600).gives(&[R::Gain(E::Income, 7), R::Gain(E::Prestige, 3)]),
        focus("ita_looms", ECO, "Sell the Looms", "wrench", 140, "The seams moved abroad. The country sells the machines that sew them.").lost(&["ita_catwalk"])
            .gives(&[R::Method("machine_works", "Computer-controlled tools"), R::Gain(E::Income, 5), R::Group(G::Labour, -5)]).lean(10),
        mission("ita_thousand_shops", ECO, "A Thousand Workshops", "hammer", "Machine tools make up at least a fifth of all exports.").all(&["ita_districts"]).any(&["ita_catwalk", "ita_looms"])
            .needs(&[C::Sells("machine_tools", 20)]).gives(&[R::Gain(E::Income, 8), R::Gain(E::Production, 2)]),
        mission("ita_south_works", SOC, "Work South of Rome", "users", "Household goods: five percent of exports, or 205 thousand people at work. Unrest below thirty.").all(&["ita_3", "ita_label"])
            .needs(&[C::Any(&[C::Sells("household", 5), C::Runs("household_works", 205)]), C::UnrestBelow(30)]).gives(&[R::Gain(E::PublicMood, 1), R::Unrest(-5)]),
    ] },
    FocusFrame { country: "PAK", without: &[("harvest_guarantee", "social_contract"), ("listening_posts", "force_review")], moved: &[
        at("energy_security", ECO, &[], &[]), at("civil_service", STA, &["force_review"], &[]), at("joint_command", ARM, &["foreign_service"], &[]),
    ], chain: &[
        focus("pak_gins", ECO, "Clean Cotton", "leaf", 120, "New gins and rules for pickers give cotton without dirt. Middlemen lose their cut.").all(&["growth_compact"])
            .gives(&[R::Method("fibre_estate", "Tractors and fertiliser"), R::Group(G::Farmers, 5), R::Group(G::Business, -5)]).lean(6),
        mission("pak_towels", ECO, "From Yarn to Bed Linen", "storefront", "Household goods make up at least a fifth of all exports.").all(&["pak_gins"])
            .needs(&[C::Sells("household", 20)]).within(1500).gives(&[R::Gain(E::Income, 7), R::Group(G::Labour, 5)]),
        focus("pak_footballs", ECO, "Footballs and Scalpels", "package", 130, "The linen orders went east. Small towns with one skill each get a trade fair and stricter rules on child labour.").lost(&["pak_towels"])
            .gives(&[R::Site("machine_works", P::Usual, 20), R::World(3), R::Group(G::Business, -4)]).lean(10),
        mission("pak_designer", ECO, "A Name of Our Own", "star", "Fine clothes make up four percent of all exports, or prestige of forty.").any(&["pak_towels", "pak_footballs"]).all(&["export_offensive"])
            .needs(&[C::Any(&[C::Sells("fine_clothes", 4), C::Prestige(40)])]).gives(&[R::Gain(E::Income, 8), R::Gain(E::Prestige, 4)]),
        mission("pak_canal_wheat", SOC, "Wheat at the End of the Canal", "grains", "Fields at home grow 115 percent of the grain the country uses.").all(&["pak_3", "social_contract"])
            .needs(&[C::Makes("grain", 115)]).gives(&[R::Group(G::Farmers, 7), R::Unrest(-4)]),
    ] },
    FocusFrame { country: "POL", without: &[("listening_posts", "force_review"), ("joint_command", "force_review"), ("civil_service", "open_government")], moved: &[
        at("export_offensive", ECO, &["foreign_service"], &[]), at("harvest_guarantee", ECO, &["growth_compact"], &[]), at("social_contract", SOC, &["open_government"], &[]),
    ], chain: &[
        focus("pol_flat_boxes", ECO, "Furniture in Flat Boxes", "package", 130, "Large orders need large plants. Hundreds of joiners become suppliers or close.").all(&["export_offensive"])
            .gives(&[R::Method("furniture_works", "Flat packs"), R::Gain(E::Income, 5), R::Group(G::Labour, -4)]).lean(6),
        mission("pol_every_bedroom", ECO, "In Every Second Bedroom", "house", "Furniture makes up at least six percent of all exports.").all(&["pol_flat_boxes"])
            .needs(&[C::Sells("furniture", 6)]).within(1600).gives(&[R::Gain(E::Income, 7), R::Group(G::Labour, 4)]),
        focus("pol_white_goods", ECO, "Washing Machines Instead", "wrench", 140, "Cheaper wood came from the east. Foreign firms take over the halls for household appliances.").lost(&["pol_every_bedroom"])
            .gives(&[R::Site("appliance_works", P::Usual, 30), R::Investors("furniture_works", 25), R::Gain(E::Prestige, -2)]).lean(10),
        mission("pol_engine_room", ECO, "Under Foreign Bonnets", "engine", "Engines make up at least nine percent of all exports.").all(&["pol_zones"])
            .needs(&[C::Sells("engines", 9)]).within(2400).gives(&[R::Gain(E::Income, 8), R::Gain(E::Production, 1)]),
        focus("pol_own_design", ECO, "Our Own Drawings", "graduation", 150, "Orders for simple parts moved on. Engineers design buses and trams of their own, and the state buys the first ones.").lost(&["pol_engine_room"])
            .gives(&[R::Site("car_works", P::Usual, 25), R::Gain(E::Research, 3), R::Gain(E::Cash, -20)]).lean(10),
        mission("pol_no_emigrants", SOC, "Reasons to Stay", "users", "Unrest below thirty, and works at home cover four fifths of the machine tools the country uses.").any(&["pol_every_bedroom", "pol_white_goods"])
            .needs(&[C::UnrestBelow(30), C::Makes("machine_tools", 80)]).gives(&[R::Gain(E::PublicMood, 2), R::Gain(E::Income, 5)]),
    ] },
    FocusFrame { country: "KOR", without: &[("listening_posts", "force_review"), ("joint_command", "force_review"), ("harvest_guarantee", "export_offensive")], moved: &[
        at("export_offensive", ECO, &[], &[]), at("energy_security", ECO, &["export_offensive"], &[]), at("social_contract", SOC, &["growth_compact"], &[]),
    ], chain: &[
        mission("kor_memory", ECO, "The World's Memory", "circuitry", "Chips make up twelve percent of all exports, or 170 thousand people work in chip works.").all(&["kor_chips"])
            .needs(&[C::Any(&[C::Sells("chips", 12), C::Runs("chip_works", 170)])]).within(1600).gives(&[R::Gain(E::Income, 8), R::Gain(E::Research, 3)]),
        focus("kor_screens_flat", ECO, "Glass Instead of Chips", "television", 150, "Prices for memory collapsed. The clean rooms make flat screens, and shareholders wait years for a profit.").lost(&["kor_memory"])
            .gives(&[R::Site("electronics_works", P::Usual, 35), R::Gain(E::Cash, -20), R::Group(G::Labour, 4)]).lean(10),
        focus("kor_own_engine", ECO, "Engines Without a Licence", "engine", 160, "Car makers stop paying for foreign designs. For some years their own are worse.").all(&["export_offensive"])
            .gives(&[R::Method("engine_works", "Electronic engines"), R::Gain(E::Research, 3), R::Gain(E::Income, -4)]).lean(6),
        mission("kor_hermit_no_more", ECO, "A Car People Ask For", "car", "Cars make up at least eight percent of all exports.").all(&["kor_own_engine"])
            .needs(&[C::Sells("cars", 8)]).gives(&[R::Gain(E::Income, 8), R::Gain(E::Prestige, 5)]),
        mission("kor_two_engines", ECO, "Two Strong Legs", "star", "Works at home make nine tenths of the machine tools the country uses.").all(&["kor_hermit_no_more"]).any(&["kor_memory", "kor_screens_flat"])
            .needs(&[C::Makes("machine_tools", 90)]).gives(&[R::Gain(E::Production, 3), R::Gain(E::Prestige, 3)]),
    ] },
    FocusFrame { country: "TUR", without: &[("listening_posts", "force_review"), ("harvest_guarantee", "social_contract")], moved: &[
        at("civil_service", SOC, &["social_contract"], &[]), at("joint_command", ARM, &["foreign_service"], &[]), at("energy_security", ECO, &["foreign_service"], &[]),
    ], chain: &[
        focus("tur_fashion_street", ECO, "Our Own Shop Windows", "storefront", 130, "Sewing firms open shops abroad under their own names. Their old customers cancel orders.").all(&["export_offensive"])
            .gives(&[R::Site("fashion_house", P::Usual, 25), R::Gain(E::Prestige, 2), R::Group(G::Business, -5)]).lean(6),
        mission("tur_seams", ECO, "Dressed by Anatolia", "star", "Clothes make up more than a fifth of all exports.").all(&["tur_fashion_street"])
            .needs(&[C::Sells("clothes", 21)]).within(1600).gives(&[R::Gain(E::Income, 8), R::Group(G::Labour, 5)]),
        focus("tur_white_goods", ECO, "Refrigerators for the Region", "wrench", 140, "Cheaper seams came from further east. The country makes refrigerators, and women lose their jobs first.").lost(&["tur_seams"])
            .gives(&[R::Site("appliance_works", P::Usual, 30), R::Gain(E::Income, 4), R::Group(G::Labour, -5)]).lean(10),
        mission("tur_harvest", SOC, "Bread and Hazelnuts", "grains", "Fields at home grow all the grain the country uses.").all(&["social_contract"])
            .needs(&[C::Makes("grain", 100)]).within(2000).gives(&[R::Group(G::Farmers, 7), R::Gain(E::FoodCapacity, 4)]),
        focus("tur_grain_office", SOC, "The Grain Office Opens Its Doors", "package", 100, "The harvest was poor. The office buys abroad and sells below cost.").lost(&["tur_harvest"])
            .gives(&[R::Reserve("grain", 45), R::Unrest(-4), R::Gain(E::Cash, -20)]).lean(12),
        mission("tur_machine_age", ECO, "Tigers Need Tools", "engine", "Works at home cover 55 percent of the machine tools the country uses.").all(&["tur_2"]).any(&["tur_seams", "tur_white_goods"])
            .needs(&[C::Makes("machine_tools", 55)]).gives(&[R::Gain(E::Production, 2), R::Gain(E::Prestige, 4)]),
    ] },
    FocusFrame { country: "UKR", without: &[("listening_posts", "force_review"), ("summit_circuit", "foreign_service")], moved: &[
        at("energy_security", ECO, &[], &[]), at("harvest_guarantee", ECO, &[], &[]), at("social_contract", SOC, &["growth_compact"], &[]),
    ], chain: &[
        focus("ukr_furnaces", ECO, "Furnaces From This Century", "fire", 160, "Old open hearths are torn down. The steel is cheaper to make and thousands must learn another trade.").all(&["energy_security"])
            .gives(&[R::Method("steelworks", "Oxygen furnaces"), R::Gain(E::Income, 5), R::Group(G::Labour, -6)]).lean(6),
        mission("ukr_steel_road", ECO, "Steel by the Shipload", "factory", "Steel makes up at least three tenths of all exports.").all(&["ukr_furnaces"])
            .needs(&[C::Sells("steel", 30)]).within(1700).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 3)]),
        focus("ukr_pipes", ECO, "Fewer Slabs, More Machines", "wrench", 150, "Others sell steel for less. Works in the east turn it into machines before it leaves.").lost(&["ukr_steel_road"])
            .gives(&[R::Site("machine_works", P::Usual, 30), R::Group(G::Labour, 4), R::Gain(E::Cash, -20)]).lean(10),
        mission("ukr_black_earth", ECO, "Black Earth", "grains", "Prepared food makes up at least four percent of all exports.").all(&["ukr_3"])
            .needs(&[C::Sells("groceries", 4)]).gives(&[R::Group(G::Farmers, 7), R::Gain(E::Income, 5)]),
        mission("ukr_warm_without", ECO, "Warm on Our Own Terms", "lightning", "No power provides more than half of the gas, and four trade agreements are in force.").all(&["ukr_1", "ukr_black_earth"]).any(&["ukr_steel_road", "ukr_pipes"])
            .needs(&[C::ReliesBelow(Good::Gas, 50), C::TradePartners(4)]).gives(&[R::Gain(E::EnergyCapacity, 7), R::Legitimacy(5)]),
    ] },
];
