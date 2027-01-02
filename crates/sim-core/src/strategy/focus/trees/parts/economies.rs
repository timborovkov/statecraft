//! What a country lives on. It has one or two of these, read from what it really sells and
//! where its people work.
use super::*;

const fn part(key: &'static str, name: &'static str, focuses: &'static [NationalFocus], spirits: &'static [Spirit], letters: &'static [FocusLetter]) -> FocusModule {
    FocusModule { key, slot: FocusSlot::Living, name, focuses, spirits, letters }
}
pub(super) const LIST: [FocusModule; 11] = [
    part("lives_oil", "Oil and gas", &[
        focus("lo_partners", ECO, "Open the Fields to Foreign Firms", "signature", 110, "Foreign companies drill, pay up front and take their part of the profits home.").all(&["energy_security"]).not(&["lo_national"])
            .gives(&[R::Law(S::Concessions), R::Investors("oil_field", 35), R::Site("oil_field", P::Usual, 25), R::Group(G::Labour, -5)]).lean(6),
        focus("lo_national", ECO, "The National Oil Company", "factory", 140, "Wells, prices and jobs stay in the hands of the state, together with the losses. Foreign companies sue for their contracts.").all(&["energy_security"]).not(&["lo_partners"])
            .gives(&[R::Height(Height::Energy, Holder::State), R::Law(S::StateMonopoly), R::Gain(E::Income, 5), R::Loyalty(5), R::World(-4), R::Group(G::Business, -7)]).lean(4),
        focus("lo_injection", ECO, "New Life for Old Wells", "drop", 150, "Water and gas are pressed into the fields to bring up what is left.").any(&["lo_partners", "lo_national"])
            .gives(&[R::Method("oil_field", "Water and gas injection"), R::Gain(E::Income, 5), R::Gain(E::Cash, -20)]).lean(6),
        focus("lo_flares", ECO, "Put Out the Flares", "fire", 130, "Gas that was burnt off is piped to power stations.").any(&["lo_partners", "lo_national"])
            .gives(&[R::Method("oil_field", "Gas is collected"), R::Gain(E::EnergyCapacity, 7), R::World(2), R::Group(G::Business, -4)]).lean(4),
        focus("lo_refinery", ECO, "Our Own Petrol", "gas_pump", 170, "A new refinery, so that a country with oil no longer imports petrol.").all(&["lo_injection"]).needs(&[C::Any(&[C::Height(Height::Energy, Holder::State), C::Height(Height::Energy, Holder::Loyal), C::Finished(7)])])
            .gives(&[R::Site("refinery", P::Usual, 40), R::Duty("oil", 0, 5), R::Group(G::Labour, 4)]).lean(6),
        mission("lo_cover", ECO, "Sold as Petrol", "flag_banner", "Oil is burned as petrol and not only sold as crude: fuel is {fuel_goal} percent of all exports, or refineries make {fuel_home_goal} percent of what the country uses.").all(&["lo_refinery"])
            .needs(&[C::Any(&[C::Sells("fuel", GOAL), C::Makes("fuel", GOAL)])]).gives(&[R::Gain(E::Income, 8), R::Gain(E::Prestige, 5)]),
    ], &[], &[]),
    part("lives_mines", "Mining", &[
        focus("lm_contracts", ECO, "New Contracts for {ore_name}", "signature", 120, "Mining firms must publish what they pay. Some threaten to leave.").all(&["growth_compact"])
            .gives(&[R::Gain(E::Income, 8), R::Legitimacy(4), R::Group(G::Business, -6)]).lean(8),
        focus("lm_sell", ECO, "Shares in the Pits", "briefcase", 100, "Investors abroad buy into the {ore_name} mines and bring machines.").all(&["lm_contracts"]).not(&["lm_licence"])
            .gives(&[R::Investors("@mine", 40), R::Site("@mine", P::Usual, 25), R::Unrest(4)]).lean(6),
        focus("lm_licence", ECO, "No Raw {ore_name} Without a Licence", "scales", 110, "An export duty keeps part of the {ore_name} at home, to be worked there. Buyers look elsewhere.").all(&["lm_contracts"]).not(&["lm_sell"])
            .gives(&[R::Duty("@ore", 0, 15), R::Reserve("@ore", 30), R::Gain(E::Prestige, 4), R::World(-3)]).lean(2),
        focus("lm_machines", ECO, "Machines Underground", "hard_hat", 150, "Diggers replace picks. Fewer miners die, and fewer are needed.").any(&["lm_sell", "lm_licence"])
            .gives(&[R::Method("@mine", "Mechanised mining"), R::Skill(Good::Metals, 4), R::Group(G::Labour, -7)]).lean(6),
        focus("lm_town", SOC, "The Company Town", "house", 130, "Clinics, clean water and a school for the families at the pits.").all(&["lm_contracts"])
            .gives(&[R::Site("hospital", P::Usual, 12), R::Group(G::Labour, 7), R::Unrest(-4), R::Gain(E::Income, -3), R::Letter("lm_dust", 600)]).lean(6),
        mission("lm_backbone", ECO, "Carried by {ore_name}", "flag_banner", "{ore_name} is {ore_goal} percent of all exports, or {mine_goal} thousand people work in its mines. Unrest stays below forty.").all(&["lm_machines"])
            .needs(&[C::Any(&[C::Sells("@ore", GOAL), C::Runs("@mine", GOAL)]), C::UnrestBelow(40)]).within(1800).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 4)]),
        focus("lm_after", ECO, "Life After the Mine", "leaf", 150, "The country cannot live on {ore_name} alone. Pits are closed with care and miners learn other trades.").lost(&["lm_backbone"])
            .gives(&[R::Site("@maker", P::Usual, 25), R::Gain(E::PublicMood, 1), R::Group(G::Business, -4)]).lean(10),
    ], &[], &[letter("lm_dust", "Dust at the Pits", "Doctors at the new clinic find the same illness in one miner after another. The mining firms ask them to wait.", &[
        ("Publish the report", &[R::Group(G::Labour, 6), R::Legitimacy(3), R::Gain(E::Income, -3), R::Group(G::Business, -6)]),
        ("Wait for a second study", &[R::Group(G::Business, 5), R::Group(G::Labour, -7)]),
    ])]),
    part("lives_estates", "Plantation crops", &[
        focus("le_board", ECO, "The {crop_name} Board", "scales", 120, "A state board buys the harvest at a fixed price and sells it abroad.").all(&["export_offensive"]).not(&["le_free"])
            .gives(&[R::Group(G::Farmers, 9), R::Loyalty(4), R::Reserve("@crop", 40), R::Gain(E::Income, -3)]).lean(4),
        focus("le_free", ECO, "Farmers Sell to Whom They Like", "door_open", 100, "The buying monopoly ends. Good years pay better, bad years hurt.").all(&["export_offensive"]).not(&["le_board"])
            .gives(&[R::Gain(E::Income, 9), R::Group(G::Business, 6), R::Group(G::Farmers, -5)]).lean(6),
        focus("le_tractors", ECO, "Tractors for the Estates", "tractor", 150, "Machines and fertiliser for {crop_name}. Pickers look for other work.").any(&["le_board", "le_free"])
            .gives(&[R::Method("@estate", "Tractors and fertiliser"), R::Gain(E::Production, 1), R::Group(G::Labour, -6)]).lean(4),
        focus("le_works", ECO, "Work the Harvest at Home", "factory", 160, "New factories, and a duty on the raw crop. Its growers earn less for now.").any(&["le_board", "le_free"])
            .gives(&[R::Site("@maker", P::Usual, 25), R::Duty("@crop", 0, 10), R::Group(G::Farmers, -6)]).lean(6),
        focus("le_wages", SOC, "Fair Pay for Pickers", "hand_coins", 110, "Inspectors check pay and the age of workers. Owners speak of ruin.").all(&["social_contract"])
            .gives(&[R::Group(G::Labour, 8), R::World(3), R::Unrest(-3), R::Group(G::Business, -7)]),
        mission("le_brand", ECO, "A Name on the Shelf", "star", "Customers abroad ask for {crop_name} from {land}: three trade agreements and prestige of twelve.").any(&["le_tractors", "le_works"])
            .needs(&[C::TradePartners(3), C::Prestige(12)]).within(2200).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 4)]),
        focus("le_mixed", ECO, "Something Besides {crop_name}", "grains", 140, "The world did not notice. Fields are split between {crop_name} and food.").lost(&["le_brand"])
            .gives(&[R::Site("garden_farm", P::Usual, 20), R::Gain(E::FoodCapacity, 6), R::Group(G::Business, -4)]).lean(10),
    ], &[], &[]),
    part("lives_herds", "Grain and cattle", &[
        focus("lh_silos", ECO, "Silos and Slaughterhouses", "package", 140, "Harvests keep and meat travels. Dealers who lived from shortages lose.").all(&["harvest_guarantee"])
            .gives(&[R::Site("food_works", P::Usual, 25), R::Reserve("grain", 60), R::Group(G::Business, -3)]).lean(8),
        focus("lh_large", ECO, "Large Farms", "tractor", 130, "Fields are joined and machines replace hands. Villages empty.").all(&["lh_silos"]).not(&["lh_small"])
            .gives(&[R::Method("grain_farm", "Tractors and fertiliser"), R::Gain(E::Income, 7), R::Unrest(5), R::Group(G::Farmers, -5)]).lean(4),
        focus("lh_small", SOC, "The Family Farm", "house", 130, "Credit and shared machines keep small farms alive, and food a little dearer.").all(&["lh_silos"]).not(&["lh_large"])
            .gives(&[R::Group(G::Farmers, 10), R::Gain(E::FoodCapacity, 6), R::Gain(E::Income, -4)]).lean(6),
        focus("lh_vets", SOC, "Vets on the Road", "first_aid", 110, "Herds are counted, marked and vaccinated. Sick animals are killed without discussion.").all(&["harvest_guarantee"])
            .gives(&[R::Gain(E::Income, 5), R::Gain(E::FoodCapacity, 4), R::Group(G::Farmers, -5), R::Letter("lh_fever", 700)]).lean(6),
        focus("lh_pasture", STA, "Rules for the Pasture", "map", 120, "Who may graze where, and when, is written down. Old customs become fines.").any(&["lh_large", "lh_small"])
            .gives(&[R::Unrest(-6), R::Gain(E::Administration, 3), R::Group(G::Farmers, -4)]),
        mission("lh_bread", ECO, "Meat for Foreign Tables", "grains", "The herds are trusted: meat is {meat_goal} percent of all exports, or ranches cover {meat_home_goal} percent of what the country eats.").all(&["lh_silos"])
            .needs(&[C::Any(&[C::Sells("meat", GOAL), C::Makes("meat", GOAL)])]).gives(&[R::Gain(E::PublicMood, 1), R::Gain(E::Income, 6)]),
    ], &[], &[letter("lh_fever", "Fever in the Herds", "A cattle disease has crossed the border. Buyers abroad want proof that the herds are healthy.", &[
        ("Kill and pay the owners", &[R::Gain(E::Cash, -20), R::World(3), R::Gain(E::Income, 3)]),
        ("Close the markets for a season", &[R::Group(G::Farmers, -8), R::Gain(E::FoodCapacity, -3), R::Gain(E::Administration, 2)]),
    ])]),
    part("lives_nature", "Fish and timber", &[
        focus("ln_quota", ECO, "How Much May Be Taken", "scales", 120, "Scientists set the yearly catch and cut. Crews and sawmills call them clerks.").all(&["growth_compact"]).not(&["ln_harvest"])
            .gives(&[R::World(4), R::Gain(E::Income, 5), R::Gain(E::Administration, 3), R::Group(G::Labour, -6)]).lean(6),
        focus("ln_harvest", ECO, "Take It While It Lasts", "tree", 100, "New licences for boats and logging roads. Money comes at once.").all(&["growth_compact"]).not(&["ln_quota"])
            .gives(&[R::Gain(E::Cash, 35), R::Gain(E::Income, 7), R::World(-4), R::Spirit("ln_bare")]).lean(4),
        focus("ln_sawmill", ECO, "Boards Instead of Logs", "hammer", 150, "A duty on raw timber brings joiners' workshops to {second}.").any(&["ln_quota", "ln_harvest"])
            .gives(&[R::Site("furniture_works", P::Usual, 20), R::Duty("timber", 0, 15), R::Group(G::Business, -5)]).lean(6),
        focus("ln_chainsaws", ECO, "Lorries for the Forest", "truck", 130, "Chainsaws and lorries replace axes and rafts.").any(&["ln_quota", "ln_harvest"])
            .gives(&[R::Method("logging", "Chainsaws and lorries"), R::Gain(E::Income, 4), R::Group(G::Labour, -4)]),
        focus("ln_replant", SOC, "Schools Plant Trees", "leaf", 140, "Every class looks after a piece of bare land. It pays in twenty years.").any(&["ln_sawmill", "ln_chainsaws"])
            .gives(&[R::EndSpirit("ln_bare"), R::Gain(E::PublicMood, 1), R::World(3), R::Gain(E::Cash, -12)]).lean(6),
        mission("ln_steady", ECO, "A Living That Renews Itself", "leaf", "Prestige of fifteen and unrest below thirty-five.").all(&["ln_replant"])
            .needs(&[C::Prestige(15), C::UnrestBelow(35)]).gives(&[R::Gain(E::Income, 8), R::Gain(E::FoodCapacity, 4)]),
    ], &[spirit("ln_bare", "Bare Hills, Empty Nets", "tree", "Too much was taken at once. Each year there is less to take.", &[(E::Income, -5)], End::Open)], &[]),
    part("lives_sewing", "Sewing and assembly", &[
        focus("ls_halls", ECO, "Halls Ready to Rent", "factory", 130, "Halls with power, water and a customs desk wait for sewing firms.").all(&["export_offensive"])
            .gives(&[R::Site("textile_mill", P::Usual, 25), R::Gain(E::Income, 4), R::Gain(E::Cash, -15)]).lean(8),
        focus("ls_cheap", ECO, "The Cheapest Shirt", "t_shirt", 100, "Low pay and long shifts bring the orders of the large chains.").all(&["ls_halls"]).not(&["ls_rights"])
            .gives(&[R::Law(S::OfficialUnions), R::Gain(E::Income, 11), R::Group(G::Labour, -10), R::Letter("ls_fire", 500)]).lean(4),
        focus("ls_rights", SOC, "A Seat for the Seamstresses", "users", 120, "Unions, exits and breaks. Some orders go to cheaper countries.").all(&["ls_halls"]).not(&["ls_cheap"])
            .gives(&[R::Law(S::FreeUnions), R::Group(G::Labour, 10), R::World(4), R::Gain(E::Income, -3)]).lean(6),
        focus("ls_cloth", ECO, "Our Own Cloth", "stack", 160, "Mechanised mills weave what was imported. Small tailors lose their customers.").any(&["ls_cheap", "ls_rights"])
            .gives(&[R::Method("textile_mill", "Mechanised mills"), R::Skill(Good::Consumer, 4), R::Group(G::Labour, -4)]).lean(6),
        mission("ls_quota", ECO, "When the Quotas End", "calendar", "Customers stay without protection: five trade agreements.").all(&["ls_cloth"])
            .needs(&[C::TradePartners(5)]).within(1800).gives(&[R::Gain(E::Income, 11), R::Gain(E::Prestige, 3)]),
        focus("ls_next", ECO, "From Shirts to Switches", "circuitry", 160, "The orders left. The halls are refitted for simple electrical goods.").lost(&["ls_quota"])
            .gives(&[R::Site("electrical_works", P::Usual, 25), R::Gain(E::Production, 1), R::Group(G::Labour, -4)]).lean(10),
    ], &[], &[letter("ls_fire", "Fire on the Third Floor", "A sewing hall has burned. The exits were locked. The whole country watches the pictures.", &[
        ("Close every unsafe hall", &[R::Group(G::Labour, 8), R::Legitimacy(3), R::Gain(E::Income, -9)]),
        ("Promise inspections", &[R::Group(G::Business, 5), R::Unrest(7), R::Legitimacy(-2)]),
    ])]),
    part("lives_works", "Factories for export", &[
        focus("lw_foreign", ECO, "Plants of Foreign Firms", "buildings", 120, "World brands assemble in {second}. Decisions are made elsewhere.").all(&["export_offensive"]).not(&["lw_own"])
            .gives(&[R::Investors("@maker", 25), R::Site("@maker", P::Usual, 30), R::Gain(E::Prestige, -2)]).lean(6),
        focus("lw_own", ECO, "Names of Our Own", "star", 150, "State credit backs a few national firms until they can stand alone. Small firms pay for it.").all(&["export_offensive"]).not(&["lw_foreign"])
            .gives(&[R::Law(S::NationalChampion), R::Skill(Good::Machinery, 4), R::Gain(E::Prestige, 4), R::Gain(E::Cash, -30)]).lean(4),
        focus("lw_apprentices", SOC, "Two Days School, Three Days Work", "student", 140, "Firms and schools train together. Universities get less.").any(&["lw_foreign", "lw_own"])
            .gives(&[R::Gain(E::Production, 2), R::Group(G::Labour, 5), R::Group(G::Professionals, -5)]).lean(8),
        focus("lw_lines", ECO, "Longer Assembly Lines", "gear", 160, "Large series, lower prices, dull work.").any(&["lw_foreign", "lw_own"])
            .gives(&[R::Method("@maker", "Assembly lines"), R::Gain(E::Income, 5), R::Group(G::Labour, -5)]).lean(6),
        focus("lw_lab", ECO, "From Copy to Design", "flask", 180, "Engineers draw their own products. Many designs fail.").all(&["lw_apprentices"]).needs(&[C::Finished(14)])
            .gives(&[R::Gain(E::Research, 6), R::Skill(Good::Electronics, 4), R::Gain(E::Cash, -25)]).lean(8),
        focus("lw_refused", ECO, "Parts That Do Not Arrive", "x_circle", 120, "A foreign government stops the delivery of chips and circuits. Engineers take old ones apart to see how they are made.").any(&["lw_foreign", "lw_own"]).needs(&[C::Refused(Good::Electronics)])
            .gives(&[R::Research(60), R::Skill(Good::Electronics, 3), R::Gain(E::Income, -4), R::Gain(E::Cash, -15)]).lean(14),
        mission("lw_order", ECO, "The Order Books Are Full", "package", "Four trade agreements. Machinery is {machine_tools_goal} percent of all exports, or covers {machine_tools_home_goal} percent of what the country uses.").all(&["lw_lines"])
            .needs(&[C::TradePartners(4), C::Any(&[C::Sells("machine_tools", GOAL), C::Makes("machine_tools", GOAL)])]).gives(&[R::Gain(E::Income, 10), R::Gain(E::Prestige, 5)]),
    ], &[], &[]),
    part("lives_tourism", "Tourism", &[
        focus("lt_resorts", ECO, "All Inclusive", "suitcase", 120, "Large hotels behind fences bring many guests. Little of the money leaves the gate.").all(&["export_offensive"]).not(&["lt_guesthouses"])
            .gives(&[R::Investors("shops", 15), R::Gain(E::Income, 9), R::Group(G::Civic, -6)]).lean(6),
        focus("lt_guesthouses", ECO, "Rooms in {second}", "house", 130, "Families rent rooms and cook. Fewer guests come, but they stay longer.").all(&["export_offensive"]).not(&["lt_resorts"])
            .gives(&[R::Gain(E::PublicMood, 2), R::Group(G::Labour, 5), R::Gain(E::Prestige, 3), R::Group(G::Business, -5)]).lean(6),
        focus("lt_airport", ECO, "A Longer Runway", "airplane", 150, "Direct flights land in {capital}. The people below complain about the noise.").any(&["lt_resorts", "lt_guesthouses"])
            .gives(&[R::Site("airport", P::Capital, 25), R::Gain(E::Income, 5), R::Gain(E::Approval, -3)]).lean(8),
        focus("lt_school", SOC, "The Hotel School", "graduation", 110, "Cooks, guides and managers are trained here instead of hired abroad.").any(&["lt_resorts", "lt_guesthouses"])
            .gives(&[R::Skill(Good::Services, 4), R::Group(G::Labour, 5), R::Gain(E::Cash, -10), R::Letter("lt_season", 600)]).lean(8),
        focus("lt_limits", SOC, "The Beach Belongs to Everybody", "waves", 130, "Free access to the best places and a limit on new hotels.").all(&["lt_airport"])
            .gives(&[R::Unrest(-5), R::Gain(E::Approval, 5), R::Group(G::Business, -8)]),
        mission("lt_calm", ECO, "The Place Everybody Talks About", "star", "Guests like calm: peace, unrest below twenty-five and prestige of fifteen.").all(&["lt_airport"])
            .needs(&[C::Peace, C::Prestige(15), C::UnrestBelow(25)]).gives(&[R::Gain(E::Income, 11), R::Gain(E::Prestige, 4)]),
    ], &[], &[letter("lt_season", "An Empty Season", "Bookings have halved after bad news from a country nearby. Hotels ask for help until the guests return.", &[
        ("Pay the wages for a season", &[R::Gain(E::Cash, -22), R::Group(G::Labour, 6), R::Gain(E::Approval, 2)]),
        ("Let the weak ones close", &[R::Gain(E::Income, 3), R::Group(G::Business, -5), R::Unrest(4)]),
    ])]),
    part("lives_transit", "Ports and transit", &[
        focus("lp_quays", ECO, "Room for Large Ships", "anchor", 160, "New quays for goods that belong to others. Fishermen lose their landing place.").all(&["export_offensive"])
            .gives(&[R::Site("port", P::Coast, 30), R::Gain(E::Income, 4), R::Group(G::Labour, -3)]).lean(8),
        focus("lp_lease", ECO, "Lease the Terminal", "signature", 100, "A foreign operator runs the harbour for decades and pays rent.").all(&["lp_quays"]).not(&["lp_dockers"])
            .gives(&[R::Investors("port", 45), R::Gain(E::Income, 6), R::Group(G::Labour, -8)]).lean(6),
        focus("lp_dockers", ECO, "The Dockers' Harbour", "users", 110, "The port stays public and hires more hands than it needs.").all(&["lp_quays"]).not(&["lp_lease"])
            .gives(&[R::Group(G::Labour, 9), R::Loyalty(4), R::Gain(E::Income, -3)]).lean(2),
        focus("lp_boxes", ECO, "Cranes for Containers", "package", 160, "A ship is unloaded in a day instead of a week, by a tenth of the crew.").any(&["lp_lease", "lp_dockers"])
            .gives(&[R::Method("port", "Container port"), R::Gain(E::Production, 1), R::Group(G::Labour, -6)]).lean(8),
        focus("lp_free", ECO, "The Free Zone", "storefront", 120, "Goods are sorted, packed and resold without duty. Customs officers look the other way.").all(&["lp_quays"])
            .gives(&[R::Site("trade_centre", P::Coast, 20), R::Gain(E::Income, 7), R::Legitimacy(-4), R::Letter("lp_crate", 500)]).lean(6),
        mission("lp_hub", WOR, "Where the Routes Cross", "globe", "Four trade agreements, and {near_name} is a friend.").all(&["lp_boxes"])
            .needs(&[C::TradePartners(4), C::Friend("@near", 30)]).gives(&[R::Gain(E::Income, 11), R::Gain(E::InfluenceGain, 10)]),
    ], &[], &[letter("lp_crate", "A Container Without Papers", "Customs has opened a box bound for a war zone. It is full of rifles. The owner knows people in {capital}.", &[
        ("Seize it and say so", &[R::World(4), R::Legitimacy(3), R::Loyalty(-5)]),
        ("Send it back", &[R::Loyalty(3), R::World(-3), R::Gain(E::Income, 2)]),
    ])]),
    part("lives_finance", "Banks and offices", &[
        focus("lf_secret", ECO, "Discretion", "vault", 100, "Nobody asks where a deposit comes from. Tax offices abroad do.").all(&["growth_compact"]).not(&["lf_clean"])
            .gives(&[R::Gain(E::Income, 15), R::Group(G::Business, 6), R::World(-4), R::Letter("lf_list", 600)]).lean(4),
        focus("lf_clean", ECO, "Banks With Glass Walls", "eye", 130, "Strict supervision drives some customers away and draws others.").all(&["growth_compact"]).not(&["lf_secret"])
            .gives(&[R::World(5), R::Gain(E::Administration, 5), R::Gain(E::Prestige, 4), R::Group(G::Business, -5)]).lean(6),
        focus("lf_towers", ECO, "Towers in {capital}", "buildings", 170, "A quarter of offices rises where people used to live.").any(&["lf_secret", "lf_clean"])
            .gives(&[R::Site("offices", P::Capital, 30), R::Gain(E::Income, 4), R::Unrest(4)]).lean(8),
        focus("lf_funds", ECO, "Pensions on the Exchange", "chart", 130, "Savings for old age go into shares. Bad years are felt by everybody.").all(&["lf_towers"])
            .gives(&[R::Law(S::PensionAccounts), R::Gain(E::Income, 8), R::Group(G::Labour, -6)]),
        focus("lf_guard", STA, "A Bank Supervisor With Keys", "key", 120, "Inspectors may enter any bank without notice.").all(&["lf_towers"])
            .gives(&[R::Gain(E::Administration, 5), R::Legitimacy(4), R::Group(G::Business, -7)]).lean(6),
        mission("lf_trust", ECO, "Trusted With Other People's Money", "seal", "Public debt below sixty percent of output and prestige of twenty-five.").all(&["lf_towers"])
            .needs(&[C::DebtBelow(60), C::Prestige(25)]).gives(&[R::Gain(E::Income, 11), R::Gain(E::InfluenceGain, 10)]),
    ], &[], &[letter("lf_list", "A List of Names", "A clerk has copied the names of foreign customers and offers them to newspapers. Two governments ask for help.", &[
        ("Hand over the names", &[R::World(4), R::Gain(E::Income, -8), R::Group(G::Business, -8)]),
        ("Protect the customers", &[R::Gain(E::Income, 6), R::World(-3), R::Gain(E::Prestige, -2)]),
    ])]),
    part("lives_sent", "Money from abroad", &[
        focus("lr_cheap", SOC, "Cheap Money Orders", "envelope", 90, "Post offices send money home for a small fee. Private dealers lose their trade.").all(&["social_contract"])
            .gives(&[R::Gain(E::Income, 6), R::Gain(E::PublicMood, 1), R::Group(G::Business, -4)]).lean(10),
        focus("lr_export", SOC, "Contracts for Going Abroad", "airplane", 110, "The state trains nurses and builders for other countries. {poorest} loses its young people.").all(&["lr_cheap"]).not(&["lr_return"])
            .gives(&[R::Gain(E::Income, 10), R::Unrest(-4), R::Group(G::Professionals, -7), R::Gain(E::Research, -1)]).lean(6),
        focus("lr_return", SOC, "Come Home", "house", 140, "Land, credit and posts wait for those who return. Those who stayed ask what they get.").all(&["lr_cheap"]).not(&["lr_export"])
            .gives(&[R::Gain(E::Research, 4), R::Group(G::Professionals, 7), R::Gain(E::Cash, -20), R::Gain(E::Approval, -3)]).lean(4),
        focus("lr_projects", ECO, "One From Them, One From Us", "hammer", 140, "For every sum that emigrants give to their village, the state adds the same.").any(&["lr_export", "lr_return"])
            .gives(&[R::Site("school", P::Poorest, 15), R::Unrest(-3), R::Gain(E::Cash, -12)]).lean(8),
        focus("lr_vote", STA, "A Vote From Far Away", "flag", 110, "Citizens abroad get their own seats in the assembly. They owe the government nothing.").all(&["lr_projects"])
            .gives(&[R::Legitimacy(6), R::World(3), R::Loyalty(-6)]),
        mission("lr_own", ECO, "Work at Home", "star", "Approval of fifty and four trade agreements.").all(&["lr_projects"])
            .needs(&[C::Approval(50), C::TradePartners(4)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 5)]),
    ], &[], &[]),
];
