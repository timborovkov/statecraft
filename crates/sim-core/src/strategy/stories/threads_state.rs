//! Storylines about the state itself: ghosts on the payroll, officers, heirs, a stolen
//! examination, a second language, an exile who returns, and what other capitals want.
//! Like all shared storylines they name no country.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    // ---- Ghosts on the payroll --------------------------------------------------------
    chain("line_ghosts", "The Ghosts of {town}", System(ANY), &[Under(G::Administration, 68), Over(G::People, 1)], &[
        step("roll", "Born in 1871", "book",
            "You asked for a list of everybody whom the state pays. The list has come back from {town} with six hundred more names than the town has officials. One of them was born in 1871 and has never been ill. All six hundred collect their wages on the same day, with the same thumb.",
            &[
                choose("Strike the names tonight", "No wages for people who do not exist.")
                    .does(&[Now(Cash, 8), Mood(Of::CivilService, -7), Loyal(-3)]).mark("ghosts_struck").told("You struck six hundred names from the list in one night.").then("teachers", 50, 90),
                choose("Follow the money first", "Let them be paid once more, with marked notes.")
                    .pay(8, 0).odds(50, Desk, &[], &[Now(Administration, 2)], &[Now(Administration, -1), Mood(Of::CivilService, -3)])
                    .told("You let the ghosts be paid once more, with marked notes.")
                    .fates(("ghosts_notes", "The notes came back from a wedding shop in {capital}."), ("ghosts_lost", "The notes never came back, and neither did the clerk who had marked them.")).then("teachers", 60, 110),
                choose("Invite them to appear", "Every official in {town}, in person, on the football ground.")
                    .does(&[Now(Approval, 3), Mood(Of::CivilService, -4)]).mark("ghosts_roll").told("You called every official of {town} to the football ground.").then("teachers", 50, 100),
            ]).act(Act::Opening),
        step("teachers", "The Dead Were Paying the Living", "graduation",
            "It turns out that the ghosts were useful. For years the schools of {town} have used their wages to pay forty teachers for whom there was no money. The teachers are real, and since the first of the month they have not been paid. They have gone on teaching, and written to you in very good handwriting.",
            &[
                choose("Hire all forty", "Give the ghosts' places to the living.")
                    .pay(0, 7).does(&[Mood(Of::Professionals, 6), Now(Approval, 3), Mood(Of::CivilService, -4)]).mark("ghosts_hired").told("You hired the forty teachers.").then("cousin", 70, 120),
                choose("Tell them that rules are rules", "Good intentions are how it starts.")
                    .does(&[Mood(Of::Professionals, -7), Legit(1), Now(Administration, 1)]).mark("ghosts_rules").told("You told the forty teachers that rules are rules.").then("cousin", 50, 90),
                choose("Ask who else was useful", "Offer mercy for one month to everybody who explains.")
                    .does(&[Now(Administration, 2), Legit(-2)]).mark("ghosts_mercy").told("You offered a month of mercy to everybody who explained.").then("cousin", 60, 110),
            ]).act(Act::Turn),
        step("cousin", "The Thumb", "search",
            "The thumb belongs to a paymaster, and the paymaster belongs to your own interior minister, by marriage. There are twelve thousand ghosts in the whole country. They have bought houses, married, and in one case received a medal. The minister asks to see you alone, and brings a very old photograph of the two of you.",
            &[
                choose("Dismiss the minister", "Keep the photograph.")
                    .odds(50, Circle, &[(Did("ghosts_mercy"), 12, "others have explained how it works"), (Did("ghosts_notes"), 12, "you have the marked notes"), (Did("ghosts_lost"), -10, "you can prove nothing")],
                        &[Legit(8), Now(Approval, 4), Loyal(-3)], &[Loyal(-9), Now(LegislativeSupport, -7), Legit(-2)])
                    .told("You dismissed the interior minister.")
                    .fates(("ghosts_minister", "The minister went, and took only the hat."), ("ghosts_party", "The minister stayed one day longer than you had planned, and used it well.")).then("after", 80, 140),
                choose("Read it all out on the radio", "Twelve thousand names, read out until everybody has heard enough.")
                    .does(&[Legit(4), Now(EliteSupport, -5), Mood(Of::Civic, 7), Loyal(-6)]).mark("ghosts_read").told("You had twelve thousand names read out on the radio.").then("after", 80, 140),
                choose("Let the dead rest", "A quiet order, no more ghosts from today, no questions about yesterday.")
                    .does(&[Now(Administration, 2), Loyal(5), Legit(-5)]).mark("ghosts_rest").told("You let the dead rest, and asked for no more of them.").then("after", 70, 120),
            ]).echo(&[
                (Did("ghosts_struck"), "Half of those struck in {town} have already been hired again under other names."),
                (Did("ghosts_roll"), "On the football ground four officials had answered to a hundred names, in four different voices."),
                (Did("ghosts_rules"), "The teachers have named their empty classroom after the paymaster."),
                (Did("ghosts_hired"), "The forty teachers have taught the older pupils how to read a payroll."),
            ]).act(Act::Climax),
        step("after", "An Office with a Window", "buildings",
            "The office that pays the officials has moved to {town}. It has large windows, and anybody may look in. The wages arrive on time, most of the time. Now your finance minister proposes to use the same lists for taxes, and the whole country suddenly has an opinion about lists.",
            &[
                choose("One list for everything", "Wages, taxes, pensions, and no thumb without a face.")
                    .pay(8, 8).does(&[Now(Administration, 5), For(Income, 7, 1400), Mood(Of::Civic, -4), Mood(Of::Business, -3)]).told("You made one list for everything. For the first time the state knows how many people work for it."),
                choose("Wages only", "People have seen enough of lists.")
                    .does(&[Now(Administration, 1), Now(Approval, 1), Mood(Of::Civic, -2)]).told("You kept the list to wages. People still come to look through the window."),
                choose("Give the savings to the schools", "What ghosts earned should teach somebody.")
                    .pay(0, 5).does(&[Mood(Of::Professionals, 7), Now(Approval, 3), Mood(Of::CivilService, -2)]).told("You gave the wages of the dead to the schools. One of them is named after the official born in 1871."),
            ]).echo(&[
                (Did("ghosts_minister"), "The new interior minister was asked for a birth certificate and brought two."),
                (Did("ghosts_party"), "The former minister gives interviews, and sells the photograph as a postcard."),
                (Did("ghosts_read"), "The reading took nine days, and people still greet each other with the odder names."),
                (Did("ghosts_rest"), "Twelve thousand houses have changed hands since, all of them at night."),
            ]).act(Act::Aftermath),
    ]).grows(&[
            ("civil_service", "You wanted offices that work, and first somebody had to count who sits in them."),
            ("growth_compact", "You wanted to know where the money goes, and some of it went to {town}."),
        ]).stirred(&[("slow_offices", "Your offices had been slow for so long that you asked how many people worked in them.")]).about(&[P::Town]),

    // ---- An army that has been counted ------------------------------------------------
    chain("line_garrison", "The Garrison at {town}", System(ANY), &[Over(G::People, 4), Either(&[Under(G::Wealth, 9000), Ruled(JUNTA), Ruled(PERSON)])], &[
        step("count", "Boots for Nine Thousand", "medal",
            "Your auditors have found that the garrison at {town} draws boots for nine thousand soldiers and has five thousand pairs of feet. They have also found that the five thousand have not been paid for five months. The general there is old, loved and very polite, and has invited the auditors to stay for dinner until further notice.",
            &[
                choose("Pay the five thousand", "Straight into their hands, past the general.")
                    .pay(0, 12).does(&[Mood(Of::Security, 6), Now(Readiness, 3)]).mark("garrison_paid").told("You paid the soldiers at {town} directly.").then("dinner", 60, 110),
                choose("Retire the general with honours", "A house, a horse and a ministry of nothing.")
                    .pay(12, 0).odds(50, Circle, &[], &[Mood(Of::Security, 2), Now(Readiness, 2)], &[Mood(Of::Security, -6), Loyal(-3)])
                    .told("You offered the old general an honourable retirement.")
                    .fates(("garrison_retired", "The horse was accepted, and with it the rest."), ("garrison_declined", "The general thanked you and went on giving orders.")).then("dinner", 60, 110),
                choose("Close the garrison", "A town without a war does not need five thousand rifles.")
                    .does(&[Now(Cash, 6), Now(Army, -3), Mood(Of::Security, -8)]).mark("garrison_closed").told("You ordered the garrison at {town} to be closed.").then("dinner", 50, 90),
            ]).act(Act::Opening),
        step("dinner", "Colonels at a Long Table", "users",
            "Four colonels have dined together in {town} three weeks in a row, which their files say they never do. One of them has sent his family abroad. Another has asked the television station for a tour of the building. The police chief of the capital thinks that it is probably nothing, and has asked for leave.",
            &[
                choose("Join them for dinner", "Unannounced, with a good bottle.")
                    .pay(6, 0).odds(50, Circle, &[(Did("garrison_paid"), 12, "their soldiers have been paid")], &[Loyal(4), Mood(Of::Security, 5)], &[Loyal(-3), Now(Prestige, -2)])
                    .told("You joined the colonels for dinner.")
                    .fates(("garrison_dinner", "By midnight you knew what they wanted, and it was less than you had feared."), ("garrison_silent", "They stood up when you came in, and nobody sat down again.")).then("night", 50, 90),
                choose("Move them to four corners", "Four promotions, four borders, one early flight each.")
                    .does(&[Mood(Of::Security, -4), Now(Readiness, -2)]).mark("garrison_corners").told("You promoted the four colonels to four distant borders.").then("night", 60, 110),
                choose("Have the table listened to", "There is room for a microphone in every salt cellar.")
                    .odds(50, Desk, &[], &[Loyal(1), Now(Administration, 1)], &[Mood(Of::Security, -6)])
                    .told("You had the dinner table listened to.")
                    .fates(("garrison_salt", "You have three hours of talk about pensions and four minutes about you."), ("garrison_found", "The salt cellar was sent back to you, washed.")).then("night", 50, 90),
            ]).act(Act::Turn),
        step("night", "Engines at Three in the Morning", "jeep",
            "Vehicles left {town} two nights ago without orders, and they are now close to {capital}. There are sixty of them, or six; the reports differ. The bridge outside the city can be raised. The radio still plays music. You have about two hours, a telephone, and a driver who has offered to take you to the airport by the back way.",
            &[
                choose("Drive to meet them", "Stand on the bridge, in the headlights.")
                    .odds(45, Home, &[(Did("garrison_paid"), 18, "the soldiers know who paid them"), (Did("garrison_dinner"), 12, "you know what they want"), (Did("garrison_closed"), -14, "they have nothing left to lose"), (Did("garrison_declined"), -6, "the old general sits in the first vehicle")],
                        &[Legit(11), Mood(Of::Security, 6), Now(Prestige, 4)], &[Legit(-8), Loyal(-8), Unrest(8)])
                    .told("You drove out to meet them on the bridge.")
                    .fates(("garrison_bridge", "The first driver switched off the engine, and then the others did."), ("garrison_ditch", "You came back on foot, with a list of demands in your pocket.")).then("after", 80, 140),
                choose("Raise the bridge and speak", "Let the whole country hear it before they arrive.")
                    .odds(50, Force, &[(Did("garrison_salt"), 14, "you can play three hours of their own voices"), (Did("garrison_corners"), 14, "nobody is there to command them"), (Did("garrison_found"), -10, "they knew that you were listening")],
                        &[Legit(5), Loyal(4), Mood(Of::Security, -6)], &[Legit(-6), Unrest(9), Now(Army, -4)])
                    .told("You had the bridge raised and spoke on the radio.")
                    .fates(("garrison_raised", "They stood on the far bank until breakfast, and went home."), ("garrison_shots", "Shots were fired across the river until noon.")).then("after", 80, 140),
                choose("Give them the ministry of defence", "It costs less than a morning of shooting.")
                    .does(&[Mood(Of::Security, 9), Legit(-9), Loyal(-3), Now(Prestige, -5)]).mark("garrison_ministry").told("You gave them the ministry of defence before they reached the bridge.").then("after", 80, 140),
            ]).act(Act::Climax),
        step("after", "The Parade", "flag",
            "It is the day of the army, and the parade has to be held, since cancelling it would say too much. The garrison of {town} is on the list of units, between the band and the ambulances. The question is where you stand, and who stands next to you.",
            &[
                choose("Halve the army, double the pay", "Fewer boots, all of them with feet.")
                    .pay(15, 10).does(&[Now(Army, -5), Now(Readiness, 8), Mood(Of::Security, 4), Legit(3)]).told("You halved the army and doubled the pay. The band was kept at full strength."),
                choose("Stand next to the general", "Let every camera see it.")
                    .does(&[Mood(Of::Security, 5), Loyal(3), Mood(Of::Civic, -5)]).told("You stood next to the old general, who saluted a moment later than usual."),
                choose("Watch it from a window", "Weather, you explain.")
                    .does(&[Now(Prestige, -2), Now(Influence, 4)]).told("You watched the parade from a window. It did not rain."),
            ]).echo(&[
                (Did("garrison_closed"), "The order to close it has been lost in the post three times."),
                (Did("garrison_bridge"), "The first driver of that night carries the flag."),
                (Did("garrison_ditch"), "Two of the demands on the list have been met, and the rest are asked for politely every month."),
                (Did("garrison_raised"), "The bridge has been painted, and is raised every morning for practice."),
                (Did("garrison_shots"), "There are holes in the bridge, and people put flowers in them."),
                (Did("garrison_ministry"), "The new minister of defence inspects the parade, and then, briefly, you."),
            ]).act(Act::Aftermath),
    ]).grows(&[
            ("force_review", "You took a closer look at the army, and the army noticed."),
            ("growth_compact", "You wanted to know where the money goes, and some of it went to the army."),
        ]).stirred(&[("doubted", "When a government is in doubt it counts its soldiers, and you had yours counted."), ("shaken", "After your last quarrel abroad you wanted to know how many soldiers you really had.")]).about(&[P::Town]),

    // ---- An heir in uniform -----------------------------------------------------------
    chain("line_nephew", "The Nephew's Regiment", System(ANY), &[Over(G::People, 1)], &[
        step("post", "A Young Commander", "crown",
            "A new joint staff needs a chief. {circle} has a candidate: a nephew of thirty-one, charming, fluent in three languages, who once crashed an aeroplane and walked away laughing. The staff officers have a candidate as well. That one has won an exercise, and has no uncle.",
            &[
                choose("Appoint the nephew", "Blood is also a kind of qualification.")
                    .does(&[Loyal(7), Mood(Of::Security, -6), Now(Readiness, -2)]).mark("nephew_chief").told("You gave the joint command to the nephew.").then("wedding", 70, 120),
                choose("Appoint the officer", "And send the nephew to study the subject.")
                    .does(&[Loyal(-6), Mood(Of::Security, 6), Now(Readiness, 3)]).mark("nephew_officer").told("You gave the command to the officer without an uncle.").then("ring", 60, 110),
                choose("Give the nephew one regiment", "Horses, music, and as little ammunition as possible.")
                    .pay(8, 4).does(&[Loyal(2), Mood(Of::Security, -3)]).mark("nephew_horses").told("You gave the nephew a regiment with horses.").then("wedding", 70, 120),
            ]).act(Act::Opening),
        step("wedding", "The Wedding of the Year", "music",
            "The nephew is getting married. There will be two thousand guests, nine tents and a cake that arrives by helicopter. The bills go to the army. In {town} a hospital has been waiting for a year for one helicopter. Somebody has printed the two photographs next to each other, and nobody admits to owning a printing press.",
            &[
                choose("Attend, and pay for the cake", "From the state's pocket, with a receipt that can be shown.")
                    .pay(0, 5).does(&[Loyal(3), Legit(1), Mood(Of::Civic, -2)]).mark("nephew_cake").told("You went to the wedding and had the state pay for the cake.").then("illness", 70, 120),
                choose("Send the helicopter to {town}", "On the wedding day, with the cake still in it.")
                    .does(&[Now(Approval, 6), Loyal(-7)]).mark("nephew_helicopter").told("You sent the helicopter to the hospital in {town}, with the cake still in it.").then("illness", 60, 110),
                choose("Find the printing press", "It cannot be far. It has good paper.")
                    .does(&[Loyal(4), Mood(Of::Civic, -7), Unrest(2)]).mark("nephew_press").told("You had the printing press found and broken up.").then("illness", 60, 100),
            ]).act(Act::Turn),
        step("ring", "An Uncle Is Offended", "users",
            "The uncle has not spoken to you for a month. In its way that is a speech, because he used to telephone every day. The nephew has discovered politics abroad, gives interviews about reform, and is photographed with a different foreign minister each week. {circle} asks whether the family still counts for anything.",
            &[
                choose("Bring the nephew home", "With a ministry. A small one, but with a flag on the car.")
                    .does(&[Loyal(5), Now(Administration, -2), Mood(Of::Security, -2)]).mark("nephew_home").told("You brought the nephew home and gave him a small ministry.").then("illness", 70, 120),
                choose("Visit the uncle", "Drink the tea. All of it.")
                    .pay(12, 0).odds(55, Circle, &[], &[Loyal(6)], &[Loyal(-5)])
                    .told("You went to drink tea with the uncle.")
                    .fates(("nephew_tea", "At the third cup he asked how your health was, and meant it."), ("nephew_cold", "The tea was cold, and it had been cold on purpose.")).then("illness", 60, 110),
                choose("Stop the allowance", "Reform can be cheap as well.")
                    .does(&[Now(Cash, 4), Loyal(-6), Mood(Of::Civic, 2)]).mark("nephew_allowance").told("You stopped the nephew's allowance.").then("illness", 50, 90),
            ]).act(Act::Turn),
        step("illness", "The Third Day without a Picture", "medic",
            "You have a fever. It is only a fever, but for three days nobody has seen you, and in {capital} that is long. The nephew has moved into the office next to yours, to help. Troops of two different units guard the same gate, and each has been told that the other is there by mistake. Your doctor recommends rest.",
            &[
                choose("Get up and walk to the gate", "In a dressing gown, if necessary.")
                    .odds(50, Circle, &[(Did("nephew_officer"), 15, "the commander takes orders only from you"), (Did("nephew_chief"), -14, "the nephew commands both units"), (Did("nephew_tea"), 10, "the uncle has called his people off"), (Did("nephew_cold"), -8, "the uncle is waiting")],
                        &[Loyal(8), Legit(4), Heir(-6)], &[Loyal(-9), Legit(-5), Unrest(4)])
                    .told("You walked to the gate in a dressing gown.")
                    .fates(("nephew_gown", "Both units presented arms, and one of them went home."), ("nephew_fell", "You fell on the stairs, and that was the picture.")).then("after", 80, 140),
                choose("Name an heir from your bed", "The nephew, in writing, with a date far away.")
                    .does(&[Heir(22), Loyal(4), Legit(-4), Mood(Of::Security, -4)]).mark("nephew_heir").told("You named the nephew as your heir, in writing.").then("after", 80, 140),
                choose("Name somebody else", "A person nobody has thought of, which is the point.")
                    .pay(15, 0).odds(40, Desk, &[(Did("nephew_helicopter"), 8, "people outside are on your side"), (Did("nephew_home"), -6, "the nephew sits in the cabinet")], &[Heir(18), Legit(6), Loyal(-2)], &[Loyal(-10), Heir(-10), Unrest(5)])
                    .told("You named an heir nobody had thought of.")
                    .fates(("nephew_other", "By evening everybody claimed to have thought of it."), ("nephew_nobody", "By evening the person had declined, from abroad.")).then("after", 80, 140),
            ]).echo(&[
                (Did("nephew_horses"), "The regiment with the horses is lined up in the park, and looks splendid."),
                (Did("nephew_press"), "There is a new printing press, and it says that you are dead."),
                (Did("nephew_cake"), "The nephew has sent you a slice of the cake, which must be months old."),
                (Did("nephew_allowance"), "The nephew says that he has come at his own expense."),
            ]).act(Act::Climax),
        step("after", "The Portrait", "seal",
            "You are well again. A painter has been ordered, as always after an illness. The question on the painter's lips is who should stand beside you, and at what distance. The canvas is large. {circle} has sent suggestions, with measurements.",
            &[
                choose("Stand alone", "Leave the space empty and let them look at it.")
                    .does(&[Loyal(-3), Legit(2), Heir(-4)]).told("You stood alone. People come to look at the empty half."),
                choose("Write down how it is decided", "A council, a vote, a procedure, and no nephews by name.")
                    .pay(18, 0).does(&[Heir(20), Legit(5), Loyal(-5)]).told("You wrote down a procedure. The painter was asked to paint a table with seven chairs."),
                choose("Paint the whole family", "All forty. The canvas is large.")
                    .does(&[Loyal(6), Legit(-3), Mood(Of::Civic, -3)]).told("You had the whole family painted. It took a year, and three of them had to be painted over."),
            ]).echo(&[
                (Did("nephew_gown"), "The dressing gown hangs in the army museum, by popular demand."),
                (Did("nephew_fell"), "The painter has been asked to leave out the stairs."),
                (Did("nephew_heir"), "The nephew has already sat for the painter, without waiting for you."),
                (Did("nephew_other"), "The heir nobody had thought of has asked to be painted small."),
                (Did("nephew_nobody"), "The succession has been open since that evening, and so are several doors."),
            ]).act(Act::Aftermath),
    ]).grows(&[("joint_command", "You rearranged the command of your forces, and a family asked who should have it.")]).stirred(&[("silent_press", "Where no paper may ask who gets which post, a family can ask for it aloud."), ("shaken", "After your last quarrel abroad the forces were given one staff, and a family had a candidate.")]).under(CLOSED).about(&[P::Town]),

    // ---- An order with a commission ---------------------------------------------------
    chain("line_order", "Forty Helicopters", System(ANY), &[Over(G::People, 3)], &[
        step("offer", "A Price for Forty", "airplane",
            "Your generals want helicopters that all your forces can fly. {friend} offers forty. {other} offers forty as well, cheaper and slower. The defence minister is in favour of {friend}, very warmly. A junior officer has added a note in pencil: ask who paid for the minister's roof.",
            &[
                choose("Order from {friend}", "Friendship, speed, and one roof.")
                    .pay(0, 14).does(&[Now(Air, 3), With(FRIEND, 8), With(OTHER, -4)]).mark("order_friend").told("You ordered forty helicopters from {friend}.").then("hangar", 80, 130),
                choose("Order from {other}", "Slower, cheaper, and nobody can say why.")
                    .pay(0, 8).does(&[Now(Air, 2), With(OTHER, 7), With(FRIEND, -6)]).mark("order_other").told("You ordered forty helicopters from {other}.").then("hangar", 80, 130),
                choose("Read the note in pencil", "Order nothing until somebody has looked at the roof.")
                    .does(&[Now(Readiness, -2), With(FRIEND, -3), Legit(1)]).mark("order_note").told("You postponed the order because of a note in pencil.").then("roof", 60, 110),
            ]).act(Act::Opening),
        step("hangar", "Seven of Forty", "search",
            "Seven helicopters stand in the hangar near {town}. The papers say forty, and all forty have been paid for. The makers send a brochure and their regrets. The defence minister sends an explanation of nine pages, in which the word delivery appears in quotation marks.",
            &[
                choose("Count them in public", "Take reporters to {town} and read out the numbers on the tails.")
                    .does(&[Now(Approval, -3), Legit(4), Mood(Of::Security, -3)]).mark("order_counted").told("You counted the helicopters near {town} in front of reporters.").then("trial", 60, 110),
                choose("Demand the rest from the makers", "Government to government, with a raised voice.")
                    .pay(12, 0).odds(45, Abroad, &[], &[Now(Air, 3), Now(Prestige, 2)], &[Now(Prestige, -4)])
                    .told("You demanded the other thirty-three.")
                    .fates(("order_rest", "They came within weeks, some of them second-hand."), ("order_none", "You were shown a receipt with your minister's signature.")).then("trial", 60, 110),
                choose("Accept the nine pages", "Some deliveries take time.")
                    .does(&[Loyal(3), Legit(-3), Now(LegislativeSupport, 3)]).mark("order_pages").told("You accepted an explanation of nine pages.").then("trial", 60, 100),
            ]).act(Act::Turn),
        step("roof", "A Very Good Roof", "house",
            "It is copper, and it was laid by a company that belongs to a company that sells helicopters. The minister explains that it was a birthday present. The junior officer who wrote the note has been moved to a weather station. Both sellers have now improved their offers, and both have asked about your own birthday.",
            &[
                choose("Bring the officer back", "And let the weather station have the minister's adviser.")
                    .does(&[Mood(Of::Security, 5), Legit(3), Now(LegislativeSupport, -4)]).mark("order_officer").told("You brought the officer back from the weather station.").then("trial", 60, 110),
                choose("Use the better offers", "Buy twenty at half the price, and thank the roof for it.")
                    .pay(0, 6).does(&[Now(Air, 2), Mood(Of::Business, 3), Mood(Of::Security, -3)]).mark("order_half").told("You used the scandal to buy at half the price.").then("trial", 60, 110),
                choose("Ask the minister to pay for the roof", "In instalments, without a press release.")
                    .does(&[Now(LegislativeSupport, 3), Legit(-3)]).mark("order_instalments").told("You let the minister pay for the roof in instalments.").then("trial", 50, 90),
            ]).act(Act::Turn),
        step("trial", "The Witness Has a Notebook", "gavel",
            "One of the makers' helicopters has crashed, with nobody aboard but the truth. The spare parts were wooden. A bookkeeper of the makers has come to {capital} with a notebook, in which gifts are listed by date: your minister nine times, your party twice. The prosecutor asks whether you would like to know the dates before the court does.",
            &[
                choose("Say no, and testify", "Hear them in court, like everybody else.")
                    .odds(50, Home, &[(Did("order_note"), 15, "you stopped the order yourself"), (Did("order_counted"), 12, "you counted them in public"), (Did("order_pages"), -14, "you accepted the nine pages"), (Did("order_instalments"), -14, "you knew about the roof")],
                        &[Legit(9), Now(Approval, 4), Now(LegislativeSupport, -5)], &[Legit(-7), Now(Approval, -6), Votes(-8)])
                    .told("You did not ask for the dates, and testified.")
                    .fates(("order_clean", "Both gifts to the party had been sent back, with a letter from you."), ("order_dates", "One of the dates was your birthday.")).then("after", 80, 140),
                choose("Pay the money back tonight", "From the treasury, with interest, before the first page is read.")
                    .pay(0, 9).does(&[Legit(2), Votes(-6), Now(EliteSupport, -4)]).mark("order_repaid").told("You had everything paid back overnight.").then("after", 80, 140),
                choose("Move the prosecutor", "There is a vacancy at a weather station.")
                    .does(&[Legit(-9), Mood(Of::Civic, -10), Now(LegislativeSupport, 5), Unrest(4)]).mark("order_moved").told("You moved the prosecutor to a weather station.").then("after", 70, 120),
            ]).echo(&[
                (Did("order_rest"), "The one that crashed was among the second-hand ones."),
                (Did("order_none"), "The receipt with your minister's signature is on page one."),
                (Did("order_officer"), "The junior officer sits behind the prosecutor, with a pencil."),
                (Did("order_half"), "It turns out why they were half the price."),
            ]).act(Act::Climax),
        step("after", "The Copper Roof", "bank",
            "The minister has left office and the house, and the state now owns a very good roof. Your generals still want helicopters that all your forces can trust. {friend} would be happy to make a new offer. So would {other}. Both would like to do it in writing this time.",
            &[
                choose("Buy in the open", "Sealed offers, read aloud in {house}.")
                    .pay(6, 12).does(&[Now(Air, 4), Legit(4), Now(Administration, 1), Mood(Of::Business, -2)]).told("You bought in the open. It took twice as long, and all of them fly."),
                choose("Repair what you have at home", "Wooden parts are a start.")
                    .does(&[Now(Air, 1), Mood(Of::Labour, 5), With(FRIEND, -3)]).told("You had the old machines repaired at home. They are slow, and people are fond of them."),
                choose("Let the forces share what they have", "Joint also means one after the other.")
                    .does(&[Now(Readiness, -3), Now(Influence, 4)]).told("Your forces now share, by a list on the hangar door."),
            ]).echo(&[
                (Did("order_clean"), "Your letter has been framed by the bookkeeper."),
                (Did("order_dates"), "Your birthday is now a proverb."),
                (Did("order_repaid"), "The treasury asks when the party will pay it back, politely, every month."),
                (Did("order_moved"), "Weather reports have become unusually well written."),
            ]).act(Act::Aftermath),
    ]).grows(&[("joint_command", "Your forces were to work together, and for that they needed machines.")]).stirred(&[("shaken", "After your last quarrel abroad your generals wrote a list, and helicopters were at the top."), ("bound", "You had signed a treaty, and friends who sign treaties also sell helicopters.")]).under(VOTE).about(&[P::Friend, P::Other, P::Town]),

    // ---- A stolen examination ---------------------------------------------------------
    chain("line_paper", "Question Seven", System(ANY), &[], &[
        step("leak", "Ninety-Nine Percent in {town}", "graduation",
            "A place to study is open to anybody who passes one examination. In {town} ninety-nine percent have passed. All of them gave the same answer to question seven, and it is the same wrong answer. The ministry had printed it by mistake in the key that nobody outside should ever have seen.",
            &[
                choose("Cancel the whole examination", "Everybody again, in six weeks, everywhere.")
                    .does(&[Now(Approval, -4), Mood(Of::Professionals, -4), Legit(2)]).mark("paper_all").told("You cancelled the examination for the whole country.").then("stairs", 40, 80),
                choose("Cancel it in {town} only", "Question seven is wrong nowhere else. Yet.")
                    .does(&[Mood(Of::Professionals, 2), Now(Approval, -1)]).mark("paper_town").told("You cancelled the examination in {town} only.").then("price", 50, 90),
                choose("Declare the answer correct", "Then nobody has cheated.")
                    .does(&[Legit(-3), Now(Approval, 2)]).mark("paper_right").told("You declared the wrong answer to question seven correct.").then("price", 50, 90),
            ]).act(Act::Opening),
        step("stairs", "Six Weeks on the Stairs", "users",
            "All the pupils who did not cheat are to sit the examination again. They have sat down already, on the stairs of the ministry, with books, blankets and a very large seven made of cardboard. Their parents bring soup. Each day somebody reads out question seven, and the whole staircase gives the wrong answer in chorus.",
            &[
                choose("Sit down on the stairs", "With a pencil. Take the examination with them.")
                    .odds(50, Circle, &[], &[Now(Approval, 5), Mood(Of::Civic, 4)], &[Now(Approval, -3), Now(Prestige, -2)])
                    .told("You took the examination on the stairs.")
                    .fates(("paper_passed", "You passed, and got question seven wrong."), ("paper_failed", "You failed, and the result was read out in chorus.")).then("house", 60, 110),
                choose("Clear the stairs by night", "Six weeks are for studying.")
                    .does(&[Unrest(6), Mood(Of::Professionals, -7), Mood(Of::Security, 2)]).mark("paper_night").told("You had the stairs of the ministry cleared by night.").then("house", 40, 80),
                choose("Give everybody a second chance", "The better result of two will count.")
                    .pay(0, 4).does(&[Now(Approval, 2), Mood(Of::Professionals, -4)]).mark("paper_two").told("You let the better of two results count.").then("house", 60, 110),
            ]).act(Act::Turn),
        step("price", "A Price List", "coins",
            "A boy from {town} has written to you. The answers were not leaked, he says, they were sold, and he encloses the price list. Medicine costs as much as a house. Law costs as much as a car. Teaching is free with either. His family bought teaching. He would like to give it back.",
            &[
                choose("Publish the price list", "With the boy's name covered.")
                    .does(&[Now(Approval, -3), Mood(Of::Civic, 6), Mood(Of::CivilService, -5)]).mark("paper_list").told("You published the price list for places to study.").then("house", 50, 90),
                choose("Buy a place yourself", "Send somebody with money and a microphone.")
                    .pay(5, 2).odds(50, Desk, &[(Did("paper_right"), -8, "they have grown careful")], &[Now(Administration, 2)], &[Now(Administration, -1)])
                    .told("You sent somebody to buy a place in medicine.")
                    .fates(("paper_bought", "It took one afternoon, and they gave a discount."), ("paper_known", "They sent the money back, with greetings to you.")).then("house", 60, 110),
                choose("Thank the boy and file the list", "Half of the cabinet has children of that age.")
                    .does(&[Loyal(4), Now(LegislativeSupport, 3), Legit(-4)]).mark("paper_filed").told("You thanked the boy and filed the list.").then("house", 50, 90),
            ]).act(Act::Turn),
        step("house", "The Daughter's Marks", "gavel",
            "It was the education minister's own office that sold the key. On the list of buyers there are judges, two bankers and a famous singer. There is also your chief of staff, for a daughter who is by all accounts very bright and did not need it. She has written the letter of confession herself, and it hangs on every school noticeboard.",
            &[
                choose("Throw out every buyer", "Judges' sons, bankers' daughters, all of them, on one day.")
                    .odds(50, Desk, &[(Did("paper_bought"), 12, "you have bought a place yourself and know the trade"), (Did("paper_list"), 8, "everybody has seen the prices"), (Did("paper_filed"), -14, "the list has been in your drawer for months")],
                        &[Legit(9), Now(Approval, 5), Now(EliteSupport, -7), Loyal(-4)], &[Legit(-4), Now(EliteSupport, -8), Loyal(-6)])
                    .told("You threw out everybody who had bought a place.")
                    .fates(("paper_out", "Every bought place was empty by evening, and full again by Friday."), ("paper_courts", "The judges on the list ruled that the list was not evidence.")).then("after", 80, 140),
                choose("Take the daughter's side", "She told the truth. Offer her the examination, alone, in public.")
                    .does(&[Now(Approval, 3), Mood(Of::Professionals, 3), Now(EliteSupport, -3)]).mark("paper_daughter").told("You let the daughter sit the examination alone, in public.").then("after", 80, 140),
                choose("Blame the printer", "A small firm in {town}, with no children of that age.")
                    .does(&[Now(EliteSupport, 5), Loyal(5), Legit(-8), Mood(Of::Civic, -6)]).mark("paper_printer").told("You blamed a small printing firm in {town}.").then("after", 70, 120),
            ]).echo(&[
                (Did("paper_passed"), "The pupils ask when you will sit on the stairs again."),
                (Did("paper_failed"), "The pupils offer to help you with the arithmetic of the list."),
                (Did("paper_night"), "The stairs are full again, and this time the parents have stayed as well."),
                (Did("paper_two"), "Many of the buyers, it appears, had also bought the second chance."),
                (Did("paper_town"), "It turns out that {town} was only the cheapest place to buy it."),
            ]).act(Act::Climax),
        step("after", "Next Year's Questions", "lock",
            "The questions for the new year lie in a safe with three keys, and you hold one of them. A boy from {town}, whose family once bought him a place, has applied to become a teacher, without paying. On the ministry's stairs somebody has left a very large seven made of cardboard. The cleaners ask what is to be done with it.",
            &[
                choose("Hang it in the entrance hall", "And let teachers from every region write the questions.")
                    .pay(5, 0).does(&[Mood(Of::Professionals, 7), Legit(3), Mood(Of::CivilService, -3)]).told("The cardboard seven hangs in the entrance hall. Visitors are asked for the wrong answer."),
                choose("Abolish the examination", "Let every college choose for itself.")
                    .does(&[Now(Administration, -3), Mood(Of::Business, 3), Mood(Of::Civic, 3), Now(Approval, 1)]).told("You abolished the examination. There are now eighty of them."),
                choose("Throw it away", "It is made of cardboard.")
                    .does(&[Now(Influence, 4), Mood(Of::Professionals, -3)]).told("You had it thrown away. A new one stood there on Monday, made of wood."),
            ]).echo(&[
                (Did("paper_out"), "One of the empty places in medicine went to a girl who had cleaned the lecture hall."),
                (Did("paper_courts"), "The judges' children have graduated early."),
                (Did("paper_daughter"), "The daughter came first in the whole country, and got question seven right."),
                (Did("paper_printer"), "The printer has opened a shop for novelties, and sells sevens."),
            ]).act(Act::Aftermath),
    ]).grows(&[("social_contract", "You promised a fair chance to everybody, and somebody put a price on it.")]).stirred(&[("poor", "In a poor country a place to study is the way out, and somebody put a price on it."), ("rich_and_calm", "In a comfortable country everybody wants the best place, and somebody put a price on it.")]).about(&[P::Town]),

    // ---- A second language ------------------------------------------------------------
    chain("line_signs", "Two Names for {town}", System(ANY), &[Over(G::Tongues, 2)], &[
        step("sign", "The Sign at the Bus Station", "map",
            "Somebody has added a second name to the bus station at {town}. It is the older one, in the language that half of the town speaks at home. The transport office painted it over. The next night it was back, with better lettering. The stationmaster, who speaks both, asks you which town he works in.",
            &[
                choose("Put up a sign with both names", "The same size, on the same board.")
                    .does(&[Mood(Of::Civic, 5), Now(EliteSupport, -4), Unrest(-2)]).mark("signs_both").told("You put up a sign with both names.").then("school", 70, 120),
                choose("One state, one name", "Paint it over, and post a guard.")
                    .does(&[Now(EliteSupport, 4), Mood(Of::Civic, -5), Unrest(4)]).mark("signs_one").told("You had the second name painted over, and posted a guard.").then("school", 50, 90),
                choose("Let the town vote", "It is their station.")
                    .odds(50, Home, &[], &[Legit(4), Unrest(-3)], &[Unrest(4), Legit(-2)])
                    .told("You let {town} vote on its name.")
                    .fates(("signs_vote", "Two thirds wanted both names, and the rest stayed polite about it."), ("signs_split", "It ended with ten votes between the two, and three broken windows.")).then("school", 70, 120),
            ]).act(Act::Opening),
        step("school", "The Teacher Who Counts in Both", "book",
            "In {town} a teacher has begun to count aloud in the second language, because the smallest children did not understand the first. Some parents have taken their children out. Others have walked an hour to bring theirs in. An inspector has come from {capital}, and cannot tell which of the two songs in the yard was the forbidden one.",
            &[
                choose("Allow both in every school there", "Print the books, train the teachers.")
                    .pay(0, 8).does(&[Mood(Of::Professionals, 4), Now(EliteSupport, -4), Unrest(-3)]).mark("signs_books").told("You printed schoolbooks in both languages.").then("square", 80, 130),
                choose("Dismiss the teacher", "A school is not the place for this.")
                    .does(&[Now(EliteSupport, 3), Mood(Of::Professionals, -6), Unrest(5)]).mark("signs_dismissed").told("You dismissed the teacher who counted in both.").then("square", 50, 90),
                choose("Recall the inspector", "Officially you know nothing about songs.")
                    .does(&[Now(Administration, -1), Now(Influence, 3)]).mark("signs_nothing").told("You recalled the inspector and knew nothing.").then("square", 60, 110),
            ]).act(Act::Turn),
        step("square", "Two Crowds, One Clock Tower", "fire",
            "Tonight there are two crowds in the square of {town}, one on each side of the clock tower. Each sings a song that the other knows by heart. A boy has climbed the tower with a flag, and it does not matter which. He cannot get down. Somebody has shut the tower door from inside, and somebody else has gone home for a rifle.",
            &[
                choose("Send the teacher up the tower", "The boy knows her, and so do both crowds.")
                    .odds(50, Home, &[(Did("signs_books"), 15, "she still has her school"), (Did("signs_dismissed"), -16, "you dismissed her"), (Did("signs_vote"), 8, "the town has learned to lose politely"), (Did("signs_split"), -6, "ten votes still stand between them")],
                        &[Legit(9), Unrest(-7), Mood(Of::Civic, 5)], &[Legit(-5), Unrest(8)])
                    .told("You asked the teacher to climb the clock tower.")
                    .fates(("signs_tower", "She came down with the boy on one hand and the flag in the other, folded."), ("signs_bell", "A shot hit the bell, and everybody heard it.")).then("after", 80, 140),
                choose("Send the army into the square", "Between the two songs.")
                    .odds(55, Force, &[(Did("signs_one"), -8, "one of the crowds has seen your guards before")], &[Unrest(-3), Mood(Of::Security, 4), Mood(Of::Civic, -5)], &[Unrest(10), Infamy(3), Legit(-6)])
                    .told("You sent soldiers between the two crowds.")
                    .fates(("signs_line", "They stood back to back until it was light."), ("signs_nine", "Nine people did not go home.")).then("after", 80, 140),
                choose("Offer {town} its own council", "On the radio, tonight, before the rifle is back.")
                    .does(&[Unrest(-5), Now(EliteSupport, -8), Loyal(-5), Mood(Of::Civic, 6), Now(Administration, -2)]).mark("signs_council").told("You offered {town} a council of its own, on the radio.").then("after", 80, 140),
            ]).echo(&[
                (Did("signs_both"), "The sign with both names is hanging by one screw."),
                (Did("signs_nothing"), "Everybody in the square agrees on one thing: that you knew."),
            ]).act(Act::Climax),
        step("after", "The Clock Tower", "clock",
            "The clock of {town} stopped that night, and has not been repaired. One half of the town wants it set going again. The other half wants it left as it is. For once the line does not run between the two languages. A clockmaker has offered to do it for nothing, if somebody will say what time it is.",
            &[
                choose("Write both languages into the law", "For courts, offices and stations, everywhere they are spoken.")
                    .pay(20, 5).does(&[Legit(5), Unrest(-6), Now(EliteSupport, -6), Mood(Of::Civic, 6)]).told("You wrote both languages into the law. The clock runs, and strikes twice."),
                choose("Repair the clock, change nothing", "Time will do the rest.")
                    .does(&[Now(Influence, 4), Unrest(1)]).told("You had the clock repaired. It is three minutes fast, and nobody has complained in either language."),
                choose("Move the ministry of transport there", "Let the state be a neighbour, with an entrance on the square.")
                    .pay(0, 9).does(&[Now(Administration, 2), Unrest(-3), Mood(Of::CivilService, -4)]).told("You moved a ministry to {town}. Its officials are learning to order lunch."),
            ]).echo(&[
                (Did("signs_tower"), "The boy is learning to be a clockmaker."),
                (Did("signs_bell"), "The bell has a hole in it, and its new sound is on every wedding film."),
                (Did("signs_line"), "The soldiers of that night were given bread by both sides, and still write."),
                (Did("signs_nine"), "There are nine names on the tower, in the order in which they were found."),
                (Did("signs_council"), "The council meets under the clock, and its minutes are twice as long as anybody else's."),
            ]).act(Act::Aftermath),
    ]).grows(&[
        ("open_government", "You said that the state belongs to everybody, and somebody asked in which language."),
        ("civil_service", "You changed how the state deals with people, and some would like it to use their own language."),
    ]).stirred(&[("languages", "Your country had always spoken more than one language, but its signs spoke only one.")]).about(&[P::Town]),

    // ---- An exile returns -------------------------------------------------------------
    chain("line_exile", "The One Who Came Back", System(ANY), &[Over(G::People, 1), Either(&[Over(G::Unrest, 22), Under(G::Legitimacy, 48)])], &[
        step("ticket", "One Way, Second Class", "airplane",
            "Your most famous opponent has bought a ticket home. After thirteen years abroad, says the letter, your promises sound sincere, and it is time to test them. The flight lands on Friday. In {town}, where the family comes from, people are painting the market hall. Your police would like to know whether they are to bring flowers or handcuffs.",
            &[
                choose("Flowers", "Meet the aeroplane, and be seen to.")
                    .does(&[Legit(5), Mood(Of::Civic, 6), Loyal(-5), Now(EliteSupport, -3), Mood(Of::Security, -7)]).mark("exile_flowers").told("You met the exile at the airport, with flowers.").then("tour", 70, 120),
                choose("Handcuffs", "The old sentence has never been lifted.")
                    .does(&[Loyal(5), Now(EliteSupport, 3), Mood(Of::Civic, -9), Now(Prestige, -4), Unrest(4)]).mark("exile_cuffs").told("You had the exile arrested on the aeroplane's steps.").then("cell", 60, 100),
                choose("Neither", "Stamp the passport like any other.")
                    .does(&[Legit(1), Now(Influence, 3), Mood(Of::Civic, -2)]).mark("exile_stamp").told("You had the passport stamped like any other.").then("tour", 60, 110),
            ]).act(Act::Opening),
        step("tour", "Every Stop on the Road", "path",
            "The exile is travelling to {town} by the slow bus, and speaks at every stop. The crowds grow by the hour. The speeches are not about you. They are about bread, wages and a grandmother, which is worse. An old comrade in arms has asked to join the journey, with forty men who have not handed in their weapons.",
            &[
                choose("Offer a ministry", "Agriculture. Let the grandmother be proud.")
                    .pay(10, 0).odds(45, Abroad, &[(Did("exile_flowers"), 14, "you brought flowers")], &[Legit(5), Now(EliteSupport, -4)], &[Now(Prestige, -3)])
                    .told("You offered the exile a ministry.")
                    .fates(("exile_minister", "The answer was yes, and a list of nine conditions, all of them about bread."), ("exile_laughed", "The answer was read out at the next stop, and people laughed kindly.")).then("friday", 70, 120),
                choose("Collect the forty weapons", "The bus may go on. The rifles may not.")
                    .odds(50, Force, &[], &[Unrest(-3), Mood(Of::Security, 4)], &[Unrest(6), Legit(-3)])
                    .told("You had the bus stopped to collect forty weapons.")
                    .fates(("exile_rifles", "They were handed over against receipts, one by one."), ("exile_smoke", "The bus burned, and nobody can say who lit it.")).then("friday", 60, 110),
                choose("Slow the bus down", "Works on the road. Many works.")
                    .does(&[Mood(Of::Civic, -4), Now(Approval, -2)]).mark("exile_slow").told("You had works begun on every mile of the road.").then("friday", 50, 90),
            ]).act(Act::Turn),
        step("cell", "The Most Famous Room in the Country", "bars",
            "The cell has a window, and under the window there has been singing every evening since the arrest. Letters come from abroad with stamps that your own ministers' children collect. The prisoner has stopped eating. The prison doctor writes that it is a matter of three weeks, and that somebody should decide who will be blamed.",
            &[
                choose("Move the prisoner to {town}", "House arrest, in the grandmother's house.")
                    .does(&[Unrest(-3), Loyal(-2), Now(Prestige, 2), Mood(Of::Security, -3)]).mark("exile_house").told("You moved the prisoner to the family's house in {town}.").then("friday", 60, 110),
                choose("Go and sit in the cell", "One chair, one hour, nobody else.")
                    .pay(8, 0).odds(45, Home, &[], &[Legit(5), Now(Prestige, 3)], &[Loyal(-5), Legit(-2)])
                    .told("You went to sit in the cell for an hour.")
                    .fates(("exile_hour", "It became four hours, and the guard was sent for soup."), ("exile_wall", "The prisoner looked at the wall until you left.")).then("friday", 60, 110),
                choose("Ban the singing", "The regulations on noise are quite clear.")
                    .does(&[Unrest(6), Mood(Of::Civic, -5), Loyal(2)]).mark("exile_hum").told("You had the singing banned. People hummed.").then("friday", 40, 80),
            ]).act(Act::Turn),
        step("friday", "Friday in {town}", "megaphone",
            "A hundred thousand people have come to {town}, and more are on the road. The exile will speak at noon from the painted market hall. Shortly before, a man with a pistol is found in the crowd, with a badge of your own service in the pocket. He says that he has his orders. You have given none. You have fifty minutes, and a very short list of people who could have.",
            &[
                choose("Tell the exile the truth", "By telephone, yourself, before noon.")
                    .odds(50, Home, &[(Did("exile_flowers"), 10, "you have met before, with flowers"), (Did("exile_hour"), 14, "you once shared a cell and some soup"), (Did("exile_cuffs"), -10, "you once sent handcuffs"), (Did("exile_minister"), 10, "you had agreed about bread")],
                        &[Legit(11), Unrest(-6), Loyal(-6), Now(Prestige, 4), Now(EliteSupport, -6)], &[Legit(-6), Unrest(6), Loyal(-5), Now(EliteSupport, -6)])
                    .told("You telephoned the exile and told the truth.")
                    .fates(("exile_embrace", "At noon the crowd was told to go home and count its blessings, and it did."), ("exile_pistol", "At noon the exile held up the badge, and read out its number.")).then("after", 80, 140),
                choose("Arrest the head of your service", "First the list, then the speech.")
                    .odds(50, Circle, &[(Did("exile_rifles"), 8, "the police have shown that they obey you")], &[Loyal(-2), Legit(6), Mood(Of::Security, -4)], &[Loyal(-10), Legit(-3), Unrest(4)])
                    .told("You had the head of your own service arrested before noon.")
                    .fates(("exile_service", "The order was found in the desk, unsigned and in green ink."), ("exile_gone", "The office was empty, and the telephone was still warm.")).then("after", 80, 140),
                choose("Say nothing and end the meeting", "A gas leak at the market. Everybody out.")
                    .does(&[Unrest(5), Legit(-4), Loyal(4)]).mark("exile_gas").told("You ended the meeting with a gas leak that nobody could smell.").then("after", 70, 120),
            ]).echo(&[
                (Did("exile_cuffs"), "A judge set the exile free last week, and nobody will say who telephoned the judge."),
                (Did("exile_slow"), "Everybody has come on foot, along the unfinished road."),
                (Did("exile_smoke"), "The burnt bus stands behind the market hall, with flowers in the windows."),
                (Did("exile_house"), "The grandmother is on the steps as well, in the only chair."),
                (Did("exile_hum"), "The whole square is humming."),
            ]).act(Act::Climax),
        step("after", "Two Chairs", "scales",
            "The exile has asked for a meeting, without banners. The subject is what the country should do with the last thirteen years: the sentences, the lists, the people who signed them. There will be two chairs and one table. The members of {circle} have asked you, one after the other, not to bring up a certain signature.",
            &[
                choose("Open everything", "A commission, in public, with your own signature on the first page.")
                    .pay(12, 0).does(&[Legit(7), Mood(Of::Civic, 8), Loyal(-9), Now(EliteSupport, -5)]).told("You opened everything. The first witness was the man who had painted the market hall."),
                choose("Forgive both sides", "Nobody asks, nobody answers, everybody goes home.")
                    .does(&[Unrest(-5), Loyal(4), Mood(Of::Civic, -5), Legit(1)]).told("You forgave both sides. In {town} some of them now meet at the baker's, and look at the bread."),
                choose("Do not go", "One of the chairs stays empty.")
                    .does(&[Loyal(3), Legit(-4), Unrest(2)]).told("You did not go. The picture of the empty chair has been printed on shirts."),
            ]).echo(&[
                (Did("exile_embrace"), "The exile begins by thanking you for a telephone call."),
                (Did("exile_pistol"), "The exile has brought the badge, and lays it on the table."),
                (Did("exile_service"), "The bottle of green ink is on the table, as a kind of joke."),
                (Did("exile_gone"), "The former head of your service writes from a beach, and offers to be a witness."),
                (Did("exile_gas"), "Somebody has asked for a third chair, for the gas inspector."),
            ]).act(Act::Aftermath),
    ]).grows(&[
        ("open_government", "You promised a more open country, and somebody who had left it took you at your word."),
        ("social_contract", "You promised to look after everybody, and somebody abroad was listening."),
    ]).stirred(&[("angry", "The streets had been angry for months, and somebody abroad was reading the papers."), ("doubted", "Many had begun to doubt your government, and somebody abroad had never done anything else.")]).about(&[P::Town]),
];
