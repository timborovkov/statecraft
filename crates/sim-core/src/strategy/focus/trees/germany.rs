//! Germany. Background: ten years after reunification, strong exports, slow growth, high
//! unemployment in the east, a new capital, and deep caution about using force.
use super::super::{FocusArc, FocusLarge};
use super::frames::at;
use super::short::*;

#[rustfmt::skip]
const LABOUR_AND_WELFARE: &[NationalFocus] = &[
    focus("deu_1", ECO, "Labour Market Reform", "factory", 160, "Shorten benefits and tighten job-search rules to raise employment, at the cost of union anger.").not(&["deu_solidarity"])
        .gives(&[R::Law(S::WorkTested), R::Spirit("deu_jobs"), R::EndSpirit("deu_sick_man"), R::Group(G::Labour, -9), R::Letter("deu_monday", 120)]).lean(10),
    focus("deu_solidarity", ECO, "Social Insurance Guarantee", "hand_heart", 150, "Protect benefits and spend through the downturn, paid for from the federal budget.").not(&["deu_1"])
        .gives(&[R::Law(S::SocialInsurance), R::Gain(E::Cash, -40), R::Gain(E::PublicMood, 2), R::EndSpirit("deu_sick_man"), R::Group(G::Labour, 7)]),
    // Shorter benefits, more posts.
    focus("deu_small_jobs", ECO, "Jobs for Four Hundred", "hand_coins", 110, "A small job pays little tax and brings little pension. The bakeries hire on Monday.").all(&["deu_1"])
        .gives(&[R::Site("shops", P::Usual, 30), R::Gain(E::Income, 5), R::Group(G::Labour, -6)]),
    focus("deu_job_centre", ECO, "A Number and a Waiting Room", "users", 130, "The unemployment office becomes an agency. The chairs are the same and the letters are shorter.").all(&["deu_1"])
        .gives(&[R::Gain(E::Administration, 4), R::Gain(E::Production, 2), R::Gain(E::PublicMood, -1), R::Gain(E::Cash, -20)]),
    focus("deu_temp_work", ECO, "Two Badges at One Bench", "suitcase", 130, "Leased workers stand beside permanent ones and earn a third less. Orders can now come and go.").all(&["deu_small_jobs"])
        .gives(&[R::Gain(E::Production, 3), R::Group(G::Business, 8), R::Group(G::Labour, -9), R::Trust(-5)]),
    focus("deu_late_pension", ECO, "Work until Sixty-Seven", "hourglass", 170, "Two more years, in steps of one month. Roofers ask who will hold the ladder.").all(&["deu_job_centre"]).needs(&[C::Finished(7)])
        .gives(&[R::Law(S::LaterPension), R::Gain(E::Income, 10), R::Group(G::Labour, -8), R::Party(-8)]),
    focus("deu_private_pot", ECO, "A Second Pension from the Bank", "vault", 140, "The state adds to what people save for old age. Insurers print forty pages for each saver.").any(&["deu_late_pension", "deu_small_jobs"]).all(&["deu_1"])
        .gives(&[R::Law(S::PensionAccounts), R::Site("offices", P::Usual, 25), R::Group(G::Business, 6), R::Gain(E::Income, -7)]),
    focus("deu_lower_rates", ECO, "Lower Rates for All", "percent", 120, "The top rate falls by a tenth and the lowest by more. The states ask who pays for their schools.").all(&["deu_job_centre"])
        .gives(&[R::Gain(E::PublicMood, 1), R::Group(G::Business, 7), R::Gain(E::Income, -11)]),
    focus("deu_export_master", ECO, "Cheap Hands, Full Ships", "anchor", 210, "Wages have stood still for ten years. Half of Europe buys the result and complains about the price.").all(&["deu_temp_work"]).any(&["deu_late_pension", "deu_private_pot"]).needs(&[C::Finished(16)])
        .gives(&[R::Gain(E::Income, 15), R::Gain(E::Production, 3), R::Region("europe", -5), R::Group(G::Labour, -8)]),
    // The guarantee.
    focus("deu_kurzarbeit", ECO, "Half Days Instead of Notices", "clock", 110, "When orders fail, everybody works half and the insurance pays a part of the rest. Nobody empties a locker.").all(&["deu_solidarity"])
        .gives(&[R::Spirit("deu_half_days"), R::Group(G::Labour, 6), R::Gain(E::Cash, -30)]),
    focus("deu_works_council", ECO, "More Seats for the Works Council", "users", 110, "Smaller firms get a council too. The owner brings the biscuits, and learns to knock.").all(&["deu_solidarity"])
        .gives(&[R::Law(S::BoardSeats), R::Group(G::Labour, 8), R::Group(G::Business, -7), R::Legitimacy(3)]),
    focus("deu_minimum_wage", ECO, "A Floor under Wages", "receipt", 150, "No hour of work may pay less than this. Hairdressers in the east hear it first.").any(&["deu_works_council", "deu_kurzarbeit"]).all(&["deu_solidarity"]).needs(&[C::Finished(7)])
        .gives(&[R::Gain(E::PublicMood, 2), R::Group(G::Labour, 7), R::Group(G::Business, -8), R::Gain(E::Production, -2)]),
    focus("deu_rich_tax", ECO, "Broad Shoulders", "scales", 130, "Large fortunes pay again. Some of them have moved to a lake in Switzerland.").all(&["deu_solidarity"])
        .gives(&[R::Law(S::ProgressiveTax), R::Gain(E::Income, 11), R::Group(G::Business, -9), R::Trust(-4)]),
    focus("deu_care_fund", ECO, "Wages for Those Who Care", "heart", 150, "She lifts eight old people out of bed before breakfast. Now the collective agreement applies to her.").all(&["deu_rich_tax"])
        .gives(&[R::Site("hospital", P::Usual, 30), R::Group(G::Labour, 6), R::Gain(E::Income, -8)]),
    focus("deu_thirty_five", ECO, "The Week of Thirty-Five Hours", "clock", 170, "It came to the metalworkers of the west in 1995. The others have waited since.").all(&["deu_minimum_wage"])
        .gives(&[R::Gain(E::PublicMood, 2), R::Gain(E::Approval, 5), R::Gain(E::Production, -4), R::Group(G::Business, -7)]),
    focus("deu_safe_country", ECO, "A Country without Fear", "house", 210, "Losing a job is a bad week and not a fall. Budgets are tight, and nobody sleeps in the station.").all(&["deu_care_fund"]).any(&["deu_thirty_five", "deu_minimum_wage"]).needs(&[C::Finished(16)])
        .gives(&[R::Gain(E::PublicMood, 2), R::Unrest(-12), R::Legitimacy(7), R::Gain(E::Income, -12)]),
    // Whoever pays.
    focus("deu_wage_pact", ECO, "Coffee with Both Sides", "handshake", 100, "Unions and employers sit at one round table in the chancellery. They leave by different doors.").all(&["growth_compact"])
        .gives(&[R::Trust(8), R::Gain(E::Influence, 15), R::Gain(E::Income, -4), R::Party(-5)]),
    focus("deu_crisis_cars", ECO, "A Premium for the Old Car", "car", 60, "Whoever scraps an old car gets money for a new one. The queues reach the scrapyard.").all(&["growth_compact"]).needs(&[C::PriceCrash])
        .gives(&[R::Site("car_works", P::Usual, 20), R::Unrest(-5), R::Group(G::Labour, 6), R::Gain(E::Cash, -45)]),
    focus("deu_grey", SOC, "Ageing Workforce Plan", "heart", 190, "Support older workers and invest in care technology as the workforce shrinks.").any(&["deu_late_pension", "deu_care_fund", "deu_schools"]).needs(&[C::Finished(19)])
        .gives(&[R::Tech("care_robotics"), R::Gain(E::Income, 6), R::Gain(E::PublicMood, 1), R::Gain(E::Cash, -25), R::Time(12)]),
];

