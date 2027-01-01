//! India. Background: the largest electorate, a coalition government, a young population,
//! half-opened markets, a rising software trade, weak roads and power, recent nuclear tests
//! and an unsettled dispute over Kashmir.
use super::super::{FocusArc, FocusLarge};
use super::frames::at;
use super::short::*;

#[rustfmt::skip]
const STATES_AND_SERVICES: &[NationalFocus] = &[
    focus("ind_one_market", ECO, "One Country, One Market", "bank", 140, "Delhi writes one set of rules for trade, tax and permits. Every state has to follow, and several say so in court.").not(&["ind_many_states"])
        .gives(&[R::AllStates("ind_one_rulebook"), R::Party(-8), R::Unrest(5), R::Group(G::CivilService, 5)]),
    focus("ind_many_states", ECO, "Let the States Compete", "map", 120, "A chief minister who wants a software park may have one. The others can watch, and copy it if it works.").not(&["ind_one_market"])
        .gives(&[R::States("ind_state_race"), R::Group(G::Business, 6), R::Gain(E::InfluenceGain, -4), R::Gain(E::Administration, -2)]),
    // One market, made in the capital.
    focus("ind_check_posts", ECO, "Lorries without Stops", "truck", 120, "A lorry from Mumbai to Kolkata stands still for a day at the borders of states. The posts close.").all(&["ind_one_market"])
        .gives(&[R::Site("haulage", P::Usual, 25), R::Gain(E::Production, 2), R::Gain(E::Income, -5), R::Group(G::CivilService, -5)]),
    focus("ind_one_tax", ECO, "National Sales Tax", "receipt", 170, "Replace separate state taxes with one national system to speed internal trade.").all(&["ind_one_market"]).needs(&[C::Finished(10)])
        .gives(&[R::Law(S::ConsumptionTax), R::Gain(E::Income, 14), R::Gain(E::Administration, 3), R::Group(G::Business, -3)]),
    focus("ind_one_grid", ECO, "One Grid from Hills to Sea", "lightning", 170, "Power from the eastern coal belt reaches the southern cities. When it fails, it fails for everybody.").all(&["ind_one_market"])
        .gives(&[R::Gain(E::EnergyCapacity, 7), R::Gain(E::Production, 2), R::Gain(E::Cash, -40)]),
    focus("ind_one_file", ECO, "One File for a Factory", "file_text", 110, "Thirty inspectors become one. The other twenty-nine keep their desks and their opinions.").all(&["ind_check_posts"])
        .gives(&[R::EndSpirit("ind_permit"), R::Group(G::Business, 7), R::Group(G::CivilService, -8), R::Group(G::Labour, -3)]),
    focus("ind_bank_mergers", ECO, "Ten Banks Instead of Thirty", "vault", 150, "Small public banks disappear into large ones. The bad loans move with them.").all(&["ind_one_grid"]).needs(&[C::Finished(7)])
        .gives(&[R::Law(S::IndependentBank), R::Gain(E::Income, 8), R::Group(G::Labour, -7)]),
    focus("ind_angry_south", ECO, "The South Sends a Letter", "megaphone", 80, "Five chief ministers ask why their taxes pay for roads elsewhere. They would like an answer in their own languages.").all(&["ind_one_market"]).needs(&[C::UnrestAbove(25)])
        .gives(&[R::Unrest(-9), R::Gain(E::Income, -7), R::Gain(E::LegislativeSupport, 4), R::Group(G::CivilService, -5)]),
    focus("ind_great_market", ECO, "A Billion Buyers", "storefront", 210, "A soap maker in Kanpur sells to every district in the country without one extra form.").any(&["ind_one_tax", "ind_bank_mergers"]).all(&["ind_one_file"]).needs(&[C::Finished(17)])
        .gives(&[R::Gain(E::Income, 14), R::Gain(E::Production, 3), R::Group(G::Labour, -6), R::Unrest(4)]),
    // Many states, each at its own pace.
    focus("ind_rival_cities", ECO, "Hyderabad against Bangalore", "buildings", 120, "Two states offer the same firm free land, and then a road to it. The firm asks for an airport.").all(&["ind_many_states"])
        .gives(&[R::Site("software_house", P::Usual, 30), R::Group(G::Professionals, 7), R::Gain(E::Income, -6)]),
    focus("ind_three_states", ECO, "Three New States", "map", 130, "Hills, forests and mines get capitals of their own. The old capitals lose their coal.").all(&["ind_many_states"])
        .gives(&[R::Law(S::FederalStates), R::Site("administration", P::Poorest, 20), R::Unrest(-7), R::Gain(E::Administration, -3)]),
    focus("ind_power_boards", ECO, "Who Pays for the Power?", "lightning", 150, "Farmers get electricity for nothing and for six hours. Willing states put in meters.").all(&["ind_many_states"])
        .gives(&[R::States("ind_metered"), R::Group(G::Farmers, -8), R::Gain(E::EnergyCapacity, 3)]),
    focus("ind_council", ECO, "The Table of Chief Ministers", "users_three", 110, "They meet twice a year, sit in order of the alphabet and quarrel in order of size.").any(&["ind_three_states", "ind_rival_cities"]).all(&["ind_many_states"])
        .gives(&[R::Gain(E::LegislativeSupport, 6), R::Legitimacy(4), R::Gain(E::InfluenceGain, -3), R::Gain(E::Income, -4), R::Party(-6)]),
    focus("ind_copy_it", ECO, "Copy the Neighbour", "list", 140, "A delegation from the plains visits the coast for a week. It comes home with a law and a cold.").all(&["ind_council"]).needs(&[C::Spread("ind_state_race", 60)])
        .gives(&[R::AllStates("ind_state_race"), R::Gain(E::Income, 7), R::Gain(E::Cash, -35)]),
    focus("ind_last_ones", ECO, "For Those Who Lag", "hand_heart", 150, "The eastern states get money for schools and wells. The western ones get a letter of thanks.").all(&["ind_three_states"])
        .gives(&[R::Site("school", P::Poorest, 30), R::Site("hospital", P::Poorest, 20), R::Gain(E::Approval, 5), R::Group(G::Business, -5)]),
    focus("ind_union_of_choice", ECO, "Twenty-Eight Experiments", "flask", 210, "Nobody can say any more what the national policy is. Each state can say what works.").all(&["ind_copy_it"]).any(&["ind_power_boards", "ind_last_ones"]).needs(&[C::Finished(17)])
        .gives(&[R::Gain(E::Production, 4), R::Gain(E::Research, 4), R::Legitimacy(6), R::Gain(E::InfluenceGain, -6), R::Group(G::CivilService, -7)]),
    // Code, calls and payments.
    focus("ind_2", ECO, "Software Services Exports", "cpu", 140, "Expand software and call-centre services for foreign clients.").all(&["growth_compact"]).not(&["ind_swadeshi"]) 
        .gives(&[R::Spirit("ind_back_office"), R::Factory(Good::Services), R::Law(S::ManagedTrade), R::Group(G::Farmers, -5)]).lean(12),
    focus("ind_night_shift", ECO, "Names for the Night Shift", "device_mobile", 110, "Young graduates answer telephones for another continent. They learn its weather by heart.").all(&["ind_2"])
        .gives(&[R::Site("offices", P::Usual, 30), R::Toward("USA", 4), R::Group(G::Faith, -5), R::Gain(E::PublicMood, -1)]),
    focus("ind_campus", ECO, "A Campus in Every State", "student", 170, "New institutes of technology open far from the old ones. Half of each class applies for a visa.").all(&["ind_2"])
        .gives(&[R::Tech("research_parks"), R::Gain(E::Research, 4), R::Gain(E::Cash, -35)]),
    mission("ind_m_code", ECO, "Code for the World", "cpu", "Software makes up three percent of exports.").all(&["ind_2"])
        .needs(&[C::Sells("software", 3)]).within(3000).gives(&[R::Gain(E::Income, 8), R::Gain(E::Prestige, 4)]),
    focus("ind_home_code", ECO, "Code for the Tax Office", "receipt", 130, "The world bought elsewhere. At home there are six hundred districts without one working database.").lost(&["ind_m_code"])
        .gives(&[R::Gain(E::Administration, 4), R::Site("software_house", P::Usual, 25), R::Gain(E::Cash, -25)]),
    mission("ind_m_offices", ECO, "The Back Office Moves Forward", "buildings", "Business services make up thirty percent of exports.").all(&["ind_m_code"])
        .needs(&[C::Sells("business", 30)]).within(3600).gives(&[R::Gain(E::Income, 10), R::Gain(E::InfluenceGain, 4)]),
    mission("ind_m_phones", ECO, "A Telephone in Every Village", "broadcast", "The country masters mobile computing.").all(&["ind_m_offices"])
        .needs(&[C::Tech("mobile_computing")]).within(5000).gives(&[R::Gain(E::PublicMood, 1), R::Gain(E::Income, 6)]),
    focus("ind_payments", ECO, "Mobile Payments", "device_mobile", 160, "Create a public payment system usable by banks, shops and street traders.").any(&["ind_2", "ind_one_file", "ind_council"]).needs(&[C::Finished(20)])
        .gives(&[R::Tech("electronic_government"), R::Spirit("ind_code_cart"), R::Group(G::Business, 4), R::Group(G::CivilService, -5)]),
];

