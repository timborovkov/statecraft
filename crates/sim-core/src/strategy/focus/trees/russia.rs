//! Russia. Background: an acting president on New Year's Day, a default two years old, a war
//! in the north Caucasus, powerful owners of former state firms, unruly regions, and oil
//! prices that are about to matter a great deal. Neighbouring states are independent and
//! their borders are recognised; pressure on them is playable and carries its real price.
//!
//! A large tree in six arcs. Its opening question is who owns the country. Oil and gas, metals and
//! the press are each held by the state, by loyal owners or by free ones, a rule that every
//! country shares (`focus/heights.rs`), and focuses in several arcs ask who holds them.
use super::super::{FocusArc, FocusLarge};
use super::frames::at;
use super::short::*;

#[rustfmt::skip]
const OWNERS: &[NationalFocus] = &[
    focus("rus_take_back", ECO, "The State Takes It Back", "bank", 130, "What was sold for a song returns to its first owner. The former buyers hire lawyers in three capitals.").not(&["rus_tycoons", "rus_open_auction"])
        .gives(&[R::Height(Height::Metals, Holder::State), R::Spirit("rus_state_hand"), R::Group(G::Business, -9), R::World(-3)]),
    focus("rus_tycoons", ECO, "Agreement with the Oligarchs", "suitcase", 110, "Let the owners of large firms keep their assets if they pay taxes and leave politics.").not(&["rus_take_back", "rus_open_auction"])
        .gives(&[R::Height(Height::Metals, Holder::Loyal), R::Spirit("rus_round_table"), R::Gain(E::Income, 6), R::Gain(E::Approval, 3), R::Group(G::Business, -5), R::Letter("rus_owner", 300)]).lean(8),
    focus("rus_open_auction", ECO, "Auctions with Open Doors", "gavel", 130, "Shares go to whoever bids most, with cameras in the room. Some bidders speak no Russian.").not(&["rus_take_back", "rus_tycoons"])
        .gives(&[R::Height(Height::Metals, Holder::Free), R::Spirit("rus_fair_start"), R::Legitimacy(5), R::Group(G::Security, -6), R::Unrest(4)]),
    // In the hands of the state.
    focus("rus_boards", ECO, "Officers in the Boardroom", "users", 110, "Retired colonels sit on the boards of refineries and smelters. They ask about loyalty before output.").all(&["rus_take_back"])
        .gives(&[R::Group(G::Security, 8), R::Loyalty(6), R::Gain(E::Production, -2), R::Group(G::Professionals, -5)]),
    focus("rus_one_company", ECO, "One Company for the Oil", "drop", 170, "Fields from four provinces get one sign over the gate and one signature under every cheque.").all(&["rus_take_back"]).needs(&[C::Height(Height::Energy, Holder::State), C::Finished(5)])
        .gives(&[R::Law(S::StateMonopoly), R::Gain(E::Income, 11), R::Gain(E::InfluenceGain, 4), R::Gain(E::Research, -3), R::World(-3)]),
    focus("rus_state_bank", ECO, "A Bank for Every Order", "vault", 140, "Two state banks lend to whoever builds what the ministry has drawn.").all(&["rus_take_back"])
        .gives(&[R::Law(S::TreasuryBank), R::Site("steelworks", P::Usual, 20), R::Gain(E::Income, -4), R::Letter("rus_bad_loans", 700)]),
    focus("rus_profit_plan", ECO, "Profits for the Budget", "receipt", 130, "State firms hand over half of what they earn. The other half is discussed at length.").any(&["rus_boards", "rus_state_bank"]).all(&["rus_take_back"]).needs(&[C::Finished(8)])
        .gives(&[R::Gain(E::Income, 10), R::Gain(E::Production, -2), R::Group(G::Labour, -4)]),
    focus("rus_not_for_sale", ECO, "The List of What Is Not for Sale", "list", 210, "A thousand works, ports and laboratories stay with the state for ever. The list is longer each year.").all(&["rus_one_company", "rus_profit_plan"]).needs(&[C::Finished(17)])
        .gives(&[R::Gain(E::Procurement, 6), R::Gain(E::Production, 4), R::Loyalty(6), R::Gain(E::Income, -9), R::Group(G::Business, -8)]),
    focus("rus_old_managers", ECO, "The Managers Come Back", "user", 110, "The red directors know where every valve is. They also remember who sold the works.").all(&["rus_boards"])
        .gives(&[R::Gain(E::Production, 3), R::Group(G::Labour, 5), R::Group(G::Business, -6)]),
    // In the hands of friends.
    focus("rus_phone", ECO, "The Yellow Telephone", "device_mobile", 90, "It has no dial. When it rings, a smelter opens a kindergarten or a newspaper changes its mind.").all(&["rus_tycoons"])
        .gives(&[R::Gain(E::Approval, 4), R::Gain(E::Influence, 15), R::Group(G::Civic, -7), R::Gain(E::Income, -2)]),
    focus("rus_palace", ECO, "A Palace for the Governor", "buildings", 120, "The owners of the nickel town pay for a stadium, a clinic and a house with a fountain.").all(&["rus_tycoons"])
        .gives(&[R::Site("hospital", P::Usual, 15), R::Gain(E::Approval, 3), R::Group(G::CivilService, 5), R::Legitimacy(-5)]),
    focus("rus_national_champions", ECO, "Friends Buy Abroad", "globe", 160, "Loyal owners buy steelworks in three countries, with a loan that nobody mentions.").all(&["rus_phone"]).needs(&[C::Height(Height::Metals, Holder::Loyal), C::Finished(7)])
        .gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 4), R::Gain(E::Cash, -30), R::Region("europe", -2)]),
    focus("rus_oil_friends", ECO, "Oil Fields for Friends", "handshake", 130, "The state sells its wells at half their worth to people it has known for years.").any(&["rus_phone", "rus_palace"]).needs(&[C::Finished(8)])
        .gives(&[R::Height(Height::Energy, Holder::Loyal), R::Loyalty(8), R::Legitimacy(-7), R::Group(G::Labour, -5)]),
    focus("rus_heirs", ECO, "Sons in the Right Places", "crown_simple", 200, "The second generation runs the banks, and their fathers run the ministries that watch them.").all(&["rus_oil_friends"]).any(&["rus_national_champions", "rus_palace"]).needs(&[C::Finished(17)])
        .gives(&[R::Loyalty(12), R::Succession(8), R::Gain(E::Income, -10), R::Group(G::Professionals, -6)]),
    // In the hands of whoever bids most.
    focus("rus_clean_register", ECO, "A Register of Owners", "list", 120, "Everybody can look up who owns what. A few names surprise even the owners.").all(&["rus_open_auction"])
        .gives(&[R::Law(S::OpenRecords), R::Legitimacy(4), R::Group(G::Business, 4), R::Group(G::CivilService, -6)]),
    focus("rus_small_shop", ECO, "Three Papers to Open a Shop", "storefront", 130, "There used to be forty, each with its own small gift.").all(&["rus_open_auction"])
        .gives(&[R::Site("shops", P::Poorest, 25), R::Gain(E::Income, 5), R::Group(G::CivilService, -7)]),
    focus("rus_oil_auction", ECO, "Oil under the Hammer", "gavel", 160, "The state sells its wells in lots and keeps the tax. The generals ask who will fuel the tanks.").all(&["rus_clean_register"]).needs(&[C::Finished(7)])
        .gives(&[R::Height(Height::Energy, Holder::Free), R::Law(S::SocialMarket), R::Gain(E::InfluenceGain, -4), R::Group(G::Security, -7)]),
    focus("rus_trade_table", ECO, "A Seat at the Trade Table", "scales", 190, "Duties come down in a hundred small steps. Aircraft and tractors have to do without their fence.").any(&["rus_oil_auction", "rus_small_shop"]).all(&["rus_open_auction"]).needs(&[C::Finished(11)])
        .gives(&[R::Law(S::OpenTrade), R::World(6), R::Gain(E::Income, 9), R::Group(G::Labour, -8)]),
    focus("rus_middle_class", ECO, "People with Something to Lose", "house", 210, "Dentists, builders and shopkeepers own flats and read contracts. They also read newspapers.").all(&["rus_trade_table", "rus_small_shop"]).needs(&[C::Finished(17)])
        .gives(&[R::Gain(E::Income, 12), R::Gain(E::PublicMood, 1), R::Group(G::Professionals, 7), R::Loyalty(-8), R::Group(G::Security, -5)]),
    // Whoever owns what.
    focus("rus_flat", ECO, "Flat Income Tax", "percent", 90, "Introduce a single thirteen per cent rate to improve tax collection.").all(&["growth_compact"])
        .gives(&[R::Law(S::FlatTax), R::Gain(E::Income, 8), R::Group(G::Business, 5), R::Group(G::Labour, -4)]),
    focus("rus_old_savings", ECO, "The Lost Savings", "hand_coins", 120, "Those who lost their savings twice in ten years get a part of them back, the oldest first.").all(&["growth_compact"])
        .gives(&[R::Gain(E::Approval, 5), R::Legitimacy(4), R::Gain(E::Cash, -35)]),
    focus("rus_bank_run", ECO, "Queues at the Counter", "warning", 60, "Nobody waits for the third time. The state guarantees what it cannot count.").any(&["rus_flat", "rus_old_savings"]).needs(&[C::PriceCrash])
        .gives(&[R::Unrest(-6), R::Gain(E::Approval, 3), R::Gain(E::Cash, -45)]),
];

