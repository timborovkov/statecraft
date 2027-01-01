//! France. Background: president and prime minister from rival camps, cheap nuclear power,
//! a strong state, restless suburbs, a common currency about to reach people's pockets,
//! and close, disputed ties with former colonies.
use super::super::{FocusArc, FocusLarge};
use super::frames::at;
use super::short::*;

#[rustfmt::skip]
const NATIONAL_CHAMPIONS: &[NationalFocus] = &[
    focus("fra_champions", ECO, "National Champions", "trophy", 140, "Merge and support large industrial firms under state guidance.").not(&["fra_loosen"])
        .gives(&[R::Law(S::GuidedMarket), R::Factory(Good::Vehicles), R::Factory(Good::Arms), R::Group(G::Labour, 5), R::Group(G::Professionals, -4)]).lean(6),
    focus("fra_loosen", ECO, "Labour Market Deregulation", "trend_up", 140, "Ease hiring and dismissal rules to encourage new firms, at the risk of strikes.").not(&["fra_champions"])
        .gives(&[R::Law(S::FreeMarket), R::Spirit("fra_startup"), R::Unrest(8), R::Group(G::Labour, -8), R::Letter("fra_strike", 90)]),
    // The state has a plan.
    focus("fra_golden_share", ECO, "One Share with a Veto", "seal", 110, "The state sells the company and keeps a single share. It is the only one that may say no.").all(&["fra_champions"])
        .gives(&[R::Gain(E::Income, 6), R::Gain(E::Administration, 3), R::Group(G::Business, -6)]),
    focus("fra_same_school", ECO, "They All Sat in the Same Class", "graduation", 120, "The minister, the banker and the builder of trains were at school together. The contract is agreed before dessert.").all(&["fra_champions"])
        .gives(&[R::Gain(E::InfluenceGain, 3), R::Gain(E::Procurement, 4), R::Legitimacy(-4)]),
    focus("fra_fast_train", ECO, "Marseille in Three Hours", "train", 150, "The orange train passes villages that were promised a halt. They hear it very clearly.").all(&["fra_golden_share"])
        .gives(&[R::Project("rail_network"), R::Gain(E::Prestige, 4), R::Group(G::Farmers, -5), R::Gain(E::Cash, -30)]),
    focus("fra_yoghurt", ECO, "Not Our Yoghurt", "shield", 130, "A foreign firm asks for the price of a dairy. The government discovers that yoghurt is strategic.").any(&["fra_same_school", "fra_fast_train"]).all(&["fra_champions"]).needs(&[C::Finished(8)])
        .gives(&[R::Site("food_works", P::Usual, 30), R::Group(G::Labour, 6), R::World(-4), R::Group(G::Business, -4)]),
    focus("fra_colbert", ECO, "Colbert Would Have Signed", "crown_simple", 210, "Six firms carry the flag on five continents. Each of them has a former minister on its board.").all(&["fra_yoghurt", "fra_fast_train"]).needs(&[C::Finished(16)])
        .gives(&[R::Gain(E::Production, 4), R::Gain(E::Prestige, 6), R::Gain(E::Income, 6), R::Group(G::Business, -8)]),
    // The state lets go.
    focus("fra_garage", ECO, "A Garage in Grenoble", "lightbulb", 120, "Founding a firm takes one form and one day. The clerk who collected the other nineteen has a free morning.").all(&["fra_loosen"])
        .gives(&[R::Site("software_house", P::Usual, 35), R::Group(G::Professionals, 6), R::Group(G::CivilService, -6)]),
    focus("fra_london_train", ECO, "Bring Them Back from London", "buildings", 130, "Three hundred thousand talents live across the Channel. A tax rule invites them home and annoys those who stayed.").all(&["fra_loosen"])
        .gives(&[R::Site("offices", P::Capital, 35), R::Gain(E::Income, 7), R::Group(G::Labour, -5), R::Gain(E::PublicMood, -1)]),
    focus("fra_rich_leave", ECO, "No More Tax on Fortunes", "coins", 120, "The fortunes stay in the country from now on. So does the word 'president of the rich'.").all(&["fra_london_train"])
        .gives(&[R::Group(G::Business, 9), R::Gain(E::Production, 2), R::Gain(E::Approval, -5), R::Street(10)]),
    focus("fra_sunday", ECO, "Open on Sunday", "storefront", 130, "The department store opens, and the priest and the union leader agree for the first time in their lives.").any(&["fra_garage", "fra_rich_leave"]).all(&["fra_loosen"]).needs(&[C::Finished(8)])
        .gives(&[R::Site("shops", P::Usual, 35), R::Gain(E::Income, 6), R::Group(G::Faith, -6), R::Group(G::Labour, -5)]),
    focus("fra_start_nation", ECO, "A Nation of Founders", "rocket", 210, "The old freight hall in Paris holds a thousand young firms and one good restaurant. Lorraine watches it on television.").all(&["fra_sunday", "fra_garage"]).needs(&[C::Finished(16)])
        .gives(&[R::Gain(E::Income, 15), R::Gain(E::Research, 3), R::Group(G::Labour, -9), R::Unrest(4)]),
    // Whoever sells.
    mission("fra_airframe", ECO, "Toulouse Aircraft Industry", "airplane", "Run a vehicle and aircraft industry of level fourteen and sell abroad.").any(&["fra_champions", "fra_loosen"]) .needs(&[C::Industry(Good::Vehicles, 14), C::Exports(Good::Vehicles)])
        .gives(&[R::Gain(E::Income, 7), R::Tech("low_cost_aviation"), R::Gain(E::Prestige, 4)]),
    mission("fra_m_twin", ECO, "A Giant with Two Decks", "airplane", "Make half as many aircraft again as the country uses, and sell machines abroad.").all(&["fra_airframe"])
        .needs(&[C::Makes("aircraft", 150), C::Exports(Good::Machinery)]).within(3600).gives(&[R::Gain(E::Prestige, 6), R::Skill(Good::Vehicles, 3)]),
    mission("fra_m_robots", ECO, "Arms That Never Strike", "robot", "The country masters industrial robots and low-cost aviation.").all(&["fra_m_twin"])
        .needs(&[C::Tech("industrial_robotics"), C::Tech("low_cost_aviation")]).gives(&[R::Gain(E::Production, 2), R::Gain(E::Income, 6)]),
    focus("fra_museum_hangar", ECO, "The Hangar Becomes a Museum", "airplane", 130, "The big one found no buyers. Children climb its stairs on Sundays, and the engineers look for work.").lost(&["fra_m_twin"])
        .gives(&[R::Gain(E::Prestige, 3), R::Gain(E::Income, 4), R::Group(G::Labour, -5)]),
    focus("fra_luxury_row", ECO, "Nine Hundred Stitches", "suitcase", 140, "One bag takes one woman eighteen hours. In Tokyo they queue for it in the rain.").all(&["export_offensive", "fra_loosen"])
        .gives(&[R::Site("luxury_works", P::Usual, 35), R::Gain(E::Income, 7), R::Group(G::Civic, -4)]),
];