#[rustfmt::skip]
const FACTORIES_AND_COTTON: &[NationalFocus] = &[
    focus("ind_hand_looms", ECO, "Two Million Small Looms", "t_shirt", 120, "Certain cloth may only be woven in small workshops. They stay small for that reason.").not(&["ind_great_mills"])
        .gives(&[R::Spirit("ind_small_works"), R::Group(G::Labour, 6), R::Gain(E::Approval, 3), R::Group(G::Business, -7)]),
    focus("ind_great_mills", ECO, "Mills of Ten Thousand", "factory", 130, "The list of goods kept for small workshops is torn up. Whoever wants to build a large mill may.").not(&["ind_hand_looms"])
        .gives(&[R::Spirit("ind_large_works"), R::Method("textile_mill", "Mechanised mills"), R::Group(G::Labour, -7), R::Group(G::Business, 5)]),
    focus("ind_coop_shops", ECO, "The Cooperative Counter", "storefront", 110, "Weavers sell in their own shops and share out what is left on the last day of the year.").all(&["ind_hand_looms"])
        .gives(&[R::Site("shops", P::Poorest, 25), R::Group(G::Farmers, 5), R::Gain(E::Income, -4)]),
    focus("ind_village_name", ECO, "The Name of the Village", "seal", 120, "A sari from Varanasi comes from Varanasi, and the law now says so.").all(&["ind_coop_shops"])
        .gives(&[R::Skill(Good::Consumer, 5), R::Site("fashion_house", P::Usual, 25), R::Gain(E::Cash, -20)]),
    focus("ind_micro_credit", ECO, "Forty Dollars and a Goat", "hand_coins", 130, "Women's groups borrow small sums and pay them back before the banks have found the form.").all(&["ind_hand_looms"])
        .gives(&[R::Group(G::Farmers, 6), R::Gain(E::PublicMood, 1), R::Gain(E::Income, -6), R::Group(G::Business, -4)]),
    focus("ind_hire_and_fire", ECO, "The Hundredth Worker", "users", 130, "Firms stop at ninety-nine because the hundredth cannot be dismissed. The number becomes three hundred.").all(&["ind_great_mills"])
        .gives(&[R::Law(S::FreeMarket), R::Gain(E::Production, 3), R::Group(G::Labour, -9), R::Unrest(4)]),
    focus("ind_worker_towns", ECO, "Dormitories by the Gate", "house", 140, "Girls from the south leave for the mills with one suitcase and return with a dowry of their own.").all(&["ind_great_mills"])
        .gives(&[R::Site("housing_estate", P::Coast, 30), R::Site("textile_mill", P::Coast, 30), R::Group(G::Faith, -6), R::Gain(E::Income, -3)]),
    focus("ind_fast_cloth", ECO, "From Field to Shelf in Six Weeks", "clock", 170, "Cotton, thread, cloth and shirt stand in one street. Foreign buyers wait at the end of it.").all(&["ind_worker_towns"]).needs(&[C::Finished(9)])
        .gives(&[R::Method("textile_mill", "Fast production"), R::Gain(E::Income, 9), R::Group(G::Labour, -6), R::World(-2)]),
    mission("ind_m_shirts", ECO, "Shirts for Other People", "t_shirt", "Clothes make up a fifth of exports.").any(&["ind_hand_looms", "ind_great_mills"])
        .needs(&[C::Sells("clothes", 20)]).within(2200).gives(&[R::Gain(E::Income, 7), R::Group(G::Labour, 4)]),
    focus("ind_own_wardrobe", ECO, "Dressed at Home", "storefront", 120, "The ships leave half empty. A billion people still need something to wear on feast days.").lost(&["ind_m_shirts"])
        .gives(&[R::Factory(Good::Consumer), R::Gain(E::Approval, 3), R::Gain(E::Income, -5), R::Group(G::Business, -5)]),
    mission("ind_m_tools", ECO, "Tools to Make the Tools", "gear", "The country makes as many machines as it uses.").all(&["ind_m_shirts"])
        .needs(&[C::Makes("machine_tools", 100)]).within(3200).gives(&[R::Skill(Good::Machinery, 4), R::Gain(E::Production, 2)]),
    focus("ind_second_hand", ECO, "Second-Hand Looms", "gear", 110, "Whole mills are taken apart in Europe, shipped in crates and put up again without the instructions.").lost(&["ind_m_tools"])
        .gives(&[R::Site("machine_works", P::Usual, 30), R::Region("europe", 2), R::Gain(E::Cash, -30)]),
    mission("ind_m_sets", ECO, "Made Here, Switched On Here", "television", "Three quarters of all electronics in use are made in the country.").all(&["ind_m_tools"])
        .needs(&[C::Makes("electronics", 75)]).within(4200).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 5)]),
    focus("ind_swadeshi", ECO, "Made in India First", "t_shirt", 140, "Protect local textile and steel producers from imports, against business objections.").all(&["growth_compact"]).not(&["ind_2"]) 
        .gives(&[R::Law(S::SelfReliance), R::Factory(Good::Consumer), R::Factory(Good::Steel), R::Group(G::Labour, 6), R::Group(G::Business, -5), R::Group(G::Farmers, 8), R::Gain(E::Procurement, 4)]),
    focus("ind_steel_belt", ECO, "Steel from the Mining East", "fire", 160, "New furnaces rise beside the old ones. The forest villages are asked after the map is printed.").any(&["ind_swadeshi", "ind_great_mills"])
        .gives(&[R::Site("steelworks", P::Poorest, 40), R::Method("steelworks", "Oxygen furnaces"), R::Unrest(5)]),
    focus("ind_1", ECO, "Golden Quadrilateral", "path", 170, "Build modern highways linking Delhi, Mumbai, Chennai and Kolkata.").all(&["growth_compact"]) 
        .gives(&[R::Tech("container_logistics"), R::Gain(E::Production, 2), R::Factory(Good::Vehicles)]).lean(8),
    focus("ind_freight_line", ECO, "Tracks for Goods Alone", "train", 200, "Coal trains no longer wait for the night express. They have waited since 1853.").all(&["ind_1"]).needs(&[C::Finished(13)])
        .gives(&[R::Project("rail_network"), R::Gain(E::Production, 2), R::Gain(E::Cash, -45)]),
    focus("ind_deep_ports", ECO, "Harbours for Large Ships", "anchor", 170, "Containers for India are unloaded in Colombo and come over in small boats. Two ports dig deeper.").any(&["ind_1", "ind_fast_cloth", "ind_great_market"])
        .gives(&[R::Method("port", "Container port"), R::Site("port", P::Coast, 30), R::Foothold("LKA", -5)]),
    focus("ind_pharmacy", ECO, "Generic Medicine Exports", "pill", 140, "Supply affordable medicines to poorer countries, despite foreign patent disputes.").all(&["export_offensive"]) 
        .gives(&[R::Factory(Good::Pharma), R::Region("africa", 4), R::Toward("USA", -4), R::Tech("genome_mapping")]).lean(6),
    focus("ind_lab_coats", ECO, "Our Own Molecules", "flask", 190, "Copying a pill takes three years and finding one takes twelve. Two firms decide to wait.").all(&["ind_pharmacy"]).any(&["ind_campus", "ind_exam_town", "ind_vaccines"]).needs(&[C::Finished(12)])
        .gives(&[R::Method("medicine_works", "Research medicines"), R::Gain(E::Research, 3), R::Toward("USA", 5), R::Region("africa", -3)]),
    focus("ind_small_car", ECO, "A Car for the Price of a Scooter", "car", 150, "A family of four rides on one scooter in the rain. An engineer has been drawing since.").any(&["ind_1", "ind_great_mills"])
        .gives(&[R::Factory(Good::Vehicles), R::Gain(E::PublicMood, 1), R::Gain(E::EnergyCapacity, -4)]),
    focus("ind_make", ECO, "Industrial Expansion", "factory", 200, "Attract electronics and machine production and automate vehicle plants.").any(&["ind_swadeshi", "ind_fast_cloth", "ind_freight_line"]).needs(&[C::Finished(18)])
        .gives(&[R::Factory(Good::Electronics), R::Factory(Good::Machinery), R::Skill(Good::Vehicles, 4), R::Gain(E::Cash, -35)]),
    focus("ind_empty_orders", ECO, "No Ships This Month", "trend_down", 70, "Buyers abroad stop answering. The state buys school uniforms for two years in advance.").any(&["ind_hand_looms", "ind_great_mills"]).needs(&[C::PriceCrash])
        .gives(&[R::Unrest(-6), R::Group(G::Labour, 6), R::Gain(E::Cash, -40)]),
];

