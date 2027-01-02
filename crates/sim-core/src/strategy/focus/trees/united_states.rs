//! United States. Background: the largest economy, a budget in surplus after a long boom,
//! an overheated technology market, unmatched reach abroad and a sharply divided electorate.
//!
//! The plan is a large one: six arcs, each with a fork near its root, and two chains of missions
//! that open another step when they are missed. What the surplus is for is the opening question.
//! Its great focuses need votes in both houses, as they do in every elected country: see
//! `mandate.rs`. Every road is an authored possibility, and no later event is told as a fact.
use super::super::{FocusArc, FocusLarge};
use super::frames::at;
use super::short::*;

#[rustfmt::skip]
const SURPLUS_AND_CONGRESS: &[NationalFocus] = &[
    focus("usa_tax_cut", ECO, "Give the Surplus Back", "receipt", 90, "Income tax falls for everybody, and most for those who pay most. Offices learn to live on less.").not(&["usa_lockbox", "usa_invest"])
        .gives(&[R::Spirit("usa_own_money"), R::Gain(E::Approval, 4), R::Group(G::Business, 8), R::Group(G::Labour, -5)]),
    focus("usa_lockbox", ECO, "Pay Off the Debt", "vault", 110, "The surplus goes to those who lent. Nobody has ever cheered for that.").not(&["usa_tax_cut", "usa_invest"])
        .gives(&[R::Spirit("usa_thrift"), R::Gain(E::Income, 10), R::Legitimacy(3), R::Gain(E::Approval, -4)]).lean(4),
    focus("usa_invest", ECO, "Build with the Surplus", "hard_hat", 110, "Bridges, laboratories and schools, while there is money for once. Every district wants the first one.").not(&["usa_tax_cut", "usa_lockbox"])
        .gives(&[R::Spirit("usa_builders"), R::Group(G::Labour, 8), R::Gain(E::Cash, -30), R::Group(G::Business, -6)]),
    // The surplus goes back.
    focus("usa_estate_tax", ECO, "No Tax on Inheritance", "house", 110, "Farms and fortunes pass to the children whole. Farms are the ones on the poster.").all(&["usa_tax_cut"])
        .gives(&[R::Group(G::Business, 6), R::Group(G::Farmers, 6), R::Gain(E::Income, -6), R::Group(G::Labour, -4)]),
    focus("usa_light_rules", ECO, "Lighter Rules for Banks", "door_open", 130, "Banks may trade in whatever they can name. Inspectors get a smaller office.").all(&["usa_tax_cut"]).not(&["usa_wall_street"])
        .gives(&[R::Spirit("usa_easy_credit"), R::Group(G::Business, 7), R::Group(G::Civic, -6), R::Letter("usa_new_paper", 700)]),
    focus("usa_house_for_all", ECO, "A House for Every Buyer", "key", 150, "No deposit and few questions. Whole suburbs rise where there was scrub.").all(&["usa_light_rules"])
        .gives(&[R::Site("housing_estate", P::Usual, 50), R::Gain(E::Approval, 5), R::Group(G::Labour, 4), R::Gain(E::Income, -6)]),
    focus("usa_own_pension", ECO, "Pensions of Their Own", "coins", 170, "Young workers may put part of their contribution into shares. The old ones do the sums for them.").all(&["usa_estate_tax"]).needs(&[C::Finished(7)])
        .gives(&[R::Law(S::PensionAccounts), R::Group(G::Business, 7), R::Gain(E::Approval, -5), R::Gain(E::Cash, -25)]),
    focus("usa_one_rate", ECO, "A Return on One Card", "file_text", 160, "One rate for everybody and no more boxes. Accountants mourn, and so does the middle.").all(&["usa_estate_tax"]).needs(&[C::Any(&[C::ClearWin, C::Finished(12)])])
        .gives(&[R::Law(S::FlatTax), R::Gain(E::Administration, 4), R::Group(G::Labour, -7), R::Group(G::Professionals, -3)]),
    focus("usa_idle_offices", STA, "Close the Idle Agencies", "prohibit", 150, "Two departments are wound up and a third is sent to the states. Their lobbies march together.").any(&["usa_own_pension", "usa_one_rate"]).needs(&[C::Finished(10)])
        .gives(&[R::Gain(E::Income, 9), R::Group(G::CivilService, -9), R::Gain(E::Administration, -3)]),
    focus("usa_small_state", STA, "A Government That Fits", "package", 210, "It defends the coast, pays the old and leaves. Some counties wait for it after the storm.").all(&["usa_idle_offices", "usa_house_for_all"]).needs(&[C::Finished(18)])
        .gives(&[R::Gain(E::Income, 12), R::Group(G::Business, 8), R::Gain(E::PublicMood, -1), R::Group(G::Labour, -6)]),
    // The debt is paid.
    focus("usa_trust_fund", ECO, "A Lock on the Pension Fund", "lock", 120, "What workers pay in for old age may be spent on nothing else. Three committees look for the key.").all(&["usa_lockbox"])
        .gives(&[R::Legitimacy(5), R::Gain(E::Approval, 4), R::Gain(E::Income, -6), R::Group(G::Security, -3)]),
    focus("usa_paid_for", STA, "Nothing Unpaid For", "scales", 130, "Each new promise must name the old one it replaces. Speeches get shorter.").all(&["usa_lockbox"])
        .gives(&[R::Gain(E::Income, 8), R::Gain(E::Administration, 3), R::Group(G::Labour, -5), R::Group(G::Security, -4)]),
    focus("usa_cheap_money", ECO, "Cheap Money for Workshops", "trend_up", 150, "The state borrows nothing, so those who build can borrow for less.").all(&["usa_trust_fund"])
        .gives(&[R::Spirit("usa_low_rates"), R::Method("machine_works", "Computer-controlled tools"), R::Group(G::Business, 5), R::Group(G::Farmers, -4), R::Gain(E::Cash, -20)]),
    focus("usa_loopholes", ECO, "Close the Loopholes", "magnifying_glass_plus", 150, "Four hundred exemptions end, each with a firm of lawyers attached.").all(&["usa_paid_for"]).needs(&[C::Finished(7)])
        .gives(&[R::Gain(E::Income, 11), R::Group(G::Business, -9), R::Group(G::Professionals, -3), R::Legitimacy(3)]),
    focus("usa_rainy_day", ECO, "A Fund for a Rainy Day", "drop", 160, "Three good years are put aside for one bad one. Everybody can see the jar.").all(&["usa_trust_fund", "usa_paid_for"]).needs(&[C::Finished(10)])
        .gives(&[R::Gain(E::Cash, 70), R::Gain(E::Approval, -4), R::Group(G::Labour, -5), R::Letter("usa_jar", 500)]),
    focus("usa_last_bond", ECO, "The Last Bond", "seal", 210, "A country without debt is a strange thing for banks. They do not know where to put their money.").any(&["usa_rainy_day", "usa_loopholes"]).needs(&[C::DebtBelow(40), C::Finished(18)])
        .gives(&[R::Gain(E::Income, 15), R::Gain(E::Prestige, 6), R::Group(G::Business, -5), R::Gain(E::Approval, -2)]),
    // The surplus is built with.
    focus("usa_old_roads", ECO, "Infrastructure Repair", "wrench", 170, "Repair bridges, roads and power lines after years of poor maintenance.").all(&["usa_invest"])
        .gives(&[R::Project("power_spine"), R::Site("haulage", P::Poorest, 25), R::Group(G::Labour, 5), R::Gain(E::Cash, -45)]),
    focus("usa_double_labs", ECO, "Twice the Research Budget", "microscope", 150, "Every laboratory gets a second floor. What comes out of it is not promised.").all(&["usa_invest"])
        .gives(&[R::Research(200), R::Gain(E::Research, 5), R::Gain(E::Cash, -40), R::Group(G::Faith, -3)]),
    focus("usa_fast_trains", ECO, "Trains between the Cities", "train", 190, "Two coasts and one lake shore get fast lines. The airlines pay for the opposing advertisements.").all(&["usa_old_roads"]).needs(&[C::Finished(9)])
        .gives(&[R::Tech("high_speed_rail"), R::Project("rail_network"), R::Gain(E::Cash, -55), R::Group(G::Business, -4)]),
    focus("usa_new_works", ECO, "Works in the Poor Counties", "hammer", 200, "The delta and the mountains get plants, clinics and a reason to stay.").any(&["usa_old_roads", "usa_double_labs"]).needs(&[C::Finished(14)])
        .gives(&[R::Site("machine_works", P::Poorest, 40), R::Site("hospital", P::Poorest, 20), R::Unrest(-5), R::Gain(E::Income, -7)]),
    focus("usa_lab_to_line", ECO, "From the Laboratory to the Line", "gear", 150, "State engineers visit workshops that never had one. They are paid to be asked.").all(&["usa_double_labs"]).needs(&[C::Finished(7)])
        .gives(&[R::Tech("computer_aided_design"), R::Method("machine_works", "Computer-controlled tools"), R::Group(G::Labour, 4), R::Group(G::Business, -4), R::Gain(E::Cash, -30)]),
    focus("usa_great_works", ECO, "A Country That Builds", "buildings", 210, "Dams once, rails now. Grandchildren will use them and still be paying.").all(&["usa_fast_trains", "usa_new_works"]).needs(&[C::Finished(19)])
        .gives(&[R::Gain(E::Production, 6), R::Gain(E::PublicMood, 1), R::Group(G::Labour, 8), R::Gain(E::Income, -12), R::Group(G::Business, -5)]),
    // A crash, whoever governs.
    focus("usa_wall_street", ECO, "Financial Regulation", "gavel", 150, "Tighten supervision of banks and complex financial products, over industry objections.").all(&["growth_compact"]).not(&["usa_light_rules"]).needs(&[C::Any(&[C::PriceCrash, C::Finished(13)])])
        .gives(&[R::Law(S::SocialMarket), R::Spirit("usa_rules"), R::EndSpirit("usa_easy_credit"), R::Group(G::Business, -8)]),
    focus("usa_save_banks", ECO, "Save the Banks", "bank", 60, "Too much hangs on them to let them fall. They send a card.").all(&["growth_compact"]).not(&["usa_let_fall"]).needs(&[C::PriceCrash])
        .gives(&[R::Gain(E::Cash, -35), R::Gain(E::Production, 5), R::Group(G::Business, 9), R::Unrest(-4), R::Legitimacy(-5), R::Gain(E::Approval, -4)]),
    focus("usa_let_fall", ECO, "Let Them Fall", "warning", 60, "Three great names close on one Friday. By Monday it is everybody's problem.").all(&["growth_compact"]).not(&["usa_save_banks"]).needs(&[C::PriceCrash])
        .gives(&[R::Legitimacy(7), R::Group(G::Civic, 6), R::Gain(E::Production, -5), R::Gain(E::Income, -5), R::Unrest(6), R::Group(G::Business, -9)]),
    // Congress.
    focus("usa_campaign_money", STA, "Campaign Finance Reform", "hand_coins", 140, "Limit political donations and publish their sources.").all(&["open_government"])
        .open(&[C::Elected]).gives(&[R::Law(S::PublicFunding), R::Legitimacy(7), R::Group(G::Business, -6), R::Party(-6)]).lean(-4),
    focus("usa_great_bill", STA, "The Great Bill", "scroll", 150, "Twelve years of stalled reforms go into one vote while both houses are friendly.").all(&["civil_service"]).needs(&[C::Majority, C::Finished(6)])
        .open(&[C::Elected]).gives(&[R::Gain(E::Approval, 6), R::Gain(E::PublicMood, 1), R::Party(-15), R::Gain(E::Cash, -35)]),
    focus("usa_emergency", STA, "Permanent Emergency", "siren", 60, "Extend rule by decree and create a domestic secret police.").open(&[C::Unelected])
        .gives(&[R::Spirit("usa_command"), R::Law(S::SecretPolice), R::World(-6)]),
    focus("usa_restore", STA, "Constitutional Restoration", "scroll", 100, "End emergency rule and restore the presidency and Congress under the Constitution.").all(&["usa_emergency"]).open(&[C::Unelected])
        .gives(&[R::Law(S::PresidentialRule), R::Gain(E::Approval, 8), R::World(5), R::Group(G::Security, -8)]).lean(14),
];

