//! What the policies of countries in South, Central and East Asia set off.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("deed_village", "The Village That Went to the City", Nation("CHN"), &[Under(G::Towns, 70)], &[
        step("thumbs", "Three Hundred Thumbs", "users",
            "Whatever the register says, a village in Sichuan has moved to Shenzhen, all of it, three hundred people, into one street. They have brought the name of the village, its opera and its ancestors, in boxes. Now they ask for a school there. The petition carries three hundred red thumbprints. The city replies that on its papers the village is still in Sichuan.",
            &[
                choose("Open the city's schools to them", "A child is where it is, not where it is written.")
                    .pay(0, 9).does(&[Mood(Of::Labour, 8), Loyal(-3), Now(Approval, 3), Mood(Of::CivilService, -3)]).mark("village_school").told("You opened the city's schools to the village from Sichuan.").then("newyear", 70, 120),
                choose("Let them run a school of their own", "In the street, at their own expense.")
                    .does(&[Mood(Of::Labour, 3), Mood(Of::Civic, 3), Mood(Of::Professionals, -3)]).mark("village_street").told("You let the village run a school in its street.").then("newyear", 60, 110),
                choose("Send them home", "Order in the register is order in the realm.")
                    .does(&[Mood(Of::Labour, -8), Loyal(4), Unrest(3)]).mark("village_home").told("You had the village sent home to Sichuan.").then("newyear", 50, 90),
            ]).act(Act::Opening),
        step("newyear", "Nobody Gets on the Train", "path",
            "At New Year two hundred million people go home. This year, a third of them have bought no ticket. In four hundred streets like that one, they are staying where they work, and have hung up the lanterns there. In the villages the old people have laid the table and are waiting. The factories are delighted. The provincial secretaries report empty fields and very quiet evenings.",
            &[
                choose("Send the old people to the cities", "Free trains, in the other direction.")
                    .pay(0, 6).does(&[Now(Approval, 5), Mood(Of::Labour, 4), Mood(Of::Business, -5)]).mark("village_trains").told("You sent the old people to the cities for New Year, by free train.").then("street", 60, 110),
                choose("Build workshops in the villages", "Let the work go home for New Year.")
                    .pay(0, 12).does(&[Mood(Of::Farmers, 7), For(Income, 4, 1400)]).mark("village_workshops").told("You began to build workshops in the villages.").then("street", 80, 130),
                choose("Praise the diligence of the workers", "On the evening news.")
                    .does(&[Mood(Of::Business, 4), Mood(Of::Labour, -4)]).mark("village_praised").told("You praised the diligence of those who stayed.").then("street", 50, 90),
            ]).act(Act::Turn),
        step("street", "The Street Has Elected Somebody", "warning",
            "The street in Shenzhen is to be pulled down for a tower. Its people have locked arms, and have done something else as well: they have held an election, with a biscuit tin. The winner is a cook. She is standing on a crate in front of the excavators and is asking for you by name. Behind her there are forty thousand people from four hundred streets, and all of them have brought a tin.",
            &[
                choose("Receive the cook", "In Beijing, with the biscuit tin.")
                    .odds(45, Home, &[(Did("village_school"), 14, "her children go to the city's school"), (Did("village_trains"), 8, "her mother came on your train"), (Did("village_home"), -14, "you have already sent her home once")],
                        &[Legit(9), Unrest(-6), Loyal(-3), Mood(Of::Labour, 6)], &[Loyal(-9), Legit(-4), Unrest(4)])
                    .told("You received the cook with the biscuit tin.")
                    .fates(("village_cook", "She stayed for two hours, and corrected a figure in your five-year plan."), ("village_tin", "Before she had left, four thousand other streets had elected somebody.")).then("after", 80, 140),
                choose("Move the tower", "Quietly, by two hundred metres. No word about tins.")
                    .does(&[Unrest(-3), Mood(Of::Business, -6), Loyal(1)]).mark("village_tower").told("You had the tower moved by two hundred metres.").then("after", 80, 140),
                choose("Clear the street", "There is no such street on the plan.")
                    .does(&[Unrest(7), Mood(Of::Labour, -11), Loyal(6), Now(Prestige, -5)]).mark("village_cleared").told("You had the street cleared.").then("after", 70, 120),
            ]).echo(&[
                (Did("village_home"), "You had them sent home to Sichuan. They came back by the next train."),
                (Did("village_street"), "The children of the street school stand in the second row, in order of height."),
                (Did("village_workshops"), "Some have received a letter from home that there is work there, and are holding it up."),
                (Did("village_praised"), "On the crate, the cook quotes your praise of their diligence, word for word."),
            ]).act(Act::Climax),
        step("after", "Where Are You From?", "scroll",
            "The great census has begun, and there is one box that people do not know how to fill in: where are you from? Of the people from the street, two hundred have written Shenzhen, sixty the name of the village, and the cook has written both and drawn a second box round them. The office asks you what is valid. It concerns, it adds, about two hundred million boxes.",
            &[
                choose("Both are valid", "Print a second box.")
                    .pay(12, 8).does(&[Mood(Of::Labour, 9), Legit(5), Loyal(-3), For(Income, 4, 1400), Mood(Of::CivilService, -6), Now(Administration, -2)]).told("The form has two boxes now. It is the most copied form in the country."),
                choose("Only the first", "One person, one box.")
                    .does(&[Loyal(4), Mood(Of::Labour, -5)]).told("There is one box. Two hundred million people have written over the edge of it."),
            ]).echo(&[
                (Did("village_cook"), "The cook has corrected your five-year plan in nine further places, by post."),
                (Did("village_tin"), "Biscuits are sold only in paper in the south these days."),
                (Did("village_tower"), "From the tower you look down into the street, and at dinner time every window up there is open."),
                (Did("village_cleared"), "Where the street was there is a tower. The lift stops, for no reason that anybody can find, between two floors."),
            ]).act(Act::Aftermath),
    ]).grows(&[
        ("chn_household", "You kept the register that says where people may live, and a village moved all the same."),
        ("chn_movers", "You gave rights to the people who had left their villages to work."),
    ]).under(PARTY),

    chain("deed_pupil", "The Last Pupil", Nation("JPN"), &[Over(G::Wealth, 9000), Over(G::Towns, 60)], &[
        step("bell", "One Desk", "graduation",
            "Your government has kept open a school in the mountains with room for four hundred pupils. It has one. She is eleven, and is at once the best in her class, the class president and the football team. Each morning the headmaster rings the bell for her. The ministry has worked out what she costs in a year, and has put a small question mark in the margin.",
            &[
                choose("Keep it open for her", "Until she has finished. A bell needs somebody to ring for.")
                    .pay(0, 4).does(&[Now(Approval, 4), Mood(Of::Farmers, 5), Mood(Of::CivilService, -3)]).mark("pupil_bell").told("You kept a school open for one pupil.").then("families", 70, 120),
                choose("Send a taxi", "Every morning, ninety minutes, to a school with a football team.")
                    .does(&[Now(Cash, 2), Mood(Of::Farmers, -4)]).mark("pupil_taxi").told("You closed the school and sent a taxi for the last pupil.").then("families", 60, 110),
                choose("Look for a second pupil", "Offer empty houses in the village to families from Tokyo, for nothing.")
                    .pay(5, 3).odds(50, Desk, &[], &[Mood(Of::Farmers, 6), Now(Approval, 2)], &[Mood(Of::Farmers, -2)])
                    .told("You offered the empty houses of the village to families from Tokyo.")
                    .fates(("pupil_second", "A family with three children came, and a second bell was bought."), ("pupil_weekend", "Eight families came for a weekend and took very good photographs.")).then("families", 70, 120),
            ]).act(Act::Opening),
        step("families", "Seven Hundred and Twelve Villages", "map",
            "Your officials have drawn a map of every village that will be empty in twenty years. There are seven hundred and twelve. It was secret until noon. In the afternoon, people began to ring their local offices, very politely, to ask whether their village was in the colour red or in the colour pink, and what pink means, and whether it was still worth repairing the roof.",
            &[
                choose("Publish it, with the meaning of pink", "People have a right to know about their roofs.")
                    .does(&[Legit(4), Mood(Of::Farmers, -6), Now(Approval, -2)]).mark("pupil_pink").told("You published the map of the villages that will be empty.").then("snow", 60, 110),
                choose("Deny the map", "It was a draft, of something else.")
                    .does(&[Legit(-5), Mood(Of::Farmers, 2)]).mark("pupil_draft").told("You called the map a draft of something else.").then("snow", 60, 100),
            ]).act(Act::Turn),
        step("snow", "Four Metres of Snow", "mountains",
            "Four metres of snow have fallen in one night, and two hundred of these villages are cut off. Their inhabitants are eighty on average. They have rice, tea and one another, and nobody has complained. The Self-Defence Forces could bring all of them out within two days. They would not go back. In the village with the school a light is on, and each quarter of an hour somebody rings the bell, so that the others can find their way.",
            &[
                choose("Clear the roads", "Two hundred roads, for four thousand people. By hand, where need be.")
                    .pay(0, 9).odds(55, Desk, &[(Did("pupil_bell"), 10, "in the school there is somebody who knows every house"), (Did("pupil_second"), 8, "there are young arms in the village"), (Did("pupil_draft"), -8, "the crews have only your draft to go by")],
                        &[Now(Approval, 7), Legit(6), Mood(Of::Farmers, 8)], &[Now(Approval, -5), Legit(-4)])
                    .told("You had two hundred roads cleared of snow.")
                    .fates(("pupil_roads", "The last road was open on the ninth day, and at its end there was tea."), ("pupil_late", "On the ninth day they reached the last village, and it was quiet there.")).then("after", 80, 140),
                choose("Bring them out", "Helicopters, blankets, a gymnasium in the valley.")
                    .does(&[Mood(Of::Security, 4), Mood(Of::Farmers, -8), Now(Approval, 2), Now(Cash, -5)]).mark("pupil_out").told("You had the villages brought out by helicopter.").then("after", 80, 140),
            ]).echo(&[
                (Did("pupil_taxi"), "It is the driver of the taxi who is ringing the bell. He stayed the night because of the snow."),
                (Did("pupil_weekend"), "Some of the eight families are ringing from Tokyo, to ask after a house they saw for one weekend."),
                (Did("pupil_pink"), "All two hundred are red on your map."),
            ]).act(Act::Climax),
        step("after", "Graduation", "medal",
            "The girl who was the last pupil has finished school. The ceremony was held in a gymnasium with room for four hundred. She gave the speech for the class, received the prize, and thanked her fellow pupils. Her essay lies before you, as the rules require of a prize. Its title is: what I would do with an empty country. It is nineteen pages long, and has a budget.",
            &[
                choose("Do what is on page four", "Give the villages to anybody who will ring the bell for ten years.")
                    .pay(8, 8).does(&[Mood(Of::Farmers, 8), Now(Approval, 4), For(Income, 4, 1800)]).told("Three hundred villages have been given away. In some of them, nobody speaks the language yet, and everybody speaks to the hens."),
                choose("Give her the prize", "And a scholarship, in Tokyo.")
                    .does(&[Now(Approval, 2), Mood(Of::Farmers, -4)]).told("She has gone to Tokyo on a scholarship. The headmaster rang the bell once more, and hung up the rope."),
            ]).echo(&[
                (Did("pupil_roads"), "The people from the end of the last road came down for it, and brought tea."),
                (Did("pupil_late"), "Two chairs were left free, for the people from the end of the last road."),
                (Did("pupil_out"), "Many of the guests live in the valley now, in the gymnasium's annexe, and had only to cross the yard."),
            ]).act(Act::Aftermath),
    ]).grows(&[("social_contract", "You promised that nobody's place would simply vanish, and one place was a school in the mountains."), ("jpn_empty_villages", "You promised that the villages would live, and one of them had a school.")]),

    chain("deed_dead", "The Man Who Was Dead", Nation("IND"), &[Under(G::Administration, 75)], &[
        step("office", "Please Prove That You Are Alive", "book",
            "The offices have put the register of citizens in order, and have found a farmer in Karnataka to be dead. He has come to the office to object. The clerk was polite. A dead man cannot lodge an objection, but his heir may, and the heir is a cousin, who has been farming the dead man's field since the funeral. The farmer has asked for a receipt. It is made out to the late.",
            &[
                choose("Bring him back to life", "By your own signature, today.")
                    .pay(4, 0).does(&[Now(Approval, 4), Mood(Of::CivilService, -4)]).mark("dead_signed").told("You brought a farmer back to life by signature.").then("party", 60, 110),
                choose("Let the register correct itself", "There is a procedure. It has nineteen steps.")
                    .does(&[Mood(Of::CivilService, 3), Now(Approval, -3)]).mark("dead_steps").told("You left the dead farmer to a procedure of nineteen steps.").then("party", 60, 110),
                choose("Ask how many others are dead", "There may be a pattern.")
                    .pay(6, 0).does(&[Now(Administration, 2), Mood(Of::Farmers, 3), Mood(Of::CivilService, -4)]).mark("dead_count").told("You asked how many others the register had buried.").then("party", 60, 110),
            ]).act(Act::Opening),
        step("party", "The Party of the Dead", "megaphone",
            "He is not alone. Forty thousand of the dead have met on a cricket ground in Mysore. They have founded a party. They sign with the word late, and demand their funeral costs back. They cannot be arrested, their lawyer points out, because the police have no form for it. On Sunday they will nominate candidates.",
            &[
                choose("Send the clerks to the cricket ground", "With stamps. Everybody who can shout is alive.")
                    .pay(0, 5).does(&[Now(Approval, 5), Now(Administration, 1), Mood(Of::Farmers, 5), Mood(Of::CivilService, -6), Now(EliteSupport, -4)]).mark("dead_stamps").told("You sent clerks with stamps to the cricket ground.").then("field", 60, 110),
                choose("Warn against impostors", "Some of them may really be dead.")
                    .does(&[Mood(Of::Civic, -5), Now(EliteSupport, 3)]).mark("dead_impostors").told("You warned the country against impostors among the dead.").then("field", 50, 90),
            ]).act(Act::Turn),
        step("field", "Who Killed Them?", "search",
            "There is a pattern. The dead all owned land, and the land all lies where a motorway is planned. In each district the same three signatures killed them, at a price: a buffalo for an uncle, a motorcycle for a widow. The three have a patron in your own coalition, and without his forty seats you have no majority. He sends you a wreath, with your name on the ribbon. A misprint, he says.",
            &[
                choose("Put the three on trial, and the patron", "Majorities can be resurrected too.")
                    .odds(50, Desk, &[(Did("dead_count"), 14, "you began to count months ago"), (Did("dead_stamps"), 8, "forty thousand witnesses are officially alive"), (Did("dead_steps"), -10, "the files are still at step nine")],
                        &[Legit(10), Now(Approval, 5), Now(LegislativeSupport, -5)], &[Now(LegislativeSupport, -11), Legit(-4)])
                    .told("You had the three signatures and their patron put on trial.")
                    .fates(("dead_trial", "The first witness was sworn in as the late, and brought the house down."), ("dead_seats", "The patron's forty seats crossed the floor before the first witness had been called.")).then("after", 80, 140),
                choose("Only the three", "And send the wreath back.")
                    .does(&[Legit(2), Mood(Of::Farmers, 2), Mood(Of::Civic, -4), Now(LegislativeSupport, 2)]).mark("dead_three").told("You had only the three signatures put on trial.").then("after", 70, 120),
                choose("Move the motorway", "Nobody will need the land, and nobody will need to die.")
                    .does(&[Mood(Of::Farmers, 9), Mood(Of::Business, -8), For(Income, -4, 900)]).mark("dead_road").told("You had the motorway moved away from the land of the dead.").then("after", 80, 140),
            ]).echo(&[
                (Did("dead_signed"), "The farmer whom you revived has died again in the meantime, according to the register."),
                (Did("dead_impostors"), "The impostors have asked you for an apology, in writing, to their graves."),
            ]).act(Act::Climax),
        step("after", "A Birthday", "heart",
            "The farmer is alive, in ink, and has been given back his field. He has invited you to his birthday. By the register he is one year old. The cousin will be there as well, since there is only the one well. The party of the dead has won nine seats, and offers to support you on one condition: every citizen shall have the right to see what the state has written down about them.",
            &[
                choose("Accept the condition", "A window in every office, and a pencil on a string.")
                    .pay(10, 5).does(&[Legit(6), Mood(Of::Civic, 8), Mood(Of::CivilService, -6)]).told("There is a pencil on a string in every office. Nine million corrections came in during the first month."),
                choose("Send a birthday cake", "With one candle.")
                    .does(&[Now(Approval, 2), Mood(Of::Civic, -3)]).told("You sent a cake with one candle. The party of the dead sits with the opposition, and rises whenever you speak."),
            ]).echo(&[
                (Did("dead_trial"), "The patron is in prison, where he is registered twice."),
                (Did("dead_seats"), "The patron is a minister in the other camp now, and sends wreaths there."),
                (Did("dead_three"), "The patron has sent his congratulations, and a buffalo."),
                (Did("dead_road"), "The motorway makes a great curve here, and the bus drivers call it the cemetery bend."),
            ]).act(Act::Aftermath),
    ]).grows(&[("civil_service", "You had the offices of the state put in order, and somebody was crossed out."), ("ind_identity", "You gave everybody a number, and some people did not get one.")]).under(VOTE),

    chain("deed_elephants", "The Elephants Are Out of Work", Nation("MMR"), &[Under(G::Wealth, 4500)], &[
        step("idle", "Two Thousand Nine Hundred Elephants", "heart",
            "You have protected the teak forest, and nobody had thought about the elephants. Two thousand nine hundred of them used to pull logs for the state. They have ranks, files and a right to a pension from the age of sixty. Now they stand in the clearings, grow fat, and quarrel. Each has a keeper, who has grown up with it. A dozen of them have already gone for a walk through a market.",
            &[
                choose("Keep them on the payroll", "They were promised a pension.")
                    .pay(0, 5).does(&[Mood(Of::Labour, 5), Mood(Of::CivilService, 2), Mood(Of::Business, -3)]).mark("elephants_paid").told("You kept 2,900 elephants on the payroll.").then("market", 70, 120),
                choose("Let them carry visitors", "A saddle, a parasol, a dollar.")
                    .does(&[For(Income, 4, 900), Mood(Of::Labour, -2)]).mark("elephants_parasol").told("You put the elephants to work with parasols.").then("market", 70, 120),
                choose("Set them free", "The forest is protected. So are they.")
                    .does(&[Mood(Of::Farmers, -5), Now(Prestige, 3)]).mark("elephants_free").told("You had the elephants of the state set free.").then("market", 60, 110),
            ]).act(Act::Opening),
        step("market", "A Buyer for Teak", "coins",
            "In the forest, chainsaws can be heard at night, and in the morning there are lorries at the northern border. A colonel holds the road, and a rebel commander holds the bridge. They have been at war for thirty years, and share the toll. A keeper has followed the tracks with his elephant and drawn a map. He wants nothing for it. He only wants his work back, he says, or else his forest.",
            &[
                choose("Make the keepers forest guards", "On elephants. Nobody drives past an elephant.")
                    .pay(0, 5).does(&[Mood(Of::Labour, 6), Mood(Of::Security, -4)]).mark("elephants_guards").told("You made the keepers forest guards, on elephants.").then("bridge", 70, 120),
                choose("Ask the colonel for a share", "If there must be a toll.")
                    .does(&[Now(Cash, 7), Mood(Of::Security, 4), Legit(-4)]).mark("elephants_toll").told("You asked the colonel for a share of the toll.").then("bridge", 60, 100),
            ]).act(Act::Turn),
        step("bridge", "On the Bridge", "crosshair",
            "Forty lorries of teak are standing before the bridge, and on the bridge there is an elephant. She is fifty-nine and has a few months to go to her pension. Her keeper sits on her neck and will not move. On one side the colonel's men are aiming at him, on the other the rebels'. Both have radioed you to ask who gave the order. Nobody did. The river is high, and the bridge is of wood.",
            &[
                choose("Say that it was you", "Then both of them will have to deal with you.")
                    .odds(50, Force, &[(Did("elephants_guards"), 14, "he wears your badge"), (Did("elephants_paid"), 6, "she is in the service of the state"), (Did("elephants_toll"), -14, "the colonel knows what you were paid")],
                        &[Legit(8), Loyal(4), Now(Prestige, 6), Mood(Of::Security, -4)], &[Loyal(-7), Unrest(5), Mood(Of::Security, -6)])
                    .told("You said that the elephant on the bridge was there on your orders.")
                    .fates(("elephants_turned", "One after another, the lorries turned round, which took until evening."), ("elephants_fell", "Somebody fired, and the bridge gave way under four tonnes of loyalty.")).then("after", 80, 140),
                choose("Invite the colonel and the rebel onto the bridge", "To talk. They know each other's price list.")
                    .pay(16, 0).does(&[Unrest(-7), Mood(Of::Security, -4), Legit(3), Loyal(-2)]).mark("elephants_talks").told("You had the colonel and the rebel meet on the bridge.").then("after", 80, 140),
                choose("Let the lorries through", "It is only an elephant.")
                    .does(&[Now(Cash, 12), Mood(Of::Security, 6), Mood(Of::Labour, -7), Legit(-6)]).mark("elephants_through").told("You let the lorries through.").then("after", 70, 120),
            ]).echo(&[
                (Did("elephants_parasol"), "She is still wearing the parasol."),
                (Did("elephants_free"), "She had been set free months ago, and had come back to work by herself."),
            ]).act(Act::Climax),
        step("after", "Retirement", "smiley",
            "She has turned sixty, or would have. By the regulations, a state elephant receives a certificate, a bath and a basket of sugar cane on that day. The keeper has asked whether you would like to sign the certificate. He has also asked who is to look after the forest in the next sixty years, because teak takes that long, and governments here have not taken as long so far.",
            &[
                choose("Sign, and plant", "One teak tree for every one that was sold, each with a keeper's name.")
                    .pay(5, 7).does(&[Mood(Of::Labour, 6), Now(Prestige, 4), Legit(3), Mood(Of::Business, -4)]).told("Forty thousand seedlings have been planted, each with a name. They reach the elephants to the knee."),
                choose("Sign", "Sixty years are a long time.")
                    .does(&[Now(Influence, 4), Mood(Of::Farmers, -2)]).told("You signed the certificate. It hangs in a hut beside a photograph of a bridge."),
            ]).echo(&[
                (Did("elephants_turned"), "She ate the sugar cane, the basket and one corner of the certificate."),
                (Did("elephants_fell"), "The certificate was laid on the bank, beside the new bridge. It bears her name."),
                (Did("elephants_talks"), "The colonel and the rebel both came to the bath, unarmed and rather wet."),
                (Did("elephants_through"), "The hills behind the hut are bare now, and one can see a long way."),
            ]).act(Act::Aftermath),
    ]).grows(&[("mmr_forest", "You protected the teak forest, and 2,900 employees of the state had nothing left to pull.")]),

    chain("deed_grandmother", "The Grandmother's Batteries", Nation("PRK"), &[No(&Lives(Statute::FreePress)), Under(G::Wealth, 4500)], &[
        step("stall", "What She Sells under the Cabbage", "coins",
            "You allowed old women to sell vegetables. One of them, in Chongjin, sells cabbage, and under the cabbage batteries, and with every third battery a sentence. She says the price of rice in the next province. She says which train is running. It is always right. Your security ministry has listened for a month. It reports that half of the city now sets its day by an old woman.",
            &[
                choose("Leave her alone", "She has made no mistake yet.")
                    .does(&[Now(Approval, 2), Mood(Of::Security, -3)]).mark("grandmother_left").told("You left the grandmother with the batteries alone.").then("price", 60, 110),
                choose("Buy a battery", "And let the ministry of railways hear the sentence too.")
                    .does(&[Now(Administration, 1), Loyal(-2)]).mark("grandmother_bought").told("You had a battery bought from the grandmother every day.").then("price", 60, 110),
                choose("Confiscate the cabbage", "Vegetables were allowed. Sentences were not.")
                    .does(&[Loyal(4), Now(Approval, -4)]).mark("grandmother_cabbage").told("You had the grandmother's cabbage confiscated.").then("price", 50, 90),
            ]).act(Act::Opening),
        step("price", "The Son-in-Law", "users",
            "Her son-in-law is an officer of the very ministry that listens to her. He buys no batteries. He brings them, by the crate, from across the river, in a car of the ministry. He is not the only one. According to a report that nobody wanted to sign, the markets feed two thirds of the country, and the other third supervises them and takes its share in cigarettes.",
            &[
                choose("Tax the market", "One stall, one fee, one receipt. No cigarettes.")
                    .does(&[Now(Cash, 9), Mood(Of::Security, -5), Now(Administration, 1)]).mark("grandmother_fee").told("You had fees and receipts introduced at the markets.").then("closing", 60, 110),
                choose("Transfer the son-in-law", "To a province without a river.")
                    .does(&[Loyal(3), Mood(Of::Security, -2)]).mark("grandmother_son").told("You transferred the son-in-law to a province without a river.").then("closing", 60, 100),
            ]).act(Act::Turn),
        step("closing", "Closing Time in Chongjin", "warning",
            "The generals have had the market closed, on their own authority, for hygiene. The grandmother came all the same. She sat down before the locked gate, and by noon nine thousand women were sitting there. They are not shouting. They have unpacked their knitting. The soldiers facing them are nineteen years old, and many have had no breakfast. An officer reports that some have recognised their mothers.",
            &[
                choose("Open the gate", "And ask the generals about the hygiene of their cars.")
                    .odds(50, Circle, &[(Did("grandmother_fee"), 12, "the markets pay for the army's rice"), (Did("grandmother_left"), 6, "the women know that you let her be"), (Did("grandmother_cabbage"), -10, "you took her cabbage yourself")],
                        &[Legit(9), Now(Approval, 7), Unrest(-4), Mood(Of::Security, -4)], &[Loyal(-10), Mood(Of::Security, -6)])
                    .told("You had the gate of the market opened.")
                    .fates(("grandmother_gate", "The soldiers opened it, and were given soup."), ("grandmother_generals", "The gate was opened. In the evening the generals asked for an audience, all of them.")).then("after", 80, 140),
                choose("Give each woman a rice card", "And let the gate stay shut.")
                    .pay(0, 15).does(&[Now(Approval, 3), Loyal(3), For(Income, -3, 700)]).mark("grandmother_rice").told("You had rice cards given out in front of the locked gate.").then("after", 80, 140),
                choose("Have the square cleared", "Before the knitting is finished.")
                    .does(&[Loyal(7), Unrest(8), Now(Approval, -9), Now(Prestige, -4)]).mark("grandmother_square").told("You had the square before the market cleared.").then("after", 70, 120),
            ]).echo(&[
                (Did("grandmother_bought"), "Your buyer is sitting there too, with today's battery."),
                (Did("grandmother_son"), "The son-in-law has come back from his province without a river, on foot, and is sitting beside her."),
            ]).act(Act::Climax),
        step("after", "The Sentence with the Third Battery", "star",
            "The grandmother has had a sentence sent to you, with a battery. It says that in the autumn the rice will not be enough in two provinces, and which two. Your own statistics report a record harvest in both. She has been right for three years. Your statistics have been right as well, on one occasion, by mistake.",
            &[
                choose("Believe her", "Send grain now, and ask the markets for their figures from now on.")
                    .pay(4, 8).does(&[Now(Approval, 6), Legit(5), Now(Administration, 2), Loyal(-4)]).told("The grain arrived before the hunger did. The ministry of statistics buys cabbage now, every morning."),
                choose("Believe the record harvest", "It has already been in the newspaper.")
                    .does(&[Loyal(4), Now(Approval, -5)]).told("You believed the record harvest. In the autumn she had two provinces' worth of customers fewer."),
            ]).echo(&[
                (Did("grandmother_gate"), "The gate has stood open since that day. Nobody can find the key, and nobody is looking for it."),
                (Did("grandmother_generals"), "Three generals have retired since the audience, and one of them sells radios."),
                (Did("grandmother_rice"), "Rice cards are the currency in the alleys behind the market. The rate is posted on the gate."),
                (Did("grandmother_square"), "In the square, somebody leaves a ball of wool every morning."),
            ]).act(Act::Aftermath),
    ]).grows(&[("prk_grandmothers", "You allowed old women to sell what they could carry.")]).under(CLOSED),

    chain("deed_ten", "Ten O'Clock at Night", Nation("KOR"), &[Over(G::Towns, 60), Over(G::Wealth, 8000)], &[
        step("lamp", "The Blackout Curtains of Daechi", "clock",
            "In Seoul the cram schools have been told what you think about sleep. In the quarter of Daechi they have replied with curtains. After ten at night the windows are dark, and behind them ten thousand children are doing differential equations by torchlight. Citizens may report them for a reward. The most successful informer is a pensioner. He has earned enough from it to pay for his grandson's cram school.",
            &[
                choose("Raise the reward", "Sleep is a national resource.")
                    .pay(0, 2).does(&[Mood(Of::Professionals, -5), Now(Approval, 1)]).mark("ten_reward").told("You raised the reward for reporting cram schools.").then("roof", 60, 110),
                choose("Take the hardest questions out of the exam", "What nobody asks, nobody needs to cram.")
                    .does(&[Mood(Of::Professionals, 3), Now(EliteSupport, -5)]).mark("ten_questions").told("You had the hardest questions taken out of the exam.").then("roof", 70, 120),
                choose("Visit a class at midnight", "Bring a torch. And milk.")
                    .pay(7, 0).does(&[Now(Approval, 4), Mood(Of::Professionals, 2), Mood(Of::Business, -3), Now(EliteSupport, -3)]).mark("ten_milk").told("You visited a cram school at midnight, with milk.").then("roof", 60, 110),
            ]).act(Act::Opening),
        step("roof", "A Letter from the Second Best", "envelope",
            "A girl of seventeen has written an open letter. She is second best in the whole country. She sleeps for four hours and has never been to the sea, which is an hour away by underground. She does not ask for anything. She has only worked out how many hours she has been awake for an exam that lasts eight, and she would like somebody to check the arithmetic. Three hundred thousand have signed it.",
            &[
                choose("Close every school for one day", "All of them. The underground to the sea is free.")
                    .pay(0, 3).does(&[Now(Approval, 5), Mood(Of::Business, -4), Mood(Of::Civic, 4)]).mark("ten_sea").told("You closed every school for one day and made the underground to the sea free.").then("exam", 60, 110),
                choose("Check the arithmetic", "It is correct. Say so.")
                    .does(&[Legit(2), Mood(Of::Professionals, -2)]).mark("ten_correct").told("You had the girl's arithmetic checked, and said that it was correct.").then("exam", 60, 110),
            ]).act(Act::Turn),
        step("exam", "The Day the Aeroplanes Do Not Land", "graduation",
            "It is the day of the exam. No aeroplane may land during the listening test, and the police drive late pupils to school on motorcycles. At nine o'clock the girl who is second best gets up in the hall, puts down her pencil, and goes out. At a quarter past nine it is four thousand. They are walking to the sea. Their parents are standing at the school gates, praying, and have not yet turned round.",
            &[
                choose("Let them walk, and count it", "Nobody shall lose a year for a day.")
                    .odds(50, Home, &[(Did("ten_sea"), 12, "they know the way, they have been there once"), (Did("ten_milk"), 8, "they have not forgotten the milk"), (Did("ten_reward"), -10, "the parents have paid too much for this day")],
                        &[Now(Approval, 7), Mood(Of::Civic, 7), Legit(4)], &[Now(EliteSupport, -7), Now(Approval, -6), Mood(Of::Business, -5)])
                    .told("You let four thousand pupils walk out of the exam, and counted it.")
                    .fates(("ten_beach", "In the evening their parents came with coats, and stayed as well."), ("ten_sued", "Two hundred thousand parents of those who had stayed in their seats went to court.")).then("after", 80, 140),
                choose("Postpone the exam for all", "By a month. Let the aeroplanes land.")
                    .pay(12, 6).does(&[Legit(3), Mood(Of::Professionals, 3), Now(EliteSupport, -3)]).mark("ten_month").told("You postponed the exam for the whole country.").then("after", 80, 140),
                choose("Send the motorcycles", "There is still time for part two.")
                    .does(&[Now(EliteSupport, 5), Mood(Of::Civic, -7), Now(Approval, -4)]).mark("ten_motorcycles").told("You sent motorcycles after the pupils.").then("after", 70, 120),
            ]).echo(&[
                (Did("ten_questions"), "The hardest question is no longer in the exam. Everybody has been solving it on the way to the sea."),
                (Did("ten_correct"), "On their banner there is nothing but the arithmetic, and your word: correct."),
            ]).act(Act::Climax),
        step("after", "Number One", "lightning",
            "The best pupil in the whole country has come to see you as well. He stayed in his seat, he has full marks, and he would like to know what for. The companies want him, all five of the same five. He would like to become a carpenter. His parents are waiting outside, and have asked your secretary whether carpenter is the name of a university.",
            &[
                choose("Make it one", "Colleges for every trade, with an entrance as hard to get through as any.")
                    .pay(6, 12).does(&[Mood(Of::Labour, 7), For(Income, 6, 1800), Mood(Of::Professionals, 3)]).told("The college of carpentry had nine thousand applicants for forty places. There are cram schools for it now."),
                choose("Speak to his parents", "With tea. It will take some time.")
                    .does(&[Now(Approval, 2), Now(EliteSupport, -2)]).told("You spoke to his parents. He has made you a stool, and it stands level."),
            ]).echo(&[
                (Did("ten_beach"), "The girl who was second best runs a surfing school, badly, and has a waiting list."),
                (Did("ten_sued"), "The case has reached the third court, and the pupils in it have children of their own by now, or feel like it."),
                (Did("ten_month"), "In the month without an exam, the number of library cards doubled."),
                (Did("ten_motorcycles"), "The girl who was second best got on the motorcycle, and asked the policeman to drive her to the sea."),
            ]).act(Act::Aftermath),
    ]).grows(&[
        ("kor_lights_out", "You told the cram schools to put their lights out at ten."),
    ]),

    chain("deed_smoke", "The Neighbours' Washing", Nation("IDN"), &[Under(G::Wealth, 9000)], &[
        step("haze", "Brown Shirts in Singapore", "fire",
            "The forests of Sumatra are on fire, as in every dry year since the land was given a price. The smoke does not need a visa. In Singapore, white shirts are turning brown on the line, and a housewife there has sent one to you, unwashed, by registered post. On the maps of your ministry nothing is burning. On the maps from space the fires have straight edges, like a plantation.",
            &[
                choose("Wear the shirt", "On television. And say whose smoke it is.")
                    .pay(5, 0).does(&[Now(Prestige, 4), Mood(Of::Business, -6), Legit(2)]).mark("smoke_shirt").told("You wore a brown shirt from Singapore on television.").then("map", 50, 90),
                choose("Blame the farmers", "Somebody has burnt a field somewhere.")
                    .does(&[Mood(Of::Farmers, -7), Mood(Of::Business, 4)]).mark("smoke_farmers").told("You blamed small farmers for the smoke.").then("map", 50, 90),
                choose("Send aeroplanes to make rain", "Salt into the clouds. Prayers from below.")
                    .pay(0, 6).odds(45, Desk, &[], &[Now(Approval, 4), Mood(Of::Farmers, 3)], &[Now(Approval, -2)])
                    .told("You sent aeroplanes to make rain over Sumatra.")
                    .fates(("smoke_rain", "It rained for nine days, and in some villages salt lay on the roofs."), ("smoke_dry", "It rained, over the sea.")).then("map", 60, 110),
            ]).act(Act::Opening),
        step("map", "One Map, Four Owners", "map",
            "A young official has laid all of the ministries' maps on top of one another. The same forest has been given away four times: to a paper company, to a palm oil company, to a mine, and, on the fourth map, in green, to the people who live there. All four have a stamp. The companies have a joint lawyer. The people who live there have sent a carved stick, with notches, which is older than the stamps.",
            &[
                choose("The stick is valid", "The other three may appeal to it.")
                    .does(&[Mood(Of::Farmers, 8), Mood(Of::Business, -9), Now(EliteSupport, -4)]).mark("smoke_stick").told("You declared a carved stick to be a valid title.").then("peat", 60, 110),
                choose("Make one map", "A single one, and until then nobody clears a tree.")
                    .pay(9, 4).does(&[Now(Administration, 3), Mood(Of::Business, -4)]).mark("smoke_map").told("You had one single map made of all the forests.").then("peat", 70, 120),
                choose("Lose the map in green", "Three owners are easier to seat at a table.")
                    .does(&[Mood(Of::Business, 5), Now(Cash, 7), Mood(Of::Farmers, -7), Legit(-3)]).mark("smoke_green").told("You lost the map in green.").then("peat", 50, 90),
            ]).act(Act::Turn),
        step("peat", "The Ground Is Burning", "warning",
            "Now the peat has caught fire. It burns underground, unseen, for weeks. In Palembang one can no longer see one's own hand, and the hospitals have run out of oxygen. The neighbours have offered fire-fighting aeroplanes, and in the same letter have asked for the names of the companies. The companies have offered you their own fire brigades, free, provided that the names stay in the drawer.",
            &[
                choose("Take the aeroplanes, and give the names", "All of them, on one page.")
                    .odds(55, Abroad, &[(Did("smoke_shirt"), 10, "the neighbours still speak of the shirt"), (Did("smoke_map"), 12, "there is one map, and everybody can read it"), (Did("smoke_green"), -12, "one map is missing, and they know which")],
                        &[Now(Prestige, 8), Legit(6), Mood(Of::Business, -7)], &[Now(EliteSupport, -7), Mood(Of::Business, -8), Now(Prestige, 1)])
                    .told("You accepted the neighbours' aeroplanes and named the companies.")
                    .fates(("smoke_names", "The banks that had lent to them read the page as well, and that put out more than the aeroplanes."), ("smoke_lawyers", "The fires were out in three weeks. The lawyers have been burning ever since.")).then("after", 80, 140),
                choose("Take the companies' fire brigades", "First the oxygen. Then the truth.")
                    .does(&[Mood(Of::Business, 6), Now(Approval, 2), Legit(-6), Now(Prestige, -4)]).mark("smoke_brigades").told("You accepted the companies' fire brigades and their condition.").then("after", 70, 120),
                choose("Flood the peat", "Dam the canals that drained it. The plantations will drown.")
                    .pay(0, 14).does(&[Mood(Of::Farmers, 3), Mood(Of::Business, -10), Now(Prestige, 5), Now(Approval, 4)]).mark("smoke_flood").told("You had the canals dammed and the peat flooded.").then("after", 80, 140),
            ]).echo(&[
                (Did("smoke_farmers"), "The small farmers whom you blamed are digging trenches with their hands."),
                (Did("smoke_rain"), "There is no more salt, and there are no more clouds."),
                (Did("smoke_dry"), "The aeroplanes that made rain over the sea are grounded, for want of sight."),
                (Did("smoke_stick"), "On the land that belongs to the stick, nothing is burning."),
            ]).act(Act::Climax),
        step("after", "A Clean Shirt", "smiley",
            "It has rained, properly this time. The housewife in Singapore has sent you another shirt, white, ironed, with a card: thank you, until next year. The young official has worked out what the forest earns if it stays standing: honey, rattan, water, and what other countries would pay for the air. It is less than palm oil earns for thirty years, and more than it earns for three hundred.",
            &[
                choose("Count in centuries", "Offer the world a price for the air.")
                    .pay(12, 6).does(&[Now(Prestige, 6), For(Income, 5, 1800), Mood(Of::Business, -4), Mood(Of::Farmers, 4)]).told("Three countries pay for the air. The first instalment bought four hundred beehives."),
                choose("Hang up the shirt", "In thirty years somebody else will be in office.")
                    .does(&[Mood(Of::Business, 4), Now(Prestige, -3)]).told("You hung up the shirt. It is no longer quite white."),
            ]).echo(&[
                (Did("smoke_names"), "The page with the names has been out of print twice."),
                (Did("smoke_lawyers"), "One of the companies has changed its name, to something with a leaf in it."),
                (Did("smoke_brigades"), "The names are in the drawer. The drawer smells of smoke."),
                (Did("smoke_flood"), "Fish have been seen between the drowned palms, and a crocodile that has a permit."),
            ]).act(Act::Aftermath),
    ]).grows(&[
        ("idn_forest", "You forbade the clearing of the forest, and fire does not read decrees."),
        ("idn_palm", "You opened the forest to palm oil and mines, and the cheapest axe is a match."),
    ]),

    chain("deed_buffalo", "The Field with Two Books", Nation("VNM"), &[Under(G::Towns, 60)], &[
        step("dyke", "Two Red Books", "book",
            "Every family now receives a red book for its land. In a village in the delta two old men have each been given one, for the same field. Before the war it belonged to the first. After the war it was given to the second. They fought on different sides, and have lived next door to each other for twenty-five years without speaking. Each has asked for the other's book to be withdrawn. They share a buffalo.",
            &[
                choose("The older claim is valid", "Paper from before the war is still paper.")
                    .does(&[Loyal(-5), Mood(Of::Business, 3)]).mark("buffalo_before").told("You let the claim from before the war stand.").then("tet", 60, 110),
                choose("The later claim is valid", "The land was given out in order to be kept.")
                    .does(&[Loyal(4), Mood(Of::Farmers, -2)]).mark("buffalo_later").told("You let the claim from after the war stand.").then("tet", 60, 110),
                choose("Leave them both their books", "Until they have spoken to each other.")
                    .does(&[Mood(Of::Farmers, 2), Now(Administration, -1)]).mark("buffalo_both").told("You left both old men their red books.").then("tet", 60, 110),
            ]).act(Act::Opening),
        step("tet", "The Factory Wants the Field", "factory",
            "A company from Taipei would like to build a shoe factory, exactly there. It pays by the square metre, and the district has already accepted a car. The chairman has explained to the two old men that the question of ownership no longer arises. That evening the first of them knocked at the second one's door, for the first time in twenty-five years. They have been seen sharpening something.",
            &[
                choose("Send back the car", "And let the company negotiate with whoever holds a red book.")
                    .does(&[Mood(Of::Farmers, 7), Loyal(-4), Mood(Of::Business, -2)]).mark("buffalo_car").told("You had the district send back the car.").then("gate", 60, 110),
                choose("Pay them well, and build", "Two thousand jobs stand on that field.")
                    .pay(0, 5).does(&[Mood(Of::Labour, 5), Mood(Of::Farmers, -3), For(Income, 4, 1400)]).mark("buffalo_shoes").told("You had the field bought at a good price for a shoe factory.").then("gate", 60, 110),
            ]).act(Act::Turn),
        step("gate", "Fish Sauce and Bamboo", "fire",
            "The district did not wait for you. At dawn it came with sixty policemen and an excavator. The two old men had dug a trench together, by the rules of two armies, and they know a good deal about trenches. They have buckets of fish sauce, bamboo and one very bad-tempered buffalo. Nine policemen are in hospital with wounded pride. The whole country is laughing. The Politburo is not.",
            &[
                choose("Dismiss the district committee", "All of it. And go and apologise to the buffalo.")
                    .odds(50, Circle, &[(Did("buffalo_car"), 12, "you had already sent back the car"), (Did("buffalo_shoes"), -8, "you had approved the factory"), (Did("buffalo_both"), 6, "both of them still trust your paper")],
                        &[Legit(9), Mood(Of::Farmers, 9), Loyal(-3)], &[Loyal(-9), Legit(2)])
                    .told("You dismissed the whole district committee.")
                    .fates(("buffalo_apology", "The buffalo accepted a bundle of sugar cane, before witnesses."), ("buffalo_uncle", "The chairman of the committee was, it turned out, somebody's favourite nephew.")).then("after", 80, 140),
                choose("Offer the two an amnesty", "Seven days, no charges. And the factory builds next door.")
                    .pay(14, 5).does(&[Unrest(-4), Mood(Of::Farmers, 3), Mood(Of::Business, 2), Loyal(1)]).mark("buffalo_amnesty").told("You offered the two old men an amnesty, and the factory another field.").then("after", 80, 140),
                choose("Take the trench", "With the army. This one knows how it is done.")
                    .does(&[Loyal(6), Unrest(6), Mood(Of::Farmers, -11), Legit(-4)]).mark("buffalo_trench").told("You had the army take the trench.").then("after", 70, 120),
            ]).echo(&[
                (Did("buffalo_before"), "The first has put the second's name into his own book, in pencil."),
                (Did("buffalo_later"), "The second has put the first's name into his own book, in pencil."),
            ]).act(Act::Climax),
        step("after", "One Red Book", "seal",
            "The two old men have come to the office, with one red book. They want it to have both names in it, and that of the buffalo. The form provides for one owner. When the clerk asked them how long they had known each other, one said twenty-five years, and the other said three months. Your ministry has discovered that there are nine thousand such fields in the south, and about as many silences.",
            &[
                choose("Print a line for a second name", "For all nine thousand, without asking who stood where.")
                    .pay(8, 3).does(&[Legit(6), Mood(Of::Farmers, 6), Mood(Of::Civic, 5), Loyal(-4)]).told("The red book has a second line. In the first year six thousand were filled in."),
                choose("Make an exception", "For the two of them. Not for the buffalo.")
                    .does(&[Now(Approval, 1), Loyal(2), Mood(Of::Civic, -2)]).told("You made an exception for the two. The buffalo has not been informed."),
            ]).echo(&[
                (Did("buffalo_apology"), "People come by bus to be photographed with the buffalo."),
                (Did("buffalo_uncle"), "The favourite nephew runs a larger district now, without excavators."),
                (Did("buffalo_amnesty"), "The shoe factory stands next door, and has asked them for advice on drainage."),
                (Did("buffalo_trench"), "One of them signed with his left hand. The other hand has been in plaster since the trench."),
            ]).act(Act::Aftermath),
    ]).grows(&[("vnm_land_books", "You gave every family a red book for its land, and one field got two.")]).under(PARTY),

    chain("deed_ships", "The Ships in the Sand", Nation("KAZ"), &[Under(G::Wealth, 9000)], &[
        step("dam", "The Sea Is Forty Kilometres Away", "boat",
            "You are building a dam to save the northern part of the Aral Sea. In the town that was once its harbour, fishing boats lie in the sand, and camels sleep in their shade. The harbour master still comes to work each morning. He writes in the log: no ships. He has heard about the dam, and asks whether he should have the cranes oiled. He is seventy, and has been writing it for twenty-six years.",
            &[
                choose("Have the cranes oiled", "Give the town a budget, as if the sea were coming.")
                    .pay(0, 5).does(&[Now(Approval, 4), Mood(Of::Labour, 4), Mood(Of::Farmers, -3)]).mark("ships_oil").told("You had the cranes oiled in a harbour without a sea.").then("fish", 80, 130),
                choose("Sell the ships for scrap", "The steel is good, and the sand has kept it dry.")
                    .does(&[Now(Cash, 4), Mood(Of::Labour, -5)]).mark("ships_scrap").told("You sold the ships in the sand for scrap.").then("fish", 60, 110),
                choose("Promise nothing", "Ask him to go on writing.")
                    .does(&[Now(Influence, 3), Now(Approval, -1)]).mark("ships_log").told("You asked the harbour master to go on writing his log.").then("fish", 70, 120),
            ]).act(Act::Opening),
        step("fish", "Damp Sand", "drop",
            "The sand in front of the town is damp. Children have found a puddle with a fish in it, and it is being shown in a bucket at the school. Then a letter came from upstream. The neighbours to the south grow cotton with the same river, and their canals need more this year. They write about brotherhood. Between the lines, there is about a third of the sea.",
            &[
                choose("Trade oil for water", "Barrel against barrel.")
                    .pay(0, 8).does(&[Now(Prestige, 3), Mood(Of::Business, -2)]).mark("ships_barrel").told("You traded oil for water, barrel against barrel.").then("storm", 70, 120),
                choose("Make the dam higher", "And keep what arrives.")
                    .pay(0, 10).does(&[Mood(Of::Labour, 5), Now(Prestige, -3)]).mark("ships_higher").told("You had the dam made higher.").then("storm", 80, 130),
                choose("Answer with brotherhood", "It costs a stamp.")
                    .does(&[Now(Prestige, 1), Mood(Of::Farmers, -4)]).mark("ships_stamp").told("You answered the letter about brotherhood with brotherhood.").then("storm", 60, 100),
            ]).act(Act::Turn),
        step("storm", "White Wind", "warning",
            "A storm has lifted salt and poison from the old seabed, and carried them over four provinces. It is snowing salt. The same storm has driven the water against the dam, and the dam is leaking. If it breaks, the sea will run out into the desert in one night, and what has taken years will be gone. The harbour master has rung the bell, and the whole town is on the dam with sacks, spades and doors.",
            &[
                choose("Send everything that can carry sand", "Soldiers, oilmen, wrestlers, the opera.")
                    .pay(0, 7).odds(55, Desk, &[(Did("ships_oil"), 10, "the cranes have been oiled"), (Did("ships_higher"), 8, "the dam is higher than it was"), (Did("ships_scrap"), -8, "there is no steel left in the harbour to shore it up")],
                        &[Legit(8), Now(Approval, 7), Mood(Of::Labour, 6)], &[Now(Approval, -5), Legit(-5)])
                    .told("You sent everybody who could carry sand to the dam.")
                    .fates(("ships_held", "On the third day the wind dropped, and the dam was still there, full of doors."), ("ships_broke", "On the second night it broke, and by morning the fish lay in the desert.")).then("after", 90, 150),
                choose("Get the people out", "The sea has gone away before. The people have not.")
                    .does(&[Now(Approval, 2), Mood(Of::Labour, -6), Now(Cash, 5), Legit(-2)]).mark("ships_people").told("You had the town brought away from the dam.").then("after", 80, 140),
            ]).echo(&[
                (Did("ships_log"), "In the log there is an entry for today: no ships, very much sea."),
                (Did("ships_barrel"), "The neighbours from upstream have sent lorries full of cotton bales, and those make good sacks."),
                (Did("ships_stamp"), "Two hundred kilometres upstream the cotton stands in water up to its knees."),
            ]).act(Act::Climax),
        step("after", "The Log", "anchor",
            "The harbour master is retiring. He has sent you the log, twenty-nine volumes. On the last page there is an entry that is not like the others: one ship, twelve metres, name illegible, cargo carp. It may be true. It may be a farewell present. Moscow, Tashkent and three universities have asked how one gives a sea back, and whether you would write it down.",
            &[
                choose("Write it down, and begin with the south", "A treaty for the whole river, from the glacier to the last puddle.")
                    .pay(16, 6).does(&[Now(Prestige, 7), Mood(Of::Farmers, 4), Legit(3)]).told("Five countries have signed for the river. The first meeting was held in the harbour, on the sand."),
                choose("Go and look for the ship", "Bring bread. And salt, perhaps not.")
                    .does(&[Now(Approval, 3), Now(Influence, 2), Mood(Of::Professionals, -2)]).told("You went to look. There was a ship. The name has been repainted since, and it is his."),
            ]).echo(&[
                (Did("ships_held"), "The sea is eight kilometres from the harbour. The camels have moved into the next street."),
                (Did("ships_broke"), "The sea is forty kilometres away again. The dam is being rebuilt, this time of stone."),
                (Did("ships_people"), "The dam held, by itself, for reasons of its own. Half of the town has come back."),
            ]).act(Act::Aftermath),
    ]).grows(&[("kaz_aral", "You decided to give a town back its sea.")]),
];
