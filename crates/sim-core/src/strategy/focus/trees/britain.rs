//! United Kingdom. Background: a large finance and services economy, old industrial towns
//! in decline, new devolved assemblies, North Sea output near its peak, and an old habit
//! of standing between Europe and America.
use super::super::{FocusArc, FocusLarge};
use super::frames::at;
use super::short::*;

#[rustfmt::skip]
const CITY_AND_FINANCE: &[NationalFocus] = &[
    focus("gbr_1", ECO, "Third Way", "scales", 100, "Pair market-driven growth with targeted public investment in schools, health, and infrastructure.").all(&["growth_compact"]).open(&[C::Elected])
        .gives(&[R::Spirit("gbr_third_way"), R::Wing(Wing::Centre, 6), R::Gain(E::Cash, -20)]).lean(12),
    focus("gbr_light_touch", ECO, "Light-Touch Regulation", "trend_up", 130, "Streamline financial oversight to attract global banking capital, accepting greater systemic risk.").not(&["gbr_watchman"])
        .gives(&[R::Law(S::FreeMarket), R::Spirit("gbr_big_bang"), R::Group(G::Business, 8), R::Letter("gbr_bank", 1100), R::Group(G::Civic, -5)]).lean(8),
    focus("gbr_watchman", ECO, "A Watchman for the Square Mile", "gavel", 130, "One office reads every balance sheet and answers no lunch invitations. Two banks look at flats in Zurich.").not(&["gbr_light_touch"])
        .gives(&[R::Spirit("gbr_dull_bank"), R::Legitimacy(4), R::Group(G::Business, -7)]),
    // Let it run.
    focus("gbr_docklands", ECO, "A Third Tower at the Docks", "buildings", 130, "Cranes stand where dockers once waited for work. The cleaners arrive on the first bus and leave before the traders.").all(&["gbr_light_touch"])
        .gives(&[R::Site("offices", P::Capital, 45), R::Gain(E::Income, 7), R::Group(G::Labour, -6)]),
    focus("gbr_non_dom", ECO, "Guests Who Pay No Tax", "crown_simple", 120, "They live in Belgravia and are at home elsewhere, on paper. Football clubs are very pleased with them.").all(&["gbr_light_touch"])
        .gives(&[R::Gain(E::Income, 9), R::Toward("SAU", 5), R::Toward("RUS", 5), R::Gain(E::PublicMood, -1)]),
    focus("gbr_private_pipes", ECO, "A Fund Owns the Waterworks", "drop", 130, "The water company belongs to teachers in Ontario. The river belongs to nobody, and smells like it.").all(&["gbr_docklands"])
        .gives(&[R::Investors("offices", 12), R::Gain(E::Cash, 60), R::Gain(E::Income, 4), R::Group(G::Civic, -8)]),
    focus("gbr_euro_dollar", ECO, "More Dollars than New York", "coins", 160, "A third of the world's money changes hands between two Tube stations. Most of it only stops for a second.").any(&["gbr_non_dom", "gbr_private_pipes"]).all(&["gbr_light_touch"]).needs(&[C::Finished(8)])
        .gives(&[R::Gain(E::InfluenceGain, 4), R::Gain(E::Income, 9), R::Skill(Good::Machinery, -3), R::United(-5)]),
    focus("gbr_casino", ECO, "The World's Counter", "chart_line_up", 210, "Everything can be bought here, and by anybody. What is made elsewhere in the country fits on one page.").all(&["gbr_euro_dollar", "gbr_docklands"]).needs(&[C::Finished(16)])
        .gives(&[R::Gain(E::Income, 20), R::Gain(E::Production, -3), R::United(-10), R::Group(G::Labour, -7)]),
    // Keep it dull.
    focus("gbr_building_society", ECO, "The Mutual Comes Back", "house", 130, "The savings of Halifax are lent in Halifax. The manager has a bicycle and knows who drinks.").all(&["gbr_watchman"])
        .gives(&[R::Site("housing_estate", P::Poorest, 30), R::Gain(E::PublicMood, 1), R::Gain(E::Income, -5)]),
    focus("gbr_islands_tax", ECO, "A Letter to the Small Islands", "envelope", 130, "Jersey, Guernsey and the Caymans are asked for a list of names. The lists arrive with a great many trusts.").all(&["gbr_watchman"])
        .gives(&[R::Law(S::OpenRecords), R::Gain(E::Income, 8), R::World(3), R::Group(G::Business, -7)]),
    focus("gbr_patient_money", ECO, "Patient Money", "hourglass", 160, "A public bank lends to makers of pumps for fifteen years. In the City nobody can remember so long a time.").any(&["gbr_building_society", "gbr_islands_tax"]).all(&["gbr_watchman"]).needs(&[C::Finished(8)])
        .gives(&[R::Site("machine_works", P::Poorest, 40), R::Gain(E::Production, 2), R::Gain(E::Cash, -55)]),
    focus("gbr_boring", ECO, "Boring since This Year", "check", 210, "The banks are open from nine to five and make a modest profit. Foreign papers call it a model and send nobody.").all(&["gbr_patient_money", "gbr_building_society"]).needs(&[C::Finished(16)])
        .gives(&[R::Legitimacy(8), R::Gain(E::PublicMood, 1), R::United(8), R::Gain(E::Income, -9)]),
    // Whoever lends.
    focus("gbr_after_crash", ECO, "Ring-Fence the Banks", "bank", 180, "Separate retail banking from investment risk, raise capital reserves, and curb speculative bonuses.").any(&["gbr_light_touch", "gbr_watchman"]).needs(&[C::PriceCrash])
        .gives(&[R::EndSpirit("gbr_big_bang"), R::Gain(E::Income, 8), R::Group(G::Business, -6), R::Gain(E::Approval, 4)]),
    focus("gbr_science", ECO, "Science Corridors", "atom", 140, "Link research universities, biotech clusters, and venture capital into dedicated innovation zones.").all(&["export_offensive"])
        .gives(&[R::Gain(E::Research, 4), R::Project("science_city"), R::Gain(E::Cash, -35)]),
    mission("gbr_drugs", ECO, "Pharmaceutical Export Hub", "pill", "Achieve a net export surplus in pharmaceuticals.").all(&["gbr_science"]) .needs(&[C::Exports(Good::Pharma), C::Industry(Good::Pharma, 8)])
        .gives(&[R::Gain(E::Income, 6), R::Tech("targeted_therapies"), R::Gain(E::Prestige, 3)]),
    mission("gbr_m_code", ECO, "From the Lab to the Market", "dna", "The country masters genome mapping and targeted therapies.").all(&["gbr_drugs"])
        .needs(&[C::Tech("genome_mapping"), C::Tech("targeted_therapies")]).within(4000).gives(&[R::Gain(E::Research, 2), R::Gain(E::Income, 6)]),
    mission("gbr_m_minds", ECO, "A Machine That Plays Go", "brain", "The country masters machines that learn.").all(&["gbr_m_code"])
        .needs(&[C::Tech("machine_learning")]).gives(&[R::Gain(E::Prestige, 6), R::Gain(E::Production, 2)]),
    focus("gbr_sold_to_california", ECO, "Sold to California", "airplane", 110, "The best laboratory has a new owner and the same kettle. The founders thank the country that taught them.").lost(&["gbr_m_code"])
        .gives(&[R::Gain(E::Cash, 70), R::Toward("USA", 5), R::Gain(E::Research, -2)]),
];