#[rustfmt::skip]
const DIGITAL: &[NationalFocus] = &[
    focus("usa_free_net", ECO, "Hands off the Net", "wifi_high", 90, "No tax and no rule until somebody is hurt. It is not agreed who counts as somebody.").not(&["usa_net_rules"])
        .gives(&[R::Law(S::HandsOffNet), R::Spirit("usa_wild_net"), R::Group(G::Business, 6), R::Group(G::Civic, -5)]),
    focus("usa_net_rules", ECO, "Rules for the Net", "shield", 110, "What a firm knows about a person belongs to that person. Forms multiply.").not(&["usa_free_net"])
        .gives(&[R::Law(S::DataRights), R::Spirit("usa_trusted_net"), R::Group(G::Civic, 7), R::Gain(E::Income, -5)]),
    focus("usa_1", ECO, "Digital Infrastructure", "cpu", 120, "Connect schools and homes to fast networks and encourage technology firms.").any(&["usa_free_net", "usa_net_rules"])
        .gives(&[R::Spirit("usa_new_economy"), R::Tech("broadband_networks"), R::Gain(E::Cash, -25)]).lean(12),
    // The wild net.
    focus("usa_shares_for_staff", ECO, "Paid in Shares", "chart_line_up", 120, "Clerks become millionaires on paper. Some of them buy the boat.").all(&["usa_free_net"])
        .gives(&[R::Site("software_house", P::Usual, 30), R::Gain(E::Income, 7), R::Group(G::Labour, -5), R::Letter("usa_paper_rich", 300)]),
    focus("usa_long_patents", ECO, "Longer Patents", "seal", 130, "Whoever had the idea keeps it for a generation. So do those who bought it.").all(&["usa_shares_for_staff"]).not(&["usa_open_code"])
        .gives(&[R::Skill(Good::Electronics, 5), R::Group(G::Business, 7), R::Gain(E::Research, -4), R::World(-2)]),
    focus("usa_let_run", ECO, "Support for Tech Giants", "robot", 170, "Let large technology firms expand freely, to the benefit of research and business.").all(&["usa_long_patents"]).not(&["usa_break_up"]).needs(&[C::Finished(13)])
        .gives(&[R::Tech("cloud_platforms"), R::Gain(E::Income, 9), R::Group(G::Business, 6), R::Group(G::Labour, -6), R::Gain(E::PublicMood, -1)]),
    focus("usa_all_known", ECO, "Everything Is Known", "eye", 180, "Free maps, free post, free films. The bill is sent to the advertiser with a picture of you.").all(&["usa_let_run"]).needs(&[C::Finished(16)])
        .gives(&[R::Tech("mobile_computing"), R::Gain(E::Income, 11), R::Gain(E::Covert, 6), R::Group(G::Civic, -9), R::World(-2)]),
    // The trusted net.
    focus("usa_open_code", ECO, "Code Anybody Can Read", "terminal", 120, "What the state pays for is free to all. Rivals abroad are all, too.").all(&["usa_net_rules"]).not(&["usa_long_patents"])
        .gives(&[R::Gain(E::Research, 5), R::Group(G::Professionals, 6), R::Group(G::Business, -7), R::World(2)]),
    focus("usa_break_up", ECO, "Technology Antitrust", "hammer", 180, "Break up dominant technology companies to protect competition and personal data.").all(&["usa_open_code"]).not(&["usa_let_run"]).needs(&[C::Finished(13)])
        .gives(&[R::Spirit("usa_garage"), R::Group(G::Professionals, 5), R::Party(8), R::Group(G::Business, -10), R::Gain(E::Income, -4)]),
    focus("usa_public_square", ECO, "A Public Square Online", "chats", 190, "A network without advertisements, run like a park. Few people shout in it, and few come.").all(&["usa_break_up"]).needs(&[C::Finished(16)])
        .gives(&[R::Tech("electronic_government"), R::Gain(E::PublicMood, 2), R::Legitimacy(5), R::Gain(E::Cash, -35)]),
    // Chips and machines.
    focus("usa_fabs_abroad", ECO, "Draw Here, Build There", "globe", 110, "Designs stay in the valley and the plants go to Asia. The margin stays as well, for now.").all(&["export_offensive"]).not(&["usa_fabs_home"])
        .gives(&[R::Spirit("usa_designers"), R::Foothold("TWN", 8), R::Region("southeast_asia", 4), R::Group(G::Labour, -8)]),
    focus("usa_fabs_home", ECO, "Chip Plants at Home", "circuitry", 150, "The state pays a third of each plant. It is called an exception each time.").all(&["export_offensive"]).not(&["usa_fabs_abroad"])
        .gives(&[R::Site("chip_works", P::Usual, 60), R::Skill(Good::Electronics, 4), R::Group(G::Labour, 6), R::Gain(E::Cash, -35), R::Foothold("TWN", -6)]),
    focus("usa_finer_lines", ECO, "Finer Lines", "cpu", 170, "Circuits that no eye can check. The machines that draw them cost more than the building.").any(&["usa_fabs_abroad", "usa_fabs_home"]).needs(&[C::Finished(7)])
        .gives(&[R::Tech("deep_submicron_chips"), R::Tech("many_core_processors"), R::Gain(E::Cash, -40)]),
    focus("usa_engineer_visas", SOC, "Visas for Engineers", "suitcase", 110, "Half of the class came from elsewhere. Letting them stay is cheaper than training the other half.").any(&["usa_1", "usa_dream"])
        .gives(&[R::Gain(E::Research, 4), R::Toward("IND", 6), R::Group(G::Business, 5), R::Group(G::Labour, -7)]),
    focus("usa_thinking_machines", ECO, "Artificial Intelligence Plan", "robot", 210, "Invest in machine learning, advanced chips and automated electronics plants.").all(&["usa_finer_lines"]).any(&["usa_let_run", "usa_break_up", "usa_engineer_visas"]).needs(&[C::Finished(20)])
        .gives(&[R::Tech("machine_learning"), R::Skill(Good::Electronics, 4), R::Gain(E::Research, 4), R::Group(G::Labour, -8), R::Gain(E::Cash, -30)]),
    // Genes.
    focus("usa_gene_owners", ECO, "Genes with Owners", "flask", 120, "Whoever reads a gene first may license it. Doctors pay before they test.").all(&["usa_1"]).not(&["usa_gene_commons"])
        .gives(&[R::Tech("genome_mapping"), R::Skill(Good::Pharma, 6), R::Group(G::Business, 6), R::Group(G::Civic, -6), R::Gain(E::Approval, -2)]),
    focus("usa_gene_commons", ECO, "The Book of Genes Stays Open", "atom", 120, "Three billion letters are put online the same night. Nobody can sell them afterwards.").all(&["usa_1"]).not(&["usa_gene_owners"])
        .gives(&[R::Tech("genome_mapping"), R::Research(150), R::World(4), R::Group(G::Business, -7), R::Gain(E::Cash, -15)]),
    // When the boom ends.
    focus("usa_after_party", ECO, "After the Party", "hourglass", 90, "Empty offices with very good chairs. Those who stay write the software that will last.").any(&["usa_shares_for_staff", "usa_open_code", "usa_1"]).needs(&[C::PriceCrash])
        .gives(&[R::EndSpirit("usa_bubble"), R::Gain(E::Research, 4), R::Gain(E::Approval, -3), R::Gain(E::Cash, -20)]),
    focus("usa_spare_chips", ECO, "A Year of Chips in Store", "package", 80, "A strait on the other side of the world would stop the car plants in a month.").any(&["usa_fabs_abroad", "usa_fabs_home"]).needs(&[C::Any(&[C::TensionAbove(40), C::Refused(Good::Electronics), C::Hot(F::Taiwan, 55)])])
        .gives(&[R::Reserve("chips", 120), R::Gain(E::Cash, -25), R::Gain(E::Tension, 2)]),
    // The chain of the chip.
    mission("usa_m_chips", ECO, "Chips for Everybody", "cpu", "Chips make up at least six percent of all sales abroad.").any(&["usa_fabs_abroad", "usa_fabs_home"])
        .needs(&[C::Sells("chips", 6)]).within(2600).gives(&[R::Gain(E::Income, 8), R::Gain(E::Prestige, 3)]),
    focus("usa_home_screens", ECO, "Machines for Our Own Desks", "television", 120, "Others sell more chips. At home there is still a school without a computer in every county.").lost(&["usa_m_chips"])
        .gives(&[R::Site("computer_works", P::Usual, 30), R::Group(G::Professionals, 5), R::Gain(E::Cash, -20)]),
    mission("usa_m_pockets", ECO, "A Network in Every Pocket", "device_mobile", "Master mobile computing and cloud platforms.").any(&["usa_m_chips", "usa_home_screens"])
        .needs(&[C::Tech("mobile_computing"), C::Tech("cloud_platforms")]).within(4200).gives(&[R::Gain(E::Income, 9), R::Gain(E::InfluenceGain, 5)]),
    focus("usa_second_net", ECO, "The Second to Arrive", "path", 130, "Another country set the standard. Firms here pay for the licence and write better programs.").lost(&["usa_m_pockets"])
        .gives(&[R::Gain(E::Research, 5), R::Site("software_house", P::Usual, 30), R::Gain(E::Income, -6)]),
    mission("usa_m_minds", ECO, "Machines That Learn", "robot", "Master machine learning and make every chip the country uses.").any(&["usa_m_pockets", "usa_second_net"])
        .needs(&[C::Tech("machine_learning"), C::Makes("chips", 100)]).gives(&[R::Gain(E::Research, 8), R::Gain(E::Prestige, 8), R::Gain(E::Production, 4)]),
];