#[rustfmt::skip]
const FIELDS_AND_WATER: &[NationalFocus] = &[
    focus("ind_big_dams", ECO, "Temples of Concrete", "waves", 160, "A wall across the river gives light to cities and water to plains. The valley behind it has to move.").not(&["ind_small_tanks"])
        .gives(&[R::Site("hydro_power", P::Usual, 35), R::Spirit("ind_canal_land"), R::Letter("ind_gates", 420), R::Unrest(6), R::Group(G::Civic, -6)]),
    focus("ind_small_tanks", ECO, "A Pond for Every Village", "drop", 120, "Each village digs out its old tank and keeps the rain where it falls. Nobody cuts a ribbon.").not(&["ind_big_dams"])
        .gives(&[R::States("ind_village_water"), R::Group(G::Farmers, 6), R::Gain(E::Administration, -2), R::Gain(E::Cash, -15)]),
    focus("ind_moved_villages", ECO, "Land for Land", "house", 130, "Whoever lost a field gets one, on paper at once and on the ground a little later.").all(&["ind_big_dams"])
        .gives(&[R::Unrest(-8), R::Legitimacy(4), R::Gain(E::Cash, -35)]),
    focus("ind_link_rivers", ECO, "To Join the Rivers", "waves", 210, "Thirty canals would carry the floods of the north to the droughts of the south. Dhaka asks for the plans.").all(&["ind_moved_villages"]).needs(&[C::Finished(16)])
        .gives(&[R::Gain(E::FoodCapacity, 9), R::Gain(E::EnergyCapacity, 5), R::Gain(E::Cash, -50), R::Foothold("BGD", -14), R::Foothold("NPL", -6)]),
    focus("ind_salt_fields", ECO, "White Crust on the Canal Land", "warning", 110, "Too much water has brought up the salt. Drains are dull, and nobody has been paid to dig them.").all(&["ind_big_dams"])
        .gives(&[R::Gain(E::FoodCapacity, 4), R::Group(G::Farmers, 4), R::Gain(E::Income, -6), R::Gain(E::Cash, -20)]),
    focus("ind_well_rules", ECO, "How Deep May a Well Be?", "drop", 120, "The water under Punjab falls by an arm's length each year. A rule is made, and a pump hidden.").all(&["ind_small_tanks"])
        .gives(&[R::Gain(E::FoodCapacity, 5), R::Group(G::Farmers, -7), R::Group(G::Civic, 4)]),
    focus("ind_womens_water", ECO, "The Women's Committee", "users_three", 110, "They know how far the well is. They now decide where the next one goes.").all(&["ind_small_tanks"])
        .gives(&[R::Gain(E::Approval, 4), R::Group(G::Civic, 6), R::Group(G::Faith, -5)]),
    focus("ind_green_hills", ECO, "Trees on the Bare Hills", "tree", 180, "Goats are kept out for five years. Then the springs come back, and so do the goats.").all(&["ind_womens_water"]).needs(&[C::Spread("ind_village_water", 60)])
        .gives(&[R::Gain(E::FoodCapacity, 5), R::Gain(E::Prestige, 4), R::Site("logging", P::Poorest, 20), R::Group(G::Farmers, -5)]),
    focus("ind_farm_laws", ECO, "Agricultural Market Reform", "tractor", 170, "Let private buyers compete with state markets, at the risk of large farmers' protests.").all(&["harvest_guarantee"]).not(&["ind_fair_price"]).needs(&[C::Finished(19)]) 
        .gives(&[R::Gain(E::Income, 9), R::Group(G::Farmers, -10), R::Unrest(7), R::Tech("precision_farming")]),
    focus("ind_fair_price", ECO, "Guaranteed Crop Prices", "hand_coins", 160, "Buy grain at fixed prices to protect farmers, at high public cost.").all(&["harvest_guarantee"]).not(&["ind_farm_laws"]).needs(&[C::Finished(19)]) 
        .gives(&[R::Group(G::Farmers, 10), R::Gain(E::FoodCapacity, 4), R::Gain(E::Income, -7), R::Party(10)]),
    focus("ind_farm_protest", ECO, "Tractors on the Ring Road", "tractor", 60, "They have brought cooking pots and blankets, and mean to stay until the law does not.").all(&["ind_farm_laws"]).needs(&[C::UnrestAbove(25)])
        .gives(&[R::Unrest(-12), R::Group(G::Farmers, 7), R::Party(-10), R::Gain(E::Income, -6)]),
    focus("ind_milk_round", ECO, "Two Litres at Dawn", "drop", 130, "A farmer with two buffaloes brings milk to the village scale and is paid the same evening.").all(&["harvest_guarantee"])
        .gives(&[R::Method("ranch", "Tractors and fertiliser"), R::Group(G::Farmers, 5), R::Gain(E::Cash, -20)]),
    focus("ind_ration_card", ECO, "The Ration Card", "receipt", 130, "Rice at a tenth of its price for whoever is poor. The list of the poor has many landlords on it.").all(&["harvest_guarantee"])
        .gives(&[R::Reserve("grain", 60), R::Gain(E::Approval, 6), R::Gain(E::Income, -9)]),
    focus("ind_late_rain", ECO, "The Rain Comes Late", "wind", 60, "In June the sky is empty. The grain stores are opened before the first march.").any(&["ind_ration_card", "ind_milk_round"]).needs(&[C::Any(&[C::UnrestAbove(30), C::PriceCrash])])
        .gives(&[R::Unrest(-7), R::Group(G::Farmers, 6), R::Gain(E::Cash, -40)]),
    mission("ind_m_grain", ECO, "Nobody Else's Wheat", "grains", "The country grows a tenth more grain than it uses.").all(&["harvest_guarantee"])
        .needs(&[C::Makes("grain", 110)]).within(2500).gives(&[R::Gain(E::FoodCapacity, 4), R::Gain(E::Prestige, 4)]),
    focus("ind_wheat_ships", ECO, "Wheat Ships Once More", "anchor", 90, "The last time was in the sixties, and people remember who sent them and what they asked.").lost(&["ind_m_grain"])
        .gives(&[R::Reserve("grain", 90), R::Toward("USA", 5), R::Gain(E::Prestige, -5), R::Gain(E::Cash, -20)]),
    mission("ind_m_power", ECO, "Light after Seven", "lightbulb", "The country digs nine tenths of the coal it burns.").all(&["ind_m_grain"])
        .needs(&[C::Makes("coal", 90)]).within(4000).gives(&[R::Gain(E::EnergyCapacity, 4), R::Gain(E::PublicMood, 1)]),
    focus("ind_coal_rail", ECO, "Coal without Contractors", "train", 140, "The mines belong to the state and the night to others. Cameras go up at the pit mouth.").all(&["energy_security"])
        .gives(&[R::Method("coal_mine", "Mechanised mining"), R::Site("coal_mine", P::Usual, 35), R::Unrest(4)]),
    focus("ind_sun_deserts", ECO, "Desert Solar Power", "leaf", 190, "Build large solar plants in the Thar Desert.").all(&["energy_security"]).needs(&[C::Finished(13)]) 
        .gives(&[R::Tech("cheap_solar"), R::Gain(E::EnergyCapacity, 8), R::Law(S::GreenTransition)]),
    focus("ind_rivers", ECO, "Ganges Clean-Up", "waves", 190, "Treat sewage and industrial waste before it enters the river.").any(&["ind_small_tanks", "ind_salt_fields", "ind_sun_deserts"]).needs(&[C::Finished(20)])
        .gives(&[R::Law(S::CleanAir), R::Project("desalination_works"), R::Group(G::Faith, 5), R::Group(G::Business, -4)]),
    focus("ind_toilets", SOC, "Rural Sanitation Programme", "drop", 170, "Build household toilets to improve health, safety and school attendance.").any(&["ind_womens_water", "ind_ration_card"]).needs(&[C::Finished(16)])
        .gives(&[R::Gain(E::Approval, 7), R::Group(G::Civic, 5), R::Gain(E::Cash, -30)]),
];