#[rustfmt::skip]
const CARS_AND_MACHINES: &[NationalFocus] = &[
    focus("deu_large_names", ECO, "Names on the Bonnet", "car", 130, "Four car makers and their thousand suppliers get what they ask for. They ask in good time before elections.").not(&["deu_small_towns"])
        .gives(&[R::Spirit("deu_car_country"), R::Group(G::Business, 7), R::Group(G::Civic, -6), R::Legitimacy(-3)]),
    focus("deu_small_towns", ECO, "World Leaders in Small Towns", "gear", 130, "Nobody knows the firm, and every zip fastener in the world has its needle. It needs a loan and an apprentice.").not(&["deu_large_names"])
        .gives(&[R::Spirit("deu_workshops"), R::Group(G::Professionals, 6), R::Gain(E::Income, -5)]),
    focus("deu_hidden", ECO, "Mid-Sized Exporters", "gear", 140, "Help specialised medium-sized firms expand production and enter new markets.").all(&["export_offensive"])
        .gives(&[R::Factory(Good::Machinery), R::Factory(Good::Chemicals), R::Tech("computer_aided_design"), R::Gain(E::Cash, -25)]).lean(6),
    focus("deu_factory_four", ECO, "Networked Factories", "robot", 200, "Connect machines, suppliers and logistics to automate the machinery industry.").all(&["deu_hidden"]).needs(&[C::Finished(15)])
        .gives(&[R::Tech("industrial_robotics"), R::Skill(Good::Machinery, 4), R::Gain(E::Production, 2), R::Group(G::Labour, -6)]),
    mission("deu_surplus", ECO, "Lasting Trade Surplus", "receipt", "Sell more machines and vehicles than you buy, with debt below two thirds of output.").all(&["deu_hidden"]) .needs(&[C::Exports(Good::Machinery), C::Exports(Good::Vehicles), C::DebtBelow(66)])
        .gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 4)]),
    focus("deu_electric", ECO, "Electric Vehicle Transition", "engine", 200, "Convert car plants to electric production, accepting job losses in engine works.").any(&["deu_large_names", "deu_factory_four"]).not(&["deu_last_diesel"]).needs(&[C::Finished(20)])
        .gives(&[R::Tech("electric_vehicles"), R::Skill(Good::Vehicles, 4), R::Group(G::Labour, -4), R::Gain(E::Income, 6)]),
    focus("deu_last_diesel", ECO, "The Best Diesel Ever Built", "engine", 170, "It drives a thousand kilometres on one tank and passes every test. The engineers are asked not to discuss the test.").any(&["deu_large_names", "deu_factory_four"]).not(&["deu_electric"]).needs(&[C::Finished(16)])
        .gives(&[R::Method("engine_works", "Electronic engines"), R::Gain(E::Income, 11), R::Group(G::Labour, 6), R::Group(G::Civic, -8), R::World(-3)]),
    focus("deu_no_limit", ECO, "No Limit on the Left Lane", "path", 110, "Foreign guests come to drive there. The sign with three grey strokes stays where it is.").all(&["deu_large_names"])
        .gives(&[R::Party(10), R::Gain(E::Approval, 3), R::Group(G::Civic, -6), R::Gain(E::EnergyCapacity, -3)]),
    focus("deu_plants_abroad", ECO, "A Plant on Every Continent", "globe", 150, "The car is drawn in Swabia and bolted together in Shanghai. The works council flies along to look.").all(&["deu_large_names"])
        .gives(&[R::Gain(E::Income, 10), R::Toward("CHN", 7), R::Toward("USA", 4), R::Group(G::Labour, -7)]),
    focus("deu_chancellor_trip", ECO, "Sixty Managers in One Aircraft", "airplane", 90, "The chancellor signs three contracts before lunch. Human rights are mentioned on the way to the airport.").all(&["deu_plants_abroad"])
        .gives(&[R::Gain(E::Cash, 30), R::Toward("CHN", 5), R::Group(G::Civic, -6), R::Trust(-5)]),
    focus("deu_apprentice", ECO, "The Apprentice's First File", "wrench", 120, "Three days at the bench and two at school. In three years nobody notices which hand holds the file.").all(&["deu_small_towns"])
        .gives(&[R::Skill(Good::Machinery, 5), R::Group(G::Labour, 5), R::Gain(E::Cash, -20)]),
    focus("deu_house_bank", ECO, "The Banker Who Knows the Dog", "bank", 130, "The savings bank lends because it has known the family for forty years. New rules want a number instead.").all(&["deu_small_towns"])
        .gives(&[R::Site("machine_works", P::Poorest, 30), R::Group(G::Farmers, 5), R::Region("europe", -2)]),
    focus("deu_five_axes", ECO, "Five Axes at Once", "gear", 170, "The machine cuts a turbine blade from one block. It is sold in forty countries, with a technician.").all(&["deu_apprentice", "deu_house_bank"])
        .gives(&[R::Method("machine_works", "Computer-controlled tools"), R::Gain(E::Income, 9), R::Gain(E::Prestige, 4), R::Group(G::Labour, -5)]),
    mission("deu_m_tools", ECO, "Machines for the World", "gear", "Machines make up a fifth of exports.").any(&["deu_large_names", "deu_small_towns"])
        .needs(&[C::Sells("machine_tools", 20)]).within(2600).gives(&[R::Gain(E::Income, 7), R::Skill(Good::Machinery, 3)]),
    focus("deu_service_van", ECO, "The Technician's Van", "truck", 120, "Others sell more new machines. Ours have run for thirty years, and somebody must bring the parts.").lost(&["deu_m_tools"])
        .gives(&[R::Site("offices", P::Usual, 25), R::Gain(E::Income, 5), R::Group(G::Labour, -4)]),
    mission("deu_m_robots", ECO, "Arms of Steel", "robot", "The country masters industrial robots.").all(&["deu_m_tools"])
        .needs(&[C::Tech("industrial_robotics")]).within(3600).gives(&[R::Gain(E::Production, 3), R::Gain(E::Prestige, 4)]),
    focus("deu_bought_robots", ECO, "Robots from Elsewhere", "package", 110, "They come from Japan in white crates. Somebody here writes what they should do.").lost(&["deu_m_robots"])
        .gives(&[R::Site("software_house", P::Usual, 25), R::Toward("JPN", 5), R::Gain(E::Cash, -25)]),
    mission("deu_m_chips", ECO, "Chips with the Right Accent", "cpu", "The country makes as many chips as it uses.").all(&["deu_m_robots"])
        .needs(&[C::Makes("chips", 100)]).within(4200).gives(&[R::Gain(E::Income, 9), R::Gain(E::Procurement, 5)]),
    focus("deu_pharmacy", ECO, "The Pharmacy of the World", "pill", 150, "It held that name before the first war. Two laboratories on the Rhine would like it back.").all(&["export_offensive"])
        .gives(&[R::Method("medicine_works", "Research medicines"), R::Site("medicine_works", P::Usual, 25), R::Gain(E::Income, -5), R::Group(G::Civic, -4)]),
    focus("deu_east_shop", WOR, "Trade Priority with China", "package", 170, "Expand exports to China, despite American concern over strategic dependence.").any(&["deu_surplus", "deu_ostpolitik", "deu_plants_abroad"]).not(&["deu_fewer_eggs"]).needs(&[C::Friend("CHN", 15)])
        .gives(&[R::Toward("CHN", 9), R::Toward("USA", -6), R::Gain(E::Income, 8), R::Group(G::Business, 5), R::Group(G::Security, -4), R::Gain(E::Procurement, -3)]),
    focus("deu_fewer_eggs", WOR, "Supply Chain Diversification", "arrows_left_right", 180, "Shift trade towards India and Japan to reduce dependence on China, at higher cost.").any(&["deu_surplus", "deu_east", "deu_five_axes"]).not(&["deu_east_shop"]).needs(&[C::Cold("CHN", 0)])
        .gives(&[R::Toward("IND", 7), R::Toward("JPN", 6), R::Toward("CHN", -5), R::Tech("strong_encryption"), R::Gain(E::Cash, -25), R::Gain(E::Procurement, 4), R::Group(G::Security, 8), R::Region("south_asia", 3)]),
    focus("deu_trains", ECO, "Railway Punctuality Plan", "train", 200, "Repair tracks and add capacity to reduce delays.").any(&["deu_solidarity", "deu_factory_four", "deu_five_axes"]).needs(&[C::Finished(20)])
        .gives(&[R::Project("rail_network"), R::Gain(E::Approval, 5), R::Gain(E::Cash, -40)]),
];

