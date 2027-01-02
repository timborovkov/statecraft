//! What the policies of American countries set off.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("deed_hill", "The School on the Hill", Nation("BRA"), &[Over(G::Towns, 60), Under(G::Wealth, 9000)], &[
        step("guard", "A Guard at the Gate", "graduation",
            "The first new school in the favela has opened, and nobody has stolen so much as a chair. The headteacher tells you why. The young men who rule the hill have posted a guard at the gate, with a rifle and a very good list of who is late. They ask for nothing. They would only like the sports hall on Fridays.",
            &[
                choose("Leave the guard where he is", "The children are learning. Friday is only one evening.")
                    .does(&[Mood(Of::Professionals, 3), Mood(Of::Security, -5), Legit(-2)]).mark("hill_guard").told("You left the young man with the rifle at the school gate.").then("dance", 60, 110),
                choose("Send the police up", "A state school is guarded by the state.")
                    .does(&[Mood(Of::Security, 5), Unrest(4), Now(Approval, -1)]).mark("hill_police").told("You sent the police to guard the school on the hill.").then("dance", 50, 90),
                choose("Hire the mothers", "Forty of them, with whistles and a wage.")
                    .pay(0, 5).does(&[Mood(Of::Labour, 5), Now(Approval, 2), Mood(Of::Security, -3)]).mark("hill_mothers").told("You hired forty mothers with whistles.").then("dance", 60, 110),
            ]).act(Act::Opening),
        step("dance", "Friday Evening", "music",
            "The sports hall is full on Fridays, and the music can be heard at the beach. In the last weeks the dancers have been joined by boys who are not from the hill, and who have been counting the exits. The headteacher has moved the piano in front of a window. A rival gang wants the hill, and it begins with the hall.",
            &[
                choose("Close the hall on Fridays", "And listen to the silence.")
                    .does(&[Mood(Of::Civic, -5), Unrest(2)]).mark("hill_silence").told("You closed the sports hall on Fridays.").then("night", 40, 80),
                choose("Send an orchestra", "If it has to be loud, let it have trombones.")
                    .pay(6, 3).does(&[Mood(Of::Civic, 6), Now(Prestige, 1), Mood(Of::Security, -2)]).mark("hill_orchestra").told("You sent forty instruments and a conductor up the hill.").then("night", 60, 110),
            ]).act(Act::Turn),
        step("night", "Three Hundred Children Inside", "crosshair",
            "Shooting broke out on the hill at half past ten in the morning. Three hundred children are lying on the classroom floors, and the headteacher is singing to them. The police have an armoured car at the foot of the steps. Both gangs have telephoned the school to say that they would stop if the other did. You have the same number.",
            &[
                choose("Telephone both of them", "Yourself, one on each line.")
                    .odds(45, Home, &[(Did("hill_mothers"), 14, "their own mothers stand at the gate"), (Did("hill_orchestra"), 10, "half of them play in the orchestra"), (Did("hill_police"), -8, "they have been fighting your police for months")],
                        &[Legit(7), Now(Approval, 6), Unrest(-5)], &[Legit(-7), Mood(Of::Security, -5), Unrest(5)])
                    .told("You telephoned both gangs at once.")
                    .fates(("hill_line", "For forty minutes nobody fired, and the children walked down in pairs."), ("hill_dead", "One of the lines went dead, and then the shooting began again.")).then("after", 80, 140),
                choose("Send the armoured car", "Up the steps, to the gate.")
                    .odds(50, Force, &[(Did("hill_guard"), -10, "the guard at the gate does not know whom to shoot at")], &[Mood(Of::Security, 7), Legit(3), Mood(Of::Civic, -3)], &[Unrest(8), Infamy(2), Legit(-6)])
                    .told("You sent the armoured car up the steps.")
                    .fates(("hill_car", "It parked across the gate, and the children left behind it."), ("hill_steps", "It got stuck on the ninety-first step.")).then("after", 80, 140),
            ]).echo(&[(Did("hill_silence"), "The hall is empty. It would have been the safest room.")]).act(Act::Climax),
        step("after", "A Name for the School", "book",
            "The school is open again. The pupils have voted on a name for it, by a show of hands, and the result embarrasses three ministries: they want to name it after the caretaker, who stood in the corridor that morning with a mattress. He is on trial for stealing the mattress. The ceremony is on Friday, with music.",
            &[
                choose("Go, and bring a pardon", "And build ten more like it, on ten more hills.")
                    .pay(8, 10).does(&[Now(Approval, 5), Mood(Of::Professionals, 6), Unrest(-4)]).told("The school bears the caretaker's name, and ten more have been built on ten more hills."),
                choose("Send a mattress", "With your compliments.")
                    .does(&[Now(Approval, 1), Mood(Of::Civic, 2), Mood(Of::Professionals, -2)]).told("You sent a mattress. It hangs in the entrance hall, framed."),
            ]).echo(&[
                (Did("hill_line"), "Two telephones lie in a glass case by the stairs."),
                (Did("hill_dead"), "There are four new names on the wall by the stairs, and nobody wants to be photographed there."),
                (Did("hill_car"), "The mark of the armoured car on the gate has been painted round, not over."),
                (Did("hill_steps"), "The armoured car is still on the ninety-first step, and children do their homework on it."),
            ]).act(Act::Aftermath),
    ]).grows(&[("bra_hill_schools", "You brought the state to the hills, where it had only ever sent police.")]),

    chain("deed_table", "The Best Table in Havana", Nation("CUB"), &[Lives(Statute::CommandEconomy)], &[
        step("lobster", "Twelve Chairs", "coins",
            "Your new law allows a family to serve meals at home, on twelve chairs. In an old house near the harbour, a retired teacher of chemistry serves the best lobster on the island. Lobster is reserved for export. Three of your ministers have eaten there, and the state hotel next door has sent you a petition, signed by its cook, who eats there too.",
            &[
                choose("Allow a thirteenth chair", "And ask for a receipt for the lobster.")
                    .does(&[Mood(Of::Business, 6), Loyal(-2), For(Income, 3, 900)]).mark("table_chairs").told("You allowed the teacher a thirteenth chair.").then("queue", 60, 110),
                choose("Count the lobsters", "Send an inspector who has already eaten.")
                    .does(&[Loyal(3), Mood(Of::Business, -5)]).mark("table_inspector").told("You sent an inspector to count the lobsters.").then("queue", 50, 90),
                choose("Dine there yourself", "Table by the window, no announcement.")
                    .pay(6, 0).does(&[Now(Approval, 4), Loyal(-3)]).mark("table_window").told("You dined at the table by the window.").then("queue", 60, 110),
            ]).act(Act::Opening),
        step("queue", "What a Waiter Earns", "scales",
            "The teacher's waiter earns in one evening what a surgeon earns in two months. He is a surgeon. Four other doctors of his hospital carry plates in the same street, and an operation has been put off because of a birthday party. The hospital's director asks you which of the two professions the revolution needs more urgently.",
            &[
                choose("Pay the surgeons more", "It has to come from somewhere. It will come from the hotels.")
                    .pay(0, 9).does(&[Mood(Of::Professionals, 8), Mood(Of::Security, -3)]).mark("table_surgeons").told("You raised the wages of surgeons.").then("letter", 70, 120),
                choose("Forbid doctors to carry plates", "By decree, with a list of plates.")
                    .does(&[Mood(Of::Professionals, -7), Loyal(2)]).mark("table_plates").told("You forbade doctors to work as waiters.").then("letter", 50, 90),
            ]).act(Act::Turn),
        step("letter", "The Guest at Table Four", "envelope",
            "A foreign guest has offered the teacher a partnership: twenty restaurants, real money, and her name in lights. She has written to ask whether she may say yes. The old guard have written as well, on the same day. They remind you that you did not all go into the mountains for the sake of a sauce. Both letters end with the word homeland.",
            &[
                choose("Say yes", "Half for her, half for the state, and all of the taxes.")
                    .odds(50, Desk, &[(Did("table_surgeons"), 10, "the hospitals no longer empty into the kitchens"), (Did("table_window"), 8, "you have eaten there, and everybody knows it")],
                        &[For(Income, 10, 1400), Mood(Of::Business, 9), Loyal(-6)], &[Loyal(-9), Now(Prestige, -3), Mood(Of::Business, -3)])
                    .told("You let the teacher sign with the guest from table four.")
                    .fates(("table_twenty", "Nineteen more doors opened, each with a queue."), ("table_flown", "The guest left with the recipe and the first instalment.")).then("after", 80, 140),
                choose("Say no, and visit her", "Explain it to her at her own table.")
                    .does(&[Loyal(7), Mood(Of::Business, -8), Legit(1)]).mark("table_refused").told("You told the teacher no, at her own table.").then("after", 80, 140),
                choose("Make her Minister of Food", "She can multiply, and she knows where the lobster goes.")
                    .pay(16, 0).does(&[Now(Administration, 4), Now(Approval, 4), Loyal(-5)]).mark("table_minister").told("You made the teacher Minister of Food.").then("after", 80, 140),
            ]).echo(&[
                (Did("table_chairs"), "There are forty chairs by now, and they are numbered from one to thirteen."),
                (Did("table_inspector"), "The inspector has become the head waiter."),
                (Did("table_plates"), "The surgeon has given up surgery."),
            ]).act(Act::Climax),
        step("after", "The Bill", "scroll",
            "It is late, and the house near the harbour is almost empty. The teacher puts the bill on your table, for the whole business. On the back she has worked out in white chalk what the island would earn if every street had one good kitchen, and what it would then have to stop pretending. She asks you to check the figures.",
            &[
                choose("The figures are right", "Open every street.")
                    .does(&[For(Income, 7, 1400), Mood(Of::Business, 7), Loyal(-8), Mood(Of::Civic, 4)]).told("You signed the back of the bill. By spring every street had a kitchen, and an opinion."),
                choose("Pay the bill", "And leave a tip. And change nothing.")
                    .does(&[Loyal(4), Now(Approval, -2)]).told("You paid the bill. The figures on the back have been copied out by many hands."),
            ]).echo(&[
                (Did("table_twenty"), "The lights with her name can be seen from the sea."),
                (Did("table_flown"), "A restaurant abroad has opened with her sauce, under the name of table four."),
                (Did("table_refused"), "The lobster is off. She serves beans, and people still queue."),
                (Did("table_minister"), "She still cooks on Sundays, in the ministry."),
            ]).act(Act::Aftermath),
    ]).grows(&[("cub_own_account", "You let families go into business for themselves.")]).under(CLOSED),

    chain("deed_base", "The Town outside the Gate", Nation("USA"), &[Peace, Over(G::People, 50)], &[
        step("list", "Line Forty-One", "house",
            "Your peace dividend is a list of bases to be closed, and on line forty-one stands a town. It has nine thousand people, seven barbers and one employer, which wears a uniform. The mayor has sent a parcel to the White House: nine thousand keys, each with a name on it. They fill a bathtub.",
            &[
                choose("Put line forty-one at the end of the list", "It closes last, and the wages are paid until then.")
                    .pay(0, 14).does(&[Now(Approval, 2), Mood(Of::Business, -3)]).mark("base_off").told("You moved the town to the end of the list of bases to be closed.").then("others", 60, 110),
                choose("Keep the list, and go there", "A dividend has to be paid by somebody. Tell them to their faces.")
                    .odds(45, Circle, &[], &[Legit(4), Now(Approval, 2)], &[Now(Approval, -4)])
                    .told("You went to the town to tell them yourself.")
                    .fates(("base_barber", "One of the seven barbers cut your hair, and you were allowed to finish your sentence."), ("base_backs", "Nine thousand people turned their backs, in complete silence.")).then("others", 60, 110),
                choose("Send back the keys", "With a leaflet about retraining.")
                    .does(&[Now(Cash, 7), Now(Approval, -4), Mood(Of::Labour, -5)]).mark("base_leaflet").told("You returned nine thousand keys with a leaflet.").then("others", 50, 90),
            ]).act(Act::Opening),
        step("others", "What Is a Runway Good For?", "airplane",
            "Three offers have come for the base. A film studio wants the hangars. A prison company wants the fences. A cooperative of the town's own mechanics wants the runway, to repair other people's aeroplanes, and has raised a sum that is both touching and far too small. The state senator prefers the prison, since prisons vote quietly.",
            &[
                choose("Back the mechanics", "Lend them what is missing.")
                    .pay(0, 8).does(&[Mood(Of::Labour, 7), Mood(Of::Business, 2), Now(LegislativeSupport, -2)]).mark("base_mechanics").told("You backed the mechanics' cooperative.").then("winter", 80, 130),
                choose("Take the highest bid", "The fences are already there.")
                    .does(&[Now(Cash, 9), Mood(Of::Civic, -5)]).mark("base_fences").told("You sold the base to the prison company.").then("winter", 70, 120),
            ]).act(Act::Turn),
        step("winter", "The Hearing", "gavel",
            "A world in which peace pays a dividend has grown nervous, and Congress is holding a hearing about the bases. The mayor will speak for the town. The generals would like it back, runway and all, and have brought a map with arrows. It will be shown live. You have been asked for a single sentence on whether the closing was a mistake.",
            &[
                choose("It was right, and I will pay for it", "Double the money for every town on the list.")
                    .pay(18, 16).does(&[Mood(Of::Labour, 7), Legit(4), Mood(Of::Security, -6), Now(Approval, 3)]).mark("base_right").told("You called it right, and doubled the money for every town on the list.").then("after", 80, 140),
                choose("It was a mistake", "Give the generals their runway.")
                    .does(&[Mood(Of::Security, 8), Now(Readiness, 4), Now(Cash, -14), Legit(-3)]).mark("base_mistake").told("You called it a mistake and gave the generals their runway back.").then("after", 80, 140),
                choose("Let the mayor answer for you", "Yield your time to the bathtub.")
                    .odds(45, Home, &[(Did("base_mechanics"), 15, "the runway is busy again"), (Did("base_barber"), 10, "the mayor likes you"), (Did("base_leaflet"), -14, "the mayor has kept the leaflet"), (Did("base_backs"), -6, "the mayor turned round first")],
                        &[Legit(7), Now(Approval, 6), Votes(6)], &[Legit(-4), Now(Approval, -6), Votes(-7)])
                    .told("You gave your time at the hearing to the mayor.")
                    .fates(("base_mayor", "The mayor spoke for four minutes, and a general was seen to nod."), ("base_tub", "The mayor emptied a bag of keys on the table and let them lie.")).then("after", 80, 140),
            ]).echo(&[
                (Did("base_off"), "The generals point out that this town was closed last, and ask what it paid."),
                (Did("base_fences"), "The prison has nine hundred beds, and the town's children fill some of them."),
            ]).act(Act::Climax),
        step("after", "The Seven Barbers", "users",
            "A year on, a reporter has gone back to count the barbers. The number has become a national figure, like the unemployment rate, and is a good deal more trusted. The mayor invites you to the reopening of the old gate. It no longer keeps anybody in or out, and the town cannot agree whether to paint it or to take it down.",
            &[
                choose("Take it down together", "And put a fund behind every town like this one.")
                    .pay(6, 9).does(&[Now(Approval, 5), Mood(Of::Labour, 6), Legit(2)]).told("You took the gate down together. There are five barbers, and two of them have hired."),
                choose("Send your regards", "And ask for the number of barbers once a year.")
                    .does(&[Now(Approval, 1), Mood(Of::Labour, -2)]).told("You sent your regards. The barbers' figure is published every autumn."),
            ]).echo(&[
                (Did("base_right"), "The money has arrived, and there is a quarrel about it, which the mayor calls a good sign."),
                (Did("base_mistake"), "The uniforms are back, behind a new gate of their own."),
                (Did("base_mayor"), "The mayor has been asked to run for the Senate, and has asked you not to help."),
                (Did("base_tub"), "The keys lie in a museum now, each with its name."),
            ]).act(Act::Aftermath),
    ]).grows(&[("usa_dividend", "You decided that peace should pay a dividend, and somebody had to pay it out.")]).under(VOTE),

    chain("deed_cod", "The Last Boat Out", Nation("CAN"), &[Over(G::Food, 100), Over(G::Wealth, 9000)], &[
        step("boat", "A Light on the Water", "boat",
            "While the cod recover, nobody may fish for them. Every night, all the same, one boat goes out from a harbour in Newfoundland, with its lights on. Its captain is seventy-four. She catches one fish, weighs it, writes the weight in a book, and throws it back. She has done this for eleven years. A new patrol has arrested her.",
            &[
                choose("Drop the charge", "And ask to see the book.")
                    .does(&[Now(Approval, 3), Mood(Of::CivilService, -4)]).mark("cod_book").told("You dropped the charge and asked for the captain's book.").then("numbers", 50, 90),
                choose("Let the court decide", "A ban with one exception has two.")
                    .does(&[Legit(2), Now(Approval, -3)]).mark("cod_court").told("You let the captain stand trial.").then("numbers", 60, 110),
                choose("Hire the captain", "The state needs somebody who can count fish.")
                    .pay(5, 0).does(&[Now(Approval, 3), Mood(Of::Professionals, -4)]).mark("cod_hired").told("You made the captain an officer of the fisheries ministry.").then("numbers", 60, 110),
            ]).act(Act::Opening),
        step("numbers", "Eleven Years of Fish", "search",
            "The captain's book does not agree with your ministry. The ministry says that the cod are coming back, and has said so in a brochure with a smiling fish. The book says that they are not, and that each year's fish is smaller. The ministry has a model, and the captain has one fish a night. Forty harbours wait for the season to open.",
            &[
                choose("Send out ten boats to check", "With both the scientists and the captain aboard.")
                    .pay(0, 5).does(&[Mood(Of::Professionals, 4), Mood(Of::Business, -3)]).mark("cod_ten").told("You sent out ten boats to count again.").then("season", 80, 130),
                choose("Trust the model", "One fish is not a statistic.")
                    .does(&[Mood(Of::Business, 4), Mood(Of::Professionals, 2), Mood(Of::Labour, -4)]).mark("cod_model").told("You trusted the ministry's model.").then("season", 60, 110),
            ]).act(Act::Turn),
        step("season", "Forty Harbours", "anchor",
            "The forty harbours have painted their boats. Tonight the season either opens or it does not. On the quay at St. John's people have lit barrels, and a fiddler is playing something that could still be either a wedding or a funeral. Foreign trawlers are waiting just beyond the line. The captain has gone out as usual, and is not back yet.",
            &[
                choose("Open the season", "Forty harbours have waited for eleven years.")
                    .does(&[Now(Approval, 5), Mood(Of::Labour, 8), For(Income, 4, 700), Mood(Of::Professionals, -7), Legit(-3)]).mark("cod_open").told("You opened the season.").then("after", 90, 150),
                choose("Keep it closed, and say why", "On the quay, in the light of the barrels.")
                    .odds(45, Home, &[(Did("cod_ten"), 16, "ten boats have come back with the same answer"), (Did("cod_hired"), 8, "the captain wears your badge"), (Did("cod_court"), -10, "you took her to court for saying so")],
                        &[Legit(8), Mood(Of::Professionals, 6), Mood(Of::Labour, -3)], &[Unrest(5), Mood(Of::Labour, -9), Now(Approval, -4)])
                    .told("You kept the season closed and told them on the quay.")
                    .fates(("cod_quay", "The fiddler put down the bow, and people let the barrels burn out."), ("cod_barrels", "A barrel was rolled into the fisheries office.")).then("after", 90, 150),
                choose("Send the navy to the line", "First the foreign trawlers. Then we shall see.")
                    .pay(8, 7).does(&[Now(Prestige, 3), Mood(Of::Labour, 4), Mood(Of::Security, 3), Now(Tension, 1)]).mark("cod_line").told("You sent the navy to the line where the foreign trawlers wait.").then("after", 90, 150),
            ]).echo(&[
                (Did("cod_book"), "Her book lies on your desk, and last night's page is empty."),
                (Did("cod_model"), "The smiling fish from the brochure hangs over the quay, four metres long."),
            ]).act(Act::Climax),
        step("after", "The Weight of a Fish", "heart",
            "The captain came back at dawn that day, with an engine that had failed and a fish that had not. It was the largest in eleven years. She refuses to say what that means. She is giving up the boat now, and would like to leave the book to somebody who will go out every night, and not only on nights when it is convenient.",
            &[
                choose("Found a school of the sea", "Forty harbours, forty books, one fish a night.")
                    .pay(5, 7).does(&[Mood(Of::Professionals, 6), Mood(Of::Labour, 5), Now(Prestige, 2), Mood(Of::Business, -3)]).told("There are forty books now, and forty lights on the water. They do not always agree."),
                choose("Put the book in a museum", "Behind glass, open at the last page.")
                    .does(&[Now(Approval, 1), Mood(Of::Labour, -2)]).told("The book is in a museum. Somebody has gone out at night since then, without a licence."),
            ]).echo(&[
                (Did("cod_open"), "The season lasted for nine weeks. In the tenth the nets came up with jellyfish."),
                (Did("cod_quay"), "Some boats have been repainted for whales and for tourists, and nobody jokes about it."),
                (Did("cod_barrels"), "The fisheries office still smells of smoke, and has a new carpet."),
                (Did("cod_line"), "The trawlers have moved a day's journey further out. So, perhaps, have the cod."),
            ]).act(Act::Aftermath),
    ]).grows(&[("can_cod", "You kept the fishing grounds closed so that the cod could recover, and one light stayed on the water.")]),

    chain("deed_sinking", "The City on the Lake", Nation("MEX"), &[Over(G::Towns, 60)], &[
        step("crack", "The Leaning Church", "drop",
            "Engineers have drilled new wells to bring water to the capital, and a church in the east has begun to lean. The city stands on the bed of a lake, and whoever drinks from it sinks. The priest has put a plumb line in the nave and publishes its position every Sunday. In the hills, thirteen villages say that the new pipes are drinking them dry.",
            &[
                choose("Shut the new wells", "And bring back the water lorries.")
                    .does(&[Now(Approval, -4), Mood(Of::Faith, 5), Mood(Of::Business, -3)]).mark("sinking_shut").told("You shut the new wells of the capital.").then("valve", 50, 90),
                choose("Pump more from the hills", "Thirteen villages, twenty million thirsts.")
                    .does(&[Now(Approval, 2), Mood(Of::Farmers, -8)]).mark("sinking_hills").told("You had more water pumped down from the hills.").then("valve", 60, 100),
                choose("Put the old pipes first", "Four litres in ten never arrive.")
                    .pay(0, 11).does(&[Mood(Of::Labour, 4), Now(Administration, 1)]).mark("sinking_pipes").told("You had the old water pipes mended before anything else.").then("valve", 70, 120),
            ]).act(Act::Opening),
        step("valve", "The Women at the Valve", "users",
            "In the hills two hundred women have climbed to the great valve that feeds the capital, and have sat down on it. They have brought their looms, so that nobody can take them for an army. They ask for one tap for each village, below the pipe that passes them. The water company has worked out the cost of a tap, and has added a study.",
            &[
                choose("Give them the taps", "Without the study.")
                    .pay(0, 5).does(&[Mood(Of::Farmers, 7), Mood(Of::CivilService, -3)]).mark("sinking_taps").told("You gave each village in the hills a tap.").then("dry", 60, 110),
                choose("Wait", "It is cold at night up there.")
                    .does(&[Mood(Of::Farmers, -6), Unrest(3)]).mark("sinking_cold").told("You waited for the cold to clear the valve.").then("dry", 40, 80),
            ]).act(Act::Turn),
        step("dry", "Day Four without Water", "warning",
            "The main pipe has burst, or has been burst, and for four days the capital has had no water. In the rich quarters the swimming pools are guarded. In the east people have opened the church, because the old well in its crypt still gives. The army proposes to take the hills. The priest proposes that you come and carry a bucket.",
            &[
                choose("Carry a bucket", "And then another. The queue is long.")
                    .odds(50, Circle, &[(Did("sinking_taps"), 14, "the hills have sent their own lorries to help"), (Did("sinking_pipes"), 8, "half of the mains have been mended"), (Did("sinking_hills"), -10, "the hills are glad to see you carry it")],
                        &[Now(Approval, 7), Legit(6), Unrest(-4)], &[Now(Approval, -5), Unrest(5)])
                    .told("You went to the leaning church and carried water.")
                    .fates(("sinking_bucket", "On the second evening the queue stopped photographing you and began to give orders."), ("sinking_spilt", "You slipped in the nave, exactly under the plumb line.")).then("after", 80, 140),
                choose("Empty the swimming pools", "By decree, into fire engines.")
                    .does(&[Mood(Of::Labour, 7), Mood(Of::Business, -9), Now(EliteSupport, -6), Now(Approval, 3)]).mark("sinking_pools").told("You had the swimming pools emptied into fire engines.").then("after", 80, 140),
                choose("Send the army to the valve", "Twenty million people cannot wait for thirteen villages.")
                    .does(&[Unrest(6), Mood(Of::Farmers, -10), Infamy(2), Now(Approval, 1)]).mark("sinking_army").told("You sent the army up to the valve.").then("after", 70, 120),
            ]).echo(&[
                (Did("sinking_shut"), "The wells that you closed are being opened with crowbars."),
                (Did("sinking_cold"), "The women are still at the valve, and say that it was not they."),
            ]).act(Act::Climax),
        step("after", "It Rains", "drop",
            "It has rained for a week, as it does every year, and the streets are knee-deep in the water that was missing. All of it runs into the sewers. An old engineer has sent you a drawing: a lake, where there used to be one. It would hold the rain, slow the sinking and please the herons. The plumb line has moved by another finger.",
            &[
                choose("Give the lake back its bed", "The herons have waited five hundred years.")
                    .pay(10, 14).does(&[Now(Prestige, 5), Legit(4), Mood(Of::Business, -5), Mood(Of::Farmers, 5)]).told("The lake is coming back. The plumb line has stood still for two months, and people come to look at it."),
                choose("Build a deeper sewer", "Water goes down. So does everything here.")
                    .does(&[Mood(Of::Labour, 3), Now(Cash, -5), Mood(Of::Farmers, -3)]).told("You built a deeper sewer. The church leans on, and has become famous."),
            ]).echo(&[
                (Did("sinking_bucket"), "Your bucket stands in the crypt, with a number on it like all the others."),
                (Did("sinking_spilt"), "The priest has marked the place where you fell."),
                (Did("sinking_pools"), "Some pools have stayed empty, and children play football in them."),
                (Did("sinking_army"), "Soldiers sit on the valve now, and the women sell them coffee."),
            ]).act(Act::Aftermath),
    ]).grows(&[("harvest_guarantee", "You looked after those who grow the maize, and the capital asked who looks after its water."), ("mex_water", "You set out to mend the capital's water, and the mending took longer than the thirst.")]),

    chain("deed_steak", "The Price of a Steak", Nation("ARG"), &[No(&Lives(Statute::StatePress)), Under(G::Wealth, 15000)], &[
        step("index", "The Woman Who Buys Everything", "coins",
            "The statistics office is supposed to be independent, and has begun to mean it. Its head of prices goes out every month with a shopping bag and buys the same two hundred things. This month they cost far more than your economy minister said on television on Sunday. She intends to publish the figure on Thursday. She has kept the receipts.",
            &[
                choose("Let her publish it", "And learn to like Thursdays.")
                    .does(&[Legit(4), Now(Approval, -4), Mood(Of::Business, 3)]).mark("steak_thursday").told("You let the statistics office publish the real price figure.").then("bag", 50, 90),
                choose("Ask for a cheaper steak", "There must be other cuts.")
                    .does(&[Legit(-4), Now(Approval, 2), Mood(Of::Professionals, -5)]).mark("steak_cut").told("You asked for a cheaper cut in the price index.").then("bag", 60, 100),
                choose("Replace the minister", "One of the two has to be able to count.")
                    .pay(10, 0).does(&[Now(LegislativeSupport, -4), Mood(Of::Business, 5)]).mark("steak_minister").told("You replaced the economy minister over a steak.").then("bag", 60, 110),
            ]).act(Act::Opening),
        step("bag", "Shopping Bags", "megaphone",
            "The shopping bag has become a badge. People carry empty ones on Thursdays and bang on pots as they walk. The butchers' association swears that the steak is innocent. Lenders abroad have begun to telephone the woman with the bag directly, instead of your ministry, and she tells them that they can read it on Thursday like everybody else.",
            &[
                choose("Go shopping with her", "All two hundred things.")
                    .pay(7, 0).does(&[Now(Approval, 3), Legit(2), Mood(Of::Business, -3)]).mark("steak_shopping").told("You went shopping with the head of prices.").then("friday", 60, 110),
                choose("Freeze the price of steak", "By decree, at last Sunday's level.")
                    .does(&[Now(Approval, 4), Mood(Of::Farmers, -8), Mood(Of::Business, -5)]).mark("steak_frozen").told("You froze the price of steak by decree.").then("friday", 50, 90),
            ]).act(Act::Turn),
        step("friday", "The Thursday That Fell on a Wednesday", "bank",
            "Somebody has sold the figure a day early, and the savings banks have queues round the corner. It is a bad figure. The banks ask you to close them, their customers ask you not to, and the woman with the bag has offered to resign, because it was her office that leaked. The steak has not been seen in the shops since Monday.",
            &[
                choose("Stand at the counter", "Banks open, figure in hand, everybody in turn.")
                    .odds(45, Home, &[(Did("steak_thursday"), 14, "people believe the figures, even the bad ones"), (Did("steak_shopping"), 8, "people have seen you pay for a steak"), (Did("steak_cut"), -16, "nobody believes any figure of yours"), (Did("steak_frozen"), -8, "the shops are empty")],
                        &[Legit(9), Now(Cash, -6), Mood(Of::Business, 6)], &[Legit(-6), Now(Cash, -18), Unrest(7)])
                    .told("You kept the banks open and stood at the counter.")
                    .fates(("steak_counter", "By four o'clock people were paying money in."), ("steak_queue", "By four o'clock the counter was all that was left.")).then("after", 80, 140),
                choose("Close the banks for a week", "Call it a holiday. Everybody knows what it is.")
                    .does(&[Unrest(8), Legit(-6), Now(Cash, 8), Mood(Of::Business, -5)]).mark("steak_holiday").told("You closed the banks for a week and called it a holiday.").then("after", 70, 120),
                choose("Accept her resignation", "Somebody has to have been guilty of the price of steak.")
                    .does(&[Legit(-7), Mood(Of::Professionals, -8), Now(LegislativeSupport, 5)]).mark("steak_resigned").told("You accepted the resignation of the head of prices.").then("after", 70, 120),
            ]).echo(&[(Did("steak_minister"), "Your new minister can count, and has turned pale.")]).act(Act::Climax),
        step("after", "Two Hundred Things", "scroll",
            "The queues are gone. A museum has asked for the shopping bag, and a publisher for the list of two hundred things. The list has to be renewed after all these years. Nobody buys typewriter ribbon any more, and several people have suggested adding therapy. Who decides what belongs to an ordinary life here?",
            &[
                choose("Let everybody send in a list", "And let the office choose, not you.")
                    .pay(6, 2).does(&[Legit(5), Mood(Of::Civic, 6), Mood(Of::Professionals, 4), Mood(Of::Business, -4)]).told("Four million lists came in. Therapy was added, and the steak was kept unanimously."),
                choose("Have the ministry choose", "It knows which prices behave.")
                    .does(&[Legit(-3), Now(Approval, 2)]).told("The ministry chose the list. It contains a surprising amount of rice."),
            ]).echo(&[
                (Did("steak_counter"), "The counter has a brass plate with the date, and a dent."),
                (Did("steak_queue"), "People still turn round when three others stand in a line."),
                (Did("steak_holiday"), "Children have learned from it that not every holiday is one."),
                (Did("steak_resigned"), "She has opened a shop, where every price is right."),
            ]).act(Act::Aftermath),
    ]).grows(&[("open_government", "You let the country see what the state pays, and somebody looked up the price of a steak."), ("arg_statistics", "You promised that the state would never again lie about a number.")]),
];