#[rustfmt::skip]
const FAITH_AND_EQUALITY: &[NationalFocus] = &[
    focus("ind_many_faiths", SOC, "Secular Republic", "users_four", 120, "Defend equal treatment of all faiths, calming tension at home and in the region.").all(&["social_contract"]).not(&["ind_majority"])
        .gives(&[R::Unrest(-7), R::Legitimacy(6), R::Group(G::Faith, -4), R::Region("south_asia", 3), R::Party(-5), R::Group(G::Security, -4)]),
    focus("ind_majority", SOC, "Majority Nationalism", "megaphone", 110, "Mobilise Hindu voters for the governing party, raising unrest and weakening the rule of law.").all(&["social_contract"]).not(&["ind_many_faiths"]) 
        .gives(&[R::Party(20), R::Group(G::Faith, 10), R::Group(G::Civic, -10), R::Unrest(9), R::Legitimacy(-6), R::Region("south_asia", -4), R::Group(G::Security, 6), R::Loyalty(5)]).lean(-4),
    focus("ind_riot_courts", STA, "Courts for the Riots", "gavel", 130, "Witnesses speak behind a screen. Some of the accused sit in an assembly.").all(&["ind_many_faiths"])
        .gives(&[R::Law(S::IndependentCourts), R::Legitimacy(6), R::Party(-9)]),
    focus("ind_shared_feast", SOC, "Two Feasts in One Week", "star", 90, "The holidays fall together this year. Both processions want the same street, and get it in turn.").all(&["ind_many_faiths"])
        .gives(&[R::Unrest(-5), R::Gain(E::PublicMood, 1), R::Group(G::Security, -4), R::Gain(E::Cash, -10)]),
    focus("ind_temple_plan", SOC, "The Disputed Ground", "castle_turret", 110, "A court has sealed the site for years. A minister lays a stone beside it and smiles for the cameras.").all(&["ind_majority"])
        .gives(&[R::Group(G::Faith, 10), R::Party(12), R::Unrest(8), R::World(-3)]),
    focus("ind_school_books", SOC, "New Pages for the History Book", "book", 120, "The emperors get shorter chapters. Teachers keep the old edition in the cupboard.").all(&["ind_majority"])
        .gives(&[R::Law(S::FaithSchools), R::Loyalty(7), R::Gain(E::Research, -3)]),
    focus("ind_one_code", SOC, "One Law for Every Marriage", "scales", 170, "Each faith has had its own rules for marriage and land. Now there is one, and nobody likes all of it.").any(&["ind_many_faiths", "ind_temple_plan"]).needs(&[C::Finished(13)])
        .gives(&[R::Law(S::EqualRights), R::Group(G::Faith, -7), R::Legitimacy(4)]),
    // Who gets a desk.
    focus("ind_reserved_desks", SOC, "Half the Desks", "student", 120, "Places at colleges are kept for castes that never had one. In the capital, students block a crossing.").all(&["social_contract"]).not(&["ind_marks_only"])
        .gives(&[R::Group(G::Labour, 7), R::Gain(E::Approval, 4), R::Party(8), R::Group(G::Professionals, -8), R::Unrest(3)]),
    focus("ind_marks_only", SOC, "Marks and Nothing Else", "list", 110, "One examination decides, for everybody and in one morning. Coaching schools open in every street.").all(&["social_contract"]).not(&["ind_reserved_desks"])
        .gives(&[R::Gain(E::Research, 4), R::Group(G::Professionals, 7), R::Group(G::Labour, -7), R::Gain(E::Approval, -3)]),
    focus("ind_first_doctor", SOC, "The First Doctor of Her Village", "first_aid", 160, "She went to college on a reserved place. Those who will not take water from her take pills.").all(&["ind_reserved_desks"])
        .gives(&[R::Site("hospital", P::Poorest, 30), R::Gain(E::PublicMood, 1), R::Group(G::Faith, -5)]),
    focus("ind_exam_town", SOC, "A Town of Examinations", "book", 150, "Two hundred thousand pupils rent a bed and a lamp. One in a hundred gets in.").all(&["ind_marks_only"])
        .gives(&[R::Site("school", P::Usual, 30), R::Gain(E::Research, 3), R::Gain(E::PublicMood, -1)]),
    focus("ind_womens_seats", STA, "Every Third Seat", "users_three", 150, "Village councils must elect women to a third of their seats. Some husbands come to the first meeting.").all(&["open_government"])
        .gives(&[R::Law(S::ElectedCouncils), R::Group(G::Civic, 6), R::Group(G::Faith, -6), R::Wing(Wing::Reform, 5)]),
    focus("ind_schools", SOC, "Girls' Education", "student", 150, "Provide school meals, sanitation and transport so that more girls finish school.").all(&["social_contract"]) 
        .gives(&[R::Law(S::NationalSchools), R::Gain(E::PublicMood, 1), R::Gain(E::Research, 2), R::Gain(E::Cash, -30)]).lean(8),
    focus("ind_vaccines", SOC, "Polio Eradication", "first_aid", 150, "Send vaccination teams to every district to end polio transmission.").all(&["ind_schools"]) 
        .gives(&[R::Tech("universal_vaccination"), R::Project("vaccine_programme"), R::Gain(E::Prestige, 5), R::Gain(E::Cash, -25)]),
    focus("ind_identity", SOC, "National Identity Numbers", "fingerprint", 170, "Issue secure identity numbers to widen access to banks and public services.").any(&["ind_schools", "ind_many_faiths", "ind_majority"]).needs(&[C::Finished(11)])
        .gives(&[R::Tech("electronic_government"), R::Gain(E::Administration, 5), R::Gain(E::Income, 7), R::Group(G::Civic, -5)]),
    focus("ind_dividend", SOC, "Youth Jobs Plan", "users", 200, "Expand universities and training for the large number of young jobseekers.").any(&["ind_identity", "ind_exam_town", "ind_first_doctor"]).needs(&[C::Finished(15)])
        .gives(&[R::Spirit("ind_youth"), R::Law(S::OpenUniversities), R::Gain(E::Cash, -30)]),
    focus("ind_health_card", SOC, "A Card for the Hospital", "first_aid", 180, "Willing states pay the hospital bill of the poorest. The first operation is a cataract.").all(&["ind_vaccines"]).needs(&[C::Finished(14)])
        .gives(&[R::States("ind_health_cover"), R::Law(S::HealthFunds), R::Gain(E::Income, -6)]),
    // Who governs.
    focus("ind_coalition", STA, "Coalition Government", "handshake", 100, "Share power among national and regional parties to secure a majority.").all(&["open_government"]).open(&[C::Elected]).not(&["ind_strong_centre"])
        .gives(&[R::Gain(E::LegislativeSupport, 8), R::Legitimacy(4), R::Wing(Wing::Centre, 6), R::Gain(E::Income, -3)]).lean(6),
    focus("ind_strong_centre", STA, "Stronger Central Government", "gavel", 120, "Shift powers from the states to Delhi, at the risk of regional protest.").all(&["open_government"]).not(&["ind_coalition"]) 
        .gives(&[R::Gain(E::Administration, 6), R::Party(8), R::Unrest(4), R::Law(S::Gendarmerie)]),
    focus("ind_common_plan", STA, "The Common Programme", "handshake", 110, "Twenty-two parties sign eleven pages. Each has its own idea of page seven.").all(&["ind_coalition"]).open(&[C::Elected])
        .gives(&[R::Gain(E::LegislativeSupport, 7), R::Gain(E::Influence, 20), R::Gain(E::Income, -5), R::Group(G::Business, -4)]),
    focus("ind_governors_rule", STA, "Rule from Delhi", "lock", 90, "An elected state government is dismissed for disorder. The governor moves in with two suitcases.").all(&["ind_strong_centre"]).needs(&[C::UnrestAbove(25)])
        .gives(&[R::Unrest(-10), R::Gain(E::Administration, 3), R::Legitimacy(-7)]),
    focus("ind_red_corridor", STA, "The Forest with Its Own Courts", "tree", 160, "Rebels hold the hills where the ore is. Roads, schools and police posts go in, in that order.").any(&["ind_strong_centre", "ind_coalition"])
        .gives(&[R::Site("school", P::Restive, 20), R::Law(S::Gendarmerie), R::Unrest(-6), R::Gain(E::Cash, -30)]),
    focus("ind_midnight_order", STA, "State of Emergency", "siren", 60, "Suspend elections and civil liberties to suppress unrest.").open(&[C::Unelected]) 
        .gives(&[R::Spirit("ind_emergency"), R::Unrest(-8), R::World(-6)]),
    focus("ind_ballot_returns", STA, "Return to Elections", "scroll", 90, "End emergency rule and hold national elections.").open(&[C::Unelected]) 
        .gives(&[R::Law(S::ParliamentaryRule), R::Gain(E::Approval, 8), R::World(5)]).lean(18),
    focus("ind_hundred", STA, "Centenary Plan", "hourglass", 210, "Set long-term goals for education and research before independence reaches its centenary.").any(&["ind_one_code", "ind_health_card", "ind_dividend"]).needs(&[C::Finished(24)])
        .gives(&[R::Law(S::OpenUniversities), R::Gain(E::Research, 4), R::Legitimacy(6), R::Unrest(-6), R::Gain(E::Income, -6)]),
];

