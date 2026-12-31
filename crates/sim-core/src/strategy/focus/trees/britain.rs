//! United Kingdom. Background: a large finance and services economy, old industrial towns
//! in decline, new devolved assemblies, North Sea output near its peak, and an old habit
//! of standing between Europe and America.
use super::short::*;

#[rustfmt::skip]
pub(super) const TREE: FocusTree = FocusTree {
    country: "GBR",
    motto: "Between Europe, the Atlantic, and renewal at home",
    limbs: ["City and Industry", "Towns and Services", "Westminster", "Europe and the Ocean", "The Forces"],
    trunk: [
        local("Binding Budget Rules", "Put a limit on yearly deficits into law. Lenders trust it, unions expect cuts, and breaking it costs you trust.", &[R::BudgetRule, R::Group(G::Labour, -4)]),
        local("Replacement for North Sea Gas", "Prepare for the end of North Sea gas with pipelines and storage, paid for through household energy bills.", &[R::Gain(E::Approval, -2)]),
        local("Food Safety Reform", "Tighten biosecurity and inspections to rebuild confidence in British food. Small farms struggle with the paperwork.", &[R::Group(G::Professionals, 4), R::Group(G::Farmers, -5)]),
        local("Financial Services Exports", "Promote financial and legal services across global markets. Manufacturing towns complain that the pound suits only the City.", &[R::Factory(Good::Services), R::Group(G::Labour, -5)]),
        local("Freedom of Information", "Give the public a right to see government records. Officials fear that nobody will write honest advice again.", &[R::Law(S::OpenRecords), R::Group(G::CivilService, -4)]),
        local("A Delivery Unit", "Track departmental targets from an office beside the prime minister. The departments resent the supervision.", &[R::Group(G::CivilService, -5)]),
        local("Youth Employment Programme", "Guarantee work, an apprenticeship or training to every young jobseeker, paid for by a levy on large companies.", &[R::Group(G::Labour, 4), R::Group(G::Business, -5)]),
        local("Diplomatic Expansion", "Open embassies and trade missions in emerging regions, while newspapers ask why the money does not go to hospitals.", &[R::Gain(E::Approval, -2)]),
        local("Commonwealth Summit", "Use Commonwealth ties to deepen trade and development partnerships. European partners feel that they come second.", &[R::Region("africa", 2), R::Cohesion(-3)]),
        local("Signals Modernisation", "Upgrade code-breaking and satellite interception. Civil liberties groups ask who supervises the listeners.", &[R::Group(G::Civic, -5)]),
        local("Strategic Defence Review", "Turn the forces towards rapid-reaction brigades. Old regiments are merged, and their towns protest.", &[R::Gain(E::Army, -2), R::Gain(E::Approval, -1)]),
        local("Permanent Joint Headquarters", "Put the planning of all three services under one command. Each of them loses posts and independence.", &[R::Group(G::Security, -5)]),
    ],
    late: super::late::GBR,
    own: &[
        // City and industry
        focus("gbr_1", ECO, "Third Way", "scales", 100, "Pair market-driven growth with public investment in schools and health. Traditional supporters feel abandoned.").all(&["growth_compact"])
            .open(&[C::Elected]).gives(&[R::Spirit("gbr_third_way"), R::Wing(Wing::Centre, 6), R::Group(G::Labour, -5)]).lean(12),
        focus("gbr_light_touch", ECO, "Light-Touch Regulation", "trend_up", 130, "Streamline financial oversight to attract global banking capital, accepting greater systemic risk.").all(&["gbr_1"]).not(&["gbr_works"])
            .gives(&[R::Law(S::FreeMarket), R::Spirit("gbr_big_bang"), R::Group(G::Business, 8), R::Letter("gbr_bank", 1100)]).lean(8),
        focus("gbr_works", ECO, "Industrial Renewal", "wrench", 150, "Channel capital and industrial policy into revitalising Britain's regional manufacturing base.").any(&["gbr_1", "gbr_martial"]).not(&["gbr_light_touch"])
            .gives(&[R::Law(S::SocialMarket), R::Factory(Good::Machinery), R::Factory(Good::Vehicles), R::EndSpirit("gbr_towns"), R::Group(G::Labour, 8), R::Group(G::Business, -4)]),
        focus("gbr_offshore_wind", ECO, "North Sea Wind", "wind", 160, "Develop utility-scale offshore wind arrays across the shallow banks of the North Sea.").all(&["energy_security"])
            .gives(&[R::Tech("wind_farms"), R::Gain(E::EnergyCapacity, 5), R::Law(S::CleanAir)]),
        focus("gbr_science", ECO, "Science Corridors", "atom", 140, "Link universities, biotechnology firms and investors around a few cities. The industrial north is not among them.").any(&["export_offensive", "gbr_works"])
            .gives(&[R::Gain(E::Research, 4), R::Project("science_city"), R::Group(G::Labour, -4)]),
        mission("gbr_drugs", ECO, "Pharmaceutical Export Hub", "pill", "Achieve a net export surplus in pharmaceuticals.").all(&["gbr_science"])
            .needs(&[C::Exports(Good::Pharma), C::Industry(Good::Pharma, 8)]).gives(&[R::Gain(E::Income, 6), R::Tech("targeted_therapies"), R::Gain(E::Prestige, 3)]),
        focus("gbr_after_crash", ECO, "Ring-Fence the Banks", "bank", 180, "Separate retail banking from investment risk, raise capital reserves, and curb speculative bonuses.").all(&["gbr_light_touch"]).needs(&[C::PriceCrash])
            .gives(&[R::EndSpirit("gbr_big_bang"), R::Gain(E::Income, 8), R::Group(G::Business, -6), R::Gain(E::Approval, 4)]),
        focus("gbr_northern", ECO, "Northern Rail Corridor", "train", 200, "Build fast rail links between the northern cities, London and the ports, across land that farmers do not want to sell.").any(&["gbr_works", "gbr_science"]).needs(&[C::Finished(13), C::DebtBelow(110)])
            .gives(&[R::Project("rail_network"), R::Gain(E::Production, 2), R::EndSpirit("gbr_towns"), R::Unrest(-4), R::Group(G::Farmers, -6)]),
        // Towns and services
        focus("gbr_2", SOC, "Creative Industries Plan", "music", 75, "Back music, film and design as national exports. Factory towns ask why studios are helped first.").all(&["social_contract"])
            .gives(&[R::World(3), R::Gain(E::Prestige, 3), R::Factory(Good::Services), R::Group(G::Labour, -4)]),
        focus("gbr_hospitals", SOC, "NHS Modernisation", "first_aid", 160, "Build hospital capacity, recruit staff and cut waiting times. Companies pay part of it through higher contributions.").all(&["social_contract"])
            .gives(&[R::Gain(E::PublicMood, 2), R::Gain(E::Approval, 3), R::Group(G::Professionals, 6), R::Group(G::Business, -5), R::Gain(E::Cash, -25)]),
        focus("gbr_melting_pot", SOC, "Open Labour Market", "door_open", 110, "Open skilled and service labour migration to fill workforce shortages and drive urban growth.").all(&["gbr_2"]).not(&["gbr_borders"])
            .gives(&[R::Law(S::OpenDoor), R::Spirit("gbr_newcomers"), R::Group(G::Faith, -5)]).lean(4),
        focus("gbr_borders", SOC, "Points-Based Immigration", "barricade", 110, "Introduce strict points-based entry controls prioritising high-skill visas and tighter border enforcement.").all(&["gbr_2"]).not(&["gbr_melting_pot"])
            .gives(&[R::Law(S::SkilledEntry), R::Group(G::Faith, 7), R::Group(G::Labour, 4), R::Group(G::Business, -4)]),
        focus("gbr_good_friday", SOC, "Power-Sharing Settlement", "peace", 120, "Consolidate peace in Northern Ireland through devolved government, the release of prisoners and a reformed police force that many officers reject.").all(&["civil_service"])
            .open(&[C::Elected]).gives(&[R::Gain(E::PublicMood, 1), R::Unrest(-6), R::Gain(E::Prestige, 4), R::Foothold("IRL", 12), R::Group(G::Security, -7)]).lean(10),
        focus("gbr_long_lives", SOC, "Ageing Society Plan", "heart", 190, "Pay for social care and digital medicine with a later retirement age, against the will of the unions.").any(&["gbr_hospitals", "gbr_melting_pot"]).needs(&[C::Finished(18)])
            .gives(&[R::Tech("telemedicine"), R::Gain(E::PublicMood, 1), R::Gain(E::Income, 5), R::Group(G::Labour, -8)]),
        // Westminster
        focus("gbr_devolution", STA, "Devolved Assemblies", "map", 120, "Transfer fiscal and legislative authority to Scotland, Wales, and regional institutions.").all(&["open_government"]).not(&["gbr_strong_centre"])
            .open(&[C::Elected]).gives(&[R::Legitimacy(6), R::Unrest(-4), R::Wing(Wing::Reform, 5), R::Letter("gbr_vote", 2200)]).lean(10),
        focus("gbr_strong_centre", STA, "Parliamentary Supremacy", "gavel", 110, "Reassert Westminster's legislative authority over regional bodies to preserve uniform national policy.").all(&["open_government"]).not(&["gbr_devolution"])
            .gives(&[R::Gain(E::Administration, 5), R::Unrest(5), R::Wing(Wing::OldGuard, 6)]),
        focus("gbr_fair_votes", STA, "Electoral Reform", "scales", 150, "Replace first-past-the-post with proportional representation to align seats with the national vote.").all(&["gbr_devolution"])
            .open(&[C::Elected]).gives(&[R::Law(S::ProportionalBallot), R::Legitimacy(6)]).lean(-12),
        focus("gbr_martial", STA, "Emergency Powers Act", "siren", 60, "Suspend normal parliamentary oversight and centralise security powers under executive decree.").open(&[C::Unelected])
            .gives(&[R::Law(S::NationalPolice), R::Unrest(-8), R::World(-4), R::Loyalty(8)]),
        focus("gbr_council", STA, "Council of the Realm", "crown", 120, "Replace elected cabinet accountability with an appointed council of peers, commanders, and senior officials.").all(&["gbr_martial"]).open(&[C::Unelected])
            .gives(&[R::Spirit("gbr_realm"), R::Succession(15), R::Group(G::Civic, -8)]),
        focus("gbr_restoration", STA, "Restore Parliament", "door_open", 100, "Lift emergency rule, reconvene the House of Commons, and schedule free general elections.").all(&["gbr_martial"]).open(&[C::Unelected]).not(&["gbr_council"])
            .gives(&[R::Law(S::ParliamentaryRule), R::Gain(E::Approval, 6), R::World(4), R::Loyalty(-10), R::Group(G::Security, -8)]).lean(12),
        // Europe and the ocean
        focus("gbr_3", WOR, "Transatlantic Bridge", "handshake", 110, "Make London the link between Washington and the European capitals. Critics at home say that it follows both.").all(&["foreign_service"]).not(&["gbr_alone"])
            .gives(&[R::Toward("USA", 8), R::Toward("FRA", 6), R::Toward("DEU", 6), R::Cohesion(5), R::Party(-6)]).lean(12),
        focus("gbr_heart_europe", WOR, "Closer European Integration", "flag", 150, "Deepen integration to shape the rules of the single market from the inside, against a sceptical part of your own voters.").all(&["gbr_3"]).not(&["gbr_ocean"])
            .open(&[C::Org(OrgField::Economic)]).gives(&[R::Spirit("gbr_single_market"), R::Cohesion(8), R::Law(S::OpenTrade), R::Party(-10), R::Letter("gbr_referendum", 3000)]),
        focus("gbr_ocean", WOR, "The Special Relationship", "handshake", 150, "Prioritise strategic intelligence, defence technology, and diplomatic alignment with the United States.").all(&["gbr_3"]).not(&["gbr_heart_europe"])
            .open(&[C::Ally("USA")]).gives(&[R::Treaty("USA", D::Intelligence, D::Technology), R::Toward("USA", 10), R::Toward("FRA", -6), R::Service(B::Signals, 10), R::Gain(E::Combat, 4)]).lean(4),
        focus("gbr_alone", WOR, "Global Britain", "sailboat", 140, "Pursue trade and security at sea and outside the continental blocs. It wins votes at home and costs friends in Europe.").any(&["gbr_strong_centre", "gbr_council"]).not(&["gbr_3"])
            .gives(&[R::Spirit("gbr_island"), R::Law(S::ManagedTrade), R::Party(15), R::Gain(E::Navy, 4), R::Toward("DEU", -8), R::Toward("FRA", -8)]),
        focus("gbr_commonwealth", WOR, "Commonwealth Trade Network", "globe", 140, "Turn historical links into trade agreements. British farmers fear cheap lamb and sugar.").all(&["summit_circuit"])
            .gives(&[R::Offer("IND", Pact::Trade), R::Offer("ZAF", Pact::Trade), R::Region("south_asia", 3), R::Group(G::Farmers, -6)]),
        mission("gbr_family", WOR, "Global Trade Web", "users_three", "Hold trade agreements with five powers simultaneously.").all(&["gbr_commonwealth"])
            .needs(&[C::TradePartners(5)]).gives(&[R::Gain(E::Income, 6), R::Gain(E::Influence, 30)]),
        focus("gbr_debt_relief", WOR, "Multilateral Debt Relief", "hand_heart", 120, "Lead international debt cancellation and development aid initiatives across sub-Saharan Africa.").any(&["summit_circuit", "gbr_2"])
            .gives(&[R::Region("africa", 5), R::Gain(E::Prestige, 4), R::Gain(E::Cash, -20)]).lean(5),
        mission("gbr_aid_circle", WOR, "African Partnerships", "map_pin", "Bring three African states into your sphere of influence.").all(&["gbr_debt_relief"])
            .needs(&[C::Region("africa", 3)]).gives(&[R::Gain(E::EnvoyEffect, 8), R::Gain(E::Prestige, 5)]),
        focus("gbr_new_deal", WOR, "Strategic Settlement", "compass", 220, "Agree a lasting foreign policy with the opposition. Both wings of your party give up a cause.").any(&["gbr_heart_europe", "gbr_ocean", "gbr_alone"]).needs(&[C::Finished(23)])
            .gives(&[R::Gain(E::InfluenceGain, 5), R::Gain(E::EnvoySlots, 1), R::World(4), R::Gain(E::LegislativeSupport, -4)]),
        // Forces
        focus("gbr_carriers", ARM, "Carrier Strike Programme", "anchor", 200, "Commission two fleet aircraft carriers to restore blue-water naval power projection.").all(&["force_review"]).not(&["gbr_peacekeepers"])
            .gives(&[R::Gain(E::Navy, 12), R::Tech("carrier_groups"), R::Gain(E::Procurement, -3)]),
        focus("gbr_peacekeepers", ARM, "Stabilisation Forces", "dove", 120, "Train and equip the forces for peacekeeping and reconstruction. The admirals lose their new ships.").all(&["force_review"]).not(&["gbr_carriers"])
            .gives(&[R::Talks(F::Balkans, 12), R::Heat(F::Balkans, -12), R::Gain(E::Procurement, 5), R::Gain(E::Prestige, 3), R::Group(G::Security, -6)]).lean(4),
        focus("gbr_quiet_service", ARM, "Cyber Security Command", "fingerprint", 140, "Join intelligence agencies and military units to protect national networks. Privacy groups object to the new powers.").all(&["listening_posts"])
            .gives(&[R::Service(B::CounterIntelligence, 10), R::Tech("cyber_defence"), R::Commander, R::Group(G::Civic, -5)]),
        focus("gbr_deep_boats", ARM, "Continuous At-Sea Deterrent", "waves", 210, "Replace the nuclear submarines to keep one always at sea. The cost is high, and peace groups march again.").any(&["gbr_carriers", "gbr_quiet_service"]).needs(&[C::Finished(13)])
            .gives(&[R::Tech("silent_submarines"), R::Gain(E::Navy, 8), R::Doctrine(Doctrine::Firepower), R::Gain(E::Cash, -20), R::Group(G::Civic, -7)]),
    ],
    spirits: &[
        spirit("gbr_towns", "Post-Industrial Decline", "house", "Former mining and manufacturing towns continue to suffer chronic underinvestment.", &[(E::PublicMood, -1)], End::Open).opening(),
        spirit("gbr_third_way", "The Third Way", "scales", "Market competitiveness balanced with sustained public-service investment.", &[(E::PublicMood, 1), (E::Income, 6)], End::Years(8)),
        spirit("gbr_big_bang", "Global Financial Hub", "chart_line_up", "London attracts vast international capital flows alongside growing inequality.", &[(E::Income, 16), (E::PublicMood, -1)], End::Years(12)),
        spirit("gbr_newcomers", "Cosmopolitan Workforce", "globe", "High-skill and service migration energises research and metropolitan growth.", &[(E::Research, 3), (E::Income, 6)], End::Years(15)),
        spirit("gbr_realm", "Order of the Realm", "crown", "Centralised executive control suppresses dissent at the expense of civil liberties.", &[(E::Covert, 10), (E::PublicMood, -1)], End::Rule),
        spirit("gbr_single_market", "Single Market Champion", "package", "Frictionless European trade boosts exports and diplomatic leverage in Brussels.", &[(E::Income, 12), (E::InfluenceGain, 3)], End::While(C::Org(OrgField::Economic))),
        spirit("gbr_island", "Maritime Independence", "sailboat", "Sovereign trade and defence policy outside continental alignments.", &[(E::Covert, 8), (E::Combat, 3), (E::Income, -6)], End::Years(12)),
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
            ("Refuse and enforce party discipline", &[R::Cohesion(5), R::Party(-20), R::Gain(E::Influence, -15)]),
            ("Promise treaty renegotiation", &[R::Cohesion(-6), R::Group(G::Business, -6), R::Party(10), R::Wing(Wing::OldGuard, 5)]),
        ]),
    ],
};