#[rustfmt::skip]
const WORKSHOPS_AND_REGIONS: &[NationalFocus] = &[
    focus("gbr_works", ECO, "Industrial Renewal", "wrench", 150, "Channel capital and industrial policy into revitalising Britain's regional manufacturing base.").not(&["gbr_enterprise"])
        .gives(&[R::Law(S::SocialMarket), R::Factory(Good::Machinery), R::Factory(Good::Vehicles), R::EndSpirit("gbr_towns"), R::Group(G::Labour, 8), R::Group(G::Business, -4), R::Gain(E::Cash, -25)]),
    focus("gbr_enterprise", ECO, "Ten Years without Forms", "storefront", 130, "In the old coalfields a new firm pays no rates and asks no planners. The first to come is a warehouse.").not(&["gbr_works"])
        .gives(&[R::Spirit("gbr_sheds"), R::Group(G::Business, 6), R::Group(G::Labour, -6)]),
    // Make things.
    focus("gbr_rolls", ECO, "A Blade from Derby", "airplane", 140, "One blade is grown from a single crystal and costs as much as a car. A woman from Derby listens to it with a small hammer.").all(&["gbr_works"])
        .gives(&[R::Site("aircraft_works", P::Usual, 35), R::Skill(Good::Machinery, 4), R::Gain(E::Cash, -30)]),
    focus("gbr_red_mill", ECO, "The Furnace at Port Talbot", "fire", 140, "The furnace has burned since before the mayor was born. It loses a million a day, and the town has one of it.").all(&["gbr_works"])
        .gives(&[R::Method("steelworks", "Electric arc furnaces"), R::Group(G::Labour, 7), R::United(4), R::Gain(E::Income, -7), R::Gain(E::Cash, -25)]),
    focus("gbr_technical", ECO, "A Certificate as Good as a Degree", "wrench", 130, "The plumber earns more than the lecturer. Now her certificate has a seal as well.").all(&["gbr_rolls"])
        .gives(&[R::Site("school", P::Poorest, 30), R::Gain(E::Production, 2), R::Group(G::Professionals, -5)]),
    focus("gbr_mayors", ECO, "A Mayor for Manchester", "user", 150, "The city gets its own buses, its own hospital and somebody to blame. The ministry keeps the word 'guidance'.").any(&["gbr_red_mill", "gbr_technical"]).all(&["gbr_works"]).needs(&[C::Finished(9)])
        .gives(&[R::United(7), R::Gain(E::Administration, 3), R::Group(G::CivilService, -7)]),
    focus("gbr_workshop_again", ECO, "A Workshop Again", "factory", 210, "Somebody in the pub says 'we make that', and it is true. In London a minister is photographed in a helmet.").all(&["gbr_mayors", "gbr_rolls"]).needs(&[C::Finished(17)])
        .gives(&[R::Gain(E::Production, 5), R::United(10), R::Gain(E::Income, -6), R::Group(G::Business, -6)]),
    // Let it move.
    focus("gbr_car_guest", ECO, "Sunderland Speaks Japanese", "car", 130, "The plant belongs to Yokohama and is the best in Europe. It has asked in writing about the customs union.").all(&["gbr_enterprise"])
        .gives(&[R::Investors("car_works", 25), R::Toward("JPN", 8), R::Method("car_works", "Robots"), R::Group(G::Labour, -4)]),
    focus("gbr_call_centre", ECO, "How May I Help You", "broadcast", 120, "The pit had nine hundred men and the call centre has nine hundred women. The coffee machine is better.").all(&["gbr_enterprise"])
        .gives(&[R::Site("telecom_net", P::Poorest, 35), R::Gain(E::Income, 6), R::Gain(E::PublicMood, -1)]),
    focus("gbr_move_south", ECO, "The Train to London, One Way", "train", 150, "Whoever wants to rise gets on. The towns they leave keep the grandparents and the football club.").any(&["gbr_car_guest", "gbr_call_centre"]).all(&["gbr_enterprise", "gbr_light_touch"]).needs(&[C::Finished(9)])
        .gives(&[R::Gain(E::Income, 11), R::Gain(E::Production, 2), R::United(-8), R::Group(G::Farmers, -4)]),
    focus("gbr_warehouse_isle", ECO, "An Island of Parcels", "package", 210, "Nothing is made here any more, and it arrives tomorrow. A scanner tells each worker how slow they are.").all(&["gbr_move_south", "gbr_call_centre"]).needs(&[C::Finished(17)])
        .gives(&[R::Site("haulage", P::Usual, 45), R::Gain(E::Income, 14), R::Group(G::Labour, -9), R::Gain(E::PublicMood, -1)]),
    // Whoever keeps the lights on.
    focus("gbr_offshore_wind", ECO, "North Sea Wind", "wind", 160, "Develop utility-scale offshore wind arrays across the shallow banks of the North Sea.").all(&["energy_security"])
        .gives(&[R::Tech("wind_farms"), R::Gain(E::EnergyCapacity, 5), R::Law(S::CleanAir), R::Gain(E::Cash, -30)]),
    focus("gbr_last_drop", ECO, "The Last Drop of Brent", "drop", 130, "The platforms are old and the sea is not tired. Scotland reads the tax figures very attentively.").all(&["energy_security"])
        .gives(&[R::Method("oil_field", "Water and gas injection"), R::Gain(E::Income, 10), R::United(-6), R::Group(G::Civic, -5)]),
    focus("gbr_old_pit", ECO, "The Last Cage Comes Up", "hard_hat", 130, "Forty men walk out behind a brass band. The seam below them would have lasted three hundred years.").all(&["gbr_offshore_wind"])
        .gives(&[R::World(4), R::Group(G::Civic, 7), R::Group(G::Labour, -6), R::Gain(E::EnergyCapacity, -2)]),
    focus("gbr_gas_week", ECO, "Gas for Nine Days", "gas_pump", 90, "The store under the sea was closed because it cost money. In the cold week it would have been cheap.").all(&["energy_security"]).needs(&[C::Any(&[C::Refused(Good::Gas), C::EnergyBelow(97), C::TensionAbove(55)])])
        .gives(&[R::Reserve("gas", 60), R::Gain(E::Readiness, 3), R::Gain(E::Income, -5), R::Gain(E::Cash, -20)]),
    focus("gbr_northern", ECO, "Northern Rail Corridor", "train", 200, "Build high-capacity rail links connecting northern industrial cities to London and major ports.").any(&["gbr_works", "gbr_enterprise"]).needs(&[C::Finished(13), C::DebtBelow(110)])
        .gives(&[R::Project("rail_network"), R::Gain(E::Production, 2), R::EndSpirit("gbr_towns"), R::Unrest(-4), R::Gain(E::Cash, -40)]), // Towns and services
    focus("gbr_battery", ECO, "Battery Manufacturing", "engine", 200, "Build a large battery and vehicle plant in a former coalfield.").all(&["gbr_offshore_wind", "gbr_patient_money"]).needs(&[C::Finished(20)])
        .gives(&[R::Tech("grid_batteries"), R::Factory(Good::Vehicles), R::Group(G::Labour, 5), R::Gain(E::Cash, -40)]),
    focus("gbr_high_street", ECO, "High Street Renewal", "storefront", 160, "Fund repairs, transport and small businesses in declining town centres.").all(&["gbr_building_society"]).any(&["gbr_red_mill", "gbr_call_centre"]).needs(&[C::Finished(19)])
        .gives(&[R::Gain(E::Approval, 5), R::Group(G::Business, 4), R::Unrest(-4), R::Gain(E::Cash, -20)]),
    focus("gbr_burning_cattle", ECO, "Smoke over Cumbria", "fire", 60, "Six million animals are burned because of a disease that does not harm people. The footpaths are shut and the hotels are empty.").all(&["harvest_guarantee"])
        .gives(&[R::Group(G::Farmers, 8), R::Gain(E::Readiness, 2), R::Gain(E::Cash, -45)]),
];