#[rustfmt::skip]
const NEIGHBOURHOOD: &[NationalFocus] = &[
    focus("ind_strategic_partner", WOR, "Partnership with Washington", "handshake", 150, "Deepen trade and technology ties with the United States, at some cost with China and Russia.").all(&["foreign_service"]).not(&["ind_old_friend"]).open(&[C::Elected]) 
        .gives(&[R::Toward("USA", 14), R::Treaty("USA", D::Trade, D::Technology), R::Toward("CHN", -6), R::Toward("RUS", -4), R::Group(G::Labour, -5)]),
    focus("ind_old_friend", WOR, "Partnership with Moscow", "handshake", 130, "Renew arms, trade and security ties with Russia.").all(&["foreign_service"]).not(&["ind_strategic_partner"])
        .gives(&[R::Offer("RUS", Pact::Alliance), R::Treaty("RUS", D::Trade, D::Arms), R::Toward("USA", -4), R::Gain(E::Income, -4), R::Gain(E::Procurement, 6), R::Group(G::Security, 7)]),
    focus("ind_atom_deal", WOR, "Fuel for Inspections", "scales", 190, "Foreign inspectors may visit the civil reactors, and uranium comes in return. The coalition nearly falls.").all(&["ind_strategic_partner"]).needs(&[C::Friend("USA", 25), C::Finished(9)])
        .gives(&[R::Site("nuclear_power", P::Usual, 40), R::Toward("USA", 8), R::Gain(E::LegislativeSupport, -6), R::Group(G::Security, -4)]),
    focus("ind_diaspora_vote", WOR, "Cousins in America", "users_four", 110, "Doctors, motel owners and engineers hold a dinner. Six congressmen come, and two can dance.").all(&["ind_strategic_partner"])
        .gives(&[R::Toward("USA", 6), R::Gain(E::Income, 6), R::Toward("CHN", -5), R::Group(G::Labour, -3)]),
    focus("ind_sister_arms", WOR, "Built under Licence", "wrench", 150, "The tanks are drawn in the Urals and welded in Tamil Nadu. The manual is in two alphabets.").all(&["ind_old_friend"])
        .gives(&[R::Site("tank_works", P::Usual, 25), R::Gain(E::Procurement, 5), R::Toward("USA", -5)]),
    focus("ind_oil_abroad", WOR, "Wells in Cold Water", "drop", 140, "The state oil company buys a fifth of a field off Sakhalin. The engineers buy coats.").all(&["ind_old_friend"])
        .gives(&[R::Treaty("RUS", D::Energy, D::Investment), R::Gain(E::EnergyCapacity, 5), R::Gain(E::Cash, -40)]),
    focus("ind_four_corners", WOR, "Four-Power Partnership", "compass", 180, "Work with the United States, Japan and Australia on Indian Ocean security.").any(&["ind_atom_deal", "ind_diaspora_vote"]).not(&["ind_own_pole"]).needs(&[C::Cold("CHN", -15)])
        .gives(&[R::Toward("USA", 8), R::Toward("JPN", 8), R::Toward("CHN", -7), R::Treaty("USA", D::Trade, D::Technology), R::Gain(E::Navy, 5), R::Skill(Good::Electronics, 3)]),
    focus("ind_own_pole", WOR, "Strategic Autonomy", "star", 180, "Keep separate energy and defence partnerships without joining a formal bloc.").any(&["ind_old_friend", "ind_voice_south"]).not(&["ind_four_corners"]).needs(&[C::Friend("RUS", 40)])
        .gives(&[R::World(4), R::Toward("RUS", 5), R::Gain(E::InfluenceGain, 5), R::Gain(E::Prestige, 4), R::Gain(E::Income, -5), R::Gain(E::Navy, -2)]).lean(5),
    focus("ind_3", WOR, "Look East Policy", "globe", 130, "Expand trade and diplomatic ties with Japan, Myanmar and South-East Asia.").all(&["foreign_service"]) 
        .gives(&[R::Region("southeast_asia", 5), R::Toward("JPN", 8), R::Offer("JPN", Pact::Trade), R::Toward("MMR", 8), R::Gain(E::Cash, -10)]).lean(8),
    focus("ind_bus", WOR, "Kashmir Bus Service", "steering_wheel", 150, "Open a bus route across the line of control to support talks with Pakistan.").all(&["summit_circuit"]).not(&["ind_hard_line"])
        .gives(&[R::Talks(F::Kashmir, 20), R::Heat(F::Kashmir, -14), R::Foothold("PAK", 8), R::Letter("ind_attack", 700), R::Group(G::Security, -4)]).lean(4),
    focus("ind_hard_line", WOR, "Hard Line on Kashmir", "barricade", 110, "Suspend talks and strengthen border forces, raising tension in the valley.").all(&["force_review"]).not(&["ind_bus"]) 
        .gives(&[R::Heat(F::Kashmir, 12), R::Gain(E::Readiness, 12), R::Group(G::Security, 6), R::Party(8), R::Infamy(4)]),
    focus("ind_cricket", WOR, "Five Matches in Lahore", "flag_banner", 80, "Visiting supporters find that taxi drivers refuse their money. The governments find it harder to refuse talks.").all(&["ind_bus"])
        .gives(&[R::Talks(F::Kashmir, 8), R::Foothold("PAK", 8), R::Gain(E::PublicMood, 1), R::Party(-6)]),
    focus("ind_soft_border", WOR, "A Border of Little Importance", "path", 200, "Apples and families cross on two days of the week. The line stays where it is, and matters less.").all(&["ind_cricket"]).needs(&[C::Quiet(F::Kashmir, 45), C::Finished(13)])
        .gives(&[R::Talks(F::Kashmir, 20), R::Heat(F::Kashmir, -12), R::Unrest(-4), R::Group(G::Security, -8)]),
    focus("ind_cut_water", WOR, "The Treaty on Six Rivers", "waves", 110, "It has outlived three wars. A minister says aloud that it could be read again.").all(&["ind_hard_line"])
        .gives(&[R::Gain(E::FoodCapacity, 4), R::Party(8), R::Heat(F::Kashmir, 10), R::Infamy(5)]),
    focus("ind_fence", WOR, "A Fence with Lamps", "barricade", 140, "It can be seen from orbit. Shepherds now need a permit for the other half of the meadow.").all(&["ind_hard_line"])
        .gives(&[R::Gain(E::Readiness, 8), R::Unrest(-4), R::Gain(E::Cash, -30), R::Foothold("BGD", -6)]),
    focus("ind_neighbourhood", WOR, "Neighbourhood First", "house", 150, "Offer development aid and infrastructure to Bangladesh, Nepal and other neighbours.").any(&["ind_bus", "ind_3"])
        .gives(&[R::Region("south_asia", 7), R::Foothold("BGD", 10), R::Foothold("NPL", 10), R::Gain(E::Income, -6), R::Group(G::Security, -5)]),
    mission("ind_ocean", WOR, "Indian Ocean Leadership", "waves", "Hold three South Asian states in the sphere.").all(&["ind_neighbourhood"]).needs(&[C::Region("south_asia", 3)]).within(3600)
        .gives(&[R::Gain(E::Navy, 6), R::Gain(E::InfluenceGain, 5)]),
    mission("ind_valley", WOR, "Calm in Kashmir", "mountains", "See the Kashmir dispute cool below thirty, or settled.").all(&["ind_bus"]) .needs(&[C::Quiet(F::Kashmir, 30)])
        .gives(&[R::Gain(E::PublicMood, 2), R::Gain(E::Prestige, 8), R::Gain(E::Procurement, 4)]),
    focus("ind_delta_water", WOR, "Half the Ganges", "drop", 120, "Dhaka gets its share in the dry months, measured by two engineers who do not speak to each other.").all(&["ind_neighbourhood"])
        .gives(&[R::Foothold("BGD", 14), R::Region("south_asia", 3), R::Group(G::Farmers, -6)]),
    mission("ind_m_region", WOR, "Trade without Armour", "handshake", "Five countries have a trade agreement with us.").all(&["ind_ocean"])
        .needs(&[C::TradePartners(5)]).within(3000).gives(&[R::Gain(E::Income, 8), R::Region("south_asia", 4)]),
    focus("ind_big_brother", WOR, "The Large Neighbour", "compass", 120, "The small ones prefer a friend further away. The embassy is told to listen for a year.").lost(&["ind_ocean"])
        .gives(&[R::Gain(E::EnvoyEffect, 6), R::Infamy(-5), R::Gain(E::Prestige, -4)]),
    focus("ind_persian_port", WOR, "A Port beyond Pakistan", "anchor", 160, "Goods for Kabul go round by the Iranian coast. Washington asks for a list of them.").any(&["ind_3", "ind_old_friend"])
        .gives(&[R::Toward("IRN", 10), R::Foothold("AFG", 12), R::Toward("USA", -5), R::Gain(E::Cash, -20)]),
    focus("ind_voice_south", WOR, "Voice of the Global South", "megaphone", 200, "Represent developing countries in international negotiations.").any(&["ind_old_friend", "ind_strategic_partner", "ind_persian_port"]).needs(&[C::Finished(23)])
        .gives(&[R::Gain(E::EnvoySlots, 1), R::World(4), R::Region("africa", 4), R::Gain(E::Income, -5), R::Toward("USA", -6)]),
];

