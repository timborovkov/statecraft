//! China. Background: rapid growth on a poor average, a large state sector being cut back,
//! an inland far behind the coast, entry to the world trade system under negotiation, a
//! single ruling party and an open dispute across the Taiwan Strait.
//!
//! A large tree in six arcs. Its opening question is how far the market may go; the answer
//! decides which half of the later work is there at all. Targets of the state plan, a system
//! that every planned economy shares, open and close some of its focuses.
//!
//! Waiting for the goods of #87 and the know-how of #88: chip equipment, advanced chips, phones
//! and batteries as goods of their own. Until then machine tools stand for the tools of chip
//! works, and electronics for phones.
use super::super::{FocusArc, FocusLarge};
use super::frames::at;
use super::short::*;

#[rustfmt::skip]
const STATE_AND_MARKET: &[NationalFocus] = &[
    focus("chn_market_first", ECO, "Let the Market Decide", "storefront", 90, "Prices and owners settle what is made. Offices that set quotas lose their purpose.").not(&["chn_plan_first"])
        .gives(&[R::Spirit("chn_open_road"), R::Wing(Wing::Reform, 9), R::Group(G::Labour, -5), R::Loyalty(-3)]),
    focus("chn_plan_first", ECO, "Let the Plan Decide", "list", 90, "The state keeps the last word on steel, power, banks and rails. Private firms fill the gaps.").not(&["chn_market_first"])
        .gives(&[R::Spirit("chn_guided_road"), R::Wing(Wing::OldGuard, 9), R::Group(G::Business, -6), R::World(-2)]),
    // The road of the market.
    focus("chn_small_sold", ECO, "Sell the Small Factories", "hand_coins", 120, "County factories go to managers and buyers. Many close within the year.").all(&["chn_market_first"])
        .gives(&[R::Investors("household_works", 15), R::Gain(E::Income, 6), R::Group(G::Labour, -7), R::Unrest(4)]),
    focus("chn_private", ECO, "Entrepreneurs in the Party", "handshake", 150, "Owners of private firms may join the Party. Old members ask what it is for.").all(&["chn_small_sold"])
        .gives(&[R::Spirit("chn_founders"), R::Group(G::Business, 9), R::Wing(Wing::Reform, 5), R::Loyalty(-6)]),
    focus("chn_property", ECO, "A Law on Property", "gavel", 150, "Courts protect what people own, even from the county that wants the land.").all(&["chn_private"])
        .gives(&[R::Law(S::LimitedReview), R::Group(G::Professionals, 6), R::Gain(E::Administration, -3), R::Investors("offices", 10)]),
    focus("chn_banks_say_no", ECO, "Banks That May Say No", "vault", 160, "Loans go to firms that can repay them. State works that lived on credit have to close.").all(&["chn_small_sold"])
        .gives(&[R::Law(S::IndependentBank), R::Gain(E::Income, 7), R::Group(G::Labour, -5), R::Letter("chn_empty_works", 200)]),
    focus("chn_exchanges", ECO, "Savings on the Exchange", "chart_line_up", 140, "Families buy shares with the money they kept for old age.").all(&["chn_banks_say_no"]).needs(&[C::Finished(8)])
        .gives(&[R::Gain(E::Income, 9), R::Group(G::Business, 5), R::Unrest(3), R::Letter("chn_share_fever", 400)]),
    focus("chn_bargain", ECO, "Unions That Bargain", "users_four", 150, "Workers elect who speaks for them. Orders move to countries where nobody does.").all(&["chn_private"]).not(&["chn_quiet_floor"])
        .gives(&[R::Law(S::FreeUnions), R::Group(G::Labour, 10), R::Gain(E::PublicMood, 1), R::Gain(E::Income, -7)]),
    focus("chn_quiet_floor", ECO, "No Strikes in the Zones", "prohibit", 110, "Buyers abroad are promised calm. Those who organise are sent home.").all(&["chn_private"]).not(&["chn_bargain"])
        .gives(&[R::Law(S::UnionsBanned), R::Gain(E::Income, 8), R::Group(G::Labour, -9), R::World(-2)]),
    focus("chn_advice", ECO, "The Plan Becomes Advice", "door_open", 210, "Figures for five years are still printed. Nobody is punished for them any more.").any(&["chn_bargain", "chn_quiet_floor"]).needs(&[C::Finished(18)])
        .gives(&[R::Law(S::SocialMarket), R::Gain(E::Income, 12), R::Gain(E::Administration, -5), R::Wing(Wing::Reform, 8), R::Loyalty(-6)]),
    // The road of the plan.
    focus("chn_champions", ECO, "Keep the Largest", "buildings", 140, "Some hundred state groups get the best loans. The rest are merged or shut.").all(&["chn_plan_first"])
        .gives(&[R::Site("steelworks", P::Usual, 25), R::Loyalty(5), R::Group(G::Labour, -5), R::Gain(E::Income, -3)]),
    focus("chn_one_owner", ECO, "One Owner for State Firms", "crown_simple", 130, "One office appoints the managers and collects the profits. It answers to the Party alone.").all(&["chn_champions"])
        .gives(&[R::Gain(E::Income, 8), R::Loyalty(6), R::Group(G::Business, -6), R::Gain(E::Approval, -2)]),
    focus("chn_directed_credit", ECO, "Credit by Instruction", "bank", 130, "The banks lend where the plan points. Whether it comes back is a question for later.").all(&["chn_champions"])
        .gives(&[R::Law(S::TreasuryBank), R::Gain(E::Production, 4), R::Letter("chn_bad_loans", 700), R::Group(G::Business, -3)]),
    focus("chn_furnaces", ECO, "Furnaces for Every Province", "fire", 160, "Each governor wants a steel town. The smoke crosses three of them.").all(&["chn_directed_credit", "energy_security"])
        .gives(&[R::Site("steelworks", P::Usual, 40), R::Site("cement_works", P::Usual, 20), R::Group(G::Labour, 6), R::Gain(E::PublicMood, -1)]),
    focus("chn_plan_heroes", ECO, "Heroes of the Plan", "medal", 90, "The factories that met the target are shown to the country. The others are named too.").all(&["chn_champions"]).needs(&[C::Any(&[C::Met(StateAim::Industry, 1), C::Met(StateAim::Supply, 1)])])
        .gives(&[R::Gain(E::Production, 3), R::Gain(E::Prestige, 4), R::Group(G::Professionals, -5)]),
    focus("chn_cells", ECO, "Party Cells in Private Firms", "eye", 120, "A secretary sits in on the board. Foreign partners learn to smile at them.").all(&["chn_discipline"]).any(&["chn_one_owner", "chn_plan_heroes"]).needs(&[C::Finished(9)])
        .gives(&[R::Loyalty(8), R::Gain(E::Covert, 5), R::Group(G::Business, -8), R::World(-2)]),
    focus("chn_heights", ECO, "The Commanding Heights", "castle_turret", 210, "Power, oil, banks, rails and telephones stay with the state for good.").all(&["chn_one_owner", "chn_directed_credit"]).needs(&[C::Finished(18)])
        .gives(&[R::Law(S::StateMonopoly), R::Gain(E::Production, 5), R::Gain(E::Procurement, 5), R::Group(G::Business, -9), R::Wing(Wing::OldGuard, 6)]),
    // Either road.
    focus("chn_laid_off", ECO, "Pay for the Laid-Off", "hand_heart", 100, "Millions who lost a post for life get a small sum each month.").any(&["chn_small_sold", "chn_champions"])
        .gives(&[R::EndSpirit("chn_layoffs"), R::Unrest(-5), R::Group(G::Labour, 6), R::Gain(E::Cash, -30)]),
    focus("chn_ghost_towers", ECO, "Property Debt Limits", "house", 180, "Builders may borrow less. Half-finished towers stand at the edge of every city.").all(&["chn_laid_off"]).not(&["chn_build_on"]).needs(&[C::Any(&[C::PriceCrash, C::Finished(17)])])
        .gives(&[R::Gain(E::Income, -6), R::Legitimacy(5), R::Group(G::Business, -7), R::Group(G::Labour, -4)]),
    focus("chn_build_on", ECO, "Construction Stimulus", "wrench", 160, "More roads, more towers, more work. The debt is moved to companies nobody has heard of.").all(&["chn_laid_off"]).not(&["chn_ghost_towers"]).needs(&[C::Finished(17)])
        .gives(&[R::Site("cement_works", P::Usual, 30), R::Gain(E::Cash, -30), R::Group(G::Labour, 6), R::Gain(E::Approval, 4), R::Spirit("chn_concrete")]),
    focus("chn_clean_books", ECO, "Clean the Banks", "receipt", 150, "Loans that will never be paid go to four offices that exist to forget them.").any(&["chn_banks_say_no", "chn_directed_credit"]).needs(&[C::Any(&[C::DebtAbove(60), C::PriceCrash, C::Finished(12)])])
        .gives(&[R::Gain(E::Cash, -45), R::Gain(E::Income, 10), R::Gain(E::Approval, -3)]),
];

