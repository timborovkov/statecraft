//! Japan. Background: ten years after its great property crash, with falling prices, bad
//! bank loans, world-leading factories, an ageing public, no energy of its own and a
//! constitution that renounces war.
use super::super::{FocusArc, FocusLarge};
use super::frames::at;
use super::short::*;

#[rustfmt::skip]
const BANKS_AND_THE_DIET: &[NationalFocus] = &[
    focus("jpn_reform", ECO, "Postal Privatisation", "trend_up", 150, "Sell the postal savings bank and deregulate markets, against rural opposition.").not(&["jpn_convoy"])
        .gives(&[R::Law(S::FreeMarket), R::Gain(E::Income, 12), R::Wing(Wing::Reform, 8), R::Group(G::Farmers, -5), R::Party(8)]),
    focus("jpn_convoy", ECO, "Coordinated Bank Support", "sailboat", 130, "Protect weaker banks and existing jobs through state guidance.").not(&["jpn_reform"])
        .gives(&[R::Law(S::GuidedMarket), R::Group(G::Labour, 6), R::Group(G::Farmers, 6), R::Gain(E::PublicMood, 1), R::Wing(Wing::OldGuard, 6), R::Gain(E::Income, -5)]),
    // Let the weak fall.
    focus("jpn_empty_branch", ECO, "The Branch Opposite the Branch", "bank", 120, "Two banks face each other at every station. One of them will become a noodle shop.").all(&["jpn_reform"])
        .gives(&[R::Gain(E::Income, 8), R::Group(G::Business, 5), R::Group(G::Labour, -7), R::Trust(-3)]),
    focus("jpn_hard_audit", ECO, "Auditors without Gifts", "magnifying_glass_plus", 130, "They count the bad loans twice and decline the melon. Three banks find that they have been dead for years.").all(&["jpn_reform"])
        .gives(&[R::Law(S::OpenRecords), R::Legitimacy(6), R::Group(G::Business, -8), R::Unrest(3)]),
    focus("jpn_shareholders", ECO, "Questions at the Shareholders' Meeting", "megaphone", 130, "The meeting used to last twelve minutes. A fund from New York has brought a list.").all(&["jpn_empty_branch"])
        .gives(&[R::Investors("offices", 12), R::Gain(E::Production, 2), R::Group(G::Labour, -6), R::Wing(Wing::OldGuard, -5)]),
    focus("jpn_young_firms", ECO, "Borrowing on an Idea", "lightbulb", 150, "A founder of twenty-six gets a loan without land and without an uncle. Most such firms fail, and that is new too.").any(&["jpn_hard_audit", "jpn_shareholders", "jpn_game_console"]).all(&["jpn_reform"]).needs(&[C::Finished(8)])
        .gives(&[R::Site("software_house", P::Usual, 30), R::Gain(E::Research, 2), R::Gain(E::PublicMood, -1)]),
    focus("jpn_open_books", ECO, "A Market Like the Others", "trend_up", 210, "Firms are bought, sold and closed. Output grows again, and lifelong posts are something fathers talk about.").all(&["jpn_young_firms", "jpn_shareholders"]).needs(&[C::Finished(16)])
        .gives(&[R::Gain(E::Income, 15), R::Gain(E::Production, 2), R::Group(G::Labour, -9), R::Gain(E::PublicMood, -1)]),
    // Carry everybody.
    focus("jpn_main_bank", ECO, "The Main Bank Does Not Let Go", "handshake", 110, "The bank sends two managers and a new loan. The firm lives, though nobody asks for how long.").all(&["jpn_convoy"])
        .gives(&[R::Spirit("jpn_kept_alive"), R::Group(G::Labour, 6), R::Gain(E::Cash, -25)]),
    focus("jpn_bridge", ECO, "A Bridge to the Next Bridge", "path", 120, "The valley has more bridges than taxis. The builders vote, and so do their mothers.").all(&["jpn_convoy"])
        .gives(&[R::Site("construction", P::Poorest, 40), R::Party(8), R::Group(G::Civic, -6), R::Gain(E::Income, -5)]),
    focus("jpn_lifelong", ECO, "One Firm for Life", "briefcase", 140, "They enter together in April and leave together at sixty. In between nobody is dismissed.").all(&["jpn_main_bank"])
        .gives(&[R::Gain(E::PublicMood, 2), R::Group(G::Labour, 8), R::Gain(E::Research, -2)]),
    focus("jpn_own_debt", ECO, "Debt among Relatives", "vault", 150, "Almost all public debt is owed to the country's own savers. They are patient, and they are getting older.").any(&["jpn_bridge", "jpn_lifelong"]).all(&["jpn_convoy"]).needs(&[C::Finished(8)])
        .gives(&[R::Gain(E::Cash, 70), R::Gain(E::Income, -12), R::Legitimacy(3)]),
    focus("jpn_calm_decline", ECO, "Nobody Left Behind", "users_three", 210, "Growth is small, the trains are on time and no town has been given up. Visitors ask where the crisis is.").all(&["jpn_lifelong", "jpn_own_debt"]).needs(&[C::Finished(16)])
        .gives(&[R::Gain(E::PublicMood, 2), R::Unrest(-10), R::Legitimacy(6), R::Gain(E::Income, -11)]),
    // Whoever pays.
    focus("jpn_1", ECO, "Bank Recapitalisation", "coins", 160, "Use public money to clear bad loans and end the lost decade.").all(&["growth_compact"]) 
        .gives(&[R::EndSpirit("jpn_lost_decade"), R::Gain(E::Cash, -40), R::Gain(E::Income, 8), R::Group(G::Business, -4)]).lean(16),
    focus("jpn_three_arrows", ECO, "Three-Part Recovery Plan", "target", 200, "Combine monetary easing, public spending and a higher consumption tax.").all(&["jpn_1"]).any(&["jpn_young_firms", "jpn_own_debt"]).needs(&[C::Finished(15)])
        .gives(&[R::Spirit("jpn_arrows"), R::Law(S::ConsumptionTax), R::Gain(E::Approval, -2)]),
    focus("jpn_black_monday", ECO, "A Floor under Share Prices", "chart", 60, "The central bank buys shares on bad afternoons. Traders learn to wait for half past two.").all(&["jpn_1"]).needs(&[C::PriceCrash])
        .gives(&[R::Unrest(-5), R::Group(G::Business, 8), R::Gain(E::Cash, -55), R::Legitimacy(-3)]),
    focus("jpn_factions", STA, "Party Faction Agreement", "door_open", 100, "Secure votes through the ruling party's factions, at some cost to public trust.").all(&["open_government"]).not(&["jpn_two_party"]) 
        .gives(&[R::Gain(E::LegislativeSupport, 8), R::Wing(Wing::OldGuard, 7), R::Gain(E::Approval, -2)]),
    focus("jpn_two_party", STA, "Two-Party Competition", "scales", 130, "Reform party politics to make a change of government possible.").all(&["open_government"]).open(&[C::Elected]).not(&["jpn_factions"]) 
        .gives(&[R::Legitimacy(7), R::Wing(Wing::Reform, 6), R::Party(-10), R::Group(G::Civic, 6)]),
    focus("jpn_politicians_lead", STA, "Cabinet-Led Government", "briefcase", 130, "Move policy decisions from senior officials to elected ministers.").all(&["civil_service"]) 
        .gives(&[R::Gain(E::Administration, 4), R::Gain(E::Influence, 20), R::Group(G::CivilService, -7)]),
    focus("jpn_directorate", STA, "The Directorate", "siren", 60, "Replace elected government with an appointed ruling council.").open(&[C::Unelected]) 
        .gives(&[R::Spirit("jpn_silence"), R::World(-6), R::Loyalty(8)]),
    focus("jpn_restoration", STA, "Recall of the Diet", "bank", 90, "Reconvene the Diet and restore parliamentary government.").open(&[C::Unelected]) 
        .gives(&[R::Law(S::ParliamentaryRule), R::Gain(E::Approval, 7), R::World(5)]).lean(18),
    focus("jpn_third_sons", STA, "A Seat That Is Not Inherited", "door_open", 120, "Grandfather, father and son sat for the same valley. The party now asks for an application.").any(&["jpn_two_party", "jpn_politicians_lead"])
        .gives(&[R::Legitimacy(6), R::Wing(Wing::Reform, 6), R::Party(-7)]),
    mission("jpn_m_debt", ECO, "The Debt Stops Growing", "scales", "Approval of fifty-five and legitimacy of sixty-five, so that a tax can be explained.").all(&["jpn_1"])
        .needs(&[C::Approval(55), C::Legitimacy(65)]).within(3600).gives(&[R::Gain(E::Income, 8), R::Gain(E::Prestige, 4)]),
    focus("jpn_printed", ECO, "The Bank Buys the Debt", "receipt", 140, "Nobody could explain the tax. The central bank takes the bonds and asks no questions.").lost(&["jpn_m_debt"])
        .gives(&[R::Law(S::TreasuryBank), R::Gain(E::Cash, 60), R::Gain(E::Prestige, -5), R::Group(G::Professionals, -5)]),
];