#[rustfmt::skip]
const ATOM_SEA_AND_SPACE: &[NationalFocus] = &[
    focus("ind_restraint", ARM, "Minimum Deterrence", "scales", 110, "Keep a small nuclear force and a pledge not to use it first.").all(&["force_review"]).not(&["ind_open_test"]) 
        .gives(&[R::Heat(F::Kashmir, -6), R::Toward("USA", 6), R::Toward("JPN", 6), R::Gain(E::Prestige, 3), R::Group(G::Security, -5), R::Party(-6)]).lean(5),
    focus("ind_open_test", ARM, "Further Nuclear Tests", "warning", 120, "Test new weapons to strengthen deterrence, provoking Pakistan and foreign governments.").all(&["force_review"]).not(&["ind_restraint"]) 
        .gives(&[R::Gain(E::Prestige, 6), R::Gain(E::Combat, 3), R::Heat(F::Kashmir, 10), R::Toward("USA", -10), R::Toward("JPN", -12), R::Infamy(5), R::Group(G::Security, 9), R::Party(12), R::Gain(E::Readiness, 6)]),
    focus("ind_no_first", ARM, "Never the First", "scales", 110, "The pledge fits on one page. The generals ask for a second page with exceptions.").all(&["ind_restraint"])
        .gives(&[R::World(5), R::Infamy(-6), R::Gain(E::Combat, -2)]),
    focus("ind_civil_atom", ARM, "Thorium from the Beach", "atom", 200, "The black sand of Kerala could light the country for centuries. It has been able to since 1954.").any(&["ind_restraint", "ind_atom_deal"]).needs(&[C::Finished(13)])
        .gives(&[R::Site("nuclear_power", P::Coast, 35), R::Gain(E::Research, 4), R::Gain(E::Cash, -35)]),
    focus("ind_long_arrow", ARM, "A Missile for the Far Side", "rocket_launch", 170, "It can reach Beijing, which is not mentioned, and is named after fire.").all(&["ind_open_test"])
        .gives(&[R::Site("missile_works", P::Usual, 25), R::Gain(E::Combat, 4), R::Toward("CHN", -10), R::Gain(E::Cash, -30)]),
    focus("ind_sanction_years", ARM, "The Years of Sanctions", "lock", 110, "No parts come from abroad. A laboratory in Pune learns to make what it used to order.").all(&["ind_open_test"])
        .gives(&[R::Gain(E::Research, 4), R::Gain(E::Procurement, 4), R::Gain(E::Income, -8), R::Group(G::Professionals, -5)]),
    focus("ind_third_leg", ARM, "The Boat That Waits", "sailboat", 210, "Somewhere under the Bay of Bengal a crew reads old newspapers and hopes never to be needed.").any(&["ind_long_arrow", "ind_no_first"]).needs(&[C::Finished(17)])
        .gives(&[R::Tech("silent_submarines"), R::Gain(E::Navy, 7), R::Gain(E::Tension, 3), R::Gain(E::Cash, -35)]),
    // The sea or the mountains.
    focus("ind_carrier", ARM, "Aircraft Carrier Programme", "anchor", 190, "Build an aircraft carrier in Kochi and expand the escort fleet.").any(&["joint_command", "ind_restraint"]).not(&["ind_mountain_corps"])
        .gives(&[R::Gain(E::Navy, 12), R::Tech("missile_ships"), R::Gain(E::Cash, -40)]),
    focus("ind_mountain_corps", ARM, "Mountain Corps", "mountains", 150, "Raise specialised troops and build roads for the Himalayan border.").all(&["joint_command"]).not(&["ind_carrier"])
        .gives(&[R::Doctrine(Doctrine::Depth), R::Gain(E::Army, 6), R::Commander, R::Toward("CHN", -4), R::Gain(E::Cash, -25)]),
    focus("ind_island_base", ARM, "The Airstrip on the Nicobars", "airplane", 150, "Every tanker for the east passes the islands. The turtles passed first and have been promised a beach.").all(&["ind_carrier"])
        .gives(&[R::Gain(E::Navy, 5), R::Gain(E::Air, 4), R::Region("southeast_asia", 3), R::Toward("CHN", -6), R::Gain(E::Cash, -20)]),
    focus("ind_glacier", ARM, "Six Thousand Metres", "mountains", 140, "More soldiers are lost to the cold than to the enemy. They get better boots and a telephone.").all(&["ind_mountain_corps"])
        .gives(&[R::Gain(E::Army, 6), R::Group(G::Security, 7), R::Heat(F::Kashmir, 5), R::Gain(E::Income, -4), R::Gain(E::Cash, -20)]),
    focus("ind_border_roads", ARM, "Roads to the Roof", "path", 170, "The other side has a railway. This side has mules, and now a tunnel.").all(&["ind_mountain_corps"])
        .gives(&[R::Site("haulage", P::Restive, 30), R::Gain(E::Readiness, 9), R::Toward("CHN", -6)]),
    focus("ind_jawan_pay", ARM, "One Rank, One Pension", "hand_coins", 120, "Old soldiers have sat at the observatory with their medals for eighty days.").all(&["force_review"])
        .gives(&[R::Group(G::Security, 9), R::Gain(E::Readiness, 5), R::Gain(E::Income, -9)]),
    focus("ind_women_wings", ARM, "Her Own Cockpit", "airplane", 120, "Three women fly fighters. Their squadron has one changing room and a new timetable.").all(&["force_review"])
        .gives(&[R::Gain(E::Air, 5), R::Group(G::Civic, 5), R::Group(G::Faith, -5), R::Gain(E::Cash, -10)]),
    focus("ind_own_jet", ARM, "Thirty Years of a Small Fighter", "airplane", 190, "The first drawing is older than the pilots. It flies.").any(&["ind_women_wings", "ind_sanction_years"]).needs(&[C::Finished(12)])
        .gives(&[R::Site("aircraft_works", P::Usual, 30), R::Gain(E::Air, 6), R::Skill(Good::Machinery, 3), R::Toward("RUS", -5)]),
    focus("ind_after_raid", ARM, "After the Raid", "siren", 60, "Gunmen reached the steps of parliament. Half a million soldiers move to the border and wait for an order.").all(&["force_review"]).needs(&[C::Any(&[C::TensionAbove(40), C::Hot(F::Kashmir, 60)])])
        .gives(&[R::Gain(E::Readiness, 14), R::Party(8), R::Gain(E::Tension, 5), R::Gain(E::Cash, -30)]),
    focus("ind_coast_eyes", ARM, "Fishermen with Radios", "broadcast", 110, "Ten thousand boats watch the coast for nothing, which is the only price the ministry could pay.").all(&["listening_posts"]).needs(&[C::TensionAbove(35)])
        .gives(&[R::Service(B::HumanSources, 8), R::Group(G::Farmers, 3), R::Group(G::Security, -4)]),
    // Cheap rockets.
    focus("ind_bullock_rocket", ARM, "The Satellite on the Ox Cart", "rocket_launch", 130, "There is a photograph. The engineers are tired of it and proud of it.").all(&["force_review"])
        .gives(&[R::Gain(E::Research, 3), R::Gain(E::Prestige, 4), R::Gain(E::Cash, -30)]),
    focus("ind_weather_eye", ARM, "An Eye on the Monsoon", "eye", 140, "A satellite sees the cyclone four days early. A million people walk inland and come back.").all(&["ind_bullock_rocket"])
        .gives(&[R::Tech("earth_observation"), R::Gain(E::FoodCapacity, 3), R::Gain(E::Approval, 4), R::Gain(E::Income, -5), R::Gain(E::Cash, -20)]),
    focus("ind_launch_trade", ARM, "Seats on a Cheap Rocket", "hand_coins", 160, "A hundred small satellites from twenty countries go up on one morning, at half the usual fare.").all(&["ind_bullock_rocket"]).needs(&[C::Finished(10)])
        .gives(&[R::Gain(E::Income, 8), R::Toward("USA", 4), R::Group(G::Security, -5)]),
    focus("ind_moon", ARM, "Lunar Probe", "rocket_launch", 200, "Send a low-cost scientific probe to the Moon.").any(&["ind_weather_eye", "ind_launch_trade"]).needs(&[C::Finished(13)])
        .gives(&[R::Tech("satellite_navigation"), R::Gain(E::Prestige, 7), R::Gain(E::Research, 3), R::Gain(E::Cash, -35)]).lean(6),
    focus("ind_red_planet", ARM, "Mars for the Price of a Film", "star", 210, "The probe costs less than a film about a probe. The film is better known.").all(&["ind_moon"])
        .gives(&[R::Gain(E::Prestige, 10), R::Research(200), R::Gain(E::Approval, -4), R::Gain(E::Cash, -35)]),
];