#[rustfmt::skip]
const ENERGY: &[NationalFocus] = &[
    focus("deu_2", ECO, "Energy Transition", "lightning", 180, "Subsidise wind power and grid expansion to replace fossil fuels, despite objections from industry.").not(&["deu_pipeline"])
        .gives(&[R::Law(S::GreenTransition), R::Tech("wind_farms"), R::Gain(E::EnergyCapacity, 6), R::Group(G::Civic, 7), R::Group(G::Business, -4)]).lean(6),
    focus("deu_pipeline", ECO, "Baltic Gas Pipeline", "drop", 160, "Build a direct gas link with Russia for cheaper supply, accepting dependence and unease in Europe.").not(&["deu_2"])
        .gives(&[R::Treaty("RUS", D::Investment, D::Energy), R::Spirit("deu_cheap_gas"), R::Toward("RUS", 8), R::Region("europe", -3), R::Trust(-4)]),
    focus("deu_roof_power", ECO, "Every Roof a Power Station", "leaf", 130, "A farmer covers the barn with panels and is paid for twenty years. The neighbours pay a little more.").all(&["deu_2"])
        .gives(&[R::Tech("cheap_solar"), R::Gain(E::EnergyCapacity, 4), R::Group(G::Farmers, 6), R::Gain(E::Income, -8), R::Group(G::Business, -4)]),
    focus("deu_sea_wind", ECO, "Masts beyond the Horizon", "wind", 180, "The islands did not want to see them. So they stand forty metres deep, and the cable is late.").all(&["deu_2"]).needs(&[C::Finished(10)])
        .gives(&[R::Site("wind_power", P::Coast, 40), R::Gain(E::EnergyCapacity, 5), R::Gain(E::Cash, -35)]),
    focus("deu_south_cable", ECO, "A Cable through Bavaria", "lightning", 190, "The wind blows in the north and the works stand in the south. Between them live people with petitions.").any(&["deu_sea_wind", "deu_roof_power"]).needs(&[C::Finished(13)])
        .gives(&[R::Project("power_spine"), R::Gain(E::Production, 2), R::Unrest(4), R::Gain(E::Cash, -35)]),
    focus("deu_hydrogen", ECO, "Steel without Coal", "flask", 210, "The furnace on the Ruhr runs on gas made from water and wind. It costs a third more and smells of nothing.").all(&["deu_south_cable"]).needs(&[C::Finished(17)])
        .gives(&[R::Tech("green_hydrogen"), R::Method("steelworks", "Electric arc furnaces"), R::World(4), R::Gain(E::Income, -10)]),
    focus("deu_gas_store", ECO, "Caverns under Lower Saxony", "drop", 120, "Gas for a winter lies in old salt. The key is held by the company that sells the gas.").all(&["deu_pipeline"])
        .gives(&[R::Gain(E::EnergyCapacity, 5), R::Toward("RUS", 4), R::Gain(E::InfluenceGain, -3), R::Group(G::Civic, -4)]),
    focus("deu_second_pipe", ECO, "The Second Pipe", "drop", 180, "It lies beside the first one. Warsaw and Kyiv call it by a name from 1939.").all(&["deu_gas_store"]).needs(&[C::Friend("RUS", 10), C::Finished(13)])
        .gives(&[R::Treaty("RUS", D::Trade, D::Energy), R::Gain(E::Income, 10), R::Region("europe", -4), R::Toward("USA", -8)]),
    focus("deu_old_friend_board", ECO, "A Chair at the Gas Company", "users", 80, "A former head of government joins the board of the supplier. He says it is about friendship.").all(&["deu_pipeline"])
        .gives(&[R::Toward("RUS", 8), R::Gain(E::EnergyCapacity, 3), R::Legitimacy(-5), R::Trust(-6)]),
    focus("deu_shut_valve", ECO, "The Pressure Falls", "warning", 60, "The supplier blames a turbine. Ministers advise shorter showers and buy gas wherever there is a ship.").any(&["deu_pipeline", "deu_gas_store"]).needs(&[C::Any(&[C::TensionAbove(45), C::EnergyBelow(95)])])
        .gives(&[R::Reserve("gas", 60), R::Toward("RUS", -12), R::Gain(E::EnergyCapacity, 3), R::Gain(E::Cash, -50)]),
    // The atom.
    focus("deu_atom_exit", ECO, "The Last Fuel Rod", "atom", 150, "Nineteen reactors, and a date for each. In the forest of Gorleben they have sung for it for twenty years.").all(&["energy_security"]).not(&["deu_atom_stays"])
        .gives(&[R::Group(G::Civic, 9), R::Trust(8), R::Party(6), R::Gain(E::EnergyCapacity, -7), R::Group(G::Business, -5)]),
    focus("deu_atom_stays", ECO, "Ten More Years of Steam", "atom", 130, "They are paid for and run day and night. The cooling towers stay on the postcards, for now.").all(&["energy_security"]).not(&["deu_atom_exit"])
        .gives(&[R::Gain(E::EnergyCapacity, 6), R::Gain(E::Income, 6), R::Group(G::Civic, -10), R::Unrest(5), R::Trust(-8)]),
    focus("deu_salt_mine", ECO, "Where to Put It", "lock", 160, "It must lie still for a million years. No district has volunteered for the first ten.").any(&["deu_atom_exit", "deu_atom_stays"])
        .gives(&[R::Legitimacy(5), R::Unrest(4), R::Gain(E::Cash, -20), R::Gain(E::Research, 2)]),
    focus("deu_last_pit", ECO, "Coal Mining Exit", "hard_hat", 170, "Close the remaining deep coal mines and support new energy industries.").any(&["deu_2", "deu_atom_stays"]).needs(&[C::Finished(18)])
        .gives(&[R::Law(S::GreenTransition), R::Group(G::Labour, -5), R::Group(G::Civic, 6), R::Tech("wind_farms"), R::Gain(E::Cash, -25)]),
    focus("deu_brown_coal", ECO, "The Village in the Way", "hard_hat", 140, "Brown coal lies under the church. The bells are moved first, and then the graves.").all(&["energy_security"])
        .gives(&[R::Site("coal_mine", P::Usual, 35), R::Gain(E::EnergyCapacity, 5), R::Group(G::Civic, -8), R::World(-2)]),
    focus("deu_warm_walls", ECO, "Wool in the Walls", "house", 130, "Forty million windows leak. Craftsmen are booked for a year and invoices bring a tax refund.").all(&["energy_security"])
        .gives(&[R::Site("construction", P::Usual, 30), R::Gain(E::EnergyCapacity, 4), R::Gain(E::Income, -6)]),
    focus("deu_eco_tax", ECO, "A Few Pfennigs per Litre", "gas_pump", 110, "Petrol becomes dearer and pensions cheaper. Drivers remember only the first half.").any(&["deu_2", "deu_warm_walls"])
        .gives(&[R::Gain(E::Income, 10), R::Gain(E::EnergyCapacity, 2), R::Gain(E::Approval, -5), R::Group(G::Farmers, -5)]),
    mission("deu_m_wind", ECO, "Wind for the Works", "wind", "Wind and solar parks employ thirty thousand people.").all(&["deu_2"])
        .needs(&[C::Runs("wind_power", 30)]).within(3000).gives(&[R::Gain(E::EnergyCapacity, 5), R::Gain(E::Prestige, 4)]),
    focus("deu_calm_days", ECO, "A Week without Wind", "wind", 110, "Grey sky, still air. Old gas stations are paid to wait for such days.").lost(&["deu_m_wind"])
        .gives(&[R::Site("gas_power", P::Usual, 30), R::Gain(E::EnergyCapacity, 3), R::Gain(E::Income, -5)]),
    focus("deu_storage", ECO, "National Power Storage", "lightning", 190, "Build large batteries and a stronger grid to balance changing wind and solar output.").any(&["deu_south_cable", "deu_second_pipe", "deu_m_wind"]).needs(&[C::Finished(18)])
        .gives(&[R::Tech("grid_batteries"), R::Project("power_spine"), R::Gain(E::EnergyCapacity, 6), R::Gain(E::Cash, -35)]),
];