#[rustfmt::skip]
const OIL_AND_GAS: &[NationalFocus] = &[
    focus("rus_2", ECO, "Energy Superpower", "lightning", 160, "Expand state-led oil and gas production and use exports as a source of influence.").all(&["energy_security"]).not(&["rus_open_fields"]) 
        .gives(&[R::Factory(Good::Oil), R::Factory(Good::Gas), R::Spirit("rus_tap"), R::Law(S::ExtractFirst), R::Group(G::Business, -4)]).lean(10),
    focus("rus_open_fields", ECO, "Foreign Oil Investment", "handshake", 150, "Admit foreign companies, loans and drilling technology to the oil fields.").all(&["energy_security"]).not(&["rus_2"]) 
        .gives(&[R::Tech("horizontal_drilling"), R::Gain(E::Income, 12), R::Toward("USA", 8), R::Toward("GBR", 6), R::Law(S::OpenTrade)]),
    focus("rus_fund", ECO, "Stabilisation Fund", "vault", 140, "Save part of the oil income as protection against falling prices.").any(&["rus_2", "rus_open_fields"]) 
        .gives(&[R::Spirit("rus_reserve"), R::Gain(E::Income, 5), R::Gain(E::Approval, -3)]).lean(8),
    focus("rus_last_barrel", ECO, "Maximum Oil Output", "gas_pump", 170, "Increase production while demand remains high, delaying other industries.").any(&["rus_fund", "rus_2"]).not(&["rus_after_oil"]).needs(&[C::Finished(20)])
        .gives(&[R::Factory(Good::Oil), R::Gain(E::Cash, 60), R::Group(G::Business, 6), R::World(-2), R::Gain(E::PublicMood, -1)]),
    focus("rus_old_wells", ECO, "Second Life for Siberian Wells", "drop", 140, "Water and gas are pressed into fields that gave their best years to another country.").any(&["rus_2", "rus_open_fields"])
        .gives(&[R::Method("oil_field", "Water and gas injection"), R::Gain(E::Income, 6), R::Gain(E::Cash, -25)]),
    focus("rus_flares", ECO, "The Fires over the Tundra", "fire", 150, "Pilots steer by the burning gas. Now it goes into a pipe, and the pilots need a map.").all(&["rus_old_wells"])
        .gives(&[R::Method("oil_field", "Gas is collected"), R::Gain(E::EnergyCapacity, 6), R::World(2), R::Group(G::Business, -6)]),
    focus("rus_gas_at_price", ECO, "Gas at Its Price", "percent", 110, "Homes and works pay what gas costs. The first bill is pinned to many walls.").any(&["rus_2", "rus_open_fields"]).not(&["rus_gas_for_all"])
        .gives(&[R::Gain(E::Income, 10), R::Gain(E::EnergyCapacity, 5), R::Gain(E::Approval, -6), R::Unrest(4)]),
    focus("rus_gas_for_all", ECO, "Cheap Gas for Every Village", "house", 140, "Pipes reach the last street. Windows stay open in January because the heating cannot be turned down.").any(&["rus_2", "rus_open_fields"]).not(&["rus_gas_at_price"])
        .gives(&[R::Site("gas_field", P::Usual, 20), R::Gain(E::Approval, 6), R::Group(G::Farmers, 6), R::Gain(E::Income, -9), R::Gain(E::EnergyCapacity, -3)]),
    focus("rus_sea_pipe", ECO, "A Pipe under the Baltic", "waves", 180, "Gas reaches the buyer without crossing anybody's fields. Those with the fields notice.").any(&["rus_2", "rus_partner"]).not(&["rus_land_pipe"]).needs(&[C::Finished(7)])
        .gives(&[R::Site("gas_field", P::Usual, 20), R::Toward("DEU", 10), R::Foothold("UKR", -6), R::Region("europe", -2), R::Gain(E::Cash, -15), R::Group(G::Business, 8)]),
    focus("rus_land_pipe", ECO, "Share the Old Pipes", "path", 130, "The countries on the way own half of the pipe and have half of the key.").any(&["rus_open_fields", "rus_partner"]).not(&["rus_sea_pipe"]).needs(&[C::Finished(7)])
        .gives(&[R::Foothold("UKR", 8), R::Foothold("BLR", 6), R::Region("europe", 3), R::Gain(E::Income, -6), R::Group(G::Security, -4), R::Group(G::Business, -4)]),
    focus("rus_east_pipe", ECO, "A Pipe to the Pacific", "truck", 200, "Four thousand kilometres through bog and permafrost, to a harbour with two rival customers.").any(&["rus_old_wells", "rus_far_east"]).needs(&[C::Finished(11)])
        .gives(&[R::Site("oil_field", P::Usual, 35), R::Toward("CHN", 6), R::Toward("JPN", 6), R::Gain(E::Cash, -50)]),
    focus("rus_refineries", ECO, "Petrol Instead of Crude", "gas_pump", 170, "Refineries from the thirties get something newer than paint.").all(&["rus_old_wells"]).needs(&[C::Finished(9)])
        .gives(&[R::Method("refinery", "Cracking"), R::Duty("oil", 0, 10), R::Gain(E::Cash, -25), R::Group(G::Business, -4)]),
    focus("rus_tap_closed", ECO, "The Tap as an Argument", "lock", 100, "Pressure falls at the border on the coldest day of the year. Everybody calls it maintenance.").all(&["rus_2"]).needs(&[C::Height(Height::Energy, Holder::State), C::TensionAbove(35)])
        .gives(&[R::Gain(E::Influence, 30), R::Region("eurasia", 4), R::Infamy(5), R::World(-5)]),
    focus("rus_tax_wells", ECO, "A Tax on Every Barrel", "receipt", 120, "Owners pay when the oil leaves the ground and not when they admit that it did.").any(&["rus_flat", "rus_fund"])
        .gives(&[R::Gain(E::Income, 9), R::Group(G::Business, -8)]),
    focus("rus_foreign_rigs", ECO, "Rigs off Sakhalin", "sailboat", 170, "Foreign platforms stand in the ice. They know how, and they also know what it is worth.").all(&["rus_open_fields"]).needs(&[C::Finished(8)])
        .gives(&[R::Investors("oil_field", 20), R::Method("gas_field", "Compressors and pipelines"), R::Toward("JPN", 7), R::Loyalty(-4), R::Group(G::Security, -4)]),
    focus("rus_own_rigs", ECO, "Our Rigs, Our Ice", "sailboat", 200, "The first platform leaves the yard four years late and under its own flag.").all(&["rus_2"]).needs(&[C::Any(&[C::Refused(Good::Machinery), C::Finished(12)])])
        .gives(&[R::Site("shipyard", P::Coast, 30), R::Tech("horizontal_drilling"), R::Gain(E::Prestige, 4), R::Gain(E::Cash, -45)]),
    focus("rus_atom_cities", ECO, "The Atom Cities", "atom", 190, "Ten towns that were on no map build reactors for home and abroad.").all(&["energy_security"]).needs(&[C::Finished(9)])
        .gives(&[R::Site("nuclear_power", P::Usual, 30), R::Gain(E::EnergyCapacity, 6), R::Region("middle_east", 2), R::Gain(E::Cash, -40)]),
    // A chain about what is sold.
    mission("rus_m_barrels", ECO, "The Wells Recover", "drop", "Oil fields employ 650 thousand people.").any(&["rus_2", "rus_open_fields"])
        .needs(&[C::Runs("oil_field", 650)]).within(2200).gives(&[R::Gain(E::Income, 7), R::Gain(E::Prestige, 3)]),
    focus("rus_thin_years", ECO, "A Budget for Thin Years", "scales", 120, "The wells did not recover in time. Every ministry learns to spell the word without.").lost(&["rus_m_barrels"])
        .gives(&[R::Gain(E::Income, 8), R::Gain(E::Approval, -4), R::Group(G::CivilService, -5)]),
    mission("rus_m_petrol", ECO, "Sold as Petrol", "gas_pump", "Fuel makes up a seventh of all sales abroad.").any(&["rus_m_barrels", "rus_thin_years"]).all(&["rus_refineries"])
        .needs(&[C::Sells("fuel", 14)]).within(4000).gives(&[R::Gain(E::Income, 8), R::Site("chemical_works", P::Usual, 20)]),
    mission("rus_m_reserve", ECO, "Money for a Rainy Decade", "vault", "Public debt falls below a fifth of output.").all(&["rus_fund"])
        .needs(&[C::DebtBelow(20)]).gives(&[R::Gain(E::Prestige, 6), R::Legitimacy(5)]),
];