#[rustfmt::skip]
const PUBLIC_SERVICES: &[NationalFocus] = &[
    focus("gbr_public_hands", SOC, "Public Means Public", "users_three", 120, "Hospital, school and railway belong to those who use them. The Treasury asks who will pay for the paint.").not(&["gbr_contract_out"])
        .gives(&[R::Spirit("gbr_own_hands"), R::Group(G::Labour, 7), R::Group(G::Business, -6)]),
    focus("gbr_contract_out", SOC, "A Contract for Thirty Years", "signature", 120, "A firm builds the hospital and rents it to the patients for thirty years. Changing a light bulb costs as the contract says.").not(&["gbr_public_hands"])
        .gives(&[R::Spirit("gbr_rented_hospital"), R::Group(G::Business, 7), R::Group(G::Labour, -7)]),
    // In public hands.
    focus("gbr_hospitals", SOC, "NHS Modernisation", "first_aid", 160, "Expand hospital capacity, recruit medical staff, and cut waiting times across the health service.").all(&["gbr_public_hands"])
        .gives(&[R::Law(S::UniversalCare), R::Gain(E::PublicMood, 1), R::Group(G::Professionals, 6), R::Gain(E::Cash, -25)]),
    focus("gbr_rails_back", SOC, "The Railway Comes Home", "train", 140, "Twenty-five companies run one train. After a broken rail the state takes the track back, and then the blame.").all(&["gbr_public_hands"])
        .gives(&[R::Site("haulage", P::Usual, 35), R::Gain(E::Approval, 4), R::Gain(E::Income, -8)]),
    focus("gbr_sure_start", SOC, "A Room for the Under-Fives", "heart", 150, "There is a carpet, a nurse and hot tea. What it is good for will be known in twenty years.").any(&["gbr_hospitals", "gbr_rails_back"]).all(&["gbr_public_hands"]).needs(&[C::Finished(9)])
        .gives(&[R::Gain(E::PublicMood, 2), R::Time(12), R::Gain(E::Cash, -50)]),
    focus("gbr_cradle_grave", SOC, "From the Cradle to the Grave", "hand_heart", 210, "Nobody asks for a card, at no door. In the corridor somebody has waited four hours and defends it all the same.").all(&["gbr_sure_start", "gbr_hospitals"]).needs(&[C::Finished(17)])
        .gives(&[R::Gain(E::PublicMood, 2), R::United(9), R::Legitimacy(5), R::Gain(E::Income, -14)]),
    // By contract.
    focus("gbr_academies", SOC, "A School with a Sponsor", "graduation", 130, "A carpet dealer pays a tenth and chooses the head teacher. The uniform has his colours.").all(&["gbr_contract_out"])
        .gives(&[R::Law(S::FaithSchools), R::Site("school", P::Capital, 30), R::Group(G::Professionals, -6)]),
    focus("gbr_league_table", SOC, "A Table for Everything", "list", 120, "Hospitals, schools and police stations have stars like hotels. Patients with simple illnesses are very welcome.").all(&["gbr_contract_out"])
        .gives(&[R::Gain(E::Administration, 5), R::Gain(E::Approval, 2), R::Group(G::Professionals, -7)]),
    focus("gbr_fees", SOC, "Three Thousand a Year", "receipt", 140, "Students pay later, when they earn. They march now, as long as they have time.").any(&["gbr_academies", "gbr_league_table"]).all(&["gbr_contract_out"]).needs(&[C::Finished(9)])
        .gives(&[R::Gain(E::Income, 9), R::Gain(E::Research, 2), R::Group(G::Civic, -7), R::Street(12)]),
    focus("gbr_lean_state", SOC, "The State Writes Cheques", "file_text", 210, "It owns no building and employs few people, and it has eleven thousand contracts. One contractor goes bankrupt on a Monday.").all(&["gbr_fees", "gbr_league_table"]).needs(&[C::Finished(17)])
        .gives(&[R::Gain(E::Income, 15), R::Gain(E::Administration, -4), R::Group(G::Labour, -8), R::United(-6)]),
    // Whoever lives here.
    focus("gbr_2", SOC, "Creative Industries Plan", "music", 75, "Back British music, film, broadcasting, and design as flagship cultural exports.").all(&["social_contract"]) 
        .gives(&[R::World(3), R::Gain(E::Prestige, 3), R::Factory(Good::Services)]),
    focus("gbr_melting_pot", SOC, "Open Labour Market", "door_open", 110, "Open skilled and service labour migration to fill workforce shortages and drive urban growth.").all(&["gbr_2"]).not(&["gbr_borders"])
        .gives(&[R::Law(S::OpenDoor), R::Spirit("gbr_newcomers"), R::Group(G::Faith, -5), R::Closer(6), R::United(-4)]).lean(4),
    focus("gbr_borders", SOC, "Points-Based Immigration", "barricade", 110, "Introduce strict points-based entry controls prioritising high-skill visas and tighter border enforcement.").all(&["gbr_2"]).not(&["gbr_melting_pot"])
        .gives(&[R::Law(S::SkilledEntry), R::Group(G::Faith, 7), R::Group(G::Labour, 4), R::Group(G::Business, -4), R::Closer(-8)]),
    focus("gbr_long_lives", SOC, "Ageing Society Plan", "heart", 190, "Reform pensions, social care, and digital healthcare to meet the demands of an older population.").any(&["gbr_sure_start", "gbr_league_table"]).needs(&[C::Finished(18)])
        .gives(&[R::Tech("telemedicine"), R::Gain(E::PublicMood, 1), R::Gain(E::Income, 5), R::Gain(E::Cash, -35)]), // Westminster
    focus("gbr_build_homes", SOC, "National Housebuilding", "house", 200, "Build homes on public and rural land, despite local objections.").any(&["gbr_rails_back", "gbr_borders", "gbr_melting_pot"]).not(&["gbr_green_belt"]).needs(&[C::Finished(15)])
        .gives(&[R::Spirit("gbr_front_doors"), R::Group(G::Labour, 6), R::Group(G::Farmers, -5), R::Gain(E::Cash, -35)]),
    focus("gbr_green_belt", SOC, "Countryside Protection", "tree", 130, "Restrict building on green land, limiting the supply of new homes.").any(&["gbr_rails_back", "gbr_borders", "gbr_melting_pot"]).not(&["gbr_build_homes"]).needs(&[C::Finished(15)])
        .gives(&[R::Group(G::Farmers, 6), R::Party(8), R::Group(G::Professionals, -6), R::Group(G::Labour, -5), R::Law(S::CleanAir)]),
    mission("gbr_m_wait", SOC, "Nobody Waits for a Year", "clock", "Approval of fifty-five and unrest below twelve.").all(&["social_contract"])
        .needs(&[C::Approval(55), C::UnrestBelow(12), C::Finished(6)]).within(2800).gives(&[R::Gain(E::PublicMood, 1), R::United(5)]),
    focus("gbr_private_ward", SOC, "A Bed in Calais", "first_aid", 110, "Patients who have waited too long are sent across the Channel. They come back with a new hip and an opinion about soup.").lost(&["gbr_m_wait"])
        .gives(&[R::Gain(E::Approval, 4), R::Closer(5), R::Gain(E::Income, -6), R::Gain(E::Prestige, -3)]),
];