#[rustfmt::skip]
const COAST_AND_INTERIOR: &[NationalFocus] = &[
    focus("chn_coast", ECO, "Coastal Export Zones", "sailboat", 110, "The coast grows first. The rest of the country sends its young people there.").not(&["chn_2"])
        .gives(&[R::Spirit("chn_sea_wind"), R::Site("textile_mill", P::Coast, 25), R::Site("port", P::Coast, 15), R::Gain(E::Income, 6), R::Unrest(4), R::Group(G::Farmers, -4)]),
    focus("chn_2", ECO, "Western Development", "mountains", 130, "Money that the coast earned builds roads, dams and schools in the poor provinces.").not(&["chn_coast"])
        .gives(&[R::Spirit("chn_go_west"), R::Site("haulage", P::Poorest, 25), R::Site("school", P::Poorest, 15), R::Group(G::Farmers, 5), R::Gain(E::Income, -6), R::Group(G::Business, -4)]).lean(6),
    // The coast.
    focus("chn_deep_ports", ECO, "Deep-Water Ports", "anchor", 160, "Berths for the largest ships. Fishing villages make room.").all(&["chn_coast"])
        .gives(&[R::Tech("container_logistics"), R::Project("great_port"), R::Gain(E::Cash, -20), R::Unrest(2)]),
    focus("chn_new_year_trains", ECO, "Trains for the New Year", "train", 120, "Once a year everybody goes home at the same time, standing if need be.").all(&["chn_coast"])
        .gives(&[R::Site("haulage", P::Coast, 25), R::Gain(E::Approval, 4), R::Gain(E::Cash, -18)]),
    focus("chn_delta", ECO, "The River Delta Grows Together", "buildings", 170, "Nine cities share one airport plan, one water supply and one haze.").any(&["chn_deep_ports", "chn_new_year_trains"]).needs(&[C::Finished(7)])
        .gives(&[R::Site("housing_estate", P::Coast, 25), R::Gain(E::Income, 11), R::Group(G::Farmers, -7), R::Gain(E::PublicMood, -1)]),
    focus("chn_moving_inland", ECO, "Factories Move Inland", "truck", 180, "Wages on the coast have doubled. The looms follow the river upstream.").any(&["chn_delta", "chn_township_works"]).needs(&[C::Any(&[C::Met(StateAim::Trade, 1), C::Finished(17)])])
        .gives(&[R::Site("household_works", P::Poorest, 30), R::Site("textile_mill", P::Poorest, 20), R::Unrest(-5), R::Gain(E::Income, -5)]),
    // The interior.
    focus("chn_west_road", ECO, "Rails across the Desert", "path", 150, "Single tracks through empty land. They pay only if somebody moves there.").all(&["chn_2"])
        .gives(&[R::Tech("trunk_routes"), R::Site("haulage", P::Poorest, 30), R::Gain(E::Cash, -22)]),
    focus("chn_west_gas", ECO, "Gas from the Far West", "gas_pump", 150, "A pipe of four thousand kilometres. The heat goes to the coast, the holes stay in the west.").all(&["chn_2"])
        .gives(&[R::Site("gas_field", P::Usual, 30), R::Gain(E::EnergyCapacity, 4), R::Unrest(3), R::Gain(E::Cash, -15)]),
    focus("chn_two_tongues", SOC, "Schools in Two Languages", "book", 130, "Children of the border regions learn in their own language as well.").any(&["chn_west_road", "chn_west_gas"]).not(&["chn_settlers"])
        .gives(&[R::Unrest(-6), R::Region("eurasia", 3), R::Loyalty(-5), R::Gain(E::Cash, -8)]),
    focus("chn_settlers", STA, "Settlers and Garrisons", "barricade", 110, "Farms of the army and new towns fill the border regions. Those who lived there object.").any(&["chn_west_road", "chn_west_gas"]).not(&["chn_two_tongues"])
        .gives(&[R::Law(S::Gendarmerie), R::Loyalty(7), R::Unrest(5), R::World(-4)]),
    focus("chn_rust", ECO, "Work for the Old North-East", "gear_six", 160, "The first steel towns of the republic get new lines, or at least a new purpose.").all(&["chn_2"]).needs(&[C::Finished(6)])
        .gives(&[R::Method("machine_works", "Series production"), R::Group(G::Labour, 7), R::Gain(E::Cash, -30)]),
    focus("chn_inner_cities", ECO, "Cities of the Interior", "map_pin", 190, "Six cities far from the sea grow to ten million each.").any(&["chn_rust", "chn_west_road"]).needs(&[C::Any(&[C::Met(StateAim::Interior, 1), C::Finished(17)])])
        .gives(&[R::Site("housing_estate", P::Poorest, 30), R::Site("offices", P::Poorest, 20), R::Unrest(-6), R::Gain(E::Income, -8), R::Legitimacy(4)]),
    // Power, water and air.
    focus("chn_dams", ECO, "Yangtze Dam", "waves", 180, "Complete the great dam for power and flood control. More than a million people have to move.").all(&["energy_security"])
        .gives(&[R::Site("hydro_power", P::Usual, 40), R::Unrest(4), R::Group(G::Farmers, -5)]).lean(5),
    focus("chn_safe_pits", ECO, "Close the Deadly Pits", "hard_hat", 130, "Thousands of village mines shut. The accidents fall, and so does the coal.").all(&["energy_security"]).not(&["chn_coal_rush"])
        .gives(&[R::Method("coal_mine", "Mechanised mining"), R::Group(G::Labour, 7), R::Gain(E::EnergyCapacity, -3), R::Unrest(-2)]),
    focus("chn_coal_rush", ECO, "Coal at Any Price", "fire", 100, "Whoever digs may sell. The lights stay on and the funerals are kept quiet.").all(&["energy_security"]).not(&["chn_safe_pits"])
        .gives(&[R::Site("coal_mine", P::Usual, 35), R::Gain(E::EnergyCapacity, 6), R::Group(G::Labour, -7), R::Gain(E::Approval, -3)]),
    focus("chn_south_water", ECO, "Water from the South", "drop", 200, "Canals carry the great river to the dry north. A lake rises over old towns.").all(&["chn_dams"]).needs(&[C::Finished(9)])
        .gives(&[R::Gain(E::FoodCapacity, 6), R::Gain(E::Cash, -40), R::Group(G::Farmers, -4), R::Gain(E::Prestige, 3)]),
    focus("chn_fast_rails", ECO, "High-Speed Railways", "train", 200, "Lines on stilts between the major cities. The slow trains lose their platforms.").any(&["chn_delta", "chn_west_road"]).needs(&[C::Finished(10)])
        .gives(&[R::Tech("high_speed_rail"), R::Project("rail_network"), R::Gain(E::Prestige, 3), R::Gain(E::Cash, -45)]).lean(6),
    focus("chn_blue_sky", ECO, "Air Pollution Controls", "leaf", 180, "Limit what the chimneys may release. Some of them stop for good.").any(&["chn_dams", "chn_safe_pits", "chn_coal_rush"]).needs(&[C::Finished(13)])
        .gives(&[R::Law(S::CleanAir), R::Tech("clean_production"), R::Gain(E::PublicMood, 1), R::Group(G::Labour, -5), R::Gain(E::Production, -2)]),
    focus("chn_plateau_wind", ECO, "Wind and Sun on the Plateau", "wind", 180, "Empty land has one harvest nobody took in. The wires to the cities cost more than the masts.").all(&["chn_blue_sky"]).needs(&[C::Finished(16)])
        .gives(&[R::Tech("wind_farms"), R::Tech("cheap_solar"), R::Site("wind_power", P::Poorest, 25), R::Gain(E::Cash, -35)]),
    // A chain about the provinces that fell behind.
    mission("chn_m_roads", ECO, "Lorries Everywhere", "truck", "Railways and haulage employ thirteen million people.").any(&["chn_coast", "chn_2"])
        .needs(&[C::Runs("haulage", 13_000)]).within(2200).gives(&[R::Gain(E::Income, 6), R::Site("haulage", P::Poorest, 15)]),
    focus("chn_mule_tracks", ECO, "County Roads First", "path", 120, "The great network came too late. Gravel and small bridges reach the markets anyway.").lost(&["chn_m_roads"])
        .gives(&[R::Group(G::Farmers, 6), R::Site("haulage", P::Poorest, 15), R::Gain(E::Cash, -15)]),
    mission("chn_m_level", ECO, "The Gap Narrows", "scales", "Meet a target for the poorer provinces in a state plan.").any(&["chn_m_roads", "chn_mule_tracks"])
        .needs(&[C::Met(StateAim::Interior, 1)]).gives(&[R::Legitimacy(6), R::Unrest(-5), R::Group(G::Farmers, 6)]),
    mission("chn_m_calm", ECO, "One Country", "flag", "Keep the provinces calm and the public content.").all(&["chn_m_level"])
        .needs(&[C::UnrestBelow(15), C::Approval(60)]).gives(&[R::Gain(E::PublicMood, 2), R::Gain(E::Prestige, 6)]),
];