#[rustfmt::skip]
const INDUSTRY: &[NationalFocus] = &[
    focus("rus_keep_lit", ECO, "Keep the Furnaces Lit", "fire", 110, "No works closes, whatever it makes and whoever wants it. Wages are late but they come.").not(&["rus_let_close"])
        .gives(&[R::Spirit("rus_full_gates"), R::Group(G::Labour, 8), R::Unrest(-4), R::Gain(E::Income, -6)]),
    focus("rus_let_close", ECO, "Let the Worst Ones Close", "x_circle", 120, "Three hundred works are beyond saving. The towns around them were built for nothing else.").not(&["rus_keep_lit"])
        .gives(&[R::Spirit("rus_lean_works"), R::Gain(E::Income, 7), R::Group(G::Business, 6), R::Group(G::Labour, -9), R::Unrest(5)]),
    // Kept.
    focus("rus_one_town", ECO, "Towns with One Gate", "buildings", 130, "The works owns the school, the tram and the hospital. Now the state pays for them.").all(&["rus_keep_lit"])
        .gives(&[R::Site("housing_estate", P::Usual, 20), R::Group(G::Labour, 6), R::Gain(E::Cash, -30)]),
    focus("rus_tractors", ECO, "Tractors Again", "engine", 150, "The great tractor works on the Volga starts its third line. Nobody has asked for it yet.").all(&["rus_keep_lit"]).needs(&[C::Finished(5)])
        .gives(&[R::Site("engine_works", P::Usual, 30), R::Skill(Good::Machinery, 3), R::Gain(E::Cash, -30)]),
    focus("rus_import_swap", ECO, "Import Substitution", "package", 160, "Protect the home market and build domestic food, consumer and machine production.").any(&["rus_keep_lit", "rus_court"]).not(&["rus_silicon_forest"]).needs(&[C::Any(&[C::Sanctioned, C::TensionAbove(35), C::Finished(12)])])
        .gives(&[R::Law(S::ProtectedMarkets), R::Factory(Good::Consumer), R::Factory(Good::Machinery), R::Toward("DEU", -5), R::Gain(E::Income, -5), R::Group(G::Professionals, -6)]),
    focus("rus_one_wing", ECO, "All Aircraft under One Roof", "airplane", 180, "Five design bureaus that never agreed on anything get one letterhead.").all(&["rus_tractors"]).needs(&[C::Finished(10)])
        .gives(&[R::Method("aircraft_works", "Series production"), R::Gain(E::Procurement, 4), R::Gain(E::Cash, -40), R::Group(G::Professionals, -4)]),
    focus("rus_heavy_country", ECO, "A Country of Heavy Things", "gear_six", 210, "Presses, turbines, rails. Everything that weighs more than a horse is made here.").all(&["rus_one_town", "rus_one_wing"]).needs(&[C::Finished(17)])
        .gives(&[R::Gain(E::Production, 7), R::Site("steelworks", P::Usual, 30), R::Group(G::Labour, 6), R::Gain(E::PublicMood, -1), R::Gain(E::Cash, -35)]),
    // Closed.
    focus("rus_second_trade", ECO, "A Second Trade at Forty", "graduation", 130, "Lathe operators learn to fix lifts, lay tiles and use a till.").all(&["rus_let_close"])
        .gives(&[R::Site("shops", P::Usual, 20), R::Unrest(-5), R::Gain(E::Cash, -25)]),
    focus("rus_foreign_cars", ECO, "Foreign Cars, Local Hands", "car", 150, "Three foreign makers screw together their cars near the Baltic. The Volga works calls it treason.").all(&["rus_let_close"])
        .gives(&[R::Investors("car_works", 40), R::Site("car_works", P::Coast, 35), R::Toward("DEU", 5), R::Group(G::Labour, -5)]),
    focus("rus_new_steel", ECO, "Steel without Smoke", "cube", 170, "Two electric works replace nine from the first five-year plan.").all(&["rus_let_close"]).needs(&[C::Finished(8)])
        .gives(&[R::Method("steelworks", "Electric arc furnaces"), R::Skill(Good::Metals, 4), R::Gain(E::Cash, -35), R::Group(G::Labour, -5)]),
    focus("rus_light_country", ECO, "A Country of Useful Things", "package", 210, "Kitchens, boots and lamps that people would have bought abroad.").all(&["rus_second_trade", "rus_foreign_cars"]).needs(&[C::Finished(17)])
        .gives(&[R::Site("household_works", P::Usual, 30), R::Site("furniture_works", P::Usual, 25), R::Gain(E::PublicMood, 1), R::Gain(E::Procurement, -5), R::Gain(E::Cash, -30)]),
    // Knowledge.
    focus("rus_silicon_forest", ECO, "Technology City", "cpu", 170, "Build a research centre near Moscow to keep scientists in the country.").any(&["rus_let_close", "rus_rule_law", "rus_fund"]).not(&["rus_import_swap"]).needs(&[C::Finished(8)])
        .gives(&[R::Gain(E::Research, 5), R::Tech("many_core_processors"), R::Factory(Good::Electronics), R::Gain(E::Cash, -25), R::Group(G::Professionals, 8)]),
    focus("rus_come_home", ECO, "The Programmers Who Left", "terminal", 130, "Some of them come back for a flat and a laboratory. Most send a postcard.").any(&["rus_silicon_forest", "rus_open_network"])
        .gives(&[R::Site("software_house", P::Capital, 25), R::Gain(E::Research, 3), R::Gain(E::Cash, -25)]),
    focus("rus_academy", ECO, "The Academy Gets a Landlord", "book", 120, "An agency takes over the buildings of the scientists, and then their questions.").any(&["rus_take_back", "rus_import_swap"]).not(&["rus_free_academy"])
        .gives(&[R::Gain(E::Income, 5), R::Loyalty(5), R::Gain(E::Research, -4), R::Group(G::Professionals, -7)]),
    focus("rus_free_academy", ECO, "Money and No Questions", "microscope", 130, "The institutes get a budget for five years. Half of it goes to things nobody can explain.").all(&["rus_open_auction"]).not(&["rus_academy"])
        .gives(&[R::Research(180), R::Gain(E::Research, 4), R::Group(G::Professionals, 7), R::Gain(E::Cash, -35)]),
    // The land.
    focus("rus_grain", ECO, "Grain Export Expansion", "grains", 190, "Invest in farms and ports to sell more grain to North Africa.").all(&["harvest_guarantee"]).needs(&[C::Finished(10)])
        .gives(&[R::Factory(Good::Grain), R::Region("north_africa", 4), R::Spirit("rus_breadbasket"), R::Gain(E::Cash, -20)]),
    focus("rus_great_farms", ECO, "Estates of a Hundred Villages", "grains", 140, "The old collective farms get new names and one owner for each ten.").all(&["harvest_guarantee"]).not(&["rus_own_plot"])
        .gives(&[R::Method("grain_farm", "Modern farming"), R::Gain(E::FoodCapacity, 6), R::Group(G::Farmers, -7), R::Group(G::Business, 5)]),
    focus("rus_own_plot", ECO, "Land That Can Be Sold", "map_pin", 130, "Those who work the field may own it, sell it or lose it.").all(&["harvest_guarantee"]).not(&["rus_great_farms"])
        .gives(&[R::Law(S::LandMarket), R::Site("garden_farm", P::Usual, 25), R::Group(G::Farmers, 7), R::Gain(E::FoodCapacity, -2)]),
    focus("rus_after_oil", ECO, "Economy beyond Oil", "gear_six", 210, "Invest oil income in machinery, materials and technical training.").any(&["rus_fund", "rus_import_swap", "rus_silicon_forest"]).not(&["rus_last_barrel"]).needs(&[C::Finished(20)])
        .gives(&[R::Factory(Good::Machinery), R::Tech("advanced_alloys"), R::Gain(E::Cash, -45), R::Group(G::Professionals, 5), R::Gain(E::Approval, 4), R::Gain(E::PublicMood, 1), R::Gain(E::Income, 8)]),
    // A chain about what is made at home.
    mission("rus_m_tools", ECO, "Tools of Our Own", "wrench", "Works at home make three quarters of the machine tools the country uses.").any(&["rus_keep_lit", "rus_let_close"])
        .needs(&[C::Makes("machine_tools", 75)]).within(2500).gives(&[R::Skill(Good::Machinery, 4), R::Gain(E::Prestige, 3)]),
    focus("rus_used_tools", ECO, "Second-Hand Lathes", "package", 100, "Whole lines are bought in the Ruhr, unscrewed, and put up again beyond the Urals.").lost(&["rus_m_tools"])
        .gives(&[R::Site("machine_works", P::Usual, 25), R::Toward("DEU", 4), R::Gain(E::Cash, -25)]),
    mission("rus_m_shelves", ECO, "Made Here, Bought Here", "storefront", "Works at home sew half of the clothes people wear.").any(&["rus_m_tools", "rus_used_tools"])
        .needs(&[C::Makes("clothes", 50)]).within(4000).gives(&[R::Gain(E::PublicMood, 1), R::Group(G::Labour, 5)]),
];