#[rustfmt::skip]
const FACTORIES: &[NationalFocus] = &[
    focus("jpn_home_lines", ECO, "Keep the Best Line at Home", "house", 130, "The newest model is built in the oldest plant. It costs more, and the foreman can hear a loose bolt.").not(&["jpn_lines_abroad"])
        .gives(&[R::Spirit("jpn_mother_plant"), R::Group(G::Labour, 7), R::Gain(E::Income, -6)]),
    focus("jpn_lines_abroad", ECO, "The Plant Follows the Customer", "globe", 130, "Cars for Ohio are built in Ohio. The town at home keeps the museum.").not(&["jpn_home_lines"])
        .gives(&[R::Spirit("jpn_world_plants"), R::Toward("USA", 5), R::Group(G::Labour, -8)]),
    // At home.
    focus("jpn_monozukuri", ECO, "The Hand That Made It", "hammer", 120, "A man of seventy-one grinds the lens by touch. He is asked to take a pupil before the machine is oiled.").all(&["jpn_home_lines"])
        .gives(&[R::Skill(Good::Machinery, 5), R::Time(8), R::Gain(E::Cash, -20)]),
    focus("jpn_small_suppliers", ECO, "Nine Hundred Workshops of Ota", "gear", 140, "Behind each large name stand workshops with four employees and one drawing. They get fair prices, in writing.").all(&["jpn_home_lines", "jpn_convoy"])
        .gives(&[R::Site("machine_works", P::Usual, 35), R::Group(G::Labour, 4), R::Group(G::Business, -6)]),
    focus("jpn_zero_waste", ECO, "Nothing Is Thrown Away", "leaf", 140, "The mill melts yesterday's refrigerators. Ore ships find a berth free.").all(&["jpn_small_suppliers"])
        .gives(&[R::Method("steelworks", "Electric arc furnaces"), R::Group(G::Civic, 5), R::Group(G::Business, -5)]),
    focus("jpn_closed_box", ECO, "The Box Nobody Can Open", "lock", 150, "The secret alloy is mixed behind a curtain and delivered sealed. Customers abroad may not ask.").any(&["jpn_monozukuri", "jpn_zero_waste"]).all(&["jpn_home_lines"]).needs(&[C::Finished(8)])
        .gives(&[R::Tech("advanced_alloys"), R::Gain(E::Income, 9), R::World(-3)]),
    focus("jpn_workshop_world", ECO, "Still Made Here", "trophy", 210, "The parts nobody else can make come from these islands. The price is high and the queue is long.").all(&["jpn_closed_box", "jpn_monozukuri"]).needs(&[C::Finished(16)])
        .gives(&[R::Gain(E::Production, 4), R::Gain(E::Prestige, 6), R::Gain(E::EnergyCapacity, -6)]),
    // Abroad.
    focus("jpn_bangkok", ECO, "A Little Detroit near Bangkok", "car", 130, "Four makers and two hundred suppliers settle along one road. The canteen serves both kinds of rice.").all(&["jpn_lines_abroad"])
        .gives(&[R::Region("southeast_asia", 6), R::Gain(E::Income, 8), R::Group(G::Labour, -6)]),
    focus("jpn_shanghai", ECO, "Forty Million New Customers", "storefront", 140, "The plant near Shanghai opens in spring. Two years later a local one opens beside it, with a familiar machine.").all(&["jpn_lines_abroad"])
        .gives(&[R::Toward("CHN", 8), R::Gain(E::Income, 9), R::Skill(Good::Machinery, -3)]),
    focus("jpn_trading_house", ECO, "The Trading House Buys the Mine", "anchor", 140, "It owns a part of the ore, the railway and the ship. Somebody in Tokyo reads the weather in Australia.").all(&["jpn_bangkok"])
        .gives(&[R::Site("trade_centre", P::Usual, 35), R::Gain(E::InfluenceGain, 3), R::Gain(E::Cash, -35)]),
    focus("jpn_head_office", ECO, "Only the Head Office Stays", "buildings", 160, "Drawings, patents and dividends come home. The workers who knew the line retire early.").any(&["jpn_shanghai", "jpn_trading_house"]).all(&["jpn_lines_abroad"]).needs(&[C::Finished(8)])
        .gives(&[R::Site("offices", P::Usual, 40), R::Gain(E::Income, 11), R::Gain(E::Production, -3)]),
    focus("jpn_second_japan", ECO, "A Second Japan Overseas", "compass", 210, "More is earned abroad than sold abroad. The harbour is quiet and the accounts are full.").all(&["jpn_head_office", "jpn_trading_house"]).needs(&[C::Finished(16)])
        .gives(&[R::Gain(E::Income, 18), R::World(5), R::Gain(E::Production, -3), R::Group(G::Labour, -6)]),
    // Whoever builds.
    focus("jpn_hybrid", ECO, "Hybrid Vehicle Programme", "steering_wheel", 150, "Support low-emission hybrid cars and cleaner vehicle plants.").all(&["export_offensive"]) 
        .gives(&[R::Factory(Good::Vehicles), R::Law(S::CleanAir), R::Skill(Good::Vehicles, 2)]).lean(6),
    focus("jpn_network", ECO, "Regional Rail Extension", "train", 160, "Extend high-speed rail to more regions and mountain valleys.").all(&["export_offensive"])
        .gives(&[R::Tech("computer_aided_design"), R::Project("rail_network"), R::Gain(E::Cash, -30)]),
    mission("jpn_maglev", ECO, "High-Speed Rail Network", "train", "Finish the national high-speed network.").all(&["jpn_network"])
        .needs(&[C::Built("rail_network")]).gives(&[R::Gain(E::Prestige, 8), R::Tech("vacuum_lines"), R::Gain(E::Income, 5)]),
    focus("jpn_guests", ECO, "Tourism Expansion", "map_trifold", 170, "Increase visitor numbers and invest in transport at crowded historic sites.").any(&["jpn_network", "jpn_head_office", "jpn_night_school"]).needs(&[C::Finished(18)])
        .gives(&[R::Gain(E::Income, 9), R::Toward("CHN", 4), R::World(2), R::Group(G::Civic, -3)]),
    focus("jpn_lowest_floor", ECO, "The Floor above Tokyo Station", "map_trifold", 140, "Visitors sleep in rooms two metres wide and praise the towel. The neighbours count the suitcases.").all(&["jpn_guests"])
        .gives(&[R::Site("shops", P::Capital, 30), R::Gain(E::Income, 6), R::Group(G::Civic, -5)]),
    mission("jpn_m_cars", ECO, "One Million Hybrids", "steering_wheel", "Vehicles and machines sell abroad, and the country masters electric drives.").all(&["jpn_hybrid"])
        .needs(&[C::Exports(Good::Vehicles), C::Exports(Good::Machinery), C::Tech("electric_vehicles")]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 5)]),
    focus("jpn_port_strike", ECO, "Parts for Thirty Days", "package", 120, "A supplier abroad stopped delivering. The warehouse that lean production abolished is built again.").all(&["export_offensive"]).needs(&[C::Any(&[C::Refused(Good::Machinery), C::Refused(Good::Electronics), C::TensionAbove(60)])])
        .gives(&[R::Reserve("chips", 90), R::Gain(E::Income, -5), R::Gain(E::Readiness, 4), R::Gain(E::Cash, -25)]),
];