#[rustfmt::skip]
const ATOM_AND_ENERGY: &[NationalFocus] = &[
    focus("fra_new_reactors", ECO, "New Reactor Programme", "nuclear_plant", 200, "Build new nuclear reactors to secure long-term electricity supply.").not(&["fra_sun"])
        .gives(&[R::Gain(E::EnergyCapacity, 8), R::Tech("advanced_reactors"), R::Law(S::EnergyIndependence), R::Gain(E::Cash, -40)]).lean(8),
    focus("fra_sun", ECO, "Renewable Energy Shift", "wind", 170, "Move investment from nuclear power to wind and solar energy.").not(&["fra_new_reactors"])
        .gives(&[R::Law(S::GreenTransition), R::Tech("wind_farms"), R::Group(G::Civic, 7), R::Group(G::Labour, -4)]),
    // The atom.
    focus("fra_same_drawing", ECO, "Fifty-Eight Times the Same Drawing", "nuclear_plant", 120, "Every operator can work in every plant. A fault in one is a fault in all, which is mentioned in a footnote.").all(&["fra_new_reactors"])
        .gives(&[R::Site("nuclear_power", P::Usual, 45), R::Gain(E::Administration, 2), R::Group(G::Civic, -6)]),
    focus("fra_la_hague", ECO, "What Is Left at La Hague", "radioactive", 140, "Used fuel from half the world is taken apart above a beach. The oysters are tested every Thursday.").all(&["fra_new_reactors"])
        .gives(&[R::Gain(E::Income, 8), R::Toward("JPN", 4), R::Group(G::Civic, -7)]),
    focus("fra_niger_ore", ECO, "The Ore Comes from the Desert", "mountains", 130, "One lamp in three is lit by stone from Niger. The villages beside the mine have no lamps.").all(&["fra_la_hague"])
        .gives(&[R::Gain(E::EnergyCapacity, 5), R::Foothold("NER", 10), R::Region("africa", -3), R::Infamy(3)]),
    focus("fra_deep_clay", ECO, "A Hundred Thousand Years of Clay", "hourglass", 160, "The waste goes half a kilometre down. Linguists draw a sign that must still be understood when nobody speaks French.").any(&["fra_same_drawing", "fra_niger_ore"]).all(&["fra_new_reactors"]).needs(&[C::Finished(9)])
        .gives(&[R::Legitimacy(5), R::Group(G::Professionals, 5), R::Group(G::Farmers, -7)]),
    focus("fra_plug_europe", ECO, "The Socket of Europe", "lightning", 210, "At night the neighbours run on French current and hold speeches against it by day.").all(&["fra_deep_clay", "fra_same_drawing"]).needs(&[C::Finished(17)])
        .gives(&[R::Gain(E::EnergyCapacity, 11), R::Gain(E::Income, 10), R::Toward("DEU", -5), R::Group(G::Civic, -7)]),
    // Wind and sun.
    focus("fra_old_first", ECO, "The Oldest One Goes First", "lightbulb", 120, "The reactor by the Rhine is switched off at half past two in the morning. Its town had asked for one more year.").all(&["fra_sun"])
        .gives(&[R::Toward("DEU", 7), R::Group(G::Civic, 7), R::Gain(E::EnergyCapacity, -5), R::Group(G::Labour, -4)]),
    focus("fra_mistral", ECO, "The Mistral Earns Money", "wind", 130, "The wind that drove painters mad now drives a turbine. The village votes twice, and both times it is a tie.").all(&["fra_sun"])
        .gives(&[R::Site("wind_power", P::Coast, 40), R::Gain(E::EnergyCapacity, 4), R::Group(G::Farmers, -5)]),
    focus("fra_roof_south", ECO, "Panels between the Vines", "plant", 140, "The vines want shade in August, and the panel gives it. The label on the bottle does not mention it.").all(&["fra_mistral"])
        .gives(&[R::Tech("cheap_solar"), R::Group(G::Farmers, 7), R::Gain(E::Income, -6), R::Gain(E::Cash, -20)]),
    focus("fra_thick_walls", ECO, "Coats for Old Houses", "house", 150, "Seven million homes are warm only beside the radiator. Plasterers have orders until their pension.").any(&["fra_old_first", "fra_roof_south"]).all(&["fra_sun"]).needs(&[C::Finished(9)])
        .gives(&[R::Site("construction", P::Usual, 40), R::Gain(E::EnergyCapacity, 5), R::Gain(E::Cash, -45)]),
    focus("fra_green_grid", ECO, "A Grid without a Centre", "tree_structure", 210, "Every village sells what it does not burn. The engineers in Paris look at a map without a middle.").all(&["fra_thick_walls", "fra_mistral"]).needs(&[C::Finished(17)])
        .gives(&[R::Tech("smart_grids"), R::Gain(E::EnergyCapacity, 7), R::World(5), R::Gain(E::Income, -7), R::Group(G::CivilService, -6)]),
    // Whoever needs light.
    focus("fra_star", ECO, "Fusion Research in Provence", "atom", 220, "Host an international fusion experiment and the scientists who will run it.").any(&["fra_same_drawing", "fra_old_first"]).needs(&[C::Finished(15)])
        .gives(&[R::Project("fusion_experiment"), R::Gain(E::Research, 4), R::Gain(E::Cash, -40)]),
    focus("fra_hydrogen", ECO, "Low-Emission Steel", "leaf", 200, "Replace coal with hydrogen in major steel plants.").all(&["fra_champions"]).any(&["fra_deep_clay", "fra_thick_walls"]).needs(&[C::Finished(23)])
        .gives(&[R::Tech("green_hydrogen"), R::Skill(Good::Steel, 2), R::Group(G::Labour, 4), R::Gain(E::Cash, -30)]),
    focus("fra_fuel_tax", ECO, "Three Cents More for Diesel", "gas_pump", 120, "It is meant for the climate. In the country the next bus leaves on Tuesday.").all(&["energy_security"])
        .gives(&[R::Gain(E::Income, 10), R::World(3), R::Group(G::Farmers, -7), R::Street(12)]),
    focus("fra_cold_reserve", ECO, "Full Tanks at Fos", "anchor", 90, "The ships came late once. Three months of oil now stand in white tanks beside the sea.").all(&["energy_security"]).needs(&[C::Any(&[C::Refused(Good::Oil), C::Refused(Good::Gas), C::TensionAbove(55)])])
        .gives(&[R::Reserve("fuel", 60), R::Gain(E::Readiness, 4), R::Gain(E::Income, -5), R::Gain(E::Cash, -20)]),
    mission("fra_m_light", ECO, "Light for the Neighbours", "lightbulb", "The country masters smart grids or reactors of the next kind, with debt below ninety percent.").all(&["energy_security"])
        .needs(&[C::Any(&[C::Tech("smart_grids"), C::Tech("advanced_reactors")]), C::DebtBelow(90), C::Finished(10)]).gives(&[R::Gain(E::Income, 7), R::Gain(E::Prestige, 3)]),
];