#[rustfmt::skip]
const CENTRE_AND_REGIONS: &[NationalFocus] = &[
    focus("rus_1", STA, "Vertical of Power", "crown", 120, "Bring governors, courts and broadcasters under central control, over liberal objections.").all(&["open_government"]).not(&["rus_federation"]) 
        .gives(&[R::Gain(E::Administration, 8), R::Law(S::NationalPolice), R::Wing(Wing::OldGuard, 7), R::Group(G::Civic, -7), R::Unrest(-3)]).lean(12),
    focus("rus_federation", STA, "Genuine Federalism", "map", 140, "Give the regions their own budgets and courts, and guarantee a free press.").all(&["open_government"]).not(&["rus_1"]) 
        .gives(&[R::Legitimacy(8), R::Law(S::FreePress), R::Wing(Wing::Reform, 7), R::Group(G::Security, -6)]).lean(-4),
    focus("rus_managed", STA, "Managed Democracy", "eye", 130, "Restrict candidates and control the media to secure election results, at a cost in legitimacy.").all(&["rus_1"]).open(&[C::Elected]).not(&["rus_rule_law"]) 
        .gives(&[R::Law(S::ApprovedLists), R::Law(S::StatePress), R::Party(20), R::Legitimacy(-8), R::World(-3), R::Loyalty(8)]),
    focus("rus_rule_law", STA, "Independent Courts", "scales", 160, "End ministry influence over judges and protect property and contracts.").any(&["rus_1", "rus_federation"]).open(&[C::Elected]).not(&["rus_managed"]) 
        .gives(&[R::Spirit("rus_courts"), R::Legitimacy(8), R::Group(G::Business, 6), R::Group(G::Security, -6), R::Party(-10), R::Loyalty(-6)]),
    focus("rus_strong_hand", STA, "Personal Presidential Rule", "fist", 100, "Set aside constitutional limits and concentrate power in the president's hands.").all(&["rus_managed"]) .open(&[C::Elected])
        .gives(&[R::Law(S::PersonalRule), R::Group(G::Security, 8), R::World(-6)]).lean(-14),
    focus("rus_court", STA, "The Inner Circle", "users_four", 110, "Concentrate decisions in a small group of loyal associates.").open(&[C::Unelected]) 
        .gives(&[R::Loyalty(12), R::Succession(12), R::Spirit("rus_vertical"), R::Group(G::Civic, -8)]),
    focus("rus_square", STA, "Democratic Opening", "megaphone", 100, "Negotiate with protesters and restore elected institutions, weakening the ruling circle.").open(&[C::Unelected]) 
        .gives(&[R::Law(S::SemiPresidentialRule), R::Unrest(-10), R::World(6), R::Loyalty(-10)]).lean(-4),
    focus("rus_seven_envoys", STA, "Seven Envoys", "users_three", 100, "Each of seven districts gets a general with a desk. The governors get a neighbour.").all(&["rus_1"]).needs(&[C::Any(&[C::UnrestAbove(30), C::Finished(4)])])
        .gives(&[R::Gain(E::Administration, 6), R::Loyalty(5), R::Group(G::CivilService, -5)]),
    focus("rus_named_governors", STA, "Governors by Appointment", "signature", 140, "Voters in the provinces are relieved of one of their duties.").all(&["rus_seven_envoys"]).needs(&[C::Finished(7)])
        .gives(&[R::AllStates("rus_one_ladder"), R::Law(S::AppointedGovernors), R::Loyalty(8), R::Legitimacy(-6), R::Group(G::Civic, -5)]),
    focus("rus_region_purse", STA, "Half the Tax Stays Here", "hand_coins", 130, "Provinces keep half of what they collect. Ten of them have nothing to collect.").all(&["rus_federation"])
        .gives(&[R::States("rus_purses"), R::Site("school", P::Poorest, 15), R::Unrest(-5), R::Group(G::CivilService, 4), R::Gain(E::Income, -7)]),
    focus("rus_city_halls", STA, "Mayors People Know", "buildings", 120, "Town halls get a budget, and someone to shout at.").all(&["rus_region_purse"]).needs(&[C::Spread("rus_purses", 60)])
        .gives(&[R::Law(S::ElectedCouncils), R::Gain(E::Approval, 4), R::Gain(E::Administration, -4)]),
    // Who may speak.
    focus("rus_tower", STA, "The Television Tower", "broadcast", 90, "The two great channels return to the state. The evening news gets shorter and happier.").any(&["rus_take_back", "rus_1"]).not(&["rus_own_channel"])
        .gives(&[R::Law(S::StatePress), R::Party(18), R::Loyalty(9), R::Legitimacy(-6), R::Group(G::Civic, -8)]),
    focus("rus_own_channel", STA, "Channels That Belong to Nobody", "television", 130, "A council of editors, actors and priests watches over the news. It agrees on nothing, which is the point.").any(&["rus_open_auction", "rus_federation"]).not(&["rus_tower"])
        .gives(&[R::Law(S::FreePress), R::Legitimacy(6), R::Group(G::Civic, 7), R::Party(-10), R::Loyalty(-8)]),
    focus("rus_digital", STA, "Digital Public Services", "device_mobile", 160, "Move passports, permits and tax services online.").any(&["rus_managed", "rus_rule_law", "civil_service"]).needs(&[C::Finished(14)]) 
        .gives(&[R::Tech("electronic_government"), R::Group(G::CivilService, 4), R::Gain(E::Approval, 4), R::Gain(E::Cash, -15)]),
    focus("rus_own_network", STA, "Internet Controls", "wifi_high", 170, "Filter and monitor internet traffic within a state-controlled network.").all(&["rus_digital"]).open(&[C::Unelected]).not(&["rus_open_network"]).needs(&[C::Finished(18)]) 
        .gives(&[R::Law(S::LicensedPress), R::Service(B::Signals, 1), R::Group(G::Professionals, -7), R::Legitimacy(-3), R::Party(12), R::Loyalty(8)]),
    focus("rus_open_network", STA, "Open Internet Policy", "broadcast", 150, "Protect uncensored online debate, over objections from the security services.").all(&["rus_digital"]).not(&["rus_own_network"]).needs(&[C::Finished(18)]) 
        .gives(&[R::Law(S::FreePress), R::Group(G::Professionals, 8), R::Gain(E::Research, 3), R::Group(G::Security, -5), R::Loyalty(-6)]),
    // The mountains.
    focus("rus_north_caucasus", SOC, "North Caucasus Rebuilding", "buildings", 170, "Rebuild homes, roads and courts, and account for the missing.").all(&["civil_service"]).not(&["rus_iron_order"]) 
        .gives(&[R::EndSpirit("rus_mountain_war"), R::Unrest(-6), R::Gain(E::Cash, -25), R::Legitimacy(4)]),
    focus("rus_iron_order", SOC, "Local Strongman Rule", "fist", 100, "Hand control to one loyal family, ending open fighting at the cost of rights and accountability.").all(&["civil_service"]).not(&["rus_north_caucasus"]) 
        .gives(&[R::EndSpirit("rus_mountain_war"), R::Infamy(5), R::Group(G::Security, 6), R::Group(G::Civic, -8), R::Legitimacy(-5)]),
    // People.
    focus("rus_mothers", SOC, "Maternity Capital", "heart", 130, "Pay families for second children to slow the fall in population.").all(&["social_contract"]) 
        .gives(&[R::Gain(E::PublicMood, 1), R::Group(G::Faith, 5), R::Gain(E::Cash, -15), R::Law(S::FamilyCare)]).lean(4),
    focus("rus_pensions", SOC, "Reliable Pensions", "receipt", 100, "Pay pensions in full and on the promised date.").all(&["social_contract"]) 
        .gives(&[R::Gain(E::Approval, 5), R::Party(10), R::Gain(E::Cash, -15), R::Gain(E::Income, -4)]),
    focus("rus_soul", SOC, "Religious Revival", "church", 110, "Fund churches and traditional culture, to the unease of secular professionals.").any(&["rus_mothers", "rus_pensions"]) 
        .gives(&[R::Group(G::Faith, 9), R::Party(8), R::Gain(E::PublicMood, 1), R::Group(G::Professionals, -4)]),
    focus("rus_villages", SOC, "Rural Settlement Support", "house", 180, "Fund roads, clinics and schools in shrinking villages.").any(&["rus_mothers", "rus_pensions"]).needs(&[C::Finished(19)]) 
        .gives(&[R::Gain(E::Approval, 5), R::Group(G::Farmers, 6), R::Gain(E::Cash, -25)]),
    focus("rus_bottle", SOC, "Fewer Bottles", "prohibit", 130, "Men here die at sixty. Kiosks close at eleven and spirits get a stamp.").any(&["rus_mothers", "rus_pensions"])
        .gives(&[R::Gain(E::PublicMood, 1), R::Group(G::Faith, 4), R::Gain(E::Income, -5), R::Gain(E::Approval, -4)]),
    focus("rus_full_square", STA, "The Full Square", "megaphone", 70, "A hundred thousand people stand in the snow with home-made signs. Someone has to go out and talk.").any(&["rus_managed", "rus_rule_law", "rus_court"]).needs(&[C::UnrestAbove(40)])
        .gives(&[R::Unrest(-12), R::Legitimacy(4), R::Loyalty(-6), R::Party(-8)]),
    focus("rus_after", STA, "Succession Planning", "hourglass", 210, "Prepare an orderly transfer of power after a long presidency.").any(&["rus_court", "rus_rule_law", "rus_managed"]).needs(&[C::Finished(24)]) 
        .gives(&[R::Succession(20), R::Legitimacy(6), R::Gain(E::Administration, 5), R::Group(G::Security, -5)]),
    // A chain about the peace at home.
    mission("rus_m_quiet", STA, "A Quiet Winter", "wind", "Unrest stays below fifteen.").any(&["rus_1", "rus_federation"])
        .needs(&[C::UnrestBelow(15)]).within(2000).gives(&[R::Legitimacy(5), R::Gain(E::Administration, 4)]),
    focus("rus_night_trains", STA, "Night Trains to the Capital", "train", 110, "The provinces do not calm down. Ministers travel out and sleep badly.").lost(&["rus_m_quiet"])
        .gives(&[R::Unrest(-7), R::Site("haulage", P::Restive, 15), R::Gain(E::Cash, -25)]),
    mission("rus_m_believed", STA, "A State That Is Believed", "scales", "Legitimacy reaches seventy and approval sixty.").any(&["rus_m_quiet", "rus_night_trains"])
        .needs(&[C::Legitimacy(70), C::Approval(60)]).gives(&[R::Gain(E::Income, 7), R::Gain(E::InfluenceGain, 5)]),
];