#[rustfmt::skip]
const OLD_INDUSTRY: &[NationalFocus] = &[
    focus("usa_open_doors", ECO, "Free Trade with Everybody", "arrows_left_right", 90, "Prices fall in every shop. So does the last shift in some towns.").not(&["usa_fair_trade"])
        .gives(&[R::Spirit("usa_cheap_shelves"), R::Gain(E::Approval, 3), R::World(4), R::Group(G::Labour, -9)]),
    focus("usa_fair_trade", ECO, "Trade on Our Terms", "scales", 100, "Whoever wants the largest market pays at the door. Buyers pay as well, and are told it is for the best.").not(&["usa_open_doors"])
        .gives(&[R::Law(S::ManagedTrade), R::Spirit("usa_guarded_works"), R::Group(G::Labour, 9), R::World(-5)]),
    // Open doors.
    focus("usa_hemisphere_deal", WOR, "One Market, Two Continents", "map_trifold", 150, "From the Arctic to the Cape without a tariff. Sugar is the one exception, as always.").all(&["usa_open_doors"])
        .gives(&[R::Region("latin_america", 6), R::Region("north_america", 6), R::Gain(E::Income, 7), R::Group(G::Labour, -6), R::Group(G::Farmers, -3)]),
    focus("usa_new_trades", SOC, "New Trades for Old Hands", "graduation", 130, "A welder of fifty learns to draw blood. It pays two thirds and has no whistle.").all(&["usa_hemisphere_deal"])
        .gives(&[R::Site("school", P::Poorest, 20), R::Group(G::Labour, 6), R::Unrest(-3), R::Gain(E::Cash, -30)]),
    focus("usa_services_first", ECO, "A Country of Offices", "buildings", 190, "It sells advice, films and insurance to the whole world. Nothing it makes can be dropped on a foot.").all(&["usa_new_trades"]).needs(&[C::Finished(16)])
        .gives(&[R::Site("offices", P::Usual, 60), R::Gain(E::Income, 13), R::Group(G::Professionals, 7), R::Group(G::Labour, -9), R::Gain(E::Production, -2)]),
    // Guarded works.
    focus("usa_steel_wall", ECO, "A Wall around Steel", "castle_turret", 100, "Foreign steel costs a third more from Monday. Car makers hear of it from the radio.").all(&["usa_fair_trade"])
        .gives(&[R::Duty("steel", 30, 0), R::Site("steelworks", P::Usual, 30), R::Toward("DEU", -7), R::Toward("JPN", -7), R::Toward("RUS", -5)]),
    focus("usa_buy_here", ECO, "The State Buys Here", "flag", 120, "Every bus, badge and bridge bolt carries the flag. Some of them cost double.").all(&["usa_fair_trade"])
        .gives(&[R::Gain(E::Production, 4), R::Group(G::Labour, 5), R::Gain(E::Procurement, -6), R::Toward("DEU", -3)]),
    focus("usa_rust_belt", ECO, "Industrial Renewal", "factory", 170, "Reopen steel plants with cleaner technology in former industrial regions.").any(&["usa_steel_wall", "usa_buy_here", "usa_old_roads"]).needs(&[C::Finished(10)])
        .gives(&[R::Method("steelworks", "Electric arc furnaces"), R::Site("steelworks", P::Usual, 40), R::Group(G::Labour, 8), R::Gain(E::Cash, -40)]),
    focus("usa_works_again", ECO, "The Whistle at Six", "gear_six", 200, "A million posts with boots and a pension. The machines they tend were bought in one year.").all(&["usa_rust_belt"]).needs(&[C::Finished(16)])
        .gives(&[R::Site("machine_works", P::Usual, 60), R::Tech("lean_production"), R::Group(G::Labour, 9), R::Group(G::Business, -6), R::Gain(E::Income, -7)]),
    // At the gate.
    focus("usa_sign_a_card", ECO, "Sign a Card", "users_four", 120, "Half of the names are enough for a union. Foremen stop leaving the list on the desk.").any(&["usa_open_doors", "usa_fair_trade"]).not(&["usa_right_to_work"])
        .gives(&[R::Group(G::Labour, 11), R::Gain(E::PublicMood, 1), R::Group(G::Business, -8), R::Gain(E::Income, -5)]),
    focus("usa_right_to_work", ECO, "Nobody Has to Join", "user", 100, "Dues become a choice. Plants move south, where the choice was made long ago.").any(&["usa_open_doors", "usa_fair_trade"]).not(&["usa_sign_a_card"])
        .gives(&[R::Gain(E::Income, 8), R::Group(G::Business, 7), R::Investors("car_works", 10), R::Group(G::Labour, -10)]),
    focus("usa_car_bet", ECO, "Cars for the Next Century", "steering_wheel", 190, "The great car towns learn to build small ones. They had hoped nobody would ask.").any(&["usa_double_labs", "usa_sign_a_card", "usa_right_to_work"]).needs(&[C::Finished(14)])
        .gives(&[R::Method("car_works", "Robots"), R::Skill(Good::Vehicles, 6), R::Group(G::Labour, -6), R::Gain(E::Cash, -35)]),
    // Energy.
    focus("usa_shale", ECO, "Shale Oil and Gas", "gas_pump", 180, "Expand horizontal drilling and hydraulic fracturing on private and federal land.").all(&["energy_security"]).not(&["usa_green_jobs"]).needs(&[C::Finished(6)])
        .gives(&[R::Law(S::ExtractFirst), R::Tech("horizontal_drilling"), R::Site("oil_field", P::Usual, 50), R::Site("gas_field", P::Usual, 40), R::Group(G::Civic, -8)]),
    focus("usa_green_jobs", ECO, "Clean Energy Jobs", "leaf", 170, "Support wind, solar and battery production to create industrial jobs.").all(&["energy_security"]).not(&["usa_shale"]).needs(&[C::Finished(6)])
        .gives(&[R::Law(S::GreenTransition), R::Tech("wind_farms"), R::Site("wind_power", P::Usual, 60), R::Group(G::Civic, 7), R::Group(G::Business, -6)]),
    focus("usa_deep_rock", ECO, "Gas from Deep Rock", "fire", 190, "Wells turn a corner two miles down. Ranchers count the cheques and smell the tap.").all(&["usa_shale"]).needs(&[C::Finished(13)])
        .gives(&[R::Tech("tight_rock_drilling"), R::Method("gas_field", "Offshore and shale wells"), R::Gain(E::EnergyCapacity, 6), R::Gain(E::PublicMood, -1), R::Gain(E::Cash, -20)]),
    focus("usa_sun_belt", ECO, "The Desert Pays", "lightning", 190, "Mirrors as far as the road goes. The wires to the cities take longer than the mirrors.").all(&["usa_green_jobs"]).needs(&[C::Finished(13)])
        .gives(&[R::Tech("cheap_solar"), R::Tech("smart_grids"), R::Gain(E::EnergyCapacity, 5), R::Group(G::Labour, 4), R::Gain(E::Cash, -50)]),
    mission("usa_oil_seller", ECO, "Energy Independence", "fire", "Sell more oil or gas abroad than the country buys.").any(&["usa_shale", "usa_green_jobs"])
        .needs(&[C::Any(&[C::Exports(Good::Oil), C::Exports(Good::Gas)])]).gives(&[R::Gain(E::Income, 8), R::Gain(E::Prestige, 6)]),
    // Fields.
    focus("usa_big_fields", ECO, "Get Big or Get Out", "tractor", 110, "One farmer, nine machines and a horizon. The village school closes in June.").all(&["harvest_guarantee"]).not(&["usa_family_farms"])
        .gives(&[R::Method("grain_farm", "Modern farming"), R::Gain(E::FoodCapacity, 5), R::Gain(E::Income, 6), R::Group(G::Farmers, -7)]),
    focus("usa_family_farms", ECO, "Save the Family Farm", "plant", 110, "Payments end at four hundred acres. The largest farms discover that they are several small ones.").all(&["harvest_guarantee"]).not(&["usa_big_fields"])
        .gives(&[R::Group(G::Farmers, 10), R::Unrest(-3), R::Gain(E::Income, -7), R::Region("latin_america", -2)]),
    // The chain of the works.
    mission("usa_m_steel", ECO, "Steel of Our Own", "hammer", "Works at home make 85% of the steel the country uses.").any(&["usa_open_doors", "usa_fair_trade"])
        .needs(&[C::Makes("steel", 85)]).within(2800).gives(&[R::Gain(E::Production, 3), R::Group(G::Labour, 5)]),
    focus("usa_quiet_mills", ECO, "Parks between the Mills", "tree", 130, "The furnaces did not come back. Lofts, trails and a museum of the furnaces did.").lost(&["usa_m_steel"])
        .gives(&[R::Site("housing_estate", P::Usual, 30), R::Gain(E::PublicMood, 1), R::Group(G::Labour, -6)]),
    mission("usa_m_cars", ECO, "Cars People Want", "steering_wheel", "Works at home make 85% of the cars the country buys.").any(&["usa_m_steel", "usa_quiet_mills"])
        .needs(&[C::Makes("cars", 85)]).within(4400).gives(&[R::Gain(E::Income, 8), R::Skill(Good::Vehicles, 5)]),
    focus("usa_guest_plants", ECO, "Foreign Badges, Local Hands", "handshake", 130, "Plants with a name from abroad hire in the south. The profit flies home on Fridays.").lost(&["usa_m_cars"])
        .gives(&[R::Investors("car_works", 20), R::Site("car_works", P::Poorest, 30), R::Toward("JPN", 5), R::Group(G::Labour, -4)]),
    mission("usa_m_tools", ECO, "The Toolmaker of the World", "gear", "Machine tools make up at least an eighth of all sales abroad.").any(&["usa_m_cars", "usa_guest_plants"])
        .needs(&[C::Sells("machine_tools", 13)]).gives(&[R::Gain(E::Production, 5), R::Gain(E::Income, 10), R::Gain(E::Prestige, 5)]),
];