#[rustfmt::skip]
const THE_EAST: &[NationalFocus] = &[
    focus("deu_beacons", SOC, "Beacons in the East", "lightbulb", 140, "Chips in Dresden, lenses in Jena, and a fast road between them. The villages look at the lights.").not(&["deu_every_village"])
        .gives(&[R::Spirit("deu_lighthouses"), R::Site("chip_works", P::Poorest, 30), R::Unrest(3), R::Gain(E::Cash, -25), R::Group(G::Professionals, 8), R::Gain(E::Research, 2)]),
    focus("deu_every_village", SOC, "A Bus to Every Village", "path", 130, "The same pharmacy, post and school for everybody, as the constitution half promises.").not(&["deu_beacons"])
        .gives(&[R::Spirit("deu_same_everywhere"), R::Unrest(-5), R::Gain(E::Administration, 2), R::Gain(E::Income, -6), R::Group(G::Business, -5)]),
    focus("deu_dresden", SOC, "Saxony's Clean Rooms", "cpu", 170, "Old engineers of the combine teach young ones in white suits. The river nearly reaches the door.").all(&["deu_beacons"])
        .gives(&[R::Factory(Good::Electronics), R::Tech("deep_submicron_chips"), R::Gain(E::Cash, -45)]),
    focus("deu_leipzig_cars", SOC, "Sports Cars from Leipzig", "car", 150, "Two car makers choose a field by the motorway. Forty thousand people apply for two thousand posts.").all(&["deu_beacons"])
        .gives(&[R::Site("car_works", P::Poorest, 35), R::Gain(E::PublicMood, 1), R::Group(G::Farmers, -5), R::Gain(E::Income, -4)]),
    focus("deu_empty_blocks", SOC, "Flats for Nobody", "buildings", 130, "One flat in six stands empty. The concrete slabs come down in the order in which they went up.").all(&["deu_every_village"])
        .gives(&[R::Gain(E::PublicMood, 1), R::Site("construction", P::Poorest, 25), R::Gain(E::Income, -5)]),
    focus("deu_young_doctor", SOC, "A Doctor for the Uckermark", "first_aid", 120, "The practice, the house and the garden cost nothing. So far one person has called, to ask about the train.").all(&["deu_every_village"])
        .gives(&[R::Site("hospital", P::Poorest, 25), R::Gain(E::Approval, 4), R::Gain(E::Cash, -20)]),
    focus("deu_blossoming", SOC, "Eastern Investment", "plant", 160, "Attract new industry to the eastern states, where unemployment has remained high since reunification.").all(&["social_contract"])
        .gives(&[R::Factory(Good::Electronics), R::Unrest(-5), R::Gain(E::PublicMood, 1), R::Gain(E::Cash, -20)]).lean(8),
    focus("deu_levy", SOC, "The Surcharge Stays", "receipt", 110, "It was brought in for one year. Everybody pays it, also in the east, though few in the west know that.").any(&["deu_beacons", "deu_every_village"])
        .gives(&[R::Gain(E::Income, 10), R::Gain(E::Approval, -4), R::Region("europe", 1)]),
    focus("deu_files", SOC, "A Hundred Kilometres of Files", "file_text", 120, "Everybody may read what the neighbour wrote about them. Some close the folder after the first page.").all(&["social_contract"])
        .gives(&[R::Legitimacy(7), R::Group(G::Civic, 5), R::Group(G::CivilService, -5), R::Unrest(2)]),
    focus("deu_boots", SOC, "Shaven Heads at the Petrol Station", "fist", 100, "They chase a man through a small town, and it makes the news in Africa. The state sends social workers and judges.").any(&["deu_files", "deu_every_village"]).needs(&[C::UnrestAbove(18)])
        .gives(&[R::Unrest(-8), R::World(2), R::Group(G::Security, -4), R::Gain(E::Cash, -15)]),
    focus("deu_women_west", SOC, "The Young Women Leave", "suitcase", 140, "They have better marks and take the train west. A crèche and a post would bring some back.").any(&["deu_beacons", "deu_young_doctor"])
        .gives(&[R::Law(S::FamilyLeave), R::Site("school", P::Poorest, 25), R::Group(G::Faith, -4), R::Gain(E::Income, -5)]),
    mission("deu_m_east", SOC, "Two Halves, One Mood", "users_four", "Unrest stays below ten and approval reaches sixty.").any(&["deu_blossoming", "deu_levy"])
        .needs(&[C::UnrestBelow(10), C::Approval(60)]).within(2600).gives(&[R::Gain(E::PublicMood, 1), R::Gain(E::Income, 6)]),
    focus("deu_wall_in_heads", SOC, "The Wall in the Heads", "house", 120, "Polls still show the old border to the metre. Schools exchange classes for a month.").lost(&["deu_m_east"])
        .gives(&[R::Unrest(-5), R::Gain(E::Administration, 3), R::Gain(E::Income, -5), R::Group(G::CivilService, -4)]),
    // Who belongs.
    focus("deu_new_germans", SOC, "Citizenship Reform", "key", 120, "Open naturalisation and work migration to long-term residents and their children.").all(&["social_contract"]).not(&["deu_leitkultur"])
        .gives(&[R::Law(S::OpenDoor), R::Gain(E::Income, 7), R::Group(G::Civic, 5), R::Group(G::Faith, -5), R::Party(-6)]).lean(4),
    focus("deu_leitkultur", SOC, "Integration Requirements", "house", 110, "Tie immigration to skills, language and civic knowledge, as conservatives demand.").all(&["social_contract"]).not(&["deu_new_germans"]) 
        .gives(&[R::Law(S::SkilledEntry), R::Group(G::Faith, 7), R::Group(G::Civic, -6), R::Party(6)]),
    focus("deu_schools", SOC, "Education Reform", "student", 140, "Raise teaching standards and widen access to higher education after poor test results.").any(&["deu_new_germans", "deu_leitkultur", "deu_blossoming"])
        .gives(&[R::Law(S::OpenUniversities), R::Gain(E::Research, 3), R::Gain(E::Cash, -25)]),
    focus("deu_welcome", SOC, "Open Reception of Refugees", "door_open", 160, "A state in the wider neighbourhood is in disorder. Admit those who flee it and pay for housing and language courses.").any(&["deu_new_germans", "deu_schools"]).not(&["deu_quota"]).needs(&[C::Troubled(&["SRB", "BIH", "IRQ", "SYR", "AFG"], 34)]) 
        .gives(&[R::World(3), R::Spirit("deu_arrivals"), R::Unrest(5), R::Party(-10)]),
    focus("deu_quota", SOC, "Refugee Quota", "barricade", 140, "A state in the wider neighbourhood is in disorder. Set an annual limit on asylum and tighten border controls.").any(&["deu_leitkultur", "deu_schools"]).not(&["deu_welcome"]).needs(&[C::Troubled(&["SRB", "BIH", "IRQ", "SYR", "AFG"], 34)]) 
        .gives(&[R::Law(S::ClosedBorders), R::Party(10), R::World(-3), R::Group(G::Civic, -6)]),
    // Who governs.
    focus("deu_grand_coalition", STA, "Grand Coalition", "handshake", 110, "Join the two largest parties in one government with a broad majority in parliament.").all(&["open_government"]).open(&[C::Elected]).not(&["deu_clear_colours"])
        .gives(&[R::Gain(E::LegislativeSupport, 8), R::Wing(Wing::Centre, 7), R::Legitimacy(3), R::Trust(10), R::Party(-10)]),
    focus("deu_clear_colours", STA, "Clear Party Alternatives", "flag", 90, "Sharpen the governing party's programme to win voters, giving up easy cross-party support.").all(&["open_government"]).open(&[C::Elected]).not(&["deu_grand_coalition"])
        .gives(&[R::Party(14), R::Wing(Wing::Reform, 5), R::Gain(E::LegislativeSupport, -4), R::Trust(-10)]),
    focus("deu_kept_word", STA, "Page by Page", "list", 110, "The contract hangs in the kitchen of the chancellery. Somebody crosses out a line each month.").all(&["open_government"]).needs(&[C::Any(&[C::Trust(65), C::Finished(12)])])
        .gives(&[R::Trust(10), R::Legitimacy(5), R::Gain(E::Influence, 20), R::Gain(E::Income, -5), R::Group(G::Business, -4)]),
    focus("deu_states", STA, "Federalism Reform", "map", 140, "Separate the powers and finances of the federal government and the sixteen states.").all(&["civil_service"])
        .gives(&[R::Gain(E::Administration, 5), R::Gain(E::Income, 5), R::Group(G::CivilService, -5)]),
    focus("deu_brake", STA, "Debt Brake", "vault", 130, "Write strict limits on new borrowing into the constitution, against the wishes of the unions.").any(&["deu_grand_coalition", "deu_states"]).needs(&[C::Any(&[C::DebtAbove(65), C::PriceCrash])])
        .gives(&[R::Spirit("deu_black_zero"), R::Group(G::Labour, -4), R::Trust(-3)]),
    focus("deu_dark_hour", STA, "Suspension of the Basic Law", "siren", 60, "Suspend constitutional rights to secure emergency rule, at a heavy cost to Germany's standing.").open(&[C::Unelected]) 
        .gives(&[R::Spirit("deu_drawer"), R::World(-10), R::Unrest(-5), R::Infamy(5)]).lean(-10),
    focus("deu_never_again", STA, "Return to the Basic Law", "scales", 90, "Restore constitutional rights and parliamentary government.").open(&[C::Unelected]) 
        .gives(&[R::Law(S::ParliamentaryRule), R::World(8), R::Gain(E::Approval, 8), R::Gain(E::Prestige, 5)]).lean(20),
];