#[rustfmt::skip]
const WORK_AND_PENSIONS: &[NationalFocus] = &[
    focus("fra_share_work", SOC, "Share the Work", "clock", 120, "Whoever works less leaves an hour for somebody else. The accountant asks who pays for the hour.").not(&["fra_work_more"])
        .gives(&[R::Spirit("fra_free_friday"), R::Group(G::Labour, 7), R::Group(G::Business, -7)]),
    focus("fra_work_more", SOC, "Work More, Earn More", "suitcase", 120, "Overtime is free of tax. The evenings at home become shorter and the television larger.").not(&["fra_share_work"])
        .gives(&[R::Spirit("fra_long_week"), R::Group(G::Business, 6), R::Group(G::Labour, -7)]),
    // Share it.
    focus("fra_first_job", SOC, "A First Job for Every Graduate", "briefcase", 130, "The town hall takes on three hundred thousand young people for five years. Nobody knows yet what they do in the sixth.").all(&["fra_share_work"])
        .gives(&[R::Site("administration", P::Poorest, 40), R::Unrest(-6), R::Gain(E::Income, -8)]),
    focus("fra_lunch", SOC, "Two Courses and a Dessert", "heart", 110, "The school canteen has a menu, a tablecloth and a rule about cheese. Poor children eat there for one euro.").all(&["fra_share_work"])
        .gives(&[R::Gain(E::PublicMood, 2), R::Group(G::Farmers, 4), R::Gain(E::Cash, -35)]),
    focus("fra_sixty", SOC, "Sixty Stays Sixty", "calendar", 140, "The age of retirement is not touched. An actuary leaves the room and is found in the garden.").all(&["fra_first_job"])
        .gives(&[R::Group(G::Labour, 9), R::Street(-25), R::Gain(E::Income, -11)]),
    focus("fra_basic_floor", SOC, "Nobody Below This Line", "hand_heart", 150, "The state adds to every small wage until it reaches a life. The form has only two pages.").any(&["fra_lunch", "fra_sixty"]).all(&["fra_share_work"]).needs(&[C::Finished(9)])
        .gives(&[R::Law(S::UniversalCare), R::Gain(E::PublicMood, 1), R::Group(G::Civic, 6), R::Gain(E::Income, -9)]),
    focus("fra_good_life", SOC, "The Country Goes to Lunch", "smiley", 210, "Between twelve and two nothing moves. An hour of work here makes more than almost anywhere, and there are fewer of them.").all(&["fra_basic_floor", "fra_sixty"]).needs(&[C::Finished(17)])
        .gives(&[R::Gain(E::PublicMood, 3), R::Gain(E::Prestige, 4), R::Gain(E::Production, -3), R::Gain(E::Income, -8)]),
    // Work more.
    focus("fra_trial_years", SOC, "Two Years on Trial", "file_text", 120, "Whoever is under twenty-six can be dismissed without a reason. They go into the street with very good reasons.").all(&["fra_work_more"])
        .gives(&[R::Gain(E::Production, 3), R::Group(G::Business, 6), R::Gain(E::Approval, -4), R::Street(18)]),
    focus("fra_railway_men", SOC, "The Pension of the Stokers", "train", 130, "Train drivers retire at fifty, because their grandfathers shovelled coal. There has been no coal since 1974.").all(&["fra_work_more"])
        .gives(&[R::Gain(E::Income, 8), R::Legitimacy(4), R::Group(G::Labour, -9), R::Street(10)]),
    focus("fra_pensions", SOC, "Higher Retirement Age", "hourglass", 160, "Raise the retirement age to repair the pension system, despite certain protests.").all(&["fra_work_more"]).any(&["fra_trial_years", "fra_railway_men"]).needs(&[C::Finished(9)])
        .gives(&[R::Gain(E::Income, 14), R::Unrest(9), R::Group(G::Labour, -10), R::Gain(E::Approval, -4)]),
    focus("fra_less_state", SOC, "One in Two Is Not Replaced", "user", 150, "Two officials retire and one desk is filled. The queue at the counter reads a longer book.").all(&["fra_pensions"])
        .gives(&[R::Gain(E::Income, 12), R::Group(G::CivilService, -10), R::Gain(E::Administration, -4)]),
    focus("fra_reformed", SOC, "The Reform That Passed", "trophy", 210, "Everything was said to be impossible in this country. It has been done, and nobody has forgiven it.").all(&["fra_less_state", "fra_trial_years"]).needs(&[C::Finished(17)])
        .gives(&[R::Gain(E::Income, 16), R::Gain(E::Prestige, 5), R::Gain(E::Approval, -6), R::Group(G::Labour, -8)]),
    // Whoever governs the street.
    focus("fra_cradle", SOC, "Family and Childcare Policy", "heart", 130, "Extend public childcare and health services for families.").all(&["social_contract"])
        .gives(&[R::Law(S::UniversalCare), R::Gain(E::PublicMood, 1), R::Gain(E::Income, -6)]),
    focus("fra_night_talks", SOC, "The Night of Grenelle", "chats", 60, "Unions and ministers sit until the coffee is gone. At five in the morning wages rise and everybody claims to have won.").all(&["social_contract"]).needs(&[C::Street(35)])
        .gives(&[R::Street(-45), R::Group(G::Labour, 6), R::Gain(E::Income, -7)]),
    focus("fra_minimum_service", SOC, "A Train All the Same", "train", 120, "On strike days one train in three must run. It is so full that the strikers wave.").all(&["social_contract"]).needs(&[C::Any(&[C::Street(25), C::Finished(11)])])
        .gives(&[R::Gain(E::Approval, 5), R::Gain(E::Administration, 2), R::Group(G::Labour, -8)]),
    focus("fra_roundabouts", SOC, "National Public Debate", "chats", 160, "Hold local meetings on fuel prices, services and the cost of living.").any(&["fra_first_job", "fra_pensions", "fra_cradle"]).not(&["fra_hold_line"]).needs(&[C::Any(&[C::UnrestAbove(25), C::Street(45)])])
        .gives(&[R::Unrest(-9), R::Legitimacy(6), R::Gain(E::Cash, -30), R::Group(G::Professionals, 3), R::Street(-30)]),
    focus("fra_hold_line", SOC, "Protest Control Plan", "shield_warning", 130, "Clear blocked roads and city centres by force, despite public criticism.").any(&["fra_pensions", "fra_minimum_service"]).not(&["fra_roundabouts"]).needs(&[C::Any(&[C::UnrestAbove(25), C::Street(45)])])
        .gives(&[R::Law(S::Gendarmerie), R::Group(G::Security, 7), R::Unrest(6), R::Gain(E::Approval, -4), R::Street(-20)]),
    mission("fra_m_calm", SOC, "A Winter without a Strike", "peace", "Unrest stays below ten, and half of the people approve.").all(&["fra_cradle"])
        .needs(&[C::UnrestBelow(10), C::Approval(52), C::Finished(8)]).within(3000).gives(&[R::Gain(E::Production, 1), R::Gain(E::Income, 6)]),
    focus("fra_december", SOC, "As in December 1995", "warning", 110, "The trains stand for three weeks. People hitch-hike to work, and a few of them marry.").lost(&["fra_m_calm"])
        .gives(&[R::Street(-30), R::Gain(E::PublicMood, 1), R::Gain(E::Income, -8)]),
];