#[rustfmt::skip]
const HEALTH_AND_CITIES: &[NationalFocus] = &[
    focus("usa_health", SOC, "Public Health Insurance", "first_aid", 180, "Extend health cover to those without it, at high public cost and against business resistance.").all(&["social_contract"]).not(&["usa_own_feet"])
        .open(&[C::Elected]).gives(&[R::Law(S::HealthFunds), R::Spirit("usa_covered"), R::Group(G::Business, -8), R::Gain(E::Cash, -40)]),
    focus("usa_own_feet", SOC, "Work-Based Welfare", "user", 120, "Tie benefits to work requirements to reduce spending, at the risk of hardship.").all(&["social_contract"]).not(&["usa_health"])
        .gives(&[R::Spirit("usa_self_reliance"), R::Gain(E::Income, 9), R::Group(G::Faith, 6), R::Unrest(4)]),
    // Cover for all.
    focus("usa_child_cover", SOC, "No Child without a Doctor", "heart", 130, "The easiest clause to vote for and the cheapest to keep. The parents are another bill.").all(&["usa_health"])
        .gives(&[R::Site("hospital", P::Poorest, 30), R::Tech("universal_vaccination"), R::Gain(E::Approval, 4), R::Gain(E::Income, -5)]),
    focus("usa_drug_prices", SOC, "The State Haggles", "pill", 150, "One buyer for forty million patients. Makers warn of cures that will never be found.").all(&["usa_health"]).not(&["usa_drug_freedom"])
        .gives(&[R::Gain(E::Income, 9), R::Gain(E::Approval, 5), R::Skill(Good::Pharma, -6), R::Group(G::Business, -7)]),
    focus("usa_one_payer", SOC, "One Insurer for All", "medic", 210, "The card works in every state and the insurers' towers are to let.").all(&["usa_child_cover", "usa_drug_prices"]).needs(&[C::Majority, C::Finished(17)])
        .open(&[C::Elected]).gives(&[R::Law(S::NationalHealth), R::Gain(E::PublicMood, 2), R::Group(G::Labour, 8), R::Group(G::Business, -11), R::Gain(E::Income, -10)]),
    // On their own feet.
    focus("usa_drug_freedom", SOC, "Let the Makers Set the Price", "flask", 130, "The world's medicines are found here, and paid for here.").all(&["usa_own_feet"]).not(&["usa_drug_prices"])
        .gives(&[R::Tech("targeted_therapies"), R::Skill(Good::Pharma, 7), R::Group(G::Business, 6), R::Gain(E::Approval, -6)]),
    focus("usa_church_kitchens", SOC, "Help from the Congregation", "church", 120, "The state pays and the parish serves. Grace is said before the soup.").all(&["usa_own_feet"])
        .gives(&[R::Law(S::FamilyCare), R::Group(G::Faith, 9), R::Gain(E::Income, 5), R::Group(G::Civic, -7)]),
    focus("usa_school_choice", SOC, "A Cheque for the School You Like", "student", 160, "Parents choose, and the emptiest school is left with those nobody chose.").all(&["usa_church_kitchens"]).needs(&[C::Finished(13)])
        .gives(&[R::Law(S::FaithSchools), R::Group(G::Faith, 7), R::Group(G::Business, 4), R::Group(G::Professionals, -8), R::Gain(E::PublicMood, -1)]),
    focus("usa_own_risk", SOC, "Everybody Insures Themselves", "shield", 210, "An account for each fear. The healthy do well out of it.").all(&["usa_drug_freedom", "usa_school_choice"]).needs(&[C::Finished(18)])
        .gives(&[R::Gain(E::Income, 15), R::Group(G::Business, 8), R::Gain(E::PublicMood, -2), R::Unrest(5)]),
    // Who may come.
    focus("usa_borderland", SOC, "Border Enforcement", "barricade", 130, "Strengthen barriers and patrols on the southern border, straining ties with Latin America.").not(&["usa_dream"])
        .gives(&[R::Law(S::ClosedBorders), R::Group(G::Security, 6), R::Party(8), R::Region("latin_america", -4), R::Region("north_america", -5)]),
    focus("usa_dream", SOC, "Path to Citizenship", "key", 140, "Offer legal status to undocumented residents and widen legal immigration.").not(&["usa_borderland"])
        .gives(&[R::Law(S::OpenDoor), R::Gain(E::Income, 8), R::Region("latin_america", 4), R::Group(G::Security, -6), R::Party(-8)]),
    // Schools and streets.
    focus("usa_schools", SOC, "School Standards", "graduation", 130, "Link federal school funding to regular testing and better access to university.").any(&["usa_health", "usa_own_feet"])
        .gives(&[R::Tech("open_universities"), R::Gain(E::Research, 3), R::Group(G::CivilService, -5), R::Gain(E::Cash, -20)]),
    focus("usa_tower_blocks", SOC, "New Homes Downtown", "buildings", 140, "The state builds again, lower this time and with front doors.").any(&["usa_dream", "usa_health"]).not(&["usa_rent_cheques"])
        .gives(&[R::Law(S::PublicHousing), R::Site("housing_estate", P::Usual, 40), R::Group(G::Labour, 7), R::Group(G::Business, -5)]),
    focus("usa_rent_cheques", SOC, "Cheques instead of Blocks", "house", 110, "The old towers are blown up on live television. Tenants get a cheque and a list of landlords.").any(&["usa_borderland", "usa_own_feet"]).not(&["usa_tower_blocks"])
        .gives(&[R::Gain(E::Income, 6), R::Group(G::Business, 7), R::Unrest(3), R::Group(G::Labour, -5)]),
    focus("usa_long_terms", SOC, "Three Times and Out", "gavel", 110, "A third offence is for life, whatever it was. New prisons are the largest employer in nine counties.").any(&["usa_rent_cheques", "usa_tower_blocks"]).not(&["usa_second_chance"])
        .gives(&[R::Law(S::PrisonLabour), R::Unrest(-7), R::Group(G::Security, 7), R::Group(G::Civic, -9), R::World(-2)]),
    focus("usa_second_chance", SOC, "A Second Chance", "door_open", 140, "Shorter terms, a trade and a bus ticket home. One man in ten uses it badly, on the front page.").any(&["usa_rent_cheques", "usa_tower_blocks"]).not(&["usa_long_terms"])
        .gives(&[R::Law(S::CommunityPolicing), R::Group(G::Civic, 9), R::Gain(E::Income, 5), R::Group(G::Security, -8), R::Party(-6)]),
    focus("usa_gun_checks", SOC, "A Check before Every Sale", "magnifying_glass_plus", 130, "A three-day wait at the counter. In some states it costs the seat of whoever voted for it.").all(&["usa_second_chance"]).needs(&[C::Finished(6)])
        .gives(&[R::Gain(E::PublicMood, 1), R::Unrest(-4), R::Group(G::Civic, 6), R::Party(-12), R::Group(G::Farmers, -6)]),
    focus("usa_painkillers", SOC, "Opioid Treatment", "pill", 170, "Fund treatment and prosecute drug companies that encouraged dangerous painkiller use.").any(&["usa_schools", "usa_child_cover", "usa_church_kitchens"]).needs(&[C::Finished(15)])
        .gives(&[R::Gain(E::Approval, 5), R::Legitimacy(4), R::Group(G::Business, -5), R::Gain(E::Cash, -30)]),
    // A divided country.
    focus("usa_heal", SOC, "National Reconciliation", "handshake", 180, "Support local dialogue and cooperation between the parties to reduce division.").any(&["usa_dream", "usa_borderland"]).needs(&[C::UnrestAbove(25)])
        .open(&[C::Elected]).gives(&[R::Spirit("usa_truce"), R::Unrest(-8), R::Legitimacy(5), R::Party(-15)]),
    focus("usa_guard", SOC, "The Guard in the Streets", "shield_warning", 60, "Lorries park beside the burnt shops. It is quiet, in a way.").any(&["usa_dream", "usa_borderland"]).needs(&[C::UnrestAbove(35)])
        .gives(&[R::Unrest(-14), R::Group(G::Security, 5), R::Legitimacy(-6), R::Group(G::Civic, -8)]),
    mission("usa_m_trust", SOC, "Most People Are Content", "smiley", "Twelve focuses later, six of ten approve and the streets are calm.").any(&["usa_health", "usa_own_feet"])
        .needs(&[C::Approval(60), C::UnrestBelow(15), C::Finished(12)]).gives(&[R::Gain(E::PublicMood, 1), R::Legitimacy(6)]),
];