#[rustfmt::skip]
const ROBOTS_AND_CHIPS: &[NationalFocus] = &[
    focus("jpn_robots", ECO, "Industrial Robot Programme", "robot", 180, "Expand robotics in electronics and other factories.").not(&["jpn_chip_league"])
        .gives(&[R::Tech("industrial_robotics"), R::Skill(Good::Electronics, 4), R::Gain(E::Production, 2), R::Group(G::Labour, -8)]).lean(8),
    focus("jpn_chip_league", ECO, "Five Rivals, One Chip", "cpu", 180, "Five makers who never shared a lift now share a laboratory. Somebody labels the milk in the refrigerator.").not(&["jpn_robots"])
        .gives(&[R::Spirit("jpn_league"), R::Site("chip_works", P::Usual, 40), R::Group(G::Professionals, 7), R::Gain(E::Cash, -30)]),
    // Robots.
    focus("jpn_cage", ECO, "The Robot Leaves Its Cage", "robot", 140, "It works beside Mrs Sato now and stops when she touches it. She has given it a name.").all(&["jpn_robots"])
        .gives(&[R::Method("car_works", "Robots"), R::Time(12), R::Group(G::Labour, -5)]),
    focus("jpn_joint", ECO, "The Joint Inside Every Robot", "gear", 140, "Whoever builds a robot anywhere buys the joint here. It weighs two kilos and has no competitor.").all(&["jpn_robots"])
        .gives(&[R::Site("machine_works", P::Usual, 30), R::Gain(E::Income, 7), R::Group(G::Professionals, 5), R::Group(G::Farmers, -4)]),
    focus("jpn_night_shift", ECO, "A Factory without Lamps", "factory", 160, "Nobody is inside after six. One guard walks past and hears it work.").all(&["jpn_cage"])
        .gives(&[R::Gain(E::Production, 4), R::Time(12), R::Gain(E::EnergyCapacity, -4), R::Group(G::Labour, -8)]),
    focus("jpn_robot_taxes", ECO, "The Robot Pays Its Pension", "receipt", 130, "A machine that replaces a worker pays a contribution like one. Its owner signs for it.").any(&["jpn_night_shift", "jpn_joint"]).all(&["jpn_robots"]).needs(&[C::Finished(9)])
        .gives(&[R::Gain(E::Income, 9), R::Group(G::Labour, 6), R::Group(G::Business, -9)]),
    focus("jpn_iron_colleagues", ECO, "More Arms than Hands", "robot", 210, "There are fewer workers each spring, and the factories have not noticed. Engineers bow to a machine at its retirement.").all(&["jpn_night_shift", "jpn_joint"]).needs(&[C::Finished(17)])
        .gives(&[R::Time(24), R::Gain(E::Production, 3), R::Gain(E::Prestige, 4), R::Group(G::Labour, -7)]),
    // Chips.
    focus("jpn_clean_suit", ECO, "Cleaner than a Theatre", "flask", 140, "The air in the hall is changed every six seconds. A single hair would cost a small car.").all(&["jpn_chip_league"])
        .gives(&[R::Tech("deep_submicron_chips"), R::Gain(E::Prestige, 3), R::Gain(E::Cash, -35)]),
    focus("jpn_acid", ECO, "The Acid Everyone Needs", "flask", 130, "Two firms make the paste without which no chip in the world is printed. They would prefer not to be mentioned.").all(&["jpn_chip_league"])
        .gives(&[R::Site("chemical_works", P::Usual, 30), R::Gain(E::InfluenceGain, 3), R::Foothold("KOR", -4), R::Group(G::Civic, -4)]),
    focus("jpn_game_console", ECO, "A Supercomputer under the Television", "television", 130, "Children own more computing power than the weather service. Mothers ask for an off switch.").all(&["jpn_acid"])
        .gives(&[R::Site("electronics_works", P::Usual, 30), R::Gain(E::Income, 8), R::Group(G::Faith, -5)]),
    focus("jpn_foreign_foundry", ECO, "Guests with a Better Machine", "globe", 160, "The best chip maker in the world builds a plant in a cabbage field. It brings its own engineers and its own noodles.").any(&["jpn_clean_suit", "jpn_game_console"]).all(&["jpn_chip_league"]).needs(&[C::Finished(9)])
        .gives(&[R::Investors("chip_works", 30), R::Skill(Good::Electronics, 4), R::Wing(Wing::OldGuard, -5), R::Group(G::Farmers, -5)]),
    focus("jpn_silicon_island", ECO, "The Silicon Island", "cpu", 210, "From the air the south is rice, rice, and a white roof a kilometre long. Half the cars in the world wait for what is under it.").all(&["jpn_foreign_foundry", "jpn_clean_suit"]).needs(&[C::Finished(17)])
        .gives(&[R::Gain(E::Income, 16), R::Gain(E::Research, 3), R::Gain(E::EnergyCapacity, -6), R::Group(G::Farmers, -6)]),
    // Whoever engineers.
    focus("jpn_next_chips", ECO, "Advanced Chip Factory", "cpu", 200, "Subsidise a new semiconductor plant and the training of its workforce.").any(&["jpn_robot_taxes", "jpn_foreign_foundry"]).needs(&[C::Finished(23)])
        .gives(&[R::Factory(Good::Electronics), R::Tech("many_core_processors"), R::Gain(E::Cash, -45)]),
    focus("jpn_robot_farm", ECO, "Automated Rice Farming", "tractor", 180, "Use robots and sensors to support an ageing farm workforce.").all(&["harvest_guarantee"]).needs(&[C::Finished(20)])
        .gives(&[R::Tech("precision_farming"), R::Gain(E::FoodCapacity, 4), R::Group(G::Farmers, 4), R::Time(6), R::Gain(E::Cash, -20)]),
    focus("jpn_rice_wall", ECO, "Rice behind a High Wall", "grains", 110, "Foreign rice pays seven times its price at the border. The fields are small and so is the number of voters in them, but not their weight.").all(&["harvest_guarantee"]).not(&["jpn_rice_open"])
        .gives(&[R::Duty("grain", 60, 0), R::Group(G::Farmers, 9), R::Gain(E::PublicMood, -1)]),
    focus("jpn_rice_open", ECO, "The Wall around the Rice Comes Down", "plant", 120, "Rice may come in like televisions go out. Tractors drive slowly round the Diet.").all(&["harvest_guarantee"]).not(&["jpn_rice_wall"])
        .gives(&[R::Law(S::OpenTrade), R::World(4), R::Gain(E::PublicMood, 1), R::Group(G::Farmers, -12)]),
    mission("jpn_m_lead", ECO, "Ahead by One Generation", "circuitry", "The country masters industrial robots and makes more chips than it uses.").any(&["jpn_robots", "jpn_chip_league"])
        .needs(&[C::Tech("industrial_robotics"), C::Makes("chips", 115)]).gives(&[R::Gain(E::Research, 2), R::Gain(E::Income, 5)]),
    mission("jpn_m_think", ECO, "The Machine Learns to Look", "brain", "The country masters machines that learn.").all(&["jpn_m_lead"])
        .needs(&[C::Tech("machine_learning")]).within(4200).gives(&[R::Time(18), R::Gain(E::Prestige, 5)]),
    mission("jpn_m_digital", ECO, "Goodbye to the Fax", "envelope", "Offices that work without paper: electronic government and cloud services.").all(&["jpn_m_think"])
        .needs(&[C::Tech("electronic_government"), C::Tech("cloud_platforms")]).gives(&[R::Gain(E::Administration, 5), R::Time(12)]),
    focus("jpn_fax_stays", ECO, "The Fax Stays in Service", "file_text", 110, "The others were faster. At least every office can still read what was written in 1987.").lost(&["jpn_m_think"])
        .gives(&[R::Gain(E::Approval, 3), R::Group(G::CivilService, 6), R::Gain(E::Research, -2)]),
];