#[rustfmt::skip]
const FOUR_NATIONS: &[NationalFocus] = &[
    focus("gbr_devolution", STA, "Devolved Assemblies", "map", 120, "Transfer fiscal and legislative authority to Scotland, Wales, and regional institutions.").all(&["open_government"]).not(&["gbr_strong_centre"]).open(&[C::Elected])
        .gives(&[R::Legitimacy(6), R::Unrest(-4), R::Wing(Wing::Reform, 5), R::Letter("gbr_vote", 2200), R::United(6), R::Group(G::CivilService, -5)]).lean(10),
    focus("gbr_strong_centre", STA, "Parliamentary Supremacy", "gavel", 110, "Reassert Westminster's legislative authority over regional bodies to preserve uniform national policy.").all(&["open_government"]).not(&["gbr_devolution"])
        .gives(&[R::Gain(E::Administration, 5), R::Unrest(5), R::Wing(Wing::OldGuard, 6), R::United(-8)]),
    // Share it.
    focus("gbr_holyrood", STA, "A Parliament beside the Palace", "bank", 130, "It costs ten times what was said and has windows like thinking monks. The Scots complain about it as their own.").all(&["gbr_devolution"])
        .gives(&[R::Site("administration", P::Poorest, 30), R::United(7), R::Gain(E::Cash, -40)]),
    focus("gbr_welsh_signs", STA, "Araf Means Slow", "map_pin", 110, "Every road sign says it twice. English drivers say that they slow down to read.").all(&["gbr_devolution"])
        .gives(&[R::United(6), R::Gain(E::Prestige, 2), R::Gain(E::Administration, -2)]),
    focus("gbr_own_tax", STA, "A Tax of Their Own", "coins", 160, "Edinburgh sets a penny more or a penny less. So far it has chosen neither and debated both.").any(&["gbr_holyrood", "gbr_welsh_signs"]).all(&["gbr_devolution"]).needs(&[C::Any(&[C::Finished(10), C::UnrestAbove(25)])])
        .gives(&[R::Law(S::FederalStates), R::Legitimacy(5), R::Gain(E::Income, -7)]),
    // Hold it.
    focus("gbr_one_flag", STA, "One Flag at Every Town Hall", "flag_banner", 110, "It is raised at nine and lowered at dusk. In Glasgow somebody has hung a second one beside it.").all(&["gbr_strong_centre"])
        .gives(&[R::Party(9), R::Legitimacy(3), R::United(-4), R::Foothold("IRL", -6)]),
    focus("gbr_money_north", STA, "More per Head beyond the Border", "hand_coins", 130, "A formula from 1978 gives Scotland a fifth more for each person. Nobody in England is told, until a newspaper does.").all(&["gbr_strong_centre"])
        .gives(&[R::United(12), R::Gain(E::Income, -8), R::Group(G::Farmers, -4)]),
    focus("gbr_better_together", STA, "Better Together", "handshake", 160, "Three rival party leaders travel north on one train. On the platform they promise whatever is asked.").any(&["gbr_one_flag", "gbr_money_north"]).all(&["gbr_strong_centre"]).needs(&[C::Finished(10)])
        .gives(&[R::United(10), R::Gain(E::Influence, -25), R::Gain(E::Prestige, 3)]),
    // The house as a whole.
    focus("gbr_good_friday", SOC, "Power-Sharing Settlement", "peace", 120, "Consolidate peace in Northern Ireland through decommissioning, policing reform, and devolved governance.").all(&["civil_service"]).open(&[C::Elected])
        .gives(&[R::Gain(E::PublicMood, 1), R::Unrest(-6), R::Gain(E::Prestige, 4), R::Foothold("IRL", 12), R::Group(G::Security, -5), R::United(5)]).lean(10),
    focus("gbr_soft_border", STA, "A Border Made of a Change in Asphalt", "path", 130, "The watchtowers come down and only the speed limit changes. Smugglers look for other work.").all(&["gbr_good_friday"])
        .gives(&[R::Foothold("IRL", 10), R::Unrest(-4), R::Closer(4), R::Group(G::Security, -5)]),
    focus("gbr_fair_votes", STA, "Electoral Reform", "scales", 150, "Replace first-past-the-post with proportional representation to align seats with the national vote.").any(&["gbr_devolution", "gbr_money_north", "gbr_mayors"]).open(&[C::Elected])
        .gives(&[R::Law(S::ProportionalBallot), R::Legitimacy(6), R::Party(-10)]).lean(-12),
    focus("gbr_expenses", STA, "A Duck House on Expenses", "receipt", 90, "A newspaper prints what members claimed: a moat, a duck house, one bath plug. The plug annoys people most.").all(&["open_government"]).needs(&[C::Any(&[C::UnrestAbove(15), C::Finished(13)])])
        .gives(&[R::Law(S::WatchdogAgency), R::Legitimacy(7), R::Party(-10)]),
    focus("gbr_second_chamber", STA, "House of Lords Reform", "bank", 180, "Reduce the size of the upper house and make its membership more accountable.").any(&["gbr_own_tax", "gbr_better_together"]).open(&[C::Elected]).needs(&[C::Finished(14)])
        .gives(&[R::Legitimacy(7), R::Group(G::CivilService, -4), R::Wing(Wing::Reform, 6)]),
    focus("gbr_martial", STA, "Emergency Powers Act", "siren", 60, "Suspend normal parliamentary oversight and centralise security powers under executive decree.").open(&[C::Unelected])
        .gives(&[R::Law(S::NationalPolice), R::Unrest(-8), R::World(-4), R::Loyalty(8), R::United(-10)]),
    focus("gbr_council", STA, "Council of the Realm", "crown", 120, "Replace elected cabinet accountability with an appointed council of peers, commanders, and senior officials.").all(&["gbr_martial"]).open(&[C::Unelected]) 
        .gives(&[R::Spirit("gbr_realm"), R::Succession(15), R::Group(G::Civic, -8)]),
    focus("gbr_restoration", STA, "Restore Parliament", "door_open", 100, "Lift emergency rule, reconvene the House of Commons, and schedule free general elections.").all(&["gbr_martial"]).open(&[C::Unelected]).not(&["gbr_council"]) 
        .gives(&[R::Law(S::ParliamentaryRule), R::Gain(E::Approval, 6), R::World(4)]).lean(12), // Europe and the ocean
    mission("gbr_m_union", STA, "Four Nations, One Queue", "users_four", "Unity at home of seventy, and unrest below fifteen.").any(&["gbr_devolution", "gbr_strong_centre"])
        .needs(&[C::United(70), C::UnrestBelow(15), C::Finished(9)]).within(3600).gives(&[R::Legitimacy(6), R::Gain(E::InfluenceGain, 2)]),
    focus("gbr_indy_vote", STA, "Yes or No, in Pencil", "question", 120, "Scotland votes on whether to stay. At the polling station they are polite, and at home they are not.").lost(&["gbr_m_union"])
        .gives(&[R::Legitimacy(9), R::United(8), R::Unrest(7), R::Gain(E::Prestige, -4)]),
    focus("gbr_wider_union", STA, "Federal United Kingdom", "arrows_merge", 210, "Give England, Scotland, Wales and Northern Ireland equal places in a federal settlement.").any(&["gbr_second_chamber", "gbr_own_tax"]).needs(&[C::Finished(24)])
        .gives(&[R::Unrest(-8), R::Legitimacy(8), R::Gain(E::Approval, 5), R::Foothold("IRL", 6), R::United(10), R::Gain(E::Administration, -4)]),
];

