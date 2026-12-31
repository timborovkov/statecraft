//! Storylines about other capitals: an overheard sentence, a harbour built on credit, a
//! guest with a warrant and a table for two enemies. No country is named here either.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    // ---- Ears that hear a friend ------------------------------------------------------
    chain("line_ears", "The Sentence on Tape", System(ANY), &[], &[
        step("tape", "Eleven Seconds", "ear",
            "Your service has a new listening post near {town}, built to hear smugglers. On its ninth night it heard the office of the head of government of {friend}, by accident and very clearly. Eleven seconds, in which you are discussed. The word used for you is a kind of vegetable. Then comes a sentence about your loan, and a date.",
            &[
                choose("Destroy the tape", "Friends do not listen, and do not have to be told so.")
                    .does(&[Now(Administration, 1), Now(Influence, 3), Mood(Of::Security, -3)]).mark("ears_burnt").told("You ordered the tape to be destroyed.").then("copy", 60, 110),
                choose("Use the date", "Say nothing, and be prepared for it.")
                    .does(&[Now(Cash, 9), Now(Prestige, 1), Trust(FRIEND, -4)]).mark("ears_used").told("You used what you had heard, and said nothing.").then("dinner", 60, 110),
                choose("Keep listening", "It would be rude to stop at a vegetable.")
                    .does(&[For(Covert, 6, 900), Trust(FRIEND, -2)]).mark("ears_kept").told("You had the post near {town} go on listening to {friend}.").then("dinner", 60, 100),
            ]).act(Act::Opening),
        step("copy", "There Is Always a Copy", "search",
            "The tape is ash, and a newspaper has it. A technician at the post near {town} had made a copy for his wife, because of the vegetable. She has a brother, and he has debts. The editor is a polite man. He wants to know by Thursday whether you would like to add anything to page one.",
            &[
                choose("Ring {friend} first", "They should hear it from you, vegetable included.")
                    .pay(8, 0).odds(55, Abroad, &[], &[With(FRIEND, 4), Trust(FRIEND, 6)], &[With(FRIEND, -8)])
                    .told("You telephoned {friend} before the paper came out.")
                    .fates(("ears_told", "There was a pause, then laughter, and the word was used again."), ("ears_cold", "There was a pause, and it has not ended.")).then("ship", 60, 110),
                choose("Buy the tape", "And pay the brother's debts.")
                    .pay(0, 4).does(&[Legit(-2), Now(Administration, -1)]).mark("ears_bought").told("You bought the tape and paid the brother's debts.").then("ship", 60, 110),
                choose("Let them print it", "It is their word, not yours.")
                    .does(&[With(FRIEND, -9), Now(Approval, 4), Now(Prestige, -2)]).mark("ears_printed").told("You let the paper print the eleven seconds.").then("ship", 50, 90),
            ]).act(Act::Turn),
        step("dinner", "Soup of the Day", "handshake",
            "At a dinner in {capital} the ambassador of {friend} looked at the menu and then at you for a long time. The soup was made of the vegetable. Your kitchen swears that this was chance. Since then, the ambassador has discussed only the weather, on the lawn, with the fountain turned on.",
            &[
                choose("Turn the fountain off", "Admit what you heard, between two people.")
                    .odds(50, Abroad, &[(Did("ears_kept"), -8, "you have heard a good deal more since")], &[Trust(FRIEND, 6), With(FRIEND, 2)], &[With(FRIEND, -9), Trust(FRIEND, -6)])
                    .told("You turned the fountain off and told the ambassador.")
                    .fates(("ears_fountain", "The ambassador named the date of the first time they had listened to you."), ("ears_recalled", "The ambassador went home for consultations, and took the dog.")).then("ship", 60, 110),
                choose("Dismiss the cook", "Somebody has to have done it.")
                    .does(&[With(FRIEND, 1), Now(Approval, -1), Legit(-1)]).mark("ears_cook").told("You dismissed the cook.").then("ship", 60, 100),
                choose("Move the post further away", "A new hill, a smaller aerial.")
                    .pay(0, 5).does(&[Trust(FRIEND, 2), Mood(Of::Security, -3)]).mark("ears_moved").told("You moved the listening post to a smaller hill.").then("ship", 70, 120),
            ]).act(Act::Turn),
        step("ship", "What Else Was on the Air", "boat",
            "The post has heard something real. A ship under a borrowed flag will reach {friend}'s nearest harbour in two days with enough explosives for a harbour. Nobody there knows. If you warn them, they will know how you know, down to the hill and the aerial. If you do not, you will know that you did not.",
            &[
                choose("Tell them everything", "The ship, the hour and the frequency.")
                    .does(&[With(FRIEND, 12), Trust(FRIEND, 14), Now(Prestige, 4), For(Covert, -8, 900), Mood(Of::Security, -5), Now(EliteSupport, -7)]).mark("ears_everything").told("You told {friend} everything, including how you knew.").then("after", 80, 140),
                choose("Warn them through somebody else", "A priest, a fishing captain, an unsigned postcard.")
                    .odds(50, Desk, &[(Did("ears_cook"), 8, "the dismissed cook now works in their embassy"), (Did("ears_fountain"), 12, "the ambassador can take a hint"), (Did("ears_recalled"), -12, "there is no ambassador to whisper to")],
                        &[With(FRIEND, 4), Trust(FRIEND, 4), Mood(Of::Security, 4)], &[With(FRIEND, -10), Trust(FRIEND, -10), Now(Prestige, -4)])
                    .told("You sent the warning through somebody else.")
                    .fates(("ears_postcard", "The ship was met at sea, and a fishing captain received a medal."), ("ears_late", "The postcard arrived on the day after the harbour burned.")).then("after", 80, 140),
                choose("Stop the ship yourself", "Hired boats, your people, their waters.")
                    .pay(0, 6).odds(45, Force, &[], &[Now(Prestige, 7), With(FRIEND, 6), Mood(Of::Security, 6)], &[With(FRIEND, -12), Now(Prestige, -5), Now(Readiness, -2), Now(Tension, 2)])
                    .told("You sent your own people after the ship.")
                    .fates(("ears_boarded", "It was boarded in fog, and towed into their harbour with a bow around it."), ("ears_sunk", "It went down in their waters, and so did one of the hired boats.")).then("after", 80, 140),
                choose("Say nothing", "An aerial is worth more than a harbour, if it is not your harbour.")
                    .does(&[Mood(Of::Security, 3), Legit(-6), Loyal(-3)]).mark("ears_nothing").told("You said nothing about the ship.").then("after", 70, 120),
            ]).echo(&[
                (Did("ears_told"), "They already know that you have good ears. They think that you have closed them."),
                (Did("ears_cold"), "You would have to ring a number that has not answered for weeks."),
                (Did("ears_bought"), "The brother of the technician's wife has asked whether you need anything else kept quiet."),
                (Did("ears_printed"), "Children in {friend} throw the vegetable at your embassy."),
                (Did("ears_moved"), "From the old hill, the engineers say, you would have heard it a week earlier."),
            ]).act(Act::Climax),
        step("after", "The Vegetable Garden", "globe",
            "The head of government of {friend} is coming to {capital}, and has asked to see the listening post near {town}. It is not a joke, or not only. The aerial could serve both of you, they say. Your service begs you to paint it green and call it a weather station, as other people do.",
            &[
                choose("Show them the post", "And propose to share it, half the nights each.")
                    .does(&[With(FRIEND, 8), Trust(FRIEND, 8), For(Covert, 5, 1400), Mood(Of::Security, -3), Now(Prestige, -1)]).told("You showed them the post. It listens for both of you now, and is silent about both of you."),
                choose("Show them the weather station", "Freshly painted, with a rain gauge.")
                    .does(&[Trust(FRIEND, -4), For(Covert, 5, 1400), Mood(Of::Security, 4)]).told("You showed them a weather station. They praised the rain gauge at length."),
                choose("Take it down", "Listen to your own people instead, and openly.")
                    .does(&[Mood(Of::Civic, 7), Trust(FRIEND, 6), For(Covert, -6, 1400), Mood(Of::Security, -7)]).told("You had the post taken down. The hill near {town} is a vegetable garden now, by popular vote."),
            ]).echo(&[
                (Did("ears_everything"), "The harbour that did not burn has named a pier after your country."),
                (Did("ears_postcard"), "The fishing captain will be at the dinner, and has promised to say nothing amusing."),
                (Did("ears_late"), "Somebody there has kept the postcard, and compared the handwriting."),
                (Did("ears_boarded"), "They have sent back the bow."),
                (Did("ears_sunk"), "The two wrecks lie side by side, and divers from both countries lay flowers."),
                (Did("ears_nothing"), "You will be asked to lay a wreath at a harbour, some day, and you know which."),
            ]).act(Act::Aftermath),
    ]).grows(&[("listening_posts", "You asked your service to know more, and it cannot choose what it hears.")]).stirred(&[("shaken", "After your last quarrel abroad your service was told to listen more closely."), ("cold_border", "A cold border made your service listen more closely, and it cannot choose what it hears.")]).about(&[P::Friend, P::Town]),

    // ---- A harbour as a present -------------------------------------------------------
    chain("line_harbour", "A Harbour for a Friend", System(ANY), &[Under(G::Wealth, 7000)], &[
        step("gift", "The Model with the Little Cranes", "anchor",
            "{friend} would like to build you a deep harbour at {port}. The model has little cranes that move. The loan is long, the interest is friendly, and the first payment is due after the next anniversary of your government. There is an appendix of ninety pages. It has been translated in a hurry, and its last sentence has no end.",
            &[
                choose("Sign it", "Ships first. Appendices later.")
                    .does(&[With(FRIEND, 8), Mood(Of::Business, 6), For(Income, 5, 1800), Now(Prestige, -4), Legit(-3)]).mark("harbour_signed").told("You signed for the harbour without the end of the appendix.").then("payment", 90, 150),
                choose("Ask for the end of the sentence", "And for a harbour half as large.")
                    .pay(10, 0).odds(50, Abroad, &[], &[With(FRIEND, 3), For(Income, 4, 1800)], &[With(FRIEND, -4), For(Income, 3, 1800)])
                    .told("You asked for the end of the sentence and a smaller harbour.")
                    .fates(("harbour_small", "You received both, and a smaller model."), ("harbour_same", "You received the same model and a new translation.")).then("payment", 90, 150),
                choose("Repair the old pier instead", "With your own money and your own cement.")
                    .pay(0, 9).does(&[With(FRIEND, -5), Mood(Of::Labour, 5)]).mark("harbour_pier").told("You thanked {friend} and repaired the old pier.").then("pier", 80, 130),
            ]).act(Act::Opening),
        step("payment", "Forty Ships Were Expected", "coins",
            "The harbour is open. Forty ships a month were expected, and nine come. The cranes are splendid, and from {port} they can be seen turning slowly in the wind, with nothing on the hook. The first payment is due in three months. {friend} mentions in passing that there are other ways of paying, and that they are in the appendix.",
            &[
                choose("Pay on the day", "Close two hospitals' worth of other plans.")
                    .pay(0, 20).does(&[Now(Approval, -3), Now(Prestige, 2)]).mark("harbour_paid").told("You made the first payment on the day.").then("flag", 80, 130),
                choose("Ask for ten more years", "Friends have time.")
                    .does(&[With(FRIEND, -3), Now(Prestige, -3)]).mark("harbour_later").told("You asked for ten more years.").then("flag", 60, 110),
                choose("Look for ships", "Go from company to company with the model under your arm.")
                    .pay(14, 0).odds(45, Abroad, &[(Did("harbour_small"), 12, "a small harbour fills sooner")], &[For(Income, 8, 1800), Mood(Of::Business, 5)], &[Mood(Of::Business, -3)])
                    .told("You went looking for ships.")
                    .fates(("harbour_ships", "Two lines signed, and on some days there is a queue."), ("harbour_smoke", "Many captains came to look, and admired the cranes.")).then("flag", 80, 130),
            ]).act(Act::Turn),
        step("pier", "The Neighbour's Harbour", "boat",
            "{friend} has built its deep harbour a day's sail away, in another country. The large ships go there now. At {port} the repaired pier is full of small ones, and of people who fish between them. Your business leaders have hung a picture of the other harbour in their club, with a black ribbon.",
            &[
                choose("Make the small pier the cheapest", "No customs on Mondays, no questions about fish.")
                    .does(&[Mood(Of::Business, 5), For(Income, 4, 1400), Now(Administration, -2)]).mark("harbour_monday").told("You abolished customs on Mondays.").then("offer", 80, 130),
                choose("Dig the channel yourselves", "Every citizen gives a day. You begin.")
                    .odds(45, Home, &[], &[Legit(6), Mood(Of::Labour, 5), For(Income, 6, 1800)], &[Legit(-4), Now(Approval, -3)])
                    .told("You asked every citizen for one day of digging.")
                    .fates(("harbour_channel", "They dug for ninety days, and there was music."), ("harbour_shovels", "On the third day you were nearly alone with the shovels.")).then("offer", 80, 130),
                choose("Ask {friend} whether it is too late", "The little cranes must be somewhere.")
                    .does(&[With(FRIEND, 4), Now(Prestige, -4)]).mark("harbour_asked").told("You asked {friend} whether it was too late.").then("offer", 60, 110),
            ]).act(Act::Turn),
        step("flag", "The End of the Sentence", "flag",
            "Now everybody knows the end of the sentence. If a payment is late, it says, the harbour at {port} passes to the lender for seventy years. A grey ship from {friend} is already waiting outside, and it is not a merchant ship. A crowd with lamps stands on the quay, looking from the ship to you.",
            &[
                choose("Lease it for twenty years", "Not seventy, and no grey ships.")
                    .pay(16, 0).odds(45, Abroad, &[(Did("harbour_paid"), 15, "you have paid on the day"), (Did("harbour_ships"), 12, "the harbour earns its keep"), (Did("harbour_small"), 8, "you had read the appendix"), (Did("harbour_later"), -8, "you have asked for favours before")],
                        &[With(FRIEND, 3), Now(Cash, 14), Legit(3)], &[With(FRIEND, 5), Legit(-7), Unrest(5)])
                    .told("You offered twenty years instead of seventy.")
                    .fates(("harbour_twenty", "They agreed on twenty years, and on ships of other colours."), ("harbour_ninety", "They pointed to the sentence, politely, until you signed.")).then("after", 80, 140),
                choose("Refuse to hand it over", "Stand on the quay with the lamps.")
                    .does(&[With(FRIEND, -20), Trust(FRIEND, -15), Legit(8), Now(Approval, 6), Now(Cash, -14)]).mark("harbour_kept").told("You stood on the quay and refused to hand it over.").then("after", 80, 140),
                choose("Let the grey ship in", "At night, without the lamps.")
                    .does(&[With(FRIEND, 14), Now(Cash, 18), Legit(-8), Unrest(6), Now(Prestige, -6)]).mark("harbour_grey").told("You let the grey ship in by night.").then("after", 80, 140),
            ]).echo(&[
                (Did("harbour_paid"), "The first payment was on time. The second, says your treasury, will not be."),
                (Did("harbour_signed"), "It is your signature under the unfinished sentence."),
                (Did("harbour_same"), "The new translation had left the same sentence unfinished, in a different place."),
                (Did("harbour_smoke"), "Nothing else is moored there tonight."),
            ]).act(Act::Climax),
        step("offer", "Two Offers on One Table", "compass",
            "The deep harbour next door has changed hands, after a late payment, and a grey ship lies in it. Suddenly {port} is interesting. {friend} offers to buy the small pier for a sum you have to read twice. Every fishing family in {port} has sent you one fish and the same short letter: not for sale.",
            &[
                choose("Sell the pier", "It is only a pier. Read the sum again.")
                    .does(&[Now(Cash, 30), With(FRIEND, 10), Legit(-7), Mood(Of::Labour, -8), Unrest(4)]).mark("harbour_sold").told("You sold the small pier for a very large sum.").then("after", 80, 140),
                choose("Rent out one berth", "One, with a number on it, by the year.")
                    .pay(10, 0).odds(50, Abroad, &[(Did("harbour_channel"), 15, "the channel is deep, and your own people dug it"), (Did("harbour_asked"), -10, "you have already asked them once")], &[Now(Cash, 12), With(FRIEND, 4), Now(Prestige, 3)], &[With(FRIEND, -7), Now(Prestige, -2)])
                    .told("You offered to rent out one berth.")
                    .fates(("harbour_berth", "They took it, and pay every January."), ("harbour_offended", "They had meant all of it or none.")).then("after", 80, 140),
                choose("Send back a fish", "With a short letter.")
                    .does(&[With(FRIEND, -8), Legit(6), Mood(Of::Labour, 6), Now(Approval, 3)]).mark("harbour_fish").told("You answered {friend} with a fish and a short letter.").then("after", 80, 140),
            ]).echo(&[
                (Did("harbour_monday"), "On Mondays you can cross the bay at {port} from deck to deck."),
                (Did("harbour_shovels"), "Your shovel still leans against the customs house, and people touch it for luck."),
            ]).act(Act::Climax),
        step("after", "Little Cranes", "path",
            "The model stands in your office again. Another friendly country has brought a new one: an airport this time, with little lights that really work. The appendix has ninety-one pages. Your officials ask who should read it, and in which language, and how far.",
            &[
                choose("Read all of it, aloud", "In public, to the last full stop.")
                    .pay(6, 0).does(&[Legit(4), Now(Administration, 2), With(FRIEND, -2), Mood(Of::Business, -2)]).told("You had every page read aloud. On page sixty somebody laughed, and that page was taken out."),
                choose("Sign, but for cash", "Payable in fish, copper or coffee, and never in land.")
                    .does(&[For(Income, 5, 1400), With(FRIEND, 2), Now(Prestige, -1)]).told("You signed, with one rule: nothing is ever paid in land."),
                choose("Send the little lights back", "Keep the cranes, as a reminder.")
                    .does(&[Mood(Of::Business, -4), Now(Approval, 2)]).told("You sent the little lights back. Children of visitors play with the cranes."),
            ]).echo(&[
                (Did("harbour_twenty"), "At {port} the ships are white, red and green, and the lease hangs in the customs house."),
                (Did("harbour_ninety"), "A fence runs through {port} now, and the clocks behind it show another time."),
                (Did("harbour_kept"), "The court abroad has ruled against you twice. The lamps are lit on the quay every year."),
                (Did("harbour_grey"), "There are three grey ships now, and a very good bakery that sells nothing you know."),
                (Did("harbour_sold"), "The families of {port} have moved to the next bay and taken their short letters with them."),
                (Did("harbour_berth"), "Berth number one has a red number, and its rent pays for the school at {port}."),
                (Did("harbour_offended"), "Nobody has made an offer for {port} since, and the fishing is excellent."),
                (Did("harbour_fish"), "The letter has been framed. The fish has not."),
            ]).act(Act::Aftermath),
    ]).grows(&[
        ("foreign_service", "You looked for friends abroad, and one of them builds harbours."),
        ("export_offensive", "You had more to sell than your old pier could carry."),
    ]).stirred(&[("poor", "Your country could not pay for a harbour, and {friend} knew it."), ("in_debt", "You owed too much to build a harbour yourself, and {friend} knew it.")]).about(&[P::Friend, P::Port]),

    // ---- A guest with a warrant -------------------------------------------------------
    chain("line_guest", "The Guest in Room Nine", System(ANY), &[], &[
        step("list", "The Guest List", "scroll",
            "A conference will bring thirty leaders to {capital}. The list has one name too many. A former general from {near} has been invited to speak about peace, and in {friend} a judge has signed a warrant for him, for something that happened to a village. He has accepted. He asks for a quiet room, on the ninth floor.",
            &[
                choose("Withdraw the invitation", "A clerical error, very sorry.")
                    .does(&[With(NEAR, -7), With(FRIEND, 4), Now(Prestige, -1)]).mark("guest_error").told("You withdrew the invitation and called it a clerical error.").then("lobby", 50, 90),
                choose("Let him come", "A conference about peace needs people who have been at war.")
                    .does(&[With(NEAR, 5), With(FRIEND, -5), Mood(Of::Civic, -4)]).mark("guest_welcome").told("You let the general come.").then("lobby", 50, 90),
                choose("Promise him his safety in writing", "Then ask what he will bring for it.")
                    .pay(8, 0).odds(50, Abroad, &[], &[Now(Prestige, 4), With(NEAR, 6)], &[With(FRIEND, -8), Mood(Of::Civic, -4)])
                    .told("You promised the general his safety in writing.")
                    .fates(("guest_map", "He brought a map, with the villages marked on it."), ("guest_letter", "He brought your letter, and showed it to everybody.")).then("lobby", 50, 90),
            ]).act(Act::Opening),
        step("lobby", "A Woman with a Photograph", "users",
            "The conference has begun. In the lobby of the hotel stands a woman with a photograph of a street, and she has been standing there since morning. The names of those who lived in it are on the back. The security service wants to know whether she is a danger. The general has taken room nine, invited or not, and is having breakfast sent up.",
            &[
                choose("Bring her a chair", "And see to it that she is not moved.")
                    .does(&[Mood(Of::Civic, 6), With(NEAR, -4), Legit(2)]).mark("guest_chair").told("You had a chair brought for the woman in the lobby.").then("lift", 30, 60),
                choose("Ask her to wait outside", "It is a conference. There are flags to look at.")
                    .does(&[Mood(Of::Civic, -6), With(NEAR, 3)]).mark("guest_outside").told("You asked the woman to wait outside.").then("lift", 30, 60),
                choose("Look at the photograph", "Sit down next to her. Turn it over.")
                    .pay(5, 0).does(&[Legit(3), With(NEAR, -3), Now(Prestige, 1)]).mark("guest_names").told("You sat down in the lobby and read the names.").then("lift", 30, 60),
            ]).echo(&[
                (Did("guest_error"), "The general has come as a tourist, with a large hat."),
                (Did("guest_letter"), "Your letter lies on the reception desk, for anybody to read."),
            ]).act(Act::Turn),
        step("lift", "The Lift Has Stopped at Nine", "gavel",
            "At seven in the evening a judge of your own signed the warrant from {friend}. Two police officers stand on the ninth floor, on the left of the door. Four bodyguards from {near} stand on the right. The lift has been stopped. In the ballroom thirty leaders are waiting for soup, and somebody has started to count the empty chairs.",
            &[
                choose("Let the judge's order stand", "Go up yourself, by the stairs.")
                    .odds(50, Home, &[(Did("guest_chair"), 8, "the whole lobby stands behind you"), (Did("guest_names"), 12, "you know the names by heart"), (Did("guest_letter"), -15, "your own promise is on the desk"), (Did("guest_map"), -10, "you gave him your word")],
                        &[Now(Prestige, 8), Legit(6), With(FRIEND, 8), With(NEAR, -14)], &[Now(Prestige, -6), With(NEAR, -16), Now(Tension, 3)])
                    .told("You went up the stairs to room nine.")
                    .fates(("guest_arrested", "He came out with his hat in his hand, and asked for his breakfast to be paid."), ("guest_shots", "The lift doors have four holes in them.")).then("after", 80, 140),
                choose("Send the lift down to the garage", "A car, an aerodrome, a slow police officer.")
                    .does(&[With(NEAR, 9), With(FRIEND, -10), Mood(Of::Civic, -9), Legit(-5)]).mark("guest_garage").told("You sent the lift down to the garage.").then("after", 80, 140),
                choose("Ask {near} to call him home", "Its government has lawyers too, and a name to lose.")
                    .pay(18, 0).odds(40, Abroad, &[(Did("guest_map"), 15, "they have seen the map"), (Did("guest_error"), 6, "you had withdrawn the invitation")], &[Now(Prestige, 6), With(NEAR, 4), With(FRIEND, 3)], &[With(NEAR, -5), With(FRIEND, -5), Now(Prestige, -3)])
                    .told("You asked {near} to call its general home, for a trial.")
                    .fates(("guest_home", "It sent an aeroplane, two judges and an apology."), ("guest_dawn", "By dawn nobody had answered, and he had left by the kitchen.")).then("after", 80, 140),
            ]).echo(&[
                (Did("guest_outside"), "The woman whom you sent outside is standing under the window of room nine, in the rain, with half of {capital}."),
            ]).act(Act::Climax),
        step("after", "Checking Out", "envelope",
            "The hotel has sent you the bill for room nine. It includes nineteen breakfasts and one photograph, forgotten or left behind. The conference is remembered for something that was not on the programme. Next year's invitations have to go out, and your protocol office asks for a rule.",
            &[
                choose("Nobody with a warrant", "Friend, neighbour or founder of the feast.")
                    .does(&[Legit(4), Mood(Of::Civic, 6), With(NEAR, -4)]).told("You made it a rule. The next conference was smaller, and somebody was missing from every table."),
                choose("Everybody who talks", "Peace is not made with people of good reputation.")
                    .does(&[Now(Prestige, 3), With(NEAR, 4), Mood(Of::Civic, -5)]).told("You invited everybody who talks. The ninth floor is booked for years."),
                choose("Hold it somewhere else", "Another city, another hotel, another year.")
                    .does(&[Now(Prestige, -3), Now(Influence, 5)]).told("You let another capital have the conference, with your best wishes and the seating plan."),
            ]).echo(&[
                (Did("guest_arrested"), "The trial in {friend} has begun, and the photograph is exhibit one."),
                (Did("guest_shots"), "The lift is still out of order, and guests ask to see it."),
                (Did("guest_garage"), "The slow police officer has been promoted, and nobody in {capital} greets him."),
                (Did("guest_home"), "In {near} schoolchildren have begun to learn the name of the village."),
                (Did("guest_dawn"), "The kitchen staff have been asked by four newspapers what he ate."),
            ]).act(Act::Aftermath),
    ]).grows(&[("summit_circuit", "You brought governments together, and somebody came whom others were looking for.")]).stirred(&[("bound", "You had signed a treaty, and your capital began to look like a place where people meet."), ("shaken", "You had ended a quarrel abroad, and others asked you to show them how.")]).about(&[P::Friend, P::Near]),

    // ---- An enemy across the table ----------------------------------------------------
    chain("line_table", "The Table in the Middle", System(ANY), &[], &[
        step("note", "A Note under the Door", "envelope",
            "{capital} and {rival} do not speak, officially. Unofficially, somebody has pushed a note under the door of one of your embassies. It proposes a meeting between two old professors, in a boarding house by a lake, about bird migration. The professors are real. One of them used to run the secret service of {rival}.",
            &[
                choose("Send a professor", "Preferably one who knows birds as well.")
                    .pay(6, 0).does(&[With(RIVAL, 4), Trust(RIVAL, 3), Mood(Of::Security, -2)]).mark("table_birds").told("You sent a professor to talk about birds.").then("lake", 70, 120),
                choose("Read the note out in public", "Let them explain it.")
                    .does(&[With(RIVAL, -7), Trust(RIVAL, -6), Now(Approval, 3), Now(EliteSupport, 3)]).mark("table_public").told("You read the note out in public.").then("border", 50, 90),
                choose("Answer with a note of your own", "Yes, but in {town}, and no birds.")
                    .odds(50, Abroad, &[], &[With(RIVAL, 5), Now(Prestige, 2)], &[With(RIVAL, -3)])
                    .told("You invited them to {town} instead.")
                    .fates(("table_town", "Three men with the same umbrella got off the bus at {town}."), ("table_no", "They answered that it would be the lake or nothing, and you sent a professor to the lake.")).then("lake", 70, 120),
            ]).act(Act::Opening),
        step("lake", "Nine Days and One Chess Set", "handshake",
            "It has gone on for nine days. They have agreed about prisoners, a road and the price of fish. They have not agreed on who apologises first. In the evenings they play chess. Now a reporter has rented a room across the landing, and {circle} would like to know why nobody was told that there was anything to know.",
            &[
                choose("Tell {circle} the truth", "And ask for a week.")
                    .odds(50, Circle, &[], &[Loyal(2), Now(EliteSupport, 2)], &[Loyal(-5), Now(EliteSupport, -6)])
                    .told("You told {circle} about the talks.")
                    .fates(("table_week", "You were given a week, and a list of things not to give away."), ("table_told", "By evening it was in three papers, each with a different place.")).then("bridge", 50, 90),
                choose("Rent the room across the landing", "And every other room in the house.")
                    .pay(4, 3).does(&[Trust(RIVAL, 4), Now(Administration, 1), Now(EliteSupport, -2)]).mark("table_rooms").told("You rented the whole boarding house.").then("bridge", 60, 110),
                choose("Bring the professors home", "Before it can be called a negotiation.")
                    .does(&[With(RIVAL, -5), Now(EliteSupport, 3), Now(Prestige, -1)]).mark("table_home").told("You called your professor home in the middle of a game.").then("bridge", 60, 110),
            ]).act(Act::Turn),
        step("border", "A Shepherd and Thirty Sheep", "crosshair",
            "After your speech {rival} has recalled its last diplomat. A week later its patrol has detained a shepherd of yours with thirty sheep, or your patrol has detained theirs; the accounts agree only on the sheep. In {town} people have begun to buy candles and rice. The note had been serious: the two professors have met after all, and have begun a game of chess.",
            &[
                choose("Send the sheep back", "With a ribbon, and a professor.")
                    .does(&[With(RIVAL, 6), Now(EliteSupport, -4), Now(Prestige, 1)]).mark("table_sheep").told("You sent thirty sheep across the line, with ribbons.").then("bridge", 60, 110),
                choose("Move two divisions closer", "So that they count more than sheep.")
                    .pay(0, 9).does(&[Now(Readiness, 5), With(RIVAL, -8), Now(Tension, 3)]).mark("table_divisions").told("You moved two divisions towards the line.").then("bridge", 50, 90),
                choose("Say that it is about sheep", "Which it is, if everybody wants it to be.")
                    .does(&[Now(Prestige, -2), With(RIVAL, 2)]).mark("table_calm").told("You said that it was about sheep.").then("bridge", 60, 100),
            ]).act(Act::Turn),
        step("bridge", "Half a Bridge", "path",
            "There is a place where your side and theirs can each walk forty steps and meet. The leader of {rival} is ready to walk them, tomorrow at ten, without a coat and without a speech. Your generals say that it is a trap. Theirs say the same. The chessboard has been carried there in the night, with the unfinished game still on it.",
            &[
                choose("Walk the forty steps", "Without a coat.")
                    .odds(50, Abroad, &[(Did("table_birds"), 10, "the professors have prepared every word"), (Did("table_rooms"), 10, "nothing has leaked"), (Did("table_told"), -8, "everybody has been warned against it"), (Did("table_divisions"), -12, "two divisions are watching"), (Did("table_sheep"), 10, "they still talk about the ribbons")],
                        &[With(RIVAL, 22), Trust(RIVAL, 12), Now(Prestige, 9), Now(Tension, -4)], &[With(RIVAL, -10), Now(Prestige, -5), Now(EliteSupport, -5)])
                    .told("You walked the forty steps.")
                    .fates(("table_hands", "You shook hands for ten seconds, and both of you looked at the board."), ("table_alone", "You stood in the middle for twenty minutes, alone, in the wind.")).then("after", 80, 140),
                choose("Send the professor again", "Same coat, same birds, one more question.")
                    .does(&[With(RIVAL, 8), Trust(RIVAL, 4), Now(Prestige, -1)]).mark("table_professor").told("You sent the professor to walk them for you.").then("after", 80, 140),
                choose("Do not go", "There will be other bridges.")
                    .does(&[With(RIVAL, -8), Now(EliteSupport, 5), Loyal(3), Mood(Of::Security, 4)]).mark("table_stayed").told("You did not go to the bridge.").then("after", 70, 120),
            ]).echo(&[
                (Did("table_week"), "The list of things not to give away has eight points, and you know which one it is about."),
                (Did("table_home"), "On the board it is still your move."),
                (Did("table_calm"), "The shepherd has offered to walk in front, and to bring the dog."),
                (Did("table_town"), "The three umbrellas are already standing on the other side."),
                (Did("table_no"), "Nobody on their side has forgotten that you wanted them to come to {town}."),
            ]).act(Act::Climax),
        step("after", "Your Move", "target",
            "A postcard has come from {rival}, with a chess move on it and nothing else. It is a good move. Your professor thinks for a week, and says that the game could be drawn, if both sides wish. The road, the prisoners and the price of fish are still on a list, in two handwritings.",
            &[
                choose("Offer the draw", "The road, the prisoners and the fish, in one treaty.")
                    .pay(12, 0).does(&[With(RIVAL, 10), Trust(RIVAL, 8), Now(EliteSupport, -5), Mood(Of::Business, 5)]).told("You offered a draw. The first lorry on the road carried fish, and two brass bands."),
                choose("Play on by post", "One move a month. There is time.")
                    .does(&[With(RIVAL, 3), Now(Influence, 4), Now(EliteSupport, -2)]).told("You play on by post. The stamps have become collectors' items on both sides."),
                choose("Take the queen", "It stands open, and nobody would have hesitated in your place.")
                    .does(&[With(RIVAL, -10), Now(Approval, 3), Loyal(4), Now(EliteSupport, 4)]).told("You took the queen, and published the game. There have been no more postcards."),
            ]).echo(&[
                (Did("table_hands"), "The ten seconds have been turned into a stamp, a mural and a brand of tea."),
                (Did("table_alone"), "The picture of you alone on the bridge is admired abroad and sold as a poster."),
                (Did("table_professor"), "The two professors have published a book. It is about birds, and nobody believes it."),
                (Did("table_stayed"), "Nobody has carried the board away. It has rained on it, and the king has begun to lean."),
            ]).act(Act::Aftermath),
    ]).grows(&[
        ("summit_circuit", "You wanted governments to talk to each other, and somebody asked whether that included your own."),
        ("foreign_service", "You looked for new doors abroad, and a note was pushed under one of them."),
    ]).stirred(&[("cold_border", "You and {rival} had not been on speaking terms for so long that somebody grew tired of it.")]).about(&[P::Rival, P::Town]),
];