#[rustfmt::skip]
const WORKSHOP_TO_INVENTOR: &[NationalFocus] = &[
    focus("chn_zones", ECO, "Special Zones for Electronics", "circuitry", 90, "Two stretches of the coast get power, dormitories and few questions.")
        .gives(&[R::Site("electronics_works", P::Coast, 25), R::Group(G::Business, 5), R::Group(G::Labour, -4)]),
    focus("chn_joint", ECO, "Joint Ventures", "handshake", 130, "Foreign plants need a partner here, and the partner looks over their shoulder.").all(&["chn_zones"]).not(&["chn_assembly"])
        .gives(&[R::Spirit("chn_learning"), R::Investors("electronics_works", 20), R::Gain(E::Research, 4), R::Skill(Good::Electronics, 3), R::World(-2)]),
    focus("chn_assembly", ECO, "Open Assembly", "package", 100, "Parts come in, boxes go out. Nobody asks who owns the design.").all(&["chn_zones"]).not(&["chn_joint"])
        .gives(&[R::Spirit("chn_assemblers"), R::Site("electronics_works", P::Coast, 35), R::Site("computer_works", P::Coast, 25), R::Gain(E::Income, 8), R::Gain(E::Research, -3), R::Group(G::Labour, -5)]),
    // Learning.
    focus("chn_engineers", ECO, "Engineers Come Home", "graduation", 130, "Those who studied abroad are offered a laboratory and a flat. Their colleagues have neither.").all(&["chn_joint"])
        .gives(&[R::Research(160), R::Gain(E::Research, 4), R::Gain(E::Cash, -18), R::Group(G::CivilService, -4)]),
    focus("chn_labs", ECO, "The Partner's Laboratory", "microscope", 160, "Finer circuits are drawn here, with a visitor's badge and a good memory.").all(&["chn_engineers"]).needs(&[C::Finished(7)])
        .gives(&[R::Tech("deep_submicron_chips"), R::Site("chip_works", P::Coast, 30), R::Toward("USA", -4), R::Gain(E::Cash, -20)]),
    focus("chn_chip_fund", ECO, "A Fund for Chips", "vault", 170, "The state backs ten chip works and expects nine to fail.").all(&["chn_labs"]).any(&["chn_banks_say_no", "chn_directed_credit"]).needs(&[C::Any(&[C::Met(StateAim::Science, 1), C::Finished(13)])])
        .gives(&[R::Site("chip_works", P::Coast, 60), R::Skill(Good::Electronics, 4), R::Gain(E::Cash, -45), R::Toward("USA", -4)]),
    // Copying and selling.
    focus("chn_copies", ECO, "The Street of Copies", "stack", 100, "A new model is on the stalls within a month, with one letter changed.").all(&["chn_assembly"])
        .gives(&[R::Site("appliance_works", P::Coast, 25), R::Gain(E::Income, 7), R::World(-4), R::Toward("USA", -5)]),
    focus("chn_dormitories", ECO, "Cities behind Factory Gates", "house", 130, "A hundred thousand people work, eat and sleep behind one fence.").all(&["chn_assembly", "chn_household"])
        .gives(&[R::Site("electronics_works", P::Coast, 40), R::Gain(E::Income, 9), R::Group(G::Labour, -8), R::Unrest(3)]),
    focus("chn_own_brand", ECO, "A Name on the Box", "seal", 170, "The assembler starts to sell under its own name. Its customers become its rivals.").any(&["chn_copies", "chn_dormitories"]).needs(&[C::Finished(12)])
        .gives(&[R::Skill(Good::Electronics, 5), R::Gain(E::Prestige, 4), R::Gain(E::Research, 3), R::Gain(E::Cash, -20), R::Toward("JPN", -4)]),
    // Ores.
    focus("chn_rare_cheap", ECO, "Cheap Ores for All", "swap", 80, "Other metals leave at a price no foreign mine can meet. The villages keep the acid.").any(&["chn_joint", "chn_assembly"]).not(&["chn_rare_quota", "chn_rare_refine"])
        .gives(&[R::Site("metal_mine", P::Usual, 30), R::World(1), R::Gain(E::Income, 4), R::Group(G::Farmers, -7), R::Gain(E::PublicMood, -1)]),
    focus("chn_rare_quota", ECO, "Export Quotas on Metals", "lock", 90, "What the world needs is sold by the licence. Buyers begin to look elsewhere.").any(&["chn_joint", "chn_assembly"]).not(&["chn_rare_cheap", "chn_rare_refine"])
        .gives(&[R::Duty("rare_metals", 0, 25), R::Gain(E::Income, 6), R::Gain(E::InfluenceGain, 6), R::Toward("JPN", -7), R::World(-3)]),
    focus("chn_rare_refine", ECO, "Refine It at Home", "flask", 170, "Metals leave as powder and magnets, not as ore. It takes years and stains two rivers.").any(&["chn_joint", "chn_assembly"]).not(&["chn_rare_cheap", "chn_rare_quota"])
        .gives(&[R::Site("chemical_works", P::Poorest, 35), R::Skill(Good::Metals, 5), R::Gain(E::Cash, -25), R::Group(G::Farmers, -4)]),
    focus("chn_software_parks", ECO, "Software Parks", "terminal", 140, "Glass buildings by a lake. The young ones never see the lake.").any(&["chn_engineers", "chn_own_brand"])
        .gives(&[R::Site("software_house", P::Coast, 30), R::Tech("broadband_networks"), R::Group(G::Professionals, 5), R::Gain(E::Cash, -20)]),
    focus("chn_made_here", ECO, "Domestic Technology Plan", "cpu", 210, "Money for own designs in computing and electric cars, and a list of imports to end.").any(&["chn_chip_fund", "chn_own_brand"]).needs(&[C::Finished(16)])
        .gives(&[R::Tech("many_core_processors"), R::Gain(E::Research, 6), R::Toward("USA", -7), R::Toward("DEU", -4), R::Gain(E::Cash, -30)]),
    focus("chn_electric_streets", ECO, "Urban Electric Transport", "engine", 190, "Buses first, then scooters, then cars. The petrol stations close one by one.").all(&["chn_made_here"]).needs(&[C::Finished(20)])
        .gives(&[R::Tech("electric_vehicles"), R::Site("car_works", P::Usual, 40), R::Gain(E::Approval, 4), R::Gain(E::Cash, -30)]),
    // If somebody closes the door.
    focus("chn_closed_doors", ECO, "Closed Doors", "x_circle", 60, "The machines are paid for and do not arrive. The works stand half empty.").any(&["chn_joint", "chn_assembly"]).needs(&[C::Refused(Good::Electronics)])
        .gives(&[R::Reserve("chips", 60), R::Wing(Wing::OldGuard, 5), R::Gain(E::Cash, -20)]),
    focus("chn_own_tools", ECO, "Tools of Our Own", "hammer", 220, "Twenty years of other people's work in five, if it can be done at all.").all(&["chn_closed_doors"]).not(&["chn_price_of_peace"])
        .gives(&[R::Site("machine_works", P::Usual, 50), R::Tech("deep_submicron_chips"), R::Skill(Good::Machinery, 6), R::Gain(E::Cash, -60), R::Gain(E::Income, -6)]),
    focus("chn_price_of_peace", WOR, "A Deal at a Price", "signature", 100, "The machines come back, with inspectors and a promise about the strait.").all(&["chn_closed_doors"]).not(&["chn_own_tools"])
        .gives(&[R::World(5), R::Toward("USA", 12), R::Heat(F::Taiwan, -8), R::Loyalty(-8), R::Wing(Wing::Reform, 5)]),
    // Where it ends.
    focus("chn_robots", ECO, "Robots for Missing Hands", "robot", 200, "There are fewer young people each year. The lines run in the dark.").any(&["chn_chip_fund", "chn_made_here", "chn_urban_nation"]).not(&["chn_stay_workshop"]).needs(&[C::Finished(18)])
        .gives(&[R::Tech("industrial_robotics"), R::Gain(E::Production, 6), R::Gain(E::Research, 3), R::Skill(Good::Machinery, 5), R::Group(G::Labour, -9), R::Gain(E::Cash, -20)]),
    focus("chn_stay_workshop", ECO, "Stay the World's Workshop", "factory", 150, "Low wages, long hours, full ships. It works for as long as there are hands.").any(&["chn_own_brand", "chn_dormitories", "chn_quiet_floor"]).not(&["chn_robots"]).needs(&[C::Finished(15)])
        .gives(&[R::Site("household_works", P::Coast, 40), R::Gain(E::Income, 10), R::Gain(E::Research, -5), R::Gain(E::PublicMood, -1)]),
    // The chain "Made Here".
    mission("chn_m_phones", ECO, "Phones for the World", "device_mobile", "Electronics make up at least a tenth of all sales abroad.").any(&["chn_joint", "chn_assembly"])
        .needs(&[C::Sells("electronics", 10)]).within(2500).gives(&[R::Gain(E::Income, 7), R::Gain(E::Prestige, 3)]),
    focus("chn_radios", ECO, "Televisions for the Villages", "television", 110, "The world did not wait. There are eight hundred million customers at home.").lost(&["chn_m_phones"])
        .gives(&[R::Group(G::Farmers, 6), R::Site("electronics_works", P::Poorest, 25), R::Gain(E::Cash, -15)]),
    mission("chn_m_half", ECO, "Half of Our Own Chips", "cpu", "Works at home make half of the chips the country uses.").any(&["chn_m_phones", "chn_radios"])
        .needs(&[C::Makes("chips", 50)]).within(4000).gives(&[R::Gain(E::Research, 5), R::Gain(E::Income, 8)]),
    focus("chn_buy_best", ECO, "Buy the Best Abroad", "storefront", 120, "The chips at home were neither good nor cheap. Contracts and full stores have to do.").lost(&["chn_m_half"])
        .gives(&[R::Reserve("chips", 90), R::World(3), R::Gain(E::Income, -6), R::Group(G::Professionals, -4)]),
    mission("chn_m_plant", ECO, "A Plant without Visitors", "factory", "Master fine circuits and employ 150,000 people in chip works.").any(&["chn_m_half", "chn_buy_best"])
        .needs(&[C::Tech("deep_submicron_chips"), C::Runs("chip_works", 150)]).gives(&[R::Skill(Good::Electronics, 6), R::Gain(E::Prestige, 5)]),
    // Chip equipment takes this place when the economy has it (#87).
    mission("chn_m_tools", ECO, "Machines That Make Machines", "gear", "Make nine of ten machine tools at home and master the finest circuits.").all(&["chn_m_plant"])
        .needs(&[C::Makes("machine_tools", 90), C::Tech("extreme_lithography")]).gives(&[R::Gain(E::Production, 6), R::Gain(E::Research, 8), R::Gain(E::Prestige, 8)]),
];