#[rustfmt::skip]
const ALLIANCES_OR_HOME: &[NationalFocus] = &[
    focus("usa_2", WOR, "Global Leadership", "globe", 130, "Lead alliances and international institutions in responding to major crises.").not(&["usa_come_home"])
        .gives(&[R::Spirit("usa_world_order"), R::Gain(E::InfluenceGain, 6), R::Cohesion(6), R::Gain(E::Prestige, 5), R::Gain(E::Income, -7), R::Gain(E::Approval, -3)]).lean(14),
    focus("usa_come_home", WOR, "Reduced Overseas Role", "house", 120, "Close foreign bases and cut commitments, weakening alliances but saving money.").not(&["usa_2"])
        .gives(&[R::Spirit("usa_fortress"), R::Gain(E::Approval, 4), R::Gain(E::Procurement, 8), R::World(-3), R::Gain(E::Prestige, -5), R::Cohesion(-10), R::Toward("DEU", -6), R::Toward("JPN", -6)]),
    // Leading.
    focus("usa_east_gate", WOR, "New Members in the East", "door_open", 150, "Three joined last year and nine more stand at the door. Moscow counts the chairs.").all(&["usa_2"]).not(&["usa_moscow_first"])
        .gives(&[R::Region("europe", 7), R::Foothold("LTU", 10), R::Cohesion(5), R::Toward("RUS", -12), R::Gain(E::Tension, 3)]),
    focus("usa_moscow_first", WOR, "Moscow First", "handshake", 140, "Fewer warheads, more wheat and a telephone that is answered. Warsaw asks what was said about Warsaw.").all(&["foreign_service"]).not(&["usa_east_gate"])
        .gives(&[R::Toward("RUS", 14), R::Treaty("RUS", D::Trade, D::Energy), R::Gain(E::Tension, -4), R::Region("europe", -5), R::Cohesion(-4)]),
    focus("usa_pacific", WOR, "Pacific Priority", "waves", 150, "Shift diplomatic and military attention to Asia, deepening ties with Japan.").all(&["usa_2"]).not(&["usa_engage"])
        .gives(&[R::Treaty("JPN", D::Technology, D::Basing), R::Toward("JPN", 8), R::Region("southeast_asia", 5), R::Gain(E::Readiness, 6), R::Heat(F::Taiwan, 6), R::Gain(E::Cash, -20), R::Toward("CHN", -12)]),
    focus("usa_old_friends", WOR, "Alliance Renewal", "users_four", 180, "Rebuild trust with major allies through consultation and shared funding.").any(&["usa_east_gate", "usa_pacific"]).not(&["usa_pay_up"]).needs(&[C::Finished(16)])
        .gives(&[R::Toward("GBR", 6), R::Toward("DEU", 8), R::Toward("JPN", 6), R::Cohesion(8), R::Gain(E::Cash, -40)]).lean(4),
    focus("usa_steward", WOR, "The Table and the Chairs", "star", 210, "The rules outlast those who wrote them, if the largest guest keeps them as well.").all(&["usa_old_friends"]).needs(&[C::Finished(20)])
        .gives(&[R::Gain(E::EnvoySlots, 1), R::World(7), R::Gain(E::InfluenceGain, 6), R::Gain(E::Combat, -2), R::Gain(E::Income, -6)]),
    // Coming home.
    focus("usa_engage", WOR, "Engagement with Beijing", "swap", 140, "Expand trade with China to lower tension, despite concern over American jobs.").any(&["usa_open_doors", "usa_come_home"]).not(&["usa_pacific"])
        .gives(&[R::Offer("CHN", Pact::Trade), R::Toward("CHN", 8), R::Heat(F::Taiwan, -10), R::Gain(E::Income, 7), R::Group(G::Labour, -7), R::Foothold("TWN", -5)]),
    focus("usa_close_bases", WOR, "The Last Ship from the Gulf", "anchor", 150, "Flags come down in the heat. The princes ask who will answer the telephone now.").all(&["usa_come_home"])
        .gives(&[R::Gain(E::Income, 9), R::Heat(F::Gulf, -8), R::Toward("SAU", -12), R::Gain(E::Readiness, -6)]),
    focus("usa_own_shore", WOR, "Our Own Shore First", "map", 140, "From the Arctic to the Canal, nobody else is to have a say. The neighbours have heard this before.").all(&["usa_come_home"])
        .gives(&[R::Region("caribbean", 8), R::Region("north_america", 7), R::Region("europe", -5), R::Region("africa", -3)]),
    focus("usa_pay_up", WOR, "Allied Cost Sharing", "receipt", 150, "Demand payment for American protection, at a cost to relations with allies.").any(&["usa_close_bases", "usa_own_shore"]).not(&["usa_old_friends"]).needs(&[C::Finished(13)])
        .gives(&[R::Gain(E::Cash, 70), R::Party(8), R::Toward("DEU", -9), R::Toward("JPN", -8), R::Cohesion(-6)]).lean(-4),
    focus("usa_two_oceans", WOR, "Two Oceans Are Enough", "castle_turret", 210, "No entangling promises. The world goes on without its policeman, louder than before.").all(&["usa_pay_up"]).needs(&[C::Finished(18)])
        .gives(&[R::Gain(E::Income, 15), R::Gain(E::Approval, 5), R::Cohesion(-12), R::Gain(E::InfluenceGain, -7), R::Gain(E::Tension, 5)]),
    // In between.
    focus("usa_holy_land", WOR, "Levant Peace Conference", "peace", 160, "Bring the parties together for extended talks under American mediation.").all(&["summit_circuit"])
        .gives(&[R::Talks(F::Levant, 22), R::Heat(F::Levant, -12), R::Gain(E::Prestige, 4), R::Group(G::Faith, -6)]),
    focus("usa_drug_war", WOR, "Helicopters for the Andes", "parachute", 130, "The crops are sprayed from the air and planted again one valley further.").any(&["foreign_service", "usa_own_shore"])
        .gives(&[R::Foothold("COL", 14), R::Heat(F::Andes, 8), R::Group(G::Security, 5), R::Region("latin_america", -3), R::Gain(E::Cash, -15)]),
    focus("usa_havana", WOR, "Normalisation with Cuba", "sailboat", 130, "Reopen the embassy in Havana and begin to ease half a century of hostility.").any(&["usa_engage", "usa_come_home", "usa_holy_land"])
        .gives(&[R::Toward("CUB", 16), R::Embassy("CUB"), R::Letter("usa_exiles", 200), R::Party(-8)]),
    focus("usa_line_in_sand", WOR, "A Line in the Sand", "flag_banner", 60, "Two fleets and one sentence. It has to mean what it says.").any(&["usa_2", "usa_come_home"]).needs(&[C::TensionAbove(45)])
        .gives(&[R::Gain(E::Readiness, 14), R::Gain(E::Prestige, 5), R::Gain(E::Tension, 4), R::World(-3)]),
    mission("usa_hemisphere", WOR, "Good Neighbour Policy", "map", "Hold three Latin American states in the sphere, or four of any region.").all(&["summit_circuit"])
        .needs(&[C::Any(&[C::Region("latin_america", 3), C::Sphere(4)])]).gives(&[R::Gain(E::Income, 6), R::Heat(F::Andes, -8), R::Gain(E::EnvoyEffect, 6)]),
    mission("usa_seven_friends", WOR, "Alliance Network", "shield_star", "Ten focuses later the country still stands in alliance with five powers.").all(&["usa_2"])
        .needs(&[C::Allies(5), C::Finished(10)]).gives(&[R::Gain(E::Combat, 3), R::Gain(E::Influence, 40)]),
    focus("usa_quarter_millennium", STA, "National Anniversary", "confetti", 210, "Mark 250 years of independence with national ceremonies and civic projects.").any(&["usa_steward", "usa_two_oceans", "usa_hemisphere", "usa_seven_friends"]).needs(&[C::Year(2022), C::Finished(24)])
        .gives(&[R::Gain(E::Prestige, 6), R::Legitimacy(8), R::Unrest(-8), R::Gain(E::Cash, -40), R::Letter("usa_toast", 60)]),
];