#[rustfmt::skip]
const SUBURBS_AND_THE_REPUBLIC: &[NationalFocus] = &[
    focus("fra_suburbs", SOC, "Suburban Renewal", "buildings", 140, "Invest in transport, training and local policing in deprived suburbs.").all(&["social_contract"]).not(&["fra_firm_hand"])
        .gives(&[R::EndSpirit("fra_burning_cars"), R::Gain(E::PublicMood, 1), R::Gain(E::Cash, -20), R::Law(S::CommunityPolicing)]),
    focus("fra_firm_hand", SOC, "Suburban Security Plan", "shield", 100, "Send more police to deprived suburbs, at the risk of confrontation.").all(&["social_contract"]).not(&["fra_suburbs"])
        .gives(&[R::EndSpirit("fra_burning_cars"), R::Law(S::Gendarmerie), R::Group(G::Security, 7), R::Group(G::Civic, -7), R::Unrest(4)]),
    // Open the door.
    focus("fra_tower_falls", SOC, "The Tower Falls in Four Seconds", "buildings", 140, "Families watch their kitchen go down from a hill and applaud and cry. New houses have four floors.").all(&["fra_suburbs"])
        .gives(&[R::Site("housing_estate", P::Poorest, 45), R::Unrest(-6), R::Gain(E::Income, -6)]),
    focus("fra_blind_letter", SOC, "An Application without a Name", "envelope", 120, "The employer sees the grades and not the postcode. Some are surprised whom they invited.").all(&["fra_suburbs"])
        .gives(&[R::Law(S::EqualRights), R::Group(G::Civic, 6), R::Group(G::Business, -5), R::Party(-4)]),
    focus("fra_grande_ecole", SOC, "The Back Door of the Great School", "graduation", 150, "Each year a few pupils from Seine-Saint-Denis enter without the famous examination. The others count them.").any(&["fra_tower_falls", "fra_blind_letter"]).all(&["fra_suburbs"]).needs(&[C::Finished(10)])
        .gives(&[R::Site("school", P::Poorest, 35), R::Legitimacy(5), R::Group(G::Professionals, -6)]),
    // Hold the line.
    focus("fra_flash_ball", SOC, "A Helmet for the Night Shift", "shield", 110, "The patrol drives in threes and no longer greets. The boys on the wall know each registration plate.").all(&["fra_firm_hand"])
        .gives(&[R::Group(G::Security, 8), R::Gain(E::Approval, 3), R::Group(G::Civic, -8), R::Unrest(3)]),
    focus("fra_papers_check", SOC, "Your Papers, Again", "file_text", 110, "The same student is checked three times between the train and the library. He has begun to keep count.").all(&["fra_firm_hand"])
        .gives(&[R::Gain(E::Covert, 6), R::Party(8), R::Region("north_africa", -4), R::Group(G::Faith, -5)]),
    focus("fra_boarding", SOC, "Uniform at Seven", "strategy", 150, "The army runs schools for those whom no school keeps. They learn to drive, to cook and to stand still.").any(&["fra_flash_ball", "fra_papers_check"]).all(&["fra_firm_hand"]).needs(&[C::Finished(10)])
        .gives(&[R::Site("school", P::Poorest, 30), R::Gain(E::Army, 3), R::Unrest(-5), R::Gain(E::Cash, -35)]),
    // The Republic.
    focus("fra_1", SOC, "Cultural Exception", "music", 75, "Protect French film, music and broadcasting in trade talks, despite American objections.").all(&["social_contract"]) 
        .gives(&[R::Gain(E::Prestige, 4), R::Gain(E::InfluenceGain, 3), R::Toward("USA", -3)]).lean(8),
    focus("fra_laicite", SOC, "Secular Schools", "book", 110, "Enforce religious neutrality in public schools, over the objections of faith groups.").all(&["fra_1"]).not(&["fra_faiths"]) 
        .gives(&[R::Law(S::NationalSchools), R::Group(G::Faith, -7), R::Group(G::Professionals, 5), R::Legitimacy(3)]),
    focus("fra_faiths", SOC, "Interfaith Council", "church", 110, "Give religious communities a regular forum with the state.").all(&["fra_1"]).not(&["fra_laicite"])
        .gives(&[R::Group(G::Faith, 8), R::Unrest(-5), R::Region("north_africa", 3), R::Group(G::Professionals, -5)]),
    focus("fra_quinquennat", STA, "Five-Year Presidency", "calendar", 90, "Align the presidential and parliamentary terms to avoid divided government.").all(&["open_government"]).not(&["fra_sixth"]).open(&[C::Elected])
        .gives(&[R::Law(S::PresidentialRule), R::Wing(Wing::Centre, 5), R::Legitimacy(4), R::Group(G::Civic, -5)]),
    focus("fra_sixth", STA, "Sixth Republic", "scroll", 170, "Replace presidential government with a parliamentary system and proportional elections.").all(&["open_government"]).not(&["fra_quinquennat"]).open(&[C::Elected])
        .gives(&[R::Law(S::ParliamentaryRule), R::Law(S::ProportionalBallot), R::Wing(Wing::Reform, 6), R::Group(G::CivilService, -6)]).lean(-10),
    focus("fra_regions", STA, "Decentralisation", "map", 130, "Transfer powers and budgets from Paris to the regions.").all(&["civil_service"])
        .gives(&[R::Gain(E::Administration, 4), R::Unrest(-4), R::Legitimacy(3), R::Group(G::CivilService, -5)]),
    focus("fra_corsica", STA, "The Island Writes Its Own Signs", "map_pin", 130, "Corsica may teach its language and decide on its coast. Brittany asks for the same form.").all(&["fra_regions"])
        .gives(&[R::Unrest(-7), R::Law(S::FederalStates), R::Group(G::Security, -6)]),
    focus("fra_parity", STA, "Every Second Name a Woman", "users", 110, "The list of candidates alternates from top to bottom. The gentlemen in place two to ten learn patience.").all(&["open_government"])
        .gives(&[R::Legitimacy(6), R::Group(G::Civic, 5), R::Wing(Wing::OldGuard, -6)]),
    focus("fra_old_money", STA, "A Suitcase under the Desk", "suitcase", 130, "The party treasurer explains where the cash came from. The judge has brought sandwiches.").all(&["fra_parity"])
        .gives(&[R::Law(S::WatchdogAgency), R::Legitimacy(7), R::Party(-10)]),
    focus("fra_salvation", STA, "Committee of Public Order", "siren", 60, "Place government under emergency military authority, at a cost in foreign relations.").open(&[C::Unelected])
        .gives(&[R::Spirit("fra_order"), R::Unrest(-7), R::World(-5), R::Group(G::Civic, -8)]),
    focus("fra_barricades", STA, "Recall of the Assembly", "bank", 110, "Reconvene parliament and restore constitutional government.").all(&["fra_salvation"]).open(&[C::Unelected]) 
        .gives(&[R::Law(S::SemiPresidentialRule), R::Gain(E::Approval, 7), R::World(4), R::Group(G::Security, -8)]).lean(14),
    focus("fra_village_doctor", SOC, "Rural Health Centres", "first_aid", 180, "Fund clinics and remote consultations in areas without a local doctor.").any(&["fra_tower_falls", "fra_boarding", "fra_night_talks"]).needs(&[C::Finished(20)])
        .gives(&[R::Tech("telemedicine"), R::Gain(E::Approval, 5), R::Group(G::Farmers, 5), R::Gain(E::Cash, -25)]),
    focus("fra_wine", ECO, "Vineyard Adaptation", "plant", 170, "Help wine growers adapt harvests and irrigation to a warmer climate.").all(&["harvest_guarantee"]).needs(&[C::Finished(15)])
        .gives(&[R::Tech("drip_irrigation"), R::Group(G::Farmers, 7), R::Spirit("fra_terroir"), R::Gain(E::Cash, -20)]),
    focus("fra_tractor_row", ECO, "Tractors before the Prefecture", "tractor", 90, "They unload a ton of manure on the steps and then ask for the minister. The minister comes, in boots.").all(&["harvest_guarantee"]).needs(&[C::Any(&[C::Street(20), C::UnrestAbove(18)])])
        .gives(&[R::Group(G::Farmers, 9), R::Street(-15), R::Gain(E::Income, -7)]),
    focus("fra_cathedral", STA, "Historic Monuments Plan", "church", 210, "Restore cathedrals and other monuments with traditional crafts.").any(&["fra_old_money", "fra_corsica", "fra_luxury_row"]).needs(&[C::Finished(24)])
        .gives(&[R::Gain(E::Prestige, 8), R::Gain(E::Approval, 5), R::Group(G::Faith, 6), R::Legitimacy(5), R::Gain(E::Cash, -35)]),
];