#[rustfmt::skip]
const CITY_VILLAGE_FAMILY: &[NationalFocus] = &[
    focus("chn_movers", SOC, "Rights for Migrant Workers", "suitcase", 120, "Whoever works in a city may send children to its schools. The city has to build them.").not(&["chn_household"])
        .gives(&[R::Spirit("chn_new_citizens"), R::Group(G::Labour, 7), R::Gain(E::Cash, -20), R::Group(G::Professionals, -4)]),
    focus("chn_household", SOC, "Household Registration", "file_text", 90, "A person belongs to the place in the booklet. Cities stay orderly and labour stays cheap.").not(&["chn_movers"])
        .gives(&[R::Gain(E::Administration, 5), R::Group(G::Labour, -7), R::Gain(E::Income, 7), R::Unrest(2)]),
    // Cities that open.
    focus("chn_newcomer_homes", SOC, "Homes for the Newcomers", "buildings", 150, "Whole districts for people who came with one bag. Old lanes are pulled down for them.").all(&["chn_movers"])
        .gives(&[R::Site("housing_estate", P::Coast, 35), R::Law(S::PublicHousing), R::Unrest(-3), R::Gain(E::Cash, -30)]),
    focus("chn_city_schools", SOC, "A Desk for Every Child", "student", 140, "Classes of sixty become classes of forty. Parents who paid for a place are furious.").all(&["chn_movers"])
        .gives(&[R::Site("school", P::Coast, 30), R::Gain(E::Research, 3), R::Group(G::Professionals, -5), R::Gain(E::Cash, -15)]),
    focus("chn_urban_nation", SOC, "A Country of Cities", "map", 200, "For the first time more people live in towns than in villages.").all(&["chn_newcomer_homes", "chn_city_schools"]).needs(&[C::Finished(18)])
        .gives(&[R::Law(S::FreeResidence), R::Gain(E::Income, 12), R::Group(G::Labour, 6), R::Group(G::Farmers, -8), R::Gain(E::FoodCapacity, -3)]),
    // Villages that hold.
    focus("chn_township_works", SOC, "Factories in the Townships", "factory", 130, "Work comes to the village instead. So does the waste.").all(&["chn_household"])
        .gives(&[R::Site("household_works", P::Poorest, 30), R::Group(G::Farmers, 6), R::Gain(E::PublicMood, -1)]),
    focus("chn_points", SOC, "City Rights by Points", "list", 110, "A degree gives twenty points, a flat thirty. Cleaners never reach the sum.").all(&["chn_household"])
        .gives(&[R::Group(G::Professionals, 7), R::Gain(E::Research, 3), R::Group(G::Labour, -5)]),
    focus("chn_new_villages", SOC, "Villages Worth Staying In", "plant", 200, "Tap water, a paved square and a bus twice a day. The young come back for holidays.").all(&["chn_township_works"]).needs(&[C::Finished(18)])
        .gives(&[R::Group(G::Farmers, 10), R::Unrest(-7), R::Legitimacy(4), R::Gain(E::Income, -9)]),
    // Fields.
    focus("chn_villages", SOC, "Abolition of the Farm Tax", "grains", 140, "A tax older than the empire ends. The counties have to live on something else.").all(&["harvest_guarantee"])
        .gives(&[R::Group(G::Farmers, 10), R::Unrest(-5), R::Gain(E::Income, -5), R::Group(G::CivilService, -4)]),
    focus("chn_lease_land", SOC, "Land That Can Be Leased", "swap", 140, "Fields may pass to those who farm most. Some families are left with neither land nor work.").all(&["harvest_guarantee"]).not(&["chn_village_land"])
        .gives(&[R::Law(S::LandMarket), R::Method("grain_farm", "Tractors and fertiliser"), R::Group(G::Farmers, -7), R::Group(G::Business, 5)]),
    focus("chn_village_land", SOC, "The Village Keeps the Land", "fist", 100, "No field is sold and none is large. Nobody goes hungry and nobody grows rich.").all(&["harvest_guarantee"]).not(&["chn_lease_land"])
        .gives(&[R::Group(G::Farmers, 7), R::Unrest(-4), R::Gain(E::Income, -5), R::Wing(Wing::OldGuard, 4)]),
    focus("chn_last_poor", SOC, "Rural Poverty Programme", "hand_heart", 190, "An official is assigned to each poor family and may not leave before it is better off.").any(&["chn_villages", "chn_village_land"]).needs(&[C::Finished(16)])
        .gives(&[R::Gain(E::Approval, 7), R::Gain(E::Prestige, 5), R::Group(G::Farmers, 7), R::Gain(E::Cash, -35)]),
    // Families.
    focus("chn_second_child", SOC, "A Second Child", "heart", 150, "Couples may have two. Offices that counted births lose their fines and their power.").all(&["social_contract"]).not(&["chn_one_child"])
        .gives(&[R::Spirit("chn_cradles"), R::Group(G::Farmers, 6), R::Group(G::CivilService, -5), R::Gain(E::Income, -4)]),
    focus("chn_one_child", SOC, "One Child, Few Exceptions", "user", 80, "The rule stays as it is. Schools have room today, and the bill comes in thirty years.").all(&["social_contract"]).not(&["chn_second_child"])
        .gives(&[R::Spirit("chn_small_families"), R::Gain(E::Administration, 3), R::Group(G::Farmers, -7)]),
    focus("chn_daughters", SOC, "Daughters Count", "scales", 130, "Pensions for parents of girls, and prison for clinics that sort births.").any(&["chn_second_child", "chn_one_child"])
        .gives(&[R::Law(S::FamilyLeave), R::Group(G::Professionals, 5), R::Group(G::Farmers, -4), R::Gain(E::PublicMood, 1), R::Gain(E::Cash, -12)]),
    focus("chn_county_clinics", SOC, "A Clinic in Every County", "first_aid", 160, "Barefoot doctors are history and so was free care. An insurance of a few coins brings some back.").all(&["social_contract"])
        .gives(&[R::Site("hospital", P::Poorest, 35), R::Law(S::HealthFunds), R::Gain(E::Approval, 4), R::Gain(E::Cash, -25)]),
    focus("chn_universities", SOC, "University Expansion", "graduation", 160, "Five times the students in ten years, and not five times the posts for them.").any(&["chn_city_schools", "chn_points"])
        .gives(&[R::Law(S::OpenUniversities), R::Tech("open_universities"), R::Gain(E::Research, 5), R::Unrest(3), R::Gain(E::Cash, -15)]).lean(5),
    focus("chn_grandparents", SOC, "Elderly Care System", "hand_coins", 200, "One young couple, four parents, eight grandparents. The state has to be the ninth child.").any(&["chn_daughters", "chn_county_clinics"]).needs(&[C::Finished(20)])
        .gives(&[R::Law(S::SocialInsurance), R::Tech("care_robotics"), R::Gain(E::Approval, 5), R::Gain(E::Cash, -45)]),
    mission("chn_m_bowl", SOC, "The Rice Bowl in Our Hands", "grains", "Twelve focuses later the country still makes 97% of its grain.").all(&["harvest_guarantee"])
        .needs(&[C::Makes("grain", 97), C::Finished(12)]).gives(&[R::Group(G::Farmers, 6), R::Gain(E::Prestige, 3)]),
    mission("chn_m_better", SOC, "A Moderately Good Life", "smiley", "Meet a target for the standard of living in a state plan.").all(&["social_contract"])
        .needs(&[C::Met(StateAim::Living, 1)]).gives(&[R::Gain(E::PublicMood, 2), R::Legitimacy(6)]),
];