#[rustfmt::skip]
const AGEING_AND_NEWCOMERS: &[NationalFocus] = &[
    focus("jpn_women", SOC, "Women in the Workforce", "user", 140, "Remove barriers to women's careers, over the objections of traditionalists.").not(&["jpn_family"])
        .gives(&[R::Gain(E::Income, 10), R::Gain(E::PublicMood, 1), R::Group(G::Faith, -4), R::Group(G::Professionals, 6), R::Time(12)]),
    focus("jpn_family", SOC, "Family Care Support", "house", 120, "Support households that care for children and elderly relatives at home.").not(&["jpn_women"])
        .gives(&[R::Law(S::FamilyCare), R::Group(G::Faith, 7), R::Gain(E::Income, 6), R::Gain(E::Production, -1)]),
    // Everybody works.
    focus("jpn_nursery", SOC, "A Place in the Nursery", "house", 140, "Twenty thousand children stand on a waiting list. Their mothers stand beside it, with diplomas.").all(&["jpn_women"])
        .gives(&[R::Law(S::FamilyLeave), R::Time(12), R::Gain(E::Income, -8)]),
    focus("jpn_second_career", SOC, "Hired at Seventy", "clock", 150, "He guides traffic with a lamp and a white glove. He says that it is better than television.").all(&["jpn_women"])
        .gives(&[R::Time(18), R::Gain(E::Income, 5), R::Gain(E::PublicMood, -1), R::Group(G::Labour, -5)]),
    focus("jpn_later_pension", SOC, "The Pension Moves Away", "hourglass", 160, "Whoever turns sixty-one this year learns that sixty is over. The next ones will learn it about sixty-five.").all(&["jpn_second_career"]).needs(&[C::Finished(9)])
        .gives(&[R::Law(S::LaterPension), R::Gain(E::Income, 10), R::Group(G::Labour, -8), R::Party(-9)]),
    focus("jpn_father_leave", SOC, "The Father Stays at Home", "heart", 130, "The law allowed it for years, and nobody dared. The first manager to do it is in every newspaper.").all(&["jpn_nursery"])
        .gives(&[R::Law(S::EqualRights), R::Gain(E::PublicMood, 1), R::Time(6), R::Group(G::Faith, -6)]),
    focus("jpn_all_hands", SOC, "All Hands, All Ages", "users_four", 210, "Grandmothers, mothers and students keep the country open until midnight. It is tired and it is not poor.").all(&["jpn_later_pension", "jpn_nursery"]).needs(&[C::Finished(17)])
        .gives(&[R::Time(24), R::Gain(E::Income, 14), R::Gain(E::PublicMood, -2)]),
    // The family carries.
    focus("jpn_three_roof", SOC, "Three Generations under One Roof", "house", 130, "Whoever builds a room for a grandmother pays less tax. She is asked last.").all(&["jpn_family"])
        .gives(&[R::Site("housing_estate", P::Usual, 35), R::Group(G::Faith, 6), R::Group(G::Civic, -6)]),
    focus("jpn_child_money", SOC, "A Million for the Third Child", "hand_coins", 150, "The village mayor brings the envelope and a photographer. Eleven envelopes are left over.").all(&["jpn_family"])
        .gives(&[R::Gain(E::PublicMood, 2), R::Time(12), R::Gain(E::Income, -10)]),
    focus("jpn_night_visit", SOC, "Somebody Knocks Every Evening", "ear", 120, "The postman asks each old person one question and writes down the answer. Sometimes nobody answers.").all(&["jpn_three_roof"])
        .gives(&[R::Gain(E::Approval, 5), R::Unrest(-4), R::Gain(E::Cash, -25)]),
    focus("jpn_home_town", SOC, "Tax for the Town You Left", "map_pin", 150, "City people may send a part of their tax to the village of their childhood. It thanks them with a crab.").any(&["jpn_night_visit", "jpn_child_money", "jpn_hot_spring"]).all(&["jpn_family"]).needs(&[C::Finished(9)])
        .gives(&[R::Site("food_works", P::Poorest, 30), R::Group(G::Farmers, 7), R::Gain(E::Administration, -3)]),
    focus("jpn_slow_country", SOC, "The Slow Country", "smiley", 210, "Fewer people live longer and need less. Economists shake their heads, and go there on holiday.").all(&["jpn_child_money", "jpn_home_town"]).needs(&[C::Finished(17)])
        .gives(&[R::Gain(E::PublicMood, 3), R::Legitimacy(7), R::Gain(E::Income, -10), R::Gain(E::Production, -2)]),
    // Whoever cares.
    focus("jpn_2", SOC, "Popular Culture Exports", "music", 100, "Promote Japanese games, animation and music abroad.").all(&["social_contract"]) 
        .gives(&[R::World(4), R::Gain(E::InfluenceGain, 4), R::Factory(Good::Services)]).lean(8),
    focus("jpn_newcomers", SOC, "Foreign Worker Programme", "door_open", 160, "Admit foreign nurses and skilled workers to fill vacancies, over conservative objections.").any(&["jpn_women", "jpn_child_money"]).not(&["jpn_care_robots"]).needs(&[C::Finished(8)])
        .gives(&[R::Law(S::GuestWorkers), R::Spirit("jpn_new_hands"), R::Group(G::Faith, -5), R::Time(12)]).lean(-4),
    focus("jpn_care_robots", SOC, "Care Robotics", "robot", 180, "Develop robots and remote medicine for hospitals and elderly care.").any(&["jpn_family", "jpn_second_career", "jpn_robots"]).not(&["jpn_newcomers"]).needs(&[C::Finished(8)])
        .gives(&[R::Tech("telemedicine"), R::Tech("care_robotics"), R::Gain(E::PublicMood, 1), R::Time(12), R::Gain(E::Cash, -30)]),
    focus("jpn_night_school", SOC, "Two Thousand Characters by Spring", "book", 140, "The nurse from Manila knows the heart and the lung. The examination asks for their names in old writing.").all(&["jpn_newcomers"])
        .gives(&[R::Law(S::SkilledEntry), R::Time(12), R::Foothold("PHL", 8), R::Group(G::Faith, -6)]),
    focus("jpn_garbage_day", SOC, "How to Sort Seven Kinds of Rubbish", "users_three", 120, "A leaflet in nine languages keeps the peace in the staircase. One neighbour corrects it by hand.").all(&["jpn_night_school"])
        .gives(&[R::Unrest(-5), R::World(4), R::Party(-6)]),
    focus("jpn_empty_villages", SOC, "Rural Revival Plan", "map_pin", 200, "Combine local services and automate farming in shrinking villages.").any(&["jpn_newcomers", "jpn_care_robots"]).needs(&[C::Finished(23)]) 
        .gives(&[R::Unrest(-5), R::Gain(E::Administration, 5), R::Tech("precision_farming"), R::Gain(E::Cash, -30)]),
    focus("jpn_go_home", SOC, "Working Time Limits", "clock", 150, "Enforce shorter office hours to protect health and family life.").any(&["jpn_women", "jpn_family"]).not(&["jpn_overtime"]).needs(&[C::Finished(16)]) 
        .gives(&[R::Group(G::Labour, 8), R::Group(G::Business, -4), R::Spirit("jpn_evenings")]),
    focus("jpn_overtime", SOC, "Longer Working Hours", "suitcase", 140, "Relax overtime limits to increase output, at the expense of workers.").any(&["jpn_women", "jpn_family"]).not(&["jpn_go_home"]).needs(&[C::Finished(16)]) 
        .gives(&[R::Gain(E::Production, 3), R::Group(G::Business, 7), R::Group(G::Labour, -7), R::Gain(E::Approval, -3)]),
    focus("jpn_fewer", STA, "Smaller Population Plan", "smiley", 210, "Adapt housing, care and public services to long-term population decline.").all(&["jpn_empty_villages"]).needs(&[C::Finished(24)])
        .gives(&[R::Tech("care_robotics"), R::Gain(E::Approval, 6), R::Legitimacy(6), R::Gain(E::Prestige, 4), R::Gain(E::Income, -6), R::Group(G::Farmers, -5)]),
    focus("jpn_last_class", SOC, "The Last Pupil of the Valley", "graduation", 120, "Nine teachers clap for one girl at her graduation. Then the school becomes a clinic.").all(&["social_contract"]).needs(&[C::Lost(1)])
        .gives(&[R::Site("hospital", P::Poorest, 30), R::Time(6), R::Group(G::Civic, -4), R::Gain(E::Approval, -2)]),
    mission("jpn_m_clock", SOC, "Ten Years Won", "hourglass", "No more than two percent of output is lost to the population clock.").all(&["social_contract"])
        .needs(&[C::Finished(20), C::LostBelow(2)]).within(4400).gives(&[R::Gain(E::Prestige, 7), R::Gain(E::PublicMood, 1)]),
    focus("jpn_clock_lost", SOC, "A Country Folds Its Map", "map", 160, "Time was not bought when it was cheap. Forty towns are given up in order, with a ceremony and a bus.").lost(&["jpn_m_clock"])
        .gives(&[R::Gain(E::Administration, 6), R::Gain(E::Income, 8), R::Gain(E::Approval, -6), R::Group(G::Farmers, -8)]),
];