#[rustfmt::skip]
const EUROPE_AND_THE_EURO: &[NationalFocus] = &[
    focus("deu_union", WOR, "Deeper European Union", "arrows_merge", 180, "Work with France towards closer economic union, accepting shared financial risks.").not(&["deu_paymaster"]).open(&[C::Org(OrgField::Economic)])
        .gives(&[R::Spirit("deu_union"), R::Toward("FRA", 10), R::Letter("deu_bailout", 2600), R::Gain(E::Income, -6)]).lean(5),
    focus("deu_paymaster", WOR, "Limits on EU Contributions", "hand_coins", 130, "Reduce German payments to common budgets, at the cost of goodwill among allies.").not(&["deu_union"])
        .gives(&[R::Gain(E::Income, 12), R::Cohesion(-8), R::Toward("FRA", -8), R::Gain(E::Approval, 3), R::Gain(E::Procurement, 3)]),
    focus("deu_one_bond", WOR, "One Bond for Eleven States", "receipt", 180, "Berlin and Lisbon borrow at one rate. Lisbon is pleased.").all(&["deu_union"]).needs(&[C::Finished(10)])
        .gives(&[R::Cohesion(14), R::Region("europe", 5), R::Gain(E::Income, -12), R::Party(-8)]),
    focus("deu_constitution", WOR, "A Preamble for Europe", "scroll", 170, "A convention argues about God and the milk quota. The text has four hundred pages.").all(&["deu_union"])
        .gives(&[R::Cohesion(10), R::Legitimacy(4), R::Toward("GBR", -6), R::Gain(E::Influence, -20)]),
    focus("deu_euro_army", WOR, "A Brigade with Two Languages", "shield_star", 150, "Orders are given in French on Mondays. In the canteen there is agreement on the cheese.").all(&["deu_union"])
        .gives(&[R::Toward("FRA", 8), R::Gain(E::Readiness, 6), R::Cohesion(6), R::Toward("USA", -5)]),
    focus("deu_core", WOR, "Six Who Go Ahead", "star", 210, "The founders go further and leave the door open. The others call it a door with a doorman.").all(&["deu_one_bond"]).any(&["deu_constitution", "deu_euro_army"]).needs(&[C::Finished(17)])
        .gives(&[R::Gain(E::Income, 11), R::Gain(E::InfluenceGain, 7), R::Cohesion(-7), R::Toward("POL", -6), R::Toward("GBR", -6)]),
    focus("deu_three_percent", WOR, "Three Percent", "percent", 130, "The pact allows three and not three point one. Ministers from the south are read the sentence aloud.").all(&["deu_paymaster"])
        .gives(&[R::Law(S::FixedAnchor), R::Gain(E::Income, 7), R::Gain(E::Prestige, 4), R::Region("europe", -4)]),
    focus("deu_own_desk", WOR, "A Desk of Our Own", "compass", 140, "The foreign office writes a paper on national interests. The word had not been used since 1949.").all(&["deu_paymaster"])
        .gives(&[R::Gain(E::InfluenceGain, 6), R::Party(8), R::Toward("FRA", -7), R::Cohesion(-5)]),
    focus("deu_old_mark", WOR, "The Mark in the Drawer", "coins", 160, "Thirteen thousand million marks are still at home in jars. Professors ask a court whether the new money is lawful.").all(&["deu_three_percent"]).needs(&[C::Finished(13)])
        .gives(&[R::Party(14), R::Gain(E::Income, 6), R::Cohesion(-10), R::Region("europe", -4)]),
    focus("deu_big_switzerland", WOR, "A Large Switzerland", "mountains", 210, "Rich, polite and busy. When a neighbour rings, somebody is always just leaving.").all(&["deu_own_desk"]).any(&["deu_old_mark", "deu_three_percent"]).needs(&[C::Finished(17)])
        .gives(&[R::Gain(E::Income, 14), R::Gain(E::PublicMood, 1), R::Gain(E::InfluenceGain, -6), R::Toward("FRA", -8), R::World(-3)]),
    focus("deu_3", WOR, "Heart of Europe", "flag", 140, "Strengthen ties with neighbours and allies to make Germany the centre of European cooperation.").all(&["foreign_service"]) 
        .gives(&[R::Cohesion(10), R::Region("europe", 4), R::Gain(E::Income, 6), R::Gain(E::Cash, -25)]).lean(12),
    focus("deu_east", WOR, "Eastern Partnership", "door_open", 150, "Expand trade and political ties with Poland, the Czech Republic and their neighbours.").all(&["deu_3"])
        .gives(&[R::Region("europe", 5), R::Foothold("POL", 12), R::Foothold("CZE", 12), R::Gain(E::Cash, -25)]),
    mission("deu_neighbours", WOR, "European Sphere", "users_four", "Hold two European states in the sphere.").all(&["deu_east"]).needs(&[C::Region("europe", 2)]).within(4000)
        .gives(&[R::Gain(E::InfluenceGain, 5), R::Factory(Good::Vehicles)]),
    focus("deu_asparagus", WOR, "Who Cuts the Asparagus?", "plant", 110, "Poles may come for three months. The fields ask for six, and the unions for none.").all(&["deu_east"])
        .gives(&[R::Foothold("POL", 9), R::Group(G::Farmers, 7), R::Group(G::Labour, -7)]),
    focus("deu_forced_labour", WOR, "Late Envelopes", "envelope", 130, "Firms and the state pay those who were made to work for them in the war. Many envelopes come back unopened.").all(&["foreign_service"])
        .gives(&[R::Foothold("POL", 8), R::Toward("USA", 7), R::World(4), R::Gain(E::Cash, -35)]),
    focus("deu_ostpolitik", WOR, "Change through Trade", "handshake", 140, "Offer trade agreements to Russia, China and India to build influence through commerce.").all(&["summit_circuit"]) 
        .gives(&[R::Offer("RUS", Pact::Trade), R::Offer("CHN", Pact::Trade), R::Offer("IND", Pact::Trade), R::Group(G::Security, -4)]).lean(5),
    focus("deu_council", WOR, "Security Council Seat Bid", "bank", 180, "Campaign with Japan and India for a permanent seat on the UN Security Council.").all(&["deu_ostpolitik"]) .needs(&[C::Prestige(45), C::InfamyBelow(15)])
        .gives(&[R::Gain(E::Prestige, 5), R::Gain(E::InfluenceGain, 5), R::Toward("JPN", 6), R::Toward("IND", 6), R::Foothold("POL", -8), R::Gain(E::Cash, -20)]),
    focus("deu_kyiv_visas", WOR, "Stamps in Kyiv", "door_open", 110, "The consulate is told to be generous. The queue goes round the block, and then the newspapers come.").all(&["deu_east"])
        .gives(&[R::Foothold("UKR", 12), R::Group(G::Civic, 4), R::Party(-8), R::Group(G::Security, -4)]),
    focus("deu_south_fire", WOR, "Holidays Cancelled in Athens", "warning", 70, "Markets ask one question, and seventeen ministers give answers until four in the morning.").any(&["deu_union", "deu_paymaster"]).needs(&[C::PriceCrash])
        .gives(&[R::Cohesion(8), R::Region("europe", 3), R::Gain(E::Cash, -55), R::Party(-6)]),
    mission("deu_m_friends", WOR, "Surrounded by Friends", "users_four", "Poland and France think highly of the country, and world tension stays below sixty-five.").all(&["deu_neighbours"])
        .needs(&[C::Friend("POL", 70), C::Friend("FRA", 75), C::TensionBelow(65)]).within(3200).gives(&[R::Gain(E::EnvoyEffect, 6), R::Gain(E::Income, 6)]),
    focus("deu_middle_age", STA, "National Cohesion Plan", "tree", 210, "Strengthen public institutions and present Germany as a reliable partner.").any(&["deu_east_shop", "deu_fewer_eggs", "deu_trains"]).needs(&[C::Finished(24)]) 
        .gives(&[R::World(4), R::Gain(E::Prestige, 5), R::Legitimacy(6), R::Unrest(-6), R::Gain(E::Cash, -25)]),
];