#[rustfmt::skip]
pub(super) const LARGE: FocusLarge = FocusLarge {
    country: "IND",
    // Every focus of the earlier plan has a place in the arcs.
    without: &[],
    arcs: &[
        FocusArc { name: "States and Services", icon: "cpu", limb: ECO, focuses: STATES_AND_SERVICES, shared: &[
            at("growth_compact", ECO, &[], &["ind_one_market", "ind_many_states"]),
        ] },
        FocusArc { name: "Factories and Cotton", icon: "factory", limb: ECO, focuses: FACTORIES_AND_COTTON, shared: &[
            at("export_offensive", ECO, &[], &["ind_hand_looms", "ind_great_mills"]),
        ] },
        FocusArc { name: "Fields, Water and Food", icon: "grains", limb: ECO, focuses: FIELDS_AND_WATER, shared: &[
            at("harvest_guarantee", ECO, &[], &[]), at("energy_security", ECO, &[], &["ind_big_dams", "ind_small_tanks"]),
        ] },
        FocusArc { name: "Faith and Equality", icon: "scales", limb: SOC, focuses: FAITH_AND_EQUALITY, shared: &[
            at("social_contract", SOC, &[], &[]), at("open_government", STA, &[], &[]), at("civil_service", STA, &[], &["ind_coalition", "ind_strong_centre"]),
        ] },
        FocusArc { name: "The Neighbourhood", icon: "globe", limb: WOR, focuses: NEIGHBOURHOOD, shared: &[
            at("foreign_service", WOR, &[], &[]), at("summit_circuit", WOR, &["foreign_service"], &[]),
        ] },
        FocusArc { name: "Atom, Sea and Space", icon: "atom", limb: ARM, focuses: ATOM_SEA_AND_SPACE, shared: &[
            at("force_review", ARM, &[], &[]), at("joint_command", ARM, &["force_review"], &[]), at("listening_posts", STA, &[], &[]),
        ] },
    ],
};

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "IND",
    motto: "The largest democracy, growing unevenly",
    limbs: ["Economy and Infrastructure", "Society", "The House", "Foreign Policy", "Defence"],
    trunk: [
        local("End of the Licence System", "Cut the permits needed to open or expand a business.", &[]),
        local("Village Electrification", "Connect rural households to a reliable electricity supply.", &[]),
        local("Second Green Revolution", "Improve seeds, irrigation and grain storage to raise harvests.", &[R::Tech("drip_irrigation")]),
        local("Export Zones", "Give exporters reliable power and simpler rules in special zones.", &[R::Factory(Good::Pharma)]),
        local("Right to Information", "Give citizens a legal right to request government records.", &[R::Group(G::Civic, 5)]),
        local("Civil Service Reform", "Modernise recruitment and procedures in the national administrative service.", &[]),
        local("Rural Work Guarantee", "Offer paid public work to rural households that need it.", &[R::Group(G::Farmers, 5)]),
        local("Diaspora Outreach", "Use embassies to build investment and political links with Indians abroad.", &[]),
        local("Non-Aligned Diplomacy", "Keep good relations with rival powers and work closely with South Africa and Brazil.", &[R::Toward("ZAF", 4), R::Toward("BRA", 4)]),
        local("External Intelligence", "Expand the Research and Analysis Wing's sources and technical staff.", &[]),
        local("High-Altitude Warfare Review", "Apply the lessons of the 1999 Kargil war to mountain troops and supply.", &[]),
        local("Chief of Defence Staff", "Place joint planning for the three services under one senior officer.", &[]),
    ],
    late: super::late::IND,
    // Everything of its own stands in the arcs.
    own: &[],
    spirits: &[
        spirit("ind_permit", "Licence and Permit Rules", "file_text", "Complex licences delay investment and production.", &[(E::Income, -6), (E::Production, -1)], End::Years(6)).opening(),
        spirit("ind_back_office", "Outsourced Services Boom", "device_mobile", "Foreign firms are moving software and support work to Indian cities.", &[(E::Income, 12), (E::Research, 2)], End::Years(15)),
        spirit("ind_youth", "Young Workforce", "users", "A growing number of trained young workers supports production.", &[(E::Production, 3), (E::PublicMood, 1)], End::Years(12)),
        spirit("ind_emergency", "State of Emergency", "siren", "Censorship and detention suppress opposition and public debate.", &[(E::Covert, 10), (E::PublicMood, -2)], End::Rule),
        spirit("ind_code_cart", "Digital Payments Network", "device_mobile", "Low-cost transfers bring small traders into the formal economy.", &[(E::Income, 9), (E::PublicMood, 1)], End::Years(15)),
        spirit("ind_one_rulebook", "One Rulebook", "book", "Rules written in the capital hold from Kerala to Assam.", &[(E::Income, 9), (E::Procurement, 2), (E::PublicMood, -1)], End::Years(12)).pulls(&[(Pull::Heavy, 120), (Pull::Homes, 80)]),
        spirit("ind_state_race", "The Race of the States", "map", "States lower their taxes, build roads and praise themselves abroad.", &[(E::Production, 3), (E::Research, 2), (E::InfluenceGain, -3)], End::Years(15)).pulls(&[(Pull::Learned, 250)]),
        spirit("ind_metered", "Meters in the Fields", "lightning", "Power is paid for, and some of it is saved.", &[(E::Income, 7), (E::PublicMood, -1)], End::Years(12)),
        spirit("ind_small_works", "Small Workshops", "t_shirt", "Many hands find work, and no workshop grows.", &[(E::PublicMood, 1), (E::Production, -2)], End::Years(12)).pulls(&[(Pull::Light, 150), (Pull::Poorer, 150)]),
        spirit("ind_large_works", "Large Works", "factory", "New halls stand near the harbours, with a bus for each shift.", &[(E::Income, 6), (E::PublicMood, -1)], End::Years(12)).pulls(&[(Pull::Light, 250), (Pull::Heavy, 120), (Pull::Coast, 120)]),
        spirit("ind_canal_land", "Land of Canals", "waves", "Two harvests stand where one did, and the water has to come from somewhere.", &[(E::Production, 2), (E::Income, -5)], End::Years(12)).pulls(&[(Pull::Heavy, 150)]),
        spirit("ind_village_water", "Water Kept at Home", "drop", "Village tanks hold the rain until the next one.", &[(E::PublicMood, 1), (E::Production, 1), (E::Income, -3)], End::Years(15)).pulls(&[(Pull::Poorer, 150)]),
        spirit("ind_health_cover", "Cover for the Poorest", "first_aid", "A card at the hospital desk replaces a loan from the jeweller.", &[(E::PublicMood, 2), (E::Income, -8)], End::Years(15)),
    ],
    letters: &[
        letter("ind_attack", "Attack on a City Station", "Gunmen have attacked a crowded railway station, and evidence points across the border.", &[
            ("Share the evidence, keep talking", &[R::Talks(F::Kashmir, 6), R::Party(-10), R::Gain(E::Prestige, 5)]),
            ("Suspend the talks", &[R::Heat(F::Kashmir, 14), R::Party(10), R::Gain(E::Readiness, 8)]),
        ]),
        letter("ind_gates", "They Stand in the Water", "Villagers of the valley stand up to their waists in the rising lake and sing. The cameras are already there.", &[
            ("Stop the wall at this height", &[R::Unrest(-8), R::Group(G::Civic, 6), R::Gain(E::EnergyCapacity, -4)]),
            ("Close the gates", &[R::Gain(E::EnergyCapacity, 4), R::Unrest(7), R::World(-3)]),
        ]),
    ],
};