#[rustfmt::skip]
const ENERGY: &[NationalFocus] = &[
    focus("jpn_reactors", ECO, "Nuclear Power Expansion", "nuclear_plant", 170, "Build more reactors to reduce fuel imports, accepting the risk of earthquakes and tsunamis.").not(&["jpn_no_atoms"])
        .gives(&[R::Gain(E::EnergyCapacity, 9), R::Law(S::EnergyIndependence), R::Letter("jpn_wave", 3400), R::Group(G::Civic, -6)]),
    focus("jpn_no_atoms", ECO, "Renewables and Conservation", "leaf", 170, "Invest in geothermal power, solar energy and lower demand.").not(&["jpn_reactors"])
        .gives(&[R::Tech("smart_grids"), R::Law(S::GreenTransition), R::Gain(E::EnergyCapacity, 4), R::Group(G::Civic, 6)]),
    // The atom.
    focus("jpn_host_town", ECO, "A Swimming Pool for the Host Town", "hand_coins", 110, "The town beside the reactor gets a pool, a hall and a second hall. Its children swim very well.").all(&["jpn_reactors"])
        .gives(&[R::Site("nuclear_power", P::Coast, 45), R::Gain(E::Approval, 2), R::Legitimacy(-4)]),
    focus("jpn_sea_wall", ECO, "Ten Metres More Wall", "waves", 130, "An engineer has read about a wave in the year 869. The board finds the wall expensive and builds it all the same.").all(&["jpn_reactors"])
        .gives(&[R::Unrest(-3), R::Group(G::Professionals, 6), R::Gain(E::Readiness, 3), R::Gain(E::Cash, -50)]),
    focus("jpn_used_fuel", ECO, "Use It Twice", "radioactive", 160, "Spent fuel is taken apart and burnt again. Neighbours ask what else can be made from it.").all(&["jpn_host_town"])
        .gives(&[R::Tech("advanced_reactors"), R::Gain(E::EnergyCapacity, 5), R::Toward("CHN", -5), R::Toward("USA", -3)]),
    focus("jpn_reactor_abroad", ECO, "A Reactor in the Catalogue", "nuclear_plant", 150, "The prime minister travels with a model in a case. Two countries want one, on credit.").any(&["jpn_used_fuel", "jpn_sea_wall"]).all(&["jpn_reactors"]).needs(&[C::Finished(9)])
        .gives(&[R::Gain(E::Income, 9), R::Toward("IND", 6), R::Group(G::Civic, -7)]),
    focus("jpn_half_atom", ECO, "Half the Light from the Atom", "atom", 210, "Fifty-four reactors stand on the coast, and the tankers pass by. Nobody talks about it at dinner.").all(&["jpn_used_fuel", "jpn_host_town"]).needs(&[C::Finished(17)])
        .gives(&[R::Gain(E::EnergyCapacity, 12), R::Gain(E::Income, 8), R::Group(G::Civic, -8), R::Legitimacy(-3)]),
    // Without it.
    focus("jpn_top_runner", ECO, "The Best One Becomes the Rule", "trophy", 120, "The most frugal refrigerator of this year is the minimum for the next. Engineers begin to hate each other.").all(&["jpn_no_atoms"])
        .gives(&[R::Skill(Good::Consumer, 4), R::Gain(E::EnergyCapacity, 3), R::Group(G::Business, -6)]),
    focus("jpn_hot_spring", ECO, "Steam from the Volcano", "mountains", 130, "The islands lie on a stove. The owners of four hundred hot baths object.").all(&["jpn_no_atoms"])
        .gives(&[R::Gain(E::EnergyCapacity, 5), R::Group(G::Professionals, 5), R::Group(G::Farmers, -6)]),
    focus("jpn_blue_roofs", ECO, "Two Million Blue Roofs", "lightning", 140, "The meter runs backwards at noon. The power company asks who ordered this.").all(&["jpn_top_runner", "jpn_reform"])
        .gives(&[R::Tech("cheap_solar"), R::Gain(E::PublicMood, 1), R::Gain(E::Income, -7), R::Group(G::Business, -4)]),
    focus("jpn_floating_wind", ECO, "Windmills That Swim", "wind", 160, "The sea is too deep for a pillar, so the tower floats. Fishermen are given one ticket each to look.").any(&["jpn_hot_spring", "jpn_blue_roofs", "jpn_three_arrows"]).all(&["jpn_no_atoms"]).needs(&[C::Finished(9)])
        .gives(&[R::Site("wind_power", P::Coast, 45), R::Gain(E::Prestige, 3), R::Group(G::Farmers, -4)]),
    focus("jpn_cool_biz", ECO, "The Minister without a Tie", "t_shirt", 210, "Offices are kept at twenty-eight degrees and nobody wears a jacket. The country uses a third less than its neighbours and sells them the meter.").all(&["jpn_blue_roofs", "jpn_floating_wind"]).needs(&[C::Finished(17)])
        .gives(&[R::Gain(E::EnergyCapacity, 9), R::World(6), R::Gain(E::Income, 5), R::Group(G::Business, -7)]),
    // Whoever needs fuel.
    focus("jpn_cold_ships", ECO, "Gas at Minus One Hundred and Sixty", "sailboat", 130, "White ships bring frozen gas from Qatar and Australia. Every tenth day one must arrive.").all(&["energy_security"])
        .gives(&[R::Reserve("gas", 60), R::Region("middle_east", 4), R::Gain(E::Income, -4), R::Gain(E::Cash, -20)]),
    focus("jpn_sakhalin", ECO, "A Pipe from the Cold Island", "flag", 150, "Gas lies four hundred kilometres to the north. So do four islands and a peace treaty nobody has signed.").all(&["jpn_cold_ships"]).needs(&[C::Friend("RUS", 5)])
        .gives(&[R::Treaty("RUS", D::Energy, D::Investment), R::Gain(E::EnergyCapacity, 5), R::Toward("USA", -5)]),
    focus("jpn_dark_evening", ECO, "Tokyo Switches Off Its Signs", "lightbulb", 60, "For one winter the crossing is dark and people see the moon. Shopkeepers see less.").all(&["energy_security"]).needs(&[C::Any(&[C::Refused(Good::Oil), C::Refused(Good::Gas), C::EnergyBelow(95)])])
        .gives(&[R::Gain(E::EnergyCapacity, 6), R::Gain(E::Approval, -4), R::Unrest(-2)]),
    focus("jpn_climate_city", WOR, "Kyoto Climate Leadership", "leaf", 130, "Promote the Kyoto Protocol and cleaner industrial production.").any(&["jpn_sea_wall", "jpn_top_runner"])
        .gives(&[R::World(4), R::Gain(E::Prestige, 5), R::Tech("clean_production"), R::Group(G::Business, -4)]),
    mission("jpn_m_fuel", ECO, "A Winter without Tankers", "gas_pump", "Gas covers less of what is burnt: no other power provides a third of the oil.").all(&["energy_security"])
        .needs(&[C::ReliesBelow(Good::Oil, 33), C::Finished(12)]).gives(&[R::Gain(E::Readiness, 4), R::Gain(E::Income, 5)]),
];