#[rustfmt::skip]
const EUROPE: &[NationalFocus] = &[
    focus("fra_2", WOR, "European Power", "flag", 150, "Lead a stronger Europe through close partnership with Germany.").not(&["fra_gaullist"])
        .gives(&[R::Cohesion(8), R::Offer("DEU", Pact::Alliance), R::Spirit("fra_motor"), R::Group(G::Farmers, -4)]).lean(8),
    focus("fra_gaullist", WOR, "Gaullist Independence", "star", 140, "Keep distance from the blocs and open separate ties with Russia and China.").not(&["fra_2"])
        .gives(&[R::Gain(E::InfluenceGain, 5), R::Toward("USA", -8), R::Toward("RUS", 8), R::Toward("CHN", 8), R::Cohesion(-6)]),
    // The motor.
    focus("fra_rhine_breakfast", WOR, "Breakfast by the Rhine", "handshake", 110, "The two heads of government meet every six weeks, without a list. Smaller members ask what was for breakfast.").all(&["fra_2"])
        .gives(&[R::Toward("DEU", 10), R::Cohesion(3), R::Region("europe", -3)]),
    focus("fra_one_budget", WOR, "One Purse for the Currency", "vault", 140, "A currency without a treasury is a car without a driver. Germany asks who will have the key.").all(&["fra_2"])
        .gives(&[R::Closer(8), R::Cohesion(4), R::Gain(E::Income, 5), R::Toward("DEU", -5), R::Party(-5)]),
    focus("fra_polish_plumber", WOR, "The Polish Plumber", "wrench", 130, "He works for half and arrives on time. Half of the country has met him, and the other half has read about him.").all(&["fra_rhine_breakfast"])
        .gives(&[R::Site("construction", P::Usual, 30), R::Region("europe", 6), R::Group(G::Labour, -8)]),
    focus("fra_constitution", WOR, "A Constitution of Four Hundred Pages", "scroll", 160, "It is sent to every household. A schoolteacher reads all of it and begins a website.").any(&["fra_one_budget", "fra_polish_plumber"]).all(&["fra_2"]).needs(&[C::Finished(10)])
        .gives(&[R::Closer(9), R::Cohesion(5), R::Gain(E::Influence, 25), R::Group(G::Labour, -5), R::Gain(E::Approval, -4)]),
    focus("fra_united_states", WOR, "A Chair for Europe", "star", 210, "One voice speaks for the continent, with a slight French accent. In the National Assembly the front row is empty.").all(&["fra_constitution", "fra_one_budget"]).needs(&[C::Closer(50), C::Finished(18)])
        .gives(&[R::Cohesion(12), R::Gain(E::InfluenceGain, 6), R::Region("europe", 5), R::Legitimacy(-6)]),
    // Alone among the great.
    focus("fra_empty_chair", WOR, "The Empty Chair", "x_circle", 110, "For half a year nobody from Paris comes to Brussels. Then the others remember what they promised the farmers.").all(&["fra_gaullist"])
        .gives(&[R::Group(G::Farmers, 9), R::Gain(E::Income, 6), R::Cohesion(-8), R::Toward("DEU", -6)]),
    focus("fra_moscow_axis", WOR, "From the Atlantic to the Urals", "compass", 130, "The president walks through the Kremlin and quotes the general. Warsaw listens very carefully.").all(&["fra_gaullist"])
        .gives(&[R::Toward("RUS", 10), R::Treaty("RUS", D::Energy, D::Technology), R::Region("europe", -5)]),
    focus("fra_no_to_war", WOR, "A Speech in New York", "megaphone", 110, "“This old country” says no, and the room claps, which it is not supposed to do. In America the fries change their name.").all(&["fra_empty_chair"]).needs(&[C::TensionAbove(50)])
        .gives(&[R::World(8), R::Gain(E::Prestige, 7), R::Toward("USA", -12)]),
    focus("fra_own_tribunal", WOR, "Our Law Comes First", "gavel", 150, "Judges in Luxembourg may advise. The Council of State reads the advice with interest and a pencil.").any(&["fra_moscow_axis", "fra_no_to_war"]).all(&["fra_gaullist"]).needs(&[C::Finished(10)])
        .gives(&[R::Legitimacy(7), R::Party(8), R::Cohesion(-8), R::Group(G::Business, -5)]),
    focus("fra_grandeur", WOR, "Grandeur", "crown", 210, "A country of sixty million speaks as if it were three hundred. It is surprising how often that works.").all(&["fra_own_tribunal", "fra_moscow_axis"]).needs(&[C::CloserBelow(65), C::Finished(18)])
        .gives(&[R::Gain(E::Prestige, 9), R::Gain(E::InfluenceGain, 6), R::Toward("USA", -6), R::Closer(-9), R::Cohesion(-3), R::Gain(E::Income, -7)]),
    // Whoever sits at the table.
    focus("fra_euro", ECO, "Adopt the Euro", "coins", 110, "Bring the common currency into daily use and remove exchange costs with partner countries.").all(&["foreign_service"]).open(&[C::Org(OrgField::Economic)])
        .gives(&[R::Spirit("fra_common_coin"), R::Cohesion(5), R::Group(G::Farmers, -4)]).lean(10),
    focus("fra_brussels_core", WOR, "Core Group in Europe", "gauge", 190, "Let willing European states integrate faster than the rest.").any(&["fra_constitution", "fra_euro"]).not(&["fra_nations"]).needs(&[C::Finished(24)])
        .gives(&[R::Toward("DEU", 8), R::Closer(8), R::Cohesion(4), R::Region("europe", 4), R::Group(G::Farmers, -3)]).lean(3),
    focus("fra_nations", WOR, "Europe of Nations", "flag", 170, "Favour cooperation between governments over deeper integration.").any(&["fra_own_tribunal", "fra_empty_chair"]).not(&["fra_brussels_core"]).needs(&[C::Finished(24)])
        .gives(&[R::Party(14), R::Toward("GBR", 5), R::Toward("DEU", -6), R::Closer(-9), R::Cohesion(-3), R::Gain(E::Prestige, 4)]),
    mission("fra_m_circle", WOR, "Friends on Every Border", "users_four", "Two European states in the sphere, and two allies.").all(&["foreign_service"])
        .needs(&[C::Region("europe", 2), C::Allies(2)]).within(4200).gives(&[R::Gain(E::InfluenceGain, 3), R::Gain(E::Income, 5)]),
    focus("fra_quiet_border", WOR, "A Language Course on the Border", "book", 120, "The great plans found no takers. Children of two countries now share a school bus, and that remains.").lost(&["fra_m_circle"])
        .gives(&[R::Region("europe", 5), R::World(3), R::Gain(E::Prestige, -3)]),
];