#[rustfmt::skip]
const FORCES_AND_SPACE: &[NationalFocus] = &[
    focus("usa_3", ARM, "Full Spectrum Dominance", "airplane", 180, "Link land, sea, air and space forces in one command network.").all(&["force_review"]).not(&["usa_dividend"])
        .gives(&[R::Tech("networked_command"), R::Gain(E::Combat, 5), R::Group(G::Security, 7), R::Gain(E::Cash, -45), R::Infamy(3)]).lean(6),
    focus("usa_dividend", ARM, "Peace Dividend", "dove", 120, "Close surplus bases and reduce the army while the country is at war with nobody.").all(&["force_review"]).not(&["usa_3"]).needs(&[C::Peace])
        .gives(&[R::Gain(E::Procurement, 10), R::Gain(E::Income, 10), R::Gain(E::Tension, -2), R::Gain(E::Army, -10), R::Group(G::Security, -8)]),
    // More.
    focus("usa_shield", ARM, "National Missile Defence", "shield_chevron", 200, "Build a missile shield against limited attacks, over Russian and Chinese objections.").all(&["usa_3"]).needs(&[C::Finished(4)])
        .gives(&[R::Tech("early_warning_radar"), R::Project("missile_shield"), R::Toward("RUS", -10), R::Toward("CHN", -7), R::Gain(E::Cash, -30)]),
    focus("usa_twelve_decks", ARM, "Twelve Carriers", "anchor_simple", 190, "Each is a town of five thousand with a runway. Each needs two more in the yard.").all(&["usa_3"]).not(&["usa_silent_boats"]).needs(&[C::Finished(8)])
        .gives(&[R::Tech("missile_ships"), R::Gain(E::Navy, 16), R::Site("shipyard", P::Coast, 30), R::Gain(E::Income, -8)]),
    focus("usa_drones", ARM, "Remotely Piloted Aircraft", "drone", 170, "Expand the use of armed drones, raising questions about accountability abroad.").any(&["usa_shield", "usa_twelve_decks"]).needs(&[C::Finished(9)])
        .gives(&[R::Tech("unmanned_aircraft"), R::Gain(E::Air, 10), R::World(-4), R::Infamy(4)]),
    focus("usa_first_strike", ARM, "Strike First", "crosshair", 150, "The new doctrine fits on one page. Every capital has read it by lunch.").all(&["usa_3"]).needs(&[C::TensionAbove(45)])
        .gives(&[R::Gain(E::Readiness, 12), R::Gain(E::Combat, 4), R::Infamy(10), R::World(-7)]),
    focus("usa_any_war", ARM, "Two Wars at Once", "sword", 210, "The forces can fight on two oceans in one week. Nobody has worked out how to end either.").all(&["usa_drones"]).any(&["usa_shield", "usa_twelve_decks"]).needs(&[C::Finished(18)])
        .gives(&[R::Doctrine(Doctrine::Firepower), R::Gain(E::Army, 10), R::Gain(E::Navy, 8), R::Gain(E::Income, -12), R::Gain(E::Approval, -4)]),
    // Less.
    focus("usa_fewer_warheads", ARM, "Fewer Warheads", "peace", 150, "Silos are blown up with both sides watching. The farmer gets the hole.").all(&["usa_dividend"])
        .gives(&[R::Toward("RUS", 10), R::World(5), R::Gain(E::Income, 6), R::Gain(E::Combat, -3), R::Group(G::Security, -5)]),
    focus("usa_swords", ARM, "Tanks into Tractors", "swap", 160, "Three arms towns are asked what else they can weld.").all(&["usa_dividend"]).needs(&[C::Finished(7)])
        .gives(&[R::Site("machine_works", P::Usual, 40), R::Skill(Good::Machinery, 5), R::Skill(Good::Arms, -6), R::Gain(E::Procurement, -4)]),
    focus("usa_silent_boats", ARM, "Few and Silent", "waves", 180, "No more parades of grey steel. What guards the sea cannot be seen, and so cannot be thanked.").all(&["usa_fewer_warheads"]).not(&["usa_twelve_decks"]).needs(&[C::Finished(10)])
        .gives(&[R::Tech("silent_submarines"), R::Gain(E::Combat, 4), R::Gain(E::Navy, -8), R::Gain(E::Prestige, -3)]),
    focus("usa_minimum", ARM, "Enough Is Enough", "shield", 200, "A small force that nobody can surprise. Allies ask whether it is small enough to forget them.").all(&["usa_silent_boats", "usa_swords"]).needs(&[C::Finished(16)])
        .gives(&[R::Doctrine(Doctrine::Depth), R::Gain(E::Income, 14), R::Gain(E::Army, -10), R::Cohesion(-6)]),
    // Those who serve.
    focus("usa_better_pay", ARM, "Pay for Those Who Serve", "medal", 120, "Sergeants no longer queue for food stamps. Recruiters get a better desk.").all(&["joint_command"]).not(&["usa_service_year"])
        .gives(&[R::Group(G::Security, 7), R::Gain(E::Readiness, 8), R::Gain(E::Income, -6)]),
    focus("usa_service_year", ARM, "A Year for the Country", "users_four", 130, "At eighteen everybody serves, in boots or in a clinic. Campuses fill with leaflets.").all(&["joint_command"]).not(&["usa_better_pay"])
        .gives(&[R::Law(S::SelectiveService), R::Gain(E::Army, 12), R::Unrest(5), R::Group(G::Professionals, -7)]),
    focus("usa_next_century", ARM, "Alliance Modernisation", "strategy", 220, "Update alliance commitments, planning and forces for new threats.").any(&["usa_seven_friends", "usa_any_war", "usa_minimum"]).needs(&[C::Finished(24)])
        .gives(&[R::Gain(E::EnvoySlots, 1), R::Cohesion(10), R::Gain(E::Cash, -45)]),
    // Those who watch.
    focus("usa_homeland", STA, "Homeland Security", "shield_star", 110, "Combine domestic security agencies and widen their powers, over civil liberties objections.").all(&["listening_posts"]).not(&["usa_liberties"])
        .gives(&[R::Law(S::BulkCollection), R::Service(B::CounterIntelligence, 12), R::Group(G::Security, 7), R::Group(G::Civic, -9)]),
    focus("usa_liberties", STA, "Civil Liberties Protection", "scales", 110, "Require warrants and court oversight for surveillance, limiting signals intelligence.").all(&["listening_posts"]).not(&["usa_homeland"])
        .open(&[C::Elected]).gives(&[R::Legitimacy(6), R::Group(G::Civic, 9), R::Service(B::Signals, -6), R::Group(G::Security, -6)]),
    focus("usa_strong_locks", STA, "Strong Locks for Everybody", "fingerprint", 160, "Nobody can read the letters, including those who would like to for good reasons.").all(&["usa_liberties"]).needs(&[C::Finished(9)])
        .gives(&[R::Tech("strong_encryption"), R::Tech("cyber_defence"), R::Group(G::Civic, 6), R::Service(B::Signals, -8)]),
    // Space.
    focus("usa_moonshot", ECO, "Return to the Moon", "rocket_launch", 220, "Fund reusable rockets and space infrastructure for a return to the Moon.").any(&["usa_invest", "usa_lockbox", "usa_3"]).not(&["usa_private_pads"]).needs(&[C::Finished(9)])
        .gives(&[R::Project("space_station"), R::Research(180), R::Gain(E::Prestige, 8), R::Gain(E::Cash, -65)]),
    focus("usa_private_pads", ECO, "Rockets for Rent", "rocket", 170, "The state no longer builds them, it books a seat. The first three fall into the sea.").any(&["usa_free_net", "usa_tax_cut", "usa_dividend"]).not(&["usa_moonshot"]).needs(&[C::Finished(9)])
        .gives(&[R::Tech("satellite_navigation"), R::Site("aircraft_works", P::Coast, 40), R::Group(G::Business, 7), R::Gain(E::Prestige, -4)]),
    focus("usa_watch_earth", ECO, "Watching the Earth", "globe", 190, "Forty satellites that look down. Farmers, generals and storms all appear in the same picture.").any(&["usa_moonshot", "usa_private_pads"]).needs(&[C::Finished(14)])
        .gives(&[R::Tech("earth_observation"), R::Service(B::Analysis, 8), R::Gain(E::Research, 4), R::Gain(E::Cash, -35)]),
    focus("usa_red_dust", ECO, "Red Dust", "star", 220, "Two years there and back. The crew is chosen from those who do not mind the quiet.").all(&["usa_watch_earth"]).needs(&[C::Tech("reusable_rockets"), C::Finished(23)])
        .gives(&[R::Gain(E::Prestige, 15), R::Gain(E::Research, 7), R::Gain(E::Cash, -90)]),
];

