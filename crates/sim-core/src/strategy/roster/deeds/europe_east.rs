//! What the policies of eastern and south-eastern European countries set off.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("deed_rails", "The Town at the End of the Rails", Nation("RUS"), &[Makes(Good::Oil, 3)], &[
        step("stop", "Kilometre 9,001", "path",
            "New rails have reached a town in the Far East where no train had ever been. The first one arrived with a minister, a choir and a wagon of tangerines. It was meant to leave again an hour later. Half the town was sitting in it, with suitcases. They had waited for forty years, said an old woman to the minister, but not for tangerines.",
            &[
                choose("Let them go", "And give a house to anybody who comes the other way.")
                    .pay(0, 7).does(&[Now(Approval, 3), Mood(Of::Labour, 3), Mood(Of::Security, -3)]).mark("rails_houses").told("You let them go, and promised a house to anybody who came the other way.").then("winter", 80, 130),
                choose("Double the wages there", "For everybody who gets off again.")
                    .pay(0, 12).does(&[Mood(Of::Labour, 7), For(Income, 2, 900)]).mark("rails_wages").told("You doubled the wages at kilometre 9,001.").then("winter", 80, 130),
                choose("Sell no tickets back", "For the time being. For technical reasons.")
                    .does(&[Mood(Of::Civic, -6), Mood(Of::Labour, -5), Loyal(3)]).mark("rails_tickets").told("You had no tickets sold back from kilometre 9,001.").then("winter", 60, 100),
            ]).act(Act::Opening),
        step("winter", "Fifty-One below Zero", "mountains",
            "The boiler house of the town has failed at fifty-one degrees below zero. The spare part was delivered in summer. It is in the governor's sauna. Two thousand people have moved into the station and the wagons, where the locomotive keeps them warm. It has fuel for three days. The governor reports by telegram that the situation is under control and the sauna is out of order.",
            &[
                choose("Dismiss the governor by telegram", "And have the part carried across the street.")
                    .does(&[Now(Approval, 4), Loyal(-6), Now(EliteSupport, -6)]).mark("rails_sauna").told("You dismissed the governor by telegram.").then("spring", 60, 110),
                choose("Fly in a new boiler", "And ask no questions until it is warm.")
                    .pay(0, 6).does(&[Loyal(2), Now(Approval, 1), Legit(-1)]).mark("rails_boiler").told("You had a new boiler flown in, and asked no questions.").then("spring", 60, 110),
            ]).act(Act::Turn),
        step("spring", "A Government in a Dining Car", "users",
            "It is spring, and the town is no longer sending its taxes to the capital. It elected a council in the dining car during the cold, and the council has not stopped meeting. It has repaired the school, opened a border market with China, and issued a timetable of its own. Your security service calls this separatism. The council calls it Tuesday.",
            &[
                choose("Go there by train", "Seven days there. Take a seat in the dining car.")
                    .odds(50, Home, &[(Did("rails_sauna"), 14, "the town still tells the story of your telegram"), (Did("rails_houses"), 8, "new people have come and got off"), (Did("rails_tickets"), -14, "nobody has forgotten the tickets")],
                        &[Legit(9), Now(Approval, 5), For(Income, 5, 1400)], &[Legit(-4), Loyal(-6), Now(Prestige, -3)])
                    .told("You went to kilometre 9,001 by train.")
                    .fates(("rails_tea", "After nine glasses of tea they agreed to pay two thirds of the taxes, and to send a timetable."), ("rails_uncoupled", "In the night somebody uncoupled your carriage.")).then("after", 80, 140),
                choose("Send the choir back, with troops", "Order also has its timetable.")
                    .does(&[Loyal(6), Mood(Of::Security, 5), Legit(-6), Unrest(4), Mood(Of::Civic, -6)]).mark("rails_troops").told("You sent troops to the dining car.").then("after", 70, 120),
                choose("Allow it, everywhere", "Every town may have a dining car.")
                    .does(&[Legit(6), Loyal(-9), Mood(Of::Civic, 9), Now(Administration, -3)]).mark("rails_everywhere").told("You allowed every town a council like the one in the dining car.").then("after", 80, 140),
            ]).echo(&[
                (Did("rails_wages"), "The doubled wages have been collected into a common purse."),
                (Did("rails_boiler"), "In the sauna the old spare part is still doing excellent work."),
            ]).act(Act::Climax),
        step("after", "The Rails Go On", "map",
            "Your engineers would like to build on, another eight hundred kilometres, to a bay where there is nothing at all. The old woman with the suitcase has written to you. She did travel to the capital. It was very loud there, she writes, and nobody knew when the boiler would fail. She is back, and asks whether the people at the bay have been asked yet, as soon as there are any.",
            &[
                choose("Build on, and ask first", "Boiler house, school, dining car, and then the rails.")
                    .pay(0, 16).does(&[For(Income, 8, 1800), Mood(Of::Labour, 5), Now(Prestige, 3)]).told("The rails go on, and the dining car travelled ahead of them."),
                choose("Stop here", "Some towns are an end of the line, and proud of it.")
                    .does(&[Now(Influence, 5), Mood(Of::Business, -3)]).told("The rails end at kilometre 9,001. There is a buffer there, with flowers."),
            ]).echo(&[
                (Did("rails_tea"), "The two thirds arrive on time, with a jar of pickled mushrooms."),
                (Did("rails_uncoupled"), "Your carriage is the town's library now."),
                (Did("rails_troops"), "The soldiers are still there, and half of them are engaged."),
                (Did("rails_everywhere"), "Four hundred towns have a dining car by now, and two of them have a train."),
            ]).act(Act::Aftermath),
    ]).grows(&[("export_offensive", "You wanted to live from more than oil and gas, and the rails were laid before the factories."), ("rus_far_east", "You set out to develop the Far East, and the rails reached places that maps had left blank.")]),

    chain("deed_band", "The Brass Band of Pit Seven", Nation("POL"), &[Makes(Good::Coal, 1)], &[
        step("note", "The Tuba Stays Below", "music",
            "Pit Seven in Silesia has a brass band older than the republic. It has played at every wedding, strike and funeral for a hundred and ten years. The plan for the mines has now reached Pit Seven, and the bandmaster has replied in his own way. The band went down with the morning shift, in full uniform, and has been playing at six hundred metres ever since.",
            &[
                choose("Go down and listen", "Uniform optional, helmet compulsory.")
                    .pay(8, 0).does(&[Mood(Of::Labour, 6), Legit(1), Mood(Of::Business, -3)]).mark("band_listened").told("You went down to Pit Seven and listened to the band.").then("lift", 50, 90),
                choose("Send down a mediator", "One who can read music.")
                    .odds(50, Desk, &[], &[Mood(Of::Labour, 4), Mood(Of::Business, 2)], &[Mood(Of::Labour, -5)])
                    .told("You sent a mediator down to Pit Seven.")
                    .fates(("band_mediator", "He was given a triangle and has been making progress."), ("band_triangle", "He was given a triangle and has not been heard since.")).then("lift", 50, 90),
                choose("Switch off the lift", "In the evening they will want to come up.")
                    .does(&[Mood(Of::Labour, -8), Mood(Of::Business, 3)]).mark("band_switched").told("You had the lift of Pit Seven switched off.").then("lift", 40, 70),
            ]).act(Act::Opening),
        step("lift", "Every Pit Has an Orchestra", "megaphone",
            "In twenty-two pits people are now playing underground. Radio stations broadcast it at noon. The wives stand at the shafts and lower soup in buckets, and a cardinal has asked for a hymn. The coal from Pit Seven costs more than the coal from the other side of the world. Everybody knows it, the band included, and nobody has a tune for it.",
            &[
                choose("Say the number out loud", "What a tonne costs, and what a miner's year at school would.")
                    .does(&[Legit(3), Mood(Of::Labour, -3), Mood(Of::Business, 3)]).mark("band_number").told("You told the pits what a tonne of their coal costs.").then("gas", 50, 90),
                choose("Promise that no pit will close", "Not one, as long as you are in office.")
                    .does(&[Mood(Of::Labour, 9), Mood(Of::Business, -6), For(Income, -5, 900)]).mark("band_promise").told("You promised that no pit would close.").then("gas", 60, 110),
            ]).act(Act::Turn),
        step("gas", "The Music Has Stopped", "warning",
            "At ten past four the music from Pit Seven broke off in the middle of a bar. There is gas on the lower level. Thirty-one musicians and forty miners are behind a fall of rock. The rescuers can hear knocking, and one of them says that it is in three-four time. The mine's owner advises flooding the level before the whole seam burns. You have an hour.",
            &[
                choose("Dig towards the knocking", "By hand, in turns, all of them.")
                    .odds(50, Home, &[(Did("band_listened"), 10, "you know the gallery, you have stood in it"), (Did("band_switched"), -14, "the lift has not been serviced since you switched it off"), (Did("band_mediator"), 8, "your mediator is on the other side, and knocks back")],
                        &[Now(Approval, 9), Legit(8), Mood(Of::Labour, 9)], &[Now(Approval, -6), Legit(-6), Mood(Of::Labour, -7)])
                    .told("You had them dig towards the knocking.")
                    .fates(("band_waltz", "They came up at dawn, one after another, and the last one carried the tuba."), ("band_silence", "At dawn they reached the gallery. Nine had stopped knocking.")).then("after", 90, 150),
                choose("Ask the neighbours for their drill", "The best one stands across the border, two hours away.")
                    .pay(6, 6).does(&[With("DEU", 6), Now(Prestige, 2), Now(Approval, 4), Mood(Of::Labour, 4), Legit(-2)]).mark("band_drill").told("You sent for the drill from across the border.").then("after", 90, 150),
            ]).echo(&[
                (Did("band_triangle"), "Somewhere among the knocks there is a triangle."),
                (Did("band_number"), "Nobody up here is talking about the price of a tonne."),
                (Did("band_promise"), "Pit Seven would have been closed by now, if you had not promised."),
            ]).act(Act::Climax),
        step("after", "The Bandmaster's Letter", "envelope",
            "The bandmaster has written to you. They have talked it over, he says, in the hospital garden, and voted. Nobody wants to send his son down any more. What they want is a hall with decent acoustics, for the hundred and ten years, and work that lets a man come home before the soup is cold. There is a page of music with it, unsigned.",
            &[
                choose("Build the hall in the shaft tower", "And a school beside it, with a workshop in every trade but one.")
                    .pay(6, 12).does(&[Mood(Of::Labour, 9), Legit(4), For(Income, 4, 1800)]).told("The hall is in the old shaft tower. The acoustics are excellent, and the lift goes only up."),
                choose("Have the music played", "At the next state ceremony. The rest will take time.")
                    .does(&[Now(Approval, 2), Mood(Of::Labour, -3)]).told("The piece was played at a state ceremony. It ends in the middle of a bar."),
            ]).echo(&[
                (Did("band_waltz"), "The tuba has a dent the size of a fist, and the player refuses to have it mended."),
                (Did("band_silence"), "Nine chairs are left empty whenever they play."),
                (Did("band_drill"), "The drillers from across the border come to every concert, and sit in the front row."),
            ]).act(Act::Aftermath),
    ]).grows(&[
        ("pol_retrain", "You told the miners that they would learn a new trade."),
        ("pol_keep_pits", "You told the miners that the pits would stay, and they began to ask for how long."),
    ]),

    chain("deed_auction", "An Auction on Television", Nation("UKR"), &[Makes(Good::Steel, 4)], &[
        step("bid", "One Bidder and His Cousin", "coins",
            "An old steelworks on the Dnipro is to be sold, and there are two sealed offers. One is from a businessman who owns a brewery, a bank and the opinions of several important people. The other is from his cousin. They differ by one hryvnia. A clerk in the privatisation office has quietly added a third envelope, from abroad, for twice the sum.",
            &[
                choose("Open all three on television", "On Saturday evening, after the weather.")
                    .does(&[Mood(Of::Civic, 6), Now(EliteSupport, -7), Legit(3)]).mark("auction_saturday").told("You had the three offers opened on television.").then("hammer", 50, 90),
                choose("Sell to the cousin", "He offered one hryvnia more.")
                    .does(&[Now(Cash, 5), Now(EliteSupport, 6), Mood(Of::Civic, -7)]).mark("auction_cousin").told("You sold the steelworks to the cousin.").then("hammer", 60, 110),
                choose("Withdraw the works from sale", "Until somebody has a cousin with better arithmetic.")
                    .does(&[Mood(Of::Labour, 4), Mood(Of::Business, -5)]).mark("auction_withdrawn").told("You withdrew the steelworks from sale.").then("hammer", 60, 110),
            ]).act(Act::Opening),
        step("hammer", "The Clerk's Flat", "search",
            "The clerk with the third envelope came home to find his flat empty, down to the light bulbs. Only his television had been left, switched on, showing the businessman's channel. There his face can be seen every evening beside the word traitor. He has put on his good suit and gone to work on foot, and reporters now walk beside him, a few more each day.",
            &[
                choose("Walk with him one morning", "In a good suit.")
                    .pay(8, 0).does(&[Legit(5), Now(EliteSupport, -4), Mood(Of::CivilService, 5)]).mark("auction_walk").told("You walked to work with the clerk.").then("night", 60, 110),
                choose("Give him two guards", "And no statement.")
                    .pay(0, 1).does(&[Mood(Of::CivilService, 2), Now(EliteSupport, -2)]).mark("auction_guards").told("You gave the clerk two guards.").then("night", 60, 110),
                choose("Transfer him for his own safety", "To the archive of river depths.")
                    .does(&[Now(EliteSupport, 4), Mood(Of::CivilService, -6), Legit(-3)]).mark("auction_archive").told("You transferred the clerk to the archive of river depths.").then("night", 50, 90),
            ]).act(Act::Turn),
        step("night", "Blast Furnace Number Two", "fire",
            "Men with crowbars and no badges have occupied the steelworks tonight, with a court order from a town that does not exist. The steelworkers have blocked the furnace hall with a crane. If furnace number two goes cold, it will never burn again. The police chief of the region is on holiday, on the businessman's yacht. Both sides are telephoning you.",
            &[
                choose("Send the police of another region", "By night, by bus, in plain sight.")
                    .odds(50, Desk, &[(Did("auction_walk"), 12, "officials have seen that you stand by them"), (Did("auction_cousin"), -14, "you sold it to them yourself"), (Did("auction_archive"), -8, "no official wants to be next")],
                        &[Legit(8), Now(EliteSupport, -6), Mood(Of::Labour, 7)], &[Legit(-6), Unrest(6), Now(EliteSupport, -4)])
                    .told("You sent the police of another region to the steelworks.")
                    .fates(("auction_furnace", "The men with the crowbars were gone by breakfast, and number two was still burning."), ("auction_cold", "The buses were stopped at a bridge, and by breakfast number two was cold.")).then("after", 80, 140),
                choose("Offer the businessman a bargain", "The works for him, the television channel for the state.")
                    .pay(18, 0).does(&[Now(EliteSupport, 5), Now(Approval, 3), Legit(-5), Mood(Of::Labour, -4)]).mark("auction_bargain").told("You exchanged a steelworks for a television channel.").then("after", 80, 140),
                choose("Give the works to its workers", "A share for everybody who is standing behind the crane.")
                    .does(&[Mood(Of::Labour, 11), Mood(Of::Business, -8), Now(EliteSupport, -7)]).mark("auction_shares").told("You gave the steelworks to the people behind the crane.").then("after", 80, 140),
            ]).echo(&[
                (Did("auction_saturday"), "Half of the country remembers the third envelope from television."),
                (Did("auction_cousin"), "The cousin has paid for the works, and these men have come to take delivery."),
                (Did("auction_withdrawn"), "The works still belongs to the state, which nobody in there seems to have noticed."),
                (Did("auction_guards"), "The clerk has gone to the works with his two guards, and is standing at the gate."),
            ]).act(Act::Climax),
        step("after", "The List", "scroll",
            "The clerk has handed in a list. On it are nine hundred factories, mines and harbours that were sold in ten years, each with the price, the buyer, and what it was worth. He has written in pencil, so that you can change something. A commission would like to discuss it on a day when nobody is there. The businessman would like to buy the pencil.",
            &[
                choose("Print the list", "In ink, in every newspaper, and begin at the top.")
                    .pay(10, 0).does(&[Legit(7), Mood(Of::Civic, 8), Now(EliteSupport, -9), Mood(Of::Business, -3)]).told("The list has been printed in ink. Number four has already brought something back."),
                choose("Draw a line under it", "From here on, honestly. What was, was.")
                    .does(&[Now(EliteSupport, 6), Mood(Of::Business, 4), Legit(-4)]).told("You drew a line under the list. The clerk has kept a copy, and the pencil."),
            ]).echo(&[
                (Did("auction_furnace"), "Furnace number two is painted yellow and blue, and has a birthday."),
                (Did("auction_cold"), "Sparrows nest in furnace number two."),
                (Did("auction_bargain"), "The channel shows the news now, and nobody can get used to it."),
                (Did("auction_shares"), "The first meeting of thirteen thousand owners lasted for two days, and chose a manager who can weld."),
            ]).act(Act::Aftermath),
    ]).grows(&[
        ("ukr_open_sale", "You promised that the great works would be sold in the open."),
        ("ukr_friendly_sale", "You sold the great works among friends, and one friend had a cousin."),
    ]),

    chain("deed_fourteen", "Number Fourteen", Nation("TUR"), &[Over(G::Towns, 50)], &[
        step("sand", "Shells in the Concrete", "house",
            "Your inspectors are testing every apartment house along the fault line. At number fourteen in a street in Istanbul one of them scraped a pillar with a key, and seashells fell out. The concrete was mixed with sand from the beach. Sixty families live there. The builder has put up two hundred such houses, and three football grounds, and is a generous friend of your government.",
            &[
                choose("Clear number fourteen", "Tonight, sixty families, into hotels.")
                    .pay(0, 4).does(&[Now(Approval, 2), Now(EliteSupport, -3)]).mark("fourteen_cleared").told("You had number fourteen cleared overnight.").then("two_hundred", 50, 90),
                choose("Publish the inspector's list", "All two hundred addresses.")
                    .does(&[Mood(Of::Civic, 6), Mood(Of::Business, -8), Now(EliteSupport, -5)]).mark("fourteen_list").told("You published two hundred addresses.").then("two_hundred", 50, 90),
                choose("Ask the builder to repair it", "He has given his word, and a football ground.")
                    .does(&[Now(EliteSupport, 4), Legit(-4)]).mark("fourteen_word").told("You accepted the builder's word that he would repair it.").then("two_hundred", 60, 110),
            ]).act(Act::Opening),
        step("two_hundred", "We Know, We Live Here", "users",
            "In the other houses people have begun to scratch at their own pillars. A grandmother keeps the shells in a jam jar. Hardly anybody moves out. Where to, they ask, and with what? The flat is all they own, and it has a view. Some tenants have painted over the inspector's red cross, neatly, in the colour of the house.",
            &[
                choose("Build new houses first", "A key for a key, in the same quarter.")
                    .pay(0, 18).does(&[Mood(Of::Labour, 7), Now(Approval, 4)]).mark("fourteen_keys").told("You began to build a new flat for every condemned one.").then("tremor", 90, 150),
                choose("Seal the houses", "With police, if necessary. The fault does not negotiate.")
                    .does(&[Now(Approval, -5), Mood(Of::Labour, -6), Now(Administration, 1)]).mark("fourteen_sealed").told("You had the condemned houses sealed.").then("tremor", 70, 120),
                choose("Hold a drill", "Whistles, helmets, a gathering place under the plane trees.")
                    .pay(3, 2).does(&[Mood(Of::Civic, 4), Mood(Of::Professionals, -2)]).mark("fourteen_drill").told("You had the quarter practise with whistles and helmets.").then("tremor", 70, 120),
            ]).act(Act::Turn),
        step("tremor", "Nine Seconds at Night", "warning",
            "At twenty to five in the morning the ground moved for nine seconds. It was not the great one. Most of the city has turned over in bed. Number fourteen has knelt down on its left side, slowly, like a camel, and four houses in the next street have not knelt but fallen. There is dust, and there are whistles. The builder's aeroplane has asked for permission to take off.",
            &[
                choose("Go and dig", "The builder's aeroplane stays on the ground.")
                    .odds(55, Desk, &[(Did("fourteen_drill"), 12, "people know where to go, and have whistles"), (Did("fourteen_sealed"), 10, "most of the houses were empty"), (Did("fourteen_word"), -14, "you had taken his word for it"), (Did("fourteen_keys"), 8, "half of the families had already moved")],
                        &[Legit(8), Now(Approval, 7), Now(EliteSupport, -5)], &[Legit(-8), Now(Approval, -7), Unrest(5)])
                    .told("You went to dig, and kept the builder's aeroplane on the ground.")
                    .fates(("fourteen_whistles", "They followed the whistles, and by evening they had found everybody."), ("fourteen_quiet", "Under two of the houses nobody whistled.")).then("after", 80, 140),
                choose("Let the aeroplane go", "It would raise questions about football grounds.")
                    .does(&[Now(EliteSupport, 5), Legit(-9), Now(Approval, -4), Mood(Of::Civic, -6)]).mark("fourteen_plane").told("You let the builder's aeroplane take off.").then("after", 70, 120),
                choose("Accept the neighbours' rescue teams", "Athens has rung first. They are already on the ferry.")
                    .does(&[With("GRC", 14), Trust("GRC", 8), Now(Approval, 4), Now(EliteSupport, -4), Mood(Of::Security, -5), Legit(-3)]).mark("fourteen_ferry").told("You accepted the rescue teams from Athens.").then("after", 80, 140),
            ]).echo(&[
                (Did("fourteen_cleared"), "Number fourteen was empty. You had cleared it."),
                (Did("fourteen_list"), "All five houses are on the list that you published, on the same page."),
            ]).act(Act::Climax),
        step("after", "The Jam Jar", "scales",
            "The builder's trial begins in a sports hall, because no courtroom is large enough. As evidence the prosecutor has put a jam jar with seashells on the table. The defence says that everybody knew: the ministry that stamped the plans, the bank that lent, the families who bought cheaply. It is hard to contradict. The judge asks whether the state wishes to say something.",
            &[
                choose("Say: we stamped them", "And open every file with a stamp on it.")
                    .pay(8, 5).does(&[Legit(8), Mood(Of::Civic, 7), Now(EliteSupport, -7), Mood(Of::CivilService, -5)]).told("You said that the state had stamped them. Four hundred officials have been asked to bring their stamps."),
                choose("Leave it to the judge", "One builder, one sentence.")
                    .does(&[Now(EliteSupport, 3), Legit(-3)]).told("One builder was sentenced. The stamps are still in use."),
            ]).echo(&[
                (Did("fourteen_whistles"), "In the front row sit sixty families, complete, with whistles round their necks."),
                (Did("fourteen_quiet"), "In the front row there are nineteen empty chairs with names on them."),
                (Did("fourteen_plane"), "The accused is missing. He sends his regards from an island."),
                (Did("fourteen_ferry"), "In the front row sit the diggers from Athens, who have come back for it."),
            ]).act(Act::Aftermath),
    ]).grows(&[("tur_quake", "You promised houses that would stand when the ground moved, and began to test those that already stood.")]),

    chain("deed_goat", "The Goats of Agathi", Nation("GRC"), &[Peace, Over(G::Wealth, 8000)], &[
        step("islet", "Sovereign Grazing", "flag",
            "On an islet between Greece and Turkey, which each side calls by a different name, live a widow and nineteen goats. She is the only taxpayer there. Last week, two swam across to the Turkish side of the strait and did not come back. She has written to you, and by the same post to Ankara, asking which of the two governments is responsible for goats.",
            &[
                choose("Answer that you are", "And send a patrol boat with hay.")
                    .does(&[Now(EliteSupport, 3), With("TUR", -5), Now(Approval, 2)]).mark("goat_hay").told("You sent a patrol boat with hay to the islet.").then("flagpole", 50, 90),
                choose("Ask Ankara for the goats", "Politely, with a description of both.")
                    .pay(6, 0).odds(55, Abroad, &[], &[With("TUR", 7), Now(Prestige, 2)], &[With("TUR", -3), Now(Approval, -2)])
                    .told("You asked Ankara politely for two goats.")
                    .fates(("goat_three", "Three came back. One of them had been a kid that nobody expected."), ("goat_note", "Ankara replied that they were its goats, and enclosed a map.")).then("flagpole", 60, 110),
                choose("Offer the widow a flat in Athens", "With a balcony. The question would settle itself.")
                    .does(&[Now(Approval, -3), With("TUR", 2), Now(EliteSupport, -4)]).mark("goat_flat").told("You offered the widow a flat in Athens.").then("flagpole", 50, 90),
            ]).act(Act::Opening),
        step("flagpole", "A Pole with Two Flags", "megaphone",
            "A yacht club has landed on the islet and put up a flag. The next day a rowing club came from the other side and put up another. The widow uses the pole for her washing. Four warships are now lying in the bay, two of each. In the evenings the crews can hear each other's radios. The goats have stopped giving milk.",
            &[
                choose("Withdraw both ships if they do", "At the same minute. The widow has a clock.")
                    .pay(9, 0).odds(50, Abroad, &[(Did("goat_three"), 12, "three goats have come back once before"), (Did("goat_hay"), -6, "they remember the patrol boat")], &[With("TUR", 8), Now(Tension, -2)], &[With("TUR", -5), Now(Tension, 2)])
                    .told("You proposed that all the ships should leave at the same minute.")
                    .fates(("goat_minute", "At noon by the widow's clock the bay was empty."), ("goat_clock", "The two sides could not agree on whose noon it was.")).then("fog", 60, 110),
                choose("Send two more", "A flag that is taken down is a map that is redrawn.")
                    .does(&[Now(Cash, -5), With("TUR", -9), Mood(Of::Security, 5), Now(Approval, 4), Now(Tension, 2)]).mark("goat_ships").told("You sent two more ships to the islet.").then("fog", 50, 90),
            ]).act(Act::Turn),
        step("fog", "Fog in the Strait", "boat",
            "In the fog one ship of yours has rammed one of theirs, or the other way round. Both are sinking. Forty-four sailors are in the water, in the same uniform of oil and foam, and nobody can tell which are whose. The widow has lit her stove and hung a lamp on the flagpole. The two admirals ask you, almost word for word, for permission to open fire.",
            &[
                choose("Forbid it, and ring Ankara", "Everybody fishes out everybody.")
                    .odds(55, Abroad, &[(Did("goat_minute"), 12, "both sides have kept to a minute once"), (Did("goat_ships"), -12, "there are too many ships in the bay"), (Did("goat_note"), -5, "their map lies on both tables")],
                        &[With("TUR", 24), Trust("TUR", 14), Now(Prestige, 8), Now(Tension, -4), Now(EliteSupport, -5)], &[With("TUR", -10), Now(Tension, 4), Now(Navy, -2), Now(EliteSupport, -5)])
                    .told("You forbade them to fire and rang Ankara.")
                    .fates(("goat_soup", "Forty-four sailors spent the night on the islet, over one pot of soup."), ("goat_shot", "Somebody had already fired by the time that Ankara answered.")).then("after", 90, 150),
                choose("Give permission", "They would not hesitate.")
                    .does(&[With("TUR", -30), Trust("TUR", -20), Now(Tension, 7), Mood(Of::Security, 8), Now(Approval, 4), Infamy(4), Now(EliteSupport, 10)]).mark("goat_fire").told("You gave the admiral permission to open fire.").then("after", 80, 140),
            ]).echo(&[
                (Did("goat_flat"), "The widow, by the way, never answered about the flat."),
                (Did("goat_clock"), "The widow's clock has stopped at the noon that nobody could agree on."),
            ]).act(Act::Climax),
        step("after", "The Name of the Islet", "compass",
            "The widow has died, at ninety-one, and has left the islet, which had been hers all along, with papers, to the goats. The papers are in order. Lawyers of both countries have read them with growing respect. As guardians she has named two people jointly: whoever governs in Athens, and whoever governs in Ankara. There is a clause about the milk.",
            &[
                choose("Accept the guardianship", "Both flags, one pole, and nobody in uniform.")
                    .pay(10, 0).does(&[With("TUR", 12), Trust("TUR", 10), Now(Prestige, 5), Now(EliteSupport, -5)]).told("The two guardians meet once a year on the islet, to count the goats. It has never taken less than two days."),
                choose("Contest the will", "Goats cannot inherit under the civil code.")
                    .does(&[With("TUR", -6), Now(EliteSupport, 5), Now(Approval, 1)]).told("The case is in its ninth year. The goats have multiplied."),
            ]).echo(&[
                (Did("goat_soup"), "Forty-four sailors in two uniforms carried her to the chapel."),
                (Did("goat_shot"), "Six sailors lie beside the chapel, under stones without a country."),
                (Did("goat_fire"), "Around the islet there are mines now, and the goats know where."),
            ]).act(Act::Aftermath),
    ]).grows(&[
        ("grc_thaw", "You made friends with the country across the strait, and there was something in between."),
        ("grc_line", "You drew a firm line across the Aegean, and it went through a pasture."),
    ]),

    chain("deed_savings", "The Box under the Bed", Nation("SRB"), &[Under(G::Wealth, 9000)], &[
        step("counter", "Forty Thousand Marks", "bank",
            "You promised to give back the savings that the banks had swallowed, and now the savers have come. First in the queue is a seamstress. She sewed in Stuttgart for twenty-six years, and has a savings book for forty thousand marks from a state that no longer exists, at a bank that no longer exists, in the currency of another country. Behind her there are four million others.",
            &[
                choose("Pay the smallest books first", "Whoever had little has waited longest.")
                    .pay(0, 14).does(&[Now(Approval, 5), Legit(4), Mood(Of::Business, -3)]).mark("savings_small").told("You paid back the smallest savings books first.").then("vault", 70, 120),
                choose("Give out bonds", "Payable in instalments until her grandchildren are grown.")
                    .does(&[Legit(-2), Now(Approval, -2), Mood(Of::Business, 3)]).mark("savings_bonds").told("You gave the savers bonds.").then("vault", 60, 110),
                choose("Find out where the money went", "It was there. Four million people brought it.")
                    .pay(8, 0).does(&[Mood(Of::Civic, 5), Now(EliteSupport, -5)]).mark("savings_search").told("You had a search begun for the savers' money.").then("vault", 60, 110),
            ]).act(Act::Opening),
        step("vault", "Trieste, Second Floor", "search",
            "The money has left tracks. It went by the suitcase, by night train, to an office on the second floor above a shoe shop in Trieste. From there it went to eight countries, and in part came home again: as a radio station, as a shopping centre, as a very large wedding. The man who carried the suitcases sells ice cream today, and would talk, if somebody would give him a passport.",
            &[
                choose("Give him the passport", "And buy two scoops.")
                    .does(&[Now(EliteSupport, -6), Mood(Of::Civic, 5), Legit(2)]).mark("savings_scoops").told("You gave the man with the suitcases a passport.").then("owners", 60, 110),
                choose("Tax the shopping centre", "Without asking what it was built from.")
                    .does(&[Now(Cash, 9), Mood(Of::Business, -5)]).mark("savings_centre").told("You taxed the shopping centre and asked no questions.").then("owners", 60, 110),
            ]).act(Act::Turn),
        step("owners", "Thursday's Guests", "users",
            "The list of those who received the suitcases is on your desk. You know many of the names. Some were ministers of the old government. Three sit in your own. One has invited you to dinner on Thursday, as he does every month, and has added by hand that old savings, like old wars, are best left under the bed. On Thursday morning a car without a number plate was standing in your street.",
            &[
                choose("Arrest them before the soup", "All on the list, on Thursday, at the table.")
                    .odds(45, Desk, &[(Did("savings_scoops"), 14, "the man with the suitcases can name every date"), (Did("savings_search"), 8, "the search has been going on for months"), (Did("savings_centre"), -10, "you have already taken their taxes")],
                        &[Legit(11), Now(Cash, 16), Now(EliteSupport, -8)], &[Legit(-7), Now(EliteSupport, -10), Unrest(6)])
                    .told("You had the guests of the Thursday dinner arrested.")
                    .fates(("savings_soup", "The soup was still warm when the last of them had been led out."), ("savings_empty", "The table had been laid, and the villa was empty.")).then("after", 80, 140),
                choose("Go to dinner and propose a bargain", "A third of it back, no names.")
                    .pay(14, 0).does(&[Now(Cash, 13), Now(EliteSupport, 3), Legit(-5), Mood(Of::Civic, -5)]).mark("savings_third").told("You went to dinner and came back with a third of the money.").then("after", 80, 140),
                choose("Put the list back in the drawer", "The car is still there in the evening.")
                    .does(&[Now(EliteSupport, 8), Legit(-9)]).mark("savings_drawer").told("You put the list back in the drawer.").then("after", 70, 120),
            ]).echo(&[
                (Did("savings_small"), "Two million small books have been paid, and the owners of the large ones are asking who had them."),
                (Did("savings_bonds"), "Your bonds are used as wallpaper in a café in Novi Sad."),
            ]).act(Act::Climax),
        step("after", "The Seamstress Invests", "house",
            "The seamstress has been to see you again. She has no savings book with her this time, but a plan: a workshop for twenty women, machines from Stuttgart, shirts for half of Europe. The new banks have refused her, since she keeps her money under the bed. So does everybody else in the country, she says. There must be enough there to build a second country.",
            &[
                choose("Guarantee every deposit", "By law, to the last coin, and put your own in first.")
                    .pay(10, 9).does(&[Legit(5), Mood(Of::Business, 7), For(Income, 7, 1400)]).told("You were the first at the counter. Four million boxes have been carried out from under the beds."),
                choose("Give her the loan yourself", "The country will have to wait for its banks.")
                    .does(&[Now(Cash, -2), Now(Approval, 3), Mood(Of::Business, -2)]).told("You gave the seamstress her loan. The rest of the country still sleeps on its money."),
            ]).echo(&[
                (Did("savings_soup"), "She made the shirts that the guests of the Thursday dinner wear in prison."),
                (Did("savings_empty"), "The guests of the Thursday dinner now dine on Fridays, in another country."),
                (Did("savings_third"), "She has had her third. She asks who is having the other two."),
                (Did("savings_drawer"), "She asks, by the way, what was in the drawer. The whole street knows that there was something."),
            ]).act(Act::Aftermath),
    ]).grows(&[("srb_banks", "You promised to give back what the banks had taken, and four million people had kept the receipts.")]),
];