#[rustfmt::skip]
const AFRICA_AND_THE_FORCES: &[NationalFocus] = &[
    focus("fra_3", WOR, "Francophone Cooperation", "book", 120, "Strengthen political and educational ties with French-speaking countries.").all(&["summit_circuit"]).not(&["fra_end_afrique"])
        .gives(&[R::Region("africa", 6), R::Foothold("CIV", 10), R::Foothold("SEN", 10), R::Letter("fra_coup", 500), R::Infamy(3)]).lean(6),
    focus("fra_end_afrique", WOR, "Reform of Africa Policy", "door_open", 130, "End special arrangements with former colonies and deal with African states as equals.").all(&["summit_circuit"]).not(&["fra_3"]) 
        .gives(&[R::Region("africa", -5), R::Gain(E::Prestige, 4), R::Infamy(-6), R::Toward("ZAF", 8), R::Gain(E::Income, 6), R::Group(G::Security, -6)]),
    // The old house.
    focus("fra_franc_zone", WOR, "A Franc for Fourteen Countries", "coins", 130, "Their money is printed in the Auvergne and guaranteed in Paris. So is their say in it.").all(&["fra_3"])
        .gives(&[R::Gain(E::Income, 8), R::Region("africa", 5), R::Infamy(4)]),
    focus("fra_telephone", WOR, "The Man with the Telephone", "ear", 130, "He has no office and no title. Presidents from Dakar to Libreville have his number.").all(&["fra_3"])
        .gives(&[R::Gain(E::Covert, 8), R::Foothold("GAB", 10), R::Legitimacy(-5)]),
    focus("fra_desert_base", ARM, "Four Thousand in the Sand", "compass", 160, "The column drives for three days and sees two goats. The enemy has seen the column since Tuesday.").any(&["fra_franc_zone", "fra_telephone"]).all(&["fra_3"]).needs(&[C::Finished(11)])
        .gives(&[R::Gain(E::Combat, 3), R::Region("africa", 6), R::Gain(E::Cash, -45), R::Infamy(4)]),
    // Equals.
    focus("fra_statues_home", WOR, "The Statues Go Home", "package", 120, "Twenty-six thrones and doors travel back in crates. In the museum hangs a photograph of each.").all(&["fra_end_afrique"])
        .gives(&[R::Region("africa", 7), R::Infamy(-6), R::Group(G::Faith, -5)]),
    focus("fra_algiers", WOR, "A Commission with Algiers", "book", 140, "Historians from both shores open the same boxes. Old men on both shores write letters to the editor.").all(&["fra_end_afrique"])
        .gives(&[R::Foothold("DZA", 14), R::World(3), R::Party(-8)]),
    focus("fra_own_money", WOR, "They Print Their Own", "receipt", 150, "West Africa gets its own notes. The guarantee ends, with a handshake and a small cough from the Treasury.").any(&["fra_statues_home", "fra_algiers"]).all(&["fra_end_afrique"]).needs(&[C::Finished(11)])
        .gives(&[R::Region("africa", 8), R::Gain(E::Prestige, 5), R::Gain(E::Income, -8), R::Group(G::Business, -5)]),
    focus("fra_middle_sea", WOR, "Mediterranean Union", "waves", 160, "Create a permanent forum for states around the Mediterranean.").any(&["fra_3", "fra_end_afrique"])
        .gives(&[R::Region("north_africa", 6), R::Talks(F::Levant, 10), R::Foothold("LBN", 12), R::Gain(E::Cash, -20)]),
    mission("fra_sahel", WOR, "Sahel Partnership", "drop", "Hold four African states in the sphere.").any(&["fra_desert_base", "fra_own_money"])
        .needs(&[C::Region("africa", 4)]).gives(&[R::Gain(E::EnvoyEffect, 8), R::Heat(F::GreatLakes, -10), R::Gain(E::Prestige, 4)]),
    mission("fra_mediator", WOR, "Levant Mediation", "dove", "See the Levant quiet, or settled.").all(&["fra_middle_sea"])
        .needs(&[C::Quiet(F::Levant, 30)]).gives(&[R::Gain(E::Prestige, 8), R::Gain(E::Influence, 30)]),
    // The forces.
    focus("fra_bomb_doctrine", ARM, "Minimum Deterrent", "shield_star", 130, "Rely on a small, survivable submarine deterrent.").all(&["force_review"]).not(&["fra_euro_army"])
        .gives(&[R::Tech("silent_submarines"), R::Gain(E::Prestige, 3), R::Doctrine(Doctrine::Depth), R::Group(G::Civic, -5), R::Gain(E::Army, -3)]),
    focus("fra_euro_army", ARM, "European Corps", "shield", 170, "Expand joint units and arms procurement with Germany.").all(&["force_review"]).not(&["fra_bomb_doctrine"]).open(&[C::Ally("DEU")])
        .gives(&[R::Treaty("DEU", D::Arms, D::Research), R::Gain(E::Procurement, 6), R::Cohesion(5), R::Gain(E::Readiness, -4)]),
    focus("fra_four_boats", ARM, "One of Four Is Always at Sea", "anchor", 150, "Nobody on board knows where the boat is, and the captain is not supposed to say. The cook guesses by the temperature.").all(&["fra_bomb_doctrine"])
        .gives(&[R::Site("shipyard", P::Coast, 35), R::Gain(E::Navy, 8), R::Gain(E::Income, -7)]),
    focus("fra_second_carrier", ARM, "A Sister for the Flagship", "anchor_simple", 190, "With one carrier there is none when it is in dock. Admirals have said so for twenty years.").all(&["fra_four_boats"]).needs(&[C::Finished(13)])
        .gives(&[R::Tech("carrier_groups"), R::Gain(E::Navy, 10), R::Gain(E::Cash, -70), R::Gain(E::Income, -5)]),
    focus("fra_common_tank", ARM, "A Tank with Two Steering Wheels", "gear", 150, "German engineers want it heavier and French ones faster. The first prototype is both on paper.").all(&["fra_euro_army"])
        .gives(&[R::Gain(E::Army, 7), R::Site("tank_works", P::Usual, 30), R::Gain(E::Cash, -35)]),
    focus("fra_eu_command", ARM, "A Headquarters in Brussels", "flag", 160, "Sixty thousand soldiers stand ready on paper for sixty days. In the canteen nine languages agree about the coffee.").all(&["fra_common_tank"]).needs(&[C::Finished(13)])
        .gives(&[R::Cohesion(7), R::Gain(E::Procurement, 6), R::Toward("USA", -5), R::Group(G::Security, -5)]),
    focus("fra_rafale", ARM, "The Salesman Comes by Jet", "airplane", 140, "The fighter has been praised everywhere and bought nowhere. The president takes the model along on holiday.").all(&["fra_champions"]).any(&["fra_four_boats", "fra_common_tank"]).needs(&[C::Any(&[C::TensionAbove(50), C::Finished(12)])])
        .gives(&[R::Site("aircraft_works", P::Usual, 35), R::Gain(E::Air, 6), R::Toward("IND", 5), R::Group(G::Civic, -6)]),
    focus("fra_legion", ARM, "Rapid Reaction Force", "parachute", 140, "Keep the Foreign Legion and airborne units ready to deploy at short notice.").all(&["joint_command"])
        .gives(&[R::Commander, R::Gain(E::Army, 5), R::Gain(E::Readiness, 10), R::Infamy(2), R::Gain(E::Cash, -20)]),
    focus("fra_constellation", ARM, "Satellite Navigation", "compass", 200, "Build a satellite navigation system under European control.").any(&["fra_four_boats", "fra_common_tank"]).needs(&[C::Finished(10)])
        .gives(&[R::Tech("satellite_navigation"), R::Project("navigation_fleet"), R::Gain(E::Cash, -35)]),
    focus("fra_autonomy", ARM, "Strategic Autonomy", "strategy", 220, "Fund arms production and forces that can act without outside support.").any(&["fra_constellation", "fra_legion"]).needs(&[C::Finished(23)])
        .gives(&[R::Gain(E::Combat, 4), R::Gain(E::InfluenceGain, 5), R::Skill(Good::Arms, 4), R::Toward("USA", -6)]),
    focus("fra_homeland", ARM, "Soldiers in the Station", "shield_star", 90, "They walk in threes past the bakery, with rifles. After a year nobody looks up from the croissant.").all(&["listening_posts"]).needs(&[C::Any(&[C::TensionAbove(50), C::UnrestAbove(30)])])
        .gives(&[R::Gain(E::Covert, 6), R::Gain(E::Approval, 3), R::Gain(E::Readiness, -4), R::Group(G::Civic, -4)]),
];