#[rustfmt::skip]
const THE_PARTY: &[NationalFocus] = &[
    focus("chn_village_votes", STA, "Village Elections", "scroll", 110, "Villagers choose their own committee. The township learns that it can lose.").not(&["chn_discipline"]).open(&[C::Unelected])
        .gives(&[R::Legitimacy(7), R::Wing(Wing::Reform, 8), R::Loyalty(-6), R::Group(G::Farmers, 4)]),
    focus("chn_discipline", STA, "Discipline Inspection", "gavel", 110, "Inspectors arrive without notice. Honest officials stop signing anything as well.").not(&["chn_village_votes"]).open(&[C::Unelected])
        .gives(&[R::Loyalty(8), R::Wing(Wing::OldGuard, 7), R::Gain(E::Approval, 4), R::Group(G::CivilService, -7)]).lean(6),
    // The road of rules.
    focus("chn_open_budgets", STA, "Open Budgets", "receipt", 130, "Counties publish what they spend. Newspapers can add.").all(&["chn_village_votes"]).open(&[C::Unelected])
        .gives(&[R::Law(S::OpenRecords), R::Gain(E::Income, 6), R::Group(G::CivilService, -7), R::Loyalty(-3)]),
    focus("chn_judges", STA, "Judges with Legal Training", "scales", 150, "Retired officers leave the bench. Some verdicts surprise those who ordered them.").all(&["chn_village_votes"]).open(&[C::Unelected])
        .gives(&[R::Group(G::Professionals, 8), R::Legitimacy(5), R::Loyalty(-5), R::Gain(E::Cash, -10)]),
    focus("chn_collective", STA, "Collective Leadership", "users_four", 130, "Nobody rules alone and nobody rules for life. Decisions take three meetings.").any(&["chn_open_budgets", "chn_judges"]).open(&[C::Rule(&[Regime::SingleParty])]).not(&["chn_core"])
        .gives(&[R::Succession(18), R::Spirit("chn_orderly"), R::Legitimacy(4), R::Gain(E::Administration, -4)]).lean(5),
    focus("chn_town_votes", STA, "Elections in the Towns", "megaphone", 170, "What works in the village is tried with half a million people.").all(&["chn_open_budgets"]).open(&[C::Unelected]).needs(&[C::Finished(12)])
        .gives(&[R::Law(S::ApprovedLists), R::Legitimacy(8), R::Loyalty(-10), R::Wing(Wing::Reform, 6)]),
    focus("chn_constitution", STA, "Constitutional Democracy", "signature", 190, "The Party asks to be elected. It may not be.").all(&["chn_town_votes"]).open(&[C::Unelected]).needs(&[C::Legitimacy(50)])
        .gives(&[R::Law(S::ParliamentaryRule), R::World(8), R::Loyalty(-15), R::Unrest(8)]).lean(-14),
    // The road of command.
    focus("chn_great_firewall", STA, "Internet Controls", "lock", 120, "The new network ends at the border. A copy of everything is built on this side.").all(&["chn_discipline"]).needs(&[C::Finished(4)])
        .gives(&[R::Law(S::StatePress), R::Tech("strong_encryption"), R::Gain(E::Covert, 8), R::Group(G::Professionals, -8), R::Gain(E::Research, -2)]),
    focus("chn_old_cases", STA, "Ministers and Clerks", "detective", 140, "Great names fall along with small ones. It is noticed whose great names.").all(&["chn_discipline"])
        .gives(&[R::Gain(E::Approval, 6), R::Loyalty(6), R::Succession(-8), R::Group(G::Business, -5)]),
    focus("chn_street_eyes", STA, "Eyes in Every Street", "eye", 160, "Cameras, wardens and a file on each household. Theft falls and jokes grow careful.").all(&["chn_great_firewall"]).needs(&[C::Finished(11)])
        .gives(&[R::Law(S::BulkCollection), R::Unrest(-9), R::Gain(E::Covert, 6), R::Gain(E::PublicMood, -1), R::World(-3)]),
    focus("chn_core", STA, "Personal Leadership", "crown", 160, "Term limits go and so do the people who asked about them. The succession is anybody's guess.").any(&["chn_street_eyes", "chn_old_cases"]).open(&[C::Rule(&[Regime::SingleParty])]).needs(&[C::Legitimacy(55), C::Finished(12)])
        .gives(&[R::Law(S::PersonalRule), R::Loyalty(10), R::Succession(-18), R::World(-4)]).lean(-8),
    // What missed targets do.
    focus("chn_left_returns", STA, "The Old Songs Return", "music", 100, "The market did not deliver. Factory choirs sing what their parents sang.").any(&["chn_village_votes", "chn_discipline"]).open(&[C::Unelected]).needs(&[C::Any(&[C::Missed(StateAim::Trade), C::Missed(StateAim::Science), C::Missed(StateAim::Interior)])]).not(&["chn_reform_hour"])
        .gives(&[R::Wing(Wing::OldGuard, 10), R::Group(G::Labour, 8), R::Group(G::Business, -8), R::Gain(E::Income, -4)]),
    focus("chn_reform_hour", STA, "The Reformers' Hour", "lightbulb", 100, "The furnaces did not deliver. The economists who warned are asked back.").any(&["chn_village_votes", "chn_discipline"]).open(&[C::Unelected]).needs(&[C::Any(&[C::Missed(StateAim::Industry), C::Missed(StateAim::Supply), C::Missed(StateAim::Living)])]).not(&["chn_left_returns"])
        .gives(&[R::Wing(Wing::Reform, 10), R::Gain(E::Income, 7), R::Group(G::Labour, -7), R::Loyalty(-4)]),
    // If the streets fill.
    focus("chn_listen", STA, "Talk to the Square", "chats", 60, "A minister comes out with a loudspeaker. Half the leadership watches in horror.").all(&["open_government"]).not(&["chn_troops"]).open(&[C::Unelected]).needs(&[C::UnrestAbove(45)])
        .gives(&[R::Unrest(-14), R::Legitimacy(6), R::Loyalty(-12), R::Wing(Wing::Reform, 6)]),
    focus("chn_troops", STA, "Clear the Square", "barricade", 45, "It is over in one night. It will be remembered on every anniversary.").all(&["open_government"]).not(&["chn_listen"]).open(&[C::Unelected]).needs(&[C::UnrestAbove(45)])
        .gives(&[R::Unrest(-22), R::Loyalty(6), R::World(-12), R::Legitimacy(-10), R::Infamy(6)]),
    // After the Party's monopoly.
    focus("chn_many_voices", STA, "Multi-Party Politics", "megaphone", 140, "Papers, parties and quarrels, all at once.").open(&[C::Elected])
        .gives(&[R::Law(S::FreePress), R::Legitimacy(10), R::Spirit("chn_spring"), R::Unrest(4)]).lean(12),
    focus("chn_provinces", STA, "Powers for the Provinces", "map", 170, "Each province elects its governor. Two of them would rather elect a border.").all(&["chn_many_voices"]).open(&[C::Elected])
        .gives(&[R::Law(S::ElectedCouncils), R::Gain(E::PublicMood, 1), R::Gain(E::Administration, -5), R::Unrest(3)]),
    focus("chn_party_among", STA, "One Party among Several", "handshake", 130, "The old Party keeps its buildings and learns to ask for votes.").all(&["chn_many_voices"]).open(&[C::Elected])
        .gives(&[R::Party(40), R::Legitimacy(4), R::Group(G::Labour, 4), R::Loyalty(-6)]),
    focus("chn_moderate", STA, "Moderate Prosperity", "trophy", 210, "The word of the old plan is declared fulfilled. Every region is asked to agree.").any(&["chn_collective", "chn_core", "chn_provinces", "chn_street_eyes", "chn_judges"]).needs(&[C::Finished(24)])
        .gives(&[R::Gain(E::Approval, 6), R::Legitimacy(7), R::Unrest(-8), R::Gain(E::Cash, -40)]),
];

