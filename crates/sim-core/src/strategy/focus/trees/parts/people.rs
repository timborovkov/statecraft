//! What stands out about the people of a country: their age, their schooling, their work, where
//! they come from and how they are spread. It starts as a burden that a first choice lifts.
use super::*;

const fn part(key: &'static str, name: &'static str, focuses: &'static [NationalFocus], spirits: &'static [Spirit]) -> FocusModule {
    FocusModule { key, slot: FocusSlot::People, name, focuses, spirits, letters: &[] }
}
pub(super) const LIST: [FocusModule; 7] = [
    part("folk_young", "Children everywhere", &[
        focus("fy_spacing", SOC, "Talk About Family Size", "megaphone", 120, "Nurses visit wives and radio plays are written for husbands. Preachers answer on their own day.").all(&["social_contract"]).not(&["fy_classrooms"])
            .gives(&[R::EndSpirit("fy_shifts"), R::Gain(E::Income, 4), R::Gain(E::PublicMood, 1), R::Group(G::Faith, -9)]).lean(4),
        focus("fy_classrooms", SOC, "A Classroom a Day", "graduation", 150, "Every working day a classroom opens somewhere. No other ministry gets what it asks for.").all(&["social_contract"]).not(&["fy_spacing"])
            .gives(&[R::EndSpirit("fy_shifts"), R::Site("school", P::Poorest, 20), R::Gain(E::Research, 4), R::Group(G::Professionals, 5), R::Gain(E::Cash, -20)]).lean(8),
        focus("fy_bench", ECO, "A Year at the Workbench", "wrench", 130, "School leavers get a year in a workshop and a small wage. Masters complain about ten thumbs each.").any(&["fy_spacing", "fy_classrooms"])
            .gives(&[R::Gain(E::Production, 2), R::Unrest(-4), R::Group(G::Business, -5)]).lean(8),
        focus("fy_square", STA, "Friday Evening on the Square", "music", 100, "The young may gather, sing and complain in {capital}. The police write down the songs.").all(&["open_government"])
            .gives(&[R::Legitimacy(5), R::Group(G::Civic, 6), R::Group(G::Security, -5), R::Unrest(3)]).lean(4),
        mission("fy_first", ECO, "A First Job for the Large Class", "briefcase", "Approval of forty-five, unrest below thirty, and at most {idle_goal} percent looking for work.").all(&["fy_bench"])
            .needs(&[C::Approval(45), C::UnrestBelow(30), C::FolkBelow(FocusFolk::Idle, GOAL)]).within(2500).gives(&[R::Gain(E::Production, 2), R::Gain(E::Income, 7)]),
        focus("fy_overseas", WOR, "Contracts Overseas", "suitcase", 110, "Recruiters from richer countries hold interviews in {capital}. Families count on the money.").lost(&["fy_first"])
            .gives(&[R::Gain(E::Income, 9), R::Unrest(-5), R::Gain(E::Research, -2), R::Gain(E::Prestige, -3)]).lean(6),
    ], &[spirit("fy_shifts", "School in Three Shifts", "student", "One class leaves the bench and the next sits down. Every year they are larger.", &[(E::Income, -4)], End::Open).opening()]),
    part("folk_old", "Fewer every year", &[
        focus("fo_cradle", SOC, "Money for Every Child", "heart", 130, "Parents receive an allowance from the first day. The childless pay and say so.").all(&["social_contract"]).not(&["fo_machines"])
            .gives(&[R::EndSpirit("fo_villages"), R::Gain(E::PublicMood, 2), R::Gain(E::Income, -5), R::Gain(E::Cash, -12), R::Time(12)]).lean(6),
        focus("fo_machines", ECO, "Machines for Missing Hands", "robot", 140, "Whatever nobody is left to do, a machine learns. Unions count the posts that will not return.").all(&["growth_compact"]).not(&["fo_cradle"])
            .gives(&[R::EndSpirit("fo_villages"), R::Gain(E::Production, 3), R::Group(G::Labour, -8), R::Gain(E::Cash, -15), R::Time(12)]).lean(6),
        focus("fo_merge", STA, "Three Districts Become One", "arrows_merge", 120, "{poorest} loses two town halls and keeps one hospital. The old signs disappear and come back at night.").any(&["fo_cradle", "fo_machines"])
            .gives(&[R::Gain(E::Administration, 5), R::Gain(E::Income, 5), R::Gain(E::Approval, -5)]).lean(4),
        focus("fo_council", STA, "A Seat for the Young", "users_three", 110, "Half of all voters are past fifty. A council of the young may delay their laws by a month.").all(&["open_government"]).needs(&[C::Any(&[C::Lost(1), C::Finished(9)])])
            .gives(&[R::Legitimacy(5), R::Group(G::Civic, 4), R::Gain(E::Administration, -3)]).lean(4),
        mission("fo_swings", SOC, "The Swings Are in Use Again", "smiley", "Approval of fifty-five, unrest below twenty, and at most three percent of output lost to the population clock.").all(&["fo_merge"])
            .needs(&[C::Approval(55), C::UnrestBelow(20), C::LostBelow(3)]).within(2500).gives(&[R::Gain(E::PublicMood, 1), R::Gain(E::Income, 7)]),
        focus("fo_ward", SOC, "A Ward Instead of a School", "first_aid", 130, "The children did not come. The empty school of {poorest} becomes a hospital for their grandparents.").lost(&["fo_swings"])
            .gives(&[R::Site("hospital", P::Poorest, 15), R::Gain(E::Approval, 4), R::Gain(E::Income, -4)]).lean(8),
    ], &[spirit("fo_villages", "Lights Out in the Villages", "house", "Schools close for want of children, then the shop, then the bus.", &[(E::Income, -4)], End::Open).opening()]),
    part("folk_foreign", "A country of newcomers", &[
        focus("ff_papers", STA, "Papers After Ten Years", "signature", 130, "Whoever has worked here for ten years may stay for good. Old families fear for their country.").all(&["social_contract"]).not(&["ff_contract"])
            .gives(&[R::EndSpirit("ff_apart"), R::Gain(E::Production, 2), R::World(3), R::Group(G::Faith, -9)]).lean(4),
        focus("ff_contract", STA, "Two Years, Then Home", "calendar", 100, "Nobody brings a family, and nobody stays. Employers like it, and the governments abroad do not.").all(&["social_contract"]).not(&["ff_papers"])
            .gives(&[R::EndSpirit("ff_apart"), R::Law(S::GuestWorkers), R::Gain(E::Income, 9), R::World(-4), R::Unrest(4)]).lean(4),
        focus("ff_wages", ECO, "Wages Through the Bank", "receipt", 110, "Pay goes to an account and no longer through the hands of a foreman. Many foremen object.").any(&["ff_papers", "ff_contract"])
            .gives(&[R::World(3), R::Group(G::Labour, 6), R::Gain(E::PublicMood, 1), R::Group(G::Business, -7)]).lean(6),
        focus("ff_desks", STA, "Citizens First at the Desks", "briefcase", 120, "Every office must hire a share of citizens. Some of the new colleagues are seldom seen.").all(&["civil_service"])
            .gives(&[R::Gain(E::Approval, 6), R::Loyalty(4), R::Gain(E::Production, -1), R::Group(G::Business, -4)]).lean(4),
        mission("ff_street", SOC, "One Street for Everybody", "handshake", "Approval of fifty-five and unrest below twenty.").all(&["ff_wages"])
            .needs(&[C::Approval(55), C::UnrestBelow(20)]).within(2500).gives(&[R::Gain(E::Production, 2), R::Gain(E::Prestige, 5)]),
        focus("ff_gates", ARM, "Gates Around the Quarters", "barricade", 90, "Those who build the towers live behind a fence now. Buses fetch them before sunrise.").lost(&["ff_street"])
            .gives(&[R::Unrest(-8), R::Gain(E::Readiness, 3), R::World(-5), R::Group(G::Labour, -5)]).lean(4),
    ], &[spirit("ff_apart", "Two Peoples in One City", "users", "Those who came to work and those who were born here meet only at the till.", &[(E::InfluenceGain, -6), (E::Income, -2)], End::Open).opening()]),
    part("folk_idle", "Too little work", &[
        focus("fi_shovels", ECO, "Brooms and Shovels", "hammer", 120, "Whoever asks gets a tool, a vest and a small wage. The roads have seldom been so clean.").all(&["growth_compact"]).not(&["fi_doors"])
            .gives(&[R::EndSpirit("fi_corner"), R::Unrest(-8), R::Gain(E::Approval, 4), R::Gain(E::Cash, -30)]).lean(6),
        focus("fi_doors", ECO, "Easy to Hire, Easy to Dismiss", "door_open", 110, "A dismissal needs one page instead of a judge. Owners hire, and unions march.").all(&["growth_compact"]).not(&["fi_shovels"])
            .gives(&[R::EndSpirit("fi_corner"), R::Gain(E::Production, 3), R::Group(G::Business, 5), R::Group(G::Labour, -10), R::Street(9)]).lean(6),
        focus("fi_loans", ECO, "A First Loan", "hand_coins", 120, "Small loans buy a stall, a van or a sewing machine. A third of the money will not come back.").any(&["fi_shovels", "fi_doors"])
            .gives(&[R::Gain(E::Production, 1), R::Gain(E::Income, 5), R::Gain(E::Cash, -20)]).lean(8),
        focus("fi_desk", STA, "A Desk That Knows the Vacancies", "magnifying_glass_plus", 110, "Every firm has to report free posts. Cousins lose their advantage.").all(&["civil_service"])
            .gives(&[R::Gain(E::Administration, 3), R::Legitimacy(4), R::Group(G::Business, -5)]).lean(6),
        mission("fi_queue", ECO, "A Shorter Queue", "users", "At most {idle_goal} percent are still looking for work.").all(&["fi_loans"])
            .needs(&[C::FolkBelow(FocusFolk::Idle, GOAL)]).within(2500).gives(&[R::Gain(E::Production, 2), R::Gain(E::PublicMood, 1), R::Gain(E::Income, 5)]),
        focus("fi_buses", WOR, "The Sunday Bus Abroad", "truck", 100, "The queue here did not get shorter, so it moves. Buses leave {capital} full and return empty.").lost(&["fi_queue"])
            .gives(&[R::Gain(E::Income, 8), R::Unrest(-5), R::Gain(E::Prestige, -4), R::Gain(E::Research, -1)]).lean(6),
    ], &[spirit("fi_corner", "Waiting at the Corner", "users", "A van comes at dawn and takes five. Fifty had come.", &[(E::PublicMood, -1), (E::Production, -1)], End::Open).opening()]),
    part("folk_fields", "A people of the fields", &[
        focus("fa_together", ECO, "Buy Together, Sell Together", "hand_heart", 130, "Villages share a scale, a lorry and a price. The traders of {capital} lose a margin.").all(&["harvest_guarantee"]).not(&["fa_large"])
            .gives(&[R::EndSpirit("fa_hoe"), R::Gain(E::FoodCapacity, 5), R::Group(G::Farmers, 7), R::Group(G::Business, -7)]).lean(8),
        focus("fa_large", ECO, "One Large Field From Twenty", "tractor", 120, "Small plots are joined and rented out. Those who sold look for work in {capital}.").all(&["harvest_guarantee"]).not(&["fa_together"])
            .gives(&[R::EndSpirit("fa_hoe"), R::Gain(E::FoodCapacity, 9), R::Gain(E::Income, 5), R::Group(G::Farmers, -9), R::Unrest(5)]).lean(6),
        focus("fa_mill", ECO, "A Mill Where It Grows", "factory", 140, "The harvest of {poorest} is ground and packed there. Mill owners elsewhere call it unfair.").any(&["fa_together", "fa_large"])
            .gives(&[R::Site("food_works", P::Poorest, 20), R::Unrest(-3), R::Group(G::Business, -4)]).lean(8),
        focus("fa_mast", SOC, "One Telephone per Village", "broadcast", 120, "Prices, weather and news from the children reach {poorest} on the same day. So do complaints.").all(&["social_contract"])
            .gives(&[R::Gain(E::Administration, 3), R::Gain(E::Income, 4), R::Unrest(3), R::Gain(E::Cash, -10)]).lean(6),
        mission("fa_market", ECO, "More Than a Hoe", "storefront", "At most {fields_goal} percent of all who work are still in the fields, or {taught_goal} percent of grown-ups have finished school.").all(&["fa_mill"])
            .needs(&[C::Any(&[C::FolkBelow(FocusFolk::Fields, GOAL), C::Folk(FocusFolk::Taught, GOAL)])]).within(2900).gives(&[R::Gain(E::Production, 2), R::Gain(E::Income, 7)]),
        focus("fa_stay", SOC, "Nobody Has to Leave", "tree", 130, "The towns had no room. Villages get wells, a clinic and a road, and life goes on as before.").lost(&["fa_market"])
            .gives(&[R::Gain(E::PublicMood, 1), R::Unrest(-5), R::Gain(E::Cash, -22)]).lean(10),
    ], &[spirit("fa_hoe", "One Hoe per Family", "plant", "Most families eat what they grow and have little left to sell.", &[(E::Production, -1), (E::Income, -3)], End::Open).opening()]),
    part("folk_school", "Unfinished schooling", &[
        focus("fs_evening", SOC, "Evening School for Parents", "book", 130, "After work grown-ups sit on benches made for children. Employers would like them rested.").all(&["social_contract"]).not(&["fs_trade"])
            .gives(&[R::EndSpirit("fs_reader"), R::Gain(E::Research, 3), R::Group(G::Civic, 5), R::Gain(E::Cash, -18), R::Group(G::Business, -4)]).lean(6),
        focus("fs_trade", ECO, "A Trade Instead of a Diploma", "wrench", 120, "Six months for one skill and nothing else. Teachers warn of people who can do only one thing.").all(&["growth_compact"]).not(&["fs_evening"])
            .gives(&[R::EndSpirit("fs_reader"), R::Gain(E::Production, 3), R::Group(G::Professionals, -7), R::Gain(E::Cash, -8)]).lean(6),
        focus("fs_longer", SOC, "Two More Years of School", "student", 140, "Children stay until sixteen. Fields and workshops lose small hands, and some fathers complain.").any(&["fs_evening", "fs_trade"])
            .gives(&[R::Gain(E::Research, 4), R::Gain(E::Income, -3), R::Group(G::Farmers, -5)]).lean(6),
        focus("fs_forms", STA, "Forms That Anyone Can Read", "file_text", 100, "One page, large letters, no Latin. Those who used to fill them in for a fee protest.").all(&["civil_service"])
            .gives(&[R::Gain(E::Administration, 3), R::Legitimacy(4), R::Group(G::CivilService, -6)]).lean(6),
        mission("fs_letter", SOC, "Reading Their Own Letters", "envelope", "At least {taught_goal} percent of grown-ups have finished school.").all(&["fs_longer"])
            .needs(&[C::Folk(FocusFolk::Taught, GOAL)]).within(2900).gives(&[R::Gain(E::Research, 3), R::Gain(E::Income, 7)]),
        focus("fs_radio", SOC, "School by Radio", "speaker", 100, "Lessons go out at six in the morning. Nobody knows how many listen.").lost(&["fs_letter"])
            .gives(&[R::Gain(E::Research, 2), R::Gain(E::Approval, 4), R::Gain(E::Cash, -12)]).lean(8),
    ], &[spirit("fs_reader", "One Reader per Family", "book", "Letters, contracts and medicine labels are read aloud by whoever stayed at school longest.", &[(E::Research, -2)], End::Open).opening()]),
    part("folk_city", "One city holds everything", &[
        focus("fc_rails", ECO, "Rails Under {capital}", "train", 170, "Tunnels take years, and shops above them lose their customers. Then the first train arrives.").all(&["growth_compact"]).not(&["fc_toll"])
            .gives(&[R::EndSpirit("fc_rush"), R::Site("haulage", P::Capital, 20), R::Gain(E::PublicMood, 2), R::Gain(E::Cash, -25)]).lean(6),
        focus("fc_toll", ECO, "Pay to Drive In", "coins", 100, "Every car in the centre of {capital} costs a fee. The streets empty, and so do the tills of the grocers.").all(&["growth_compact"]).not(&["fc_rails"])
            .gives(&[R::EndSpirit("fc_rush"), R::Gain(E::Income, 9), R::Gain(E::Approval, -5), R::Group(G::Business, -4)]).lean(6),
        focus("fc_height", ECO, "Ten More Floors", "buildings", 130, "Houses in {capital} may be twice as high. Whoever lives behind them loses the sun.").any(&["fc_rails", "fc_toll"])
            .gives(&[R::Gain(E::Production, 2), R::Group(G::Business, 5), R::Group(G::Civic, -7)]).lean(6),
        focus("fc_flats", SOC, "Flats at Cost Price", "house", 140, "Teachers and nurses rent from the city, at what the walls cost. Landlords speak of ruin.").all(&["social_contract"])
            .gives(&[R::Law(S::PublicHousing), R::Gain(E::PublicMood, 1), R::Group(G::Business, -7)]).lean(6),
        mission("fc_home", SOC, "Home Before Dark", "smiley", "Approval of fifty-five and unrest below twenty.").all(&["fc_height"])
            .needs(&[C::Approval(55), C::UnrestBelow(20)]).within(2500).gives(&[R::Gain(E::Income, 8), R::Gain(E::Prestige, 4)]),
        focus("fc_quarters", STA, "Every Quarter Its Own Mayor", "map_pin", 120, "City hall did not solve it. The quarters of {capital} decide for themselves, seldom the same way.").lost(&["fc_home"])
            .gives(&[R::Legitimacy(6), R::Unrest(-4), R::Gain(E::Administration, -4)]).lean(8),
    ], &[spirit("fc_rush", "Rush Hour All Day", "car", "Government, port, bank and hospital share the same six streets.", &[(E::Income, -4)], End::Open).opening()]),
];
