//! What the policies of countries in the Middle East, Africa and Pakistan set off.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("deed_film", "A Film without an Ending", Nation("IRN"), &[No(&Lives(Statute::FreePress))], &[
        step("cut", "The Last Four Minutes", "eye",
            "You gave the cinema more room, and a director in Tehran has walked into it. Her film is about a judge who falls asleep during a trial. It is funny. In the last four minutes the judge wakes up. The censor has cut these four minutes, so that he now sleeps for ever. The film is running like that, sold out, and every evening the audience stays in its seats and tells each other how it ends.",
            &[
                choose("Give back the four minutes", "Let him wake up.")
                    .does(&[Mood(Of::Civic, 7), Mood(Of::Faith, -6), Loyal(-3)]).mark("film_four").told("You gave the film its last four minutes back.").then("prize", 60, 110),
                choose("Have the film taken off", "A sleeping judge is bad enough.")
                    .does(&[Mood(Of::Civic, -7), Mood(Of::Faith, 5), Loyal(3)]).mark("film_off").told("You had the film taken off.").then("prize", 50, 90),
                choose("Say that you have not seen it", "Nobody can prove the contrary.")
                    .does(&[Now(Influence, 3), Loyal(-1), Mood(Of::Civic, -3)]).mark("film_unseen").told("You said that you had not seen the film.").then("prize", 60, 110),
            ]).act(Act::Opening),
        step("prize", "A Prize in Absence", "star",
            "At a festival abroad the film has won the highest prize. The chair of its director stood empty on the stage, and her cameraman took it home in a bag, as her passport is with the judge who recognised himself. At home a thousand other endings are in circulation, on paper, on tape, and one as a carpet. In some of them the judge wakes up and is sorry. In others he wakes up and the hall is empty. The Friday preacher has proposed an ending too.",
            &[
                choose("Give her the passport", "And meet her at the airport when she comes back.")
                    .does(&[Now(Prestige, 6), Mood(Of::Faith, -5), Mood(Of::Civic, 5), Now(EliteSupport, -6)]).mark("film_passport").told("You had the director given her passport.").then("court", 60, 110),
                choose("Hold a competition for the best ending", "With a jury from both sides of the street.")
                    .pay(9, 1).odds(45, Home, &[], &[Legit(4), Mood(Of::Civic, 4), Mood(Of::Faith, 2)], &[Loyal(-5), Mood(Of::Faith, -3)])
                    .told("You held a competition for the best ending.")
                    .fates(("film_jury", "The jury laughed at the same place, for the first time in twenty years."), ("film_quarrel", "The jury has been meeting ever since, in two rooms.")).then("court", 60, 110),
                choose("Congratulate nobody", "Prizes come and go.")
                    .does(&[Loyal(2), Now(Prestige, -3)]).mark("film_nobody").told("You congratulated nobody.").then("court", 50, 90),
            ]).act(Act::Turn),
        step("court", "The Judge Is Awake", "gavel",
            "The director is on trial, and the judge is the one from the film, or at any rate has the same eyebrows. The hall is full of students. At noon the judge closed his eyes to think. It lasted a little too long. Nobody coughed. Then, quite quietly, the whole hall began to hum a lullaby. It can be heard in the street. In the street they are humming too, and it is spreading towards the university.",
            &[
                choose("Go to the hall and wait with them", "Until he opens his eyes.")
                    .odds(45, Home, &[(Did("film_jury"), 14, "both sides have laughed together once"), (Did("film_four"), 8, "you gave back the four minutes"), (Did("film_off"), -10, "you had the film taken off yourself")],
                        &[Legit(9), Mood(Of::Civic, 7), Unrest(-4)], &[Loyal(-8), Mood(Of::Faith, -6), Unrest(4)])
                    .told("You went to the court and waited for the judge to open his eyes.")
                    .fates(("film_awake", "He opened them, looked at you for a long time, and adjourned for ever."), ("film_asleep", "He opened them, and gave her four years, and you a look.")).then("after", 80, 140),
                choose("Pardon her before the sentence", "It is unusual. So is a lullaby.")
                    .pay(20, 0).does(&[Mood(Of::Civic, 6), Loyal(-6), Mood(Of::Faith, -5), Legit(3)]).mark("film_pardon").told("You pardoned the director before she had been sentenced.").then("after", 80, 140),
                choose("Clear the street", "Humming in groups is a gathering.")
                    .does(&[Unrest(7), Loyal(6), Mood(Of::Civic, -10), Mood(Of::Security, 4)]).mark("film_street").told("You had the humming street cleared.").then("after", 70, 120),
            ]).echo(&[
                (Did("film_unseen"), "The prosecutor has asked whether you have seen the film by now."),
                (Did("film_passport"), "Her passport is on the table. She came back with it of her own accord."),
                (Did("film_quarrel"), "Both halves of your jury are in the hall, on different sides, humming."),
                (Did("film_nobody"), "The prize stands on the judge's desk, as evidence, with its face to the wall."),
            ]).act(Act::Climax),
        step("after", "Next Reel", "book",
            "The director is working on something new. It is about a politician who has to decide something in the last four minutes. She has asked you whether she might borrow your office for one night, because hers would look like a film set. She has not written an ending. She would like to see first, she says, how it turns out. The censor has already asked for the script.",
            &[
                choose("Lend her the office", "And the censor may play himself.")
                    .does(&[Mood(Of::Civic, 7), Now(Prestige, 3), Loyal(-5), Mood(Of::Faith, -3)]).told("You lent her the office. The censor was so good that he has been offered further parts."),
                choose("Lend her a photograph", "It has everything in it but the telephone.")
                    .does(&[Now(Influence, 4), Mood(Of::Civic, -1)]).told("You lent her a photograph of the office. In the film, the politician looks at a photograph for four minutes."),
            ]).echo(&[
                (Did("film_awake"), "The judge has retired and goes to the cinema on Mondays."),
                (Did("film_asleep"), "She writes in a cell, on the backs of forms. Her assistant carries it out by heart, and would direct in her place."),
                (Did("film_pardon"), "She has framed your pardon and hung it over the sink."),
                (Did("film_street"), "The lullaby has been forbidden, and every mother in the country knows it."),
            ]).act(Act::Aftermath),
    ]).grows(&[("irn_cinema", "You gave the cinema more room, and somebody wrote a comedy.")]),

    chain("deed_taxi", "The First Taxi", Nation("SAU"), &[Over(G::Towns, 60)], &[
        step("keys", "Licence Number One", "jeep",
            "Women may drive, and in Jeddah one of them has bought a taxi. She is fifty-eight and has six sons, all of whom learned to drive from her, in the desert, at night, because it was forbidden. Now she drives grandmothers to the doctor. On the first day her tyres were slashed. On the second, forty grandmothers were standing in the street, and would not get into any other car.",
            &[
                choose("Ride with her", "In the back. She does not allow talking.")
                    .pay(6, 0).does(&[Now(Approval, 4), Mood(Of::Faith, -6), Mood(Of::Civic, 4)]).mark("taxi_ride").told("You rode with the first woman to drive a taxi.").then("sermon", 60, 110),
                choose("Give her new tyres", "Without a photograph.")
                    .does(&[Mood(Of::Civic, 3), Mood(Of::Faith, -2)]).mark("taxi_tyres").told("You had new tyres delivered to her.").then("sermon", 60, 110),
                choose("Ask her to be patient", "Driving is allowed. Taxis are a separate question.")
                    .does(&[Mood(Of::Faith, 4), Mood(Of::Civic, -5)]).mark("taxi_patient").told("You asked her to be patient with the taxi.").then("sermon", 50, 90),
            ]).act(Act::Opening),
        step("sermon", "The Preacher's Mother", "scroll",
            "A famous preacher has called her taxi the beginning of the end of the family. Two million people heard him. His own mother heard him too, and rang the taxi. She had herself driven past his mosque, very slowly, with the window down, during the Friday prayer. He has not preached since. His pupils are gathering, and say that he was humiliated by the government.",
            &[
                choose("Visit the preacher", "And drink tea with his mother.")
                    .pay(12, 0).odds(55, Home, &[], &[Mood(Of::Faith, 6), Loyal(3)], &[Mood(Of::Faith, -5), Loyal(-2)])
                    .told("You visited the preacher and his mother.")
                    .fates(("taxi_mother", "She did the talking, and he poured the tea."), ("taxi_door", "He did not come out of his room, and his pupils had taken note of it.")).then("road", 60, 110),
                choose("Forbid the gatherings", "In the mosque one prays.")
                    .does(&[Mood(Of::Faith, -7), Mood(Of::Security, 4), Unrest(2)]).mark("taxi_gathering").told("You forbade the gatherings of the preacher's pupils.").then("road", 50, 90),
            ]).act(Act::Turn),
        step("road", "The Road to Mecca", "path",
            "She has a new fare: nine widows who wish to make the pilgrimage, without a guardian, since all of their guardians are dead. There is no rule that allows it, and none that has foreseen it. At the checkpoint before the holy city, preacher's pupils stand in the road on one side, and on the other sixty women in sixty cars. The officer in between is one of her six sons. He has rung you.",
            &[
                choose("Let the widows pass", "And write the rule while they are praying.")
                    .odds(50, Home, &[(Did("taxi_mother"), 16, "the preacher's mother is the tenth widow"), (Did("taxi_ride"), 6, "you have sat in that taxi"), (Did("taxi_gathering"), -10, "the pupils have a score to settle")],
                        &[Legit(7), Mood(Of::Civic, 9), Now(Prestige, 5)], &[Mood(Of::Faith, -10), Loyal(-7), Unrest(5)])
                    .told("You let nine widows pass to Mecca without a guardian.")
                    .fates(("taxi_widows", "The pupils stepped aside for the oldest, and then could hardly step back."), ("taxi_stones", "Stones were thrown, and one of them hit the officer.")).then("after", 80, 140),
                choose("Ask the council of scholars", "Tonight. By telephone.")
                    .pay(18, 0).does(&[Mood(Of::Faith, 5), Loyal(3), Mood(Of::Civic, 2), Now(Prestige, -2)]).mark("taxi_council").told("You asked the council of scholars by telephone, at night.").then("after", 80, 140),
                choose("Send everybody home", "Both sides. The road is closed for repairs.")
                    .does(&[Mood(Of::Civic, -7), Now(Prestige, -3), Loyal(3), Mood(Of::Faith, 1)]).mark("taxi_repairs").told("You closed the road for repairs and sent everybody home.").then("after", 70, 120),
            ]).echo(&[
                (Did("taxi_tyres"), "She has your four tyres on the car, and four more in the boot."),
                (Did("taxi_patient"), "You had asked for patience. She has brought it with her, for nine."),
                (Did("taxi_door"), "The preacher himself has not come. Somebody has seen him at a window."),
            ]).act(Act::Climax),
        step("after", "Sixty Cars", "coins",
            "There are sixty taxis now, and they have formed a company. It is called after nobody. They would like a loan, as the bank requires the signature of a male relative, and between them they have one hundred and ninety, who cannot agree. She has worked out what the country saves if two million drivers are no longer needed. It is more than the oil earns in a month.",
            &[
                choose("Abolish the signature", "For loans, for travel, for everything on the bank's list.")
                    .pay(14, 0).does(&[Mood(Of::Civic, 9), For(Income, 9, 1400), Mood(Of::Faith, -8), Loyal(-3)]).told("The signature has been abolished. The bank has a new problem, which is the length of the queue."),
                choose("Sign for them yourself", "You are, in a manner of speaking, a relative of everybody.")
                    .does(&[Now(Cash, -3), Now(Approval, 2), Loyal(1), Mood(Of::Civic, 1), Mood(Of::Faith, -2)]).told("You signed for sixty women. Four thousand have since written to you as a relative."),
            ]).echo(&[
                (Did("taxi_widows"), "The nine widows went, prayed and came back, and have complained only about the hotel."),
                (Did("taxi_stones"), "The sixth son has a scar over his eye, and has asked for the night shift at the checkpoint."),
                (Did("taxi_council"), "The ruling of the council is two lines long. Widows carry it in their handbags."),
                (Did("taxi_repairs"), "The road is still being repaired. Nobody has seen a workman."),
            ]).act(Act::Aftermath),
    ]).grows(&[
        ("sau_women_drive", "You allowed women to drive, and one of them had been able to for forty years."),
    ]),

    chain("deed_classroom", "The Buffalo in Class Two", Nation("PAK"), &[Under(G::Administration, 75)], &[
        step("count", "Present: Six", "graduation",
            "You had the village schools counted. In the registers there are eight thousand schools that nobody can find. In a village in Sindh an inspector did find one. In class one there was straw. In class two there were six buffaloes. The landlord explained that they come regularly. The teacher has been drawing his salary for nine years, and drives a rickshaw in Karachi.",
            &[
                choose("Drive out the buffaloes", "And bring the teacher back in his own rickshaw.")
                    .does(&[Now(Approval, 3), Now(EliteSupport, -5)]).mark("classroom_out").told("You had the buffaloes driven out of class two.").then("girl", 60, 110),
                choose("Rent another building", "The landlord has forty villages, or his cousins do.")
                    .pay(0, 4).does(&[Now(EliteSupport, 3), Mood(Of::Farmers, 2), Legit(-2)]).mark("classroom_rent").told("You rented another building, and left the buffaloes where they were.").then("girl", 60, 110),
                choose("Send soldiers to count the rest", "Eight thousand schools, one signature for each.")
                    .pay(0, 3).does(&[Now(Administration, 2), Mood(Of::Security, 3), Mood(Of::CivilService, -4)]).mark("classroom_soldiers").told("You had soldiers count eight thousand schools.").then("girl", 60, 110),
            ]).act(Act::Opening),
        step("girl", "The Substitute", "book",
            "In the end nobody came from Karachi. A girl of thirteen has been teaching in the meantime. She can read because her brother went to school and talked in his sleep. She has ninety pupils, among them two men with beards. A council of elders has let her know that it is unseemly. She has let the council know that she has a vacancy in the evening class.",
            &[
                choose("Pay her the teacher's salary", "She is doing his work.")
                    .does(&[Mood(Of::Civic, 6), Mood(Of::Faith, -4), Now(Approval, 2)]).mark("classroom_salary").told("You had the girl paid the teacher's salary.").then("fire", 60, 110),
                choose("Send trained women from the city", "In pairs, with a house and a guard.")
                    .pay(0, 7).does(&[Mood(Of::Professionals, 5), Now(EliteSupport, -2)]).mark("classroom_pairs").told("You sent trained teachers to the villages, in pairs.").then("fire", 70, 120),
                choose("Ask the elders to be patient", "A word from above has never done any harm.")
                    .pay(5, 0).does(&[Mood(Of::Faith, 2), Mood(Of::Civic, -3)]).mark("classroom_elders").told("You asked the elders to be patient.").then("fire", 50, 90),
            ]).act(Act::Turn),
        step("fire", "Class Two Is Burning", "fire",
            "The school was set on fire in the night. Nobody was in it but the buffaloes, which made such a noise that the whole village woke up. In the morning ninety pupils were sitting in the ashes, in rows, and the girl was calling the register. The landlord's nephew has been seen with petrol. The landlord is offering you his cousins' support, and a very fine carpet.",
            &[
                choose("Go there, and sit in the third row", "Then arrest the nephew.")
                    .odds(50, Home, &[(Did("classroom_salary"), 10, "she is in the service of the state"), (Did("classroom_soldiers"), 8, "the soldiers know the way"), (Did("classroom_rent"), -10, "you gave in to the landlord once before")],
                        &[Legit(9), Now(Approval, 7), Now(EliteSupport, -6)], &[Now(EliteSupport, -9), Unrest(5), Legit(-3)])
                    .told("You sat down in the third row and had the nephew arrested.")
                    .fates(("classroom_third", "The village testified, one after another, in alphabetical order."), ("classroom_freed", "The nephew was freed on the way to the station, by forty men with torches.")).then("after", 80, 140),
                choose("Take the support, and make a law with it", "Every village a school. Even his.")
                    .does(&[Now(LegislativeSupport, 7), Now(EliteSupport, 3), Legit(-5), Mood(Of::Civic, -3)]).mark("classroom_carpet").told("You accepted the landlord's support and made a law on schools with it.").then("after", 80, 140),
                choose("Bring the girl to safety", "To Islamabad, with her family, tonight.")
                    .pay(0, 2).does(&[Now(Prestige, 4), Mood(Of::Farmers, -4), Mood(Of::Civic, 2)]).mark("classroom_safety").told("You had the girl and her family brought to safety.").then("after", 80, 140),
            ]).echo(&[
                (Did("classroom_out"), "They were the same buffaloes that you had driven out."),
                (Did("classroom_pairs"), "Two teachers from the city are sitting among the pupils, black with soot."),
                (Did("classroom_elders"), "Even the elders have come, and have been given places at the back."),
            ]).act(Act::Climax),
        step("after", "The Register", "scroll",
            "The girl has sent you the school register. There are ninety-six names in it. The last six are those of the buffaloes, with a note: they saved the school, and may stay in the yard. Under remarks she has a question. In the next village there is also a register, also with a salary, also with a rickshaw. How many like her would be needed? Your ministry has done the sum: eight thousand.",
            &[
                choose("Find eight thousand", "Whoever can read teaches. Whoever teaches is paid.")
                    .pay(8, 11).does(&[Mood(Of::Civic, 7), Now(Approval, 5), For(Income, 4, 1800), Mood(Of::CivilService, -4)]).told("Eight thousand were found in one summer. The youngest is twelve, and strict."),
                choose("Give this one a roof", "Of corrugated iron, with a bell.")
                    .does(&[Now(Cash, -1), Now(Approval, 2), Mood(Of::Farmers, 1), Mood(Of::Civic, -2)]).told("The school has a roof and a bell. The buffaloes answer to it."),
            ]).echo(&[
                (Did("classroom_third"), "There is a line under your name: present, on one day."),
                (Did("classroom_freed"), "The landlord's nephew wants to be mayor. Ninety-six people are against it, some of them in advance."),
                (Did("classroom_carpet"), "The carpet lies in the classroom. She has cut it into ninety pieces."),
                (Did("classroom_safety"), "She writes from Islamabad, and dictates the register to her cousin by telephone."),
            ]).act(Act::Aftermath),
    ]).grows(&[("pak_ghost_schools", "You had the village schools staffed, and first of all they had to be found.")]),

    chain("deed_loaf", "The Weight of a Loaf", Nation("EGY"), &[Under(G::Wealth, 9000), Makes(Good::Grain, 1)], &[
        step("grams", "One Hundred and Ten Grams", "grains",
            "Everybody in Cairo knows what a loaf weighs, without scales. Since your reform of the bread the loaf has become lighter, by twenty grams. Your ministry denies it. A baker in Imbaba has put up scales in front of his shop, and next to them one of his grandfather's loaves, made of plaster. People queue there, not to buy, but to weigh. In the evening, he writes the number on the wall.",
            &[
                choose("Give the twenty grams back", "Before somebody thinks of weighing something else.")
                    .pay(0, 9).does(&[Now(Approval, 5), Mood(Of::Labour, 5), Mood(Of::Business, -3)]).mark("loaf_grams").told("You gave the loaf its twenty grams back.").then("flour", 60, 110),
                choose("Take away the scales", "They have not been calibrated.")
                    .does(&[Now(Approval, -5), Mood(Of::Civic, -4), Loyal(2)]).mark("loaf_scales").told("You had the baker's scales taken away.").then("flour", 50, 90),
                choose("Tell them what a loaf costs", "The state still pays for a good part of it. Print it on the paper.")
                    .does(&[Legit(3), Now(Approval, -2), Mood(Of::Business, 3)]).mark("loaf_costs").told("You had the true price of a loaf printed on the paper round it.").then("flour", 60, 110),
            ]).act(Act::Opening),
        step("flour", "Where the Twenty Grams Went", "search",
            "The baker has weighed on. The flour that reaches him is lighter as well. Somewhere between the harbour and the oven, one sack in five disappears. It turns up again as cake in the good quarters, and as fodder in a stable of racehorses. The stable belongs to a general. The general says that his horses eat only oats, and invites the baker to come and look. The baker has made his will.",
            &[
                choose("Go with the baker", "To see the horses.")
                    .pay(9, 0).does(&[Legit(4), Loyal(-4), Mood(Of::Security, -4)]).mark("loaf_horses").told("You went with the baker to look at the horses.").then("queue", 60, 110),
                choose("Put soldiers on the flour lorries", "Ordinary ones, who are hungry as well.")
                    .pay(0, 3).odds(55, Desk, &[], &[Now(Approval, 3), Mood(Of::Security, 2)], &[Now(Approval, -3)])
                    .told("You put soldiers on the flour lorries.")
                    .fates(("loaf_lorries", "For the first time in years, a hundred sacks arrived as a hundred sacks."), ("loaf_sacks", "Now two sacks in five disappear.")).then("queue", 60, 110),
                choose("Import more flour", "One in five of more is more.")
                    .does(&[Now(Cash, -7), Mood(Of::Business, 2), Mood(Of::Farmers, -5)]).mark("loaf_import").told("You imported more flour, and asked no questions.").then("queue", 60, 100),
            ]).act(Act::Turn),
        step("queue", "Bread, Loudly", "megaphone",
            "Wheat has become dearer in the world, and in one night the ovens of six cities went out. In front of the bakeries stand people who are no longer queueing. They are holding up loaves, old ones, like stones. The soldiers have been sent out, and many of them have a mother in one of the queues. The baker of Imbaba has lit his oven with his own furniture. He is still weighing.",
            &[
                choose("Open the army's granaries", "Everything that is in them, tonight.")
                    .odds(55, Circle, &[(Did("loaf_horses"), 10, "the generals have seen that you come in person"), (Did("loaf_lorries"), 12, "the soldiers have learned to deliver a sack"), (Did("loaf_import"), 6, "there is still flour in the harbour")],
                        &[Now(Approval, 8), Legit(6), Unrest(-7), Mood(Of::Security, -3)], &[Loyal(-8), Mood(Of::Security, -7), Unrest(3)])
                    .told("You opened the army's granaries.")
                    .fates(("loaf_granary", "By dawn, there was bread in six cities, and it weighed what it should."), ("loaf_keys", "The keys could not be found until the generals had been asked properly.")).then("after", 80, 140),
                choose("Give everybody a card", "Five loaves a day for each head, and not one for the horses.")
                    .pay(8, 14).does(&[Unrest(-4), Now(Approval, 3), Now(Administration, 2)]).mark("loaf_card").told("You gave everybody a card for five loaves a day.").then("after", 80, 140),
                choose("Send out the armoured cars", "One can queue in an orderly way as well.")
                    .does(&[Unrest(9), Legit(-7), Loyal(5), Now(Approval, -6)]).mark("loaf_cars").told("You sent armoured cars to the bread queues.").then("after", 70, 120),
            ]).echo(&[
                (Did("loaf_grams"), "You had given them the twenty grams back. It is not about the twenty grams any more."),
                (Did("loaf_scales"), "He has borrowed other scales, from a goldsmith."),
                (Did("loaf_costs"), "On the paper round the loaves there is still what they cost you. Somebody has written underneath what they cost others."),
                (Did("loaf_sacks"), "Of the last hundred sacks, thirty-eight have arrived."),
            ]).act(Act::Climax),
        step("after", "The Number on the Wall", "scales",
            "It is quiet, and there is bread. The baker has retired and handed the shop over to his daughter. The wall in Imbaba is full: a year of numbers, in chalk, one for each evening. An economist from the university has photographed it, and says that it foretells every riot by three weeks. The daughter has asked whether the state would like to have the wall, or whether she should paint it.",
            &[
                choose("Put up scales in front of every bakery", "And let the wall go on.")
                    .pay(5, 5).does(&[Legit(6), Mood(Of::Civic, 6), Mood(Of::Labour, 4), Now(Administration, 1), Mood(Of::Business, -6), Now(EliteSupport, -5)]).told("There are nine thousand walls now. Your ministry reads them every evening, before anything else."),
                choose("Buy the wall", "For the museum. The shop will get a new one, smooth.")
                    .does(&[Now(Approval, 1), Mood(Of::Civic, -3)]).told("The wall is in the museum. On the new one somebody has begun with a one."),
            ]).echo(&[
                (Did("loaf_granary"), "The number for that night has a circle round it."),
                (Did("loaf_keys"), "For that night there are three numbers, one for each hour that the generals were looking for the keys."),
                (Did("loaf_card"), "Since the cards came, there has been a second number beside the first: how many dead people eat bread."),
                (Did("loaf_cars"), "For that night there is no number. There is a hole."),
            ]).act(Act::Aftermath),
    ]).grows(&[
        ("egy_loaf", "You promised that the loaf would stay, and people began to weigh it."),
        ("egy_card", "You gave money instead of bread, and people began to weigh what was left."),
    ]),

    chain("deed_lit", "The Street That Stayed Lit", Nation("ZAF"), &[Over(G::Towns, 40), Under(G::Wealth, 9000)], &[
        step("wire", "Zone Six", "lightning",
            "Your plan for the power stations has a timetable, and it says when each quarter will be dark. In Soweto there is a street that never is. A retired electrician, known as Uncle Volt, has connected it, by three wires and a ladder, to the line of a shopping mall. He charges nothing. He has put up a sign: this connection is illegal, please do not touch. It is the best-maintained line in the city.",
            &[
                choose("Cut the wire", "If one street does it, all of them will.")
                    .does(&[Mood(Of::Labour, -6), Mood(Of::Business, 4), Now(Approval, -2)]).mark("lit_cut").told("You had Uncle Volt's wire cut.").then("ladder", 50, 90),
                choose("Offer him a job", "The utility has nine thousand vacancies and no ladder.")
                    .pay(0, 3).odds(55, Desk, &[], &[Mood(Of::Labour, 6), Now(Administration, 1)], &[Now(Approval, -1), Mood(Of::Labour, -2)])
                    .told("You offered Uncle Volt a job at the power utility.")
                    .fates(("lit_job", "He accepted, on condition that he might bring his own ladder."), ("lit_refused", "He came, looked at the wiring, and went home again.")).then("ladder", 60, 110),
                choose("Send the street a bill", "For the mall's electricity. A small one, but a bill.")
                    .does(&[Now(Cash, 2), Mood(Of::Labour, -2)]).mark("lit_bill").told("You sent the lit street a small bill.").then("ladder", 60, 110),
            ]).act(Act::Opening),
        step("ladder", "Sabotage, or Tuesday", "search",
            "A pylon has fallen near a power station. Then another. Somebody had taken out the bolts, one after the other, neatly, and had greased the last. Uncle Volt has looked at it and says that it was done by somebody with a pension. Whoever repairs the pylons is paid by the hour, by a firm that belongs to the deputy chairman. The firm has just ordered new lorries.",
            &[
                choose("Follow the lorries", "From the firm to the pylon and back.")
                    .pay(8, 0).does(&[Now(EliteSupport, -5), Mood(Of::Civic, 5), Legit(2)]).mark("lit_lorries").told("You had the lorries of the repair firm followed.").then("dark", 60, 110),
                choose("Put soldiers under the pylons", "One for each bolt.")
                    .does(&[Now(Cash, -5), Mood(Of::Security, 4), Mood(Of::Business, 2), Mood(Of::Civic, -3)]).mark("lit_soldiers").told("You posted soldiers under the pylons.").then("dark", 60, 110),
            ]).act(Act::Turn),
        step("dark", "The Whole Country, 21:14", "warning",
            "At fourteen minutes past nine it went dark, not by the timetable, and not in one zone, but everywhere, from the Limpopo to the Cape. To start a power station, one needs power. The engineers say that it will take two days, or two weeks if somebody makes a mistake. The hospitals have fuel until morning. In Soweto one street is lit. Uncle Volt had put a generator behind the church, just in case.",
            &[
                choose("Let Uncle Volt and the engineers do it", "Nobody else is to touch a switch. Not even the chairman.")
                    .odds(50, Desk, &[(Did("lit_job"), 14, "he knows every switch by now, and has labelled them"), (Did("lit_lorries"), 10, "the people with the bolts are in custody"), (Did("lit_cut"), -10, "he has not forgotten who cut his wire")],
                        &[Now(Approval, 7), Legit(7), Now(EliteSupport, -4)], &[Now(Approval, -7), Now(Cash, -15), Unrest(5)])
                    .told("You gave the switches to the engineers and to Uncle Volt.")
                    .fates(("lit_dawn", "Province by province the lights came on, and one could hear the cheering move north."), ("lit_weeks", "On the second day somebody made a mistake.")).then("after", 80, 140),
                choose("Buy every generator on the continent", "And fly them in tonight, whatever they cost.")
                    .does(&[Now(Cash, -28), Now(Approval, 3), Mood(Of::Business, 5)]).mark("lit_generators").told("You had generators flown in from all over the continent.").then("after", 80, 140),
                choose("Announce a curfew", "Darkness is a security matter.")
                    .does(&[Unrest(-3), Mood(Of::Security, 5), Mood(Of::Civic, -7), Now(Approval, -4)]).mark("lit_curfew").told("You announced a curfew for a dark country.").then("after", 70, 120),
            ]).echo(&[
                (Did("lit_refused"), "He had told them, when he looked at the wiring. It is in a letter that nobody opened."),
                (Did("lit_bill"), "The street has paid your bill, by the way. It is the only one in the zone that has."),
                (Did("lit_soldiers"), "Your soldiers are still standing under the pylons, with torches."),
            ]).act(Act::Climax),
        step("after", "The Sign", "lightning",
            "Uncle Volt has painted a new sign: this connection is illegal, please copy. On two thousand roofs in Soweto there are solar panels, joined with wires of every colour, and they sell what is left over to the shopping mall. By the law only the utility may sell electricity. The chairman has asked you to enforce it. Uncle Volt has asked you to read it, aloud, in the evening, in the street.",
            &[
                choose("Change the law", "Whoever has a roof may be a power station.")
                    .pay(9, 4).does(&[For(Income, 7, 1400), Mood(Of::Labour, 6), Now(EliteSupport, -5), Mood(Of::Business, 4)]).told("The law has been changed. The utility buys from four hundred thousand roofs, and complains about each of them."),
                choose("Overlook it", "It was dark, and you saw nothing.")
                    .does(&[Now(Approval, 2), Now(Administration, -2)]).told("You overlooked it. From the air, one can see quite well what you have overlooked."),
            ]).echo(&[
                (Did("lit_dawn"), "He has been given a medal. It is earthed."),
                (Did("lit_weeks"), "The country was dark for sixteen days, and the clinics expect to be very full in nine months."),
                (Did("lit_generators"), "The generators stand in a field near Durban. The bill is lit at night."),
                (Did("lit_curfew"), "In the lit street, nobody noticed the curfew. They were playing cards."),
            ]).act(Act::Aftermath),
    ]).grows(&[
        ("zaf_load_shedding", "You promised to put an end to the power cuts, and one street had not waited."),
        ("zaf_big_coal", "You built great power stations, and a man with a ladder had a look at them."),
        ("zaf_sun_plan", "You began to build with the sun, and somebody else had a roof."),
    ]),

    chain("deed_canal", "A Letter from Downstream", Nation("ETH"), &[Under(G::Wealth, 4500)], &[
        step("letter", "Four Thousand Years of Water", "envelope",
            "You want to dam the Blue Nile, and a letter has come from Cairo. It is friendly. It mentions four thousand years, seventy million people, one river, and the air force. Your own engineers are standing in the gorge with a tape measure. An old priest from a monastery upstream has read the letter as well, and has asked: do they know down there that the rain falls here?",
            &[
                choose("Invite them to the source", "Let them see where it rains.")
                    .pay(8, 0).does(&[With("EGY", 6), Now(Prestige, 2), Mood(Of::Security, -3)]).mark("canal_source").told("You invited Cairo to see where the rain falls.").then("bonds", 70, 120),
                choose("Answer with the plans", "Finished ones. With a date.")
                    .does(&[With("EGY", -10), Now(Approval, 5), Mood(Of::Security, 3)]).mark("canal_plans").told("You answered Cairo with the finished plans of the dam.").then("bonds", 70, 120),
                choose("Say that it is a small dam", "It depends what one compares it with.")
                    .odds(50, Abroad, &[], &[With("EGY", 3)], &[With("EGY", -8), Trust("EGY", -8), Now(Prestige, -2)])
                    .told("You wrote to Cairo that it was a small dam.")
                    .fates(("canal_small", "Cairo wrote back that it was reassured, and enclosed a photograph from space."), ("canal_measured", "Cairo wrote back that it had measured it.")).then("bonds", 70, 120),
            ]).act(Act::Opening),
        step("bonds", "The Shoeshine Boy's Share", "coins",
            "No bank in the world will lend for the dam. So you asked the country. Officials have given a month's wages, brides their earrings, and prisoners their tobacco money. A shoeshine boy in Addis Ababa has bought a share for ten birr and has pinned it on his box. Now he asks each customer whether the dam is getting on. The money will last until about half of the height. The finance minister knows it. The boy does not.",
            &[
                choose("Tell the boy", "And everybody else who has a share.")
                    .does(&[Legit(5), Now(Approval, -3), Mood(Of::Civic, 4)]).mark("canal_boy").told("You told everybody with a share how far the money would last.").then("gate", 70, 120),
                choose("Deduct a second month's wages", "Voluntarily, from everybody.")
                    .does(&[Now(Cash, 15), Mood(Of::CivilService, -8), Now(Approval, -3)]).mark("canal_wages").told("You deducted a second month's wages for the dam.").then("gate", 70, 120),
                choose("Build only half of it", "Half a dam holds half a river.")
                    .does(&[Now(Cash, 5), With("EGY", 6), Now(Approval, -4)]).mark("canal_half").told("You decided to build half of the dam.").then("gate", 80, 130),
            ]).act(Act::Turn),
        step("gate", "The First Rain", "drop",
            "The rains have begun, and the gates of the dam are finished. If you close them today, the lake will fill. In Cairo the president has laid a map on the table and invited the cameras. Two aeroplanes have been seen over the gorge, very high up. The old priest has come down to bless the gates. He asks which way they are to be blessed, open or shut.",
            &[
                choose("Fly to Cairo, and close them together", "A third of the gate each year. With their engineers on the wall.")
                    .odds(45, Abroad, &[(Did("canal_source"), 15, "they have stood in the rain with you"), (Did("canal_half"), 10, "it is only half as high as they had feared"), (Did("canal_measured"), -12, "they have measured your word")],
                        &[With("EGY", 18), Trust("EGY", 10), Now(Prestige, 9), For(Income, 7, 1800)], &[With("EGY", -8), Now(Prestige, -5), Now(Approval, -4)])
                    .told("You flew to Cairo to close the gates together.")
                    .fates(("canal_third", "On the wall stood engineers of both countries, and quarrelled about millimetres, like colleagues."), ("canal_airport", "You were received at the airport, and did not get any further.")).then("after", 90, 150),
                choose("Shut them", "It is raining here.")
                    .does(&[With("EGY", -22), Now(Approval, 8), For(Income, 9, 1800), Now(Tension, 4), Now(Readiness, 3)]).mark("canal_shut").told("You shut the gates of the dam.").then("after", 90, 150),
                choose("Leave them open this year", "And talk until the next rain.")
                    .does(&[With("EGY", 7), Now(Approval, -6), Mood(Of::Security, -3), Now(Prestige, 2)]).mark("canal_open").told("You left the gates open for another year.").then("after", 80, 140),
            ]).echo(&[
                (Did("canal_plans"), "The date in the plans that you sent to Cairo is today's."),
                (Did("canal_small"), "The photograph from space that Cairo sent hangs in the site office. The gorge can be seen on it, with a red circle."),
                (Did("canal_boy"), "The shoeshine boy is sitting on the wall, with his box and his share."),
                (Did("canal_wages"), "On the wall stand officials who have paid for it with two months' wages, and want to see something."),
            ]).act(Act::Climax),
        step("after", "The Light in the Village", "lightning",
            "In the shoeshine boy's village a bulb has been hung up. It is the only one, on a pole, and it is on. The whole village sat under it until midnight, and then nobody knew how to switch it off. Sixty million people in the country still have no bulb. Your energy minister could sell the electricity abroad, for hard currency. The boy has asked when he will get his ten birr back.",
            &[
                choose("The villages first", "Poles, wires, and a switch.")
                    .pay(0, 14).does(&[Now(Approval, 7), Mood(Of::Farmers, 9), For(Income, 2, 1800)]).told("The wires have reached nine thousand villages. The boy has been paid out in light."),
                choose("Sell it abroad", "Hard currency also shines.")
                    .does(&[For(Income, 8, 1400), Mood(Of::Farmers, -5)]).told("You sold the electricity abroad. The boy's share has risen to twelve birr."),
            ]).echo(&[
                (Did("canal_third"), "The bulb came from a factory in Alexandria."),
                (Did("canal_airport"), "The gates were shut in the end, by night, without a photograph and without a blessing."),
                (Did("canal_shut"), "A battery of anti-aircraft guns stands beside the pole."),
                (Did("canal_open"), "It is powered by one small turbine. The great ones are waiting for a signature."),
            ]).act(Act::Aftermath),
    ]).grows(&[("eth_nile", "You decided to dam a river that others had been drinking from for four thousand years.")]),

    chain("deed_stone", "A Stone as Big as a Fist", Nation("COD"), &[Under(G::Wealth, 4500)], &[
        step("find", "What Moïse Found", "star",
            "The small diggers are still digging, and one of them, a man called Moïse, has dug up a diamond as big as a fist. For three days he has slept on it. He now has fourteen new cousins, two offers of marriage, and a visit from a colonel. He has walked to Kinshasa with it, in a sock, and is sitting in your anteroom. He would like a receipt.",
            &[
                choose("Give him a receipt", "For one stone. Sold in public, a third for him, a third for his village.")
                    .does(&[Legit(5), Mood(Of::Labour, 7), Mood(Of::Security, -4)]).mark("stone_receipt").told("You gave Moïse a receipt for the stone.").then("village", 60, 110),
                choose("Buy it", "For cash, from the treasury, without questions.")
                    .pay(0, 8).does(&[Mood(Of::Labour, 3), Now(Prestige, 1), Now(EliteSupport, -3)]).mark("stone_bought").told("You bought the stone from Moïse for cash.").then("village", 60, 110),
                choose("Keep it safe for him", "An anteroom is not a safe place.")
                    .does(&[Now(Cash, 14), Mood(Of::Labour, -8), Legit(-5), Loyal(3)]).mark("stone_kept").told("You kept the stone safe for Moïse.").then("village", 50, 90),
            ]).act(Act::Opening),
        step("village", "Forty Thousand Shovels", "gear",
            "Forty thousand people are digging where Moïse dug. A town has sprung up in the forest within three weeks. It has nine bars, four churches, no well and two flags, as a militia holds one bank of the river and the colonel the other. Each collects a tax, on shovels. The teacher from Moïse's village has remained behind with an empty school. Her pupils fit into the narrow shafts so well.",
            &[
                choose("No child below ground", "A meal at school for every one who comes up.")
                    .pay(0, 6).does(&[Now(Approval, 4), Mood(Of::Civic, 6), Legit(2), Mood(Of::Labour, -3)]).mark("stone_meal").told("You offered a meal at school to every child that came up.").then("river", 60, 110),
                choose("Pay the colonel's soldiers", "With their wages of the last nineteen months.")
                    .pay(0, 9).odds(50, Force, &[], &[Mood(Of::Security, 7), Unrest(-3)], &[Mood(Of::Security, 2), Unrest(2)])
                    .told("You sent the colonel's soldiers nineteen months of wages.")
                    .fates(("stone_paid", "They were paid by hand, one by one, and stopped taxing shovels."), ("stone_colonel", "The colonel was very grateful, and has bought a hotel.")).then("river", 60, 110),
                choose("Fence it off", "For a company with helmets.")
                    .does(&[For(Income, 6, 1400), Mood(Of::Labour, -8), Unrest(3)]).mark("stone_fence").told("You had the place fenced off for a company with helmets.").then("river", 60, 100),
            ]).act(Act::Turn),
        step("river", "Two Banks", "crosshair",
            "The militia and the colonel will fight for the crossing at dawn. Between them lie forty thousand people with shovels, and one river. Moïse has rowed out into the middle and dropped anchor. He is sitting there, with the teacher, a drum and the parish priest, and has let both banks know that he has something to say to them. It is about a stone. A radio station is broadcasting it.",
            &[
                choose("Get into a boat as well", "The aeroplane leaves at four.")
                    .odds(45, Home, &[(Did("stone_receipt"), 16, "he has your receipt with him"), (Did("stone_paid"), 12, "the soldiers have been paid"), (Did("stone_kept"), -18, "the whole river knows who has the stone"), (Did("stone_meal"), 6, "the children are out of the shafts")],
                        &[Legit(11), Unrest(-9), Now(Prestige, 5)], &[Legit(-7), Unrest(7), Now(Prestige, -4)])
                    .told("You got into a boat in the middle of the river.")
                    .fates(("stone_boat", "By evening both banks had rowed out, and it was rather crowded."), ("stone_shot", "The first shot hit the drum.")).then("after", 80, 140),
                choose("Send the blue helmets between them", "They have boats, and orders to be impartial.")
                    .pay(12, 0).does(&[Unrest(-4), Now(Prestige, -1), Mood(Of::Security, -5), Legit(1)]).mark("stone_helmets").told("You asked the blue helmets to stand between the two banks.").then("after", 80, 140),
                choose("Back the colonel", "He is at least your colonel.")
                    .does(&[Mood(Of::Security, 6), Loyal(5), Unrest(8), Infamy(3), Legit(-6)]).mark("stone_backed").told("You backed the colonel at the crossing.").then("after", 70, 120),
            ]).echo(&[
                (Did("stone_bought"), "With the money that you paid him, he bought the boat."),
                (Did("stone_colonel"), "The colonel is following it on the radio of his hotel."),
                (Did("stone_fence"), "The company with helmets has flown its people out. The fence has been sold by the metre."),
            ]).act(Act::Climax),
        step("after", "What a Stone Is Worth", "scales",
            "The stone has been cut, in Antwerp, into nine smaller ones, and an actress wore the largest to a ceremony. Moïse has seen the photograph. He would like to know what it cost, so that he can explain it in the village. The figure is forty times what was said in your anteroom. He is not angry. He asks how one learns to cut a stone, and whether it can be learned here.",
            &[
                choose("It can, from the autumn", "A school for cutters, in his village. No raw stone leaves without a stamp.")
                    .pay(6, 10).does(&[For(Income, 10, 1800), Mood(Of::Labour, 7), Mood(Of::Business, -4), Legit(3)]).told("The school has twenty benches. The first stone that was cut here has a flaw, and is not for sale."),
                choose("Tell him the figure", "He asked for nothing else.")
                    .does(&[Legit(2), Mood(Of::Labour, -3)]).told("You told Moïse the figure. He has painted it on the wall of the school."),
            ]).echo(&[
                (Did("stone_boat"), "The boat lies on the bank, upside down, and court is held under it on Thursdays."),
                (Did("stone_shot"), "He asks it from a hospital bed. The teacher speaks for him when he is tired."),
                (Did("stone_helmets"), "The blue helmets are still between the banks. They have planted tomatoes."),
                (Did("stone_backed"), "The colonel wears a stone on his finger. The forest town has only one flag now, and half of its people."),
            ]).act(Act::Aftermath),
    ]).grows(&[
        ("cod_diggers", "You gave licences to the small diggers, and one of them was lucky."),
        ("cod_concessions", "You opened the mines to foreign firms, and somebody was still digging beside them."),
    ]),
];