#[rustfmt::skip]
const EUROPE_AND_ASIA: &[NationalFocus] = &[
    focus("rus_partner", WOR, "European Partnership", "handshake", 150, "Seek security and economic agreements with Germany, France and their partners.").all(&["foreign_service"]).not(&["rus_3"]) 
        .gives(&[R::Toward("DEU", 10), R::Toward("FRA", 10), R::Offer("DEU", Pact::Nonaggression), R::Heat(F::Balkans, -10), R::Spirit("rus_european"), R::Group(G::Security, -6)]),
    focus("rus_3", WOR, "Near Abroad Policy", "target", 140, "Use energy and trade to extend influence over neighbours, straining ties with Europe.").all(&["foreign_service"]).not(&["rus_partner"]) 
        .gives(&[R::Region("eurasia", 6), R::Heat(F::Caucasus, 10), R::Region("europe", -3), R::Infamy(3), R::Gain(E::InfluenceGain, 8), R::Group(G::Security, 6)]).lean(8),
    focus("rus_union", WOR, "Eurasian Customs Union", "users_three", 170, "Create a common market with Kazakhstan, Belarus and other neighbours.").all(&["rus_3"]) 
        .gives(&[R::Region("eurasia", 5), R::Foothold("KAZ", 12), R::Foothold("BLR", 14), R::Factory(Good::Consumer), R::Gain(E::Income, -4), R::Region("europe", -2)]),
    mission("rus_circle", WOR, "Eurasian Sphere", "map", "Hold four states of the former union's east in the sphere, by influence.").all(&["rus_union"]) .needs(&[C::Region("eurasia", 4)])
        .gives(&[R::Gain(E::Income, 7), R::Gain(E::InfluenceGain, 5)]),
    focus("rus_kyiv", WOR, "Respect for Ukraine's Choice", "door_open", 150, "Confirm the border with Ukraine, charge market prices for gas and end political interference.").any(&["rus_partner", "rus_federation"]) 
        .gives(&[R::Foothold("UKR", 10), R::Region("europe", 4), R::Infamy(-8), R::Toward("USA", 8), R::Group(G::Security, -7), R::Party(-12)]),
    focus("rus_tighten", WOR, "Pressure on Kyiv", "warning", 140, "Use gas cuts and military exercises against Ukraine. Its borders do not change, and Western sanctions are likely.").all(&["rus_3"]).not(&["rus_kyiv"]).needs(&[C::Cold("UKR", 0)]) 
        .gives(&[R::Claim("UKR"), R::Gain(E::Tension, 5), R::Infamy(10), R::Toward("USA", -14), R::Toward("DEU", -12), R::Toward("GBR", -12), R::Spirit("rus_besieged"), R::Party(25), R::Group(G::Security, 10)]).lean(-6),
    focus("rus_dragon", WOR, "Partnership with China", "handshake", 150, "Expand trade, arms sales and investment while managing mutual distrust.").all(&["summit_circuit"])
        .gives(&[R::Offer("CHN", Pact::Trade), R::Treaty("CHN", D::Arms, D::Investment), R::Cohesion(6), R::Toward("USA", -4)]).lean(5),
    focus("rus_warm_water", WOR, "Mediterranean Naval Base", "anchor", 150, "Renew the naval facility in Syria to support a presence in the Levant.").any(&["rus_dragon", "rus_3"]) 
        .gives(&[R::Foothold("SYR", 16), R::Heat(F::Levant, 8), R::Toward("IRN", 8), R::Gain(E::Navy, 5), R::Gain(E::Cash, -15)]),
    focus("rus_far_east", ECO, "Far East Development", "train", 200, "Build ports and energy links on the Pacific coast in partnership with China.").any(&["rus_fund", "rus_import_swap"]).needs(&[C::Finished(15)]) 
        .gives(&[R::Project("great_port"), R::Treaty("CHN", D::Energy, D::Investment), R::Gain(E::Production, 2), R::Gain(E::Cash, -35)]),
    focus("rus_quiet_house", WOR, "Neighbourhood Settlement", "peace", 210, "Reach security agreements with neighbouring states and respect their independence.").any(&["rus_after_oil", "rus_last_barrel", "rus_partner"]).needs(&[C::Peace, C::Finished(22)]) 
        .gives(&[R::World(6), R::Infamy(-10), R::Heat(F::Caucasus, -12), R::Region("europe", 3), R::Group(G::Security, -4)]),
    // West.
    focus("rus_council_seat", WOR, "A Chair at the Alliance Table", "users_four", 130, "Officers who counted each other's tanks share a coffee machine in Brussels.").all(&["rus_partner"]).needs(&[C::Finished(6)])
        .gives(&[R::Toward("USA", 10), R::Toward("GBR", 7), R::Gain(E::Tension, -3), R::Group(G::Security, -6)]),
    focus("rus_no_visa", WOR, "To Paris without a Visa", "airplane", 170, "Students leave for a term. Most return, with other ideas.").all(&["rus_council_seat"]).any(&["rus_rule_law", "rus_federation"]).needs(&[C::Finished(12)])
        .gives(&[R::Region("europe", 5), R::Gain(E::PublicMood, 1), R::Group(G::Professionals, 5), R::Loyalty(-7)]),
    focus("rus_common_space", WOR, "From Lisbon to the Pacific", "globe", 220, "One market across eleven time zones and four alphabets. The draft has nine hundred pages.").all(&["rus_no_visa", "rus_kyiv"]).needs(&[C::Friend("DEU", 40), C::Finished(20)])
        .gives(&[R::Treaty("DEU", D::Trade, D::Technology), R::Treaty("FRA", D::Trade, D::Investment), R::Gain(E::Prestige, 7), R::Group(G::Security, -8)]),
    // Near.
    focus("rus_passports", WOR, "Passports beyond the Border", "seal", 120, "Anybody who remembers the old country may have the new one's papers. Neighbours count the queues.").all(&["rus_3"])
        .gives(&[R::Region("eurasia", 4), R::Gain(E::Income, 3), R::Infamy(5), R::Region("europe", -3)]),
    focus("rus_gas_for_flags", WOR, "Gas for Friends", "gas_pump", 130, "Those who sign pay a third of the price. The price of signing is not printed.").all(&["rus_3"]).needs(&[C::Any(&[C::Height(Height::Energy, Holder::State), C::Height(Height::Energy, Holder::Loyal)])])
        .gives(&[R::Foothold("BLR", 10), R::Foothold("ARM", 10), R::Foothold("KGZ", 8), R::Gain(E::Income, -7), R::World(-2)]),
    focus("rus_bases", WOR, "Garrisons Next Door", "castle_turret", 170, "Two bases in the Caucasus and one below the Pamirs stay where they were.").all(&["rus_passports"]).needs(&[C::Finished(10)])
        .gives(&[R::Foothold("TJK", 12), R::Foothold("ARM", 8), R::Heat(F::Caucasus, 10), R::Gain(E::Procurement, -4)]),
    focus("rus_own_world", WOR, "A World of Our Own", "compass", 220, "Its own bank cards, its own maps, its own football cup. The neighbours have been entered in advance.").all(&["rus_union", "rus_bases"]).needs(&[C::Finished(20)])
        .gives(&[R::Region("eurasia", 8), R::Gain(E::InfluenceGain, 8), R::Region("europe", -6), R::Gain(E::Income, -9)]),
    // East.
    focus("rus_islands", WOR, "Talks about Four Islands", "scroll", 140, "Fog, fish and a treaty that has been missing since 1945.").all(&["rus_dragon"]).not(&["rus_no_islands"])
        .gives(&[R::Toward("JPN", 14), R::Treaty("JPN", D::Energy, D::Technology), R::Gain(E::Approval, -6), R::Group(G::Security, -5)]),
    focus("rus_no_islands", WOR, "Not One Rock", "flag", 80, "A minister flies to the islands, looks at a radar and eats a crab.").all(&["rus_dragon"]).not(&["rus_islands"])
        .gives(&[R::Toward("JPN", -12), R::Party(12), R::Group(G::Security, 6), R::Gain(E::Navy, 3)]),
    // A chain about being heard.
    mission("rus_m_guests", WOR, "Guests in the Great Hall", "flag_banner", "Hold three trade agreements.").all(&["foreign_service"])
        .needs(&[C::TradePartners(3)]).within(2200).gives(&[R::Gain(E::Prestige, 4), R::Gain(E::EnvoyEffect, 4)]),
    focus("rus_empty_hall", WOR, "The Empty Hall", "door_open", 100, "Few came. The ministry stops waiting and sends people to them instead.").lost(&["rus_m_guests"])
        .gives(&[R::World(3), R::Gain(E::Cash, -20), R::Gain(E::Prestige, -2)]),
    mission("rus_m_heard", WOR, "Nothing without Moscow", "star", "Prestige reaches seventy, with infamy below thirty.").any(&["rus_m_guests", "rus_empty_hall"])
        .needs(&[C::Prestige(70), C::InfamyBelow(30), C::Finished(12)]).gives(&[R::Gain(E::Prestige, 8), R::Gain(E::InfluenceGain, 5)]),
];

