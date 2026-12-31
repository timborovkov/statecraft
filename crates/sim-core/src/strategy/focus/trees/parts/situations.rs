//! What kind of country it is. The headings of the whole plan come from here too.
use super::*;

/// The motto of a plan and the names of its five limbs, by the key of the situation.
pub(in crate::strategy::focus) fn heading(key: &str) -> Option<(&'static str, [&'static str; 5])> {
    Some(match key {
        "broken" => ("Restore the authority of the state", ["Reconstruction", "Relief", "State Authority", "Foreign Relations", "Security Forces"]),
        "oil" => ("Prepare the economy for lower oil revenue", ["Oil and Industry", "Social Provision", "Government", "Foreign Relations", "Armed Forces"]),
        "plan" => ("Complete the transition from the planned economy", ["Economic Transition", "Society", "Institutions", "Foreign Relations", "Armed Forces"]),
        "calm" => ("Maintain prosperity with an ageing population", ["Economy", "Welfare", "Institutions", "Foreign Policy", "Defence"]),
        "isle" => ("Overcome distance and small size", ["Economy", "Society", "Government", "Foreign Relations", "Coastal Defence"]),
        "inland" => ("Secure routes to foreign markets", ["Trade Routes", "Society", "Government", "Neighbour Relations", "Border Defence"]),
        "young" => ("Raise schooling, health and food production", ["Development", "Education and Health", "Government", "Foreign Relations", "Armed Forces"]),
        "middle" => ("Turn growth into broader prosperity", ["Industry", "Society", "Government", "Foreign Policy", "Armed Forces"]),
        _ => return None,
    })
}
const fn part(key: &'static str, name: &'static str, focuses: &'static [NationalFocus], spirits: &'static [Spirit], letters: &'static [FocusLetter]) -> FocusModule {
    FocusModule { key, slot: FocusSlot::Situation, name, focuses, spirits, letters }
}
pub(super) const LIST: [FocusModule; 8] = [
    part("broken", "A state fighting for its existence", &[
        focus("broken_talks", STA, "Talks with Armed Groups", "handshake", 120, "Commanders from {restive} are offered seats and pardons in exchange for a ceasefire.").all(&["open_government"]).not(&["broken_victory"])
            .gives(&[R::EndSpirit("broken_state"), R::Unrest(-10), R::Legitimacy(5), R::Group(G::Security, -8)]).lean(8),
        focus("broken_victory", STA, "Campaign for the Whole Territory", "sword", 150, "The army is enlarged to take back {restive} by force.").all(&["open_government"]).not(&["broken_talks"])
            .gives(&[R::EndSpirit("broken_state"), R::Gain(E::Army, 6), R::Unrest(7), R::Infamy(4), R::Loyalty(5)]),
        focus("broken_guns", ARM, "Disarmament and Reintegration", "gear", 130, "Fighters hand in weapons and receive training, tools or public employment.").any(&["broken_talks", "broken_victory"])
            .gives(&[R::Unrest(-8), R::Group(G::Civic, 4), R::Gain(E::Cash, -20)]).lean(10),
        focus("broken_home", SOC, "Return of Displaced Families", "house", 160, "Transport, seed and building material for families going home to {restive}.").all(&["broken_guns"])
            .gives(&[R::Gain(E::FoodCapacity, 6), R::Gain(E::PublicMood, 2), R::Gain(E::Cash, -15)]).lean(8),
        mission("broken_quiet", STA, "Order Restored", "peace", "Bring unrest below thirty-five while the country is at peace.").all(&["broken_guns"])
            .needs(&[C::Peace, C::UnrestBelow(35)]).within(1100).gives(&[R::Legitimacy(8), R::Gain(E::Income, 10)]),
        focus("broken_mandate", WOR, "A Foreign Mandate", "globe", 120, "Order did not return in time. Troops from abroad guard {capital}, and the government shares its power.").lost(&["broken_quiet"])
            .gives(&[R::Unrest(-12), R::Legitimacy(-6), R::World(3), R::Gain(E::Prestige, -5)]).lean(12),
    ], &[spirit("broken_state", "Fragmented Authority", "warning", "Armed groups collect taxes and control roads in parts of the country.", &[(E::Income, -8), (E::PublicMood, -1)], End::Open).opening()], &[]),
    part("oil", "A state that lives on oil", &[
        focus("oil_share", ECO, "Citizens' Oil Dividend", "coins", 100, "Part of the oil revenue is paid directly to every household.").all(&["growth_compact"]).not(&["oil_fund"])
            .gives(&[R::EndSpirit("oil_only"), R::Gain(E::PublicMood, 2), R::Unrest(-6), R::Gain(E::Income, -4)]).lean(2),
        focus("oil_fund", ECO, "Savings Fund Abroad", "vault", 130, "Oil money is invested abroad for the years without oil. Ministries lose a free purse.").all(&["growth_compact"]).not(&["oil_share"])
            .gives(&[R::EndSpirit("oil_only"), R::Gain(E::Income, 9), R::Gain(E::Prestige, 3), R::Loyalty(-5), R::Gain(E::Approval, -3)]).lean(6),
        focus("oil_guests", SOC, "Contracts for Foreign Workers", "users", 130, "Wages and passports of foreign workers come under state supervision.").any(&["oil_share", "oil_fund"])
            .gives(&[R::World(5), R::Group(G::Labour, 6), R::Group(G::Business, -5)]),
        focus("oil_second", ECO, "A Second Industry", "factory", 180, "Public money builds chemical works in {second}, so that fewer jobs hang on the wells.").any(&["oil_share", "oil_fund"])
            .gives(&[R::Site("chemical_works", P::Usual, 25), R::Skill(Good::Chemicals, 3), R::Group(G::Farmers, -3)]).lean(8),
        mission("oil_free", ECO, "Books That Stand Without Oil", "star", "Reach four trade agreements and a public debt below {debt_goal} percent of output.").all(&["oil_second"])
            .needs(&[C::TradePartners(4), C::DebtBelow(GOAL)]).gives(&[R::Gain(E::Income, 10), R::Gain(E::Prestige, 5)]),
        focus("oil_tax", STA, "The First Income Tax", "receipt", 150, "Citizens pay a tax for the first time in years, and ask what they get for it.").all(&["oil_second"]).needs(&[C::Finished(15)])
            .gives(&[R::Gain(E::Income, 14), R::Gain(E::Approval, -6), R::Legitimacy(4), R::Unrest(5)]),
    ], &[spirit("oil_only", "Dependence on Oil", "drop", "Public revenue follows the oil price, and other industries receive little investment.", &[(E::Production, -2)], End::Open).opening()], &[]),
    part("plan", "After the planned economy", &[
        focus("plan_sell", ECO, "Rapid Privatisation", "handshake", 110, "State firms are sold within a short period. Revenue is high, oversight is weak.").all(&["growth_compact"]).not(&["plan_slow"])
            .gives(&[R::EndSpirit("plan_rust"), R::Gain(E::Cash, 40), R::Gain(E::Income, 6), R::Group(G::Labour, -7), R::Legitimacy(-3)]).lean(4),
        focus("plan_slow", ECO, "Restructuring Before Sale", "gear", 170, "State firms are modernised and keep most of their workers before any sale.").all(&["growth_compact"]).not(&["plan_sell"])
            .gives(&[R::EndSpirit("plan_rust"), R::Factory(Good::Machinery), R::Group(G::Labour, 6), R::Gain(E::Cash, -20)]).lean(4),
        focus("plan_archive", STA, "Opening of the Secret Files", "eye", 130, "Citizens may read the files kept on them. Former officers are vetted for public posts.").all(&["open_government"])
            .gives(&[R::Legitimacy(6), R::Group(G::Civic, 6), R::Group(G::Security, -8)]),
        focus("plan_town", SOC, "Towns Built Around One Plant", "buildings", 150, "Families in {poorest} get retraining, moving grants or a new employer.").any(&["plan_sell", "plan_slow"])
            .gives(&[R::Site("@maker", P::Poorest, 20), R::Unrest(-5), R::Group(G::Labour, 4)]).lean(6),
        focus("plan_standards", WOR, "Rules of the Large Markets", "scroll", 180, "Product, competition and banking law follow those of large customers abroad.").any(&["plan_sell", "plan_slow"])
            .gives(&[R::Gain(E::Administration, 5), R::Gain(E::Income, 9), R::Gain(E::Approval, -4)]).lean(8),
        mission("plan_done", ECO, "The End of the Transition", "coins", "Reach approval of fifty-five and a public debt below sixty percent of output.").all(&["plan_standards"])
            .needs(&[C::Approval(55), C::DebtBelow(60)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 4)]),
    ], &[spirit("plan_rust", "Obsolete State Industry", "factory", "Large plants lost their guaranteed customers and work far below capacity.", &[(E::Production, -2), (E::Income, -3)], End::Open).opening()], &[]),
    part("calm", "Rich and calm", &[
        focus("calm_later", SOC, "Higher Retirement Age", "calendar", 120, "The retirement age rises in steps to limit pension costs. Unions oppose the reform.").all(&["social_contract"]).not(&["calm_newcomers"])
            .gives(&[R::EndSpirit("calm_grey"), R::Gain(E::Income, 9), R::Gain(E::Approval, -6), R::Group(G::Labour, -6)]),
        focus("calm_newcomers", SOC, "Skilled Immigration", "users_three", 120, "Work permits for care, building and engineering relieve labour shortages.").all(&["social_contract"]).not(&["calm_later"])
            .gives(&[R::EndSpirit("calm_grey"), R::Gain(E::Production, 3), R::Unrest(4), R::Group(G::Business, 5)]).lean(4),
        focus("calm_lab", ECO, "University of Applied Science", "flask", 170, "A campus in {second} works with manufacturers on new machinery.").any(&["calm_later", "calm_newcomers"])
            .gives(&[R::Factory(Good::Machinery), R::Gain(E::Research, 5), R::Gain(E::Cash, -20)]).lean(10),
        focus("calm_help", WOR, "Development Aid Commitment", "heart", 120, "A fixed share of the budget is spent on health, water and education abroad.").all(&["foreign_service"])
            .gives(&[R::Gain(E::Prestige, 6), R::World(5), R::Gain(E::Cash, -30)]).lean(4),
        focus("calm_care", SOC, "Paid Care at Home", "hand_heart", 160, "Relatives who care for the old are paid for it. The bill grows every year.").all(&["calm_lab"]).needs(&[C::Finished(16)])
            .gives(&[R::Gain(E::PublicMood, 2), R::Group(G::Labour, 4), R::Gain(E::Income, -9)]),
        mission("calm_model", STA, "A Model for Others", "star", "Reach approval of sixty and prestige of thirty.").all(&["calm_help"])
            .needs(&[C::Approval(60), C::Prestige(30)]).gives(&[R::Gain(E::InfluenceGain, 15), R::Gain(E::Prestige, 5)]),
    ], &[spirit("calm_grey", "Ageing Population", "users", "Pension and care costs rise faster than the workforce.", &[(E::Income, -4)], End::Open).opening()], &[]),
    part("isle", "Small and far from markets", &[
        focus("isle_freight", ECO, "Subsidised Freight", "boat", 120, "The state pays part of every shipment. Shops in {capital} become cheaper, the budget tighter.").all(&["growth_compact"]).not(&["isle_flags"])
            .gives(&[R::EndSpirit("isle_far"), R::Gain(E::PublicMood, 2), R::Gain(E::Approval, 4), R::Gain(E::Income, -4)]).lean(4),
        focus("isle_flags", ECO, "Flags and Company Seats for Sale", "flag", 100, "Foreign ships and firms register here for a fee. Tax offices abroad complain.").all(&["growth_compact"]).not(&["isle_freight"])
            .gives(&[R::EndSpirit("isle_far"), R::Gain(E::Income, 12), R::World(-4), R::Legitimacy(-3)]),
        focus("isle_students", SOC, "Scholarships Abroad", "student", 140, "The country is too small for every faculty. Students go abroad and promise to return.").all(&["social_contract"])
            .gives(&[R::Gain(E::Research, 4), R::Group(G::Professionals, 5), R::Gain(E::Cash, -12)]).lean(8),
        focus("isle_shared", WOR, "Shared Institutions", "users_three", 150, "A court, a university and a bank supervisor are run together with {near_name}.").any(&["isle_freight", "isle_flags"])
            .gives(&[R::Toward("@near", 8), R::Gain(E::Administration, 5), R::Gain(E::Prestige, -2)]).lean(6),
        mission("isle_voice", WOR, "One Country, One Vote", "flag", "Reach prestige of fifteen and three trade agreements.").all(&["isle_shared"])
            .needs(&[C::Prestige(15), C::TradePartners(3)]).within(2200).gives(&[R::Gain(E::Income, 8), R::Gain(E::InfluenceGain, 10)]),
        focus("isle_patron", WOR, "A Protector", "anchor", 120, "The world did not listen. A large state offers money and guards, and expects loyalty.").lost(&["isle_voice"])
            .gives(&[R::Gain(E::Cash, 40), R::Gain(E::Readiness, 6), R::Gain(E::Prestige, -5), R::Legitimacy(-3)]).lean(8),
    ], &[spirit("isle_far", "High Freight Costs", "boat", "Distance from large markets makes imports and exports expensive.", &[(E::Income, -5)], End::Open).opening()], &[]),
    part("inland", "No access to the sea", &[
        focus("inland_rail", ECO, "Railway Through {near_name}", "train", 180, "A joint railway carries exports to a port beyond the border.").all(&["growth_compact"]).not(&["inland_air"])
            .gives(&[R::EndSpirit("inland_shut"), R::Site("haulage", P::Usual, 30), R::Gain(E::Income, 8), R::Toward("@near", 6)]).lean(6),
        focus("inland_air", ECO, "Air Freight From {capital}", "airplane", 130, "Cold storage and cargo flights carry goods that are light, fresh or valuable.").all(&["growth_compact"]).not(&["inland_rail"])
            .gives(&[R::EndSpirit("inland_shut"), R::Site("airport", P::Capital, 20), R::Gain(E::Income, 5), R::Gain(E::Prestige, 3), R::Group(G::Farmers, -4)]).lean(4),
        focus("inland_water", SOC, "Headwater Management", "drop", 150, "Dams on the upper rivers. {near_name} demands a say.").all(&["social_contract"])
            .gives(&[R::Gain(E::EnergyCapacity, 6), R::Gain(E::FoodCapacity, 5), R::Toward("@near", -6)]).lean(6),
        focus("inland_transit", WOR, "One Paper at Every Border", "signature", 140, "A single customs paper replaces separate checks. Border officers lose a source of income.").any(&["inland_rail", "inland_air"])
            .gives(&[R::Law(S::OpenTrade), R::Gain(E::Income, 7), R::Group(G::CivilService, -5)]).lean(6),
        mission("inland_friends", WOR, "Two Roads to the Sea", "handshake", "Reach four trade agreements while the country is at peace.").all(&["inland_transit"])
            .needs(&[C::TradePartners(4), C::Peace]).within(2200).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 4)]),
        focus("inland_stores", WOR, "Stores for a Closed Border", "package", 120, "The second road never came. Fuel and medicine for months are kept in {capital}.").lost(&["inland_friends"])
            .gives(&[R::Reserve("fuel", 60), R::Reserve("medicines", 60), R::Gain(E::Cash, -15), R::Gain(E::Administration, 3)]).lean(8),
    ], &[spirit("inland_shut", "No Access to the Sea", "path", "Trade depends on transit through neighbouring countries.", &[(E::Income, -5)], End::Open).opening()], &[]),
    part("young", "A young and poor country", &[
        focus("young_fields", ECO, "Seed and Fertiliser", "grains", 120, "Cheap seed and fertiliser reach smallholders before the planting season.").all(&["growth_compact"]).not(&["young_lease"])
            .gives(&[R::EndSpirit("young_debt"), R::Gain(E::FoodCapacity, 9), R::Group(G::Farmers, 8), R::Gain(E::Cash, -20)]).lean(10),
        focus("young_lease", ECO, "Land Leased to Investors", "signature", 110, "Foreign firms receive long leases in exchange for advance payments. Villages lose pasture.").all(&["growth_compact"]).not(&["young_fields"])
            .gives(&[R::EndSpirit("young_debt"), R::Gain(E::Cash, 35), R::Gain(E::Income, 5), R::Group(G::Farmers, -8), R::Unrest(5)]),
        focus("young_girls", SOC, "Girls Stay in School", "student", 140, "Stipends and safe transport keep girls in class. Religious elders object.").all(&["social_contract"])
            .gives(&[R::Law(S::EqualRights), R::Gain(E::Research, 3), R::Gain(E::PublicMood, 1), R::Group(G::Faith, -6)]).lean(8),
        focus("young_teachers", SOC, "Teachers for {poorest}", "graduation", 150, "Teachers who go to the poorest province earn more than those in {capital}.").all(&["young_girls"])
            .gives(&[R::Site("school", P::Poorest, 15), R::Unrest(-4), R::Group(G::Professionals, -3)]).lean(8),
        mission("young_fed", SOC, "A Year Without Hunger", "grains", "Reach approval of fifty-five while the country is at peace.").all(&["harvest_guarantee"])
            .needs(&[C::Approval(55), C::Peace]).within(2200).gives(&[R::Gain(E::PublicMood, 2), R::Legitimacy(6)]),
        focus("young_kitchens", SOC, "School Meals From Abroad", "heart", 100, "Donors feed the children. Farmers sell less, and the government answers for both.").lost(&["young_fed"])
            .gives(&[R::Gain(E::FoodCapacity, 8), R::Gain(E::Approval, 4), R::Group(G::Farmers, -6), R::Gain(E::Prestige, -2)]).lean(10),
    ], &[spirit("young_debt", "Inherited Foreign Debt", "receipt", "Interest on old loans takes a large share of public revenue.", &[(E::Income, -5), (E::Research, -1)], End::Open).opening()], &[]),
    part("middle", "Between poor and rich", &[
        focus("mid_zone", ECO, "Export Processing Zones", "factory", 130, "Tax exemptions attract assembly plants. Labour law is applied only in part.").all(&["growth_compact"]).not(&["mid_wages"])
            .gives(&[R::EndSpirit("mid_gap"), R::Factory(Good::Consumer), R::Gain(E::Income, 7), R::Group(G::Labour, -7)]).lean(6),
        focus("mid_wages", ECO, "National Minimum Wage", "coins", 120, "A statutory minimum wage raises household incomes and labour costs.").all(&["growth_compact"]).not(&["mid_zone"])
            .gives(&[R::EndSpirit("mid_gap"), R::Gain(E::PublicMood, 2), R::Group(G::Labour, 8), R::Group(G::Business, -6)]).lean(4),
        focus("mid_hills", SOC, "Water for the Hillside Quarters", "drop", 140, "Mains water, drainage and land titles for settlements at the edge of {capital}.").all(&["social_contract"])
            .gives(&[R::Unrest(-7), R::Gain(E::Approval, 5), R::Gain(E::Cash, -25)]).lean(8),
        focus("mid_second", ECO, "A Motorway to {second}", "path", 170, "The two largest regions grow together. The others wait for their turn.").any(&["mid_zone", "mid_wages"])
            .gives(&[R::Site("haulage", P::Usual, 30), R::Gain(E::Income, 7), R::Unrest(3)]).lean(6),
        focus("mid_tax", STA, "Tax Offices With Teeth", "scales", 140, "Large fortunes are audited for the first time.").all(&["mid_hills"]).needs(&[C::Finished(14)])
            .gives(&[R::Gain(E::Income, 11), R::Legitimacy(3), R::Group(G::Business, -9)]),
        mission("mid_club", WOR, "An Emerging Economy", "star", "Reach prestige of twenty-five and four trade agreements.").all(&["mid_second"])
            .needs(&[C::Prestige(25), C::TradePartners(4)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::InfluenceGain, 15)]),
    ], &[spirit("mid_gap", "Regional Inequality", "buildings", "Incomes in the large cities have grown much faster than elsewhere.", &[(E::PublicMood, -1)], End::Open).opening()], &[]),
];