#[rustfmt::skip]
const PEACE_ARTICLE_AND_ASIA: &[NationalFocus] = &[
    focus("jpn_pacific_partner", WOR, "Alliance with Washington", "handshake", 130, "Expand security and technology cooperation with the United States.").not(&["jpn_asia_first"]).open(&[C::Ally("USA")])
        .gives(&[R::Treaty("USA", D::Basing, D::Technology), R::Toward("USA", 8), R::Toward("CHN", -4), R::Group(G::Civic, -4), R::Gain(E::Readiness, 6)]).lean(8),
    focus("jpn_asia_first", WOR, "Asia-First Diplomacy", "globe", 140, "Improve relations with China and South-East Asia, accepting distance from Washington.").not(&["jpn_pacific_partner"])
        .gives(&[R::Toward("CHN", 12), R::Region("southeast_asia", 5), R::Offer("CHN", Pact::Trade), R::Toward("USA", -6), R::Group(G::Security, -6)]),
    // With Washington.
    focus("jpn_okinawa", WOR, "The Noise over Okinawa", "airplane", 130, "The runway ends where the school begins. A new one is to be built on coral, and nobody has asked the coral.").all(&["jpn_pacific_partner"])
        .gives(&[R::Toward("USA", 6), R::Gain(E::Air, 5), R::Unrest(4), R::Group(G::Civic, -6)]),
    focus("jpn_rear_area", WOR, "Fuel for a Friend's Ships", "anchor_simple", 120, "The tanker refuels American destroyers in the Indian Ocean. The Diet debates for forty hours what 'rear' means.").all(&["jpn_pacific_partner"])
        .gives(&[R::Toward("USA", 8), R::Gain(E::Readiness, 4), R::Region("southeast_asia", 2), R::Gain(E::Approval, -3)]),
    focus("jpn_four_seas", WOR, "Four Democracies on One Ocean", "compass", 160, "India, Australia and America send a ship each. Officially they practise rescue.").any(&["jpn_okinawa", "jpn_rear_area"]).all(&["jpn_pacific_partner"]).needs(&[C::Finished(10)])
        .gives(&[R::Toward("IND", 8), R::Gain(E::Navy, 5), R::Toward("CHN", -8)]),
    focus("jpn_anchor_state", WOR, "The Anchor of the Pacific", "anchor", 210, "No plan in Washington is made without a call to Tokyo. No plan in Beijing is made without thinking of it.").all(&["jpn_four_seas", "jpn_okinawa"]).needs(&[C::Finished(18)])
        .gives(&[R::Gain(E::InfluenceGain, 5), R::Gain(E::Combat, 3), R::Toward("CHN", -8), R::Infamy(4)]),
    // With Asia.
    focus("jpn_currency_ring", WOR, "Lend Before It Burns", "coins", 130, "Since the crash of 1997 the neighbours want a fire brigade of their own. Tokyo pays for the largest hose.").all(&["jpn_asia_first"])
        .gives(&[R::Region("southeast_asia", 7), R::Gain(E::EnvoyEffect, 4), R::Gain(E::Cash, -40)]),
    focus("jpn_three_kitchens", WOR, "Three Foreign Ministers Cook", "handshake", 130, "China, Korea and Japan publish one cookbook. The chapter on cabbage takes a year.").all(&["jpn_asia_first"])
        .gives(&[R::Foothold("KOR", 8), R::Toward("CHN", 6), R::Group(G::Faith, -6)]),
    focus("jpn_shared_gas", WOR, "One Gas Field, Two Flags", "drop", 150, "The border at sea is not agreed, but the drill may turn. Both coast guards look on.").any(&["jpn_currency_ring", "jpn_three_kitchens"]).all(&["jpn_asia_first"]).needs(&[C::Finished(10)])
        .gives(&[R::Treaty("CHN", D::Energy, D::Technology), R::Heat(F::SouthChinaSea, -6), R::Toward("USA", -6)]),
    focus("jpn_asian_house", WOR, "A House for Asia", "house", 210, "Three billion people trade by one book of rules. It was printed in Tokyo and is kept in Beijing.").all(&["jpn_shared_gas", "jpn_currency_ring"]).needs(&[C::Finished(18)])
        .gives(&[R::Gain(E::Income, 12), R::Region("southeast_asia", 8), R::Gain(E::Prestige, 5), R::Toward("USA", -9)]),
    // The quarrel about the past, and the islands.
    focus("jpn_apology", WOR, "Formal Wartime Apology", "scroll", 110, "Issue a clear apology for wartime conduct to China and Korea, over nationalist objections.").all(&["summit_circuit"]).not(&["jpn_shrine"]) 
        .gives(&[R::Toward("CHN", 10), R::Foothold("KOR", 12), R::Infamy(-5), R::Group(G::Faith, -6), R::Gain(E::Prestige, 4)]).lean(4),
    focus("jpn_shrine", WOR, "Yasukuni Shrine Visit", "seal", 80, "Visit the shrine to win nationalist support, damaging relations with China and South Korea.").all(&["summit_circuit"]).not(&["jpn_apology"]) 
        .gives(&[R::Party(14), R::Group(G::Faith, 10), R::Toward("CHN", -14), R::Foothold("KOR", -12)]),
    focus("jpn_islands_north", WOR, "Kuril Islands Negotiations", "map", 150, "Seek a compromise with Russia on the four disputed islands.").any(&["jpn_apology", "jpn_asia_first"])
        .gives(&[R::Toward("RUS", 14), R::Treaty("RUS", D::Investment, D::Energy), R::Letter("jpn_fishermen", 240), R::Group(G::Faith, -5)]),
    mission("jpn_free_seas", WOR, "South-East Asian Sea Lanes", "waves", "Hold two South-East Asian states in the sphere.").any(&["jpn_currency_ring", "jpn_rear_area"])
        .needs(&[C::Region("southeast_asia", 4)]).gives(&[R::Gain(E::Income, 7), R::Heat(F::SouthChinaSea, -8), R::Gain(E::InfluenceGain, 4)]),
    mission("jpn_m_trust", WOR, "Neighbours Who Visit", "users_four", "The opinion of China reaches fifteen.").all(&["jpn_free_seas"])
        .needs(&[C::Friend("CHN", 15)]).within(4200).gives(&[R::Gain(E::Income, 6), R::Heat(F::Taiwan, -6)]),
    // The ninth article.
    focus("jpn_3", ARM, "Constitutional Reform", "anchor", 170, "Reinterpret the pacifist clause to expand the navy and air force, alarming neighbours.").not(&["jpn_article"])
        .gives(&[R::Gain(E::Navy, 12), R::Gain(E::Air, 8), R::Toward("CHN", -8), R::Foothold("KOR", -6), R::Group(G::Civic, -6), R::Law(S::SelectiveService)]),
    focus("jpn_article", ARM, "Keep Article Nine", "dove", 100, "Preserve the constitutional ban on war and limit defence spending.").not(&["jpn_3"])
        .gives(&[R::Gain(E::Procurement, 8), R::Gain(E::Prestige, 4), R::Toward("CHN", 6), R::Group(G::Civic, 7), R::Heat(F::Korea, -5), R::Gain(E::Navy, -3)]).lean(10),
    focus("jpn_flat_top", ARM, "A Destroyer with a Flat Roof", "sailboat", 170, "It is two hundred metres long and carries helicopters. The ministry insists on the word destroyer.").all(&["jpn_3"])
        .gives(&[R::Site("shipyard", P::Coast, 35), R::Gain(E::Navy, 8), R::Toward("CHN", -6), R::Gain(E::Cash, -30)]),
    focus("jpn_two_percent", ARM, "One Percent and No Ceiling", "chart_line_up", 160, "For decades the forces were given one percent and no more. The finance minister asks where the new ceiling is.").all(&["jpn_3"]).needs(&[C::TensionAbove(50)])
        .gives(&[R::Gain(E::Army, 6), R::Gain(E::Air, 7), R::Gain(E::Income, -12)]),
    focus("jpn_arms_shop", ARM, "Arms for Export", "package", 150, "For a generation nothing that shoots was sold abroad. The first customer wants submarines.").any(&["jpn_flat_top", "jpn_two_percent", "jpn_head_office"]).all(&["jpn_3"]).needs(&[C::Finished(11)])
        .gives(&[R::Site("missile_works", P::Usual, 30), R::Gain(E::Income, 7), R::Group(G::Civic, -8), R::World(-3)]),
    focus("jpn_rescue", ARM, "Soldiers with Shovels", "medic", 130, "When the ground shakes, they come first. Most people have only ever seen them carrying somebody.").all(&["jpn_article"])
        .gives(&[R::Gain(E::Approval, 6), R::Gain(E::Administration, 3), R::Gain(E::Combat, -2)]),
    focus("jpn_hiroshima", ARM, "A Letter from Hiroshima", "dove", 140, "Every head of government is invited to spend one day in the museum. Nobody speaks on the bus back.").all(&["jpn_article"])
        .gives(&[R::World(7), R::Gain(E::Prestige, 5), R::Infamy(-6), R::Toward("USA", -4)]),
    focus("jpn_shield", ARM, "Regional Missile Defence", "shield_chevron", 180, "Build missile defences in response to North Korea's test flight over Japan.").any(&["jpn_3", "jpn_article"])
        .gives(&[R::Tech("missile_defence"), R::Gain(E::Combat, 3), R::Toward("PRK", -5), R::Gain(E::Cash, -30)]).lean(4),
    focus("jpn_blue_helmets", ARM, "Peacekeeping Engineers", "wrench", 120, "Send military engineers to build roads and water supplies on UN missions.").all(&["force_review"])
        .gives(&[R::Gain(E::EnvoyEffect, 6), R::Region("southeast_asia", 3), R::Region("africa", 2), R::Gain(E::Cash, -15)]),
    focus("jpn_silent_fleet", ARM, "Submarine Fleet", "waves", 210, "Build quiet submarines to defend the sea approaches.").all(&["jpn_shield"]).needs(&[C::Finished(19)])
        .gives(&[R::Tech("silent_submarines"), R::Gain(E::Navy, 8), R::Doctrine(Doctrine::Depth), R::Gain(E::Cash, -35)]),
    focus("jpn_counterstrike", ARM, "Counterstrike Capability", "target", 190, "Buy long-range weapons able to strike missile bases, changing post-war defence policy.").any(&["jpn_two_percent", "jpn_shield"]).not(&["jpn_still_shield"]).needs(&[C::TensionAbove(35)])
        .gives(&[R::Gain(E::Navy, 7), R::Gain(E::Air, 6), R::Toward("CHN", -6), R::Toward("USA", 6), R::Group(G::Civic, -6)]),
    focus("jpn_still_shield", ARM, "Defensive Forces Only", "peace", 160, "Limit the armed forces to missile defence and protection of national territory.").any(&["jpn_rescue", "jpn_shield"]).not(&["jpn_counterstrike"]).needs(&[C::Finished(24)])
        .gives(&[R::World(5), R::Group(G::Civic, 7), R::Infamy(-6), R::Tech("missile_defence"), R::Gain(E::Navy, -4)]),
];

