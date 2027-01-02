//! Situations that many countries were in on 1 January 2000.
//!
//! Each is a story of two chapters. Its first card opens with the scene of the country
//! itself, `{scene}`, from `data/first-situations-2000.json`; the answers, their prices and
//! the second card are invented and have to be true of any country in the same position.
//! What the world measures decides whether a country can be in a situation at all.
use super::super::prelude::*;
use super::super::*;
use super::{Opening, Situation};

/// Every kind of situation, and what the world must measure for a country to be in it. An
/// event such as a storm or a trial leaves no number behind: there the condition only keeps
/// out countries with greater trouble.
#[rustfmt::skip]
pub(super) static SITUATIONS: &[Situation] = &[
    // ---- War and peace -----------------------------------------------------------
    Situation { when: &[Over(G::Unrest, 22)], game: "Fight.", opening: Opening { chain: "day_war", goals: &["broken_talks", "young_fields", "civil_service"], ahead: "The answer to your first orders comes in a few weeks." } },
    Situation { when: &[Over(G::Unrest, 14)], game: "Guard.", opening: Opening { chain: "day_border", goals: &["home_neighbours", "home_few_good", "foreign_service"], ahead: "Your first orders to the border troops have results in a few weeks." } },
    Situation { when: &[Peace, Over(G::Unrest, 15)], game: "Make peace.", opening: Opening { chain: "day_truce", goals: &["broken_guns", "home_councils", "social_contract"], ahead: "In a few weeks you will know whether the peace holds." } },
    Situation { when: &[Peace, Over(G::Unrest, 15)], game: "Reunite.", opening: Opening { chain: "day_land", goals: &["home_many_languages", "home_councils", "foreign_service"], ahead: "An answer from the other side of the line comes in a few weeks." } },
    Situation { when: &[Over(G::Unrest, 15), Under(G::Wealth, 3_000)], game: "Shelter.", opening: Opening { chain: "day_camps", goals: &["home_neighbours", "foreign_service"], ahead: "The aid agencies count the tents again in a few weeks." } },
    // ---- Who governs -------------------------------------------------------------
    Situation { when: &[Ruled(CROWN)], game: "Reign.", opening: Opening { chain: "day_throne", goals: &["home_books", "open_government"], ahead: "The petitioners return in a few weeks to hear more." } },
    Situation { when: &[Ruled(JUNTA)], game: "Command.", opening: Opening { chain: "day_soldiers", goals: &["home_ballot", "home_few_good", "open_government"], ahead: "The barracks give their answer in a few weeks." } },
    Situation { when: &[Ruled(PERSON | PARTY)], game: "Control.", opening: Opening { chain: "day_circle", goals: &["home_strong_hand", "home_books", "civil_service"], ahead: "The circle shows in a few weeks what it thinks of your list." } },
    Situation { when: &[Under(G::Vote, 367)], game: "Campaign.", opening: Opening { chain: "day_vote", goals: &["home_books", "open_government"], ahead: "The next surprise of the campaign comes in a few weeks." } },
    Situation { when: &[Over(G::Unrest, 15), Under(G::Wealth, 3_000)], game: "Reconcile.", opening: Opening { chain: "day_result", goals: &["home_handover", "home_ballot", "home_watchdog", "open_government"], ahead: "The other side gives its answer in a few weeks." } },
    Situation { when: &[Peace, Under(G::Unrest, 27)], game: "Take over.", opening: Opening { chain: "day_change", goals: &["home_books", "civil_service"], ahead: "The first strike of the new year comes in a few weeks." } },
    Situation { when: &[Peace, Under(G::Unrest, 27)], game: "Investigate.", opening: Opening { chain: "day_case", goals: &["home_watchdog", "open_government"], ahead: "The case returns to your desk in a few weeks." } },
    Situation { when: &[Either(&[Over(G::Peoples, 2), Over(G::Unrest, 22)])], game: "Unite.", opening: Opening { chain: "day_peoples", goals: &["home_many_languages", "home_councils", "social_contract"], ahead: "The communities answer in a few weeks." } },
    Situation { when: &[Over(G::Towns, 25), Under(G::Wealth, 9_000)], game: "Protect.", opening: Opening { chain: "day_streets", goals: &["home_watchdog", "social_contract"], ahead: "The police count again in a few weeks." } },
    // ---- Money and work ----------------------------------------------------------
    Situation { when: &[Either(&[Over(G::Energy, 95), Under(G::People, 5)])], game: "Diversify.", opening: Opening { chain: "day_income", goals: &["oil_refinery", "isle_fish", "mid_zone", "growth_compact"], ahead: "The first results of your budget arrive in a few weeks." } },
    Situation { when: &[Either(&[Over(G::Debt, 59), Under(G::Administration, 51)])], game: "Save.", opening: Opening { chain: "day_debts", goals: &["home_lenders", "home_no_lenders", "growth_compact"], ahead: "The creditors send visitors in a few weeks." } },
    Situation { when: &[Over(G::Prices, 25)], game: "Stabilise.", opening: Opening { chain: "day_money", goals: &["home_lenders", "home_no_lenders", "growth_compact"], ahead: "The shops show in a few weeks whether they believe you." } },
    Situation { when: &[Under(G::Administration, 51)], game: "Calm.", opening: Opening { chain: "day_prices", goals: &["home_watchdog", "social_contract"], ahead: "The street gives its answer in a few weeks." } },
    Situation { when: &[Peace, Over(G::Towns, 40)], game: "Employ.", opening: Opening { chain: "day_work", goals: &["plan_slow", "home_workshops", "mid_zone", "growth_compact"], ahead: "The labour offices count again in a few weeks." } },
    Situation { when: &[Peace, Over(G::Wealth, 9_000)], game: "Invest.", opening: Opening { chain: "day_surplus", goals: &["calm_newcomers", "calm_lab", "social_contract"], ahead: "A good year shows its other side in a few weeks." } },
    Situation { when: &[Ruled(VOTE), Over(G::Wealth, 3_000)], game: "Join.", opening: Opening { chain: "day_europe", goals: &["plan_standards", "isle_banks", "home_watchdog", "civil_service"], ahead: "The first report from Brussels arrives in a few weeks." } },
    Situation { when: &[Peace, Under(G::Wealth, 9_000)], game: "Trade.", opening: Opening { chain: "day_door", goals: &["home_open_door", "export_offensive"], ahead: "The first ships under your answer arrive in a few weeks." } },
    // ---- What people live with ---------------------------------------------------
    Situation { when: &[Under(G::Unrest, 27)], game: "Rebuild.", opening: Opening { chain: "day_storm", goals: &["isle_storm", "home_roads", "harvest_guarantee"], ahead: "The first families ask in a few weeks when they can go home." } },
    Situation { when: &[Under(G::Wealth, 3_000)], game: "Feed.", opening: Opening { chain: "day_hunger", goals: &["young_fields", "harvest_guarantee"], ahead: "The next count of the stores comes in a few weeks." } },
    Situation { when: &[Under(G::Wealth, 3_000)], game: "Teach.", opening: Opening { chain: "day_schools", goals: &["home_schools", "young_girls", "social_contract"], ahead: "The first school reports arrive in a few weeks." } },
    Situation { when: &[Peace, Under(G::Unrest, 22)], game: "Heal.", opening: Opening { chain: "day_clinic", goals: &["home_clinics", "social_contract"], ahead: "The clinics report again in a few weeks." } },
    Situation { when: &[Under(G::People, 1)], game: "Connect.", opening: Opening { chain: "day_ship", goals: &["isle_fish", "isle_storm", "home_roads"], ahead: "The next ship brings news in a few weeks." } },
];

