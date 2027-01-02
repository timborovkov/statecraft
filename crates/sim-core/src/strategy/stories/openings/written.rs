//! First situations told in words written for one country each.
//!
//! These are words, not rules. Each tells one of the shared situations, opens only where
//! that situation is measured, and answers with the kinds of effects, prices and sizes that
//! the shared stories use.
//!
//! The scene comes from the table, as in every first situation. What a first card says
//! beyond it is listed with its sources in `docs/start-of-2000.md`.
use super::super::prelude::*;
use super::super::*;
use super::{Opening, Telling};

#[rustfmt::skip]
pub(super) static TELLINGS: &[Telling] = &[
    Telling { of: "day_clinic", opening: Opening { chain: "gbr_winter", goals: &["gbr_hospitals"], ahead: "The bill for the winter reaches your desk in a few weeks." } },
    Telling { of: "day_surplus", opening: Opening { chain: "usa_first_surplus", goals: &["usa_lockbox", "usa_tax_cut"], ahead: "Congress answers with its own plan in a few weeks." } },
    Telling { of: "day_door", opening: Opening { chain: "chn_first_terms", goals: &["chn_2", "chn_movers"], ahead: "The ministries report again in a few weeks." } },
    Telling { of: "day_case", opening: Opening { chain: "jpn_first_bucket", goals: &["jpn_no_atoms", "jpn_reactors"], ahead: "The inspectors report in a few weeks." } },
    Telling { of: "day_storm", opening: Opening { chain: "fra_first_forests", goals: &["fra_regions", "fra_constellation"], ahead: "The first bills arrive in a few weeks." } },
    Telling { of: "day_surplus", opening: Opening { chain: "deu_first_papers", goals: &["deu_new_germans", "deu_leitkultur"], ahead: "The first counts arrive in a few weeks." } },
    Telling { of: "day_debts", opening: Opening { chain: "bra_first_debts", goals: &["bra_slim_state", "bra_strong_state", "bra_open_shop"], ahead: "The governors reply in a few weeks." } },
    Telling { of: "day_storm", opening: Opening { chain: "ind_first_coast", goals: &["ind_strong_centre", "ind_farm_laws", "ind_schools"], ahead: "The coast reports again in a few weeks." } },
    Telling { of: "day_change", opening: Opening { chain: "rus_first_office", goals: &["rus_1", "rus_tycoons"], ahead: "The campaign begins in earnest in a few weeks." } },
    Telling { of: "day_vote", opening: Opening { chain: "irn_first_names", goals: &["irn_spring", "irn_1"], ahead: "The lists are final in a few weeks." } },
    Telling { of: "day_income", opening: Opening { chain: "sau_first_barrel", goals: &["sau_beyond", "sau_high_price"], ahead: "The next meeting of the producers is in a few weeks." } },
    Telling { of: "day_case", opening: Opening { chain: "zaf_first_arms", goals: &["zaf_commission", "zaf_corvettes", "zaf_ploughshares"], ahead: "Parliament returns to the contracts in a few weeks." } },
    Telling { of: "day_case", opening: Opening { chain: "cub_first_boats", goals: &["cub_2", "cub_3", "cub_tourists"], ahead: "News from the other side of the strait comes in a few weeks." } },
    Telling { of: "day_vote", opening: Opening { chain: "mex_first_campus", goals: &["mex_university", "mex_1"], ahead: "The campaign reaches the campus in a few weeks." } },
    Telling { of: "day_hunger", opening: Opening { chain: "prk_first_ration", goals: &["prk_open_kitchens", "prk_closed_door"], ahead: "The next ration is counted in a few weeks." } },
    Telling { of: "day_storm", opening: Opening { chain: "tur_first_tents", goals: &["tur_quake", "tur_seismic"], ahead: "The builders report in a few weeks." } },
    Telling { of: "day_surplus", opening: Opening { chain: "nld_first_vows", goals: &["nld_courses"], ahead: "Parliament reads the bill in a few weeks." } },
    Telling { of: "day_vote", opening: Opening { chain: "esp_first_silence", goals: &["esp_talks", "esp_police"], ahead: "The next news from the north comes in a few weeks." } },
    Telling { of: "day_surplus", opening: Opening { chain: "swe_first_parish", goals: &["swe_church", "swe_common_school"], ahead: "The municipalities report in a few weeks." } },
    Telling { of: "day_work", opening: Opening { chain: "ita_first_suitcase", goals: &["ita_3", "ita_clans"], ahead: "The south answers in a few weeks." } },
    Telling { of: "day_border", opening: Opening { chain: "kor_first_hills", goals: &["kor_2", "kor_guns_north"], ahead: "The next signal from the north comes in a few weeks." } },
    Telling { of: "day_surplus", opening: Opening { chain: "can_first_repair", goals: &["can_medicare", "can_debt_first"], ahead: "The provinces answer in a few weeks." } },
    Telling { of: "day_work", opening: Opening { chain: "egy_first_mills", goals: &["egy_keep_mills", "egy_sell_mills", "egy_3"], ahead: "The mill towns report in a few weeks." } },
    Telling { of: "day_soldiers", opening: Opening { chain: "pak_first_orders", goals: &["pak_elections", "pak_uniform", "pak_barracks"], ahead: "The judges and the banks answer in a few weeks." } },
    Telling { of: "day_europe", opening: Opening { chain: "pol_first_fields", goals: &["pol_family_farm", "pol_large_farm"], ahead: "The farmers answer in a few weeks." } },
    Telling { of: "day_vote", opening: Opening { chain: "fin_first_winter", goals: &["fin_constitution", "fin_palace"], ahead: "The new rules come into force in a few weeks." } },
    Telling { of: "day_debts", opening: Opening { chain: "ukr_first_wages", goals: &["ukr_1", "ukr_cash_only", "ukr_open_sale"], ahead: "The creditors and the miners answer in a few weeks." } },
    Telling { of: "day_work", opening: Opening { chain: "arg_first_blocks", goals: &["arg_wages", "arg_3", "arg_unions"], ahead: "The provinces answer in a few weeks." } },
    Telling { of: "day_war", opening: Opening { chain: "cod_first_lines", goals: &["cod_talks", "cod_1"], ahead: "The observers report in a few weeks." } },
    Telling { of: "day_hunger", opening: Opening { chain: "eth_first_season", goals: &["eth_2", "eth_border_court", "eth_own_line"], ahead: "The mediators return in a few weeks." } },
    Telling { of: "day_europe", opening: Opening { chain: "grc_first_drachma", goals: &["grc_euro", "grc_keep_drachma"], ahead: "The figures go to Brussels in a few weeks." } },
    Telling { of: "day_peoples", opening: Opening { chain: "idn_first_islands", goals: &["idn_moluccas", "idn_aceh_talks", "idn_aceh_war"], ahead: "Both provinces report in a few weeks." } },
    Telling { of: "day_income", opening: Opening { chain: "kaz_first_steppe", goals: &["kaz_fund", "kaz_baikonur", "kaz_state_oil"], ahead: "The first payments arrive in a few weeks." } },
    Telling { of: "day_soldiers", opening: Opening { chain: "mmr_first_gates", goals: &["mmr_lady", "mmr_1"], ahead: "The delegation comes back in a few weeks." } },
    Telling { of: "day_door", opening: Opening { chain: "vnm_first_treaty", goals: &["vnm_washington", "vnm_partners", "vnm_3"], ahead: "The comrades answer in a few weeks." } },
    Telling { of: "day_storm", opening: Opening { chain: "srb_first_bridges", goals: &["srb_3", "srb_refugees", "srb_kosovo"], ahead: "The first repairs are judged in a few weeks." } },
];

