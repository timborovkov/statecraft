//! The largest trouble of the day. It starts as a burden that one of its own focuses lifts.
use super::*;

const fn part(key: &'static str, name: &'static str, focuses: &'static [NationalFocus], spirits: &'static [Spirit], letters: &'static [FocusLetter]) -> FocusModule {
    FocusModule { key, slot: FocusSlot::Trouble, name, focuses, spirits, letters }
}
pub(super) const LIST: [FocusModule; 6] = [
    part("trouble_war", "After the fighting", &[
        focus("tw_truth", SOC, "The Truth Commission", "scroll", 130, "Victims speak and those responsible listen. Whoever tells everything goes free.").all(&["social_contract"]).not(&["tw_silence"])
            .gives(&[R::EndSpirit("tw_scars"), R::Legitimacy(7), R::World(3), R::Group(G::Security, -7)]).lean(6),
        focus("tw_silence", SOC, "No Questions Asked", "eye_slash", 90, "A general amnesty. Neighbours greet each other and say nothing.").all(&["social_contract"]).not(&["tw_truth"])
            .gives(&[R::EndSpirit("tw_scars"), R::Loyalty(6), R::Group(G::Security, 5), R::Legitimacy(-5), R::Group(G::Civic, -6)]).lean(4),
        focus("tw_mines", SOC, "Clear the Minefields", "warning", 150, "Fields around {restive} can be ploughed again, one square metre at a time.").any(&["tw_truth", "tw_silence"])
            .gives(&[R::Gain(E::FoodCapacity, 7), R::Unrest(-4), R::Gain(E::Cash, -18)]).lean(8),
        focus("tw_army", ARM, "One Army From Several", "shield", 140, "Former enemies share barracks. Many officers on both sides have to go.").all(&["force_review"])
            .gives(&[R::Gain(E::Army, 5), R::Unrest(-5), R::Loyalty(-6), R::Letter("tw_mutiny", 400)]).lean(6),
        focus("tw_clinic", SOC, "Doctors for {restive}", "first_aid", 140, "The first hospital there in years. The staff come from {capital}, and not gladly.").all(&["tw_mines"])
            .gives(&[R::Site("hospital", P::Restive, 15), R::Legitimacy(4), R::Group(G::Professionals, -4)]).lean(8),
        mission("tw_ten", STA, "A Generation Without War", "dove", "Peace, and unrest below thirty.").all(&["tw_army"])
            .needs(&[C::Peace, C::UnrestBelow(30)]).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 5)]),
    ], &[spirit("tw_scars", "Old Scores", "skull", "Families remember who did what. Investors remember too.", &[(E::PublicMood, -1), (E::Income, -4)], End::Open).opening()],
    &[letter("tw_mutiny", "A Barracks Refuses Orders", "Soldiers in {restive} will not serve under an officer who once fought against them.", &[
        ("Replace the officer", &[R::Unrest(-3), R::Group(G::Security, -6), R::Legitimacy(-2)]),
        ("Disarm the barracks", &[R::Gain(E::Army, -4), R::Loyalty(5), R::Unrest(4)]),
    ])]),
    part("trouble_leave", "A region that wants to leave", &[
        focus("tl_home_rule", STA, "Home Rule for {restive}", "flag", 150, "{restive} elects its own assembly, with its own police and flag. Others ask why only there.").all(&["open_government"]).not(&["tl_one_law"])
            .gives(&[R::EndSpirit("tl_grievance"), R::Unrest(-9), R::Legitimacy(4), R::Loyalty(-7), R::United(9)]).lean(6),
        focus("tl_one_law", STA, "One Law for Everybody", "gavel", 120, "No region has special rights. Soldiers explain it to {restive}.").all(&["open_government"]).not(&["tl_home_rule"])
            .gives(&[R::EndSpirit("tl_grievance"), R::Gain(E::Administration, 5), R::Loyalty(7), R::Unrest(9), R::World(-2), R::United(-9)]).lean(4),
        focus("tl_language", SOC, "Their Language in School", "book", 130, "Children in {restive} learn to read in the language of their parents.").all(&["social_contract"])
            .gives(&[R::Unrest(-6), R::Group(G::Civic, 4), R::Gain(E::Administration, -3)]).lean(6),
        focus("tl_road", ECO, "Work for {restive}", "path", 160, "Railway yards and a depot bring the first large employer. {second} had been promised them.").any(&["tl_home_rule", "tl_one_law"])
            .gives(&[R::Site("haulage", P::Restive, 25), R::Unrest(-4), R::Gain(E::Approval, -3)]).lean(8),
        focus("tl_watch", ARM, "Listening in the Hills", "ear", 110, "Informers in every valley. Some of them work for both sides.").all(&["listening_posts"])
            .gives(&[R::Service(B::CounterIntelligence, 8), R::Gain(E::Covert, 5), R::Group(G::Civic, -6), R::Letter("tl_arrest", 400)]),
        mission("tl_quiet", STA, "{restive} Votes to Stay", "check_circle", "Unrest below thirty, legitimacy of fifty and peoples who get on with each other.").all(&["tl_road"])
            .needs(&[C::United(45), C::Legitimacy(50), C::UnrestBelow(30)]).within(2200).gives(&[R::Gain(E::Income, 8), R::Gain(E::Prestige, 6)]),
        focus("tl_federal", STA, "A Looser Union", "tree_structure", 160, "Quiet did not come. The constitution gives every region the right to go its own way in most things.").lost(&["tl_quiet"])
            .gives(&[R::Law(S::FederalStates), R::States("tl_own_way"), R::Unrest(-10), R::Gain(E::Administration, -5)]).lean(12),
    ], &[spirit("tl_grievance", "An Old Grievance", "fist", "One region feels ruled by strangers.", &[(E::PublicMood, -1), (E::InfluenceGain, -6)], End::Open).opening(),
        spirit("tl_own_way", "Each in Its Own Way", "tree_structure", "Regions try out rules of their own, and look over the fence.", &[(E::Production, 2), (E::InfluenceGain, -2)], End::Years(12))],
    &[letter("tl_arrest", "The Wrong Man", "A teacher from {restive} has been held for weeks. It was a confusion of names. The market there is closed in protest.", &[
        ("Release and apologise", &[R::Unrest(-5), R::Legitimacy(4), R::Group(G::Security, -6)]),
        ("Say nothing", &[R::Unrest(7), R::Loyalty(4), R::Legitimacy(-3)]),
    ])]),
    part("trouble_debt", "Debt", &[
        focus("td_programme", ECO, "Signed With the Lenders", "receipt", 100, "New loans in exchange for spending limits. Inspectors check the ministries every quarter.").all(&["growth_compact"]).not(&["td_alone"])
            .gives(&[R::EndSpirit("td_burden"), R::Gain(E::Cash, 45), R::Gain(E::Administration, 3), R::Gain(E::Approval, -7)]).lean(6),
        focus("td_alone", ECO, "Every Coin Twice", "coins", 120, "No new loans and no foreign inspectors. Schools wait for paint, and officials for their pay.").all(&["growth_compact"]).not(&["td_programme"])
            .gives(&[R::EndSpirit("td_burden"), R::Gain(E::Income, 8), R::Gain(E::Prestige, 4), R::Gain(E::PublicMood, -1), R::Group(G::CivilService, -6)]).lean(4),
        focus("td_subsidy", ECO, "The Price of Bread", "grains", 90, "The subsidy on bread and fuel ends. Every government before this one was afraid to do it.").any(&["td_programme", "td_alone"])
            .gives(&[R::Gain(E::Income, 11), R::Unrest(9), R::Group(G::Labour, -5), R::Letter("td_bread", 120)]).lean(2),
        focus("td_creditors", WOR, "A Table With All Creditors", "chats", 140, "States, banks and funds are asked to give up a part, all on the same day.").all(&["foreign_service"])
            .gives(&[R::Gain(E::Income, 8), R::World(-2), R::Gain(E::Prestige, -4)]).lean(8),
        focus("td_collect", STA, "Taxes From Those Who Can Pay", "scales", 130, "Villas are photographed from the air and compared with tax returns.").any(&["td_programme", "td_alone"])
            .gives(&[R::Gain(E::Income, 10), R::Legitimacy(3), R::Group(G::Business, -9)]).lean(6),
        mission("td_free", ECO, "Below the Line", "trend_down", "Public debt falls below {debt_goal} percent of output.").all(&["td_collect"])
            .needs(&[C::DebtBelow(GOAL)]).within(2900).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 6)]),
        focus("td_default", ECO, "We Cannot Pay", "x_circle", 80, "The government stops payment. Shops open the next morning, and lenders do not call for years.").lost(&["td_free"])
            .gives(&[R::Gain(E::Income, 12), R::World(-6), R::Gain(E::Prestige, -7)]).lean(2),
    ], &[spirit("td_burden", "The Interest Comes First", "receipt", "Before the first teacher is paid, the lenders are.", &[(E::Income, -6)], End::Open).opening()],
    &[letter("td_bread", "Pots and Pans", "Every evening at eight people in {capital} beat on pots. The new price of bread has reached the kitchens.", &[
        ("Lower the price again", &[R::Unrest(-9), R::Gain(E::Income, -7), R::Gain(E::Prestige, -2)]),
        ("Pay the poorest directly", &[R::Unrest(-4), R::Gain(E::Cash, -18), R::Gain(E::Administration, 1)]),
    ])]),
    part("trouble_fever", "An epidemic", &[
        focus("tf_speak", SOC, "Say Its Name", "megaphone", 90, "Radio, schools and the head of government speak openly about AIDS. Preachers walk out.").all(&["social_contract"])
            .gives(&[R::Gain(E::Approval, 3), R::World(4), R::Group(G::Faith, -9)]).lean(10),
        focus("tf_pills", SOC, "Copied Medicine for All", "pill", 130, "Cheap copies are bought without waiting for the patent holders. Rich countries protest.").all(&["tf_speak"]).not(&["tf_donors"])
            .gives(&[R::EndSpirit("tf_loss"), R::Reserve("medicines", 90), R::Gain(E::PublicMood, 2), R::World(-4), R::Gain(E::Cash, -20)]).lean(6),
        focus("tf_donors", SOC, "Clinics Run by Donors", "heart", 110, "Foreign funds pay for treatment and decide who receives it.").all(&["tf_speak"]).not(&["tf_pills"])
            .gives(&[R::EndSpirit("tf_loss"), R::Gain(E::Income, 5), R::World(3), R::Gain(E::Prestige, -4), R::Gain(E::Administration, -3)]).lean(6),
        focus("tf_orphans", SOC, "Grandmothers' Pension", "hand_heart", 120, "Those who raise their grandchildren receive a small pension.").any(&["tf_pills", "tf_donors"])
            .gives(&[R::Gain(E::PublicMood, 1), R::Unrest(-4), R::Gain(E::Cash, -18)]).lean(8),
        focus("tf_nurses", SOC, "Nurses Who Stay", "medic", 140, "Better pay, a house and a duty to serve five years in {poorest}.").all(&["tf_speak"])
            .gives(&[R::Site("hospital", P::Poorest, 20), R::Gain(E::Approval, 3), R::Group(G::Professionals, -5)]).lean(8),
        mission("tf_turn", SOC, "Fewer Funerals", "first_aid", "Approval of fifty, with a trade agreement for medicine among three.").any(&["tf_orphans", "tf_nurses"])
            .needs(&[C::Approval(50), C::TradePartners(3)]).gives(&[R::Gain(E::Production, 2), R::Gain(E::Income, 7)]),
    ], &[spirit("tf_loss", "The Missing Generation", "first_aid", "Teachers, nurses and parents fall ill in their best years.", &[(E::Production, -2), (E::PublicMood, -1)], End::Open).opening()], &[]),
    part("trouble_rival", "A hostile neighbour", &[
        focus("tr_hand", WOR, "A Hand Across the Border", "handshake", 130, "A football match, a bus, then talks with {next_name}. Generals speak of weakness.").all(&["foreign_service"]).not(&["tr_wall"])
            .gives(&[R::EndSpirit("tr_fear"), R::Toward("@next", 15), R::Gain(E::Tension, -2), R::Group(G::Security, -8)]).lean(6),
        focus("tr_wall", ARM, "Trenches and Radar", "barricade", 140, "The border with {next_name} is fortified. Families on both sides stop visiting.").all(&["force_review"]).not(&["tr_hand"])
            .gives(&[R::EndSpirit("tr_fear"), R::Gain(E::Readiness, 9), R::Gain(E::Army, 4), R::Toward("@next", -10), R::Gain(E::Cash, -20)]).lean(6),
        focus("tr_stores", ECO, "Stores for a Long Winter", "package", 110, "Grain and fuel for months, in case the border closes for good.").any(&["tr_hand", "tr_wall"])
            .gives(&[R::Reserve("grain", 90), R::Reserve("fuel", 60), R::Gain(E::Cash, -15)]).lean(4),
        focus("tr_reserve", ARM, "Every Citizen a Reservist", "users", 130, "Two weeks of training a year. Employers count the lost days.").all(&["force_review"])
            .gives(&[R::Gain(E::Army, 6), R::Gain(E::Readiness, 4), R::Group(G::Business, -5)]).lean(4),
        focus("tr_friend", WOR, "A Friend on the Other Side", "users_three", 140, "{near_name} is asked to stand by this country, just in case. {next_name} understands at once.").any(&["tr_hand", "tr_wall"])
            .gives(&[R::Toward("@near", 10), R::Gain(E::Prestige, 3), R::Toward("@next", -5)]).lean(6),
        mission("tr_thaw", WOR, "The Border Opens on Sundays", "dove", "Relations with {next_name} are no longer hostile, and there is peace.").all(&["tr_friend"])
            .needs(&[C::Friend("@next", GOAL), C::Peace]).within(2500).gives(&[R::Gain(E::Income, 9), R::Gain(E::Prestige, 6)]),
        focus("tr_line", ARM, "Living With the Line", "binoculars", 120, "Nobody expects a thaw any longer. A small professional force watches, and life goes on.").lost(&["tr_thaw"])
            .gives(&[R::Law(S::VolunteerArmy), R::Gain(E::Combat, 6), R::Group(G::Security, 3), R::Gain(E::Army, -3)]).lean(8),
    ], &[spirit("tr_fear", "In the Shadow of a Neighbour", "warning", "Every plan has a second page, for the case of war.", &[(E::Income, -4), (E::InfluenceGain, -4)], End::Open).opening()], &[]),
    part("trouble_weather", "Weather and water", &[
        focus("te_wells", SOC, "Water for Dry Months", "drop", 140, "Cisterns and pipes for {poorest}. Water gets a meter, and with it a price.").all(&["harvest_guarantee"]).not(&["te_move"])
            .gives(&[R::EndSpirit("te_dry"), R::Gain(E::FoodCapacity, 7), R::Gain(E::Administration, 2), R::Gain(E::Approval, -4)]).lean(8),
        focus("te_move", SOC, "Move to Safer Ground", "house", 160, "Villages that flood or dry out are built anew elsewhere. Graves stay behind.").all(&["harvest_guarantee"]).not(&["te_wells"])
            .gives(&[R::EndSpirit("te_dry"), R::Gain(E::PublicMood, 1), R::Gain(E::Cash, -25), R::Unrest(4)]).lean(2),
        focus("te_station", ECO, "A Warning Two Days Earlier", "broadcast", 120, "Weather stations and a radio message for farmers and crews. Two days are worth a harvest.").any(&["te_wells", "te_move"])
            .gives(&[R::Gain(E::Income, 5), R::Gain(E::Administration, 3), R::Gain(E::Cash, -12)]).lean(8),
        focus("te_trees", SOC, "Rules for the Land", "tree", 130, "Slopes and banks may no longer be cleared. Firewood becomes dear.").any(&["te_wells", "te_move"])
            .gives(&[R::Law(S::CleanAir), R::World(4), R::Group(G::Farmers, -7)]).lean(4),
        focus("te_court", WOR, "Who Pays for the Weather", "scales", 150, "{capital} asks at every summit why those who burnt least should pay most.").all(&["te_station"]).needs(&[C::Finished(13)])
            .gives(&[R::Gain(E::Prestige, 7), R::Gain(E::InfluenceGain, 10), R::World(-3)]).lean(4),
        mission("te_ready", SOC, "A Bad Year Passes Quietly", "check_circle", "Unrest below thirty and approval of fifty-five.").all(&["te_station"])
            .needs(&[C::UnrestBelow(30), C::Approval(55)]).gives(&[R::Gain(E::FoodCapacity, 6), R::Gain(E::Income, 6)]),
    ], &[spirit("te_dry", "Unreliable Seasons", "waves", "Some years bring too much water and others too little.", &[(E::Income, -4)], End::Open).opening()], &[]),
];
