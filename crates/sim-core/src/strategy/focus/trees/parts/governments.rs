//! Who governs, and what that government has to settle. This part is exchanged when the
//! system of rule changes.
use super::*;

const fn part(key: &'static str, name: &'static str, focuses: &'static [NationalFocus], spirits: &'static [Spirit], letters: &'static [FocusLetter]) -> FocusModule {
    FocusModule { key, slot: FocusSlot::Government, name, focuses, spirits, letters }
}
pub(super) const LIST: [FocusModule; 6] = [
    part("rule_young", "A young democracy", &[
        focus("gy_council", STA, "Elected Mayors", "map_pin", 140, "Water, markets and local roads pass to elected councils. Ministers lose posts to give away.").all(&["civil_service"]).not(&["gy_centre"])
            .gives(&[R::Law(S::ElectedCouncils), R::Unrest(-7), R::Group(G::Civic, 5), R::Loyalty(-5)]).lean(6),
        focus("gy_centre", STA, "One Strong Ministry", "bank", 120, "Reforms are steered from {capital}, quickly and without asking the provinces.").all(&["civil_service"]).not(&["gy_council"])
            .gives(&[R::Gain(E::Administration, 7), R::Loyalty(5), R::Unrest(5)]).lean(2),
        focus("gy_watchdog", STA, "Auditors Without Fear", "scales", 130, "An agency audits ministries and may bring charges, also against friends of the government.").all(&["open_government"])
            .gives(&[R::Law(S::WatchdogAgency), R::Legitimacy(6), R::Group(G::Business, -4), R::Loyalty(-4), R::Letter("gy_minister", 400)]).lean(8),
        focus("gy_court", STA, "A Court Above the Government", "gavel", 150, "Judges may strike down laws. The first one will hurt.").any(&["gy_council", "gy_centre"]).open(&[C::Elected]).needs(&[C::Any(&[C::ClearWin, C::Finished(9)])])
            .gives(&[R::Law(S::ConstitutionalCourt), R::Legitimacy(8), R::Gain(E::LegislativeSupport, -4)]).lean(10),
        mission("gy_trust", STA, "Voters Still Believe", "thumbs_up", "Legitimacy of sixty and approval of fifty.").all(&["gy_watchdog"]).open(&[C::Elected])
            .needs(&[C::Legitimacy(60), C::Approval(50)]).within(1460).gives(&[R::Gain(E::PublicMood, 1), R::Gain(E::Prestige, 5)]),
        focus("gy_pact", STA, "A Pact of All Parties", "handshake", 120, "Trust has run out. Rivals share ministries to save the elections themselves.").lost(&["gy_trust"]).open(&[C::Elected])
            .gives(&[R::Legitimacy(8), R::Unrest(-6), R::Party(-15), R::Gain(E::Administration, -2)]).lean(12),
    ], &[], &[letter("gy_minister", "Charges Against a Minister", "The auditors have found a house by the sea and no salary that explains it. The minister is popular in the party.", &[
        ("Dismiss the minister", &[R::Legitimacy(6), R::Loyalty(-6), R::Gain(E::LegislativeSupport, -3)]),
        ("Wait for the verdict", &[R::Loyalty(4), R::Legitimacy(-6), R::Unrest(3)]),
    ])]),
    part("rule_settled", "An established democracy", &[
        focus("gs_direct", STA, "Questions to the Voters", "signature", 130, "A petition with enough signatures brings a law before all voters.").all(&["open_government"]).not(&["gs_experts"])
            .gives(&[R::Legitimacy(7), R::Gain(E::Approval, 4), R::Gain(E::LegislativeSupport, -6)]).lean(4),
        focus("gs_experts", STA, "Councils of Experts", "microscope", 120, "Independent councils set targets for debt and climate. Voters cannot dismiss them.").all(&["open_government"]).not(&["gs_direct"])
            .gives(&[R::Gain(E::Administration, 6), R::Gain(E::Research, 3), R::Group(G::Civic, -6)]).lean(4),
        focus("gs_money", STA, "Who Pays for Campaigns", "receipt", 120, "Parties receive public money and must name their donors.").any(&["gs_direct", "gs_experts"]).open(&[C::Elected])
            .gives(&[R::Law(S::PublicFunding), R::Legitimacy(4), R::Group(G::Business, -5)]).lean(6),
        focus("gs_data", STA, "Citizens Own Their Data", "fingerprint", 140, "Offices and firms may keep only what they need. The police want an exception.").any(&["gs_direct", "gs_experts"])
            .gives(&[R::Law(S::DataRights), R::Group(G::Civic, 6), R::Group(G::Security, -6)]),
        focus("gs_regions", STA, "Money Follows the Task", "map", 150, "{second} receives taxes of its own. {poorest} fears for its share.").all(&["civil_service"]).needs(&[C::Any(&[C::Majority, C::Finished(8)])])
            .gives(&[R::Gain(E::Administration, 4), R::Gain(E::Approval, 3), R::Unrest(4)]).lean(4),
        mission("gs_two_terms", STA, "Trust That Outlives Elections", "seal", "Legitimacy of seventy and unrest below twenty.").all(&["gs_money"]).open(&[C::Elected])
            .needs(&[C::Legitimacy(70), C::UnrestBelow(20)]).gives(&[R::Gain(E::InfluenceGain, 12), R::Gain(E::PublicMood, 1)]),
    ], &[], &[]),
    part("rule_crown", "A monarchy that governs", &[
        focus("gc_family", STA, "The Family Council", "crown", 110, "Princes settle posts and the succession among themselves, behind closed doors.").all(&["open_government"]).not(&["gc_assembly"])
            .gives(&[R::Loyalty(9), R::Succession(12), R::Gain(E::Approval, -4)]).lean(8),
        focus("gc_assembly", STA, "An Assembly That May Ask", "chats", 150, "Elected members question ministers. The crown keeps the last word, for now.").all(&["open_government"]).not(&["gc_family"])
            .gives(&[R::Legitimacy(9), R::Unrest(-6), R::World(4), R::Loyalty(-9)]).lean(2),
        focus("gc_tribes", STA, "Gifts to the Great Families", "hand_coins", 100, "Land, cars and posts keep old families close. Young officials take note.").all(&["civil_service"])
            .gives(&[R::Loyalty(7), R::Unrest(-4), R::Group(G::Professionals, -6), R::Gain(E::Cash, -15)]).lean(6),
        focus("gc_women", SOC, "Women at the Wheel", "steering_wheel", 140, "Women may drive, sign contracts and lead offices. Clerics preach against it.").any(&["gc_family", "gc_assembly"])
            .gives(&[R::Law(S::EqualRights), R::Gain(E::Production, 2), R::World(4), R::Group(G::Faith, -10)]).lean(2),
        focus("gc_heir", STA, "A Young Heir With Plans", "star", 160, "The heir promises a different country, in a presentation with many towers.").any(&["gc_family", "gc_assembly"]).needs(&[C::Finished(14)])
            .gives(&[R::Gain(E::Income, 7), R::Gain(E::Prestige, 6), R::Succession(8), R::Loyalty(-8)]).lean(4),
        mission("gc_jubilee", STA, "Jubilee", "confetti", "The people celebrate of their own will: approval of fifty-five and unrest below twenty-five.").all(&["gc_tribes"])
            .needs(&[C::Approval(55), C::UnrestBelow(25)]).gives(&[R::Legitimacy(8), R::Gain(E::Prestige, 5)]),
    ], &[], &[]),
    part("rule_party", "One party or one faith in power", &[
        focus("gp_cadres", STA, "School for Officials", "graduation", 130, "Posts go to those who pass the exams of the leadership, not to cousins.").all(&["civil_service"])
            .gives(&[R::Gain(E::Administration, 6), R::Legitimacy(3), R::Loyalty(-5)]).lean(8),
        focus("gp_market", ECO, "The Market Under Supervision", "storefront", 140, "Private firms may grow, with a seat for the leadership on every board.").all(&["growth_compact"]).not(&["gp_plan"])
            .gives(&[R::Spirit("gp_stalls"), R::Law(S::GuidedMarket), R::Gain(E::Income, 11), R::Group(G::Labour, -5), R::Loyalty(-3)]).lean(6),
        focus("gp_plan", ECO, "Stay With the Plan", "list", 110, "Quotas, not prices, decide what is made. Queues are the price of order.").all(&["growth_compact"]).not(&["gp_market"])
            .gives(&[R::Spirit("gp_quota"), R::Loyalty(8), R::Group(G::Labour, 6), R::Gain(E::Production, 1), R::Gain(E::PublicMood, -1)]),
        focus("gp_villages", STA, "Village Assemblies", "chats", 130, "Villages choose their own heads from a list. Some lists grow longer than planned.").all(&["gp_cadres"]).not(&["gp_ears"])
            .gives(&[R::Unrest(-7), R::Legitimacy(6), R::Loyalty(-6)]).lean(4),
        focus("gp_ears", STA, "An Ear in Every Street", "ear", 100, "Block wardens write down who visits whom.").all(&["gp_cadres"]).not(&["gp_villages"])
            .gives(&[R::Loyalty(8), R::Service(B::CounterIntelligence, 8), R::Group(G::Civic, -9), R::World(-2)]).lean(4),
        mission("gp_congress", STA, "The Congress Applauds", "megaphone", "Legitimacy of fifty and unrest below thirty.").any(&["gp_villages", "gp_ears"])
            .needs(&[C::Legitimacy(50), C::UnrestBelow(30)]).within(1825).gives(&[R::Loyalty(6), R::Gain(E::Income, 7)]),
        focus("gp_purge", STA, "Self-Criticism", "prohibit", 100, "The congress was silent. Half the leadership explains its mistakes and goes.").lost(&["gp_congress"])
            .gives(&[R::Legitimacy(6), R::Succession(8), R::Gain(E::Administration, -5)]).lean(10),
        mission("gp_target", ECO, "Painted on the Factory Gate", "target", "A target of a state plan is met: for heavy industry, self-supply or the standard of living.").all(&["gp_plan"]).open(&[C::PlansEconomy])
            .needs(&[C::Any(&[C::Met(StateAim::Industry, 1), C::Met(StateAim::Supply, 1), C::Met(StateAim::Living, 1)])]).gives(&[R::Legitimacy(6), R::Gain(E::Prestige, 4)]),
        focus("gp_figures", STA, "Figures That Lied", "receipt", 110, "Every office reported success, and the target was missed all the same. Inspectors count the sacks themselves.").any(&["gp_plan", "gp_market"]).open(&[C::PlansEconomy]).needs(&[C::Any(&[C::Missed(StateAim::Industry), C::Missed(StateAim::Supply), C::Missed(StateAim::Living), C::Missed(StateAim::Trade), C::Missed(StateAim::Interior), C::Missed(StateAim::Science)])])
            .gives(&[R::Gain(E::Administration, 6), R::Legitimacy(4), R::Loyalty(-7)]).lean(10),
    ], &[
        spirit("gp_stalls", "Stalls under the Slogan", "storefront", "Workshops and shops grow faster than anybody can register them.", &[(E::InfluenceGain, -3)], End::Years(12)).pulls(&[(Pull::Light, 120), (Pull::Homes, 120)]),
        spirit("gp_quota", "The Quota Comes First", "list", "Cement and steel get their loans. Shoes come in two sizes.", &[(E::Research, -1)], End::Years(12)).pulls(&[(Pull::Heavy, 200)]),
    ], &[]),
    part("rule_strong", "One strong leader or the army", &[
        focus("gl_circle", STA, "An Inner Circle", "users_three", 100, "Key posts go to relatives and old comrades. Everybody else waits outside.").all(&["open_government"]).not(&["gl_ballot"]).open(&[C::Unelected])
            .gives(&[R::Loyalty(10), R::Succession(6), R::Gain(E::Administration, -4), R::Legitimacy(-3)]).lean(8),
        focus("gl_ballot", STA, "Real Elections", "calendar", 160, "Parties are legalised, and an elected parliament forms the next government.").all(&["open_government"]).not(&["gl_circle"]).open(&[C::Unelected])
            .gives(&[R::Law(S::ParliamentaryRule), R::Legitimacy(9), R::World(6), R::Loyalty(-10)]),
        focus("gl_guard", ARM, "A Guard of One's Own", "shield_star", 120, "A well-paid guard protects the palace from everybody, including the army.").all(&["force_review"])
            .gives(&[R::Loyalty(7), R::Gain(E::Combat, 3), R::Group(G::Security, -7), R::Gain(E::Cash, -12)]).lean(6),
        focus("gl_press", STA, "Newspapers on a Leash", "newspaper", 90, "Editors are invited to breakfast. Those who do not come lose their paper.").any(&["gl_circle", "gl_guard"]).not(&["gl_air"])
            .gives(&[R::Law(S::StatePress), R::Unrest(-5), R::Loyalty(3), R::Group(G::Civic, -8), R::World(-3)]).lean(4),
        focus("gl_air", STA, "A Little Air", "door_open", 110, "Prisoners are released and a critical weekly appears. Nobody knows for how long.").any(&["gl_ballot", "gl_guard"]).not(&["gl_press"])
            .gives(&[R::Law(S::LicensedPress), R::World(5), R::Legitimacy(6), R::Loyalty(-5), R::Letter("gl_weekly", 400)]).lean(2),
        focus("gl_statue", STA, "A Monument in {capital}", "castle_turret", 130, "It is very large, it is made of {ore_name}, and nobody dares to laugh.").all(&["gl_circle"]).needs(&[C::Finished(13)]).open(&[C::Unelected])
            .gives(&[R::Gain(E::Prestige, 5), R::Loyalty(5), R::Gain(E::Approval, -5), R::Gain(E::Cash, -20)]),
        mission("gl_order", STA, "Order in the House", "seal", "Legitimacy of fifty and unrest below thirty.").all(&["gl_guard"])
            .needs(&[C::Legitimacy(50), C::UnrestBelow(30)]).gives(&[R::Gain(E::Income, 7), R::Succession(6)]),
    ], &[], &[letter("gl_weekly", "A Cartoon of the Leader", "The weekly has printed a drawing. It is unkind, and it is a good likeness.", &[
        ("Laugh in public", &[R::Legitimacy(5), R::World(3), R::Loyalty(-5)]),
        ("Close the paper", &[R::Loyalty(5), R::Group(G::Civic, -8), R::World(-4)]),
    ])]),
    part("rule_rebuilt", "A state being rebuilt", &[
        focus("gr_shared", STA, "Seats for Yesterday's Enemies", "users_three", 120, "Every armed side receives ministries. Some ministers have never met without weapons.").all(&["open_government"]).not(&["gr_winner"])
            .gives(&[R::Unrest(-8), R::Legitimacy(5), R::Gain(E::Administration, -4), R::Loyalty(-4)]).lean(8),
        focus("gr_winner", STA, "The Strongest Governs", "crown", 100, "One side takes the ministries and offers the others an amnesty.").all(&["open_government"]).not(&["gr_shared"])
            .gives(&[R::Loyalty(9), R::Gain(E::Administration, 4), R::Unrest(8), R::World(-3)]),
        focus("gr_payroll", STA, "Names on the Payroll", "list", 110, "Teachers, clerks and soldiers are counted. A third of the names belong to nobody.").all(&["civil_service"])
            .gives(&[R::Gain(E::Administration, 5), R::Gain(E::Income, 7), R::Group(G::CivilService, -7)]).lean(10),
        focus("gr_tribunal", STA, "Judges or Forgetting", "gavel", 140, "A court with foreign judges hears the worst crimes. Several commanders sleep badly.").any(&["gr_shared", "gr_winner"])
            .gives(&[R::World(7), R::Legitimacy(5), R::Group(G::Security, -8), R::Unrest(3)]),
        focus("gr_office", STA, "A Government Office in {restive}", "map_pin", 150, "A desk, a flag and a stamp, where there has been no state for years.").all(&["gr_payroll"])
            .gives(&[R::Site("administration", P::Restive, 15), R::Unrest(-6), R::Gain(E::Administration, 3), R::Gain(E::Readiness, -3)]).lean(8),
        mission("gr_vote", STA, "The First Quiet Vote", "check_circle", "Legitimacy of forty and peace inside the borders.").all(&["gr_office"])
            .needs(&[C::Legitimacy(40), C::Peace, C::UnrestBelow(45)]).gives(&[R::Gain(E::Prestige, 6), R::Gain(E::Income, 9)]),
    ], &[], &[]),
];