#[rustfmt::skip]
const EUROPE: &[NationalFocus] = &[
    focus("gbr_heart_europe", WOR, "Closer European Integration", "flag", 150, "Deepen integration with European institutions to shape single-market rules from the inside.").not(&["gbr_alone"]).open(&[C::Org(OrgField::Economic)])
        .gives(&[R::Spirit("gbr_single_market"), R::Cohesion(8), R::Law(S::OpenTrade), R::Letter("gbr_referendum", 3000), R::Closer(12), R::Group(G::Farmers, -5)]),
    focus("gbr_alone", WOR, "Global Britain", "sailboat", 140, "Pursue an independent trade and maritime grand strategy outside continental political blocs.").not(&["gbr_heart_europe"])
        .gives(&[R::Spirit("gbr_island"), R::Law(S::ManagedTrade), R::Toward("DEU", -8), R::Toward("FRA", -8), R::Closer(-14)]),
    // Closer.
    focus("gbr_five_tests", WOR, "Five Tests for One Coin", "scales", 120, "The Chancellor writes five questions so that the answer is not yet. The Prime Minister had hoped for a different answer.").all(&["gbr_heart_europe"])
        .gives(&[R::Closer(8), R::Gain(E::Income, 5), R::Party(-8)]),
    focus("gbr_tunnel", WOR, "Lunch in Lille", "train", 120, "The train needs two hours and passes under the sea in twenty minutes. The French part is faster, which is mentioned in France.").all(&["gbr_heart_europe"])
        .gives(&[R::Toward("FRA", 8), R::Closer(6), R::Gain(E::Income, 4), R::Gain(E::Cash, -35)]),
    focus("gbr_our_judge", WOR, "A Judge in Strasbourg", "gavel", 130, "A prisoner writes to a foreign court and wins. The tabloid prints the judge's face and his holiday home.").all(&["gbr_tunnel"])
        .gives(&[R::Law(S::ConstitutionalCourt), R::Closer(6), R::Group(G::Civic, 6), R::Group(G::Faith, -7)]),
    focus("gbr_same_plug", WOR, "The Same Form in Leeds and Lyon", "file_text", 150, "Exporters fill in one form for twenty-seven countries. Somebody in Kent misses the old one.").any(&["gbr_five_tests", "gbr_our_judge"]).all(&["gbr_heart_europe"]).needs(&[C::Finished(10)])
        .gives(&[R::Gain(E::Income, 12), R::Closer(8), R::Cohesion(4), R::Wing(Wing::OldGuard, -6)]),
    focus("gbr_euro_coin", WOR, "The Queen on a Euro", "coins", 210, "Her head is on one side and twelve stars are on the other. In the shop people count in pounds until they die.").all(&["gbr_same_plug", "gbr_five_tests"]).needs(&[C::Finished(18), C::Closer(60)])
        .gives(&[R::Spirit("gbr_one_coin"), R::Cohesion(9), R::Toward("DEU", 8), R::United(-12), R::Gain(E::Approval, -6)]),
    // Further away.
    focus("gbr_rebate", WOR, "Our Money Back", "hand_coins", 110, "The handbag is still in a museum. Its heir brings a calculator to the night session.").all(&["gbr_alone"])
        .gives(&[R::Gain(E::Income, 8), R::Closer(-6), R::Toward("FRA", -6), R::Toward("DEU", -4)]),
    focus("gbr_blue_passport", WOR, "A Blue Passport", "book", 110, "It was burgundy for thirty years. The new one is printed in Poland, for less.").all(&["gbr_alone"])
        .gives(&[R::Party(11), R::Closer(-7), R::United(-4), R::Gain(E::Prestige, 2)]),
    focus("gbr_fish", WOR, "Our Fish", "boat", 120, "Foreign boats leave, and the mackerel is ours. It is sold in Spain, where people eat it.").all(&["gbr_rebate"])
        .gives(&[R::Site("fishery", P::Coast, 30), R::Group(G::Farmers, 8), R::Closer(-6), R::Toward("FRA", -6)]),
    focus("gbr_referendum_day", WOR, "In or Out", "question", 160, "One sheet, two boxes and a pencil on a string. At four in the morning a man in Sunderland cheers, and a banker goes for a walk.").any(&["gbr_blue_passport", "gbr_fish"]).all(&["gbr_alone"]).needs(&[C::Finished(10)])
        .gives(&[R::Legitimacy(8), R::Closer(-15), R::United(-12), R::Group(G::Business, -9)]),
    focus("gbr_singapore", WOR, "A Singapore in the Fog", "compass", 210, "The island makes its own rules and has nobody left to blame for them. Lorries wait on the motorway in Kent.").all(&["gbr_referendum_day", "gbr_rebate"]).needs(&[C::Finished(18), C::CloserBelow(40)])
        .gives(&[R::Gain(E::InfluenceGain, 4), R::Gain(E::Income, 9), R::Region("southeast_asia", 5), R::Cohesion(-10), R::United(-8), R::Group(G::Labour, -6)]),
    // Whoever talks to both.
    focus("gbr_3", WOR, "Transatlantic Bridge", "handshake", 110, "Position London as the indispensable diplomatic link between Washington and European capitals.").all(&["foreign_service"])
        .gives(&[R::Toward("USA", 8), R::Toward("FRA", 6), R::Toward("DEU", 6), R::Cohesion(5), R::Gain(E::Cash, -15)]).lean(12),
    focus("gbr_ever_closer", WOR, "A Footnote for London", "pen_nib", 130, "All members want an ever closer union, except for footnote nine. Footnote nine was the work of three nights.").all(&["foreign_service"]).needs(&[C::Closer(45)])
        .gives(&[R::United(8), R::Closer(-5), R::Cohesion(-4)]),
    mission("gbr_m_door", WOR, "A Foot in Both Doors", "door_open", "The United States, Germany and France all think highly of the country.").all(&["gbr_3"])
        .needs(&[C::Friend("USA", 80), C::Friend("DEU", 65), C::Friend("FRA", 65)]).within(3600).gives(&[R::Gain(E::EnvoyEffect, 6), R::Gain(E::Income, 5)]),
    focus("gbr_narrow_sea", WOR, "Fog in the Channel", "waves", 110, "“Continent cut off,” said an old headline. The embassy in Paris frames it.").lost(&["gbr_m_door"])
        .gives(&[R::United(6), R::Gain(E::Navy, 4), R::Toward("FRA", -5), R::Toward("DEU", -5)]),
    focus("gbr_new_deal", WOR, "Strategic Settlement", "compass", 220, "Codify a durable post-Cold War foreign policy consensus backed by expanded diplomatic reach.").any(&["gbr_same_plug", "gbr_referendum_day"]).needs(&[C::Finished(23)])
        .gives(&[R::Gain(E::InfluenceGain, 5), R::Gain(E::EnvoySlots, 1), R::World(4), R::Gain(E::Income, -8), R::Gain(E::Cash, -30)]), // Forces
];