#[rustfmt::skip]
pub(super) static CHAINS: &[Chain] = &[
    chain("day_war", "The War at Home", System(ANY), &[], &[
        step("orders", "Orders for the New Year", "sword",
            "{scene} The general staff has put its map on your desk. The troops can hold what they have, but not everywhere at once, and the villages in between belong to whoever comes at night.",
            &[
                choose("Order an offensive", "Hit them before the season changes. If it fails, there is no reserve.")
                    .pay(0, 8).odds(45, Force, &[], &[Now(Approval, 3), Mood(Of::Security, 6), Unrest(-3)], &[Now(Army, -4), Legit(-4), Unrest(3)]).mark("day_war_attack").then("winter", 30, 45),
                choose("Let a messenger cross the lines", "Nobody has to know who asked first. The officers will find out, and be angry.")
                    .pay(10, 0).does(&[Now(Prestige, 2), Mood(Of::Security, -5), Mood(Of::Civic, 5)]).mark("day_war_talk").then("winter", 30, 45),
                choose("Protect the roads and the harvest", "Give up the hills for now, and guard what feeds the towns.")
                    .does(&[Now(FoodCapacity, 1), Mood(Of::Farmers, 5), Mood(Of::Security, -4), Now(Approval, -1)]).mark("day_war_roads").then("winter", 30, 45),
                choose("Leave it to the commanders", "They know the ground. What they do there will be done in your name.")
                    .does(&[Mood(Of::Security, 5), Legit(-3), Unrest(2)]).mark("day_war_free").then("winter", 30, 45),
            ]),
        step("winter", "Letters from the Front", "envelope",
            "A month of the new year is over, and the lists of the dead lie beside the bills for fuel and boots. Families in {country} ask what the next month is for.",
            &[
                choose("Pay the soldiers first", "Men who are paid do not sell their rifles. Everybody else waits.")
                    .pay(0, 8).does(&[Now(Readiness, 4), Mood(Of::Security, 6), Mood(Of::Labour, -4)]),
                choose("Open the way for relief", "Food and doctors pass on both sides of the line, and so does news.")
                    .pay(8, 0).does(&[Now(Prestige, 4), Now(Approval, 2), Mood(Of::Security, -4)]),
                choose("Offer land and pardon to fighters", "Those who come home this month are asked no questions.")
                    .odds(50, Home, &[(Did("day_war_talk"), 12, "a messenger has already been heard"), (Did("day_war_free"), -8, "the villages remember the soldiers")], &[Unrest(-6), Legit(4)], &[Mood(Of::Security, -6), Now(Approval, -3)]),
                choose("Ask for patience", "Promise that the end is near, and change nothing.")
                    .does(&[Now(Approval, -2), Mood(Of::Security, 2)]),
            ]).echo(&[
                (Did("day_war_attack"), "The offensive is on everybody's lips, praised in the capital and cursed near the front."),
                (Did("day_war_talk"), "The messenger has come back alive, with a list of conditions."),
                (Did("day_war_roads"), "The markets are full again, and the hills are lost for the season."),
                (Did("day_war_free"), "Foreign reporters write about burnt villages, and they name your government."),
            ]),
    ]),
    chain("day_border", "The Unquiet Border", System(ANY), &[], &[
        step("post", "Orders for the Border", "jeep",
            "{scene} The commander has called three times since midnight. The soldiers want to know whether they are there to fight, to wait or to come home.",
            &[
                choose("Send more troops", "Nobody doubts your will, and everybody sees the bill.")
                    .pay(0, 10).does(&[Now(Readiness, 4), Mood(Of::Security, 6), Now(Tension, 1), Mood(Of::Labour, -4)]).mark("day_border_more").then("return", 30, 45),
                choose("Offer the neighbour a quiet meeting", "Two officers and one tent, without flags or reporters.")
                    .pay(10, 0).odds(50, Abroad, &[], &[Now(Prestige, 4), Now(Tension, -1), Mood(Of::Civic, 4)], &[Now(Prestige, -2), Mood(Of::Security, -4)]).mark("day_border_tent").then("return", 30, 45),
                choose("Begin to bring them home", "The families will thank you. Others will move into the empty positions.")
                    .does(&[Now(Approval, 3), Mood(Of::Security, -7), Now(Prestige, -2)]).mark("day_border_home").then("return", 30, 45),
                choose("Hold the line and wait", "Change nothing, and hope that the other side does the same.")
                    .does(&[Mood(Of::Security, 2), Now(Approval, -1)]).mark("day_border_wait").then("return", 30, 45),
            ]),
        step("return", "What the Border Costs", "coins",
            "The defence ministry has counted the first weeks of the year. Fuel, pay and medicine for the border cost more than the whole budget for new roads, and traders ask when they can cross again.",
            &[
                choose("Pay the bill", "The money comes out of the reserve, and the soldiers keep their positions.")
                    .pay(0, 8).does(&[Mood(Of::Security, 5), Now(Readiness, 3), Mood(Of::Labour, -4)]),
                choose("Open the crossings by day", "Traders pass, and so may others.")
                    .odds(60, Desk, &[(Did("day_border_tent"), 12, "both commanders have met")], &[For(Income, 6, 540), Mood(Of::Business, 6)], &[Unrest(3), Mood(Of::Security, -5)]),
                choose("Ask for foreign observers", "Men with blue helmets see both sides, including yours.")
                    .pay(10, 0).does(&[Now(Prestige, 4), Now(Tension, -1), Mood(Of::Security, -4)]),
                choose("Take it from the ministries", "Every office gives up something, and every office complains.")
                    .does(&[Mood(Of::CivilService, -6), Now(Administration, -1), Mood(Of::Security, 3)]),
            ]).echo(&[
                (Did("day_border_more"), "The new battalions have dug in, and the other side has done the same."),
                (Did("day_border_tent"), "The two officers now know each other by name."),
                (Did("day_border_home"), "The first buses with soldiers were met with flowers."),
                (Did("day_border_wait"), "Nothing has happened, and nobody knows for how long."),
            ]),
    ]),
    chain("day_throne", "The Crown and the Voices", System(ANY), &[], &[
        step("petition", "A Petition at the Palace", "crown",
            "{scene} On the first morning of the year a petition lies at the palace gate. It is polite, it is signed with full names, and it asks for a share in the decisions.",
            &[
                choose("Receive the petitioners", "Tea, two hours and no promise. The whole country will know that you listened.")
                    .pay(8, 0).does(&[Legit(5), Mood(Of::Civic, 7), Loyal(-4), Mood(Of::Security, -3)]).mark("day_throne_tea").then("council", 30, 45),
                choose("Promise work instead of votes", "Announce jobs and houses, and leave the question of power aside.")
                    .pay(0, 10).does(&[Now(Approval, 4), Mood(Of::Labour, 5), Mood(Of::Civic, -3)]).mark("day_throne_work").then("council", 30, 45),
                choose("Send the elders to talk to them", "Old families know how to say no without breaking anything.")
                    .odds(55, Circle, &[], &[Loyal(4), Unrest(-3), Legit(2)], &[Mood(Of::Civic, -6), Unrest(3)]).mark("day_throne_elders").then("council", 30, 45),
                choose("Let the police keep the names", "Nobody is arrested. Everybody who signed will hear about it.")
                    .does(&[Loyal(3), Mood(Of::Civic, -8), Legit(-3)]).mark("day_throne_list").then("council", 30, 45),
            ]),
        step("council", "Who May Speak for the People", "gavel",
            "The petition has been copied so often that it is read aloud in cafés and at weddings. Your advisers in {country} agree that silence is no longer an answer. They do not agree on anything else.",
            &[
                choose("Let towns elect their councils", "Water, streets and markets are decided by people who were voted for.")
                    .pay(10, 0).does(&[Legit(6), Mood(Of::Civic, 7), Loyal(-5), Now(Administration, -1)]),
                choose("Name a council of experts", "Clever people may speak, and you choose who is clever.")
                    .does(&[Mood(Of::Professionals, 6), Mood(Of::Civic, -4), Now(Administration, 1)]),
                choose("Say that the time has not come", "The country needs calm more than debates.")
                    .odds(50, Circle, &[(Did("day_throne_list"), -10, "those who signed have not forgotten the police"), (Did("day_throne_work"), 8, "many have work now")], &[Loyal(4), Unrest(-2)], &[Unrest(6), Legit(-4)]),
            ]).echo(&[
                (Did("day_throne_tea"), "Those who were received repeat every word that you said."),
                (Did("day_throne_work"), "The new jobs were taken within a day, and the queue is still long."),
                (Did("day_throne_elders"), "The elders say that the young listened and did not agree."),
                (Did("day_throne_list"), "Some who signed have lost their posts, and their children do not greet the guards."),
            ]),
    ]),
    chain("day_soldiers", "The Barracks and the Ballot", System(ANY), &[], &[
        step("date", "Everybody Wants a Date", "calendar",
            "{scene} Ambassadors, judges and sergeants all ask the same question today: who governs, and until when?",
            &[
                choose("Set a timetable for civilian rule", "A public calendar, with a day for every step. The officers will count along.")
                    .pay(10, 0).does(&[Legit(6), Now(Prestige, 4), Mood(Of::Security, -7)]).mark("day_soldiers_date").then("pay", 30, 45),
                choose("Pay what the barracks are owed", "Late wages have started more coups than bad ideas.")
                    .pay(0, 10).does(&[Mood(Of::Security, 8), Mood(Of::Labour, -4), Now(Readiness, 3)]).mark("day_soldiers_paid").then("pay", 30, 45),
                choose("Send ambitious officers abroad", "Every embassy needs a military attaché. Some will see through it.")
                    .odds(50, Circle, &[], &[Legit(3), Unrest(-3)], &[Mood(Of::Security, -8), Unrest(4)]).mark("day_soldiers_sent").then("pay", 30, 45),
                choose("Ask for time", "First order, then dates. It is what every government like this has said.")
                    .does(&[Legit(-4), Mood(Of::Security, 4), Now(Prestige, -2)]).mark("day_soldiers_time").then("pay", 30, 45),
            ]),
        step("pay", "A Delegation of Sergeants", "medal",
            "Twelve sergeants wait in the courtyard of the ministry. They have left their weapons at the gate, which is meant as a message. They want barracks with roofs, promotion by service, and a word about how all this began.",
            &[
                choose("Promise a pardon for all sides", "Nobody is asked what was done. Peace now, and questions for later governments.")
                    .does(&[Mood(Of::Security, 7), Legit(-5), Mood(Of::Civic, -6)]),
                choose("Repair the barracks", "Roofs, beds and boots, and nothing in writing about politics.")
                    .pay(0, 7).does(&[Mood(Of::Security, 6), Now(Readiness, 2), Mood(Of::Civic, -4)]),
                choose("Put the army under a civilian minister", "Orders and money come from one office, and nobody there wears a uniform.")
                    .odds(50, Home, &[(Did("day_soldiers_date"), 10, "the timetable is public"), (Did("day_soldiers_paid"), 8, "the wages are paid")], &[Legit(7), Now(Administration, 1), Now(Prestige, 3)], &[Unrest(6), Mood(Of::Security, -7)]),
            ]).echo(&[
                (Did("day_soldiers_date"), "Someone has pinned your timetable to the door of the mess."),
                (Did("day_soldiers_paid"), "They thank you for the wages and do not smile."),
                (Did("day_soldiers_sent"), "They ask when their officers will return from abroad."),
                (Did("day_soldiers_time"), "They remark that they have been patient."),
            ]),
    ]),
    chain("day_income", "One Source of Income", System(ANY), &[], &[
        step("budget", "A Budget on One Leg", "drop",
            "{scene} The finance ministry has drawn up two budgets for the year, one for a good price and one for a bad one. Only you can say which of them is printed.",
            &[
                choose("Save the first good months", "Put money aside before anybody has seen it. The ministries will call it hoarding.")
                    .does(&[Now(Cash, 12), Mood(Of::CivilService, -5), Now(Approval, -2)]).mark("day_income_save").then("offer", 30, 45),
                choose("Build something that lasts", "Workshops, schools and a harbour, begun this year while the money is there.")
                    .pay(0, 15).does(&[For(Production, 2, 900), Mood(Of::Labour, 5), Mood(Of::Business, 3)]).mark("day_income_build").then("offer", 30, 45),
                choose("Raise wages and pensions", "Everybody feels it at once, and nobody will ever let you take it back.")
                    .does(&[Now(Approval, 4), For(Income, -8, 720), Mood(Of::Labour, 4), Mood(Of::Business, -3)]).mark("day_income_wages").then("offer", 30, 45),
                choose("Print the hopeful budget", "Plan with the good price and borrow if it falls.")
                    .odds(50, Luck, &[], &[Now(Cash, 14), Now(Approval, 2)], &[Now(Cash, -14), Mood(Of::Business, -5)]).mark("day_income_hope").then("offer", 30, 45),
            ]),
        step("offer", "Buyers with Fountain Pens", "briefcase",
            "Three foreign firms have asked for a meeting in the same week. Each would like to run what earns {country} its living for the next twenty years, and each has brought a cheque.",
            &[
                choose("Sign with the highest bidder", "The cheque is large, and the contract is long.")
                    .does(&[Now(Cash, 25), For(Income, -10, 1800), Mood(Of::Labour, -5)]),
                choose("Take partners, and keep the majority", "Less money today, and a seat at the head of the table.")
                    .pay(10, 0).odds(60, Desk, &[(Did("day_income_save"), 10, "you can afford to wait")], &[For(Income, 14, 1500), Now(Prestige, 2)], &[Now(Prestige, -2), Mood(Of::Business, -4)]),
                choose("Keep it in national hands", "It stays ours, with our old machines.")
                    .does(&[Mood(Of::Labour, 5), Now(Approval, 1), Mood(Of::Business, -5)]),
            ]).echo(&[
                (Did("day_income_save"), "They have heard of the savings and offer to look after them as well."),
                (Did("day_income_build"), "The cranes at the new sites have impressed them."),
                (Did("day_income_wages"), "They ask politely how the new wages will be paid."),
                (Did("day_income_hope"), "They know the price you have planned with, and they mention it often."),
            ]),
    ]),
    chain("day_circle", "The Inner Circle", System(ANY), &[], &[
        step("names", "The List of Names", "users",
            "{scene} On the first day of the year the leader of {country} confirms every high post. The list has always been a formality. This time several names have a question mark in pencil.",
            &[
                choose("Confirm everybody", "Nobody is offended, and nothing gets better.")
                    .does(&[Loyal(5), Now(Administration, -1), Mood(Of::Professionals, -4)]).mark("day_circle_all").then("dinner", 30, 45),
                choose("Bring in people who can do the work", "Engineers and teachers in place of cousins. The cousins have long memories.")
                    .pay(12, 0).does(&[Now(Administration, 2), Mood(Of::Professionals, 7), Loyal(-7), Mood(Of::CivilService, -4)]).mark("day_circle_new").then("dinner", 30, 45),
                choose("Move everybody one chair further", "Whoever is new in a post has no friends there yet.")
                    .odds(55, Circle, &[], &[Loyal(4), Heir(6)], &[Loyal(-6), Mood(Of::CivilService, -5)]).mark("day_circle_chairs").then("dinner", 30, 45),
                choose("Make an example of one of them", "He has stolen no more than the others, but everybody knows about his.")
                    .does(&[Now(Approval, 3), Loyal(-4), Legit(2), Mood(Of::CivilService, -3)]).mark("day_circle_one").then("dinner", 30, 45),
            ]),
        step("dinner", "Who Comes after You", "hourglass",
            "At a private dinner somebody has asked aloud what will become of {country} after you. The table went quiet. By morning the question has reached every ministry and two embassies.",
            &[
                choose("Name a successor", "The question has an answer, and the answer has enemies.")
                    .pay(8, 0).does(&[Heir(18), Loyal(-4), Mood(Of::Civic, -3)]),
                choose("Write rules for the day", "A council, a date and a vote. It binds you as well.")
                    .pay(12, 0).does(&[Heir(10), Legit(6), Loyal(-3), Mood(Of::Civic, 4), Mood(Of::Security, -3)]),
                choose("Laugh it off", "You have never felt better.")
                    .odds(50, Circle, &[(Did("day_circle_all"), 10, "everybody has kept a post"), (Did("day_circle_one"), -8, "the circle has seen how fast one can fall")], &[Loyal(4)], &[Heir(-8), Unrest(3), Loyal(-4)]),
                choose("Find out who asked", "The security service has a list of the guests.")
                    .does(&[Mood(Of::Security, 4), Loyal(-3), Legit(-2)]),
            ]).echo(&[
                (Did("day_circle_all"), "It was one of the names with a question mark."),
                (Did("day_circle_new"), "The new ministers were not invited, and they have heard about it all the same."),
                (Did("day_circle_chairs"), "Nobody at the table sat where he sat last year."),
                (Did("day_circle_one"), "One chair was empty, and everybody looked at it."),
            ]),
    ]),
    chain("day_debts", "The Creditors' Letter", System(ANY), &[], &[
        step("letter", "A Letter from the Creditors", "envelope",
            "{scene} The creditors are ready to talk about relief. They want to see a plan first, and the plan has to say who will pay for it.",
            &[
                choose("Accept their conditions", "New loans, fixed limits, and visitors who read every account.")
                    .does(&[Now(Cash, 15), Mood(Of::Labour, -7), Mood(Of::Business, 4), Now(Approval, -2)]).mark("day_debts_yes").then("visit", 30, 45),
                choose("Tie relief to schools and clinics", "Whatever is forgiven is spent on children. It needs friends in many capitals.")
                    .pay(12, 0).odds(55, Abroad, &[], &[Now(Cash, 18), Mood(Of::Professionals, 6), Now(Prestige, 3)], &[Now(Prestige, -2), Mood(Of::CivilService, -4)]).mark("day_debts_children").then("visit", 30, 45),
                choose("Pay on time and cut at home", "Nobody lectures those who pay. Nobody at home will thank you.")
                    .does(&[Now(Prestige, 3), Now(Approval, -4), Mood(Of::Business, 4), Mood(Of::CivilService, -4)]).mark("day_debts_paid").then("visit", 30, 45),
                choose("Ask where the money went", "Some of these loans built nothing. Publish the old contracts.")
                    .does(&[Mood(Of::Civic, 6), Now(Approval, 2), Mood(Of::Business, -6), With("all", -1)]).mark("day_debts_old").then("visit", 30, 45),
            ]),
        step("visit", "The Visitors Have Read Everything", "search",
            "Four serious visitors have spent two weeks in the archives of the finance ministry. They have found a second set of books, three offices that nobody could explain, and more tax arrears than anybody had guessed.",
            &[
                choose("Close the three offices", "Their staff have relatives in every ministry.")
                    .does(&[Now(Administration, 1), Mood(Of::CivilService, -7), Now(Cash, 5)]),
                choose("Collect the arrears", "It begins with people you know.")
                    .odds(50, Desk, &[(Did("day_debts_old"), 8, "the old contracts are public")], &[Now(Cash, 14), Legit(4)], &[Mood(Of::Business, -7), Now(Cash, 3)]),
                choose("Pay for one honest set of books", "New rules, new staff and a report that anybody can buy.")
                    .pay(5, 6).does(&[Now(Administration, 2), Legit(4), Mood(Of::CivilService, -4)]),
                choose("Thank them and wave goodbye", "They fly home on Friday.")
                    .does(&[Now(Prestige, -3), Mood(Of::CivilService, 4), Now(Administration, -1)]),
            ]).echo(&[
                (Did("day_debts_yes"), "The next payment depends on what they write."),
                (Did("day_debts_children"), "They have also visited a school and counted the desks."),
                (Did("day_debts_paid"), "They praise the punctual payments and ask how long the clinics can go without medicine."),
                (Did("day_debts_old"), "They have read the old contracts too, and were silent for some time."),
            ]),
    ]),
    chain("day_surplus", "Money to Spare", System(ANY), &[], &[
        step("wishes", "Eleven Ministries, Eleven Plans", "vault",
            "{scene} More money comes in than anybody had planned, and the finance minister calls it the most dangerous moment of all: every ministry in {country} has written down what it would do with it, and every plan is reasonable.",
            &[
                choose("Lower taxes", "People know best what they need. Firms cheer, hospitals do not.")
                    .does(&[Now(Approval, 3), Mood(Of::Business, 6), Mood(Of::Professionals, -5), For(Income, -8, 900)]).mark("day_surplus_tax").then("prices", 30, 45),
                choose("Care for the old", "More nurses and better pensions, for a country that grows older every year.")
                    .pay(0, 12).does(&[For(PublicMood, 1, 900), Mood(Of::Professionals, 5), Now(Approval, 2)]).mark("day_surplus_care").then("prices", 30, 45),
                choose("Invest in laboratories", "Nobody will notice before the next election but one.")
                    .pay(0, 12).does(&[Science(60), For(Research, 2, 900), Mood(Of::Business, 3)]).mark("day_surplus_lab").then("prices", 30, 45),
                choose("Put it away", "For the years in which nobody asks what to do with it.")
                    .does(&[Now(Cash, 10), Now(Approval, -2), Mood(Of::Labour, -3)]).mark("day_surplus_save").then("prices", 30, 45),
            ]),
        step("prices", "Too Few Hands", "house",
            "Builders in {country} answer the telephone today and come next year. Flats cost more than last year, and firms look for staff who do not exist. A good year has its own way of becoming a problem.",
            &[
                choose("Invite workers from abroad", "The jobs are filled, and the question of who belongs here arrives with them.")
                    .does(&[For(Income, 8, 900), Mood(Of::Business, 6), Mood(Of::Labour, -5), Now(Approval, -1)]),
                choose("Build flats on public land", "Ten thousand doors with affordable rents. The owners of old flats object.")
                    .pay(0, 10).does(&[Now(Approval, 3), Mood(Of::Labour, 5), Mood(Of::Business, -4)]),
                choose("Cool things down", "Fewer public orders this year. The complaints start tomorrow and the prices fall later.")
                    .odds(60, Desk, &[(Did("day_surplus_save"), 10, "the money is still in the vault"), (Did("day_surplus_tax"), -8, "the tax cut heats up the shops")], &[Now(Administration, 1), For(PublicMood, 1, 540)], &[Now(Approval, -4), Mood(Of::Labour, -4)]),
            ]).echo(&[
                (Did("day_surplus_tax"), "The tax cut has mostly been spent on kitchens."),
                (Did("day_surplus_care"), "The new posts for nurses are open, and nobody applies."),
                (Did("day_surplus_lab"), "The laboratories have hired the last free electricians."),
                (Did("day_surplus_save"), "Everybody knows that there is money, and nobody understands why you do not use it."),
            ]),
    ]),
    chain("day_schools", "A Classroom without a Teacher", System(ANY), &[], &[
        step("bell", "The Bell Rings, Nobody Comes", "graduation",
            "{scene} The education ministry has counted its teachers again. Many classes in {country} will have ninety children this year, and some will have no adult at all.",
            &[
                choose("Train village teachers in a year", "Young people with a school certificate and twelve months of lessons. The unions call it a cheap trick.")
                    .pay(0, 6).does(&[For(PublicMood, 1, 900), Mood(Of::Farmers, 6), Mood(Of::Labour, -5)]).mark("day_schools_quick").then("fees", 30, 45),
                choose("Ask foreign friends for teachers", "They come with books, and with ideas about what is in them.")
                    .pay(10, 0).does(&[For(Research, 1, 720), Now(Prestige, 2), Mood(Of::Faith, -4)]).mark("day_schools_guests").then("fees", 30, 45),
                choose("Let villages open their own", "Parents build a room and pay in grain. The poor villages stay without one.")
                    .odds(55, Home, &[], &[Now(Approval, 3), Mood(Of::Farmers, 5)], &[Now(Approval, -2), Unrest(2)]).mark("day_schools_own").then("fees", 30, 45),
                choose("Teach in two shifts", "One half of the children in the morning, one half after noon, and the same teacher all day.")
                    .does(&[Mood(Of::Professionals, -6), Now(Approval, 2)]).mark("day_schools_shift").then("fees", 30, 45),
            ]),
        step("fees", "What a School Year Costs", "coins",
            "At the end of the month many desks are empty again. It is not because of the lessons. Parents have to choose between the school fee and seed, and girls are the first to stay at home.",
            &[
                choose("Abolish the fee", "The classrooms fill in a week, and so do the lists of what is missing.")
                    .pay(0, 8).does(&[Now(Approval, 4), For(PublicMood, 1, 720), Mood(Of::Professionals, -3)]),
                choose("Give every girl a meal at noon", "A hot lunch brings more children than any speech.")
                    .pay(0, 5).does(&[People(Folk::Farmers, 4), Now(Prestige, 2), Mood(Of::Farmers, 3), Mood(Of::Professionals, -3)]),
                choose("Let fees follow the harvest", "Families pay after they have sold. Schools must live on credit until then.")
                    .odds(55, Desk, &[(Did("day_schools_own"), 10, "the villages already keep their own accounts")], &[Mood(Of::Farmers, 6), Now(Approval, 2)], &[Mood(Of::Professionals, -6), Now(Administration, -1)]),
                choose("Keep the fee", "Without it there is no chalk either.")
                    .does(&[Now(Approval, -3), Mood(Of::CivilService, 3)]),
            ]).echo(&[
                (Did("day_schools_quick"), "The first village teachers have written home, proud and tired."),
                (Did("day_schools_guests"), "The foreign teachers ask where the girls have gone."),
                (Did("day_schools_own"), "Forty villages have finished a roof, and hundreds have not begun."),
                (Did("day_schools_shift"), "Some teachers fall asleep before the second shift does."),
            ]),
    ]),
    chain("day_work", "Looking for Work", System(ANY), &[], &[
        step("queue", "The Queue at the Labour Office", "factory",
            "{scene} The first working day of the year begins before dawn, with a queue around the block of the labour office. The minister asks what the people in it should be told.",
            &[
                choose("Start public works", "Roads and drains, dug by those who have no job. It lasts as long as the money.")
                    .pay(0, 12).does(&[Now(Approval, 3), Mood(Of::Labour, 7), Unrest(-2)]).mark("day_work_roads").then("gate", 30, 45),
                choose("Make hiring cheaper", "Lower charges and shorter notice. The unions will march.")
                    .does(&[For(Income, 8, 900), Mood(Of::Business, 7), Mood(Of::Labour, -8)]).mark("day_work_cheap").then("gate", 30, 45),
                choose("Look for an investor", "One large factory would change a whole province. Everybody else is courting it too.")
                    .pay(10, 0).odds(45, Abroad, &[], &[For(Production, 3, 1200), Mood(Of::Labour, 5), Now(Approval, 2)], &[Now(Prestige, -2), Now(Approval, -2)]).mark("day_work_guest").then("gate", 30, 45),
                choose("Say that growth takes time", "It is true, and it feeds nobody this month.")
                    .does(&[Now(Approval, -3), Mood(Of::Business, 3)]).mark("day_work_wait").then("gate", 30, 45),
            ]),
        step("gate", "The Works Announce a Closure", "warning",
            "The largest employer of a provincial town will close at the end of the month. Two thousand people stand at the gate. The mayor says that the town was built for the works, and not the other way round.",
            &[
                choose("Buy time with public money", "The machines are old, but so are the workers.")
                    .pay(0, 8).does(&[Mood(Of::Labour, 6), Now(Approval, 2), For(Production, -1, 540)]),
                choose("Help people instead of the works", "A year of wages and training for everyone who leaves.")
                    .pay(0, 6).odds(60, Desk, &[(Did("day_work_guest"), 10, "a new employer already looks for staff"), (Did("day_work_roads"), 6, "the road works take on some of them")], &[For(Income, 6, 720), Mood(Of::Labour, 4)], &[Mood(Of::Labour, -5), Now(Approval, -2)]),
                choose("Let it close", "Somebody has to say it.")
                    .does(&[Now(Administration, 1), Mood(Of::Labour, -7), Now(Approval, -3), Mood(Of::Business, 4)]),
            ]).echo(&[
                (Did("day_work_roads"), "Some of them ask for a shovel on the new road."),
                (Did("day_work_cheap"), "Their notice is shorter than it was last year, and they know who changed it."),
                (Did("day_work_guest"), "They have read about the investor and ask when he comes to their town."),
                (Did("day_work_wait"), "One of them carries your words about growth on a cardboard sign."),
            ]),
    ]),
    chain("day_truce", "A Peace on Paper", System(ANY), &[], &[
        step("arms", "Guns under the Beds", "dove",
            "{scene} The papers are signed, and the men who fought have gone home with their rifles. A list on your desk says how many weapons were handed in last month. It is a short list.",
            &[
                choose("Buy the weapons back", "Cash for every rifle, no questions asked. Some will sell you the old one and keep the new one.")
                    .pay(0, 7).odds(60, Desk, &[], &[Unrest(-5), Legit(4)], &[Unrest(-1), Mood(Of::Business, -4)]).mark("day_truce_cash").then("village", 30, 45),
                choose("Take former fighters into the army", "Yesterday's enemies share a barracks. The old soldiers will not like it.")
                    .pay(10, 0).does(&[Unrest(-4), Now(Readiness, 2), Mood(Of::Security, -7)]).mark("day_truce_ranks").then("village", 30, 45),
                choose("Search the houses", "It finds weapons, and it finds people who remember the last search.")
                    .does(&[Mood(Of::Security, 5), Unrest(3), Legit(-3)]).mark("day_truce_search").then("village", 30, 45),
                choose("Leave it to time", "Nobody shoots today. That is more than last year.")
                    .does(&[Now(Approval, 1), Legit(-2)]).mark("day_truce_time").then("village", 30, 45),
            ]),
        step("village", "Two Families, One House", "house",
            "A family has come home after the war and found another family living in its house. Both have papers, both have children, and both have cousins. The whole district waits for what the government says, because there are hundreds of such houses.",
            &[
                choose("The house goes to those who fled", "The law is clear. The others need a roof by tonight.")
                    .pay(0, 6).does(&[Legit(5), Now(Prestige, 3), Unrest(1)]),
                choose("Let the elders decide", "Every village finds its own answer, and not every answer is fair.")
                    .odds(55, Home, &[(Did("day_truce_cash"), 8, "there are fewer weapons in the houses"), (Did("day_truce_search"), -10, "the searches are not forgotten")], &[Unrest(-4), Now(Approval, 2)], &[Unrest(5), Legit(-3)]),
                choose("Build a second house", "It costs more than a judge and less than a war.")
                    .pay(0, 9).does(&[Unrest(-4), Now(Approval, 3), Mood(Of::Labour, 3), Legit(-2)]),
                choose("Declare the question closed", "Whoever lives there now stays there.")
                    .does(&[Now(Administration, 1), Legit(-5), Now(Prestige, -3)]),
            ]).echo(&[
                (Did("day_truce_cash"), "At least neither side has brought a rifle to the meeting."),
                (Did("day_truce_ranks"), "One father wears the new uniform, and so does the other."),
                (Did("day_truce_search"), "Soldiers have searched the house twice this month."),
                (Did("day_truce_time"), "Rifles lean against the wall on both sides of the yard."),
            ]),
    ]),
    chain("day_land", "The Other Side of the Line", System(ANY), &[], &[
        step("line", "A Map with a Dotted Line", "map",
            "{scene} Every map in your ministry shows the whole country in one colour. The people who draw them know better. This year somebody has to say what the government wants to do about it.",
            &[
                choose("Open a crossing for families", "Grandmothers first, then traders. Critics say that a crossing makes a border.")
                    .pay(8, 0).does(&[Now(Tension, -1), Mood(Of::Civic, 6), Mood(Of::Security, -5), Now(Approval, 1)]).mark("day_land_gate").then("answer", 30, 45),
                choose("Offer wide self-government", "Everything but a flag of their own. Both sides will find it too much or too little.")
                    .pay(12, 0).odds(45, Home, &[], &[Legit(5), Now(Prestige, 5)], &[Now(Approval, -4), Mood(Of::Security, -4)]).mark("day_land_offer").then("answer", 30, 45),
                choose("Take the case to every capital", "Speeches, maps and patience. It keeps the question alive.")
                    .does(&[Now(Prestige, 3), Mood(Of::CivilService, 3), Now(Tension, 1)]).mark("day_land_case").then("answer", 30, 45),
                choose("Strengthen the line", "New posts and new radios. The other side will count them.")
                    .pay(0, 7).does(&[Now(Readiness, 4), Mood(Of::Security, 6), Now(Tension, 1)]).mark("day_land_posts").then("answer", 30, 45),
            ]),
        step("answer", "People without a Home Town", "users",
            "Those who once lived on the other side have come to the capital by bus. They have rented rooms for years and still keep the keys of their old houses. They ask whether they should unpack.",
            &[
                choose("Build them real homes", "With streets and schools of their own. Some call it giving up.")
                    .pay(0, 10).does(&[Now(Approval, 3), Mood(Of::Labour, 4), Legit(3)]),
                choose("Promise that they will return", "They have heard it before, and they want to hear it again.")
                    .does(&[Now(Approval, 2), Now(Tension, 1), Legit(-2)]),
                choose("Let them speak for themselves", "Give them seats at the next talks. They will not say what the ministry has written.")
                    .odds(55, Abroad, &[(Did("day_land_gate"), 10, "families already meet at the crossing"), (Did("day_land_posts"), -8, "the new posts have hardened both sides")], &[Now(Prestige, 4), Legit(4)], &[Now(Prestige, -2), Mood(Of::CivilService, -4)]),
            ]).echo(&[
                (Did("day_land_gate"), "Some of them have used the crossing and seen their street again."),
                (Did("day_land_offer"), "They have read your offer line by line and look for their village in it."),
                (Did("day_land_case"), "They thank you for the speeches and ask what comes after them."),
                (Did("day_land_posts"), "The new posts, they say, stand in the middle of their fields."),
            ]),
    ]),
    chain("day_camps", "Guests without a Date", System(ANY), &[], &[
        step("tents", "Tents for Another Season", "aid",
            "{scene} The aid agencies send blankets and a bill. The villages near the camps share their wells and have begun to count the days. The interior minister asks how long the word guest will do.",
            &[
                choose("Give them land to farm", "Whoever plants something does not queue for flour. The neighbours will ask whose land it is.")
                    .pay(0, 5).does(&[Now(FoodCapacity, 1), Now(Prestige, 3), Mood(Of::Farmers, -5)]).mark("day_camps_land").then("school", 30, 45),
                choose("Ask the world to pay its share", "A conference with many flags and few cheques, unless you are persuasive.")
                    .pay(10, 0).odds(50, Abroad, &[], &[Now(Cash, 14), Now(Prestige, 3)], &[Now(Prestige, -1), Now(Approval, -2)]).mark("day_camps_world").then("school", 30, 45),
                choose("Move the camps away from the border", "It is safer for everybody and further from everything.")
                    .pay(0, 6).does(&[Unrest(-3), Mood(Of::Security, 5), Now(Prestige, -1)]).mark("day_camps_moved").then("school", 30, 45),
                choose("Set a day for their return", "It pleases the villages. The day may come sooner than the peace.")
                    .does(&[Now(Approval, 3), Now(Prestige, -4), Mood(Of::Civic, -4)]).mark("day_camps_day").then("school", 30, 45),
            ]),
        step("school", "Children Who Speak Another Way", "graduation",
            "The first children from the camps stand at the gate of a village school. The teacher has sixty pupils already. Some parents have brought chairs for the new ones, and some have come to block the gate.",
            &[
                choose("Open the gate", "One class, one language and very little room.")
                    .does(&[Now(Prestige, 3), Mood(Of::Professionals, -3), Unrest(2)]),
                choose("Pay for a second teacher", "The village gets a bigger school, and the children come with it.")
                    .pay(0, 6).does(&[Now(Approval, 3), Mood(Of::Professionals, 5), Unrest(-2), Mood(Of::Labour, -3)]),
                choose("Teach them in the camp", "Everybody stays among their own, on both sides.")
                    .does(&[Mood(Of::Civic, -5), Mood(Of::Farmers, 3), Legit(-1)]),
            ]).echo(&[
                (Did("day_camps_land"), "Their parents already sell vegetables on the village market."),
                (Did("day_camps_world"), "The conference has printed a fine brochure with a school on its cover."),
                (Did("day_camps_moved"), "They have walked for an hour, because the camp is far away now."),
                (Did("day_camps_day"), "Nobody knows whether they will still be here when the term ends."),
            ]),
    ]),
    chain("day_vote", "The Year of the Vote", System(ANY), &[], &[
        step("rules", "Everybody Starts to Count", "megaphone",
            "{scene} Posters are being printed, and every ministry has begun to weigh each decision by the votes in it. The officials who run the vote ask for your instructions, which is already a kind of question.",
            &[
                choose("Invite observers from abroad", "They will praise a clean vote and describe any other.")
                    .pay(8, 0).does(&[Now(Prestige, 4), Legit(4), Mood(Of::CivilService, -3)]).mark("day_vote_watch").then("rumour", 30, 45),
                choose("Open roads and clinics before the vote", "Every ribbon is a picture in the newspaper. The bill comes afterwards.")
                    .pay(0, 10).does(&[Now(Approval, 5), Mood(Of::Business, -3), Votes(5)]).mark("day_vote_ribbon").then("rumour", 30, 45),
                choose("Give the other side time on air", "Fair, brave and possibly foolish.")
                    .does(&[Legit(6), Mood(Of::Civic, 6), Now(Approval, -3)]).mark("day_vote_fair").then("rumour", 30, 45),
                choose("Let the officials use their judgement", "They know what helps you, and nobody has to say it.")
                    .does(&[Now(Approval, 2), Legit(-5), Mood(Of::Civic, -5)]).mark("day_vote_wink").then("rumour", 30, 45),
            ]),
        step("rumour", "The Second List", "newspaper",
            "A reporter has a list of voters who are dead, and another of voters who are alive and missing. Both lists are printed on the paper of the interior ministry. The story will run tomorrow, with your answer or without it.",
            &[
                choose("Print a new register", "It is late, expensive and right.")
                    .pay(0, 7).does(&[Legit(6), Now(Administration, 1), Mood(Of::CivilService, -4)]),
                choose("Invite the reporter to count with you", "The two of you, one room and all the lists.")
                    .odds(55, Desk, &[(Did("day_vote_watch"), 10, "observers are already in the country"), (Did("day_vote_wink"), -15, "the officials have used their judgement")], &[Legit(5), Now(Approval, 3)], &[Legit(-4), Now(Approval, -4)]),
                choose("Call it a printing error", "It may even be one.")
                    .does(&[Legit(-3), Mood(Of::CivilService, 3)]),
            ]).echo(&[
                (Did("day_vote_watch"), "The observers have asked for a copy."),
                (Did("day_vote_ribbon"), "The new roads, the reporter adds, lead past the right villages."),
                (Did("day_vote_fair"), "The other side will read it out on the air time that you gave them."),
                (Did("day_vote_wink"), "Nobody in the ministry seems surprised."),
            ]),
    ]),
    chain("day_result", "The Result Nobody Accepts", System(ANY), &[], &[
        step("count", "Winners, Losers and Boxes", "scales",
            "{scene} One half of the country calls the result settled, and the other half calls it stolen. Shops close early, and two crowds use the same square on different days.",
            &[
                choose("Count again in public", "Every box, every paper, before cameras. It can only help you if you were right.")
                    .pay(8, 0).odds(55, Home, &[], &[Legit(9), Unrest(-5)], &[Legit(-5), Unrest(4)]).mark("day_result_count").then("table", 30, 45),
                choose("Offer the other side ministries", "They would share the blame as well as the desks. Your own people waited for those desks.")
                    .pay(12, 0).does(&[Unrest(-6), Legit(3), Now(Administration, -1), Now(Approval, -2)]).mark("day_result_share").then("table", 30, 45),
                choose("Promise an early vote", "It buys quiet today with a date tomorrow.")
                    .does(&[Unrest(-4), Legit(3), Mood(Of::Business, -4)]).mark("day_result_early").then("table", 30, 45),
                choose("Declare the matter closed", "The court has spoken, and the police stand on the square.")
                    .does(&[Legit(-4), Unrest(4), Mood(Of::Security, 4)]).mark("day_result_closed").then("table", 30, 45),
            ]),
        step("table", "A Table with an Empty Chair", "handshake",
            "Bishops, traders and two retired judges have set up a table and invited both sides. The chair of the opposition is still empty. Everybody looks at yours.",
            &[
                choose("Sit down first", "Your friends call it weakness and watch who follows.")
                    .odds(55, Abroad, &[(Did("day_result_count"), 10, "the boxes were opened in public"), (Did("day_result_closed"), -12, "the police still stand on the square")], &[Legit(7), Unrest(-5)], &[Now(Approval, -3), Legit(-2)]),
                choose("Send a list of reforms", "New rules for the next vote, in writing and without a photograph.")
                    .pay(6, 0).does(&[Legit(4), Mood(Of::Civic, 5), Mood(Of::CivilService, -3)]),
                choose("Leave the chair empty", "A government does not negotiate about a result.")
                    .does(&[Unrest(4), Mood(Of::Security, 3), Now(Prestige, -2)]),
            ]).echo(&[
                (Did("day_result_count"), "They have the new count on the table and still read it in two ways."),
                (Did("day_result_share"), "Some of the guests already have offices in your ministries."),
                (Did("day_result_early"), "The first question on their paper is the date that you have promised."),
                (Did("day_result_closed"), "They have had to walk past the police to get here."),
            ]),
    ]),
    chain("day_change", "New Names on the Doors", System(ANY), &[], &[
        step("desk", "Boxes in the Corridors", "briefcase",
            "{scene} Boxes stand in the corridors, and nobody is sure any more whose telephone is ringing. You can do one thing first, and everybody will remember which one it was.",
            &[
                choose("Open the books", "Show what the treasury really holds. Some of the holes were made by friends.")
                    .does(&[Legit(5), Mood(Of::Business, -4), Mood(Of::CivilService, -4), Now(Approval, 2)]).mark("day_change_books").then("strike", 30, 45),
                choose("Keep your most popular promise", "At once and in full, before anybody has added it up.")
                    .pay(0, 12).does(&[Now(Approval, 5), Legit(3)]).mark("day_change_promise").then("strike", 30, 45),
                choose("Keep the able people of the old team", "They know where everything is. Your supporters wanted those posts.")
                    .pay(8, 0).does(&[Now(Administration, 2), Mood(Of::CivilService, 6), Now(Approval, -2)]).mark("day_change_team").then("strike", 30, 45),
                choose("Take time to listen", "A tour of the country with a notebook. It looks good and decides nothing.")
                    .does(&[Now(Approval, 2), Now(Administration, -1)]).mark("day_change_tour").then("strike", 30, 45),
            ]),
        step("strike", "The First Strike", "fist",
            "The nurses have waited for the change at the top before asking for new wages. They walk out on Monday. The finance minister says that whoever comes first sets the price for everybody else.",
            &[
                choose("Pay what they ask", "The wards open again on Tuesday, and the teachers call on Wednesday.")
                    .pay(0, 9).does(&[Mood(Of::Professionals, 8), Now(Approval, 2), Mood(Of::Business, -4)]),
                choose("Negotiate through the night", "Coffee, calculators and a small rise for a longer contract.")
                    .odds(60, Desk, &[(Did("day_change_books"), 10, "everybody has seen the empty treasury"), (Did("day_change_promise"), -8, "you have shown that there is money")], &[Mood(Of::Professionals, 5), Legit(3)], &[Now(Approval, -4), Mood(Of::Professionals, -5)]),
                choose("Stand firm", "There is no money, and now everybody knows it.")
                    .does(&[Mood(Of::Business, 5), Mood(Of::Professionals, -7), Now(Approval, -2)]),
            ]).echo(&[
                (Did("day_change_books"), "They have read the books that you opened and found a line that they like."),
                (Did("day_change_promise"), "They were glad about the promise you kept, and they were promised something too."),
                (Did("day_change_team"), "The officials who refused them last year still sit at the same desks."),
                (Did("day_change_tour"), "You wrote down what they said on your tour, and they ask for the notebook."),
            ]),
    ]),
    chain("day_case", "A File That Will Not Close", System(ANY), &[], &[
        step("file", "The File on Your Desk", "detective",
            "{scene} The file has grown to eleven volumes and is no closer to an end. Lawyers, families and foreign newspapers all want to know the same thing: who knew what, and when?",
            &[
                choose("Name an independent commission", "Judges with keys to every office. You will learn the result when everybody does.")
                    .pay(10, 0).does(&[Legit(6), Mood(Of::Civic, 7), Mood(Of::Security, -5)]).mark("day_case_judges").then("paper", 30, 45),
                choose("Speed up the ordinary courts", "More clerks, more rooms and a date for the verdict.")
                    .pay(0, 5).does(&[Now(Administration, 1), Legit(3), Mood(Of::Professionals, 3), Mood(Of::CivilService, -3)]).mark("day_case_courts").then("paper", 30, 45),
                choose("Receive the families", "They want to be heard. What you say to them will be quoted.")
                    .odds(60, Home, &[], &[Now(Approval, 4), Legit(3)], &[Now(Approval, -3), Mood(Of::Civic, -4)]).mark("day_case_families").then("paper", 30, 45),
                choose("Let the file rest", "Every file grows quiet if nobody opens it.")
                    .does(&[Mood(Of::Security, 4), Legit(-5), Mood(Of::Civic, -5)]).mark("day_case_rest").then("paper", 30, 45),
            ]),
        step("paper", "A Page Is Missing", "scroll",
            "Volume seven has lost a page. The archive says that it was never there, and a clerk says that she numbered it herself. The clerk is waiting outside your office, with her coat on.",
            &[
                choose("Protect the clerk", "She gets a guard and a new post, and the archive gets a new director.")
                    .pay(6, 0).does(&[Legit(5), Mood(Of::Civic, 5), Mood(Of::CivilService, -4)]),
                choose("Ask for the page quietly", "Whoever has it can put it back by Friday.")
                    .odds(50, Circle, &[(Did("day_case_judges"), 12, "the commission already asks for it"), (Did("day_case_rest"), -10, "somebody took your silence as advice")], &[Legit(4), Now(Administration, 1)], &[Legit(-4), Now(Approval, -3)]),
                choose("Thank her and send her home", "It was only one page.")
                    .does(&[Legit(-4), Mood(Of::Security, 3)]),
            ]).echo(&[
                (Did("day_case_judges"), "The commission has noticed it too."),
                (Did("day_case_courts"), "The court wants to read it on the day of the hearing."),
                (Did("day_case_families"), "The families say that they saw a copy last year."),
                (Did("day_case_rest"), "It has gone since you let the file rest."),
            ]),
    ]),
    chain("day_peoples", "Under One Roof", System(ANY), &[], &[
        step("signs", "The First Speech of the Year", "users",
            "{scene} Your speech for the first evening of the year lies on the desk. Somebody has marked one sentence in red, the one about belonging together. Every community will listen for who is named first, and who is not named at all.",
            &[
                choose("Name everybody, in every language", "It takes a quarter of an hour longer. A few viewers will switch off in anger.")
                    .pay(6, 0).does(&[People(Folk::Minorities, 8), Now(Prestige, 2), Now(Approval, -2)]).mark("day_peoples_all").then("team", 30, 45),
                choose("Promise fair shares in jobs", "Police, schools and offices will count who works there. So will those who fear for their place.")
                    .does(&[People(Folk::Minorities, 6), Mood(Of::CivilService, -7), Legit(2)]).mark("day_peoples_jobs").then("team", 30, 45),
                choose("Send the elders of all sides on tour", "They arrive in one bus, and that is most of the message.")
                    .odds(60, Home, &[], &[Unrest(-5), Legit(3)], &[Unrest(2), Now(Approval, -2)]).mark("day_peoples_bus").then("team", 30, 45),
                choose("Speak to the majority", "They work, they pay, and they feel forgotten too.")
                    .does(&[Now(Approval, 4), People(Folk::Minorities, -8), Unrest(2)]).mark("day_peoples_most").then("team", 30, 45),
            ]),
        step("team", "The Football Match", "trophy",
            "Two towns, two communities and one cup final. The police want to cancel it. The players of both teams have written a letter together and ask to be allowed to play.",
            &[
                choose("Let them play, and come yourself", "If it goes well, nobody will forget it. If not, nobody will forget that either.")
                    .odds(60, Home, &[(Did("day_peoples_bus"), 10, "the elders have promised to come"), (Did("day_peoples_most"), -10, "one side feels unwelcome")], &[Now(Approval, 4), Unrest(-4)], &[Unrest(5), Now(Approval, -3)]),
                choose("Play it with a thousand police", "Safe, expensive and rather quiet.")
                    .pay(0, 3).does(&[Mood(Of::Security, 4), Now(Approval, 1), Mood(Of::Civic, -4)]),
                choose("Cancel the match", "There is always next year.")
                    .does(&[Now(Approval, -2), People(Folk::Minorities, -3), Mood(Of::Security, 3)]),
            ]).echo(&[
                (Did("day_peoples_all"), "Their letter is written in both languages, as your speech was."),
                (Did("day_peoples_jobs"), "Half of the police on duty would now come from each side."),
                (Did("day_peoples_bus"), "The elders offer their bus."),
                (Did("day_peoples_most"), "One of the teams mentions politely whom you left out of your speech."),
            ]),
    ]),
    chain("day_streets", "After Dark", System(ANY), &[], &[
        step("night", "Nobody Goes Out at Night", "eye",
            "{scene} Shops close before sunset, and those who can afford it hire guards. The chief of police has sent you two reports. The first says that things are improving, and the second is marked as the real one.",
            &[
                choose("Pay the police properly", "Officers who can live from their wages do not live from yours.")
                    .pay(0, 9).does(&[Now(Administration, 1), Mood(Of::Security, 7), Unrest(-2), Mood(Of::Professionals, -4)]).mark("day_streets_pay").then("boy", 30, 45),
                choose("Send soldiers into the worst districts", "The streets are quiet while they are there. They are not trained for it.")
                    .does(&[Unrest(-5), Now(Approval, 3), Legit(-4), Mood(Of::Civic, -5)]).mark("day_streets_army").then("boy", 30, 45),
                choose("Dismiss the officers who take money", "Everybody knows their names. They know a lot of names too.")
                    .odds(50, Desk, &[], &[Legit(6), Now(Administration, 1)], &[Mood(Of::Security, -8), Unrest(4)]).mark("day_streets_clean").then("boy", 30, 45),
                choose("Publish the first report", "It is the one with the good numbers.")
                    .does(&[Now(Approval, 1), Legit(-4)]).mark("day_streets_report").then("boy", 30, 45),
            ]),
        step("boy", "Fourteen Years Old", "user",
            "The police have caught the leader of a gang that robbed forty shops. He is fourteen. The shopkeepers want him in prison, his teacher wants him back in class, and a crowd of boys is waiting to see what happens to him.",
            &[
                choose("Open a school for boys like him", "Beds, a workshop and teachers with strong nerves.")
                    .pay(0, 6).does(&[Unrest(-3), Mood(Of::Professionals, 5), Mood(Of::Business, -2)]),
                choose("Judge him like a man", "The shopkeepers applaud, and the boys learn something else.")
                    .does(&[Now(Approval, 3), Mood(Of::Business, 4), Now(Prestige, -3), Unrest(1)]),
                choose("Let him repair the shops", "Under the eyes of those he robbed, every day for a year.")
                    .odds(55, Home, &[(Did("day_streets_pay"), 10, "there are officers who can look after him"), (Did("day_streets_report"), -8, "nobody believes in new ideas from this ministry")], &[Now(Approval, 3), Unrest(-3)], &[Now(Approval, -3), Mood(Of::Business, -4)]),
            ]).echo(&[
                (Did("day_streets_pay"), "The officer who caught him refused a bribe, for the first time in years."),
                (Did("day_streets_army"), "Two soldiers brought him in, and one of them was his neighbour."),
                (Did("day_streets_clean"), "He names three officers whom he used to pay."),
                (Did("day_streets_report"), "According to the published report, his gang does not exist."),
            ]),
    ]),
    chain("day_money", "Money That Melts", System(ANY), &[], &[
        step("notes", "What a Banknote Is Worth", "bank",
            "{scene} People carry their wages straight from the pay office to the shops, because tomorrow they will buy less. The governor of the central bank is waiting in the next room and has not taken off his hat.",
            &[
                choose("Raise interest until it hurts", "Savings stay in the bank and builders stay at home.")
                    .does(&[For(Income, -6, 540), Now(Prestige, 3), Mood(Of::Business, -5), Legit(3)]).mark("day_money_rates").then("shops", 30, 45),
                choose("Borrow reserves from abroad", "The lenders arrive with suitcases and with conditions.")
                    .pay(8, 0).odds(55, Abroad, &[], &[Now(Cash, 16), Now(Prestige, 2)], &[Now(Prestige, -4), Mood(Of::Business, -5)]).mark("day_money_loan").then("shops", 30, 45),
                choose("Fix the prices of daily goods", "Bread costs what the law says, wherever there is bread.")
                    .does(&[Now(Approval, 4), Mood(Of::Farmers, -6), Mood(Of::Business, -5)]).mark("day_money_prices").then("shops", 30, 45),
                choose("Print what the budget needs", "The wages are paid this month as well.")
                    .does(&[Now(Cash, 12), Now(Approval, -4), Legit(-3)]).mark("day_money_print").then("shops", 30, 45),
            ]),
        step("shops", "Two Prices for Everything", "package",
            "Shops have begun to write their prices in pencil. For those who pay in foreign money there is a second price, and it is friendlier. The old people, whose savings are all in national money, stand before the windows and do sums.",
            &[
                choose("Protect small savings", "The state makes good what the poorest savers have lost.")
                    .pay(0, 9).does(&[People(Folk::Pensioners, 9), Now(Approval, 3), Mood(Of::Business, -3)]),
                choose("Allow foreign money", "It is honest about what already happens. The national coin becomes a souvenir.")
                    .does(&[Mood(Of::Business, 6), Now(Prestige, -4), Now(Approval, -1)]),
                choose("Promise a stable year", "One number, said in public. Everybody will remember it.")
                    .odds(45, Desk, &[(Did("day_money_rates"), 12, "the bank has shown that it is serious"), (Did("day_money_print"), -15, "the presses are still warm")], &[Legit(6), For(Income, 8, 540)], &[Legit(-6), Now(Approval, -4)]),
            ]).echo(&[
                (Did("day_money_rates"), "Prices rise more slowly, and so does everything else."),
                (Did("day_money_loan"), "Half of the queue has read about the loan and asks who will repay it."),
                (Did("day_money_prices"), "Goods with a fixed price have moved from the shelf to the back door."),
                (Did("day_money_print"), "The newest notes have more zeros and thinner paper."),
            ]),
    ]),
    chain("day_prices", "The Price of a Meal", System(ANY), &[], &[
        step("pot", "What the Pot Costs", "grains",
            "{scene} The ministry has worked out what it costs to cook one meal for a family. It is more than many families earn in a day. The minister has brought the calculation, and a pot.",
            &[
                choose("Support the price of food", "Cheap bread for everybody, also for those who could pay.")
                    .pay(0, 10).does(&[Now(Approval, 5), Unrest(-3), Mood(Of::Labour, 4)]).mark("day_prices_bread").then("march", 30, 45),
                choose("Give the poorest a card", "Help for those who need it, if the lists are honest.")
                    .pay(0, 5).odds(60, Desk, &[], &[People(Folk::Precarious, 8), Legit(3)], &[Legit(-3), Mood(Of::CivilService, -4)]).mark("day_prices_card").then("march", 30, 45),
                choose("Break up the traders' ring", "Four families fix the price of flour. One of them sits in your party.")
                    .does(&[Now(Approval, 3), Mood(Of::Business, -7), Mood(Of::Farmers, 3)]).mark("day_prices_ring").then("march", 30, 45),
                choose("Let the market settle it", "Dear food makes farmers plant more. It takes a year.")
                    .does(&[Mood(Of::Business, 4), Mood(Of::Farmers, 4), Now(Approval, -4), Unrest(2)]).mark("day_prices_wait").then("march", 30, 45),
            ]),
        step("march", "Empty Pots", "bell",
            "Women have come to the main square with empty pots and spoons, and the noise can be heard in your office. Nobody has organised it, as far as the police can tell. They do not want a speech. They want to know what a kilo will cost next month.",
            &[
                choose("Go down to them", "Without a microphone and without guards.")
                    .odds(55, Home, &[(Did("day_prices_bread"), 10, "bread has become cheaper"), (Did("day_prices_wait"), -10, "nothing has become cheaper")], &[Now(Approval, 5), Unrest(-4)], &[Now(Approval, -4), Unrest(3)]),
                choose("Raise the lowest wages", "Employers will pay it, and they will say who made them.")
                    .does(&[People(Folk::Workers, 6), Mood(Of::Business, -7), Now(Approval, 2)]),
                choose("Send for flour from the reserve", "The trucks are there by evening, and the stores are lower by morning.")
                    .pay(0, 5).does(&[Unrest(-4), Now(Approval, 2), Mood(Of::Farmers, -4)]),
                choose("Close the square", "It is quiet again, except from the balconies.")
                    .does(&[Mood(Of::Security, 3), Legit(-4), Unrest(3)]),
            ]).echo(&[
                (Did("day_prices_bread"), "Bread is cheap now, they say, and it is gone by eight in the morning."),
                (Did("day_prices_card"), "Some wave the new cards, and others ask why they did not get one."),
                (Did("day_prices_ring"), "The four families have closed their shops for stocktaking."),
                (Did("day_prices_wait"), "A farmer among them says that he has planted more, and that it is still green."),
            ]),
    ]),
    chain("day_europe", "The List from Brussels", System(ANY), &[], &[
        step("list", "Chapter after Chapter", "book",
            "{scene} The list that lies on your desk has thirty-one chapters, from the size of hen cages to the independence of judges. Every chapter needs a law, an office and somebody who loses by it. The negotiator asks where to begin.",
            &[
                choose("Begin with the judges", "The hardest chapter first. Those who live from slow courts will notice.")
                    .pay(8, 0).does(&[Legit(5), Now(Administration, 1), Mood(Of::CivilService, -5)]).mark("day_europe_law").then("farm", 30, 45),
                choose("Begin with factories and food", "New machines and new rules. The small ones may not survive them.")
                    .pay(0, 7).does(&[For(Production, 2, 900), Mood(Of::Business, 4), Mood(Of::Farmers, -6)]).mark("day_europe_plants").then("farm", 30, 45),
                choose("Ask for longer deadlines", "Every applicant asks. Not every applicant gets them.")
                    .odds(50, Abroad, &[], &[Mood(Of::Farmers, 6), Now(Approval, 2)], &[Now(Prestige, -3), Mood(Of::Business, -4)]).mark("day_europe_later").then("farm", 30, 45),
                choose("Translate it and wait", "Eighty thousand pages keep many people busy.")
                    .does(&[Mood(Of::CivilService, 3), Now(Prestige, -3)]).mark("day_europe_paper").then("farm", 30, 45),
            ]),
        step("farm", "The Cheese Inspector", "tractor",
            "An inspector has closed a village dairy because its walls are made of wood. The cheese has been made there for two hundred years, and the whole country has now seen the dairy on television. The inspector has only applied the law that you wanted.",
            &[
                choose("Pay for new walls", "The dairy lives, and four hundred others send their address.")
                    .pay(0, 5).does(&[Mood(Of::Farmers, 7), Now(Approval, 2), Mood(Of::Business, -3)]),
                choose("Fight for an exception", "Tradition has a chapter too, if one looks for it long enough.")
                    .odds(55, Abroad, &[(Did("day_europe_law"), 10, "Brussels trusts your word"), (Did("day_europe_paper"), -10, "Brussels still waits for the first chapter")], &[Now(Approval, 4), Mood(Of::Farmers, 5)], &[Now(Prestige, -3), Mood(Of::Farmers, -4)]),
                choose("Stand by the inspector", "A law that knows exceptions for cheese will know others.")
                    .does(&[Now(Prestige, 4), Mood(Of::Farmers, -7), Now(Approval, -2)]),
            ]).echo(&[
                (Did("day_europe_law"), "The dairy has gone to court, and the court was quick for once."),
                (Did("day_europe_plants"), "The large dairy in the next town has new steel tanks and buys the milk."),
                (Did("day_europe_later"), "The village has read about longer deadlines and asks where its own is."),
                (Did("day_europe_paper"), "The rule about walls stood on page 41,000 and had just been translated."),
            ]),
    ]),
    chain("day_door", "The Open Door", System(ANY), &[], &[
        step("treaty", "A Pen Lies Ready", "globe",
            "{scene} The trade minister says that a country which opens its door this year will be rich in twenty. The minister for industry says that a door also lets in the cold. Both have brought figures.",
            &[
                choose("Open quickly", "Foreign firms come first where others hesitate. Old factories get no time to learn.")
                    .does(&[For(Income, 12, 1200), Mood(Of::Business, 6), Mood(Of::Labour, -7), Now(Approval, -1)]).mark("day_door_fast").then("harbour", 30, 45),
                choose("Open one coast first", "A zone with its own rules, and a fence around it.")
                    .pay(0, 8).does(&[For(Production, 3, 1200), Mood(Of::Business, 4), Mood(Of::Labour, -4)]).mark("day_door_zone").then("harbour", 30, 45),
                choose("Ask for better terms", "Another round in another hotel.")
                    .pay(10, 0).odds(50, Abroad, &[], &[Now(Prestige, 4), For(Income, 14, 1200)], &[Now(Prestige, -3), Mood(Of::Business, -4)]).mark("day_door_terms").then("harbour", 30, 45),
                choose("Keep the door as it is", "Nobody is hurt, and nobody is hired.")
                    .does(&[Mood(Of::Labour, 4), Mood(Of::Business, -5)]).mark("day_door_shut").then("harbour", 30, 45),
            ]),
        step("harbour", "Boxes in the Harbour", "boat",
            "Containers stand five high in the harbour. Half of them hold machines, and the other half hold shirts that cost less than the cotton in your own. A delegation of weavers has come to look at them.",
            &[
                choose("Retrain the weavers", "A year of school with wages. Some of them are fifty.")
                    .pay(0, 7).does(&[People(Folk::Workers, 7), For(Production, 1, 720), Mood(Of::Business, -3)]),
                choose("Put a duty on the shirts", "The weavers cheer, and a letter of protest is on its way.")
                    .does(&[Mood(Of::Labour, 6), With("all", -2), Mood(Of::Business, -4)]),
                choose("Let the shirts in", "Millions buy them, and thousands stop making them.")
                    .does(&[Now(Approval, 2), Mood(Of::Labour, -7), Mood(Of::Business, 4)]),
            ]).echo(&[
                (Did("day_door_fast"), "They arrived within weeks of your answer."),
                (Did("day_door_zone"), "All of them were meant for the zone, and some have found a way out of it."),
                (Did("day_door_terms"), "The customs officers use the new list that was won in the talks."),
                (Did("day_door_shut"), "Officially they do not exist, but the shirts are already on the market."),
            ]),
    ]),
    chain("day_storm", "What Must Be Rebuilt", System(ANY), &[], &[
        step("mud", "The Cameras Have Left", "waves",
            "{scene} The helicopters and the reporters have gone. What remains is broken stone, people in borrowed clothes and a list of everything that was promised while the cameras were there.",
            &[
                choose("Rebuild fast", "Roofs within months. Nobody asks whether they stand in the right place.")
                    .pay(0, 14).does(&[Now(Approval, 5), Mood(Of::Labour, 5), Unrest(-2)]).mark("day_storm_fast").then("winter", 30, 45),
                choose("Rebuild in safer places", "It takes longer, and people must leave the graves of their parents.")
                    .pay(0, 8).odds(55, Home, &[], &[Legit(5), Now(Administration, 1)], &[Now(Approval, -4), Unrest(2)]).mark("day_storm_safe").then("winter", 30, 45),
                choose("Ask foreign friends for help", "They send engineers, tents and a photographer.")
                    .pay(8, 0).does(&[Now(Cash, 8), With("all", 1), Mood(Of::CivilService, -3)]).mark("day_storm_help").then("winter", 30, 45),
                choose("Give people money and trust them", "They know best what they need. So do those who pretend to need it.")
                    .does(&[Now(Cash, -6), Now(Approval, 3), Now(Administration, -1)]).mark("day_storm_money").then("winter", 30, 45),
            ]),
        step("winter", "Cracks in the New Walls", "house",
            "An engineer has knocked on a wall in one of the new blocks. The sound was wrong, and so was the cement. The builder is well known, employs two thousand people, and had the lowest price.",
            &[
                choose("Tear it down and start again", "Expensive, embarrassing and safe.")
                    .pay(0, 8).does(&[Legit(5), Mood(Of::Business, -4), Now(Approval, 1)]),
                choose("Put the builder on trial", "The other builders will check their cement tonight.")
                    .odds(55, Desk, &[(Did("day_storm_safe"), 8, "the plans were drawn with care"), (Did("day_storm_fast"), -8, "everything had to go fast")], &[Legit(6), Now(Administration, 1)], &[Mood(Of::Business, -6), Now(Approval, -2)]),
                choose("Repair the cracks", "Paint covers a great deal.")
                    .does(&[Legit(-4), Mood(Of::Business, 4)]),
            ]).echo(&[
                (Did("day_storm_fast"), "The families moved in last week."),
                (Did("day_storm_safe"), "The ground under it is firm at least."),
                (Did("day_storm_help"), "The foreign engineers have written their own report, in three languages."),
                (Did("day_storm_money"), "The families paid for it themselves, with the money that you gave them."),
            ]),
    ]),
    chain("day_hunger", "Before the Next Harvest", System(ANY), &[], &[
        step("stores", "The Bottom of the Store", "tractor",
            "{scene} An inspector has pushed a stick through the grain in the state stores to see how deep it is. He has written the number on a small piece of paper, folded it, and given it to nobody but you.",
            &[
                choose("Ask the world for grain", "The grain needs two months, and everybody will know the number on the paper.")
                    .pay(10, 0).does(&[Now(FoodCapacity, 2), Now(Prestige, -4), Unrest(-3)]).mark("day_hunger_ask").then("road", 30, 45),
                choose("Buy it on the market", "Quiet, quick and paid with the money for everything else.")
                    .pay(0, 12).does(&[Now(FoodCapacity, 2), Now(Approval, 2)]).mark("day_hunger_buy").then("road", 30, 45),
                choose("Let farmers sell what they like", "Hidden sacks come to the market, at prices that make people stare.")
                    .does(&[Now(FoodCapacity, 1), Mood(Of::Farmers, 7), Now(Approval, -3)]).mark("day_hunger_sell").then("road", 30, 45),
                choose("Keep the number secret", "Fear empties a store faster than hunger does.")
                    .does(&[Unrest(2), Legit(-4), Mood(Of::CivilService, 2)]).mark("day_hunger_hush").then("road", 30, 45),
            ]),
        step("road", "Families on the Road", "path",
            "Families have left the worst districts. They walk along the main road with what they can carry, towards the towns, where people say there is food. The governor asks for orders before they reach the bridge.",
            &[
                choose("Set up kitchens along the road", "Hot food every ten kilometres. More families will come.")
                    .pay(0, 7).does(&[Now(Approval, 4), Unrest(-3), Now(Prestige, 2), Mood(Of::Farmers, -4)]),
                choose("Send seed and animals to the villages", "Whoever sees a field worth planting turns back.")
                    .odds(55, Desk, &[(Did("day_hunger_buy"), 10, "the stores can spare some seed"), (Did("day_hunger_hush"), -10, "the villages no longer believe the ministry")], &[Now(FoodCapacity, 2), Mood(Of::Farmers, 6)], &[Mood(Of::Farmers, -5), Unrest(2)]),
                choose("Close the bridge", "The town stays quiet for now.")
                    .does(&[Legit(-6), Unrest(3), Mood(Of::Security, 3)]),
            ]).echo(&[
                (Did("day_hunger_ask"), "They have heard about the foreign grain and want to be there when it comes."),
                (Did("day_hunger_buy"), "The grain that you bought is in the towns, and the hungry are not."),
                (Did("day_hunger_sell"), "They saw full stalls on the way and could not pay."),
                (Did("day_hunger_hush"), "Nobody had told the governor how low the stores were."),
            ]),
    ]),
    chain("day_clinic", "A Quiet Emergency", System(ANY), &[], &[
        step("ward", "The Ward Is Full", "medic",
            "{scene} A doctor has asked for ten minutes of your time and has brought a map with pins. She does not raise her voice. She says that people are ashamed to speak about it, and that this is what kills most of them.",
            &[
                choose("Say it on the radio", "Your voice, plain words and no excuses. Some priests and elders will be angry.")
                    .does(&[Legit(4), Mood(Of::Professionals, 7), Mood(Of::Faith, -6), Now(Approval, -1)]).mark("day_clinic_radio").then("nurse", 30, 45),
                choose("Open small clinics everywhere", "Two rooms, one nurse and a fridge.")
                    .pay(0, 10).does(&[For(PublicMood, 1, 900), Now(Approval, 3), Mood(Of::Professionals, 4)]).mark("day_clinic_rooms").then("nurse", 30, 45),
                choose("Ask the drug firms for a lower price", "They sell it for ten times what it costs to make, and they have excellent lawyers.")
                    .pay(8, 0).odds(45, Abroad, &[], &[Now(Prestige, 5), Now(Approval, 3)], &[With("all", -1), Mood(Of::Business, -4)]).mark("day_clinic_price").then("nurse", 30, 45),
                choose("Order another study", "It will be ready in a year, and the map will need more pins.")
                    .does(&[Mood(Of::Professionals, -5), Now(Approval, -1)]).mark("day_clinic_study").then("nurse", 30, 45),
            ]),
        step("nurse", "The Last Nurse", "heart",
            "The nurse of a district with thirty thousand people has been offered three times her wages by a hospital abroad. She has written to you, because she would like to stay. There are four hundred letters like hers.",
            &[
                choose("Raise the pay of nurses", "They stay, and the teachers have also learned to write letters.")
                    .pay(0, 8).does(&[Mood(Of::Professionals, 8), For(PublicMood, 1, 540), Mood(Of::CivilService, -3)]),
                choose("Train helpers in every village", "Three months of lessons and a bag. They can do more than people think.")
                    .odds(60, Desk, &[(Did("day_clinic_rooms"), 10, "the small clinics give them a place to work"), (Did("day_clinic_study"), -8, "the ministry is still busy with its study")], &[Now(Approval, 4), Mood(Of::Farmers, 5)], &[Mood(Of::Professionals, -5), Now(Approval, -1)]),
                choose("Thank her for her service", "It is a free country, for nurses too.")
                    .does(&[Mood(Of::Professionals, -6), Now(Approval, -2), Mood(Of::Business, 2)]),
            ]).echo(&[
                (Did("day_clinic_radio"), "Since your speech twice as many people have come to be tested."),
                (Did("day_clinic_rooms"), "The new clinic next door has a fridge and nobody to open it."),
                (Did("day_clinic_price"), "She has read about the price talks and keeps a list of who is waiting."),
                (Did("day_clinic_study"), "She has filled in the form for your study, all nineteen pages."),
            ]),
    ]),
    chain("day_ship", "The Next Ship", System(ANY), &[], &[
        step("quay", "Everything Comes over the Water", "anchor",
            "{scene} The harbour master has made his report every New Year for as long as anybody can remember. This time he has brought two photographs. One shows the quay, and the other shows the crack in it.",
            &[
                choose("Repair the harbour now", "Without it there is no flour, no fuel and no postcards.")
                    .pay(0, 10).does(&[For(Income, 10, 1200), Mood(Of::Business, 5), Mood(Of::Labour, 3)]).mark("day_ship_quay").then("guests", 30, 45),
                choose("Sell fishing rights for the money", "Foreign trawlers pay at once. They also fish at once.")
                    .does(&[Now(Cash, 16), Mood(Of::Farmers, -7), Now(Approval, -2)]).mark("day_ship_fish").then("guests", 30, 45),
                choose("Look for a friend with an engineer", "Larger countries like to have their name on a harbour.")
                    .pay(8, 0).odds(60, Abroad, &[], &[For(Income, 10, 1200), Now(Prestige, 2)], &[Now(Prestige, -2)]).mark("day_ship_friend").then("guests", 30, 45),
                choose("Rope off the crack", "The quay has held for sixty years.")
                    .does(&[Mood(Of::Business, -5), Legit(-2)]).mark("day_ship_rope").then("guests", 30, 45),
            ]),
        step("guests", "A Hotel on the Best Beach", "drop",
            "A hotel company wants the best beach for ninety-nine years. It promises four hundred jobs. The village next to it has dried its nets there for longer than that, and there is only one well.",
            &[
                choose("Sign the lease", "Four hundred jobs and one well.")
                    .does(&[For(Income, 14, 1800), Mood(Of::Farmers, -6), Now(Approval, -1), Mood(Of::Business, 5)]),
                choose("Let them build smaller", "Half the rooms, their own water, and the nets stay.")
                    .odds(55, Desk, &[(Did("day_ship_quay"), 10, "the new quay makes the place attractive"), (Did("day_ship_rope"), -8, "they have seen the crack")], &[For(Income, 9, 1800), Now(Approval, 3)], &[Mood(Of::Business, -5), Now(Prestige, -1)]),
                choose("Keep the beach for everybody", "It is the only one that is still free on Sundays.")
                    .does(&[Now(Approval, 3), Mood(Of::Business, -6)]),
            ]).echo(&[
                (Did("day_ship_quay"), "Their yacht was the first to use the new quay."),
                (Did("day_ship_fish"), "The village says that there is less to dry since the trawlers came."),
                (Did("day_ship_friend"), "Your new friend with the engineer turns out to know the company well."),
                (Did("day_ship_rope"), "They had to step over the rope on the quay."),
            ]),
    ]),
];
