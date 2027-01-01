//! Where a country lies, and what it can do there.
use super::*;

const fn part(key: &'static str, name: &'static str, focuses: &'static [NationalFocus], letters: &'static [FocusLetter]) -> FocusModule {
    FocusModule { key, slot: FocusSlot::Region, name, focuses, spirits: &[], letters }
}
pub(super) const LIST: [FocusModule; 12] = [
    part("west_africa", "West Africa", &[
        focus("wa_money", WOR, "One Money for the Region", "coins", 160, "A common currency with {near_name} and others. {capital} gives up its own interest rate.").all(&["foreign_service"]).not(&["wa_own"])
            .gives(&[R::Region("@region", 8), R::Toward("@near", 8), R::Gain(E::Income, 5), R::Gain(E::Administration, -4)]).lean(4),
        focus("wa_own", WOR, "Our Own Notes", "stack", 110, "The country keeps its currency and its central bank. Neighbours had hoped for more.").all(&["foreign_service"]).not(&["wa_money"])
            .gives(&[R::Gain(E::Prestige, 4), R::Gain(E::Administration, 4), R::World(-2)]),
        focus("wa_market", ECO, "The Road Between the Markets", "storefront", 140, "Traders cross to {near_name} without paying at ten barriers. Policemen lose their fees.").any(&["wa_money", "wa_own"])
            .gives(&[R::Gain(E::Income, 8), R::Toward("@near", 5), R::Group(G::Security, -5)]).lean(8),
        focus("wa_force", ARM, "The Regional Brigade", "shield", 140, "A battalion stands ready for crises in the region.").all(&["wa_market"])
            .gives(&[R::Region("@region", 6), R::Gain(E::Prestige, 4), R::Gain(E::Cash, -18), R::Letter("wa_call", 400)]).lean(4),
        mission("wa_quiet", WOR, "A Calm Border", "peace", "{near_name} trusts this government, and the country is at peace.").all(&["wa_market"])
            .needs(&[C::Friend("@near", 40), C::Peace]).within(2500).gives(&[R::Gain(E::Income, 6), R::Gain(E::Prestige, 4)]),
        focus("wa_posts", ARM, "Posts Along the Border", "binoculars", 110, "Trust did not grow. Patrols now watch the crossings to {near_name}.").lost(&["wa_quiet"])
            .gives(&[R::Gain(E::Readiness, 8), R::Group(G::Security, 5), R::Toward("@near", -6)]).lean(6),
    ], &[letter("wa_call", "A Neighbour Asks for the Brigade", "Fighting has broken out in a state of the region. Its government asks for soldiers within a week.", &[
        ("Send the battalion", &[R::Gain(E::Prestige, 6), R::Region("@region", 5), R::Gain(E::Cash, -20), R::Gain(E::Army, -3)]),
        ("Offer talks instead", &[R::World(2), R::Gain(E::Prestige, -2), R::Group(G::Security, -3)]),
    ])]),
    part("south_central_africa", "Central and Southern Africa", &[
        focus("sca_corridor", WOR, "Development Corridor", "path", 170, "Road, power line and customs posts are planned together with {near_name}.").all(&["foreign_service"])
            .gives(&[R::Site("haulage", P::Usual, 20), R::Toward("@near", 8), R::Region("@region", 4)]).lean(8),
        focus("sca_power", ECO, "Shared Power Lines", "lightning", 150, "Electricity is bought where it is cheapest. A failure abroad now darkens {capital} too.").all(&["sca_corridor"]).not(&["sca_dam"])
            .gives(&[R::Gain(E::EnergyCapacity, 9), R::Gain(E::Income, 4), R::Gain(E::Readiness, -4)]).lean(4),
        focus("sca_dam", ECO, "Our Own Power Station", "engine", 190, "Dearer, but nobody abroad holds the switch.").all(&["sca_corridor"]).not(&["sca_power"])
            .gives(&[R::Site("oil_power", P::Capital, 40), R::Gain(E::EnergyCapacity, 5), R::Gain(E::Prestige, 4)]),
        focus("sca_park", SOC, "Parks Across Borders", "tree", 130, "Wildlife crosses freely to {next_name}. Herders must keep their animals out.").all(&["foreign_service"])
            .gives(&[R::Gain(E::Income, 5), R::Toward("@next", 6), R::World(2), R::Group(G::Farmers, -6)]),
        focus("sca_refuge", SOC, "Camps Become Villages", "house", 140, "Refugees receive plots and papers. Not everybody next door is pleased.").any(&["sca_park", "social_contract"])
            .gives(&[R::World(5), R::Gain(E::FoodCapacity, 4), R::Unrest(5), R::Letter("sca_return", 700)]),
        mission("sca_peace", WOR, "The Region Trades", "handshake", "Reach three trade agreements and stay out of war.").all(&["sca_corridor"])
            .needs(&[C::TradePartners(3), C::Peace]).gives(&[R::Gain(E::Income, 9), R::Gain(E::InfluenceGain, 8)]),
    ], &[letter("sca_return", "The War Next Door Is Over", "Some of the refugees want to go home. Others have built houses and planted trees.", &[
        ("Pay for the journey", &[R::Gain(E::Cash, -15), R::Region("@region", 5), R::Unrest(-4)]),
        ("Offer them citizenship", &[R::World(4), R::Gain(E::Production, 1), R::Unrest(4)]),
    ])]),
    part("east_africa", "East Africa and the Horn", &[
        focus("ea_port", WOR, "A Port for the Region", "boat", 170, "Goods for several countries take one route. Whoever runs it earns, and everybody else watches.").all(&["foreign_service"])
            .gives(&[R::Site("haulage", P::Usual, 25), R::Region("@region", 5), R::Toward("@next", -3)]).lean(8),
        focus("ea_community", WOR, "A Community With {near_name}", "users_three", 160, "Common tariffs, common passports and one parliament for trade.").all(&["ea_port"]).not(&["ea_alone"])
            .gives(&[R::Toward("@near", 12), R::Law(S::OpenTrade), R::Gain(E::Income, 7), R::Group(G::Business, -4)]).lean(6),
        focus("ea_alone", WOR, "Many Partners, No Community", "globe", 120, "Agreements are made one by one, and none of them binds for long.").all(&["ea_port"]).not(&["ea_community"])
            .gives(&[R::World(3), R::Gain(E::EnvoyEffect, 6), R::Gain(E::Prestige, 2)]),
        focus("ea_herders", SOC, "Wells for the Herders", "drop", 130, "Deep wells in {poorest} keep herds alive in dry years. Farmers lose fields along the tracks.").all(&["harvest_guarantee"])
            .gives(&[R::Gain(E::FoodCapacity, 7), R::Unrest(-4), R::Gain(E::Cash, -12), R::Group(G::Farmers, -3)]).lean(8),
        focus("ea_coast", ARM, "Watch on the Trade Routes", "binoculars", 140, "Convoys, coast and border roads are guarded against smugglers and gunmen.").any(&["ea_community", "ea_alone"])
            .gives(&[R::Gain(E::Readiness, 6), R::World(3), R::Gain(E::Cash, -15), R::Letter("ea_ransom", 500)]),
        mission("ea_rain", SOC, "Ready for the Next Drought", "grains", "Trade with three partners and keep unrest below thirty-five.").all(&["ea_herders"])
            .needs(&[C::TradePartners(3), C::UnrestBelow(35)]).gives(&[R::Gain(E::PublicMood, 1), R::Legitimacy(5)]),
    ], &[letter("ea_ransom", "A Cargo Held for Ransom", "Armed men hold a shipment and its crew. They ask for money, and the owners ask for soldiers.", &[
        ("Pay quietly", &[R::Gain(E::Cash, -15), R::Gain(E::Prestige, -3), R::Group(G::Business, 5)]),
        ("Send the guards", &[R::Gain(E::Prestige, 5), R::Gain(E::Readiness, -5), R::Unrest(3)]),
    ])]),
    part("north_africa", "North Africa", &[
        focus("na_visas", WOR, "Visas for Factories", "suitcase", 140, "European states give work visas and investment. In return, boats are stopped before they sail.").all(&["foreign_service"]).not(&["na_south"])
            .gives(&[R::Region("europe", 7), R::Gain(E::Income, 8), R::Group(G::Civic, -6)]).lean(6),
        focus("na_south", WOR, "The Road South", "compass", 150, "Trade and universities look across the desert. Europe hears less from {capital}.").all(&["foreign_service"]).not(&["na_visas"])
            .gives(&[R::Region("africa", 8), R::Gain(E::Prestige, 5), R::World(-2)]).lean(2),
        focus("na_aquifer", SOC, "Water From Under the Desert", "drop", 170, "Pumps bring old water to {capital} and the fields. It does not refill.").all(&["harvest_guarantee"])
            .gives(&[R::Gain(E::FoodCapacity, 9), R::Group(G::Farmers, 5), R::Gain(E::Cash, -25)]).lean(8),
        focus("na_graduates", SOC, "Posts for Graduates", "graduation", 130, "Every year thousands leave university without work. The state hires a part of them.").any(&["na_visas", "na_south"])
            .gives(&[R::Unrest(-8), R::Group(G::Professionals, 6), R::Gain(E::Income, -6), R::Gain(E::Administration, -2), R::Letter("na_square", 900)]).lean(8),
        focus("na_border", WOR, "The Closed Border", "door_open", 150, "Talks with {next_name} about crossings, water and old grievances.").all(&["na_aquifer"])
            .gives(&[R::Toward("@next", 12), R::Gain(E::Income, 4), R::Group(G::Security, -6)]),
        mission("na_union", WOR, "A Region That Meets Again", "users_three", "{next_name} no longer counts as an opponent, and four trade agreements hold.").all(&["na_border"])
            .needs(&[C::Friend("@next", 10), C::TradePartners(4)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 5)]),
    ], &[letter("na_square", "Graduates Before the Ministry", "The posts are filled, and a new class has finished. They sit down in front of the ministry in {capital}.", &[
        ("Hire once more", &[R::Gain(E::Cash, -20), R::Unrest(-5), R::Gain(E::Administration, -2)]),
        ("Credit for own firms", &[R::Gain(E::Income, 4), R::Gain(E::Cash, -10), R::Unrest(4)]),
    ])]),
    part("middle_east", "Middle East", &[
        focus("me_host", WOR, "Neutral Ground", "dove", 140, "{capital} offers rooms, guards and silence to people who may not be seen together.").all(&["foreign_service"]).not(&["me_bases"])
            .gives(&[R::World(4), R::Gain(E::Prestige, 6), R::Gain(E::Readiness, -5)]).lean(4),
        focus("me_bases", WOR, "Foreign Bases", "airplane", 120, "A great power keeps aircraft and stores here. Clerics and students protest.").all(&["foreign_service"]).not(&["me_host"])
            .gives(&[R::Gain(E::Procurement, 8), R::Gain(E::Readiness, 8), R::Gain(E::Cash, 20), R::Group(G::Faith, -7), R::Unrest(3)]).lean(2),
        focus("me_water", SOC, "Fresh Water From the Sea", "drop", 170, "Desalination and pipelines supply {capital}. They burn a great deal of fuel.").all(&["social_contract"])
            .gives(&[R::Gain(E::PublicMood, 2), R::Gain(E::FoodCapacity, 5), R::Gain(E::EnergyCapacity, -4), R::Gain(E::Cash, -20)]).lean(8),
        focus("me_faithful", SOC, "Ministry of Pilgrims", "book", 110, "The state trains preachers, pays them and reads their sermons.").all(&["social_contract"])
            .gives(&[R::Loyalty(6), R::Unrest(-4), R::Group(G::Faith, -5), R::Group(G::Civic, -3)]),
        focus("me_channel", WOR, "News for a Whole Region", "television", 150, "A news channel from {capital} says what others leave out. Ambassadors are called in.").any(&["me_host", "me_bases"])
            .gives(&[R::Gain(E::InfluenceGain, 15), R::Region("@region", 5), R::Toward("@next", -8), R::Letter("me_minister", 400)]),
        mission("me_calm", WOR, "A Summer Without Crisis", "peace", "World tension is below sixty-five, the country is at peace, and the people approve: forty-five of a hundred.").any(&["me_host", "me_bases"])
            .needs(&[C::TensionBelow(65), C::Peace, C::Approval(45)]).within(1800).gives(&[R::Gain(E::Income, 8), R::Gain(E::Prestige, 4)]),
    ], &[letter("me_minister", "{next_name} Protests Against a Broadcast", "A report has angered the government next door. It asks for an apology and for the journalist.", &[
        ("Apologise", &[R::Toward("@next", 12), R::Gain(E::Prestige, -2), R::Group(G::Civic, -5)]),
        ("Stand by the report", &[R::Toward("@next", -10), R::Gain(E::Prestige, 4), R::Group(G::Civic, 5)]),
    ])]),
    part("steppe", "Caucasus and Central Asia", &[
        focus("cc_north", WOR, "The Northern Market", "train", 130, "Railways, pipelines and workers keep running to Russia. So do its conditions.").all(&["foreign_service"]).not(&["cc_routes"])
            .gives(&[R::Toward("RUS", 12), R::Gain(E::Income, 8), R::Gain(E::Prestige, -3)]).lean(4),
        focus("cc_routes", WOR, "Every Other Direction", "compass", 170, "New roads and pipes go around the old centre. Moscow notices.").all(&["foreign_service"]).not(&["cc_north"])
            .gives(&[R::Toward("CHN", 6), R::Region("europe", 5), R::Site("haulage", P::Usual, 25), R::Toward("RUS", -8)]).lean(4),
        focus("cc_water", SOC, "Who Opens the Sluices", "waves", 150, "Winter power upstream or summer water downstream: {near_name} signs a timetable.").all(&["harvest_guarantee"])
            .gives(&[R::Toward("@near", 9), R::Gain(E::FoodCapacity, 6), R::Gain(E::EnergyCapacity, -3)]).lean(6),
        focus("cc_border", ARM, "Mountain Border Guard", "mountains", 130, "Own posts replace foreign ones along the high passes.").any(&["cc_north", "cc_routes"])
            .gives(&[R::Gain(E::Readiness, 8), R::Gain(E::Army, 3), R::Gain(E::Cash, -18), R::Letter("cc_convoy", 500)]),
        focus("cc_script", SOC, "A New Schoolbook", "book", 120, "History and language are taught from {capital} outwards. Minorities ask where they are in it.").all(&["social_contract"])
            .gives(&[R::Legitimacy(6), R::Gain(E::Prestige, 3), R::Unrest(5)]),
        mission("cc_talks", WOR, "The Neighbour at the Table", "handshake", "Relations with {next_name} are no longer hostile.").all(&["cc_border"])
            .needs(&[C::Friend("@next", 0)]).gives(&[R::Gain(E::Income, 8), R::Gain(E::Tension, -2), R::Gain(E::Prestige, 5)]),
    ], &[letter("cc_convoy", "A Convoy in the Passes", "Guards have stopped lorries with drugs and weapons. The papers carry the stamp of a senior officer.", &[
        ("Put the officer on trial", &[R::Legitimacy(6), R::Loyalty(-6), R::Group(G::Security, -5)]),
        ("Retire them quietly", &[R::Loyalty(4), R::Legitimacy(-4), R::Gain(E::Income, 2)]),
    ])]),
    part("east_europe", "Eastern Europe and the Balkans", &[
        focus("ee_west", WOR, "Homework From Brussels", "scroll", 190, "Thousands of pages of law are changed. Farmers and small firms pay first.").all(&["foreign_service"]).not(&["ee_between"])
            .gives(&[R::Region("europe", 10), R::Gain(E::Administration, 6), R::Gain(E::Income, 6), R::Group(G::Farmers, -8)]).lean(8),
        focus("ee_between", WOR, "Between East and West", "arrows_left_right", 130, "The country trades with both sides and belongs to neither.").all(&["foreign_service"]).not(&["ee_west"])
            .gives(&[R::Toward("RUS", 8), R::Gain(E::EnvoyEffect, 6), R::Gain(E::Income, 14), R::World(-2)]).lean(2),
        focus("ee_corridor", ECO, "The Transit Motorway", "truck", 170, "Lorries cross from {near_name} without stopping. Villages along the road want a bypass.").any(&["ee_west", "ee_between"])
            .gives(&[R::Site("haulage", P::Usual, 30), R::Toward("@near", 5), R::Group(G::Civic, -4)]).lean(8),
        focus("ee_minority", SOC, "Schools in Two Languages", "users_three", 130, "Children learn in the language of their home. {near_name} approves, some voters do not.").all(&["social_contract"])
            .gives(&[R::Toward("@near", 8), R::Unrest(-5), R::Region("europe", 3), R::Gain(E::Approval, -4)]).lean(4),
        focus("ee_seasonal", SOC, "Those Who Left for Work", "envelope", 120, "Offices abroad help citizens with contracts. Whole villages follow.").any(&["ee_west", "ee_between"])
            .gives(&[R::Gain(E::Income, 8), R::Gain(E::Approval, 3), R::Group(G::Professionals, -7)]),
        mission("ee_anchor", WOR, "Firm Ground", "anchor", "Four trade agreements. {near_name} is a friend, or no single power sells more than half of the gas.").all(&["ee_corridor"])
            .needs(&[C::TradePartners(4), C::Any(&[C::Friend("@near", 35), C::ReliesBelow(Good::Gas, 50)])]).within(2500).gives(&[R::Gain(E::Income, 8), R::Gain(E::Prestige, 5)]),
        focus("ee_waiting", STA, "The Waiting Room", "hourglass", 110, "The doors stay half open. A smaller programme for own strength replaces the great promise.").lost(&["ee_anchor"])
            .gives(&[R::Gain(E::Administration, 4), R::Gain(E::Income, 5), R::Legitimacy(-3)]).lean(8),
    ], &[]),
    part("west_europe", "Western and Northern Europe", &[
        focus("we_deeper", WOR, "More Decided Together", "users_three", 150, "Asylum, taxes and police are discussed in common councils. Parliament at home has less to say.").all(&["foreign_service"]).not(&["we_distance"])
            .gives(&[R::Region("europe", 8), R::Gain(E::InfluenceGain, 12), R::Legitimacy(-4)]).lean(4),
        focus("we_distance", WOR, "Good Neighbours, Own Rules", "house", 120, "The country picks the agreements that suit it. Partners call it shopping.").all(&["foreign_service"]).not(&["we_deeper"])
            .gives(&[R::Legitimacy(5), R::Gain(E::Income, 5), R::World(-2)]).lean(2),
        focus("we_rail", ECO, "Night Trains and Goods Trains", "train", 170, "Freight from {near_name} moves to rail. Hauliers block the motorway for a day.").any(&["we_deeper", "we_distance"])
            .gives(&[R::Site("haulage", P::Usual, 20), R::Toward("@near", 4), R::Group(G::Business, -5)]).lean(6),
        focus("we_grid", ECO, "Wind for the Neighbours", "wind", 180, "Wind parks and cables sell power abroad on stormy days.").all(&["energy_security"])
            .gives(&[R::Site("wind_power", P::Usual, 30), R::Toward("@near", 3), R::Group(G::Farmers, -4)]).lean(6),
        focus("we_soldiers", ARM, "Soldiers for Peace", "globe", 140, "Units train for missions abroad with those of {near_name}. Heavy arms at home are sold.").all(&["force_review"])
            .gives(&[R::Gain(E::Combat, 6), R::Gain(E::Prestige, 5), R::Gain(E::Army, -5), R::Letter("we_mission", 500)]).lean(4),
        mission("we_seat", WOR, "Small Country, Loud Voice", "megaphone", "Prestige of thirty-five and six trade agreements.").any(&["we_deeper", "we_distance"])
            .needs(&[C::Prestige(35), C::TradePartners(6)]).gives(&[R::Gain(E::InfluenceGain, 15), R::Gain(E::Income, 5)]),
    ], &[letter("we_mission", "The First Mission", "The unit is asked for in a country few voters can find on a map. Parliament wants to know why.", &[
        ("Go", &[R::Gain(E::Prestige, 7), R::World(3), R::Gain(E::Approval, -4), R::Gain(E::Cash, -12)]),
        ("Send doctors", &[R::World(3), R::Gain(E::Approval, 2), R::Group(G::Security, -5)]),
    ])]),
    part("monsoon", "South and South-East Asia", &[
        focus("sa_floods", SOC, "Dikes Before the Rains", "waves", 160, "Dikes, shelters and sirens protect {capital} and the lowlands. Fields are lost to them.").all(&["social_contract"])
            .gives(&[R::Gain(E::PublicMood, 2), R::Gain(E::Administration, 3), R::Gain(E::Cash, -20), R::Group(G::Farmers, -3)]).lean(8),
        focus("sa_giants", WOR, "A Port for a Giant", "anchor", 130, "China builds and lends. India asks what the port is for.").all(&["foreign_service"]).not(&["sa_club"])
            .gives(&[R::Toward("CHN", 12), R::Gain(E::Cash, 30), R::Toward("IND", -8), R::Gain(E::Prestige, -2)]).lean(2),
        focus("sa_club", WOR, "Strength in Company", "users_three", 150, "The neighbourhood speaks to large powers with one voice, once it agrees.").all(&["foreign_service"]).not(&["sa_giants"])
            .gives(&[R::Region("@region", 9), R::Gain(E::EnvoyEffect, 6), R::Gain(E::InfluenceGain, -4)]).lean(6),
        focus("sa_haze", WOR, "The Smoke of the Forests", "fire", 120, "Fires to clear land are banned. {near_name} breathes easier, planters pay fines.").any(&["sa_giants", "sa_club"])
            .gives(&[R::Toward("@near", 8), R::World(3), R::Group(G::Business, -6)]),
        focus("sa_loans", SOC, "Small Loans for Women", "hand_coins", 130, "Groups of five women vouch for each other. Moneylenders and some husbands complain.").all(&["sa_floods"])
            .gives(&[R::Gain(E::Income, 7), R::Gain(E::PublicMood, 1), R::Group(G::Faith, -6)]).lean(8),
        mission("sa_boom", ECO, "The Next Workshop", "chart_line_up", "Five trade agreements and approval of fifty.").any(&["sa_giants", "sa_club"])
            .needs(&[C::TradePartners(5), C::Approval(50)]).within(2500).gives(&[R::Gain(E::Income, 11), R::Gain(E::Prestige, 4)]),
        focus("sa_home", ECO, "Growth From Within", "storefront", 140, "Foreign orders went elsewhere. Credit goes to shops and workshops in {second}.").lost(&["sa_boom"])
            .gives(&[R::Gain(E::Income, 6), R::Gain(E::PublicMood, 1), R::Group(G::Business, -4)]).lean(8),
    ], &[]),
    part("pacific", "Pacific", &[
        focus("pc_ocean", ARM, "Guarding a Huge Sea", "binoculars", 150, "Aircraft and patrol boats watch waters many times larger than the land.").all(&["force_review"])
            .gives(&[R::Gain(E::Navy, 5), R::Gain(E::Income, 5), R::Gain(E::Cash, -20)]).lean(8),
        focus("pc_licences", ECO, "Fishing Days for Sale", "boat", 120, "Foreign fleets buy fishing days by auction. Local boats find fewer fish.").all(&["pc_ocean"]).not(&["pc_reserve"])
            .gives(&[R::Gain(E::Income, 11), R::Gain(E::FoodCapacity, -4), R::Region("@region", 3)]).lean(6),
        focus("pc_reserve", ECO, "A Sea Without Nets", "leaf", 130, "A part of the ocean is closed to everybody. Divers come instead of trawlers.").all(&["pc_ocean"]).not(&["pc_licences"])
            .gives(&[R::World(6), R::Gain(E::Prestige, 5), R::Gain(E::FoodCapacity, 4), R::Gain(E::Income, -3)]).lean(4),
        focus("pc_forum", WOR, "A Forum of the Pacific", "globe", 140, "{near_name} and the others meet every year, and the large powers sit in the second row.").all(&["foreign_service"])
            .gives(&[R::Region("@region", 9), R::Toward("@near", 6), R::Gain(E::Cash, -12), R::Letter("pc_embassies", 500)]).lean(6),
        focus("pc_cable", ECO, "A Cable Under the Ocean", "wifi_high", 180, "One cable replaces satellite dishes. Until it is paid off, calls stay dear.").any(&["pc_licences", "pc_reserve"])
            .gives(&[R::Site("telecom_net", P::Capital, 25), R::Gain(E::Research, 4), R::Gain(E::Approval, -3)]).lean(4),
        mission("pc_heard", WOR, "The Ocean Speaks", "megaphone", "Prestige of twenty and {near_name} as a friend.").all(&["pc_forum"])
            .needs(&[C::Prestige(20), C::Friend("@near", 35)]).gives(&[R::Gain(E::InfluenceGain, 12), R::Gain(E::Income, 6)]),
    ], &[letter("pc_embassies", "Two Capitals, One Recognition", "Beijing and Taipei both offer a new hospital. Each asks not to be mentioned together with the other.", &[
        ("Take the larger offer", &[R::Gain(E::Cash, 30), R::Gain(E::Prestige, -4), R::Legitimacy(-3)]),
        ("Accept neither", &[R::Gain(E::Prestige, 4), R::Legitimacy(3), R::Gain(E::Approval, -4)]),
    ])]),
    part("caribbean", "Central America and the Caribbean", &[
        focus("cb_storm", SOC, "Houses That Stand", "house", 160, "Building rules, shelters and a warning centre in {capital} before the next hurricane.").all(&["social_contract"])
            .gives(&[R::Gain(E::PublicMood, 1), R::Gain(E::Administration, 4), R::Gain(E::Cash, -18), R::Letter("cb_hurricane", 700)]).lean(8),
        focus("cb_north", WOR, "Free Trade With the North", "handshake", 150, "Sewing and fruit enter the United States without duty. Its maize comes the other way.").all(&["foreign_service"]).not(&["cb_union"])
            .gives(&[R::Toward("USA", 10), R::Law(S::OpenTrade), R::Gain(E::Income, 9), R::Group(G::Farmers, -8)]).lean(6),
        focus("cb_union", WOR, "One Market of Small States", "users_three", 160, "Common tariffs and a common court with {near_name}. It takes years to agree on rice.").all(&["foreign_service"]).not(&["cb_north"])
            .gives(&[R::Region("@region", 9), R::Toward("@near", 8), R::Gain(E::Administration, 3), R::Gain(E::Income, -2)]).lean(4),
        focus("cb_drugs", ARM, "Fast Boats, Faster Boats", "siren", 140, "The coastguard hunts smugglers with radar from abroad. Gangs answer in {capital}.").any(&["cb_north", "cb_union"])
            .gives(&[R::Gain(E::Readiness, 6), R::Toward("USA", 6), R::Unrest(5)]).lean(4),
        focus("cb_youth", SOC, "Football Instead of Gangs", "heart", 120, "Clubs, training and first jobs for young people in the worst quarters.").all(&["cb_drugs"])
            .gives(&[R::Unrest(-9), R::Group(G::Civic, 5), R::Gain(E::Cash, -15)]).lean(10),
        mission("cb_open", ECO, "Open All Year", "star", "Three trade agreements and unrest below thirty.").any(&["cb_north", "cb_union"])
            .needs(&[C::TradePartners(3), C::UnrestBelow(30)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 4)]),
    ], &[letter("cb_hurricane", "A Hurricane Turns This Way", "It will reach the coast in two days. The warning centre asks whether to empty the towns near {coast}.", &[
        ("Evacuate everybody", &[R::Gain(E::Cash, -20), R::Gain(E::Approval, 5), R::Group(G::Business, -4)]),
        ("Warn and wait", &[R::Gain(E::Approval, -4), R::Gain(E::Income, 2), R::Group(G::Business, 4)]),
    ])]),
    part("south_america", "South America", &[
        focus("sm_market", WOR, "The Common Market of the South", "globe", 160, "Tariffs follow a common list with {near_name}. Factories in {second} meet larger rivals.").all(&["foreign_service"]).not(&["sm_pacific"])
            .gives(&[R::Region("@region", 9), R::Toward("BRA", 6), R::Gain(E::Income, 6), R::Group(G::Labour, -5)]).lean(4),
        focus("sm_pacific", WOR, "Ships Across the Ocean", "boat", 150, "Agreements with Asia and the north come first. The neighbours feel passed over.").all(&["foreign_service"]).not(&["sm_market"])
            .gives(&[R::World(3), R::Gain(E::Income, 13), R::Group(G::Labour, -8)]).lean(4),
        focus("sm_road", ECO, "The Road Across the Continent", "path", 180, "A paved road through {poorest} to {near_name}. Loggers arrive before the bus does.").any(&["sm_market", "sm_pacific"])
            .gives(&[R::Site("haulage", P::Poorest, 30), R::Toward("@near", 6), R::Gain(E::Prestige, -2)]).lean(6),
        focus("sm_first", SOC, "Titles for the First Peoples", "tree", 140, "Communities receive title to the land they live on. Mines and ranches must ask them first.").all(&["social_contract"])
            .gives(&[R::Law(S::LandReform), R::Unrest(-7), R::Legitimacy(5), R::Group(G::Business, -7)]).lean(4),
        focus("sm_schools", SOC, "Money for School Attendance", "student", 130, "Mothers receive a payment as long as the children go to class.").all(&["sm_first"])
            .gives(&[R::Gain(E::PublicMood, 2), R::Gain(E::Research, 2), R::Gain(E::Income, -9)]).lean(8),
        mission("sm_quarrel", WOR, "An Old Border Quarrel Ends", "peace", "Relations with {next_name} reach thirty.").all(&["sm_road"])
            .needs(&[C::Friend("@next", 30)]).within(2500).gives(&[R::Gain(E::Income, 6), R::Gain(E::Prestige, 6)]),
        focus("sm_garrison", ARM, "Garrison at the Border", "shield", 120, "The quarrel stays. Barracks and a landing strip rise across from {next_name}.").lost(&["sm_quarrel"])
            .gives(&[R::Gain(E::Army, 5), R::Gain(E::Readiness, 6), R::Toward("@next", -8), R::Gain(E::Cash, -15)]).lean(4),
    ], &[]),
];