#[rustfmt::skip]
const STRAIT_AND_WORLD: &[NationalFocus] = &[
    focus("chn_3", WOR, "Peaceful Rise", "dove", 100, "Neighbours are told, and shown, that a richer country need not be a louder one.").not(&["chn_great_power"])
        .gives(&[R::World(5), R::Heat(F::SouthChinaSea, -8), R::Infamy(-4), R::Loyalty(-5), R::Gain(E::Prestige, -4), R::Gain(E::Readiness, -6)]).lean(10),
    focus("chn_great_power", WOR, "Assertive Diplomacy", "flag_banner", 110, "The century of humiliation is over, and everybody is to hear it.").not(&["chn_3"])
        .gives(&[R::Heat(F::SouthChinaSea, 12), R::Gain(E::Prestige, 7), R::Loyalty(5), R::Group(G::Security, 8), R::Toward("JPN", -8), R::Toward("USA", -6), R::Infamy(4)]),
    // The quiet road.
    focus("chn_shared_waters", WOR, "Shared Fishing Grounds", "boat", 120, "Boats of five flags fish by one calendar. Admirals call it a retreat.").all(&["chn_3"])
        .gives(&[R::Region("southeast_asia", 6), R::Heat(F::SouthChinaSea, -12), R::Loyalty(-4), R::Gain(E::Navy, -3)]),
    focus("chn_strait_trade", WOR, "Cross-Strait Links", "swap", 140, "Direct post, ships and flights. Both sides avoid saying what they are to each other.").any(&["chn_3", "export_offensive"]).not(&["chn_strait_pressure"])
        .gives(&[R::Heat(F::Taiwan, -14), R::Foothold("TWN", 6), R::Gain(E::Income, 6), R::Wing(Wing::OldGuard, 5), R::Loyalty(-4)]),
    focus("chn_asian_bank", WOR, "A Bank for Asia", "bank", 170, "Loans for bridges, with fewer questions than elsewhere and a seat for everybody.").all(&["chn_shared_waters"]).needs(&[C::Finished(9)])
        .gives(&[R::Region("southeast_asia", 5), R::Region("south_asia", 4), R::Gain(E::InfluenceGain, 7), R::Gain(E::Cash, -35)]),
    focus("chn_no_titles", WOR, "Talks without Titles", "chats", 190, "Two delegations meet in a third city and leave the name plates blank.").all(&["chn_strait_trade"]).needs(&[C::Quiet(F::Taiwan, 35)])
        .gives(&[R::Talks(F::Taiwan, 28), R::Heat(F::Taiwan, -12), R::World(4), R::Loyalty(-8)]),
    // The loud road.
    focus("chn_reefs", WOR, "Posts on the Reefs", "map_pin", 140, "Concrete on coral. Each post needs a ship, and each ship needs a post.").all(&["chn_great_power"])
        .gives(&[R::Heat(F::SouthChinaSea, 14), R::Gain(E::Navy, 6), R::Region("southeast_asia", -6), R::Gain(E::Prestige, 4)]),
    focus("chn_strait_pressure", WOR, "Strait Military Exercises", "target", 120, "Missiles and landing craft within sight of the island. Buyers and insurers take note.").all(&["chn_great_power"]).not(&["chn_strait_trade"])
        .gives(&[R::Heat(F::Taiwan, 16), R::Gain(E::Readiness, 12), R::Loyalty(5), R::Toward("USA", -10), R::Infamy(5), R::Gain(E::Income, -5)]),
    focus("chn_own_order", WOR, "A Circle of Our Own", "users_three", 180, "Those whom others lecture are invited to a table without lectures.").any(&["chn_reefs", "chn_strait_pressure"]).needs(&[C::Finished(11)])
        .gives(&[R::Offer("RUS", Pact::Trade), R::Region("africa", 5), R::Gain(E::EnvoyEffect, 8), R::Toward("USA", -8), R::Toward("DEU", -4)]),
    focus("chn_answer_ring", WOR, "Break the Ring of Bases", "strategy", 160, "Submarines, bribes and friendship treaties, in that order.").any(&["chn_reefs", "chn_own_order"]).needs(&[C::Any(&[C::TensionAbove(45), C::Cold("USA", -30)])])
        .gives(&[R::Tech("silent_submarines"), R::Gain(E::Covert, 6), R::Gain(E::Tension, 5), R::Infamy(5)]),
    // Abroad.
    focus("chn_1", WOR, "Go Out Policy", "package", 120, "Firms buy mines, ports and contracts overseas with money that could have stayed.").all(&["export_offensive"])
        .gives(&[R::Spirit("chn_go_out"), R::Region("africa", 4), R::Region("latin_america", 3), R::Gain(E::Cash, -25)]).lean(8),
    focus("chn_north_pipe", WOR, "Pipes from the North", "gas_pump", 150, "Oil and gas by land, where no fleet can stop them. The seller knows it.").any(&["energy_security", "chn_great_power"])
        .gives(&[R::Treaty("RUS", D::Energy, D::Investment), R::Gain(E::EnergyCapacity, 5), R::Gain(E::Income, -5), R::Toward("USA", -5)]),
    focus("chn_pearls", WOR, "Indian Ocean Ports", "anchor", 160, "Harbours in Pakistan and Sri Lanka along the main trade routes, to India's concern.").all(&["chn_1"])
        .gives(&[R::Foothold("PAK", 12), R::Foothold("LKA", 14), R::Toward("IND", -8), R::Gain(E::Cash, -18)]),
    focus("chn_silk_road", WOR, "Eurasian Trade Routes", "path", 220, "Railways, ports and roads across a continent. Some borrowers will never pay.").any(&["chn_pearls", "chn_asian_bank"]).needs(&[C::Finished(16)])
        .gives(&[R::Region("eurasia", 6), R::Region("africa", 4), R::Project("great_port"), R::Gain(E::Cash, -45), R::Letter("chn_unpaid", 900)]).lean(8),
    focus("chn_korea", WOR, "Korean Peninsula Talks", "chats", 130, "Everybody concerned at one table, and the host pays for patience.").all(&["summit_circuit"])
        .gives(&[R::Talks(F::Korea, 20), R::Heat(F::Korea, -10), R::Gain(E::Prestige, 3), R::Toward("PRK", -5)]).lean(4),
    focus("chn_two_markets", WOR, "Domestic Market Strategy", "lock", 180, "Sell at home what others will not buy. It is safer and it is slower.").any(&["chn_own_order", "chn_answer_ring", "chn_1"]).not(&["chn_open_gate"]).needs(&[C::Any(&[C::TensionAbove(35), C::Cold("USA", -25), C::Refused(Good::Electronics)])])
        .gives(&[R::Law(S::SelfReliance), R::Gain(E::Procurement, 6), R::Loyalty(5), R::Group(G::Business, -7), R::World(-3)]).lean(4),
    focus("chn_open_gate", WOR, "Wider Market Opening", "door_open", 170, "Foreign banks, films and farmers come in. Not everything at home survives them.").any(&["chn_asian_bank", "chn_1", "chn_strait_trade"]).not(&["chn_two_markets"]).needs(&[C::Friend("USA", 5)])
        .gives(&[R::Law(S::OpenTrade), R::Toward("USA", 8), R::Toward("DEU", 6), R::Toward("JPN", 5), R::Group(G::Farmers, -7)]),
    // Forces.
    focus("chn_blue_navy", ARM, "Ocean-Going Navy", "anchor_simple", 190, "Ships that stay out for months. The neighbours start to count them.").all(&["force_review"]).not(&["chn_missile_wall"])
        .gives(&[R::Gain(E::Navy, 14), R::Tech("missile_ships"), R::Heat(F::SouthChinaSea, 6), R::Gain(E::Income, -5)]),
    focus("chn_missile_wall", ARM, "Coastal Missile Defence", "rocket", 150, "Cheap missiles keep dear fleets at a distance, and can go nowhere themselves.").all(&["force_review"]).not(&["chn_blue_navy"])
        .gives(&[R::Doctrine(Doctrine::Depth), R::Tech("early_warning_radar"), R::Gain(E::Combat, 4), R::Gain(E::Navy, -4)]),
    focus("chn_party_gun", ARM, "Party Control of the Army", "medal", 100, "Political officers sign every order. Good soldiers wait for a pen.").all(&["force_review"]).open(&[C::Unelected])
        .gives(&[R::Law(S::PoliticalArmy), R::Loyalty(9), R::Commander, R::Gain(E::Combat, -2)]),
    focus("chn_space", ARM, "Space Station Programme", "rocket_launch", 210, "A crew above the clouds and satellites that tell every ship where it is.").any(&["chn_missile_wall", "chn_blue_navy"]).needs(&[C::Finished(10)])
        .gives(&[R::Tech("satellite_navigation"), R::Project("space_station"), R::Gain(E::Prestige, 6), R::Gain(E::Cash, -40)]),
    focus("chn_world_class", ARM, "World-Class Armed Forces", "shield_star", 220, "Fewer soldiers, better aircraft and one command for all of them.").all(&["chn_space"]).needs(&[C::Finished(22)])
        .gives(&[R::Gain(E::Combat, 5), R::Gain(E::Air, 10), R::Gain(E::Army, -5), R::Gain(E::Tension, 4)]),
    // A chain about friends.
    mission("chn_m_partners", WOR, "Six Trade Partners", "handshake", "Hold trade agreements with six powers.").any(&["chn_3", "chn_great_power"])
        .needs(&[C::TradePartners(6)]).within(3000).gives(&[R::Gain(E::Income, 8), R::Gain(E::InfluenceGain, 4)]),
    focus("chn_poor_friends", WOR, "Friends among the Poor", "globe", 110, "The powers kept their distance. Doctors and railway workers go to those who ask.").lost(&["chn_m_partners"])
        .gives(&[R::Region("africa", 7), R::Gain(E::InfluenceGain, 5), R::Gain(E::Cash, -20)]),
    mission("chn_m_circle", WOR, "Two Close Neighbours", "map", "Hold two smaller states in the sphere.").any(&["chn_m_partners", "chn_poor_friends"])
        .needs(&[C::Sphere(2)]).gives(&[R::Gain(E::InfluenceGain, 5), R::Gain(E::Prestige, 3)]),
    mission("chn_silk_friends", WOR, "Trade Route Partners", "map", "Hold three smaller states in the sphere, or seven trade agreements.").all(&["chn_m_circle", "chn_silk_road"])
        .needs(&[C::Any(&[C::Sphere(3), C::TradePartners(7)])]).gives(&[R::Gain(E::Income, 8), R::Gain(E::InfluenceGain, 6)]),
];