pub(super) static CHAINS: &[Chain] = &[
    // ---- United Kingdom ----------------------------------------------------------
    chain("gbr_winter", "A Winter of Flu", Nation("GBR"), &[], &[
        step("beds", "The Hospitals Are Full", "medic",
            "{scene} Hospitals do few planned operations, to keep beds free for emergencies, and intensive care is under strain. Your government promised to shorten the waiting lists by 100,000 patients. The health secretary asks where the beds should come from.",
            &[
                choose("Pay for more beds and nurses", "Open closed wards at once with money from the reserve. The Treasury and business warn of a habit.")
                    .pay(10, 6).does(&[Now(Approval, 2), Mood(Of::Professionals, 6), Mood(Of::Business, -4)]).mark("gbr_winter_paid").then("bill", 30, 40),
                choose("Rent beds in private hospitals", "Quick and cheaper, but the health unions call it the start of a sale.")
                    .pay(0, 3).does(&[Now(Approval, 1), Mood(Of::Business, 5), Mood(Of::Labour, -7)]).mark("gbr_winter_private").then("bill", 30, 40),
                choose("Put off all planned operations", "It frees beds today and costs nothing. Patients who have waited for months wait longer, and the promise is in danger.")
                    .does(&[Mood(Of::Professionals, 4), Now(Approval, -3), Legit(-2)]).mark("gbr_winter_queue").then("bill", 30, 40),
                choose("Say that the hospitals are coping", "Change nothing and hope that the flu passes soon.")
                    .odds(45, Desk, &[], &[Now(Approval, 2)], &[Now(Approval, -5), Legit(-4), Mood(Of::Professionals, -6)]).mark("gbr_winter_calm").then("bill", 30, 40),
            ]),
        step("bill", "The Bill for the Winter", "coins",
            "The worst of the flu is over, and the hospitals add up what it cost them. Doctors say that next winter will be the same without lasting money. Britain spends a smaller share of its income on health than most of its neighbours. The Treasury asks who should pay for more.",
            &[
                choose("Raise a tax for the hospitals", "Everyone in work pays a little more, and all of it goes to health.")
                    .pay(10, 0).does(&[For(PublicMood, 2, 900), Mood(Of::Professionals, 6), Votes(-6), Mood(Of::Business, -6)]),
                choose("Take it from other ministries", "No new tax, but schools, roads and offices lose what the hospitals gain.")
                    .does(&[For(PublicMood, 1, 720), Now(Administration, -1), Mood(Of::CivilService, -6)]),
                choose("Demand reform before money", "Hospitals that work faster are paid more. It may shorten the queue or start a quarrel with the doctors.")
                    .odds(45, Desk, &[(Did("gbr_winter_private"), 8, "private hospitals already share the work")], &[Now(Administration, 1), Now(Approval, 3)], &[Mood(Of::Professionals, -8), Mood(Of::Labour, -5), Now(Approval, -2)]),
                choose("Keep to the spending plan", "The budget stays sound, and next winter is a risk.")
                    .does(&[Mood(Of::Business, 5), Mood(Of::Professionals, -6), Now(Approval, -2)]),
            ]).echo(&[
                (Did("gbr_winter_paid"), "The extra wards saved lives, and nobody wants to be the one who closes them again."),
                (Did("gbr_winter_private"), "The rented beds were a help. The unions want to know when the contracts end."),
                (Did("gbr_winter_queue"), "The operations put off in January have made the waiting lists longer, and the newspapers count them."),
                (Did("gbr_winter_calm"), "Few have forgotten that you called it coping."),
            ]),
    ]),
    chain("usa_first_surplus", "Whose Money Is It?", Nation("USA"), &[], &[
        step("first", "The Budget Surplus", "coins", "{scene} The budget for the coming year must go to Congress soon. Pensioners, taxpayers and creditors have all sent their calculations, and each of them has already spent the whole sum.", &[
                choose("Set it aside for pensions", "Lock the money away for the years in which a large generation retires.")
                    .pay(10, 0).does(&[For(PublicMood, 1, 720), Mood(Of::Business, -4)]).mark("usa_first_surplus_a").then("next", 30, 45),
                choose("Give it back to the taxpayers", "A tax cut is easy to explain. The budget office asks what happens when the good years end.")
                    .pay(10, 6).does(&[Now(Approval, 3), Mood(Of::Business, 6), Mood(Of::Labour, -5)]).mark("usa_first_surplus_b").then("next", 30, 45),
                choose("Pay back the national debt", "Nobody marches for it, and nobody regrets it later.")
                    .pay(0, 8).does(&[For(Income, 3, 1800), Now(Approval, -1), Mood(Of::Business, 4)]).mark("usa_first_surplus_c").then("next", 30, 45),
                choose("Leave the first move to Congress", "Let the other side say first what it wants, and keep the pen in your hand.")
                    .does(&[Now(LegislativeSupport, 1), Now(Approval, -1)]).mark("usa_first_surplus_d").then("next", 30, 45),
            ]),
        step("next", "The Answer from Congress", "bank", "The committees have finished their own budget. It has more pages than yours, and the surplus has been spent in it twice. Your advisers see one chance for a deal before the campaign for the next election swallows everything.", &[
                choose("Meet the leaders in private", "Offer something to each side, and tell nobody who gave way first.")
                    .pay(10, 0).does(&[Now(LegislativeSupport, 3), Mood(Of::CivilService, 4), Mood(Of::Civic, -4)]),
                choose("Take the case to the country", "Travel for a week and ask the voters to call their members of Congress.")
                    .odds(50, Home, &[], &[Now(Approval, 4), Now(LegislativeSupport, 2)], &[Now(Approval, -3), Now(LegislativeSupport, -2)]),
                choose("Sign what they send you", "It is not your plan, but the year has a budget.")
                    .does(&[Now(Approval, -1), Legit(1)]),
            ]).echo(&[
                (Did("usa_first_surplus_a"), "The pension fund you asked for has survived as a footnote."),
                (Did("usa_first_surplus_b"), "Your tax cut has grown on the way, and so has its price."),
                (Did("usa_first_surplus_c"), "Your repayment has been cut in half, to pay for roads in the right districts."),
                (Did("usa_first_surplus_d"), "Congress has filled the silence that you left."),
            ]),
    ]),
    chain("chn_first_terms", "The Price of the Door", Nation("CHN"), &[], &[
        step("first", "The Terms of Entry", "globe", "{scene} The provinces have begun to read the small print. State factories and small farms will meet foreign prices, and the ministries want to know who will be protected, and for how long.", &[
                choose("Prepare the farmers first", "Pay for better seed and storage before cheap grain arrives.")
                    .pay(0, 8).does(&[Now(FoodCapacity, 2), Mood(Of::Farmers, 6), Mood(Of::Labour, -3)]).mark("chn_first_terms_a").then("next", 30, 45),
                choose("Let the weak factories close", "Do it now, before foreign firms do it for you. The workers will not wait quietly.")
                    .pay(10, 0).does(&[For(Income, 6, 900), Mood(Of::Business, 5), Mood(Of::Labour, -8), Unrest(2)]).mark("chn_first_terms_b").then("next", 30, 45),
                choose("Send industry to the west", "Offer land and cheap loans to firms that move inland.")
                    .pay(0, 8).does(&[Now(Administration, 1), People(Folk::Farmers, 4), Mood(Of::Business, 2), Mood(Of::Labour, -3)]).mark("chn_first_terms_c").then("next", 30, 45),
                choose("Leave the small print to the provinces", "They know their factories. They also know how to hide them.")
                    .does(&[Mood(Of::CivilService, 3), Legit(-2)]).mark("chn_first_terms_d").then("next", 30, 45),
            ]),
        step("next", "Reports from the Provinces", "scroll", "The first reports have come in from the provinces, and every one of them says that everything is prepared. The inspectors who travelled without notice tell another story, of closed gates and unpaid pensions.", &[
                choose("Pay the pensions from the centre", "A worker who is paid does not stand at the factory gate.")
                    .pay(0, 8).does(&[Mood(Of::Labour, 7), Unrest(-3), Mood(Of::Business, -3)]),
                choose("Punish the false reports", "Two governors will be made an example. The others will write more carefully.")
                    .pay(10, 0).does(&[Now(Administration, 2), Mood(Of::CivilService, -5)]),
                choose("Print the good reports", "The country needs confidence, and the inspectors need a holiday.")
                    .does(&[Legit(-2), Mood(Of::CivilService, 2)]),
            ]).echo(&[
                (Did("chn_first_terms_a"), "The new seed has reached the farms, and some of it has been planted."),
                (Did("chn_first_terms_b"), "The closed factories stand empty, and their workers do not go home."),
                (Did("chn_first_terms_c"), "The first trucks have gone west, with machines and with doubts."),
                (Did("chn_first_terms_d"), "Each province has read the treaty in its own way."),
            ]),
    ]),
    chain("jpn_first_bucket", "The Bucket at the Plant", Nation("JPN"), &[], &[
        step("first", "After the Accident", "warning", "{scene} The towns beside the other plants now ask what else is written down in one way and done in another. The power companies ask you to say that this was one firm, on one day.", &[
                choose("Inspect every plant without notice", "Send the inspectors tonight. Some plants may have to stop.")
                    .pay(10, 4).does(&[Legit(4), Now(EnergyCapacity, -1), Mood(Of::Business, -4)]).mark("jpn_first_bucket_a").then("next", 30, 45),
                choose("Let the towns read the files", "Mayors get the right to see every report. The industry calls it panic by post.")
                    .pay(10, 0).does(&[Mood(Of::Civic, 7), Legit(3), Mood(Of::Business, -5)]).mark("jpn_first_bucket_b").then("next", 30, 45),
                choose("Pay the neighbours of the plant", "Medical checks and money for everybody who lived near it.")
                    .pay(0, 6).does(&[Now(Approval, 3), People(Folk::Farmers, 3), Mood(Of::Business, -4)]).mark("jpn_first_bucket_c").then("next", 30, 45),
                choose("Call it the fault of one firm", "Its licence can go, and the other plants go on working.")
                    .does(&[Mood(Of::Business, 4), Now(Approval, -3)]).mark("jpn_first_bucket_d").then("next", 30, 45),
            ]),
        step("next", "What the Inspectors Found", "detective", "The report is on your desk, and it is thicker than the industry hoped. No other plant used buckets, but in several of them the rule book had not been opened for years. New reactors are waiting for permission.", &[
                choose("Make the inspectors independent", "A new office that no ministry can call before breakfast.")
                    .pay(12, 4).does(&[Now(Administration, 2), Legit(4), Mood(Of::Business, -4)]),
                choose("Approve the new reactors", "The country has little oil, and it needs the power. The towns will need convincing.")
                    .pay(0, 8).does(&[Now(EnergyCapacity, 2), Now(Approval, -3), Mood(Of::Business, 5)]),
                choose("File the report", "It will be easy to find, for whoever asks for it by number.")
                    .does(&[Legit(-3), Mood(Of::CivilService, 2)]),
            ]).echo(&[
                (Did("jpn_first_bucket_a"), "The night visits are still talked about in every control room."),
                (Did("jpn_first_bucket_b"), "The mayors have read the files, and they have questions."),
                (Did("jpn_first_bucket_c"), "The neighbours of the plant have been examined, and they want to see the results."),
                (Did("jpn_first_bucket_d"), "The one firm has lost its licence, and nobody quite believes the rest."),
            ]),
    ]),
    chain("fra_first_forests", "After the Storms", Nation("FRA"), &[], &[
        step("first", "The Trees Are Down", "lightning", "{scene} Crews from the power company work day and night, and villages have spent the turn of the year by candlelight. The mayors ask who is in charge.", &[
                choose("Send the army with saws and generators", "Soldiers clear the roads, and the villages have light again.")
                    .pay(0, 6).does(&[Now(Approval, 3), Mood(Of::Security, 3), Now(Readiness, -2)]).mark("fra_first_forests_a").then("next", 30, 45),
                choose("Pay the owners of the forests", "Buy the fallen wood before it rots and prices collapse.")
                    .pay(0, 8).does(&[Mood(Of::Farmers, 8), Now(Approval, 1), Mood(Of::Civic, -3)]).mark("fra_first_forests_b").then("next", 30, 45),
                choose("Put the power lines underground", "It costs a fortune, and the next storm will find nothing to blow down.")
                    .pay(0, 14).does(&[Now(EnergyCapacity, 2), Now(Administration, 1)]).mark("fra_first_forests_c").then("next", 30, 45),
                choose("Thank the crews and wait", "They are doing what can be done, and you say so on television.")
                    .does(&[Now(Approval, -2), Mood(Of::Labour, 3)]).mark("fra_first_forests_d").then("next", 30, 45),
            ]),
        step("next", "The Bill for Two Nights", "coins", "The lights are on again, and the insurers have finished counting. The foresters say that a wood needs a hundred years and a decision. The mayors have formed an association, which is seldom a good sign.", &[
                choose("Plant mixed forests", "It is slower and dearer than pine, and it stands up better.")
                    .pay(0, 8).does(&[For(PublicMood, 1, 900), Mood(Of::Farmers, 4), Mood(Of::Business, -3)]),
                choose("Give the regions a fund of their own", "Next time they will not have to ask the capital. They will not have to thank it either.")
                    .pay(10, 6).does(&[Now(Administration, 1), Mood(Of::Civic, 6), Mood(Of::CivilService, -4)]),
                choose("Let the insurers settle it", "That is what they are for, as they themselves used to say.")
                    .does(&[Mood(Of::Business, 2), Mood(Of::Farmers, -5)]),
            ]).echo(&[
                (Did("fra_first_forests_a"), "The villages remember the soldiers who came with generators."),
                (Did("fra_first_forests_b"), "The sawmills are full of wood that belongs to the state."),
                (Did("fra_first_forests_c"), "The first trench has been dug, and the first road closed for it."),
                (Did("fra_first_forests_d"), "The crews were thanked, and they would have liked to be paid."),
            ]),
    ]),
    chain("deu_first_papers", "Born Here", Nation("DEU"), &[], &[
        step("first", "The New Law Begins", "user", "{scene} Those who grow up with two passports must later choose one of them. The registry offices ask what they should tell the parents, and the states ask who pays for it.", &[
                choose("Invite the families", "Letters in several languages, longer hours, and a ceremony in every town hall.")
                    .pay(8, 4).does(&[People(Folk::Minorities, 8), Mood(Of::Civic, 4), Mood(Of::CivilService, -3)]).mark("deu_first_papers_a").then("next", 30, 45),
                choose("Pay for language classes", "Whoever wants the passport gets the lessons too.")
                    .pay(0, 8).does(&[Now(Administration, 1), People(Folk::Minorities, 4), Mood(Of::Business, 3), Mood(Of::Civic, -3)]).mark("deu_first_papers_b").then("next", 30, 45),
                choose("Ask for a pledge to the constitution", "It reassures the doubters and annoys those who were born here.")
                    .pay(8, 0).does(&[Now(Approval, 2), People(Folk::Minorities, -5)]).mark("deu_first_papers_c").then("next", 30, 45),
                choose("Let the offices find their own way", "There are many of them, and each will find a different one.")
                    .does(&[Mood(Of::CivilService, -3), Legit(-1)]).mark("deu_first_papers_d").then("next", 30, 45),
            ]),
        step("next", "The First Month", "house", "The offices have sent their first figures. In some towns there are queues, in others nobody has come. Opponents of the law collect signatures on market squares, a few steps from the ceremony.", &[
                choose("Go to a ceremony yourself", "Shake every hand, and answer every question.")
                    .pay(8, 0).does(&[Now(Approval, 2), People(Folk::Minorities, 6), Now(LegislativeSupport, -2)]),
                choose("Offer the opposition a law on immigration", "One set of rules for all who come, made by both sides.")
                    .odds(45, Desk, &[], &[Now(LegislativeSupport, 4), Legit(4)], &[Now(LegislativeSupport, -3), Now(Approval, -2)]),
                choose("Let the law speak for itself", "It has paragraphs enough.")
                    .does(&[Now(Approval, -1), Legit(1)]),
            ]).echo(&[
                (Did("deu_first_papers_a"), "The letters have worked, and the town halls have run out of flowers."),
                (Did("deu_first_papers_b"), "The language classes are full, and the waiting list is longer."),
                (Did("deu_first_papers_c"), "Many who were born here ask why they alone must sign a pledge."),
                (Did("deu_first_papers_d"), "The same question gets a different answer in every town."),
            ]),
    ]),
    chain("bra_first_debts", "The States Cannot Pay", Nation("BRA"), &[], &[
        step("first", "The Governors at the Door", "briefcase", "{scene} Several governors say that they cannot pay both their workers and their debts to the federal government. A bill that would bind everybody to a balanced budget lies in Congress.", &[
                choose("Push the bill through", "A governor who overspends would have to answer in court.")
                    .pay(14, 0).does(&[Now(Administration, 2), Mood(Of::Business, 6), Mood(Of::Labour, -5)]).mark("bra_first_debts_a").then("next", 30, 45),
                choose("Lower what the states owe each month", "They can pay their teachers again, and they will ask for more next year.")
                    .pay(0, 10).does(&[Mood(Of::Labour, 6), Now(LegislativeSupport, 3), Mood(Of::Business, -3)]).mark("bra_first_debts_b").then("next", 30, 45),
                choose("Trade help for the sale of state banks", "They get money now, and lose the banks that lent to their friends.")
                    .pay(6, 4).does(&[For(Income, 3, 1200), Now(LegislativeSupport, -2), Mood(Of::Business, 5)]).mark("bra_first_debts_c").then("next", 30, 45),
                choose("Remind them of their signatures", "They promised to pay. You promise nothing.")
                    .does(&[Now(LegislativeSupport, -2), Mood(Of::Business, 2)]).mark("bra_first_debts_d").then("next", 30, 45),
            ]),
        step("next", "The Governors Reply", "envelope", "The governors have written one letter together, which has not happened for years. They accept a rule in principle and reject it in every detail. The markets have read the letter too.", &[
                choose("Write the rule with them", "It will have exceptions, and it will have their names under it.")
                    .pay(10, 0).does(&[Now(LegislativeSupport, 3), Now(Administration, 1), Mood(Of::Business, -5)]),
                choose("Hold back their share of the taxes", "It is legal, and it is quick. Hospitals will feel it first.")
                    .does(&[For(Income, 6, 540), Mood(Of::Professionals, -7), Now(Approval, -2)]),
                choose("Thank them for the letter", "The debts stay where they are, and so do the governors.")
                    .does(&[Now(Prestige, -1), Mood(Of::Business, -2)]),
            ]).echo(&[
                (Did("bra_first_debts_a"), "The bill has frightened exactly those it was meant for."),
                (Did("bra_first_debts_b"), "The teachers have been paid, and the next request has arrived."),
                (Did("bra_first_debts_c"), "Two state banks are for sale, and their old customers are nervous."),
                (Did("bra_first_debts_d"), "The reminder has been answered with a reminder."),
            ]),
    ]),
    chain("ind_first_coast", "After the Cyclone", Nation("IND"), &[], &[
        step("first", "The Coast of Orissa", "boat", "{scene} Salt water has covered the fields, and the seed for the next season is gone. The state asks for money, the villages ask for roofs, and fishermen ask why the warning never reached them.", &[
                choose("Build shelters on pillars", "A school on dry days, and a refuge when the sea comes.")
                    .pay(0, 8).does(&[Now(Administration, 1), For(PublicMood, 1, 900), Mood(Of::Farmers, -4)]).mark("ind_first_coast_a").then("next", 30, 45),
                choose("Give seed and cattle to every farm", "Families that can plant do not leave for the cities.")
                    .pay(0, 8).does(&[Now(FoodCapacity, 2), Mood(Of::Farmers, 6), Mood(Of::Labour, -3)]).mark("ind_first_coast_b").then("next", 30, 45),
                choose("Send the relief through the state", "It is quick on paper. Along the road it passes through many hands.")
                    .pay(6, 2).does(&[Now(LegislativeSupport, 2), Legit(-2), Now(Approval, 1)]).mark("ind_first_coast_c").then("next", 30, 45),
                choose("Praise the courage of the coast", "Words travel fast, and they weigh little.")
                    .does(&[Now(Approval, -3), Mood(Of::Civic, -2)]).mark("ind_first_coast_d").then("next", 30, 45),
            ]),
        step("next", "The Lists of the Missing", "scroll", "Relief workers have counted again, village by village, and their lists do not match those of the officials. Some villages have received everything twice, and others are not on any list at all.", &[
                choose("Let the villages check the lists", "Read them aloud under the tree, with everybody present.")
                    .pay(8, 0).does(&[Legit(4), Mood(Of::Civic, 6), Mood(Of::CivilService, -4)]),
                choose("Set up a warning service", "Radios, sirens and a person in every village who has to answer.")
                    .pay(0, 6).does(&[Now(Administration, 1), Now(Approval, 2), Mood(Of::CivilService, -3)]),
                choose("Accept the official figure", "A number is a number, and the file can be closed.")
                    .does(&[Legit(-3), Mood(Of::CivilService, 3)]),
            ]).echo(&[
                (Did("ind_first_coast_a"), "The first shelters stand in the mud, taller than any temple nearby."),
                (Did("ind_first_coast_b"), "The fields are green again where the salt has gone."),
                (Did("ind_first_coast_c"), "Much of the money has arrived, and nobody knows exactly where."),
                (Did("ind_first_coast_d"), "The coast remembers your speech, word for word."),
            ]),
    ]),
    chain("rus_first_office", "The Acting President", Nation("RUS"), &[], &[
        step("first", "The First Morning in Office", "crown", "{scene} You hold the office for now, and the voters will decide whether you keep it. Pensioners have waited months for their money, and the generals want a free hand in the mountains.", &[
                choose("Pay the pensions that are owed", "Everybody gets the months that are missing, before the vote.")
                    .pay(0, 12).does(&[Now(Approval, 4), People(Folk::Pensioners, 8)]).mark("rus_first_office_a").then("next", 30, 45),
                choose("Visit the troops in the south", "It shows resolve, and it ties your name to the war.")
                    .pay(8, 0).does(&[Mood(Of::Security, 7), Now(Approval, 2), Now(Prestige, -2)]).mark("rus_first_office_b").then("next", 30, 45),
                choose("Invite the governors for tea", "Promise them peace and quiet, if they bring you their regions.")
                    .pay(10, 0).does(&[Now(LegislativeSupport, 4), Mood(Of::Civic, -4)]).mark("rus_first_office_c").then("next", 30, 45),
                choose("Change nothing before the vote", "A calm face costs nothing. The questions remain.")
                    .does(&[Now(EliteSupport, 1), Now(Approval, -2)]).mark("rus_first_office_d").then("next", 30, 45),
            ]),
        step("next", "The Owners of the Channels", "megaphone", "The campaign has begun, and the men who own the television channels have asked for a talk. They offer friendly evenings, and they remember who was helped the last time. The ballot papers are at the printer.", &[
                choose("Refuse, and ask for their tax files", "Everybody will understand the message, above all those who did not get one.")
                    .pay(12, 0).does(&[Legit(3), Mood(Of::Business, -8), Now(Approval, 3)]),
                choose("Accept their help", "The evenings will be friendly. So will the bill.")
                    .does(&[Mood(Of::Business, 7), Legit(-4), Now(Approval, 2)]),
                choose("Say that you will think about it", "It is an answer that can be broadcast by all channels.")
                    .does(&[Mood(Of::Business, -2)]),
            ]).echo(&[
                (Did("rus_first_office_a"), "The pensions have arrived, and people have told their neighbours."),
                (Did("rus_first_office_b"), "The pictures from the front are shown every evening, and so are the lists of names."),
                (Did("rus_first_office_c"), "The governors keep their word, as far as anybody can count."),
                (Did("rus_first_office_d"), "Everybody has noticed that nothing has changed."),
            ]),
    ]),
    chain("irn_first_names", "Who May Stand", Nation("IRN"), &[], &[
        step("first", "The Lists of the Council", "gavel", "{scene} Thousands have put down their names, and reformers and conservatives both expect the other side to be favoured. The interior ministry has to run the vote and asks for your line.", &[
                choose("Ask the council for written reasons", "Whoever is struck off should at least learn why.")
                    .pay(12, 0).does(&[Mood(Of::Civic, 7), Legit(3), Mood(Of::Faith, -5)]).mark("irn_first_names_a").then("next", 30, 45),
                choose("Talk to the jurists in private", "A few names may come back, and nobody will hear how.")
                    .pay(8, 0).does(&[Now(EliteSupport, 1), Mood(Of::Civic, 2), Mood(Of::Faith, 1), Legit(-2)]).mark("irn_first_names_b").then("next", 30, 45),
                choose("Promise clean counting", "You cannot choose the names, but you can guard the boxes.")
                    .pay(0, 4).does(&[Now(Administration, 1), Legit(3), Mood(Of::CivilService, -3)]).mark("irn_first_names_c").then("next", 30, 45),
                choose("Leave the lists alone", "The rules give them this right, and you respect the rules.")
                    .does(&[Mood(Of::Faith, 4), Mood(Of::Civic, -5)]).mark("irn_first_names_d").then("next", 30, 45),
            ]),
        step("next", "The Last Rally", "newspaper", "The campaign is nearly over, and it has been louder than anybody expected. Newspapers print what was whispered a year ago, and the courts have started to read them closely. Students ask whether you will protect the press.", &[
                choose("Defend the newspapers", "Say in public that a free word is not a crime.")
                    .pay(12, 0).does(&[Mood(Of::Civic, 8), Now(Prestige, 3), Mood(Of::Faith, -7)]),
                choose("Ask the editors for care", "A softer tone until the vote is over, as a favour.")
                    .pay(6, 0).does(&[Mood(Of::Civic, -2), Mood(Of::Faith, 4), Unrest(-2)]),
                choose("Call it a matter for the courts", "You have no part in it, and that will be noticed.")
                    .does(&[Mood(Of::Civic, -5), Mood(Of::Faith, 2)]),
            ]).echo(&[
                (Did("irn_first_names_a"), "The council has given its reasons, and the reasons have been printed."),
                (Did("irn_first_names_b"), "Some names have come back, and everybody pretends not to wonder."),
                (Did("irn_first_names_c"), "The ballot boxes have been counted twice before anything lies in them."),
                (Did("irn_first_names_d"), "Those who were struck off speak at every rally they are allowed to attend."),
            ]),
    ]),
    chain("sau_first_barrel", "The Lesson of the Low Price", Nation("SAU"), &[], &[
        step("first", "The Price of a Barrel", "drop", "{scene} The price has recovered since, and the ministries have started to spend again. The oil minister asks how much of the good year should be kept for a bad one.", &[
                choose("Save a part of every barrel", "A reserve that no ministry can open without your seal.")
                    .pay(10, 0).does(&[For(Income, 6, 1200), Now(EliteSupport, -1)]).mark("sau_first_barrel_a").then("next", 30, 45),
                choose("Pay the debts to builders and farmers", "Many of them have waited since the price fell.")
                    .pay(0, 8).does(&[Mood(Of::Business, 6), Mood(Of::Farmers, 4), Mood(Of::Labour, -3)]).mark("sau_first_barrel_b").then("next", 30, 45),
                choose("Create work for the young", "Training and posts for graduates who have waited for years.")
                    .pay(0, 8).does(&[People(Folk::Students, 7), Mood(Of::Labour, 4), Mood(Of::Business, -4)]).mark("sau_first_barrel_c").then("next", 30, 45),
                choose("Spend as before", "The price is good, and nobody likes to hear about the next fall.")
                    .does(&[Now(EliteSupport, 1), Mood(Of::Professionals, -3)]).mark("sau_first_barrel_d").then("next", 30, 45),
            ]),
        step("next", "The Producers Meet", "globe", "The other producers want to talk about quotas before spring. Buyers abroad call the price too high, and neighbours call it too low. As the largest seller, you will be blamed for whatever is decided.", &[
                choose("Propose a price band", "More oil when it is dear, less when it is cheap, and rules that everybody can read.")
                    .pay(12, 0).does(&[Now(Prestige, 4), For(Income, 3, 900), Mood(Of::Business, -4)]),
                choose("Pump a little more", "Friends abroad will be grateful, and the price will slip.")
                    .does(&[Now(Prestige, 5), For(Income, -3, 540), Mood(Of::Business, -4)]),
                choose("Say nothing before the meeting", "The market will guess, and it will guess every day.")
                    .does(&[Now(Prestige, -2)]),
            ]).echo(&[
                (Did("sau_first_barrel_a"), "The first barrels have been saved, and three ministries have asked for the key."),
                (Did("sau_first_barrel_b"), "The builders have been paid, and cranes move again."),
                (Did("sau_first_barrel_c"), "The first graduates have started work, and their brothers are applying."),
                (Did("sau_first_barrel_d"), "The money of the good months has already found its way."),
            ]),
    ]),
    chain("zaf_first_arms", "The Arms Contracts", Nation("ZAF"), &[], &[
        step("first", "Ships and Questions", "anchor", "{scene} A member of parliament says that commissions have been paid. The navy says that its old ships are rusting. The clinics say what they could have done with the money.", &[
                choose("Open the files to the auditors", "Let them follow the money, wherever it went.")
                    .pay(12, 0).does(&[Legit(5), Mood(Of::Civic, 6), Now(EliteSupport, -2)]).mark("zaf_first_arms_a").then("next", 30, 45),
                choose("Cut the order in half", "Fewer ships, and a penalty for the change of mind.")
                    .pay(0, 8).does(&[Mood(Of::Professionals, 6), Now(Approval, 2), Mood(Of::Security, -6)]).mark("zaf_first_arms_b").then("next", 30, 45),
                choose("Demand factories in return", "The sellers promised jobs. Ask them to sign a date.")
                    .pay(8, 0).does(&[Mood(Of::Labour, 5), Mood(Of::Business, 3), Mood(Of::Security, -4)]).mark("zaf_first_arms_c").then("next", 30, 45),
                choose("Stand by the contracts", "They are signed, and the answer to every question is the same.")
                    .does(&[Mood(Of::Security, 4), Legit(-4)]).mark("zaf_first_arms_d").then("next", 30, 45),
            ]),
        step("next", "The Committee Sits", "gavel", "A committee of parliament has read the contracts, as far as it was allowed to see them. Its chair wants to call ministers as witnesses. Your party would prefer to deal with the matter among friends.", &[
                choose("Let the ministers testify", "In public, and under oath.")
                    .pay(12, 0).does(&[Legit(6), Now(LegislativeSupport, -3), Mood(Of::Civic, 5)]),
                choose("Appoint a judge to look into it", "It takes a year, and it looks serious.")
                    .pay(0, 4).does(&[Legit(2), Now(Approval, 1), Mood(Of::Security, -5)]),
                choose("Change the chair of the committee", "The new one will be less curious. The newspapers will be more so.")
                    .does(&[Now(LegislativeSupport, 2), Legit(-6)]),
            ]).echo(&[
                (Did("zaf_first_arms_a"), "The auditors have found that some of the pages are missing."),
                (Did("zaf_first_arms_b"), "The sellers have sent the bill for the ships that you did not want."),
                (Did("zaf_first_arms_c"), "The promised factories have a date now, but no address."),
                (Did("zaf_first_arms_d"), "You have given the same answer so often that children can repeat it."),
            ]),
    ]),
    chain("cub_first_boats", "The Boy from the Sea", Nation("CUB"), &[], &[
        step("first", "A Boy on the Other Side", "boat", "{scene} In November a small boat sank on its way to Florida. A boy of five was pulled from the sea, and his father here wants him back. Crowds have gathered on both sides of the strait.", &[
                choose("March for his return", "A million people on the sea wall, day after day.")
                    .pay(8, 4).does(&[Now(EliteSupport, 1), Now(Approval, 3), Mood(Of::Labour, -2)]).mark("cub_first_boats_a").then("next", 30, 45),
                choose("Send the father with a lawyer", "Let one man ask for his son, and keep the flags at home.")
                    .pay(10, 0).does(&[Now(Prestige, 5), Legit(2), Mood(Of::Security, -3)]).mark("cub_first_boats_b").then("next", 30, 45),
                choose("Offer talks about the boats", "If families could visit, fewer would drown.")
                    .odds(40, Abroad, &[], &[Now(Prestige, 5), Now(Tension, -1)], &[Now(Prestige, -2), Now(EliteSupport, -1)]).mark("cub_first_boats_c").then("next", 30, 45),
                choose("Leave it to the courts over there", "You expect nothing from them, and you say so.")
                    .does(&[Now(Approval, -1), Now(EliteSupport, 1)]).mark("cub_first_boats_d").then("next", 30, 45),
            ]),
        step("next", "The Queue at the Bakery", "package", "The boy has filled the news for weeks, and the bread has become smaller in the meantime. Your ministers report that dollars from visitors and relatives now buy what the ration does not.", &[
                choose("Open more markets for farmers", "They may sell what is left after the state has had its share.")
                    .pay(8, 0).does(&[Now(FoodCapacity, 2), Mood(Of::Farmers, 6), Now(EliteSupport, -1)]),
                choose("Buy flour abroad", "It has to be paid in cash, and before it is shipped.")
                    .pay(0, 8).does(&[Now(Approval, 3), Unrest(-2), Mood(Of::Farmers, -4)]),
                choose("Blame the embargo", "It is true in part, and it does not fill a stomach.")
                    .does(&[Now(EliteSupport, 1), Now(Approval, -2)]),
            ]).echo(&[
                (Did("cub_first_boats_a"), "The marches go on, and the marchers have begun to ask about shoes."),
                (Did("cub_first_boats_b"), "The father has been seen on every screen, and he has said little."),
                (Did("cub_first_boats_c"), "The matter of the boats is still on the table between the two sides."),
                (Did("cub_first_boats_d"), "The courts over there are in no hurry."),
            ]),
    ]),
    chain("mex_first_campus", "A Year of Votes", Nation("MEX"), &[], &[
        step("first", "The Occupied University", "graduation", "{scene} At the largest university of the country students have been on strike since April 1999, first against fees and now against almost everything. Every candidate has an opinion, and the rector asks for your support.", &[
                choose("Offer to drop the fees for good", "It ends the first quarrel, and leaves a hole in the budget.")
                    .pay(0, 8).does(&[People(Folk::Students, 8), Mood(Of::Business, -3)]).mark("mex_first_campus_a").then("next", 30, 45),
                choose("Let everybody at the university vote", "A ballot on ending the strike, open to all who study and teach.")
                    .pay(10, 0).does(&[Legit(3), Mood(Of::Professionals, 5), Mood(Of::Civic, -4)]).mark("mex_first_campus_b").then("next", 30, 45),
                choose("Send in the police at dawn", "The campus would be free by noon. The pictures would stay for years.")
                    .odds(50, Force, &[], &[Mood(Of::Business, 5), Now(Approval, 2)], &[Unrest(5), Legit(-5), Mood(Of::Civic, -7)]).mark("mex_first_campus_c").then("next", 30, 45),
                choose("Call it a matter for the university", "It governs itself, as you like to point out this year.")
                    .does(&[Now(Approval, -2), Mood(Of::Professionals, -3)]).mark("mex_first_campus_d").then("next", 30, 45),
            ]),
        step("next", "Who Counts the Votes", "scales", "The campaign has left the campus and reached every village. The electoral institute asks for more observers, and party men in the countryside still hand out cement and chickens. They ask, politely, whether they should stop.", &[
                choose("Tell them to stop", "A clean vote, even if it is lost.")
                    .pay(12, 0).does(&[Legit(7), Now(Prestige, 4), Now(EliteSupport, -2)]),
                choose("Pay for more observers", "One in every polling place, with a good pair of shoes.")
                    .pay(0, 5).does(&[Legit(4), Now(Administration, 1), Mood(Of::CivilService, -3)]),
                choose("Say that you have seen no chickens", "It is a custom, and customs are old.")
                    .does(&[Legit(-5), Now(EliteSupport, 1)]),
            ]).echo(&[
                (Did("mex_first_campus_a"), "The fees are gone, and the students have found other demands."),
                (Did("mex_first_campus_b"), "The university has voted, and both sides claim the result."),
                (Did("mex_first_campus_c"), "What happened at the gates that morning is part of every speech."),
                (Did("mex_first_campus_d"), "The strike goes on, and the walls have been painted twice."),
            ]),
    ]),
    chain("prk_first_ration", "The Empty Bowl", Nation("PRK"), &[], &[
        step("first", "The Ration for January", "grains", "{scene} Foreign organisations offer grain and ask to see who eats it. The army asks for its share first. In the north the markets that nobody permitted sell what the state shops do not have.", &[
                choose("Let the foreigners see the kitchens", "They bring more grain if they may count the bowls.")
                    .pay(10, 0).does(&[Now(FoodCapacity, 2), Mood(Of::Security, -5), Now(EliteSupport, -1)]).mark("prk_first_ration_a").then("next", 30, 45),
                choose("Leave the markets in peace", "Nobody allows them, and nobody closes them.")
                    .does(&[People(Folk::Farmers, 5), Now(EliteSupport, -2), Unrest(-2)]).mark("prk_first_ration_b").then("next", 30, 45),
                choose("Feed the soldiers first", "The army stays loyal, and the villages look for roots.")
                    .pay(0, 4).does(&[Mood(Of::Security, 7), Unrest(3)]).mark("prk_first_ration_c").then("next", 30, 45),
                choose("Announce a good harvest", "It costs a sheet of paper.")
                    .does(&[Legit(-4), Mood(Of::Security, 1)]).mark("prk_first_ration_d").then("next", 30, 45),
            ]),
        step("next", "Seed for the Spring", "tractor", "The fields will be ready soon, and there is neither enough seed nor fuel. An old engineer has written that families would grow more on plots of their own. It was brave of him to sign the letter.", &[
                choose("Try the plots in one county", "Small enough to be called a mistake, if it has to be.")
                    .pay(8, 0).does(&[Now(FoodCapacity, 2), Mood(Of::Farmers, 6), Now(EliteSupport, -1)]),
                choose("Send the cities to the fields", "Clerks and pupils plant by hand, and sing on the way.")
                    .pay(0, 3).does(&[Now(FoodCapacity, 1), People(Folk::Clerks, -4), Mood(Of::Farmers, 2)]),
                choose("Put the letter in a drawer", "The engineer will be glad that nothing else happens.")
                    .does(&[Mood(Of::Professionals, -3)]),
            ]).echo(&[
                (Did("prk_first_ration_a"), "The foreigners have counted, and they have asked where the rest went."),
                (Did("prk_first_ration_b"), "The markets have grown, and now they have regular hours."),
                (Did("prk_first_ration_c"), "The barracks are fed, and the hospitals are not."),
                (Did("prk_first_ration_d"), "Everybody has read about the good harvest, on an empty stomach."),
            ]),
    ]),
    chain("tur_first_tents", "The Winter in the Tents", Nation("TUR"), &[], &[
        step("first", "After the Earthquakes", "house", "{scene} Whole streets fell because there was sand in the concrete and a stamp on the permit. The survivors want a warm room, and then they want the names.", &[
                choose("Bring prefabricated houses", "A small house with a stove for every family, before the snow is deep.")
                    .pay(0, 10).does(&[Now(Approval, 3), For(PublicMood, 1, 720)]).mark("tur_first_tents_a").then("next", 30, 45),
                choose("Take the builders to court", "And the officials who signed. Many of them have friends.")
                    .pay(12, 0).does(&[Legit(5), Mood(Of::Civic, 5), Mood(Of::Business, -6)]).mark("tur_first_tents_b").then("next", 30, 45),
                choose("Accept help from the neighbours", "Rescue teams came from countries that you have quarrelled with for decades.")
                    .pay(6, 0).does(&[Now(Prestige, 4), Now(Tension, -1), Mood(Of::Security, -2)]).mark("tur_first_tents_c").then("next", 30, 45),
                choose("Promise homes by next winter", "This one will pass, and the tents are new.")
                    .does(&[Now(Approval, -3), Legit(-2)]).mark("tur_first_tents_d").then("next", 30, 45),
            ]),
        step("next", "Sand in the Concrete", "factory", "Engineers have looked at buildings all over the country, and they have stopped sleeping well. The largest city lies near the same fault line. To make it safe would cost more than anybody has said aloud.", &[
                choose("Strengthen schools and hospitals first", "Not everything can be saved, so begin where the children are.")
                    .pay(0, 10).does(&[Now(Administration, 1), For(PublicMood, 1, 900)]),
                choose("Make insurance a duty", "Every house pays a little, and every permit is checked twice.")
                    .pay(10, 0).does(&[Now(Administration, 2), Mood(Of::Business, -3), Now(Approval, -1)]),
                choose("Keep the report among engineers", "It would only frighten people.")
                    .does(&[Legit(-4), Mood(Of::Professionals, -4)]),
            ]).echo(&[
                (Did("tur_first_tents_a"), "The small houses stand in rows, and people have planted flowers in tins."),
                (Did("tur_first_tents_b"), "The first builder has been sentenced, and he has named others."),
                (Did("tur_first_tents_c"), "The rescue teams from across the border have been invited back, as guests."),
                (Did("tur_first_tents_d"), "It has snowed on the tents, more than once."),
            ]),
    ]),
    chain("nld_first_vows", "Prosperity and Vows", Nation("NLD"), &[], &[
        step("first", "A Marriage for All", "heart", "{scene} In the calm of a good year your government has a bill before parliament that no country has passed: marriage for two men or two women. The churches write letters, and couples have already asked about dates.", &[
                choose("Lead the debate yourself", "Say in parliament why it matters, and to whom.")
                    .pay(10, 0).does(&[Mood(Of::Civic, 8), Now(Prestige, 3), Mood(Of::Faith, -6)]).mark("nld_first_vows_a").then("next", 30, 45),
                choose("Invite the churches to talk", "No priest will be made to bless anybody, and that shall be written down.")
                    .pay(8, 0).does(&[Mood(Of::Faith, 3), Legit(2), Mood(Of::Civic, 2), Now(LegislativeSupport, -2)]).mark("nld_first_vows_b").then("next", 30, 45),
                choose("Ask the neighbours what they would accept", "A marriage that ends at the border is half a marriage.")
                    .pay(6, 0).does(&[Now(Prestige, 2), Now(Administration, 1), Mood(Of::Civic, -4)]).mark("nld_first_vows_c").then("next", 30, 45),
                choose("Let parliament take its time", "It has other business too, such as a surplus.")
                    .does(&[Mood(Of::Civic, -4), Mood(Of::Faith, 2)]).mark("nld_first_vows_d").then("next", 30, 45),
            ]),
        step("next", "What to Do in a Good Year", "coins", "The letters about the bill still arrive, and beside them lies the budget, which is better than planned. The unions and employers have agreed on nearly everything except on who should get the rest.", &[
                choose("Shorten the queues at hospitals", "Money for nurses, if enough of them can be found.")
                    .pay(0, 6).does(&[Now(Approval, 3), Mood(Of::Professionals, 5), Mood(Of::Business, -3)]),
                choose("Raise the dikes", "The sea does not read the budget.")
                    .pay(0, 6).does(&[Now(Administration, 1), Mood(Of::Farmers, 4), Mood(Of::Professionals, -3)]),
                choose("Pay back debt", "It is dull and sensible, and nobody will write a letter.")
                    .does(&[Mood(Of::Business, 2), Mood(Of::Labour, -4)]),
            ]).echo(&[
                (Did("nld_first_vows_a"), "Your speech has been read aloud at more than one dinner table."),
                (Did("nld_first_vows_b"), "The churches still object, but they have stopped shouting."),
                (Did("nld_first_vows_c"), "The neighbours have answered with great politeness and no promises."),
                (Did("nld_first_vows_d"), "Couples keep asking about dates, and nobody can name one."),
            ]),
    ]),
    chain("esp_first_silence", "The End of the Ceasefire", Nation("ESP"), &[], &[
        step("first", "The Ceasefire Is Over", "bell", "{scene} The ceasefire had lasted about fourteen months. Now council members in the north look under their cars again, and the parties argue about whose fault it is.", &[
                choose("Bring all parties to one table", "A joint line against violence, signed before the campaign.")
                    .pay(12, 0).does(&[Legit(5), Now(LegislativeSupport, 2), Mood(Of::Security, -3)]).mark("esp_first_silence_a").then("next", 30, 45),
                choose("Give the police more people", "Guards for those who are threatened, and officers to search for cells.")
                    .pay(0, 8).does(&[Mood(Of::Security, 6), Now(Administration, 1), Mood(Of::Civic, -3)]).mark("esp_first_silence_b").then("next", 30, 45),
                choose("Keep a quiet line open", "Somebody must still know whom to telephone. If it comes out, the campaign will be about nothing else.")
                    .odds(45, Home, &[], &[Unrest(-4), Legit(3)], &[Now(Approval, -4), Mood(Of::Security, -4)]).mark("esp_first_silence_c").then("next", 30, 45),
                choose("Say that nothing will change", "You will not talk, and you will not be frightened.")
                    .does(&[Now(Approval, -1), Mood(Of::Security, 2)]).mark("esp_first_silence_d").then("next", 30, 45),
            ]),
        step("next", "Hands Painted White", "users", "There has been an attack, and in the evening the squares filled with people who held up their hands, painted white. They asked for nothing except that it should stop. The election is close.", &[
                choose("Walk with them", "Without a speech, and without a banner of your party.")
                    .pay(6, 0).does(&[Legit(4), Now(Approval, 2), Now(LegislativeSupport, -2)]),
                choose("Pay for the families of the victims", "A law that nobody has to ask for twice.")
                    .pay(0, 5).does(&[Legit(3), Mood(Of::Security, 4), Now(LegislativeSupport, -2)]),
                choose("Go on with the campaign", "It is what the constitution provides for.")
                    .does(&[Now(Approval, -2)]),
            ]).echo(&[
                (Did("esp_first_silence_a"), "The parties have kept to the joint line, so far."),
                (Did("esp_first_silence_b"), "The guards have been posted, and they are tired already."),
                (Did("esp_first_silence_c"), "Rumours of a telephone call have reached the newspapers."),
                (Did("esp_first_silence_d"), "You had said that nothing would change."),
            ]),
    ]),
    chain("swe_first_parish", "After the Crisis", Nation("SWE"), &[], &[
        step("first", "A Church of Its Own", "bell", "{scene} The parishes ask who will look after the churchyards and the old buildings. The municipalities ask when the nurses and teachers who were let go in the crisis will come back.", &[
                choose("Hire teachers and nurses again", "What was cut in the bad years returns in the good ones.")
                    .pay(0, 8).does(&[Mood(Of::Professionals, 7), Now(Approval, 2), Mood(Of::Business, -3)]).mark("swe_first_parish_a").then("next", 30, 45),
                choose("Share the care of old churches", "They belong to the parish and to everybody.")
                    .pay(0, 4).does(&[Mood(Of::Faith, 6), Now(Prestige, 1), Mood(Of::Civic, -3)]).mark("swe_first_parish_b").then("next", 30, 45),
                choose("Keep the surplus as a rule", "One part of a hundred stays in the chest, in every good year.")
                    .pay(10, 0).does(&[For(Income, 3, 1800), Mood(Of::Labour, -3), Mood(Of::Business, 4)]).mark("swe_first_parish_c").then("next", 30, 45),
                choose("Let everybody get used to it", "It was decided years ago, and the snow falls anyway.")
                    .does(&[Now(Approval, -1), Mood(Of::Faith, -2)]).mark("swe_first_parish_d").then("next", 30, 45),
            ]),
        step("next", "The Map of the Closed Schools", "map", "A teacher in the north has sent you a map with every school that was closed during the crisis. The new firms are in three cities, and the young move after them. She has coloured the empty places in red.", &[
                choose("Lay fast cables to every town", "Then a firm can sit where the forest is.")
                    .pay(0, 8).does(&[For(Research, 1, 720), Mood(Of::Business, 4), Mood(Of::Labour, -3)]),
                choose("Reopen the smallest schools", "It is expensive for every pupil, and priceless for the village.")
                    .pay(0, 6).does(&[People(Folk::Farmers, 5), Mood(Of::Civic, 4), Mood(Of::Business, -3)]),
                choose("Hang the map in the ministry", "It is a good map.")
                    .does(&[Now(Approval, -1), Mood(Of::Civic, -2)]),
            ]).echo(&[
                (Did("swe_first_parish_a"), "The first new teachers have started, and they are very young."),
                (Did("swe_first_parish_b"), "The parishes have thanked you, in handwriting."),
                (Did("swe_first_parish_c"), "The rule has been praised by all who do not need money."),
                (Did("swe_first_parish_d"), "The church has found its own way, and it sends its own bills."),
            ]),
    ]),
    chain("ita_first_suitcase", "Two Speeds", Nation("ITA"), &[], &[
        step("first", "The Last Train North", "path", "{scene} The ministry has a list of unfinished works: a dam without water, a hospital without doors, a motorway that ends in a field. Europe offers money for new projects, if somebody explains the old ones.", &[
                choose("Finish what was begun", "No new works until the old ones are open.")
                    .pay(10, 6).does(&[Now(Administration, 2), Mood(Of::Labour, 4)]).mark("ita_first_suitcase_a").then("next", 30, 45),
                choose("Give tax relief for new jobs", "Every firm in the south that hires pays less.")
                    .pay(0, 8).does(&[Mood(Of::Business, 6), People(Folk::Precarious, 5), Mood(Of::Labour, -4)]).mark("ita_first_suitcase_b").then("next", 30, 45),
                choose("Ask who was paid for the hospital", "The question leads to names, and some names have friends.")
                    .pay(12, 0).does(&[Legit(5), Mood(Of::Civic, 5), Now(EliteSupport, -1)]).mark("ita_first_suitcase_c").then("next", 30, 45),
                choose("Announce a plan for the south", "There have been others, and the announcement is already written.")
                    .does(&[Now(Approval, -2), Mood(Of::CivilService, 2)]).mark("ita_first_suitcase_d").then("next", 30, 45),
            ]),
        step("next", "The Field at the End of the Road", "factory", "You have been to see the motorway that ends in a field. A farmer offered you a chair and said that ministers come every ten years, always in good weather. The local contractors stood a little way off.", &[
                choose("Send a commissioner from outside", "Somebody who has no cousin here.")
                    .pay(10, 0).does(&[Now(Administration, 1), Legit(3), Mood(Of::Business, -3)]),
                choose("Give the mayors the money", "They will be thanked for it, or blamed.")
                    .pay(0, 6).does(&[Mood(Of::Civic, 5), Now(Approval, 2), Mood(Of::CivilService, -4)]),
                choose("Thank the farmer for the chair", "You will come again, in good weather.")
                    .does(&[Legit(-2), Now(Approval, -1)]),
            ]).echo(&[
                (Did("ita_first_suitcase_a"), "The hospital has doors now, and the first patients."),
                (Did("ita_first_suitcase_b"), "New firms have opened, and some of them only have a letterbox."),
                (Did("ita_first_suitcase_c"), "The names on the list have hired lawyers."),
                (Did("ita_first_suitcase_d"), "The plan has a logo and a telephone number."),
            ]),
    ]),
    chain("kor_first_hills", "After the Bailout", Nation("KOR"), &[], &[
        step("first", "An Invitation Without an Address", "path", "{scene} At the same time a messenger says that the north might agree to a meeting of the two leaders, the first since the country was divided. Nobody knows what it would cost.", &[
                choose("Send somebody you trust", "In secret, to a hotel in a third country.")
                    .pay(12, 0).does(&[Now(Prestige, 4), Now(Tension, -1), Mood(Of::Security, -4)]).mark("kor_first_hills_a").then("next", 30, 45),
                choose("Offer fertiliser and rail lines", "Everybody can see what you give, and ask what you get.")
                    .pay(0, 8).does(&[Now(Tension, -1), Now(Prestige, 2), Mood(Of::Business, 3), Mood(Of::Security, -5)]).mark("kor_first_hills_b").then("next", 30, 45),
                choose("Look after those without work first", "A programme for people who lost their jobs in the crisis.")
                    .pay(0, 8).does(&[Mood(Of::Labour, 7), Now(Approval, 2), Mood(Of::Business, -3)]).mark("kor_first_hills_c").then("next", 30, 45),
                choose("Wait until after the election", "The hills have waited for fifty years.")
                    .does(&[Mood(Of::Security, 2), Now(Prestige, -2)]).mark("kor_first_hills_d").then("next", 30, 45),
            ]),
        step("next", "The Families on the List", "users", "Tens of thousands of old people have a brother, a wife or a child beyond the border and have not heard from them for fifty years. They have asked to be put on a list. The office has run out of forms.", &[
                choose("Print more forms", "And tell the north the number, name by name.")
                    .pay(8, 2).does(&[Now(Approval, 3), Legit(3), Mood(Of::Security, -3)]),
                choose("Ask for letters before meetings", "A letter is small enough to be allowed.")
                    .odds(50, Abroad, &[], &[Now(Prestige, 5), Now(Approval, 2)], &[Now(Prestige, -2)]),
                choose("Promise nothing to the families", "It is honest, and they have heard promises before.")
                    .does(&[Now(Approval, -2)]),
            ]).echo(&[
                (Did("kor_first_hills_a"), "The messenger from the hotel has brought back a smile and no paper."),
                (Did("kor_first_hills_b"), "The first trucks with fertiliser are ready, and so are the critics."),
                (Did("kor_first_hills_c"), "Those who found work again have written to say so."),
                (Did("kor_first_hills_d"), "The north has noticed that you are waiting."),
            ]),
    ]),
    chain("can_first_repair", "Money for the Hospitals", Nation("CAN"), &[], &[
        step("first", "The Provinces Send the Bill", "medic", "{scene} Patients lie in corridors this winter, and every premier says the same sentence: you balanced your budget with our beds.", &[
                choose("Give back what was cut", "Without conditions, as they demand.")
                    .pay(0, 12).does(&[Mood(Of::Professionals, 7), Now(LegislativeSupport, 2)]).mark("can_first_repair_a").then("next", 30, 45),
                choose("Pay only for shorter queues", "A province that shows results gets the money.")
                    .pay(6, 6).does(&[Now(Administration, 1), Mood(Of::Professionals, 3), Now(LegislativeSupport, -2)]).mark("can_first_repair_b").then("next", 30, 45),
                choose("Lower the debt first", "The next crisis will come, and then there will be room.")
                    .pay(0, 6).does(&[For(Income, 3, 1800), Mood(Of::Business, 5), Now(Approval, -3)]).mark("can_first_repair_c").then("next", 30, 45),
                choose("Invite the premiers to a conference", "There will be sandwiches and a statement.")
                    .does(&[Now(Approval, -1), Now(LegislativeSupport, 1)]).mark("can_first_repair_d").then("next", 30, 45),
            ]),
        step("next", "The Statement of the Premiers", "handshake", "The premiers have met without you and signed a paper together. They want the money, and they do not want your inspectors. A nurse has sent the paper back to all of you, with the errors marked in red.", &[
                choose("Agree on what a patient may expect", "One list for the whole country, and every province reports on it.")
                    .pay(12, 4).does(&[Now(Administration, 2), Legit(3)]),
                choose("Let private clinics help", "It shortens the queue, and it starts an argument about what this country is.")
                    .pay(6, 0).does(&[Mood(Of::Business, 6), Mood(Of::Professionals, -5), Now(Approval, -1)]),
                choose("Thank the nurse", "She is right, and the paper stays as it is.")
                    .does(&[Now(Approval, -1), Mood(Of::Professionals, 1)]),
            ]).echo(&[
                (Did("can_first_repair_a"), "The money has arrived in the provinces, and they have thanked themselves."),
                (Did("can_first_repair_b"), "Two provinces have shown results, and the others have shown lawyers."),
                (Did("can_first_repair_c"), "The debt is lower, and the corridors are as full as before."),
                (Did("can_first_repair_d"), "The sandwiches were praised by all sides."),
            ]),
    ]),
    chain("egy_first_mills", "The Sold Mills", Nation("EGY"), &[], &[
        step("first", "Shifts Without Work", "factory", "{scene} A cotton town in the delta has written to you. Its mill is on the list of the next sales, and three generations have worked in it. The buyers want the land more than the looms.", &[
                choose("Sell with a guarantee of jobs", "The price falls, and the workers can stay for some years.")
                    .pay(6, 0).does(&[Mood(Of::Labour, 5), Mood(Of::Business, 2), For(Income, 3, 540), Mood(Of::CivilService, -3)]).mark("egy_first_mills_a").then("next", 30, 45),
                choose("Keep the mill and buy new looms", "The state stays an owner, and pays like one.")
                    .pay(0, 8).does(&[Mood(Of::Labour, 7), Mood(Of::Business, -3)]).mark("egy_first_mills_b").then("next", 30, 45),
                choose("Lend to those who start a workshop", "A small loan and a room for everybody who leaves the mill.")
                    .pay(0, 6).does(&[People(Folk::Precarious, 6), Mood(Of::Business, 3), Mood(Of::Labour, -3)]).mark("egy_first_mills_c").then("next", 30, 45),
                choose("Go on with the sales", "The list was agreed with the creditors.")
                    .does(&[Mood(Of::Labour, -6), Mood(Of::Business, 4)]).mark("egy_first_mills_d").then("next", 30, 45),
            ]),
        step("next", "A Queue for a Desk", "briefcase", "Every graduate was once promised a post in a ministry, and many still wait for the letter. This month hundreds came to ask in person. They stood in the sun with their diplomas in plastic covers.", &[
                choose("Train them for private firms", "A course, a test and a list of employers who have promised to look at it.")
                    .pay(0, 6).does(&[People(Folk::Students, 6), Mood(Of::Business, 4), Mood(Of::Labour, -4)]),
                choose("Open new posts", "The ministries are full, but a chair can always be added.")
                    .pay(0, 6).does(&[People(Folk::Students, 5), Now(Administration, -1), Mood(Of::CivilService, 4)]),
                choose("Say that the letters are coming", "Their older brothers have heard it too.")
                    .does(&[People(Folk::Students, -5), Unrest(1)]),
            ]).echo(&[
                (Did("egy_first_mills_a"), "In the mill town the looms still run, under a new sign."),
                (Did("egy_first_mills_b"), "The new looms have arrived, and nobody has the manual."),
                (Did("egy_first_mills_c"), "The first workshops have opened in the old warehouses."),
                (Did("egy_first_mills_d"), "The mill has been sold, and the gate has been locked."),
            ]),
    ]),
    chain("pak_first_orders", "After the Coup", Nation("PAK"), &[], &[
        step("first", "The List of Unpaid Loans", "vault", "{scene} The new rulers gave the richest debtors of the state banks a few weeks to pay, and some of the best known families have not. The country watches to see whether the rule holds for everybody.", &[
                choose("Arrest more of the large debtors", "Among them are people who gave parties for every government.")
                    .pay(10, 0).does(&[Now(Approval, 4), Mood(Of::Business, -8), Legit(2)]).mark("pak_first_orders_a").then("next", 30, 45),
                choose("Let them pay in parts", "The banks see some money, and the public sees a deal.")
                    .does(&[For(Income, 3, 720), Now(Approval, -3), Mood(Of::Business, 4)]).mark("pak_first_orders_b").then("next", 30, 45),
                choose("Name a date for elections", "The world would listen, and the officers would too.")
                    .pay(12, 0).does(&[Now(Prestige, 6), Mood(Of::Civic, 6), Mood(Of::Security, -5)]).mark("pak_first_orders_c").then("next", 30, 45),
                choose("Set a new deadline", "Next month will be the last chance, once more.")
                    .does(&[Legit(-3), Mood(Of::Business, 2)]).mark("pak_first_orders_d").then("next", 30, 45),
            ]),
        step("next", "The Judges and the Uniform", "gavel", "Lawyers ask whether the new order is lawful at all, and the judges of the highest court have asked what they are expected to say. The officers would like them to say it soon.", &[
                choose("Let the court decide freely", "It may give you a time limit. It may give you less.")
                    .odds(50, Home, &[], &[Legit(8), Now(Prestige, 4), Mood(Of::Security, -4)], &[Legit(-4), Mood(Of::Security, -4)]),
                choose("Ask for a new oath", "Judges who do not swear it can go home.")
                    .pay(8, 0).does(&[Mood(Of::Security, 5), Legit(-6), Mood(Of::Professionals, -6)]),
                choose("Leave the question open", "Everybody will ask it again, a little louder.")
                    .does(&[Legit(-2)]),
            ]).echo(&[
                (Did("pak_first_orders_a"), "The debtors in custody have found that they can pay after all."),
                (Did("pak_first_orders_b"), "The richest families have paid the first part, and have taken a new loan for it."),
                (Did("pak_first_orders_c"), "Everybody has written down the date that you named."),
                (Did("pak_first_orders_d"), "The last chance has been given for the second time."),
            ]),
    ]),
    chain("pol_first_fields", "A Seat in the Queue", Nation("POL"), &[], &[
        step("first", "Two Million Small Farms", "tractor", "{scene} Many farms are smaller than a parking area abroad, and few would survive on their own. The negotiators need a position, and tractors have blocked roads before.", &[
                choose("Fight for the same payments", "A farmer here should get what a farmer there gets.")
                    .pay(12, 0).does(&[Mood(Of::Farmers, 7), Now(Prestige, -1)]).mark("pol_first_fields_a").then("next", 30, 45),
                choose("Pay for work beside the farm", "Workshops, guest rooms and buses to the next town.")
                    .pay(0, 8).does(&[People(Folk::Farmers, 6), Mood(Of::Business, 3), Mood(Of::Labour, -3)]).mark("pol_first_fields_b").then("next", 30, 45),
                choose("Help the larger farms to grow", "They can compete. The others will sell to them.")
                    .pay(6, 4).does(&[Now(FoodCapacity, 2), Mood(Of::Business, 4), Mood(Of::Farmers, -5)]).mark("pol_first_fields_c").then("next", 30, 45),
                choose("Tell them that there is time", "The date is far away, and so is the capital.")
                    .does(&[Mood(Of::Farmers, -4), Now(Approval, -1)]).mark("pol_first_fields_d").then("next", 30, 45),
            ]),
        step("next", "The Book of Rules", "book", "The rules of the Union have been translated, and they fill a room. A dairy must have tiles, a pig must have a number, and a ministry must have somebody who has read it all.", &[
                choose("Train the officials", "A year of courses for thousands of them.")
                    .pay(0, 6).does(&[Now(Administration, 2), Mood(Of::CivilService, 4), Mood(Of::Farmers, -4)]),
                choose("Ask for more time on some rules", "Every candidate asks, and each request costs a favour.")
                    .pay(10, 0).does(&[Mood(Of::Farmers, 4), Mood(Of::Business, 3), Now(Prestige, -1)]),
                choose("Copy the rules as they are", "They will be in force, and few will know it.")
                    .does(&[Now(Administration, -1), Legit(-1)]),
            ]).echo(&[
                (Did("pol_first_fields_a"), "The farmers know what you asked for, and they will compare it with what you get."),
                (Did("pol_first_fields_b"), "The first guest rooms have been let, to people who wanted to see a real cow."),
                (Did("pol_first_fields_c"), "The large farms have bought land, and the villages have become quieter."),
                (Did("pol_first_fields_d"), "The farmers have counted the time that is left."),
            ]),
    ]),
    chain("fin_first_winter", "A Winter of Questions", Nation("FIN"), &[], &[
        step("first", "The Powers of the President", "scales", "{scene} A new constitution takes effect on 1 March 2000 and moves power from the president to the government and parliament. The candidates are asked how much they would give up, and officials ask who will speak for the country abroad.", &[
                choose("Settle it before the vote", "One telephone number for foreign policy, agreed by all parties.")
                    .pay(10, 0).does(&[Now(Administration, 2), Legit(3), Mood(Of::Civic, -3)]).mark("fin_first_winter_a").then("next", 30, 45),
                choose("Explain it to the voters", "A booklet for every home, in both languages.")
                    .pay(0, 4).does(&[Legit(4), Mood(Of::Civic, 4), Mood(Of::CivilService, -3)]).mark("fin_first_winter_b").then("next", 30, 45),
                choose("Keep a strong voice for the president", "Many voters like it that way. Parliament does not.")
                    .pay(8, 0).does(&[Now(Approval, 3), Now(LegislativeSupport, -3)]).mark("fin_first_winter_c").then("next", 30, 45),
                choose("Let practice decide", "The text is clear enough, until somebody needs it.")
                    .does(&[Now(Administration, -1), Legit(1)]).mark("fin_first_winter_d").then("next", 30, 45),
            ]),
        step("next", "Two Chairs at One Table", "flag", "Another summit of the European Union is near, and the hosts have asked how many chairs they should set for you. It sounds like a small question. Two offices have already answered it, differently.", &[
                choose("Send the head of government", "The new rules point that way.")
                    .pay(6, 0).does(&[Now(Administration, 1), Now(LegislativeSupport, 2), Mood(Of::Security, -3)]),
                choose("Send both", "The hosts will find a chair, and the neighbours will smile.")
                    .pay(0, 2).does(&[Now(Prestige, -1), Now(Approval, 2)]),
                choose("Let the hosts decide", "They will talk about it longer than you did.")
                    .does(&[Now(Prestige, -2)]),
            ]).echo(&[
                (Did("fin_first_winter_a"), "What was agreed before the vote has held, so far."),
                (Did("fin_first_winter_b"), "The booklet lies in many kitchens, and some have read it."),
                (Did("fin_first_winter_c"), "The voters liked the strong voice, and parliament has taken note."),
                (Did("fin_first_winter_d"), "Practice has not decided anything yet."),
            ]),
    ]),
    chain("ukr_first_wages", "Unpaid", Nation("UKR"), &[], &[
        step("first", "Wages in Sugar", "coins", "{scene} Many workers have not been paid for months, and some were paid in goods from their own factory. Foreign loans fall due this year, and there is not enough money for both.", &[
                choose("Pay the wages first", "Teachers and miners before banks.")
                    .pay(0, 10).does(&[Mood(Of::Labour, 8), Now(Approval, 3), Mood(Of::Business, -3)]).mark("ukr_first_wages_a").then("next", 30, 45),
                choose("Ask the lenders to exchange the loans", "New papers for old ones, with later dates.")
                    .pay(12, 0).does(&[For(Income, 6, 900), Now(Prestige, -2)]).mark("ukr_first_wages_b").then("next", 30, 45),
                choose("Demand cash for gas and power", "No more payment in sugar and pipes. Some who gain from it will lose.")
                    .pay(10, 0).does(&[For(Income, 3, 900), Now(Administration, 1), Now(EliteSupport, -2)]).mark("ukr_first_wages_c").then("next", 30, 45),
                choose("Promise the wages for spring", "They were promised for autumn too.")
                    .does(&[Mood(Of::Labour, -6), Now(Approval, -2)]).mark("ukr_first_wages_d").then("next", 30, 45),
            ]),
        step("next", "The Farm Without an Owner", "tractor", "The collective farms have been told to divide their land among their members. In one village the members received a paper each, and the former chairman received the tractors. They ask you what the paper is worth.", &[
                choose("Let them sell and rent their land", "A paper becomes a field, and may be sold for a sack of flour.")
                    .pay(8, 0).does(&[Now(FoodCapacity, 2), Mood(Of::Farmers, 3), Mood(Of::Business, 4), Mood(Of::CivilService, -4)]),
                choose("Share the machines as well", "Every chairman will explain why it is impossible.")
                    .pay(10, 2).does(&[Mood(Of::Farmers, 8), Now(EliteSupport, -1), Now(FoodCapacity, 1)]),
                choose("Tell them to keep the paper", "It may be worth something one day.")
                    .does(&[Mood(Of::Farmers, -4)]),
            ]).echo(&[
                (Did("ukr_first_wages_a"), "The wages have arrived, and shops have sold out of shoes."),
                (Did("ukr_first_wages_b"), "The lenders have taken the new papers, and read them slowly."),
                (Did("ukr_first_wages_c"), "Bills are paid in money now, which has surprised many."),
                (Did("ukr_first_wages_d"), "Spring is near, and so is the promise."),
            ]),
    ]),
    chain("arg_first_blocks", "The Unpaid Province", Nation("ARG"), &[], &[
        step("first", "After the Bridge", "fist", "{scene} Teachers and officials there were owed months of pay and occupied the bridge, until the police cleared it by force in December. Your government is a few weeks old and now runs the province itself. The peso is tied to the dollar, so no money can be printed to end it.", &[
                choose("Send money for the salaries", "The schools open again, and other provinces buy tyres.")
                    .pay(0, 8).does(&[Mood(Of::Labour, 6), Unrest(-3), Mood(Of::Business, -2)]).mark("arg_first_blocks_a").then("next", 30, 45),
                choose("Open the books of the province", "Your administrator is there already. Let everybody see who was paid.")
                    .pay(10, 0).does(&[Now(Administration, 2), Now(LegislativeSupport, -3)]).mark("arg_first_blocks_b").then("next", 30, 45),
                choose("Raise taxes to calm the lenders", "The budget looks better, and the shops look emptier.")
                    .pay(6, 0).does(&[For(Income, 6, 720), Now(Approval, -4), Mood(Of::Professionals, -4)]).mark("arg_first_blocks_c").then("next", 30, 45),
                choose("Ask them to be patient", "There will be talks, you say. They have heard it before.")
                    .does(&[Unrest(2), Mood(Of::Labour, -3)]).mark("arg_first_blocks_d").then("next", 30, 45),
            ]),
        step("next", "The Governors Want a Pact", "handshake", "The governors have come to the capital with folders under their arms. They will spend less, they say, if you promise that their share will never fall. Everybody at the table knows what the word never is worth.", &[
                choose("Sign a pact with a fixed share", "It brings peace, and it ties your hands in a bad year.")
                    .pay(10, 4).does(&[Now(LegislativeSupport, 4), Unrest(-2), Mood(Of::CivilService, -4)]),
                choose("Pay the unemployed directly", "A small wage for community work, without the governors.")
                    .pay(0, 8).does(&[People(Folk::Precarious, 7), Now(Approval, 2), Now(LegislativeSupport, -2)]),
                choose("Ask them to come back in March", "They will, with more folders.")
                    .does(&[Now(LegislativeSupport, -1)]),
            ]).echo(&[
                (Did("arg_first_blocks_a"), "The teachers have been paid, and two roads elsewhere are closed."),
                (Did("arg_first_blocks_b"), "The books of the province have been opened, and closed again quickly."),
                (Did("arg_first_blocks_c"), "The lenders were pleased for almost a month."),
                (Did("arg_first_blocks_d"), "They have been patient for a month, and louder every week."),
            ]),
    ]),
    chain("cod_first_lines", "The Paper from Lusaka", Nation("COD"), &[], &[
        step("first", "A Ceasefire on Paper", "map", "{scene} Everybody who signed it accuses everybody else of breaking it. Foreign soldiers dig for diamonds on both sides of the line, and the United Nations asks whether its observers may land.", &[
                choose("Let the observers land", "They will see what the others do. They will see what your side does too.")
                    .pay(10, 0).does(&[Now(Prestige, 6), Now(Tension, -1), Mood(Of::Security, -4)]).mark("cod_first_lines_a").then("next", 30, 45),
                choose("Offer a national dialogue", "Rebels, parties and churches in one hall. Somebody has to pay for the hall.")
                    .pay(12, 3).does(&[Legit(5), Mood(Of::Civic, 6), Now(EliteSupport, -2)]).mark("cod_first_lines_b").then("next", 30, 45),
                choose("Pay your allies on time", "Their soldiers hold the south, and they do not do it for love.")
                    .pay(0, 8).does(&[Now(Readiness, 2), Mood(Of::Security, 5), Mood(Of::CivilService, -5)]).mark("cod_first_lines_c").then("next", 30, 45),
                choose("Use the pause to regroup", "Everybody else does, and nobody admits it.")
                    .does(&[Now(Readiness, 1), Legit(-3), Now(Prestige, -2)]).mark("cod_first_lines_d").then("next", 30, 45),
            ]),
        step("next", "The River Is Open", "boat", "For a few days nobody has fired on the river, and boats have come down from the rebel side with maize and with letters. The army wants to search them, and the city wants to eat.", &[
                choose("Let the boats pass", "Food comes in, and rumours too.")
                    .pay(6, 0).does(&[Now(FoodCapacity, 1), Now(Approval, 3), Mood(Of::Security, -3)]),
                choose("Ask the churches to run the port", "Both sides trust them a little, which is more than anybody else.")
                    .pay(6, 2).does(&[Mood(Of::Faith, 6), Legit(3), Mood(Of::Security, -4)]),
                choose("Leave it to the soldiers", "Some boats will pass, for a price.")
                    .does(&[Mood(Of::Security, 3), Now(Approval, -3)]),
            ]).echo(&[
                (Did("cod_first_lines_a"), "The observers have landed, and they have asked for petrol."),
                (Did("cod_first_lines_b"), "The hall for the dialogue has been found, but not the chairman."),
                (Did("cod_first_lines_c"), "Your allies have been paid, and they plan to stay."),
                (Did("cod_first_lines_d"), "All sides have used the pause well."),
            ]),
    ]),
    chain("eth_first_season", "War and Drought", Nation("ETH"), &[], &[
        step("first", "Two Fronts, One Road", "jeep", "{scene} The small rains have failed again in the south-east, and herders walk for days to find water. The trucks that could bring grain carry shells to the north.", &[
                choose("Give half of the trucks to relief", "The generals will complain, and the herders will drink.")
                    .pay(6, 4).does(&[Now(FoodCapacity, 1), Now(Approval, 3), Now(Readiness, -3)]).mark("eth_first_season_a").then("next", 30, 45),
                choose("Accept the peace plan", "The mediators have waited for your answer. The front has too.")
                    .pay(12, 0).does(&[Now(Prestige, 6), Now(Tension, -1), Mood(Of::Security, -6)]).mark("eth_first_season_b").then("next", 30, 45),
                choose("Call for grain from abroad", "It will come, if the donors do not ask about the shells.")
                    .odds(55, Abroad, &[], &[Now(FoodCapacity, 2), Now(Approval, 2)], &[Now(Prestige, -4)]).mark("eth_first_season_c").then("next", 30, 45),
                choose("Prepare the spring offensive", "First the war, then the wells.")
                    .does(&[Now(Readiness, 1), Unrest(3), Now(Approval, -2)]).mark("eth_first_season_d").then("next", 30, 45),
            ]),
        step("next", "The Mediators Return", "dove", "The mediators have come back with the same map and a new pencil. The line on it runs through a small town that few people had heard of two years ago. Now everybody has a cousin who died for it.", &[
                choose("Let judges draw the line", "Both sides promise beforehand to accept it.")
                    .pay(12, 0).does(&[Now(Prestige, 5), Now(Tension, -1), Now(Approval, -3)]),
                choose("Ask for observers in between", "It is no peace, but nobody shoots at a white car.")
                    .pay(8, 2).does(&[Now(Tension, -1), Now(Prestige, 2), Mood(Of::Security, -4)]),
                choose("Offer the mediators coffee", "It is very good coffee, and it settles nothing.")
                    .does(&[Now(Prestige, -1)]),
            ]).echo(&[
                (Did("eth_first_season_a"), "The trucks have reached the wells, and some have come back empty."),
                (Did("eth_first_season_b"), "Your answer is known, and the front has become very quiet."),
                (Did("eth_first_season_c"), "The donors have asked about the shells after all."),
                (Did("eth_first_season_d"), "The army is ready, and the herds are dying."),
            ]),
    ]),
    chain("grc_first_drachma", "The Last Drachma", Nation("GRC"), &[], &[
        step("first", "The Test for the Euro", "bank", "{scene} The country was not ready when the others began. The next examination is this spring, and inflation, debt and the deficit must fit. The finance minister has a list of things that hurt.", &[
                choose("Hold back wages for a year", "Prices calm down. The unions do not.")
                    .pay(8, 0).does(&[For(Income, 3, 720), Mood(Of::Labour, -6), Mood(Of::Business, 5)]).mark("grc_first_drachma_a").then("next", 30, 45),
                choose("Sell shares in state firms", "The money lowers the debt, and the unions lose friends.")
                    .pay(6, 0).does(&[For(Income, 6, 540), Mood(Of::Business, 4), Mood(Of::CivilService, -4)]).mark("grc_first_drachma_b").then("next", 30, 45),
                choose("Go after those who pay no tax", "There are doctors with yachts and shops without receipts.")
                    .pay(12, 0).does(&[For(Income, 3, 900), Now(Administration, 1), Mood(Of::Professionals, -4)]).mark("grc_first_drachma_c").then("next", 30, 45),
                choose("Look at the figures again", "Some of them could be written differently.")
                    .does(&[Legit(-4), Mood(Of::CivilService, 1)]).mark("grc_first_drachma_d").then("next", 30, 45),
            ]),
        step("next", "The Statistics Go to Brussels", "scroll", "The figures are finished, and they fit, some of them narrowly. The head of the statistics office asks whether you want to see how it was done. An election is near, and people would like to see the coins.", &[
                choose("Open the books completely", "Whatever is in them, it comes from you.")
                    .pay(12, 0).does(&[Legit(5), Now(Administration, 1), Now(Prestige, 1), Mood(Of::CivilService, -4)]),
                choose("Name the day of the election", "Ask the voters while the news is good.")
                    .odds(50, Home, &[], &[Now(Approval, 4), Legit(2)], &[Now(Approval, -4)]),
                choose("Ask for no details", "You trust the office, and you say so in writing.")
                    .does(&[Legit(-2)]),
            ]).echo(&[
                (Did("grc_first_drachma_a"), "The wages have stood still, and so have the buses, twice."),
                (Did("grc_first_drachma_b"), "The shares have been sold, and the ministry has fewer keys."),
                (Did("grc_first_drachma_c"), "Some yachts have left the harbour in a hurry."),
                (Did("grc_first_drachma_d"), "The figures have been looked at again, by several people."),
            ]),
    ]),
    chain("idn_first_islands", "Smoke over the Islands", Nation("IDN"), &[], &[
        step("first", "Two Provinces Burn", "lightning", "{scene} People who lived in the same street for generations now live behind barricades. The army says that it needs more men, and others say that some of its men are part of the trouble.", &[
                choose("Keep ships with weapons away", "The navy searches every boat that goes to the islands.")
                    .pay(0, 6).does(&[Unrest(-3), Mood(Of::Security, 3), Mood(Of::Faith, 1), Mood(Of::Farmers, -4)]).mark("idn_first_islands_a").then("next", 30, 45),
                choose("Bring the village elders together", "The islands have an old pact between villages of both faiths.")
                    .pay(12, 0).does(&[Mood(Of::Faith, 5), Legit(3), Unrest(-2), Mood(Of::Security, -3)]).mark("idn_first_islands_b").then("next", 30, 45),
                choose("Offer Aceh a share of its gas", "And talks, without uniforms in the room.")
                    .pay(8, 6).does(&[Now(Prestige, 3), Unrest(-3), Mood(Of::Security, -5)]).mark("idn_first_islands_c").then("next", 30, 45),
                choose("Ask everybody for calm", "You have asked before, in several languages.")
                    .does(&[Now(Approval, -3), Unrest(1)]).mark("idn_first_islands_d").then("next", 30, 45),
            ]),
        step("next", "The General Who Would Not Leave", "medal", "A report names officers who looked away, last year and before. One of them sits in your cabinet. His friends in the barracks have let you know that they are worried, about him and about you.", &[
                choose("Dismiss him", "By telephone, from abroad, where nobody can stand outside your door.")
                    .pay(14, 0).does(&[Legit(6), Now(Prestige, 4), Mood(Of::Security, -7)]),
                choose("Send him to an embassy", "Far away, with a good garden.")
                    .pay(8, 2).does(&[Legit(1), Mood(Of::Security, -2)]),
                choose("Thank him for his service", "He understands it as he likes.")
                    .does(&[Mood(Of::Security, 4), Legit(-4)]),
            ]).echo(&[
                (Did("idn_first_islands_a"), "The navy has found rifles under crates of nails."),
                (Did("idn_first_islands_b"), "The elders have eaten together, and it was in all newspapers."),
                (Did("idn_first_islands_c"), "In Aceh people have read your offer, and they ask who will guard it."),
                (Did("idn_first_islands_d"), "The calm that you asked for has not come."),
            ]),
    ]),
    chain("kaz_first_steppe", "Oil and Rockets", Nation("KAZ"), &[], &[
        step("first", "The Steppe Has Two Treasures", "lightning", "{scene} In the south of the steppe Russia rents a place from which rockets fly, and last year two of them fell back to earth. The herders found the pieces. Last year's rent has been paid at last, half of it in goods, and the largest rockets are still not allowed to fly.", &[
                choose("Keep the large rockets on the ground", "First somebody cleans the steppe and pays the herders. Moscow will telephone.")
                    .pay(10, 0).does(&[Now(Prestige, 4), For(Income, 3, 540), Now(Tension, 1)]).mark("kaz_first_steppe_a").then("next", 30, 45),
                choose("Put oil money into a fund", "A part of every barrel for the grandchildren.")
                    .pay(10, 0).does(&[For(Income, 3, 1500), Now(EliteSupport, -1)]).mark("kaz_first_steppe_b").then("next", 30, 45),
                choose("Build clinics in the poorest places", "Many are near a well, and have seen nothing of it.")
                    .pay(0, 8).does(&[Now(Approval, 3), Mood(Of::Professionals, 5), Mood(Of::Business, -3)]).mark("kaz_first_steppe_c").then("next", 30, 45),
                choose("Let them fly again", "You have a promise, and a drawer for such letters.")
                    .does(&[Now(Prestige, -2), Mood(Of::Farmers, -3)]).mark("kaz_first_steppe_d").then("next", 30, 45),
            ]),
        step("next", "A Price in Spring", "coins", "The rouble is weak, and goods from across the border are cheaper than your own. Shopkeepers are content, and factories are not. The oil companies ask for a pipeline and offer three different maps.", &[
                choose("Choose the shortest pipeline", "It runs through one neighbour, who knows it.")
                    .pay(0, 8).does(&[For(Income, 6, 1200), Now(Prestige, -1)]),
                choose("Keep all three maps open", "Every neighbour stays polite as long as you hesitate.")
                    .pay(12, 0).does(&[Now(Prestige, 4), Mood(Of::Business, -2)]),
                choose("Wait for a better price", "The oil will not run away.")
                    .does(&[Mood(Of::Business, -3)]),
            ]).echo(&[
                (Did("kaz_first_steppe_a"), "The steppe has been cleaned in part, and Moscow telephones less often."),
                (Did("kaz_first_steppe_b"), "The fund has a name, an account and several admirers."),
                (Did("kaz_first_steppe_c"), "The first clinic is open, and there is a queue of horses outside."),
                (Did("kaz_first_steppe_d"), "The pieces of the rocket lie in a barn, and children play there."),
            ]),
    ]),
    chain("mmr_first_gates", "The Generals and the World", Nation("MMR"), &[], &[
        step("first", "The Letter from Geneva", "envelope", "{scene} The labour organisation of the United Nations says that villagers are made to carry loads and build roads for the army without pay. For the first time it may ask its members to act against a country.", &[
                choose("Forbid it in every command", "On paper today. In the hills when somebody checks.")
                    .pay(10, 0).does(&[Now(Prestige, 3), People(Folk::Farmers, 5), Mood(Of::Security, -5)]).mark("mmr_first_gates_a").then("next", 30, 45),
                choose("Let a delegation travel", "They choose the villages, and you choose the roads.")
                    .pay(8, 0).does(&[Now(Prestige, 4), Now(EliteSupport, -1)]).mark("mmr_first_gates_b").then("next", 30, 45),
                choose("Pay the villagers", "It is a small wage, and it is new.")
                    .pay(0, 6).does(&[Mood(Of::Farmers, 6), Mood(Of::Labour, 4), Mood(Of::Security, -5)]).mark("mmr_first_gates_c").then("next", 30, 45),
                choose("Call it an old custom", "Everybody here gives work for the common good, you write.")
                    .does(&[Now(Prestige, -4), Mood(Of::Security, 3)]).mark("mmr_first_gates_d").then("next", 30, 45),
            ]),
        step("next", "The House by the Lake", "house", "The winner of the last election still lives under watch, and foreign visitors ask to see her before they ask about gas. Some of your colleagues think that a talk would do no harm. They did not say it at the same table.", &[
                choose("Begin a talk in secret", "A car without a number, late in the evening.")
                    .pay(12, 0).does(&[Legit(4), Now(Prestige, 4), Now(EliteSupport, -2)]),
                choose("Open the universities again", "The students have waited for years, and so has the police.")
                    .pay(0, 5).does(&[People(Folk::Students, 8), Unrest(2)]),
                choose("Change the guard", "The house stays closed, and the visitors go to see the pagodas.")
                    .does(&[Now(Prestige, -2), Now(EliteSupport, 1)]),
            ]).echo(&[
                (Did("mmr_first_gates_a"), "The order has been read out in every command, once."),
                (Did("mmr_first_gates_b"), "The delegation has been driven on very good roads."),
                (Did("mmr_first_gates_c"), "The villagers have been paid, and they have counted it twice."),
                (Did("mmr_first_gates_d"), "Geneva has read about your custom, and it has not been moved."),
            ]),
    ]),
    chain("vnm_first_treaty", "The Treaty in the Drawer", Nation("VNM"), &[], &[
        step("first", "A Treaty Waits for a Signature", "handshake", "{scene} The text was agreed in outline last summer. Since then it has lain in a drawer, because it would open banks, telephones and shops to foreign firms, and some comrades ask who won the war.", &[
                choose("Sign it this year", "Shoes and shrimps would find a very large market.")
                    .pay(12, 0).does(&[For(Income, 6, 900), Now(Prestige, 3), Now(EliteSupport, -2)]).mark("vnm_first_treaty_a").then("next", 30, 45),
                choose("Ask for more time for state firms", "They need ten years, or say so.")
                    .pay(8, 0).does(&[Mood(Of::Labour, 4), Now(EliteSupport, 1), Now(Prestige, -1)]).mark("vnm_first_treaty_b").then("next", 30, 45),
                choose("Free the small firms first", "A new law lets anybody open a business without fifty stamps.")
                    .pay(6, 4).does(&[Mood(Of::Business, 7), Now(Administration, 1), Mood(Of::CivilService, -4)]).mark("vnm_first_treaty_c").then("next", 30, 45),
                choose("Leave it in the drawer", "It is a good drawer, and the war was long.")
                    .does(&[Now(EliteSupport, 1), Mood(Of::Business, -4)]).mark("vnm_first_treaty_d").then("next", 30, 45),
            ]),
        step("next", "The River Came Too High", "waves", "Autumn brought the worst floods for decades to the centre of the country, and the villages there are still rebuilding. The province asks for cement. Your trade officials ask you to think of the treaty.", &[
                choose("Send the cement", "And the soldiers who know how to mix it.")
                    .pay(0, 6).does(&[Now(Approval, 3), Mood(Of::Farmers, 5), Mood(Of::Security, -3)]),
                choose("Move villages to higher ground", "The old graves stay where the water comes.")
                    .pay(6, 6).does(&[Now(Administration, 1), Mood(Of::Farmers, -3), For(PublicMood, 1, 720)]),
                choose("Send a telegram of sympathy", "It will be read aloud, in a school without a roof.")
                    .does(&[Now(Approval, -3)]),
            ]).echo(&[
                (Did("vnm_first_treaty_a"), "The treaty is close, and lawyers on both sides sleep badly."),
                (Did("vnm_first_treaty_b"), "The state firms have thanked you for the time, and have begun to use it slowly."),
                (Did("vnm_first_treaty_c"), "New signs hang over small shops in every street."),
                (Did("vnm_first_treaty_d"), "The drawer is still closed."),
            ]),
    ]),
    chain("srb_first_bridges", "The Broken Bridges", Nation("SRB"), &[], &[
        step("first", "Bridges in the River", "anchor", "{scene} The power fails for hours in the coldest month, and hundreds of thousands of refugees live with relatives or in schools. Abroad, governments offer help to the towns that vote for the opposition.", &[
                choose("Repair the bridges first", "With your own steel, and with a ceremony at each of them.")
                    .pay(0, 10).does(&[Now(EliteSupport, 1), Now(Approval, 3), Mood(Of::Labour, 4)]).mark("srb_first_bridges_a").then("next", 30, 45),
                choose("Keep the power stations running", "Coal, spare parts and no speeches.")
                    .pay(0, 8).does(&[Now(EnergyCapacity, 2), Now(Approval, 2), Mood(Of::Labour, -3)]).mark("srb_first_bridges_b").then("next", 30, 45),
                choose("Let the help into every town", "Also into those where nobody votes for you.")
                    .pay(10, 0).does(&[Now(Prestige, 5), Mood(Of::Civic, 6), Now(EliteSupport, -2)]).mark("srb_first_bridges_c").then("next", 30, 45),
                choose("Blame those who dropped the bombs", "Everybody agrees, and it is still cold.")
                    .does(&[Now(EliteSupport, 1), Now(Prestige, -2)]).mark("srb_first_bridges_d").then("next", 30, 45),
            ]),
        step("next", "The Students Paint a Fist", "megaphone", "A clenched fist has appeared on walls all over the country, painted by students who have no leader and a good sense of humour. The police ask for orders, and the opposition asks for early elections.", &[
                choose("Promise a date for the vote", "You could win it. You could also lose it.")
                    .pay(12, 0).does(&[Legit(5), Mood(Of::Civic, 6), Now(EliteSupport, -2)]),
                choose("Arrest the painters", "There will be more paint tomorrow.")
                    .pay(0, 3).does(&[Mood(Of::Security, 4), Unrest(4), Now(Prestige, -4)]),
                choose("Have the walls washed", "It is cheap, and the walls are cleaner than before.")
                    .does(&[Mood(Of::Civic, -2)]),
            ]).echo(&[
                (Did("srb_first_bridges_a"), "The first bridge is open, and the ribbon has been cut three times."),
                (Did("srb_first_bridges_b"), "The lights have stayed on, on most evenings."),
                (Did("srb_first_bridges_c"), "Trucks with heating oil have reached towns that did not expect them."),
                (Did("srb_first_bridges_d"), "The speeches were long, and the rooms were cold."),
            ]),
    ]),
];