#[rustfmt::skip]
const FORCES_AND_RESPONSIBILITY: &[NationalFocus] = &[
    focus("deu_civil_power", ARM, "Civilian Power", "dove", 120, "Favour mediation, reconstruction and police missions, above all in the Balkans.").not(&["deu_turning"])
        .gives(&[R::Gain(E::EnvoyEffect, 10), R::Talks(F::Balkans, 14), R::Gain(E::Prestige, 4), R::Heat(F::Balkans, -10), R::Group(G::Security, -6)]).lean(14),
    focus("deu_turning", ARM, "Rearmament Programme", "shield_star", 180, "Fund a rapid expansion of the army, air force and arms industry in response to new threats.").not(&["deu_civil_power"]).needs(&[C::Any(&[C::TensionAbove(35), C::Hot(F::Balkans, 40), C::Finished(14)])])
        .gives(&[R::Gain(E::Army, 12), R::Gain(E::Air, 8), R::Factory(Good::Arms), R::Group(G::Civic, -6), R::Gain(E::Cash, -40)]),
    focus("deu_police_abroad", ARM, "Policemen in Kabul", "users", 130, "Forty officers teach recruits to fill in a report. Half of the recruits cannot write, so they start with that.").all(&["deu_civil_power"])
        .gives(&[R::World(5), R::Foothold("AFG", 8), R::Gain(E::Income, -5), R::Group(G::Security, -4)]),
    focus("deu_peace_corps", ARM, "Engineers Instead of Tanks", "wrench", 130, "They build a bridge, train the people who will mend it, and go home.").all(&["deu_civil_power"])
        .gives(&[R::Region("africa", 4), R::Heat(F::Balkans, -8), R::Gain(E::Army, -5), R::Gain(E::Cash, -20)]),
    focus("deu_atom_out", ARM, "The Bombs at Büchel", "dove", 160, "Nobody confirms that they are there. Parliament asks for them to be taken away.").any(&["deu_police_abroad", "deu_peace_corps"]).needs(&[C::Finished(13)])
        .gives(&[R::Gain(E::Tension, -5), R::Group(G::Civic, 9), R::Toward("USA", -12), R::Gain(E::Combat, -2)]),
    focus("deu_mediator", ARM, "The House on the Petersberg", "handshake", 200, "Four delegations and one hotel on a hill. The kitchen closes only when somebody signs.").all(&["deu_atom_out"]).needs(&[C::Finished(16)])
        .gives(&[R::Gain(E::EnvoySlots, 1), R::Gain(E::Prestige, 8), R::World(4), R::Gain(E::Army, -6), R::Gain(E::Cash, -20)]),
    focus("deu_hindu_kush", ARM, "Defended at the Hindu Kush", "mountains", 150, "A minister says the country is defended there too. The word war is avoided for eight years.").all(&["deu_turning"])
        .gives(&[R::Toward("USA", 12), R::Gain(E::Combat, 4), R::Party(-9), R::Gain(E::Income, -5), R::Trust(-6)]),
    focus("deu_special_fund", ARM, "A Hundred Thousand Million", "vault", 180, "The money has its own law and its own account. The helmets arrive after two years.").all(&["deu_turning"]).needs(&[C::Any(&[C::TensionAbove(50), C::Finished(12)])])
        .gives(&[R::Gain(E::Procurement, 8), R::Gain(E::Army, 8), R::Gain(E::Cash, -60), R::Group(G::Civic, -5)]),
    focus("deu_leopards", ARM, "Tanks for Friends", "truck", 150, "Everybody orders the same tank. The queue is long, and the list of who may stand in it is longer.").all(&["deu_turning"])
        .gives(&[R::Site("tank_works", P::Usual, 30), R::Gain(E::Income, 7), R::Infamy(4), R::Group(G::Civic, -6)]),
    focus("deu_first_army", ARM, "The Largest Army in Europe", "shield", 210, "The neighbours had feared it for a century. Now they ask when it will be ready.").all(&["deu_special_fund"]).any(&["deu_leopards", "deu_hindu_kush"]).needs(&[C::Finished(17)])
        .gives(&[R::Gain(E::Army, 14), R::Gain(E::Readiness, 10), R::Toward("RUS", -14), R::Gain(E::Income, -11), R::Gain(E::Tension, 4)]),
    // Who serves.
    focus("deu_citizens", ARM, "Citizens in Uniform", "users", 110, "Build a professional volunteer force trained in law, conscience and individual responsibility.").all(&["force_review"]).not(&["deu_keep_draft"])
        .gives(&[R::Law(S::VolunteerArmy), R::Gain(E::Readiness, 8), R::Commander, R::Gain(E::Income, -5), R::Gain(E::Army, -4)]),
    focus("deu_keep_draft", ARM, "Ten Months for Everybody", "users_four", 120, "Half of them serve in hospitals instead. The hospitals ask the minister never to end it.").all(&["force_review"]).not(&["deu_citizens"])
        .gives(&[R::Law(S::SelectiveService), R::Gain(E::Army, 7), R::Site("hospital", P::Usual, 15), R::Gain(E::Production, -2), R::Group(G::Professionals, -5), R::Legitimacy(5), R::Group(G::Security, 7)]),
    focus("deu_broken_kit", ARM, "Four of a Hundred Helicopters", "gear", 110, "That many fly this morning. The report is secret and in every newspaper.").any(&["deu_citizens", "deu_keep_draft"])
        .gives(&[R::Gain(E::Readiness, 10), R::Gain(E::Cash, -30), R::Gain(E::Prestige, -3)]),
    focus("deu_few_boats", ARM, "Silent Boats from Kiel", "anchor", 160, "They run on hydrogen and can lie still for three weeks. Two navies have asked for the price.").any(&["deu_citizens", "deu_keep_draft"])
        .gives(&[R::Site("shipyard", P::Coast, 30), R::Gain(E::Navy, 7), R::Infamy(3), R::Gain(E::Cash, -25)]),
    focus("deu_euro_jet", ARM, "Four Flags on One Fighter", "airplane", 170, "The wings come from one country and the delay from all four.").all(&["joint_command"])
        .gives(&[R::Site("aircraft_works", P::Usual, 30), R::Gain(E::Air, 7), R::Toward("GBR", 5), R::Gain(E::Cash, -40)]),
    focus("deu_hamburg_flat", ARM, "The Flat in Hamburg", "eye", 80, "Three students lived there and paid on time. The services ask why they did not ask each other.").all(&["listening_posts"]).needs(&[C::TensionAbove(35)])
        .gives(&[R::Service(B::CounterIntelligence, 12), R::Law(S::BulkCollection), R::Toward("USA", 6), R::Group(G::Civic, -9)]),
    focus("deu_own_ears", ARM, "Friends Do Not Listen", "ear", 120, "A telephone was tapped by an ally. The reply is a new building and a better cipher.").all(&["listening_posts"])
        .gives(&[R::Tech("strong_encryption"), R::Service(B::Signals, 8), R::Toward("USA", -7), R::Gain(E::Cash, -20)]),
    focus("deu_veto_vote", ARM, "No from the Market Square", "megaphone", 70, "Another war is prepared elsewhere. The chancellor says no before anybody has asked, two weeks before the vote.").all(&["force_review"]).needs(&[C::Any(&[C::TensionAbove(40), C::Hot(F::Gulf, 55)])])
        .gives(&[R::Party(16), R::Toward("FRA", 8), R::Toward("USA", -16), R::Gain(E::Tension, -2)]),
    focus("deu_shield_europe", ARM, "European Missile Defence", "shield_chevron", 200, "Build a layered air and missile defence for Germany and its allies.").any(&["deu_citizens", "deu_euro_jet", "deu_leopards"]).needs(&[C::Finished(20), C::Allies(2)])
        .gives(&[R::Tech("missile_defence"), R::Doctrine(Doctrine::Depth), R::Cohesion(8), R::Gain(E::Cash, -40)]),
    focus("deu_flood", ARM, "Sandbags on the Elbe", "waves", 70, "Soldiers stand in a chain with schoolchildren. Somebody in rubber boots wins an election.").any(&["deu_citizens", "deu_keep_draft"]).needs(&[C::Any(&[C::UnrestAbove(20), C::Finished(9)])])
        .gives(&[R::Unrest(-5), R::Group(G::Security, 6), R::Gain(E::Approval, 5), R::Gain(E::Cash, -30)]),
];