#[rustfmt::skip]
const ARMY_AND_ARMS: &[NationalFocus] = &[
    focus("rus_little_green", ARM, "Professional Army", "shield", 160, "Replace conscripts with smaller, better equipped contract forces.").all(&["force_review"]).not(&["rus_mass"])
        .gives(&[R::Law(S::VolunteerArmy), R::Gain(E::Combat, 4), R::Doctrine(Doctrine::Manoeuvre), R::Gain(E::Army, -5)]),
    focus("rus_mass", ARM, "Mass Conscript Army", "users", 130, "Keep conscription and large reserves of older equipment.").all(&["force_review"]).not(&["rus_little_green"]) 
        .gives(&[R::Law(S::NationalService), R::Gain(E::Army, 10), R::Doctrine(Doctrine::Firepower), R::Gain(E::Procurement, 4)]),
    focus("rus_arms_bazaar", ARM, "Arms Exports", "package", 120, "Sell affordable, durable weapons abroad, with India as a leading customer.").all(&["force_review"]) 
        .gives(&[R::Factory(Good::Arms), R::Treaty("IND", D::Arms, D::Trade), R::Gain(E::Income, 5), R::World(-3)]).lean(5),
    focus("rus_troll_barn", ARM, "Online Influence Office", "eye", 170, "Run covert campaigns with invented accounts to sway opinion abroad.").all(&["listening_posts"]).needs(&[C::Finished(13)]) 
        .gives(&[R::Service(B::CovertAction, 14), R::Tech("offensive_cyber"), R::Infamy(4)]),
    focus("rus_arctic", ARM, "Arctic Development", "sailboat", 210, "Build ice-breakers, radar stations and gas fields along the northern sea route.").any(&["rus_mass", "rus_little_green", "rus_far_east"]).needs(&[C::Finished(20)]) 
        .gives(&[R::Gain(E::Navy, 10), R::Factory(Good::Gas), R::Gain(E::Prestige, 4), R::Gain(E::Cash, -35)]),
    // Fewer and better.
    focus("rus_no_beatings", ARM, "No More Beatings in Barracks", "hand_heart", 120, "Mothers get a telephone number that is answered. Some sergeants lose their only skill.").all(&["rus_little_green"])
        .gives(&[R::Law(S::BoardSeats), R::Group(G::Civic, 6), R::Gain(E::Readiness, 6), R::Group(G::Security, -6)]),
    focus("rus_flats", ARM, "A Flat for Every Officer", "house", 150, "Majors who came back from Germany still live in containers. They get a door with a number.").all(&["joint_command"])
        .gives(&[R::Group(G::Security, 8), R::Site("housing_estate", P::Poorest, 15), R::Gain(E::Cash, -30)]),
    focus("rus_brigades", ARM, "Brigades That Can Leave Tomorrow", "lightning", 180, "Divisions that existed on paper are replaced by brigades that exist.").all(&["rus_little_green"]).needs(&[C::Finished(8)])
        .gives(&[R::Tech("networked_command"), R::Gain(E::Readiness, 10), R::Gain(E::Combat, 4), R::Gain(E::Army, -6), R::Gain(E::Cash, -25)]),
    focus("rus_quiet_guests", ARM, "Guests without Badges", "eye", 190, "Polite men in new uniforms. Nobody is able to say whose they are.").all(&["rus_brigades"]).any(&["rus_3", "rus_troll_barn"]).needs(&[C::Any(&[C::TensionAbove(40), C::Finished(17)])])
        .gives(&[R::Service(B::CovertAction, 16), R::Gain(E::Combat, 4), R::Infamy(9), R::World(-5)]),
    focus("rus_small_sharp", ARM, "Small and Sharp", "sword", 210, "Three hundred thousand professionals guard the longest border in the world, and choose where.").all(&["rus_brigades", "rus_no_beatings"]).needs(&[C::Finished(18)])
        .gives(&[R::Tech("professional_core"), R::Gain(E::Combat, 6), R::Gain(E::Income, -9), R::Gain(E::Army, -8)]),
    // Many.
    focus("rus_depots", ARM, "Ten Thousand Tanks in the Snow", "package", 130, "They stand in rows to the horizon. One in three starts.").all(&["rus_mass"])
        .gives(&[R::Site("tank_works", P::Usual, 20), R::Gain(E::Army, 7), R::Gain(E::Income, -5)]),
    focus("rus_school_drill", ARM, "Drill in Every School", "student", 110, "At sixteen they take a rifle apart. Putting it together is next year.").all(&["rus_mass"])
        .gives(&[R::Gain(E::Readiness, 7), R::Group(G::Faith, 4), R::Group(G::Professionals, -6), R::Unrest(2)]),
    focus("rus_steel_rain", ARM, "The God of War", "target", 180, "Guns by the thousand, wheel to wheel, as in the songs.").all(&["rus_depots"]).needs(&[C::Finished(9)])
        .gives(&[R::Site("munition_works", P::Usual, 30), R::Gain(E::Combat, 4), R::Gain(E::Procurement, -5), R::Infamy(3)]),
    focus("rus_nation_in_arms", ARM, "A Nation in Arms", "users", 210, "Two million stand ready and five million know where to go.").all(&["rus_steel_rain", "rus_school_drill"]).needs(&[C::Finished(18)])
        .gives(&[R::Tech("mass_reserve"), R::Gain(E::Army, 14), R::Gain(E::Income, -12), R::Group(G::Labour, -5)]),
    // The great weapons.
    focus("rus_fewer_rockets", ARM, "Fewer Rockets, Counted Twice", "peace", 130, "Both sides saw up silos in front of each other's inspectors.").all(&["force_review"]).not(&["rus_new_rockets"])
        .gives(&[R::Toward("USA", 10), R::Gain(E::Tension, -3), R::Gain(E::Income, 6), R::Group(G::Security, -7), R::Gain(E::Combat, -2)]),
    focus("rus_new_rockets", ARM, "Rockets on Lorries", "rocket", 170, "They never sleep twice in the same forest. The mushroom pickers are asked to keep quiet.").all(&["force_review"]).not(&["rus_fewer_rockets"])
        .gives(&[R::Site("missile_works", P::Usual, 25), R::Gain(E::Combat, 4), R::Gain(E::Prestige, 3), R::Toward("USA", -8), R::Gain(E::Cash, -35), R::Group(G::Security, 8)]),
    focus("rus_sky_wall", ARM, "A Wall in the Sky", "shield_chevron", 190, "Radars and launchers ring the capital, and then the customers' capitals.").any(&["rus_new_rockets", "rus_arms_bazaar"]).needs(&[C::Any(&[C::TensionAbove(45), C::Finished(10)])])
        .gives(&[R::Tech("early_warning_radar"), R::Site("missile_works", P::Usual, 25), R::Gain(E::Air, 5), R::Gain(E::Cash, -40)]),
    focus("rus_northern_fleet", ARM, "The Boats of the North", "waves", 180, "Half of them wait at the quay for a spare part. The other half is very quiet.").all(&["force_review"]).needs(&[C::Finished(7)])
        .gives(&[R::Tech("silent_submarines"), R::Gain(E::Navy, 7), R::Site("shipyard", P::Coast, 20), R::Gain(E::Cash, -45)]),
    focus("rus_old_station", ARM, "The Old Station", "star", 170, "It leaks and smells of mould, and it is the only house up there. Its builders know how to make another.").any(&["rus_new_rockets", "rus_fewer_rockets"]).needs(&[C::Finished(8)])
        .gives(&[R::Tech("satellite_navigation"), R::Gain(E::Prestige, 5), R::Research(120), R::Gain(E::Cash, -40)]),
    focus("rus_heavy_rocket", ARM, "A Launch Site in the East", "rocket_launch", 220, "A new pad in the taiga, so that the way to space no longer begins abroad.").all(&["rus_old_station"]).needs(&[C::Finished(16)])
        .gives(&[R::Tech("heavy_lift"), R::Project("space_station"), R::Gain(E::Prestige, 5), R::Gain(E::Cash, -65)]),
    // A chain about the forces.
    mission("rus_m_fit", ARM, "Fit for Service", "shield", "Prestige reaches fifty-five while world tension stays below fifty-five.").any(&["rus_little_green", "rus_mass"])
        .needs(&[C::Prestige(55), C::TensionBelow(55)]).within(2500).gives(&[R::Gain(E::Readiness, 8), R::Gain(E::Prestige, 4)]),
    focus("rus_parade", ARM, "A Parade Instead", "flag", 80, "What does not run is painted. From the stand it looks splendid.").lost(&["rus_m_fit"])
        .gives(&[R::Gain(E::Approval, 4), R::Group(G::Security, 5), R::Gain(E::Readiness, -5)]),
    mission("rus_m_buyers", ARM, "Customers in Uniform", "briefcase", "Arms works grow to level nine, and no one holds sanctions against the country.").any(&["rus_m_fit", "rus_parade"]).all(&["rus_arms_bazaar"])
        .needs(&[C::Industry(Good::Arms, 9), C::NoSanctions]).gives(&[R::Gain(E::Income, 8), R::Gain(E::Procurement, 4)]),
];