#[rustfmt::skip]
pub(super) const LARGE: FocusLarge = FocusLarge {
    country: "USA",
    // Every focus of the earlier plan has a place in the arcs.
    without: &[],
    arcs: &[
        FocusArc { name: "The Surplus and Congress", icon: "coins", limb: ECO, focuses: SURPLUS_AND_CONGRESS, shared: &[
            at("growth_compact", ECO, &[], &["usa_tax_cut", "usa_lockbox", "usa_invest"]),
            at("open_government", STA, &[], &[]), at("civil_service", STA, &["open_government"], &[]),
        ] },
        FocusArc { name: "The Digital Economy", icon: "cpu", limb: ECO, focuses: DIGITAL, shared: &[
            at("export_offensive", ECO, &[], &[]),
        ] },
        FocusArc { name: "Old Industry and Trade", icon: "factory", limb: ECO, focuses: OLD_INDUSTRY, shared: &[
            at("energy_security", ECO, &[], &[]), at("harvest_guarantee", ECO, &[], &[]),
        ] },
        FocusArc { name: "Health and Cities", icon: "first_aid", limb: SOC, focuses: HEALTH_AND_CITIES, shared: &[
            at("social_contract", SOC, &[], &[]),
        ] },
        FocusArc { name: "Alliances or Home", icon: "globe", limb: WOR, focuses: ALLIANCES_OR_HOME, shared: &[
            at("foreign_service", WOR, &[], &[]), at("summit_circuit", WOR, &["foreign_service"], &[]),
        ] },
        FocusArc { name: "Forces and Space", icon: "rocket_launch", limb: ARM, focuses: FORCES_AND_SPACE, shared: &[
            at("force_review", ARM, &[], &[]), at("joint_command", ARM, &[], &["usa_3", "usa_dividend"]), at("listening_posts", STA, &[], &[]),
        ] },
    ],
};

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "USA",
    motto: "The leading power, divided at home",
    limbs: ["The Economy", "American Society", "The Capitol", "Alliances and Diplomacy", "The Pentagon"],
    trunk: [
        local("Budget Surplus Plan", "Decide how the budget surplus should be shared between taxes, debt and investment.", &[]),
        local("National Fuel Security", "Expand domestic energy supply to meet demand from homes, industry and transport.", &[]),
        local("Farm Bill", "Renew support for grain farmers and strengthen food production.", &[R::Group(G::Farmers, 6)]),
        local("High-Technology Exports", "Open foreign markets for American electronics, aircraft and software.", &[R::Factory(Good::Electronics)]),
        local("Open Meetings Rules", "Publish records and require public meetings to improve trust in government.", &[R::Law(S::OpenRecords)]),
        local("Federal Agency Reform", "Remove overlapping duties and simplify the work of federal agencies.", &[]),
        local("Household Costs Plan", "Focus on wages, school fees and medical costs for working families.", &[R::Group(G::Labour, 4)]),
        local("Foreign Service Expansion", "Open more diplomatic posts and train more staff in foreign languages.", &[]),
        local("Shuttle Diplomacy", "Send senior envoys between capitals to support talks in the Levant.", &[R::Talks(F::Levant, 8)]),
        local("Modern Interception", "Improve interception and hire analysts able to sort the growing volume of data.", &[R::Service(B::Analysis, 5)]),
        local("Quadrennial Defence Review", "Review forces, spending and readiness against future threats.", &[]),
        local("Joint Command Reform", "Improve cooperation and communications among the armed services.", &[R::Commander]),
    ],
    late: super::late::USA,
    // Everything of its own stands in the arcs.
    own: &[],
    spirits: &[
        spirit("usa_bubble", "Technology Share Boom", "chart_line_up", "Investors pay very high prices for technology firms with little or no profit.", &[(E::Income, 8)], End::Years(2)).opening(),
        spirit("usa_new_economy", "The New Economy", "cpu", "Fast networks and technology firms raise growth and research.", &[(E::Research, 5), (E::Income, 6)], End::Years(12)),
        spirit("usa_rules", "Financial Oversight", "gavel", "Stricter rules make banking safer and restore public confidence.", &[(E::PublicMood, 1), (E::Income, 5)], End::Years(12)),
        spirit("usa_truce", "Political Truce", "handshake", "Less partisan conflict improves public life and influence abroad.", &[(E::PublicMood, 1), (E::InfluenceGain, 4)], End::Years(8)),
        spirit("usa_own_money", "Money in Their Own Pockets", "receipt", "Families spend what the state no longer takes. Public works wait their turn.", &[(E::PublicMood, 1), (E::Income, -7)], End::Years(12)).pulls(&[(Pull::Homes, 200)]),
        spirit("usa_thrift", "Debt Going Down", "vault", "Each year a little less goes to lenders. Each year somebody asks what for.", &[(E::Income, 5), (E::PublicMood, -1)], End::Years(12)).pulls(&[(Pull::Learned, 120)]),
        spirit("usa_builders", "Cranes in Every District", "hard_hat", "Concrete is poured from coast to coast, and every ribbon has two congressmen on it.", &[(E::Production, 3), (E::Income, -6)], End::Years(12)).pulls(&[(Pull::Heavy, 250), (Pull::Poorer, 80)]),
        spirit("usa_easy_credit", "Easy Credit", "coins", "Anybody can borrow, and everybody does.", &[(E::Income, 9), (E::Production, -1)], End::Years(10)).pulls(&[(Pull::Homes, 120)]),
        spirit("usa_low_rates", "Low Interest", "trend_up", "Machines are bought on terms nobody has seen for thirty years.", &[(E::Production, 3), (E::Income, -2)], End::Years(12)).pulls(&[(Pull::Heavy, 120)]),
        spirit("usa_wild_net", "The Wild Net", "wifi_high", "A new firm every hour, and a new fraud every two.", &[(E::Income, 6), (E::Covert, -6)], End::Years(12)).pulls(&[(Pull::Learned, 200)]),
        spirit("usa_trusted_net", "The Trusted Net", "shield", "People shop and talk online without looking over their shoulder. It costs the shops a department.", &[(E::PublicMood, 1), (E::Income, -3)], End::Years(12)),
        spirit("usa_designers", "Designed Here", "globe", "The best drawings in the world, and not a screwdriver in the building.", &[(E::Research, 4), (E::Production, -2)], End::Years(12)).pulls(&[(Pull::Learned, 150)]),
        spirit("usa_cheap_shelves", "Full Shelves, Quiet Towns", "storefront", "A shirt costs less than lunch. Nobody in the county sews shirts.", &[(E::Income, 7), (E::Production, -3)], End::Years(12)).pulls(&[(Pull::Coast, 120), (Pull::Homes, 100)]),
        spirit("usa_guarded_works", "Guarded Works", "castle_turret", "Plants hire behind a high tariff. What they make is dear and sells at home.", &[(E::Production, 3), (E::Income, -4)], End::Years(12)).pulls(&[(Pull::Heavy, 300)]),
        spirit("usa_covered", "Everybody Has a Card", "first_aid", "People see a doctor before it is urgent. The bill is urgent every autumn.", &[(E::PublicMood, 2), (E::Income, -6)], End::Years(15)),
        spirit("usa_self_reliance", "On Their Own Feet", "user", "Work is found, often two at once.", &[(E::Production, 2), (E::PublicMood, -1)], End::Years(12)).pulls(&[(Pull::Light, 120)]),
        spirit("usa_command", "Government by Decree", "siren", "Emergency powers have replaced normal constitutional government.", &[(E::Covert, 15), (E::PublicMood, -2)], End::Rule),
        spirit("usa_world_order", "Rules-Based Order", "globe", "Leadership in international institutions supports American diplomacy.", &[(E::EnvoyEffect, 8), (E::InfluenceGain, 4)], End::While(C::InfamyBelow(45))),
        spirit("usa_fortress", "Reduced Commitments", "castle_turret", "Savings at home come with declining influence abroad.", &[(E::Covert, 10), (E::Income, 10), (E::InfluenceGain, -5)], End::Years(12)),
        spirit("usa_garage", "New Technology Firms", "lightbulb", "More competition gives small technology companies room to grow.", &[(E::Research, 5), (E::Income, 6)], End::Years(15)),
    ],
    letters: &[
        letter("usa_exiles", "Exile Protest in Miami", "Cuban exile families are protesting against talks with Havana, while others hope to travel.", &[
            ("Continue the talks", &[R::Offer("CUB", Pact::Trade), R::Party(-8)]),
            ("Suspend the talks", &[R::Toward("CUB", -8), R::Party(8)]),
        ]),
        letter("usa_toast", "Anniversary Address", "Two drafts of the anniversary speech are ready. One stresses national achievements, the other unfinished promises.", &[
            ("Stress achievements", &[R::Gain(E::Prestige, 4), R::Gain(E::Approval, 3), R::Group(G::Civic, -4)]),
            ("Stress unfinished promises", &[R::Legitimacy(6), R::Group(G::Civic, 6), R::Party(-5)]),
        ]),
        letter("usa_new_paper", "A Paper Nobody Understands", "Banks sell loans on houses, cut into slices and tied with a ribbon. An inspector asks to see inside.", &[
            ("Let the inspector look", &[R::Gain(E::Income, -6), R::Group(G::Business, -6), R::Legitimacy(5)]),
            ("The market knows best", &[R::Gain(E::Cash, 40), R::Group(G::Business, 5), R::Gain(E::PublicMood, -1)]),
        ]),
        letter("usa_paper_rich", "Rich on Paper", "A firm that has never sold anything is worth more than the steel industry. Its staff ask for a tax date.", &[
            ("Tax the shares now", &[R::Gain(E::Cash, 35), R::Group(G::Professionals, -7), R::Group(G::Labour, 4)]),
            ("Wait until they are sold", &[R::Group(G::Professionals, 6), R::Gain(E::Income, -3), R::Gain(E::Approval, 2), R::Group(G::Labour, -3)]),
        ]),
        letter("usa_jar", "Hands in the Jar", "The rainy day fund has grown large enough to be noticed. Nine governors report rain.", &[
            ("Keep the lid on", &[R::Gain(E::Income, 5), R::Gain(E::Approval, -5), R::Legitimacy(3)]),
            ("Open it a little", &[R::Gain(E::Cash, -35), R::Gain(E::Approval, 6), R::Unrest(-3)]),
        ]),
    ],
};