#[rustfmt::skip]
pub(super) const LARGE: FocusLarge = FocusLarge {
    country: "DEU",
    // Every focus of the earlier plan has a place in the arcs.
    without: &[],
    arcs: &[
        FocusArc { name: "Labour and Welfare", icon: "users", limb: ECO, focuses: LABOUR_AND_WELFARE, shared: &[
            at("growth_compact", ECO, &[], &["deu_1", "deu_solidarity"]),
        ] },
        FocusArc { name: "Cars and Machines", icon: "gear", limb: ECO, focuses: CARS_AND_MACHINES, shared: &[
            at("export_offensive", ECO, &[], &["deu_large_names", "deu_small_towns"]),
        ] },
        FocusArc { name: "Energy", icon: "lightning", limb: ECO, focuses: ENERGY, shared: &[
            at("energy_security", ECO, &[], &["deu_2", "deu_pipeline"]),
        ] },
        FocusArc { name: "The East and the Republic", icon: "house", limb: SOC, focuses: THE_EAST, shared: &[
            at("social_contract", SOC, &[], &[]), at("open_government", STA, &[], &[]), at("civil_service", STA, &[], &[]), at("harvest_guarantee", ECO, &[], &[]),
        ] },
        FocusArc { name: "Europe and the Euro", icon: "star", limb: WOR, focuses: EUROPE_AND_THE_EURO, shared: &[
            at("foreign_service", WOR, &[], &["deu_union", "deu_paymaster"]), at("summit_circuit", WOR, &["foreign_service"], &[]),
        ] },
        FocusArc { name: "Forces and Responsibility", icon: "shield", limb: ARM, focuses: FORCES_AND_RESPONSIBILITY, shared: &[
            at("force_review", ARM, &[], &["deu_civil_power", "deu_turning"]), at("joint_command", ARM, &["force_review"], &[]), at("listening_posts", STA, &[], &[]),
        ] },
    ],
};

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "DEU",
    motto: "A trading power that rebuilds from within",
    limbs: ["Industry and Energy", "Society and Reunification", "The Basic Law", "Europe and the World", "The Bundeswehr"],
    trunk: [
        local("Alliance for Jobs", "Bring employers, unions and ministers together to agree on wages, training and new jobs.", &[]),
        local("Diversified Energy Imports", "Widen gas and electricity imports and add underground storage to protect supply.", &[]),
        local("Livestock and Feed Standards", "Set stricter rules for animal feed and housing to rebuild trust in German food.", &[R::Group(G::Farmers, 4), R::Group(G::Civic, 4)]),
        local("Machinery Export Drive", "Support machine builders abroad with export credit and trade fairs.", &[R::Factory(Good::Machinery)]),
        local("Open Bundestag", "Open parliamentary sittings and records to the public in the renovated Reichstag building.", &[]),
        local("Shorter Official Forms", "Shorten official forms and approval procedures for citizens and firms.", &[]),
        local("Social Partnership", "Give unions and employers a regular voice in decisions on work and social insurance.", &[R::Group(G::Labour, 4), R::Group(G::Business, 3)]),
        local("Government Move to Berlin", "Complete the move of ministries and embassies from Bonn to the capital.", &[]),
        local("Reliable Partner Policy", "Build influence through steady multilateral diplomacy and close work with France.", &[R::Toward("FRA", 5)]),
        local("Secret Service Reform", "Modernise the Federal Intelligence Service within strict legal limits.", &[]),
        local("Parliament and Deployments", "Confirm that every foreign deployment of the armed forces needs a vote in the Bundestag.", &[R::Legitimacy(2)]),
        local("Deployable Brigades", "Reorganise units built for territorial defence so that they can serve on missions abroad.", &[]),
    ],
    late: super::late::DEU,
    // Everything of its own stands in the arcs.
    own: &[],
    spirits: &[
        spirit("deu_sick_man", "Structural Unemployment", "first_aid", "Four million people are looking for work.", &[(E::Income, -8), (E::PublicMood, -1)], End::Open).opening(),
        spirit("deu_jobs", "Employment Growth", "suitcase", "More people are in work, though many of the new jobs are poorly paid.", &[(E::Income, 14), (E::PublicMood, -1)], End::Years(12)),
        spirit("deu_cheap_gas", "Low-Cost Russian Gas", "gas_pump", "Cheap pipeline gas supports industry while relations with Russia remain good.", &[(E::Income, 10), (E::Production, 2)], End::While(C::Friend("RUS", 0))),
        spirit("deu_black_zero", "Balanced Budget Rule", "vault", "Strict budgets strengthen the public finances but hold back investment.", &[(E::Income, 10), (E::Production, -1)], End::Years(10)),
        spirit("deu_drawer", "Emergency Rule", "lock", "Suspended rights and wide surveillance weigh on public life.", &[(E::Covert, 12), (E::PublicMood, -2), (E::InfluenceGain, -5)], End::Rule),
        spirit("deu_union", "European Economic Union", "flag", "Closer economic integration makes trade across borders easier.", &[(E::Income, 8), (E::InfluenceGain, 4)], End::While(C::Org(OrgField::Economic))),
        spirit("deu_arrivals", "Large-Scale Refugee Arrivals", "suitcase", "New arrivals add to the workforce but strain housing and language courses.", &[(E::Production, 3), (E::PublicMood, -1)], End::Years(10)),
        spirit("deu_half_days", "Half Days", "clock", "Firms keep their people through a bad year, and the insurance pays.", &[(E::PublicMood, 1), (E::Income, -6)], End::Years(12)),
        spirit("deu_car_country", "A Country of Cars", "car", "One post in seven is said to hang on the car, and every minister repeats it.", &[(E::Income, 9), (E::Research, -2)], End::Years(12)).pulls(&[(Pull::Heavy, 250)]),
        spirit("deu_workshops", "Hidden Champions", "gear", "Small firms in small towns lead the world in things nobody has heard of.", &[(E::Research, 2), (E::Procurement, 3), (E::Income, -4)], End::Years(12)).pulls(&[(Pull::Learned, 150), (Pull::Poorer, 120)]),
        spirit("deu_lighthouses", "Lights in the East", "lightbulb", "A few cities of the east grow as fast as any in Europe.", &[(E::Production, 2), (E::PublicMood, -1)], End::Years(12)).pulls(&[(Pull::Learned, 200)]),
        spirit("deu_same_everywhere", "Equal Conditions of Life", "path", "The bus comes twice a day, with or without passengers.", &[(E::PublicMood, 1), (E::Income, -7)], End::Years(15)).pulls(&[(Pull::Poorer, 200), (Pull::Homes, 80)]),
    ],
    letters: &[
        letter("deu_monday", "Monday Demonstrations", "Weekly marches against the benefit reforms are growing in the eastern states.", &[
            ("Soften the reforms", &[R::Unrest(-5), R::Gain(E::Income, -4), R::Party(6)]),
            ("Defend the reforms unchanged", &[R::Gain(E::Income, 7), R::Group(G::Business, 7), R::Unrest(5), R::Party(-12)]),
        ]),
        letter("deu_bailout", "Partner State Debt Crisis", "A southern partner can no longer finance its pensions and has asked Berlin for help.", &[
            ("Lend, with reform conditions", &[R::Gain(E::Cash, -45), R::Cohesion(10), R::Region("europe", 3), R::Party(-8)]),
            ("Refuse a bailout", &[R::Cohesion(-12), R::Region("europe", -3), R::Party(8)]),
        ]),
    ],
};