#[rustfmt::skip]
pub(super) const LARGE: FocusLarge = FocusLarge {
    country: "FRA",
    // Every focus of the earlier plan has a place in the arcs.
    without: &[],
    arcs: &[
        FocusArc { name: "National Champions", icon: "trophy", limb: ECO, focuses: NATIONAL_CHAMPIONS, shared: &[
            at("growth_compact", ECO, &[], &["fra_champions", "fra_loosen"]), at("export_offensive", ECO, &[], &[]),
        ] },
        FocusArc { name: "Atom and Energy", icon: "atom", limb: ECO, focuses: ATOM_AND_ENERGY, shared: &[
            at("energy_security", ECO, &[], &["fra_new_reactors", "fra_sun"]),
        ] },
        FocusArc { name: "Work and Pensions", icon: "clock", limb: SOC, focuses: WORK_AND_PENSIONS, shared: &[
            at("social_contract", SOC, &[], &[]),
        ] },
        FocusArc { name: "Suburbs and the Republic", icon: "buildings", limb: SOC, focuses: SUBURBS_AND_THE_REPUBLIC, shared: &[
            at("open_government", STA, &[], &[]), at("civil_service", STA, &[], &[]), at("harvest_guarantee", ECO, &[], &[]),
        ] },
        FocusArc { name: "Europe", icon: "star", limb: WOR, focuses: EUROPE, shared: &[
            at("foreign_service", WOR, &[], &["fra_2", "fra_gaullist"]),
        ] },
        FocusArc { name: "Africa and the Forces", icon: "compass", limb: ARM, focuses: AFRICA_AND_THE_FORCES, shared: &[
            at("summit_circuit", WOR, &[], &[]), at("force_review", ARM, &[], &[]), at("joint_command", ARM, &["force_review"], &[]), at("listening_posts", STA, &[], &[]),
        ] },
    ],
};

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "FRA",
    motto: "An independent voice at the centre of Europe",
    limbs: ["Economic Planning", "Society and Equality", "The Republic", "Europe and Beyond", "The Armies"],
    trunk: [
        local("National Planning", "Use the planning commission to coordinate public investment with industry.", &[]),
        local("Nuclear Power Expansion", "Build on the nuclear plants that supply most of the country's electricity.", &[]),
        local("Regional Farm Protection", "Defend protected regional products and support the farmers who make them.", &[R::Group(G::Farmers, 8)]),
        local("Luxury and Rail Exports", "Promote French luxury goods, trains and engineering in foreign markets.", &[R::Factory(Good::Consumer)]),
        local("Public Ombudsman", "Strengthen the office that handles citizens' complaints against the administration.", &[]),
        local("Civil Service Schools", "Widen entry to the elite schools that train senior officials.", &[]),
        local("Thirty-Five Hour Week", "Shorten the working week to spread employment, against the objections of business.", &[R::Group(G::Labour, 8), R::Group(G::Business, -4)]),
        local("Diplomatic Service Renewal", "Modernise the foreign ministry and its worldwide network of embassies.", &[]),
        local("Paris Summits", "Host regular summits in Paris, with particular attention to North Africa.", &[R::Region("north_africa", 3)]),
        local("Sahel Signals Network", "Expand signals intelligence across the Sahara and the Sahel.", &[]),
        local("End of Conscription", "Complete the change from conscription to a volunteer army.", &[R::Law(S::VolunteerArmy)]),
        local("Force Projection Command", "Create a joint command able to deploy forces abroad within days.", &[R::Commander]),
    ],
    late: super::late::FRA,
    // Everything of its own stands in the arcs.
    own: &[],
    spirits: &[
        spirit("fra_burning_cars", "Suburban Tension", "warning", "Unemployment and poor relations with police keep tension high in many suburbs.", &[(E::PublicMood, -1)], End::Open).opening(),
        spirit("fra_startup", "Start-Up Support", "lightbulb", "Easier rules and public support attract new technology firms.", &[(E::Income, 9), (E::Research, 3)], End::Years(12)),
        spirit("fra_common_coin", "Common Currency", "coins", "Trade and travel with partner countries no longer carry exchange costs.", &[(E::Income, 9)], End::While(C::Org(OrgField::Economic))),
        spirit("fra_order", "State of Siege", "siren", "Curfews and wide police powers suppress opposition and public life.", &[(E::Covert, 12), (E::PublicMood, -2)], End::Rule),
        spirit("fra_motor", "Franco-German Partnership", "engine", "Close cooperation with Germany gives France more weight in Europe.", &[(E::InfluenceGain, 5), (E::Income, 5)], End::While(C::Friend("DEU", 40))),
        spirit("fra_terroir", "Resilient Wine Regions", "plant", "New methods protect vineyards and rural income in a warmer climate.", &[(E::Income, 7), (E::PublicMood, 1)], End::Years(15)),
        spirit("fra_free_friday", "The Free Friday", "clock", "Shorter weeks fill trains and gardens, and firms look for hands they cannot pay.", &[(E::PublicMood, 1), (E::Production, -2)], End::Years(12)).pulls(&[(Pull::Homes, 200), (Pull::Coast, 130)]),
        spirit("fra_long_week", "The Long Week", "suitcase", "More hours and more pay, and dinner is eaten later.", &[(E::Production, 2), (E::Income, 4), (E::PublicMood, -1)], End::Years(12)).pulls(&[(Pull::Heavy, 160), (Pull::Learned, 130)]),
    ],
    letters: &[
        letter("fra_strike", "General Strike in Paris", "Strikes against the labour reform have stopped trains, post and refuse collection.", &[
            ("Withdraw the disputed clause", &[R::Unrest(-8), R::Group(G::Labour, 6), R::Gain(E::Prestige, -3), R::Gain(E::Income, -5)]),
            ("Keep the reform", &[R::Gain(E::Approval, -4), R::Unrest(4), R::Gain(E::Income, 6)]),
        ]),
        letter("fra_coup", "Coup Attempt in West Africa", "A friendly president faces a coup and asks France to send several hundred soldiers.", &[
            ("Evacuate the embassy only", &[R::Region("africa", -3), R::Infamy(-3), R::Gain(E::Prestige, -4)]),
            ("Send the soldiers", &[R::Foothold("CIV", 14), R::Infamy(5), R::Toward("ZAF", -6), R::Gain(E::Cash, -10)]),
        ]),
    ],
};