#[rustfmt::skip]
pub(super) const LARGE: FocusLarge = FocusLarge {
    country: "RUS",
    // Every focus of the earlier plan has a place in the arcs.
    without: &[],
    arcs: &[
        FocusArc { name: "Tycoons and the State", icon: "suitcase", limb: ECO, focuses: OWNERS, shared: &[
            at("growth_compact", ECO, &[], &["rus_take_back", "rus_tycoons", "rus_open_auction"]),
        ] },
        FocusArc { name: "Oil, Gas and Pipes", icon: "gas_pump", limb: ECO, focuses: OIL_AND_GAS, shared: &[
            at("energy_security", ECO, &[], &[]),
        ] },
        FocusArc { name: "Industry after the Collapse", icon: "factory", limb: ECO, focuses: INDUSTRY, shared: &[
            at("harvest_guarantee", ECO, &[], &[]), at("export_offensive", ECO, &[], &["rus_keep_lit", "rus_let_close"]),
        ] },
        FocusArc { name: "The Centre and the Regions", icon: "map", limb: STA, focuses: CENTRE_AND_REGIONS, shared: &[
            at("open_government", STA, &[], &[]), at("civil_service", STA, &[], &["rus_1", "rus_federation"]), at("social_contract", SOC, &[], &[]),
        ] },
        FocusArc { name: "Europe, Neighbours and Asia", icon: "globe", limb: WOR, focuses: EUROPE_AND_ASIA, shared: &[
            at("foreign_service", WOR, &[], &[]), at("summit_circuit", WOR, &["foreign_service"], &[]),
        ] },
        FocusArc { name: "Army and Arms", icon: "shield", limb: ARM, focuses: ARMY_AND_ARMS, shared: &[
            at("force_review", ARM, &[], &[]), at("joint_command", ARM, &[], &["rus_little_green", "rus_mass"]), at("listening_posts", STA, &[], &[]),
        ] },
    ],
};

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "RUS",
    motto: "A great power rebuilding after collapse",
    limbs: ["Oil and Industry", "Society", "The Kremlin", "Foreign Policy", "The General Staff"],
    trunk: [
        local("Recovery from the Default", "Pay wages and state debts on time to restore confidence after the default.", &[R::EndSpirit("rus_default")]),
        local("Export Pipelines", "Build pipelines towards both Europe and Asia to widen the market for gas.", &[R::Factory(Good::Gas)]),
        local("Black Earth Farming", "Invest in machinery and storage for the grain regions.", &[R::Factory(Good::Grain)]),
        local("Industrial Diversification", "Support steel and manufacturing to reduce dependence on raw materials.", &[R::Factory(Good::Steel)]),
        local("Presidential Phone-In", "Hold regular televised question sessions between the president and citizens.", &[]),
        local("Uniform Administration", "Apply one set of rules and inspections across all regions.", &[]),
        local("Stability Pledge", "Guarantee basic services and order in return for public support.", &[]),
        local("Foreign Ministry Renewal", "Rebuild embassies and diplomatic staff after a decade of cuts.", &[]),
        local("Multipolar Diplomacy", "Work with China and India for a balance among several great powers.", &[R::Toward("CHN", 6), R::Toward("IND", 6)]),
        local("Foreign Intelligence", "Rebuild the network of agents abroad.", &[R::Service(B::HumanSources, 6)]),
        local("Military Inventory", "Establish how many tanks, aircraft and units are fit for service.", &[]),
        local("Army Modernisation", "Cut surplus officers and spend the savings on working equipment.", &[R::Commander]),
    ],
    late: super::late::RUS,
    // Everything of its own stands in the arcs.
    own: &[],
    spirits: &[
        spirit("rus_default", "Aftermath of the Default", "trend_down", "Families that lost their savings in 1998 still distrust banks and the rouble.", &[(E::Income, -6)], End::Open).opening(),
        spirit("rus_mountain_war", "North Caucasus War", "fire", "The war brings mounting casualties and drains the army's budget.", &[(E::PublicMood, -1), (E::Procurement, -3)], End::Open).opening(),
        spirit("rus_courts", "Independent Judiciary", "scales", "Reliable courts protect citizens and encourage investment.", &[(E::Income, 12), (E::PublicMood, 1)], End::While(C::Elected)),
        spirit("rus_vertical", "Closed Leadership", "lock", "Officials report success and conceal problems from the leadership.", &[(E::Covert, 12), (E::PublicMood, -1)], End::Rule),
        spirit("rus_tap", "Energy Leverage", "gas_pump", "Gas exports give Russia income and influence over its customers.", &[(E::InfluenceGain, 6), (E::Income, 6)], End::While(C::Exports(Good::Gas))),
        spirit("rus_reserve", "Stabilisation Fund", "vault", "Saved oil income protects the budget when prices fall.", &[(E::Income, 6), (E::PublicMood, 1)], End::Years(12)),
        spirit("rus_european", "European Cooperation", "house", "Open trade and travel strengthen ties with Europe.", &[(E::Income, 8), (E::EnvoyEffect, 6)], End::While(C::InfamyBelow(25))),
        spirit("rus_besieged", "Besieged Fortress", "castle_turret", "Isolation unites part of the public but damages trade and research.", &[(E::PublicMood, 1), (E::Income, -12), (E::Research, -3)], End::Years(12)),
        spirit("rus_breadbasket", "Grain Export Income", "grains", "Modern farms bring export revenue and influence in importing countries.", &[(E::Income, 9), (E::EnvoyEffect, 4)], End::While(C::Exports(Good::Grain))),
        spirit("rus_state_hand", "The Hand of the State", "bank", "Orders, loans and blame all come from the same building.", &[(E::Production, 2), (E::Income, -5)], End::Years(12)).pulls(&[(Pull::Heavy, 300)]),
        spirit("rus_round_table", "The Round Table", "suitcase", "Twenty men pay their taxes, mostly, and keep to their own affairs, mostly.", &[(E::InfluenceGain, 5), (E::PublicMood, -1)], End::Years(12)).pulls(&[(Pull::Heavy, 120), (Pull::Homes, 100)]),
        spirit("rus_fair_start", "A Fair Start", "gavel", "Anybody can bid, and anybody can lose.", &[(E::Income, 8), (E::Production, -2)], End::Years(12)).pulls(&[(Pull::Light, 200), (Pull::Learned, 120)]),
        spirit("rus_purses", "Regional Purses", "hand_coins", "Some provinces mend their roads. Others learn what a road costs.", &[(E::Production, 2), (E::Income, -3)], End::Years(12)).pulls(&[(Pull::Poorer, 150)]),
        spirit("rus_one_ladder", "One Ladder", "crown", "Every governor looks up, and nobody looks sideways.", &[(E::Procurement, 2), (E::InfluenceGain, 2), (E::Production, -1)], End::Years(12)),
        spirit("rus_full_gates", "Full Gates at Seven", "fire", "The shift goes in as it always did. What comes out is another matter.", &[(E::PublicMood, 1), (E::Production, 2), (E::Income, -7)], End::Years(12)).pulls(&[(Pull::Heavy, 250)]),
        spirit("rus_lean_works", "Fewer Works, Better Works", "gear", "Those that are left have buyers.", &[(E::Income, 5), (E::PublicMood, -1)], End::Years(12)).pulls(&[(Pull::Light, 200), (Pull::Learned, 100)]),
    ],
    letters: &[
        letter("rus_bad_loans", "Loans to a Cousin", "A third of the bank's loans went to one pipe works. Its owner sends a fruit basket.", &[
            ("Close the works", &[R::Gain(E::Income, 4), R::Group(G::Labour, -7), R::Unrest(3)]),
            ("Lend once more", &[R::Gain(E::Cash, -35), R::Group(G::Labour, 5), R::Loyalty(3)]),
        ]),
        letter("rus_owner", "An Oligarch Enters Politics", "One of the richest men in the country has begun to fund newspapers and opposition parties.", &[
            ("Bring a case in open court", &[R::Legitimacy(3), R::Group(G::Business, -3)]),
            ("Arrest him and seize assets", &[R::Gain(E::Cash, 40), R::Group(G::Business, -10), R::World(-3), R::Group(G::Security, 6)]),
        ]),
    ],
};