#[rustfmt::skip]
pub(super) const LARGE: FocusLarge = FocusLarge {
    country: "CHN",
    // Listening and joint command go into the forces and the foreign service.
    without: &[("listening_posts", "foreign_service"), ("joint_command", "force_review"), ("chn_workshop", "chn_m_half")],
    arcs: &[
        FocusArc { name: "State and Market", icon: "scales", limb: ECO, focuses: STATE_AND_MARKET, shared: &[
            at("growth_compact", ECO, &[], &["chn_market_first", "chn_plan_first"]),
        ] },
        FocusArc { name: "Coast and Interior", icon: "mountains", limb: ECO, focuses: COAST_AND_INTERIOR, shared: &[
            at("energy_security", ECO, &[], &[]),
        ] },
        FocusArc { name: "From Workshop to Inventor", icon: "circuitry", limb: ECO, focuses: WORKSHOP_TO_INVENTOR, shared: &[
            at("export_offensive", ECO, &["chn_zones"], &[]),
        ] },
        FocusArc { name: "City, Village and Family", icon: "house", limb: SOC, focuses: CITY_VILLAGE_FAMILY, shared: &[
            at("harvest_guarantee", SOC, &[], &[]), at("social_contract", SOC, &[], &["chn_movers", "chn_household"]),
        ] },
        FocusArc { name: "The Party", icon: "bank", limb: STA, focuses: THE_PARTY, shared: &[
            at("open_government", STA, &[], &[]), at("civil_service", STA, &["open_government"], &[]),
        ] },
        FocusArc { name: "The Strait and the World", icon: "globe", limb: WOR, focuses: STRAIT_AND_WORLD, shared: &[
            at("foreign_service", WOR, &[], &["chn_3", "chn_great_power"]), at("summit_circuit", WOR, &["foreign_service"], &[]), at("force_review", ARM, &[], &[]),
        ] },
    ],
};

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "CHN",
    motto: "Gradual reform under one party",
    limbs: ["Industry and Trade", "City and Village", "The Party", "Foreign Policy", "The Army"],
    trunk: [
        local("Tenth Five-Year Plan", "Set national targets for growth, investment and industrial change.", &[]),
        local("Coal and Power Links", "Expand coal railways and long-distance power lines from the inland provinces.", &[R::Factory(Good::Coal)]),
        local("Grain Security", "Protect farmland and raise yields to feed a fifth of the world's people.", &[]),
        local("World Trade Entry", "Conclude the long entry talks and lower barriers to foreign trade.", &[R::Law(S::OpenTrade), R::Factory(Good::Consumer)]),
        local("Petition Offices", "Improve the offices that receive citizens' complaints against local officials.", &[]),
        local("Civil Service Examinations", "Recruit and promote officials by examination and professional training.", &[]),
        local("Urban Welfare Reform", "Replace benefits once provided by state factories with public social services.", &[R::Unrest(-3)]),
        local("Low-Profile Diplomacy", "Avoid confrontation abroad while building economic strength and diplomatic skill.", &[]),
        local("Africa Forum", "Hold regular meetings with African governments on trade, aid and investment.", &[R::Region("africa", 3)]),
        local("Signals Intelligence", "Expand the military's interception and analysis of foreign communications.", &[]),
        local("Troop Reductions", "Reduce troop numbers and spend the savings on better equipment.", &[]),
        local("High-Technology Warfare", "Train commanders for joint operations with precision weapons.", &[R::Commander]),
    ],
    late: super::late::CHN,
    // Everything of its own stands in the arcs.
    // Only for campaigns from before the large plan: see `without`.
    own: &[
        mission("chn_workshop", ECO, "Global Manufacturing Leader", "globe", "Sell more electronics, consumer goods and machines than you buy.").all(&["chn_1"])
            .needs(&[C::Exports(Good::Electronics), C::Exports(Good::Consumer), C::Exports(Good::Machinery)]).gives(&[R::Gain(E::Income, 10), R::Gain(E::Prestige, 5)]),
    ],
    spirits: &[
        spirit("chn_layoffs", "State Sector Layoffs", "suitcase", "Millions of workers have lost jobs and benefits as state factories close.", &[(E::PublicMood, -1)], End::Years(4)).opening(),
        spirit("chn_open_road", "The Open Road", "door_open", "Shops, looms and lorries belong to whoever starts them. So do the losses.", &[(E::Income, 9), (E::PublicMood, -1)], End::Years(12)).pulls(&[(Pull::Light, 120), (Pull::Homes, 120)]),
        spirit("chn_guided_road", "The Guided Road", "list", "Works are planned, posts are safe and new ideas wait for a stamp.", &[(E::Production, 3), (E::Research, -2)], End::Years(12)).pulls(&[(Pull::Heavy, 250)]),
        spirit("chn_sea_wind", "Wind from the Sea", "sailboat", "Cranes stand along the whole coast. Inland, the young men have left.", &[(E::PublicMood, -1)], End::Years(12)).pulls(&[(Pull::Coast, 200)]),
        spirit("chn_go_west", "Go West", "mountains", "Loans are cheap where nobody wanted to build before. The coast waits its turn.", &[(E::Income, -3)], End::Years(12)).pulls(&[(Pull::Poorer, 250)]),
        spirit("chn_learning", "Learning from the Partner", "microscope", "Each contract has a page about who may see the drawings.", &[(E::EnvoyEffect, -4)], End::Years(12)).pulls(&[(Pull::Learned, 250)]),
        spirit("chn_assemblers", "Hands for Hire", "package", "Whatever the world orders is packed by Friday. None of it was drawn here.", &[(E::Research, -2)], End::Years(12)).pulls(&[(Pull::Light, 200)]),
        spirit("chn_cradles", "More Cradles", "heart", "Families grow again. Schools and clinics need money long before the children earn any.", &[(E::PublicMood, 2), (E::Income, -4)], End::Years(18)),
        spirit("chn_small_families", "Small Families", "user", "Two parents earn for one child. Later one child will earn for two parents.", &[(E::Income, 6), (E::Production, -2)], End::Years(18)).pulls(&[(Pull::Light, 60)]),
        spirit("chn_concrete", "Construction Boom", "stack", "Rapid building supports industry but adds debt and excess capacity.", &[(E::Production, 4), (E::Income, -6)], End::Years(8)),
        spirit("chn_go_out", "Overseas Expansion", "package", "Chinese firms are winning trade and construction contracts abroad.", &[(E::Income, 10), (E::EnvoyEffect, 6)], End::Years(15)),
        spirit("chn_founders", "Private Enterprise Growth", "storefront", "New private firms are creating jobs and technology.", &[(E::Income, 8), (E::Research, 3)], End::Years(15)),
        spirit("chn_new_citizens", "Settled Migrant Workers", "buildings", "Migrant families are making permanent homes in the cities.", &[(E::Production, 2), (E::PublicMood, 1)], End::Years(15)).pulls(&[(Pull::Homes, 100)]),
        spirit("chn_orderly", "Orderly Succession", "calendar", "Agreed rules for retirement and succession reassure the public and partners.", &[(E::PublicMood, 1), (E::InfluenceGain, 3)], End::Rule),
        spirit("chn_spring", "Democratic Opening", "leaf", "Open debate and competitive politics improve public life and foreign relations.", &[(E::PublicMood, 2), (E::EnvoyEffect, 8)], End::While(C::Elected)),
    ],
    letters: &[
        letter("chn_empty_works", "A Town without Its Works", "The bank stopped the loans of a truck works. Forty thousand people lived on it.", &[
            ("Let it close", &[R::Gain(E::Income, 5), R::Unrest(5), R::Group(G::Labour, -5)]),
            ("Order the bank to pay", &[R::Gain(E::Cash, -20), R::Unrest(-3), R::Wing(Wing::OldGuard, 5)]),
        ]),
        letter("chn_share_fever", "Share Fever", "Taxi drivers give tips on shares. The prices have doubled in a year.", &[
            ("Raise the price of credit", &[R::Gain(E::Income, -4), R::Legitimacy(3), R::Gain(E::Approval, -3), R::Group(G::Business, -5)]),
            ("Enjoy it", &[R::Gain(E::Approval, 5), R::Gain(E::Cash, -30), R::Unrest(4)]),
        ]),
        letter("chn_bad_loans", "Loans That Will Not Return", "A third of what the banks lent by instruction is gone.", &[
            ("Pay for it from the budget", &[R::Gain(E::Cash, -40), R::Loyalty(4)]),
            ("Let savers earn less", &[R::Gain(E::Approval, -6), R::Gain(E::Income, 4)]),
        ]),
        letter("chn_unpaid", "Partner Cannot Repay Loan", "Sri Lanka's new port has too little traffic to repay its Chinese loan.", &[
            ("Extend the loan", &[R::Gain(E::Cash, -15), R::Region("south_asia", 3), R::Gain(E::Prestige, 3)]),
            ("Take a long lease on the port", &[R::Foothold("LKA", 12), R::Infamy(4), R::Toward("IND", -6)]),
        ]),
    ],
};
