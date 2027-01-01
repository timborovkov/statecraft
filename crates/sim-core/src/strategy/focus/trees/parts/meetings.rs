//! What opens only where two parts of a plan meet.
use super::*;

const fn meet(of: [&'static str; 2], focuses: &'static [NationalFocus]) -> FocusCrossing {
    FocusCrossing { of, focuses }
}
pub(super) const LIST: [FocusCrossing; 41] = [
    meet(["lives_oil", "trouble_leave"], &[focus("x_oil_leave", STA, "Sharing the Oil Money", "coins", 130, "{restive} keeps a fixed part of the oil revenue. The other regions want the same.").all(&["tl_road", "lo_injection"])
        .gives(&[R::Unrest(-10), R::Legitimacy(5), R::Gain(E::Income, -9)]).lean(10)]),
    meet(["lives_mines", "trouble_leave"], &[focus("x_mine_leave", ECO, "Local Hands for the Pits", "hard_hat", 120, "Jobs in the {ore_name} mines go to people from {restive} first. Firms lose their choice.").all(&["tl_road", "lm_contracts"])
        .gives(&[R::Unrest(-8), R::Group(G::Labour, 5), R::Group(G::Business, -6)]).lean(8)]),
    meet(["lives_mines", "trouble_debt"], &[focus("x_mine_debt", ECO, "{ore_name} Promised in Advance", "signature", 90, "Ten years of {ore_name} are sold today. The next government will find an empty shelf.").all(&["lm_contracts"]).any(&["td_programme", "td_alone"])
        .gives(&[R::Gain(E::Cash, 60), R::Gain(E::Income, -6), R::Gain(E::Prestige, -3)])]),
    meet(["lives_estates", "trouble_weather"], &[focus("x_crop_weather", ECO, "{crop_name} for Dry Years", "leaf", 150, "Hardier plants and shade trees. Yields fall in good years.").any(&["te_wells", "te_move"])
        .gives(&[R::Gain(E::FoodCapacity, 6), R::Gain(E::Income, 5), R::Group(G::Farmers, -4)]).lean(8)]),
    meet(["lives_estates", "trouble_leave"], &[focus("x_crop_leave", STA, "Who Owns the {crop_name} Land", "map", 140, "Titles in {restive} are checked back to the grandparents. Not everybody can prove what everybody knows.").any(&["le_tractors", "le_works"])
        .gives(&[R::Law(S::LandReform), R::Unrest(-7), R::Group(G::Business, -7)]).lean(6)]),
    meet(["lives_estates", "trouble_war"], &[focus("x_crop_war", SOC, "Plots for Former Fighters", "tractor", 130, "A field, a hoe and seed for {crop_name} in exchange for a rifle. Those who never fought get nothing.").any(&["tw_truth", "tw_silence"])
        .gives(&[R::Unrest(-8), R::Gain(E::Income, 4), R::Legitimacy(-3)]).lean(10)]),
    meet(["lives_estates", "trouble_debt"], &[focus("x_crop_debt", ECO, "The Harvest as Security", "receipt", 100, "Banks lend against next year's {crop_name}. If the price falls, they own the fields.").any(&["le_board", "le_free"])
        .gives(&[R::Gain(E::Cash, 40), R::Investors("@estate", 20), R::Group(G::Farmers, -7)]).lean(4)]),
    meet(["lives_estates", "trouble_fever"], &[focus("x_crop_fever", SOC, "Clinics on the Estates", "first_aid", 120, "Owners must test and treat their pickers. They call it a tax on {crop_name}.").all(&["tf_speak"])
        .gives(&[R::Gain(E::Production, 1), R::Group(G::Labour, 6), R::Group(G::Business, -6)]).lean(8)]),
    meet(["lives_mines", "trouble_fever"], &[focus("x_mine_fever", SOC, "Family Housing Instead of Hostels", "house", 150, "Miners may live with their families. The sickness spreads more slowly, and the pits earn less.").all(&["tf_speak", "lm_contracts"])
        .gives(&[R::Gain(E::PublicMood, 1), R::Group(G::Labour, 7), R::Group(G::Business, -6)]).lean(8)]),
    meet(["lives_tourism", "trouble_weather"], &[focus("x_guests_weather", ECO, "Hotels Behind the Dunes", "waves", 140, "Nothing new may be built within sight of the water. Sand comes back, some owners do not.").any(&["te_wells", "te_move"])
        .gives(&[R::Gain(E::PublicMood, 1), R::Gain(E::Income, 5), R::Group(G::Business, -7)]).lean(6)]),
    meet(["lives_tourism", "trouble_debt"], &[focus("x_guests_debt", ECO, "A Tax on Every Bed", "receipt", 80, "Each night costs the guest a little more, and the money goes to the lenders.").any(&["lt_resorts", "lt_guesthouses"])
        .gives(&[R::Gain(E::Income, 9), R::Group(G::Business, -7)]).lean(8)]),
    meet(["lives_tourism", "trouble_rival"], &[focus("x_guests_rival", WOR, "Guests From the Other Side", "suitcase", 120, "Visitors from {next_name} may come without a visa. Border guards count everybody twice.").any(&["lt_resorts", "lt_guesthouses"])
        .gives(&[R::Toward("@next", 9), R::Gain(E::Income, 5), R::Gain(E::Readiness, -5)]).lean(4)]),
    meet(["lives_sent", "trouble_war"], &[focus("x_sent_war", SOC, "Letters to Those Who Fled", "envelope", 110, "The government writes to its refugees: the house is standing, and nobody will ask. Some were told otherwise.").all(&["lr_cheap"])
        .gives(&[R::Gain(E::Research, 3), R::World(4), R::Unrest(4)]).lean(6)]),
    meet(["lives_sent", "trouble_leave"], &[focus("x_sent_leave", WOR, "Money for the Cause", "hand_coins", 110, "Emigrants from {restive} pay for more than schools. Friendly governments are asked to look into it.").all(&["lr_cheap"])
        .gives(&[R::Gain(E::Covert, 6), R::Unrest(-5), R::Gain(E::Income, -4), R::Group(G::Civic, -4)])]),
    meet(["lives_sewing", "rule_young"], &[focus("x_sewing_young", SOC, "The First Legal Strike", "fist", 100, "Seamstresses stop work, and the police stay in their cars. Orders are late.").all(&["ls_halls"])
        .gives(&[R::Legitimacy(5), R::Group(G::Labour, 7), R::Gain(E::Income, -3), R::Group(G::Business, -5)]).lean(4)]),
    meet(["lives_sewing", "rule_party"], &[focus("x_sewing_party", STA, "The Factory Committee", "users_three", 110, "The leadership opens an office in every foreign plant. Foreign managers smile politely.").all(&["ls_halls"])
        .gives(&[R::Loyalty(7), R::Group(G::Labour, 3), R::Group(G::Business, -6)]).lean(6)]),
    meet(["lives_works", "rule_young"], &[focus("x_works_young", STA, "Tycoons at the Cabinet Door", "briefcase", 120, "Factory owners may no longer hold a ministry. Several had been useful.").any(&["lw_foreign", "lw_own"])
        .gives(&[R::Legitimacy(7), R::Group(G::Business, -8), R::Group(G::Civic, 5)]).lean(6)]),
    meet(["lives_works", "rule_settled"], &[focus("x_works_settled", ECO, "Shares for the Staff", "pie", 130, "Workers receive a part of the profits instead of a rise. Unions are suspicious, owners too.").any(&["lw_foreign", "lw_own"])
        .gives(&[R::Gain(E::PublicMood, 1), R::Group(G::Labour, 5), R::Group(G::Business, -6)]).lean(6)]),
    meet(["lives_oil", "rule_crown"], &[focus("x_oil_crown", STA, "The Crown's Own Account", "vault", 110, "The purse of the ruling family is separated from that of the state, at least on paper.").any(&["lo_partners", "lo_national"])
        .gives(&[R::Legitimacy(8), R::Gain(E::Income, 4), R::Loyalty(-8)]).lean(2)]),
    meet(["lives_oil", "rule_strong"], &[focus("x_oil_strong", STA, "Wells for Loyal Generals", "medal", 90, "Each commander receives a small field. The treasury receives a letter of thanks.").any(&["lo_partners", "lo_national"])
        .gives(&[R::Height(Height::Energy, Holder::Loyal), R::Loyalty(8), R::Group(G::Security, 6), R::Legitimacy(-5)]).lean(4)]),
    meet(["lives_mines", "rule_strong"], &[focus("x_mine_strong", STA, "The Leader's Cousin Owns a Mine", "crown", 80, "A licence for {ore_name} changes hands at a family dinner.").all(&["lm_contracts"])
        .gives(&[R::Loyalty(9), R::Gain(E::Cash, 15), R::Legitimacy(-6), R::Group(G::Business, -4)]).lean(2)]),
    meet(["lives_estates", "rule_strong"], &[focus("x_crop_strong", ECO, "The Great Green Campaign", "megaphone", 100, "The leader is photographed with a hoe, and every office plants {crop_name}. The work at the desks waits.").any(&["le_board", "le_free"])
        .gives(&[R::Gain(E::FoodCapacity, 5), R::Loyalty(5), R::Gain(E::Administration, -4)]).lean(6)]),
    meet(["lives_nature", "west_europe"], &[focus("x_nature_west", WOR, "The Quota Quarrel", "boat", 110, "How much may be taken is haggled over all night with {near_name}. Everybody goes home angry, with a paper.").any(&["ln_quota", "ln_harvest"])
        .gives(&[R::Gain(E::FoodCapacity, 6), R::Gain(E::Income, 5), R::Toward("@near", -7)]).lean(4)]),
    meet(["lives_nature", "south_central_africa"], &[focus("x_nature_sca", WOR, "Stamped Timber Only", "seal", 130, "Every log gets a stamp. Officials who sold unstamped ones look for new work.").any(&["ln_quota", "ln_harvest"])
        .gives(&[R::World(6), R::Gain(E::Income, 4), R::Group(G::CivilService, -6)]).lean(4)]),
    meet(["lives_nature", "monsoon"], &[focus("x_nature_monsoon", ECO, "Shrimp Ponds or Mangroves", "drop", 120, "Mangroves are replanted along rivers and coast. Pond owners lose their land.").any(&["ln_quota", "ln_harvest"])
        .gives(&[R::Gain(E::PublicMood, 1), R::World(4), R::Group(G::Business, -6)]).lean(4)]),
    meet(["lives_finance", "trouble_weather"], &[focus("x_finance_weather", ECO, "Insurance Against the Sky", "shield_chevron", 130, "A fund pays within days after storm, flood or drought. Premiums are due every year.").all(&["lf_towers"])
        .gives(&[R::Gain(E::Administration, 4), R::Gain(E::PublicMood, 1), R::Gain(E::Cash, -22)]).lean(6)]),
    meet(["lives_works", "trouble_weather"], &[focus("x_works_weather", ECO, "Clean Chimneys", "wind", 140, "Filters on every stack. The air clears, and two old plants close.").any(&["lw_foreign", "lw_own"])
        .gives(&[R::Law(S::CleanAir), R::Gain(E::PublicMood, 1), R::Group(G::Labour, -5)]).lean(4)]),
    meet(["lives_works", "trouble_leave"], &[focus("x_works_leave", ECO, "A Plant in {restive}", "factory", 140, "The next factory rises there, and nowhere else. Managers would have chosen {capital}.").any(&["lw_foreign", "lw_own"])
        .gives(&[R::Site("@maker", P::Restive, 25), R::Unrest(-6), R::Group(G::Business, -4)]).lean(8)]),
    meet(["lives_herds", "trouble_weather"], &[focus("x_herds_weather", SOC, "Fewer, Better Animals", "tree", 120, "Herders are paid to sell part of their herd before the dry season. A small herd is a small name.").all(&["lh_vets"])
        .gives(&[R::Gain(E::FoodCapacity, 6), R::Gain(E::Income, 4), R::Group(G::Farmers, -6)]).lean(6)]),
    meet(["lives_herds", "trouble_leave"], &[focus("x_herds_leave", STA, "Tracks for the Herds", "map_pin", 120, "In {restive} herders and farmers agree on tracks, marked with stones. The first stones are moved at night.").all(&["lh_silos"])
        .gives(&[R::Unrest(-7), R::Gain(E::Administration, 2), R::Group(G::Farmers, -5)]).lean(6)]),
    meet(["lives_transit", "trouble_leave"], &[focus("x_transit_leave", ECO, "A Customs Post With Two Flags", "flag", 110, "{restive} keeps a part of the duties from its own crossing. {capital} counts along.").all(&["lp_quays"])
        .gives(&[R::Unrest(-7), R::Legitimacy(3), R::Loyalty(-5)]).lean(4)]),
    meet(["lives_transit", "trouble_rival"], &[focus("x_transit_rival", ARM, "Guns Above the Harbour", "crosshair", 120, "Coastal batteries protect the quays from {next_name}. Insurers raise their price.").all(&["lp_quays"])
        .gives(&[R::Gain(E::Readiness, 7), R::Gain(E::Navy, 3), R::Group(G::Business, -5)]).lean(4)]),
    meet(["folk_idle", "rule_young"], &[focus("x_idle_young", STA, "The Party of Those Without Work", "fist", 100, "They elect a speaker, and the speaker gets a chair in the cabinet room. Not every minister nods.").any(&["fi_shovels", "fi_doors"])
        .gives(&[R::Unrest(-6), R::Legitimacy(4), R::Loyalty(-6)]).lean(6)]),
    meet(["folk_idle", "lives_works"], &[focus("x_idle_works", ECO, "Four Days for Everybody", "calendar", 120, "The plants share the work instead of dismissing. Everybody earns a little less.").any(&["fi_shovels", "fi_doors"])
        .gives(&[R::Unrest(-5), R::Group(G::Labour, 5), R::Group(G::Business, -6), R::Gain(E::Income, -4)]).lean(4)]),
    meet(["folk_young", "trouble_war"], &[focus("x_young_war", SOC, "Fourteen and a Veteran", "hand_heart", 130, "Those who carried a rifle as children sit in the second grade now. Other parents complain.").any(&["fy_spacing", "fy_classrooms"])
        .gives(&[R::Unrest(-6), R::World(4), R::Gain(E::Approval, -4)]).lean(10)]),
    meet(["folk_young", "trouble_leave"], &[focus("x_young_leave", SOC, "Students Exchange Rooms", "swap", 120, "A term in {capital} for the young of {restive}, and the other way round. Some come back married.").any(&["fy_spacing", "fy_classrooms"])
        .gives(&[R::Unrest(-6), R::Gain(E::Research, 2), R::Group(G::Faith, -6)]).lean(8)]),
    meet(["folk_foreign", "lives_oil"], &[focus("x_foreign_oil", ECO, "Citizens on the Drill Floor", "hard_hat", 130, "Every rig trains citizens beside the foreign crew. For two years each post is paid twice.").any(&["ff_papers", "ff_contract"])
        .gives(&[R::Loyalty(5), R::Gain(E::Approval, 4), R::Group(G::Business, -6), R::Gain(E::Income, -5)]).lean(6)]),
    meet(["folk_old", "lives_works"], &[focus("x_old_works", ECO, "The Master Stays Two More Years", "handshake", 110, "Skilled workers past sixty teach the young instead of leaving. Their unions wanted the garden.").any(&["fo_cradle", "fo_machines"])
        .gives(&[R::Gain(E::Production, 2), R::Group(G::Labour, -6)]).lean(6)]),
    meet(["folk_fields", "lives_estates"], &[focus("x_fields_estates", ECO, "A Row of {crop_name} for the Family", "plant", 120, "Estate workers may plant a row of their own. Owners say that it is always the best row.").any(&["fa_together", "fa_large"])
        .gives(&[R::Gain(E::PublicMood, 1), R::Unrest(-4), R::Group(G::Business, -6)]).lean(8)]),
    meet(["folk_school", "lives_sewing"], &[focus("x_school_sewing", SOC, "Reading Between Two Shifts", "book", 110, "The sewing halls lend a room and half an hour a day. The clock is watched closely.").any(&["fs_evening", "fs_trade"])
        .gives(&[R::Gain(E::Research, 2), R::Group(G::Labour, 5), R::Group(G::Business, -6)]).lean(6)]),
    meet(["folk_city", "lives_finance"], &[focus("x_city_finance", ECO, "Banks Pay for the Pavement", "receipt", 100, "Towers in {capital} pay by the floor for streets and drains. Two banks threaten to move.").any(&["fc_rails", "fc_toll"])
        .gives(&[R::Gain(E::Income, 8), R::Gain(E::PublicMood, 1), R::Group(G::Business, -8)]).lean(6)]),
];