#[rustfmt::skip]
const WASHINGTON_AND_THE_SEA: &[NationalFocus] = &[
    focus("gbr_ocean", WOR, "The Special Relationship", "handshake", 150, "Prioritise strategic intelligence, defence technology, and diplomatic alignment with the United States.").not(&["gbr_own_voice"]).open(&[C::Ally("USA")])
        .gives(&[R::Treaty("USA", D::Intelligence, D::Technology), R::Toward("FRA", -6), R::Service(B::Signals, 10), R::Gain(E::Readiness, 5), R::Group(G::Security, 5), R::Closer(-5)]).lean(4),
    focus("gbr_own_voice", WOR, "A Voice of Its Own", "megaphone", 130, "The foreign secretary disagrees with Washington before breakfast and is surprised by the silence. It lasts eleven days.").not(&["gbr_ocean"])
        .gives(&[R::Gain(E::InfluenceGain, 4), R::World(3), R::Closer(4), R::Toward("USA", -11), R::Gain(E::Procurement, -5)]),
    // With Washington.
    focus("gbr_shared_ears", WOR, "Five Pairs of Ears", "ear", 120, "Five countries listen together and do not listen to each other, in principle. A white dome stands on a moor in Yorkshire.").all(&["gbr_ocean"])
        .gives(&[R::Service(B::Signals, 12), R::Toward("USA", 5), R::Region("europe", -4), R::Group(G::Civic, -6)]),
    focus("gbr_shoulder", ARM, "Shoulder to Shoulder", "strategy", 130, "He promises it on a lawn in Texas. A million people walk through London to ask him what he promised.").all(&["gbr_ocean"]).needs(&[C::TensionAbove(50)])
        .gives(&[R::Gain(E::Combat, 4), R::Toward("USA", 12), R::Street(15), R::Infamy(5), R::Gain(E::Approval, -5)]),
    focus("gbr_rented_missile", ARM, "A Missile on Loan", "rocket", 160, "The boat is British and so is the warhead. The missile goes back to Georgia for servicing.").any(&["gbr_shared_ears", "gbr_shoulder"]).all(&["gbr_ocean"]).needs(&[C::Finished(11)])
        .gives(&[R::Gain(E::Navy, 7), R::Gain(E::Procurement, 5), R::Gain(E::Prestige, 2), R::Gain(E::Income, -8), R::Gain(E::Cash, -30)]),
    // On its own.
    focus("gbr_ethical", WOR, "No Trainers for That Regime", "prohibit", 120, "Exports of jets need a second signature. In Lancashire the assembly line reads the minister's speech.").all(&["gbr_own_voice"])
        .gives(&[R::World(5), R::Infamy(-6), R::Gain(E::Prestige, 4), R::Gain(E::Income, -6), R::Group(G::Business, -5)]),
    focus("gbr_world_service", WOR, "This Is London", "broadcast", 130, "Somebody in Kandahar knows the time by it. It has forty-three languages and no advertisements.").all(&["gbr_own_voice"])
        .gives(&[R::Gain(E::EnvoyEffect, 6), R::Region("africa", 4), R::Region("south_asia", 4), R::Gain(E::Cash, -35)]),
    focus("gbr_court_hague", WOR, "A Chair in The Hague", "scales", 150, "A court for the crimes of rulers opens in a former telephone office. Three large countries send only observers.").any(&["gbr_ethical", "gbr_world_service"]).all(&["gbr_own_voice"]).needs(&[C::Finished(11)])
        .gives(&[R::Gain(E::Prestige, 7), R::World(5), R::Toward("USA", -5), R::Group(G::Security, -7)]),
    focus("gbr_commonwealth", WOR, "Commonwealth Trade Network", "globe", 140, "Convert historical Commonwealth links into modern bilateral trade and investment agreements.").all(&["summit_circuit"])
        .gives(&[R::Offer("IND", Pact::Trade), R::Offer("ZAF", Pact::Trade), R::Region("south_asia", 3), R::Closer(-4)]),
    mission("gbr_family", WOR, "Global Trade Web", "users_three", "Hold trade agreements with twenty-five countries at the same time.").all(&["gbr_commonwealth"]) .needs(&[C::TradePartners(25)])
        .gives(&[R::Gain(E::Income, 6), R::Gain(E::Influence, 30)]),
    focus("gbr_debt_relief", WOR, "Multilateral Debt Relief", "hand_heart", 120, "Lead international debt cancellation and development aid initiatives across sub-Saharan Africa.").all(&["summit_circuit"])
        .gives(&[R::Region("africa", 5), R::Gain(E::Prestige, 4), R::Gain(E::Cash, -20)]).lean(5),
    mission("gbr_aid_circle", WOR, "African Partnerships", "map_pin", "Bring three African states into your sphere of influence.").all(&["gbr_debt_relief"]) .needs(&[C::Region("africa", 3)])
        .gives(&[R::Gain(E::EnvoyEffect, 8), R::Gain(E::Prestige, 5)]),
    // The fleet and the forces.
    focus("gbr_carriers", ARM, "Carrier Strike Programme", "anchor", 200, "Commission two fleet aircraft carriers to restore blue-water naval power projection.").all(&["force_review"]).not(&["gbr_peacekeepers"])
        .gives(&[R::Gain(E::Navy, 12), R::Tech("carrier_groups"), R::Gain(E::Procurement, -3), R::Gain(E::Cash, -50)]),
    focus("gbr_peacekeepers", ARM, "Stabilisation Forces", "dove", 120, "Focus defence doctrine on peacekeeping, reconstruction, and rapid humanitarian intervention.").all(&["force_review"]).not(&["gbr_carriers"])
        .gives(&[R::Talks(F::Balkans, 12), R::Heat(F::Balkans, -12), R::Gain(E::Procurement, 5), R::Gain(E::Prestige, 3), R::Gain(E::Navy, -4)]).lean(4),
    focus("gbr_short_boots", ARM, "Boots That Melt", "warning", 110, "In the desert the soles come off. A mother sends her son a better pair and the minister the receipt.").any(&["gbr_carriers", "gbr_peacekeepers"]).needs(&[C::TensionAbove(40)])
        .gives(&[R::Gain(E::Army, 6), R::Gain(E::Readiness, 5), R::Gain(E::Cash, -40)]),
    focus("gbr_lean_yard", ARM, "Steel Cut on the Clyde", "boat", 150, "Two thousand welders in Glasgow build a ship for the King's navy. In the referendum this is mentioned, by both sides.").all(&["gbr_carriers"]).needs(&[C::Finished(12)])
        .gives(&[R::Site("shipyard", P::Coast, 40), R::Gain(E::Navy, 6), R::United(6), R::Gain(E::Income, -7)]),
    focus("gbr_blue_line", ARM, "Two Battalions for a Village", "dove", 150, "They dig a well, repair a school and learn to drink very sweet tea. On the last day the village asks them to stay.").all(&["gbr_peacekeepers"]).needs(&[C::Finished(12)])
        .gives(&[R::Region("africa", 7), R::World(4), R::Gain(E::Combat, -2)]),
    focus("gbr_quiet_service", ARM, "Cyber Security Command", "fingerprint", 140, "Integrate intelligence agencies and military cyber units to protect critical national networks.").all(&["listening_posts"])
        .gives(&[R::Service(B::CounterIntelligence, 10), R::Tech("cyber_defence"), R::Commander, R::Group(G::Civic, -4)]),
    focus("gbr_deep_boats", ARM, "Continuous At-Sea Deterrent", "waves", 210, "Modernise the nuclear submarine fleet to guarantee uninterrupted strategic deterrence.").any(&["gbr_carriers", "gbr_quiet_service"]).needs(&[C::Finished(13)])
        .gives(&[R::Tech("silent_submarines"), R::Gain(E::Navy, 8), R::Doctrine(Doctrine::Firepower), R::Gain(E::Cash, -50)]),
    focus("gbr_two_seas", WOR, "Indo-Pacific Policy", "sailboat", 190, "Expand naval and trade links with Asian partners, to China's displeasure.").any(&["gbr_lean_yard", "gbr_shared_ears", "gbr_singapore"]).not(&["gbr_home_waters"]).needs(&[C::Finished(24)])
        .gives(&[R::Toward("JPN", 7), R::Toward("IND", 6), R::Toward("CHN", -8), R::Region("southeast_asia", 3), R::Gain(E::Readiness, -5), R::Gain(E::Cash, -35)]),
    focus("gbr_home_waters", WOR, "Home Waters Defence", "anchor", 170, "Strengthen patrols around ports, pipelines and undersea cables.").any(&["gbr_quiet_service", "gbr_blue_line"]).not(&["gbr_two_seas"]).needs(&[C::TensionAbove(30), C::Finished(13)])
        .gives(&[R::Service(B::Signals, 1), R::Gain(E::Navy, 7), R::Region("europe", 3), R::Toward("RUS", -4), R::Gain(E::Cash, -20)]),
];