#[rustfmt::skip]
pub(super) const LARGE: FocusLarge = FocusLarge {
    country: "JPN",
    // Every focus of the earlier plan has a place in the arcs.
    without: &[],
    arcs: &[
        FocusArc { name: "Banks, Debt and the Diet", icon: "bank", limb: ECO, focuses: BANKS_AND_THE_DIET, shared: &[
            at("growth_compact", ECO, &[], &["jpn_reform", "jpn_convoy"]), at("open_government", STA, &[], &[]), at("civil_service", STA, &[], &[]),
        ] },
        FocusArc { name: "Factories at Home or Abroad", icon: "factory", limb: ECO, focuses: FACTORIES, shared: &[
            at("export_offensive", ECO, &[], &["jpn_home_lines", "jpn_lines_abroad"]),
        ] },
        FocusArc { name: "Robots and Chips", icon: "robot", limb: ECO, focuses: ROBOTS_AND_CHIPS, shared: &[
            at("harvest_guarantee", ECO, &[], &[]),
        ] },
        FocusArc { name: "Ageing and Newcomers", icon: "hourglass", limb: SOC, focuses: AGEING_AND_NEWCOMERS, shared: &[
            at("social_contract", SOC, &[], &["jpn_women", "jpn_family"]),
        ] },
        FocusArc { name: "Energy", icon: "lightning", limb: ECO, focuses: ENERGY, shared: &[
            at("energy_security", ECO, &[], &["jpn_reactors", "jpn_no_atoms"]),
        ] },
        FocusArc { name: "The Peace Article and Asia", icon: "dove", limb: WOR, focuses: PEACE_ARTICLE_AND_ASIA, shared: &[
            at("foreign_service", WOR, &[], &["jpn_pacific_partner", "jpn_asia_first"]), at("summit_circuit", WOR, &["foreign_service"], &[]),
            at("force_review", ARM, &[], &[]), at("joint_command", ARM, &["force_review"], &["jpn_3", "jpn_article"]), at("listening_posts", STA, &[], &[]),
        ] },
    ],
};

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "JPN",
    motto: "An industrial power seeking renewed growth",
    limbs: ["Industry and Finance", "An Ageing Society", "Government", "Foreign Policy", "Self-Defence"],
    trunk: [
        local("Public Works Stimulus", "Fund public works to support demand after a decade of weak growth.", &[]),
        local("Fuel Import Security", "Diversify suppliers and reserves for a country that imports nearly all its fuel.", &[]),
        local("Farm Modernisation", "Support ageing farmers and high-quality domestic produce.", &[R::Group(G::Farmers, 6)]),
        local("Electronics Exports", "Promote reliable Japanese electronics in foreign markets.", &[R::Factory(Good::Electronics)]),
        local("Political Funding Inquiry", "Investigate illegal party funds and publish the findings.", &[]),
        local("Ministry Mergers", "Reduce the number of ministries to simplify government.", &[]),
        local("Job Security Pact", "Encourage firms to keep permanent staff while adjusting pay and working hours.", &[R::Group(G::Labour, 4)]),
        local("Foreign Aid Diplomacy", "Use Japan's large aid budget to build influence abroad.", &[]),
        local("Informal Leaders' Summit", "Invite foreign leaders to private talks to build personal trust.", &[]),
        local("Missile Launch Monitoring", "Build satellites and radar to give early warning of missile launches.", &[R::Tech("early_warning_radar")]),
        local("Self-Defence Force Review", "Review equipment and readiness within the limits of the constitution.", &[]),
        local("Maritime Joint Command", "Coordinate the coast guard and naval forces under joint planning.", &[R::Commander]),
    ],
    late: super::late::JPN,
    // Everything of its own stands in the arcs.
    own: &[],
    spirits: &[
        spirit("jpn_lost_decade", "The Lost Decade", "hourglass", "Falling prices and bad bank loans discourage spending and investment.", &[(E::Income, -12), (E::PublicMood, -1)], End::Open).opening(),
        spirit("jpn_arrows", "Monetary Easing", "target", "Large asset purchases by the central bank support growth.", &[(E::Income, 14), (E::Production, 2)], End::Years(8)),
        spirit("jpn_new_hands", "Foreign Workers", "users", "New arrivals fill vacancies and support growth.", &[(E::Production, 2), (E::Income, 6)], End::Years(15)),
        spirit("jpn_silence", "Restricted Public Life", "eye_slash", "Censorship and surveillance silence criticism of the government.", &[(E::Covert, 12), (E::PublicMood, -2)], End::Rule),
        spirit("jpn_evenings", "Shorter Working Day", "house", "Reduced overtime gives families more time, with a small loss of output.", &[(E::PublicMood, 2), (E::Production, -1)], End::Years(12)),
        spirit("jpn_kept_alive", "Firms That Cannot Die", "bank", "Banks renew the loans of firms that will never repay them. Posts stay, and so do old ideas.", &[(E::PublicMood, 1), (E::Production, -2)], End::Years(12)).pulls(&[(Pull::Homes, 150)]),
        spirit("jpn_mother_plant", "The Mother Plant", "factory", "New ways of working are tried at home first, and the best people stay near the machine.", &[(E::Research, 2), (E::Production, 1), (E::Income, -3)], End::Years(12)).pulls(&[(Pull::Heavy, 200), (Pull::Poorer, 120)]),
        spirit("jpn_world_plants", "Plants in Forty Countries", "globe", "Work goes abroad, and dividends and quarrels come home.", &[(E::Income, 9), (E::Production, -2)], End::Years(12)).pulls(&[(Pull::Learned, 200), (Pull::Coast, 120)]),
        spirit("jpn_league", "The Chip League", "cpu", "Rivals share a laboratory and a bill. The state pays a third and asks for a seat.", &[(E::Research, 2), (E::Income, -4)], End::Years(12)).pulls(&[(Pull::Learned, 250)]),
    ],
    letters: &[
        letter("jpn_wave", "Tsunami and Reactor Failure", "A tsunami has struck the coast, and a nuclear power station has lost its cooling.", &[
            ("Shut every reactor for tests", &[R::Gain(E::EnergyCapacity, -7), R::Gain(E::Approval, 3), R::Gain(E::Cash, -50)]),
            ("Shut the oldest reactors", &[R::Gain(E::EnergyCapacity, -2), R::Gain(E::Approval, -7), R::Unrest(6), R::Gain(E::Cash, -50)]),
        ]),
        letter("jpn_fishermen", "Fishing Crew Detained", "A Russian patrol boat has seized a Japanese crew near the disputed islands.", &[
            ("Pay the fine and continue", &[R::Toward("RUS", 6), R::Party(-5)]),
            ("Lodge a formal protest", &[R::Toward("RUS", -8), R::Party(6)]),
        ]),
    ],
};