#[rustfmt::skip]
pub(super) const LARGE: FocusLarge = FocusLarge {
    country: "GBR",
    // Every focus of the earlier plan has a place in the arcs.
    without: &[],
    arcs: &[
        FocusArc { name: "The City and Finance", icon: "coins", limb: ECO, focuses: CITY_AND_FINANCE, shared: &[
            at("growth_compact", ECO, &[], &["gbr_light_touch", "gbr_watchman"]), at("export_offensive", ECO, &[], &[]),
        ] },
        FocusArc { name: "Workshops and Regions", icon: "factory", limb: ECO, focuses: WORKSHOPS_AND_REGIONS, shared: &[
            at("energy_security", ECO, &[], &[]), at("harvest_guarantee", ECO, &[], &[]),
        ] },
        FocusArc { name: "Public Services", icon: "first_aid", limb: SOC, focuses: PUBLIC_SERVICES, shared: &[
            at("social_contract", SOC, &[], &["gbr_public_hands", "gbr_contract_out"]),
        ] },
        FocusArc { name: "The Four Nations", icon: "users_four", limb: STA, focuses: FOUR_NATIONS, shared: &[
            at("open_government", STA, &[], &[]), at("civil_service", STA, &[], &[]),
        ] },
        FocusArc { name: "Europe", icon: "star", limb: WOR, focuses: EUROPE, shared: &[
            at("foreign_service", WOR, &[], &["gbr_heart_europe", "gbr_alone"]),
        ] },
        FocusArc { name: "Washington and the Sea", icon: "anchor", limb: ARM, focuses: WASHINGTON_AND_THE_SEA, shared: &[
            at("summit_circuit", WOR, &[], &[]), at("force_review", ARM, &[], &[]), at("joint_command", ARM, &["force_review"], &[]), at("listening_posts", STA, &[], &[]),
        ] },
    ],
};

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "GBR",
    motto: "Between Europe, the Atlantic, and renewal at home",
    limbs: ["City and Industry", "Towns and Services", "Westminster", "Europe and the Ocean", "The Forces"],
    trunk: [
        local("Binding Budget Rules", "Anchor fiscal credibility with binding borrowing rules before expanding long-term commitments.", &[]),
        local("Replacement for North Sea Gas", "Prepare alternative energy supply chains while North Sea oil and gas revenues remain strong.", &[]),
        local("Food Safety Reform", "Tighten biosecurity, modernise rural supply chains, and rebuild confidence in British agriculture.", &[R::Group(G::Farmers, 6)]),
        local("Financial Services Exports", "Promote financial services, legal arbitration, and creative exports across global markets.", &[R::Factory(Good::Services)]),
        local("Freedom of Information", "Enshrine public access to government records to strengthen institutional accountability.", &[R::Group(G::Civic, 4)]),
        local("A Delivery Unit", "Establish a central cabinet performance office to track departmental targets and public outcomes.", &[]),
        local("Youth Employment Programme", "Guarantee subsidised employment, apprenticeships, or training for young jobseekers.", &[R::Group(G::Labour, 4)]),
        local("Diplomatic Expansion", "Open new embassies and trade missions across emerging economic regions.", &[]),
        local("Commonwealth Summit", "Leverage Commonwealth ties to deepen trade, diplomatic alignment, and development partnerships.", &[R::Region("africa", 2)]),
        local("Signals Modernisation", "Upgrade GCHQ cryptanalysis, satellite interception, and technical intelligence capabilities.", &[]),
        local("Strategic Defence Review", "Shift the armed forces toward rapid-reaction expeditionary brigades and joint procurement.", &[]),
        local("Permanent Joint Headquarters", "Unify army, navy, and air force operational planning under a single joint command.", &[]),
    ],
    late: super::late::GBR,
    // Everything of its own stands in the arcs.
    own: &[],
    spirits: &[
        spirit("gbr_towns", "Post-Industrial Decline", "house", "Former mining and manufacturing towns continue to suffer chronic underinvestment.", &[(E::PublicMood, -1)], End::Open).opening(),
        spirit("gbr_third_way", "The Third Way", "scales", "Market competitiveness balanced with sustained public-service investment.", &[(E::PublicMood, 1), (E::Income, 6)], End::Years(8)),
        spirit("gbr_big_bang", "Global Financial Hub", "chart_line_up", "London attracts vast international capital flows alongside growing inequality.", &[(E::Income, 16), (E::PublicMood, -1)], End::Years(12)),
        spirit("gbr_newcomers", "Cosmopolitan Workforce", "globe", "High-skill and service migration energises research and metropolitan growth.", &[(E::Research, 3), (E::Income, 6)], End::Years(15)),
        spirit("gbr_realm", "Order of the Realm", "crown", "Centralised executive control suppresses dissent at the expense of civil liberties.", &[(E::Covert, 10), (E::PublicMood, -1)], End::Rule),
        spirit("gbr_single_market", "Single Market Champion", "package", "Frictionless European trade boosts exports and diplomatic leverage in Brussels.", &[(E::Income, 12), (E::InfluenceGain, 3)], End::While(C::Org(OrgField::Economic))),
        spirit("gbr_island", "Maritime Independence", "sailboat", "Sovereign trade and defence policy outside continental alignments.", &[(E::Covert, 8), (E::Combat, 3), (E::Income, -6)], End::Years(12)),
        spirit("gbr_front_doors", "Wider Home Ownership", "key", "New construction creates work and gives more households a home of their own.", &[(E::PublicMood, 1), (E::Production, 2)], End::Years(12)),
        spirit("gbr_dull_bank", "Dull Banks", "bank", "Banks lend to those who can pay it back, and ask twice.", &[(E::PublicMood, 1), (E::Income, -4)], End::Years(12)).pulls(&[(Pull::Homes, 150), (Pull::Poorer, 120)]),
        spirit("gbr_sheds", "Sheds on the Coalfield", "package", "Warehouses and call centres come for the cheap land, and leave when it is no longer cheap.", &[(E::Income, 7), (E::PublicMood, -1)], End::Years(10)).pulls(&[(Pull::Light, 200), (Pull::Poorer, 130)]),
        spirit("gbr_own_hands", "In Public Hands", "users_three", "Hospitals, schools and railways have no shareholders, and a long list of repairs.", &[(E::PublicMood, 1), (E::Income, -7)], End::Years(12)).pulls(&[(Pull::Homes, 130)]),
        spirit("gbr_rented_hospital", "Built on Contract", "signature", "New hospitals open at once. The rent is due for thirty years.", &[(E::Procurement, 6), (E::PublicMood, -1)], End::Years(12)).pulls(&[(Pull::Learned, 150)]),
        spirit("gbr_one_coin", "The Common Coin", "coins", "No exchange costs, and the interest rate is set for twelve countries at once.", &[(E::Income, 12), (E::InfluenceGain, 2)], End::While(C::Org(OrgField::Economic))),
    ],
    letters: &[
        letter("gbr_bank", "High-Street Bank Run", "Depositors are queuing outside a major retail bank facing a liquidity freeze. The Chancellor requests an immediate decision before markets reopen.", &[
            ("Guarantee every deposit", &[R::Gain(E::Cash, -50), R::Gain(E::Approval, 3), R::EndSpirit("gbr_big_bang")]),
            ("Let the bank fail", &[R::Gain(E::Approval, -6), R::Group(G::Business, -8), R::Unrest(5)]),
        ]),
        letter("gbr_vote", "Scottish Independence Demand", "The devolved parliament in Edinburgh is demanding a binding referendum on leaving the United Kingdom.", &[
            ("Offer expanded devolution instead", &[R::Gain(E::Administration, -3), R::Unrest(-3), R::Gain(E::Cash, -10)]),
            ("Authorise the referendum", &[R::Legitimacy(8), R::Unrest(6), R::Gain(E::Prestige, -2)]),
        ]),
        letter("gbr_referendum", "Backbench European Revolt", "Eurosceptic MPs are threatening a parliamentary rebellion unless you commit to an in-or-out referendum on European membership.", &[
            ("Refuse and enforce party discipline", &[R::Party(-20), R::Gain(E::Influence, -15), R::Cohesion(5), R::Legitimacy(4)]),
            ("Promise treaty renegotiation", &[R::Cohesion(-6), R::Closer(-5), R::Party(10), R::Wing(Wing::OldGuard, 5)]),
        ]),
    ],
};
