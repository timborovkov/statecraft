//! What the policies of western and northern European countries set off.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("deed_pub", "The Last Pub on the Line", Nation("GBR"), &[Over(G::Towns, 60)], &[
        step("map", "Platform Three Is the Snug", "path",
            "The new northern railway will save nineteen minutes and cost one public house. The Navigation has stood in its valley since before there were railways. On the plans, its bar lies exactly under platform three. The landlady has written to the ministry, enclosing a beer mat with a bend in the line drawn on it. An engineer has marked the mat: feasible, two minutes.",
            &[
                choose("Take the bend", "Seventeen minutes is still a railway.")
                    .pay(0, 8).does(&[Now(Approval, 3), Mood(Of::Business, -3)]).mark("pub_bend").told("You let the railway take the bend on the beer mat.").then("valley", 70, 120),
                choose("Move the pub", "Every brick, numbered, two hundred yards uphill.")
                    .pay(0, 5).does(&[Mood(Of::Civic, 3), Now(Administration, 1), Mood(Of::Business, -2)]).mark("pub_moved").told("You had the Navigation moved uphill, brick by brick.").then("valley", 70, 120),
                choose("Nineteen minutes is nineteen minutes", "Send a kind letter and a surveyor.")
                    .does(&[Mood(Of::Business, 4), Now(Approval, -3)]).mark("pub_minutes").told("You chose the straight line and sent a surveyor.").then("valley", 50, 90),
            ]).act(Act::Opening),
        step("valley", "Every Village Has a Beer Mat", "envelope",
            "The story of the beer mat has travelled up the line faster than any train. Four hundred have now arrived at the ministry, from sixty-two villages, and each has a bend on it. A bishop has sent a paten. If every bend were built, the journey to Leeds would take longer than it does today, by bus. The contractors bill you by the day.",
            &[
                choose("Hold one hearing for all of them", "In a village hall, with a map and an urn of tea.")
                    .pay(9, 0).odds(50, Desk, &[], &[Legit(4), Now(Administration, 2)], &[Now(Approval, -3), Now(Cash, -6)])
                    .told("You held a hearing for sixty-two villages.")
                    .fates(("pub_urn", "By the third urn they had begun to bargain with each other."), ("pub_minuted", "The minutes of the hearing run to nine volumes.")).then("dig", 70, 120),
                choose("No more beer mats", "Forms are available from the department.")
                    .does(&[Mood(Of::Civic, -5), Mood(Of::Business, 4)]).mark("pub_forms").told("You told sixty-two villages to use the form.").then("dig", 50, 90),
            ]).act(Act::Turn),
        step("dig", "Half a Railway", "gear",
            "The money for the whole line has been spent on the southern half of it. The Treasury suggests stopping there. The railway to the North would then end in a field in the Midlands, next to a very large car park. The mayors of seven northern cities have come to London by the old line. They were four hours late and are not in a mood for tea.",
            &[
                choose("Build it to the end", "And tell the Treasury that it can come to the opening.")
                    .pay(12, 32).does(&[Mood(Of::Labour, 8), Legit(5), Votes(5), For(Income, 7, 1800)]).mark("pub_end").told("You decided to build the line to the end.").then("after", 90, 150),
                choose("Stop at the field", "A shorter line is also a line.")
                    .does(&[Now(Cash, 14), Legit(-6), Votes(-8), Mood(Of::Business, -5)]).mark("pub_field").told("You stopped the northern railway in a field in the Midlands.").then("after", 80, 140),
                choose("Give the mayors the money and the map", "Let the North build its own.")
                    .odds(50, Home, &[(Did("pub_urn"), 14, "the villages have learned to bargain"), (Did("pub_bend"), 6, "you once listened to a beer mat"), (Did("pub_forms"), -10, "they remember the forms")],
                        &[Legit(7), Votes(5), Mood(Of::Civic, 5), For(Income, 4, 1800)], &[Legit(-4), Votes(-5), Now(Cash, -8)])
                    .told("You gave the seven mayors the money and the map.")
                    .fates(("pub_mayors", "They quarrelled until Lancaster and then agreed on everything."), ("pub_seven", "There are now seven maps.")).then("after", 90, 150),
            ]).echo(&[
                (Did("pub_moved"), "The Navigation stands uphill in six thousand numbered pieces, waiting for a platform."),
                (Did("pub_minutes"), "The surveyor who was sent to the Navigation is still there, and pulls a decent pint."),
                (Did("pub_minuted"), "They have read all nine volumes on the way, and had time to."),
            ]).act(Act::Climax),
        step("after", "Last Orders", "music",
            "The landlady of the Navigation is retiring, and has asked you for one favour. The bar needs a name for its new room, from which you can see the line, or the place where it was going to be. She has hung the beer mat over the door. A brewery offers a fortune for it, and the villagers offer to buy the pub themselves, if somebody will guarantee the loan.",
            &[
                choose("Guarantee the loan", "And change the law so that any village can do the same.")
                    .pay(4, 6).does(&[Mood(Of::Civic, 7), Now(Approval, 4), Legit(2), Mood(Of::Business, -3)]).told("The village owns the Navigation, and two hundred others have followed. The new room is called Two Minutes."),
                choose("Have a drink", "It is not the state's business who pulls it.")
                    .does(&[Now(Approval, 2), Mood(Of::Business, 2), Mood(Of::Civic, -3)]).told("You had a drink. The brewery owns the mat, and sells copies of it in airports."),
            ]).echo(&[
                (Did("pub_end"), "The glasses tremble a little when the diggers go by, and people look up and count the minutes."),
                (Did("pub_minutes"), "On the plans, platform three has moved by the width of a bar. The surveyor saw to it."),
                (Did("pub_field"), "The car park in the field has been voted the best place in England to see stars."),
                (Did("pub_mayors"), "The mayors have built a slower and prettier line, which stops here."),
                (Did("pub_seven"), "Of the seven maps, three are framed in the bar."),
            ]).act(Act::Aftermath),
    ]).grows(&[("gbr_works", "You promised the old industrial towns new work, and they asked for a railway to go with it."), ("gbr_northern", "You promised the North a railway, and drew a straight line.")]).under(VOTE),

    chain("deed_pool", "The Pool of Niederau", Nation("DEU"), &[Over(G::Debt, 30)], &[
        step("close", "Closed until Further Notice", "drop",
            "New rules for public money have reached Niederau, a town of six thousand between two motorways. Its open-air pool loses a little money every summer, and may no longer do so. On the last day the lifeguard blew his whistle, and nobody got out. That was on Sunday. They are still in there, in shifts, and the water is getting cold.",
            &[
                choose("Pay for the pool", "A small exception, under the heading of public safety.")
                    .pay(0, 3).does(&[Now(Approval, 3), Legit(-3)]).mark("pool_paid").told("You paid for the pool of Niederau under the heading of public safety.").then("whistle", 60, 110),
                choose("The rules hold for pools too", "Otherwise they are not rules but wishes.")
                    .does(&[Legit(3), Now(Approval, -4), Mood(Of::Business, 3)]).mark("pool_brake").told("You told Niederau that the rules hold for pools too.").then("whistle", 50, 90),
                choose("Give the swimmers the key", "If they want it, let them run it.")
                    .does(&[Mood(Of::Civic, 6), Mood(Of::CivilService, -4)]).mark("pool_key").told("You had the swimmers given the key to the pool.").then("whistle", 60, 110),
            ]).act(Act::Opening),
        step("whistle", "Regulation 4.2", "scroll",
            "Nobody could be found to staff the pool, so the swimmers run it now, and rather well. A baker does the accounts, and three pensioners do the chlorine. Then an official discovered Regulation 4.2. A pool needs a certified pool attendant, a certificate takes three years, and there is a waiting list. He is sorry. He swims there himself. He has closed it from Monday.",
            &[
                choose("Suspend Regulation 4.2", "For six thousand people and one summer.")
                    .pay(5, 0).does(&[Mood(Of::Civic, 5), Now(Administration, -1)]).mark("pool_suspended").told("You suspended Regulation 4.2 for one summer.").then("court", 70, 120),
                choose("Let it take its course", "The waiting list has only ninety names.")
                    .does(&[Mood(Of::CivilService, 3), Mood(Of::Civic, -5)]).mark("pool_waiting").told("You let Regulation 4.2 take its course.").then("court", 60, 110),
            ]).act(Act::Turn),
        step("court", "Niederau versus the Federal Republic", "gavel",
            "The pool has reached the Constitutional Court. Two hundred towns have joined the case, each with something that is closed: a library, a bridge, a bus. The question is whether a state may save so much that the state is no longer noticed. The judges wear red, and the baker has brought his accounts. You are allowed to speak before the ruling.",
            &[
                choose("Defend the rules", "Debts are the pools of our grandchildren.")
                    .odds(50, Desk, &[(Did("pool_brake"), 10, "you have never made an exception"), (Did("pool_paid"), -14, "you have already made one, under public safety")],
                        &[Legit(5), Mood(Of::Business, 7), Now(Prestige, 3)], &[Legit(-6), Votes(-6), Now(Cash, -14)])
                    .told("You defended the new rules before the court.")
                    .fates(("pool_upheld", "The court upheld it by five votes to three, and added forty pages of regret."), ("pool_struck", "The court found that a citizen has a right to notice the state.")).then("after", 80, 140),
                choose("Change the rules yourself", "Loans for what lasts longer than the loan.")
                    .pay(20, 10).does(&[Mood(Of::Labour, 6), Mood(Of::Business, -6), Votes(3), For(Income, 5, 1800)]).mark("pool_changed").told("You changed the rules before the court could.").then("after", 80, 140),
                choose("Let the baker speak for the country", "He has the figures with him.")
                    .does(&[Mood(Of::Civic, 7), Now(LegislativeSupport, -8), Now(Approval, 3)]).mark("pool_baker").told("You gave your time before the court to the baker.").then("after", 80, 140),
            ]).echo(&[
                (Did("pool_key"), "The key that you gave them is exhibit one."),
                (Did("pool_suspended"), "The other hundred and ninety-nine towns would like a regulation suspended too."),
                (Did("pool_waiting"), "The certified attendant is expected in three years."),
            ]).act(Act::Climax),
        step("after", "The First Warm Day", "smiley",
            "It is the first warm day, and the water in Niederau measures nineteen degrees. The baker has invited you to the opening of the season. There is a springboard, and there is a photographer. Your spokesman advises strongly against the springboard. The official of Regulation 4.2 has gone in already, and calls up that it is only cold at first.",
            &[
                choose("Jump", "In front of six thousand people.")
                    .odds(60, Circle, &[], &[Now(Approval, 6)], &[Now(Approval, -3), Now(Prestige, -1)])
                    .told("You jumped from the springboard at Niederau.")
                    .fates(("pool_jump", "It was, all agreed, a respectable jump."), ("pool_belly", "The photograph is on every calendar.")),
                choose("Put your feet in", "And talk about a fund for things that lose a little money.")
                    .pay(0, 7).does(&[Mood(Of::Civic, 6), Legit(3), Mood(Of::Business, -2)]).told("You put your feet in. The fund for things that lose a little money is oversubscribed."),
            ]).echo(&[
                (Did("pool_upheld"), "Somebody has read the forty pages of regret aloud at the shallow end."),
                (Did("pool_struck"), "The ruling is cut into the edge of the pool, next to the depth."),
                (Did("pool_changed"), "The new tiles have been paid for by a loan that will end after they do."),
                (Did("pool_baker"), "The baker has been asked to stand for parliament, and has said that he has dough to look after."),
            ]).act(Act::Aftermath),
    ]).grows(&[("growth_compact", "You brought everybody to one table over money and work, and a swimming pool was not invited."), ("deu_brake", "You wrote into the constitution that the state may not borrow.")]).under(VOTE),

    chain("deed_commune", "The Republic of Saint-Aubin", Nation("FRA"), &[No(&Lives(Statute::StatePress)), Over(G::Wealth, 8000)], &[
        step("stamp", "A Village Declares Independence", "flag",
            "You gave power away from Paris, and Saint-Aubin-des-Bois, four hundred and six inhabitants, has taken all of it. When the ministry closed the post office, the mayor declared independence. There is a flag, with a goose. There are stamps. The customs post consists of a table with cheese on it, and every motorist is detained until he has tried it.",
            &[
                choose("Send an ambassador", "Recognise the Republic for the length of a lunch.")
                    .pay(6, 0).does(&[Now(Approval, 4), Now(EliteSupport, -3)]).mark("commune_lunch").told("You sent an ambassador to Saint-Aubin for lunch.").then("goose", 50, 90),
                choose("Send the prefect", "In uniform. The Republic is one and indivisible.")
                    .does(&[Now(EliteSupport, 3), Now(Approval, -3), Legit(1)]).mark("commune_prefect").told("You sent the prefect to Saint-Aubin in uniform.").then("goose", 50, 90),
                choose("Reopen the post office", "Two mornings a week, no questions about stamps.")
                    .pay(0, 3).does(&[Mood(Of::Farmers, 5), Mood(Of::CivilService, -2)]).mark("commune_post").told("You reopened the post office two mornings a week.").then("goose", 60, 110),
            ]).act(Act::Opening),
        step("goose", "Nine Hundred Republics", "megaphone",
            "Nine hundred communes now have a flag. The geese, snails and artichokes of the new nations have met in a barn and formed a union, which is already divided about cheese. It is all very funny. It is also true that none of the nine hundred has a doctor, and that the last of them retired in March.",
            &[
                choose("Send young doctors", "Two years in a village, and the state pays for the studies.")
                    .pay(0, 9).does(&[Mood(Of::Farmers, 7), Mood(Of::Professionals, -5)]).mark("commune_doctors").told("You sent young doctors to the villages for two years.").then("road", 70, 120),
                choose("Laugh along", "By autumn they will be tired of customs duty.")
                    .does(&[Now(Approval, 1), Mood(Of::Farmers, -6)]).mark("commune_laugh").told("You laughed along with nine hundred republics.").then("road", 50, 90),
            ]).act(Act::Turn),
        step("road", "Tractors on the Périphérique", "tractor",
            "Autumn is here, and they are not tired. Nine hundred flags are on their way to Paris, on tractors, at eighteen kilometres an hour. All the roads into the capital are closed by geese, some of them real. The police prefect has asked for orders. The mayor of Saint-Aubin has asked for the Champs-Élysées, for a market, and promises to sweep up.",
            &[
                choose("Give them the Champs-Élysées", "And come at noon, hungry.")
                    .odds(50, Circle, &[(Did("commune_doctors"), 14, "the young doctors are driving some of the tractors"), (Did("commune_lunch"), 8, "your ambassador still raves about the lunch"), (Did("commune_laugh"), -12, "they have heard you laugh")],
                        &[Now(Approval, 7), Legit(6), Mood(Of::Farmers, 6)], &[Now(Approval, -5), Unrest(5)])
                    .told("You gave nine hundred republics the Champs-Élysées for a day.")
                    .fates(("commune_market", "Paris ate for ten hours and asked when they would be back."), ("commune_manure", "By evening the avenue lay under a thin layer of opinion.")).then("after", 80, 140),
                choose("Stop them at the ring road", "Gas, shields, geese.")
                    .does(&[Unrest(7), Mood(Of::Farmers, -9), Now(EliteSupport, 4), Mood(Of::Security, 3)]).mark("commune_ring").told("You had the tractors stopped at the ring road.").then("after", 70, 120),
                choose("Sign a treaty with them", "With seals. What a village has, no ministry may close.")
                    .pay(18, 8).does(&[Mood(Of::Farmers, 9), Legit(4), Now(Administration, -3), Mood(Of::CivilService, -5)]).mark("commune_treaty").told("You signed a treaty with nine hundred republics.").then("after", 80, 140),
            ]).echo(&[
                (Did("commune_prefect"), "On the first tractor sits the prefect whom you sent. He has married there."),
                (Did("commune_post"), "The post office of Saint-Aubin has stamped every flag."),
            ]).act(Act::Climax),
        step("after", "Reunification", "handshake",
            "Saint-Aubin would like to come back to France. It has held a referendum: four hundred and five for, one against, and everybody knows who. The mayor proposes a ceremony, with a goose. The one against has written to you. She says that for one summer somebody asked her every morning what the village should do, and that she will miss it.",
            &[
                choose("Answer her", "Give every village one budget that it decides on in the square.")
                    .pay(8, 5).does(&[Legit(6), Mood(Of::Civic, 7), Now(Administration, -1)]).told("Every village now decides on one budget in its square. The one against is the treasurer."),
                choose("Accept the goose", "Welcome home. France is complete.")
                    .does(&[Now(Approval, 3), Mood(Of::Farmers, -2)]).told("You accepted the goose. It lives in the garden of the Élysée and bites ministers."),
            ]).echo(&[
                (Did("commune_market"), "The market is to come back every year, and the hotels have already raised their prices for it."),
                (Did("commune_manure"), "The plane trees on the avenue have never looked better."),
                (Did("commune_ring"), "There is a monument at the ring road, to an artichoke."),
                (Did("commune_treaty"), "The treaty hangs in nine hundred town halls, and one lawyer lives from it."),
            ]).act(Act::Aftermath),
    ]).grows(&[("fra_regions", "You gave power away from Paris, and a very small village took some of it.")]),

    chain("deed_grove", "The Olive Grove", Nation("ITA"), &[No(&Lives(Statute::LoyalCourts))], &[
        step("seized", "Four Thousand Trees", "heart",
            "Your prosecutors have seized an olive grove in Sicily, four thousand trees and a villa with golden taps, from a man whose name nobody in the village can remember. By law it now belongs to everybody. Seven young people have asked to farm it. Their oil is good. Their van has burnt down twice, and the fire brigade calls it the heat.",
            &[
                choose("Give them the grove", "And the villa for an office, taps included.")
                    .does(&[Mood(Of::Civic, 7), Now(EliteSupport, -4)]).mark("grove_seven").told("You gave the grove to the seven young people.").then("harvest", 70, 120),
                choose("Sell the villa at auction", "The seven may rent the trees. The highest bidder is a company nobody has heard of.")
                    .does(&[Now(Cash, 8), Mood(Of::Civic, -6), Legit(-2)]).mark("grove_auction").told("You sold the villa to a company nobody had heard of.").then("harvest", 60, 110),
                choose("Station soldiers in it", "Four thousand trees, forty soldiers.")
                    .pay(0, 4).does(&[Mood(Of::Security, 3), Unrest(-2), Mood(Of::Civic, -4)]).mark("grove_soldiers").told("You stationed soldiers in the olive grove.").then("harvest", 70, 120),
            ]).act(Act::Opening),
        step("harvest", "Nobody Will Press the Olives", "factory",
            "It has been the best harvest for years, and no mill on the island has time to press it. One has a broken belt, another a sick cousin. The olives lie in crates and begin to smell. In the village shop a woman paid for the seven's bread today, without a word, and went out again quickly. That has not happened before.",
            &[
                choose("Send a mill from the mainland", "On a ferry, on a lorry, with an escort.")
                    .pay(0, 5).does(&[Mood(Of::Civic, 5), Legit(2), Now(EliteSupport, -3)]).mark("grove_mill").told("You sent an olive mill across the strait with an escort.").then("trial", 70, 120),
                choose("Talk to the owners of the mills", "Somebody must be able to mend a belt.")
                    .pay(8, 0).does(&[Now(EliteSupport, 2), Legit(-1)]).mark("grove_belt").told("You asked the mill owners to mend a belt.").then("trial", 60, 110),
                choose("Buy the olives and throw them away", "It is cheaper than a quarrel.")
                    .does(&[Now(Cash, -3), Mood(Of::Civic, -5)]).mark("grove_thrown").told("You bought the harvest and threw it away.").then("trial", 60, 100),
            ]).act(Act::Turn),
        step("trial", "The Woman from the Shop", "gavel",
            "The man whose name nobody could remember is on trial, and one person has remembered it. The woman from the village shop will testify on Monday. Since Saturday her shutters have been painted black, a letter to you lies in the prosecutor's safe, and a senator from your own camp has asked, for no reason, whether the trial could not be moved to the autumn.",
            &[
                choose("Drive her to court yourself", "Through the village, with the windows down.")
                    .odds(50, Home, &[(Did("grove_seven"), 10, "the seven walk behind the car, and others join them"), (Did("grove_mill"), 10, "the village has seen that you do not give up"), (Did("grove_auction"), -14, "the new owner of the villa watches from the terrace")],
                        &[Legit(10), Now(Approval, 5), Now(EliteSupport, -5)], &[Legit(-6), Unrest(4), Now(EliteSupport, -5)])
                    .told("You drove the woman from the shop to court.")
                    .fates(("grove_windows", "One shutter after another was opened as you passed."), ("grove_silence", "In the witness box she looked at the door and could not remember.")).then("after", 80, 140),
                choose("Publish the senator's question", "Word for word, with the date.")
                    .does(&[Now(LegislativeSupport, -9), Legit(6), Mood(Of::Civic, 6)]).mark("grove_senator").told("You published the senator's question word for word.").then("after", 80, 140),
                choose("Move the trial to the autumn", "Judges need holidays as well.")
                    .does(&[Now(LegislativeSupport, 6), Now(EliteSupport, 4), Legit(-9)]).mark("grove_autumn").told("You moved the trial to the autumn.").then("after", 70, 120),
            ]).echo(&[
                (Did("grove_soldiers"), "The soldiers in the grove have been asked to look the other way, and have reported it."),
                (Did("grove_belt"), "The belt was mended at once, and the bill was made out to the senator."),
                (Did("grove_thrown"), "The olives rotted behind her shop, and she has said that this was what decided her."),
            ]).act(Act::Climax),
        step("after", "First Pressing", "drop",
            "A bottle of oil has come from Sicily, without a letter. The label gives the name of the grove, the year, and the name that nobody could remember, crossed out. It tastes of pepper. Nine thousand houses, farms and hotels like this one are standing empty in your files, and you have a key to each of them.",
            &[
                choose("Give away the nine thousand keys", "To anybody with a plan and six friends.")
                    .pay(6, 6).does(&[Mood(Of::Civic, 8), Legit(4), Now(EliteSupport, -4)]).told("The keys have gone out. In some of the villas there are kindergartens now, with golden taps."),
                choose("Keep the bottle", "And the keys. One grove was hard enough.")
                    .does(&[Now(EliteSupport, 3), Mood(Of::Civic, -3)]).told("You kept the bottle. It stands on the shelf beside nine thousand keys."),
            ]).echo(&[
                (Did("grove_windows"), "In the shop the shutters are green, and there is a queue for bread."),
                (Did("grove_silence"), "The shop has closed. The seven still leave a crate of olives at its door."),
                (Did("grove_senator"), "The senator has retired to a villa. It is on your list."),
                (Did("grove_autumn"), "The trial has been moved once more, to the spring."),
            ]).act(Act::Aftermath),
    ]).grows(&[("ita_clans", "You took from the clans what hurt them most, which was land.")]),

    chain("deed_well", "The Well between Two Regions", Nation("ESP"), &[Over(G::Towns, 60), Makes(Good::Grain, 4)], &[
        step("well", "Whose Water Is It?", "drop",
            "Your plan for the water has arrived at a well in the hills. The well stands in one region, and its water, as the engineers have now established with red dye, comes from the other. Both have sent police. They sit on opposite sides, playing cards for matches, while a farmer whom both regions claim waits with twelve hundred thirsty almond trees.",
            &[
                choose("Let the farmer drink", "The lawyers can have what is left.")
                    .does(&[Mood(Of::Farmers, 6), Mood(Of::CivilService, -3), Now(LegislativeSupport, -2)]).mark("well_farmer").told("You let the farmer have the water of the well.").then("dye", 50, 90),
                choose("Seal the well", "Until it is clear whose dye it was.")
                    .does(&[Mood(Of::Farmers, -7), Legit(1)]).mark("well_sealed").told("You sealed the well between the two regions.").then("dye", 60, 110),
                choose("Invite both presidents to the well", "On folding chairs, at noon, without shade.")
                    .pay(9, 0).odds(50, Home, &[], &[Legit(4), Now(LegislativeSupport, 3)], &[Now(LegislativeSupport, -5)])
                    .told("You invited both regional presidents to the well.")
                    .fates(("well_shade", "By two o'clock they had agreed, for the sake of the shade."), ("well_noon", "Both stayed until midnight, so as not to be the first to leave.")).then("dye", 60, 110),
            ]).act(Act::Opening),
        step("dye", "The Fountains Turn Red", "fire",
            "Somebody has poured red dye into the reservoirs of both regions. The water is harmless and looks like the end of the world. On Sunday the fountains ran red in fourteen cities, and brides had to be photographed indoors. Each region blames the other. A golf course on the coast, it turns out, has been green all summer, and nobody had asked why.",
            &[
                choose("Turn off the golf courses", "All of them, until it rains.")
                    .does(&[Mood(Of::Farmers, 6), Mood(Of::Business, -7), For(Income, -3, 400)]).mark("well_golf").told("You turned off the water of the golf courses.").then("august", 60, 110),
                choose("Look for whoever poured it", "Somebody must have red hands.")
                    .does(&[Mood(Of::Security, 3), Mood(Of::Civic, -3)]).mark("well_hands").told("You had the police look for red hands.").then("august", 60, 100),
            ]).act(Act::Turn),
        step("august", "The Last Reservoir", "smiley",
            "It is August. A village that was drowned for a reservoir sixty years ago has come up out of the mud, church tower first, and its old inhabitants have gone back to sit in their kitchens. Below them there is water for thirty days. The coast wants it for the hotels, the plain for the trees. The valve has one handle, and you are holding it.",
            &[
                choose("Half to each, measured in public", "On a scale painted on the church tower.")
                    .odds(50, Home, &[(Did("well_golf"), 14, "the golf courses are brown, and everybody has seen it"), (Did("well_shade"), 10, "the two presidents have agreed once before"), (Did("well_sealed"), -10, "the almond trees have not been forgotten")],
                        &[Legit(9), Unrest(-4), Mood(Of::Farmers, 4)], &[Legit(-5), Unrest(6), Mood(Of::Business, -4)])
                    .told("You divided the last reservoir by a scale on a church tower.")
                    .fates(("well_scale", "People came every evening to read it, and nobody argued with a church."), ("well_forged", "On the ninth night somebody repainted the scale.")).then("after", 80, 140),
                choose("Water for the hotels", "They pay for everything else.")
                    .does(&[Mood(Of::Business, 7), Mood(Of::Farmers, -11), Now(Cash, 8), Unrest(3)]).mark("well_hotels").told("You sent the last water to the hotels.").then("after", 70, 120),
                choose("Water for the trees", "A hotel can be built again in a year. An almond tree cannot.")
                    .does(&[Mood(Of::Farmers, 9), Mood(Of::Business, -8), Now(Cash, -9)]).mark("well_trees").told("You sent the last water to the trees.").then("after", 70, 120),
            ]).echo(&[
                (Did("well_farmer"), "The farmer with the almond trees has sent you a bag, already shelled."),
                (Did("well_noon"), "The folding chairs of the two presidents are still standing by the well."),
                (Did("well_hands"), "The police have found the culprit. He is nine, and wanted to know where the water goes."),
            ]).act(Act::Climax),
        step("after", "The Village Goes Under Again", "house",
            "It has rained for three weeks, and the drowned village is going back under. Its last inhabitants have locked their doors out of habit. Before the water reached the bells, somebody rang them. The dye was poured by a boy of nine, and he has sent you his results: where the water of the whole country comes from, and where it goes, in red crayon. No ministry has such a map.",
            &[
                choose("Make it the law", "One map, one council for each river, and the boy as a witness.")
                    .pay(12, 6).does(&[Legit(5), Mood(Of::Farmers, 5), Now(Administration, 2), Now(LegislativeSupport, -3)]).told("Each river has a council now, and the red map hangs in all of them."),
                choose("Wait for the next August", "It has rained, after all.")
                    .does(&[Now(Influence, 5), Mood(Of::Farmers, -3)]).told("You waited. The map is with a museum of children's drawings."),
            ]).echo(&[
                (Did("well_scale"), "The scale is under water, and divers have seen fish keeping to it."),
                (Did("well_forged"), "The paint of the second scale was traced to a third region."),
                (Did("well_hotels"), "The hotels have sent you a voucher."),
                (Did("well_trees"), "In February the plain will be white with blossom as far as the sea, and the hotels have already printed it on their brochures."),
            ]).act(Act::Aftermath),
    ]).grows(&[
        ("esp_ebro", "You decided to carry water from one region to another."),
        ("esp_coast_water", "You promised that no drop would be lost, and somebody began to count the drops."),
    ]),

    chain("deed_river", "The Farm in the River", Nation("NLD"), &[Over(G::Wealth, 9000)], &[
        step("farm", "One Man and Forty Cows", "drop",
            "You decided to give the rivers more room, and the room belongs to somebody. Twenty farms lie on the land that is to be flooded in high winters. Nineteen have signed. The twentieth farmer has read all the plans, checked the calculations, found a mistake in your favour, and corrected it. He agrees with every word. He is simply not going.",
            &[
                choose("Raise his farm on a mound", "As people did here two thousand years ago.")
                    .pay(0, 5).does(&[Mood(Of::Farmers, 6), Now(Administration, 1), Mood(Of::CivilService, -2)]).mark("river_mound").told("You had the twentieth farm raised on a mound.").then("nineteen", 70, 120),
                choose("Expropriate him", "By the book, which pays more than a signature. He will want to check it.")
                    .does(&[Mood(Of::Farmers, -7), Legit(-1), Now(Administration, 1)]).mark("river_book").told("You expropriated the twentieth farmer by the book, which paid him more than the others.").then("nineteen", 60, 110),
                choose("Drink coffee with him", "For as long as it takes.")
                    .pay(6, 0).does(&[Legit(2), Now(Approval, 1), Mood(Of::CivilService, -2)]).mark("river_coffee").told("You drank coffee with the twentieth farmer.").then("nineteen", 60, 110),
            ]).act(Act::Opening),
        step("nineteen", "The Other Nineteen", "users",
            "The nineteen who signed have read in the paper what became of the twentieth. They are not angry. They would like to know, in writing, with a copy to each, whether it pays in this country to say yes first. A professor of ethics has been engaged. A meeting has been called, with an agenda, and point seven is you.",
            &[
                choose("Offer all of them the same", "Better late than unequal.")
                    .pay(0, 9).does(&[Mood(Of::Farmers, 7), Legit(3), Mood(Of::Business, -3)]).mark("river_equal").told("You offered all twenty farmers the same.").then("high", 80, 130),
                choose("A signature is a signature", "Point eight, please.")
                    .does(&[Mood(Of::Farmers, -5), Mood(Of::CivilService, 3)]).mark("river_eight").told("You told the nineteen that a signature is a signature.").then("high", 60, 110),
            ]).act(Act::Turn),
        step("high", "The Highest Water for Ninety Years", "warning",
            "The river has come, at two in the morning, higher than on any drawing. It has filled the room that you made for it, and it wants more. Downstream there is a city with a dike that weeps. Upstream there is a polder with four villages in it. Whoever opens the polder saves the city. The people in the four villages are awake, and know this too.",
            &[
                choose("Open the polder", "Get everybody out by four, then let the river in.")
                    .odds(55, Desk, &[(Did("river_equal"), 10, "people have learned that your word is good afterwards too"), (Did("river_eight"), -10, "people have learned what a signature is worth"), (Did("river_mound"), 6, "the farmer on the mound guides the boats by lamp")],
                        &[Legit(9), Now(Administration, 3), Now(Cash, -8)], &[Legit(-6), Now(Cash, -16), Mood(Of::Farmers, -8)])
                    .told("You had the polder opened at four in the morning.")
                    .fates(("river_four", "By ten to four the last cow had been counted out."), ("river_early", "The dike gave way at half past three.")).then("after", 80, 140),
                choose("Hold the city's dike", "Sandbags, soldiers, students, all night.")
                    .odds(50, Force, &[(Did("river_coffee"), 6, "the farmers have come with their tractors")], &[Now(Approval, 7), Legit(5), Mood(Of::Security, 5)], &[Now(Cash, -26), Legit(-8), Now(Approval, -6)])
                    .told("You had the city's dike held with sandbags.")
                    .fates(("river_bags", "It wept until dawn, and then it stopped."), ("river_market", "By breakfast there were swans in the market square.")).then("after", 80, 140),
            ]).echo(&[(Did("river_book"), "From the roof of his expropriated farm the twentieth farmer is shouting down the level of the water, correctly.")]).act(Act::Climax),
        step("after", "The Line on the Wall", "map",
            "On every house along the river there is a line with the date of the highest water. The new one is a hand's breadth above the old. The engineers have done their sums again. In fifty years, they say, it will be another two hands. The twentieth farmer has checked it. He thinks three, and asks what you intend to do about the next forty farms.",
            &[
                choose("Tell the forty now", "Fifty years is a decent period of notice.")
                    .pay(10, 8).does(&[Legit(6), Now(Administration, 2), Mood(Of::Farmers, -2)]).told("The forty have been told. Seven grandchildren have already asked to become engineers."),
                choose("Paint the line in a friendly colour", "Fifty years is a long time.")
                    .does(&[Now(Approval, 1), Mood(Of::Professionals, -4)]).told("The line is light blue now. The twentieth farmer has drawn his own next to it."),
            ]).echo(&[
                (Did("river_four"), "The four villages have been pumped dry, and have agreed to hold a party every year at ten to four."),
                (Did("river_early"), "In the four villages every bedroom has an axe in it now, to reach the roof."),
                (Did("river_bags"), "Students still boast of how many bags they carried, and the total exceeds the dike."),
                (Did("river_market"), "The swans have stayed."),
            ]).act(Act::Aftermath),
    ]).grows(&[("nld_river_room", "You decided to give the rivers more room, and somebody lived in it.")]),

    chain("deed_reindeer", "The Winter Pasture", Nation("SWE"), &[Over(G::Wealth, 9000), Over(G::Prestige, 30)], &[
        step("ore", "Under the Lichen", "star",
            "Steel needs ore, and the best ore in Europe has been found in the far north, under a pasture where reindeer have wintered for a thousand years. The herder has been to Stockholm once before, to ask for a road sign. The mining company has a model with small green trees. The herder has brought a piece of lichen, and it is older than the kingdom.",
            &[
                choose("Dig next to the pasture, not under it", "It costs more. It is smaller.")
                    .pay(0, 8).does(&[Mood(Of::Business, 2), Legit(2), Mood(Of::Labour, -2)]).mark("reindeer_beside").told("You allowed a smaller mine next to the winter pasture.").then("train", 70, 120),
                choose("Dig", "The whole planet needs steel.")
                    .does(&[Mood(Of::Business, 7), Mood(Of::Civic, -6), For(Income, 6, 1400)]).mark("reindeer_dig").told("You allowed the mine under the winter pasture.").then("train", 60, 110),
                choose("Let the herders decide", "It is their lichen.")
                    .pay(8, 0).odds(45, Home, &[], &[Legit(5), For(Income, 5, 1400)], &[Mood(Of::Business, -6)])
                    .told("You let the herders decide about the mine.")
                    .fates(("reindeer_yes", "They said yes, with a list of conditions as long as a winter."), ("reindeer_no", "They said no, and gave the company coffee.")).then("train", 70, 120),
            ]).act(Act::Opening),
        step("train", "One Hundred and Six", "path",
            "An ore train has run into a herd in a snowstorm. A hundred and six reindeer lie along the line, for a kilometre. The herder has walked its whole length and written down the ear marks. The railway offers the usual sum for each animal. The driver, who has not slept since, offers to come and help. The herder has accepted only the driver.",
            &[
                choose("Go north", "Walk the kilometre.")
                    .pay(8, 0).does(&[Legit(4), Mood(Of::Civic, 5), Mood(Of::Business, -3), Now(EliteSupport, -3)]).mark("reindeer_kilometre").told("You walked the kilometre along the line.").then("verdict", 60, 110),
                choose("Slow the trains in winter", "Ore can wait. It has waited for two billion years.")
                    .does(&[Mood(Of::Business, -5), Mood(Of::Civic, 4), For(Income, -3, 700)]).mark("reindeer_slow").told("You slowed the ore trains in winter.").then("verdict", 70, 120),
                choose("Double the usual sum", "A generous rate, by return of post.")
                    .does(&[Now(Cash, -2), Mood(Of::Civic, -4)]).mark("reindeer_sum").told("You doubled the usual sum for each animal.").then("verdict", 50, 90),
            ]).act(Act::Turn),
        step("verdict", "Older Than the Kingdom", "gavel",
            "A court in the north has ruled: the right of the herders to that land is older than the state, and the state never bought it. This is true of the pasture. It may be true of a third of the country. The mining companies in the north have stopped work, the towns in the north fear for four thousand jobs, and somebody has cut the fences in the night and driven the herd onto the main road.",
            &[
                choose("Accept the ruling in full", "And sit down to talk about a third of the country.")
                    .odds(50, Home, &[(Did("reindeer_kilometre"), 14, "you once walked a kilometre"), (Did("reindeer_yes"), 10, "the herders have said yes before"), (Did("reindeer_dig"), -12, "you dug before the court had spoken")],
                        &[Legit(10), Now(Prestige, 6), Mood(Of::Business, -4)], &[Unrest(5), Mood(Of::Labour, -7), Now(Approval, -5)])
                    .told("You accepted the ruling on the land in the north.")
                    .fates(("reindeer_table", "The talks began with a day of silence and then went quickly."), ("reindeer_torn", "The first meeting was broken up by men from the towns.")).then("after", 90, 150),
                choose("Find whoever cut the fences", "Before a single word about land.")
                    .pay(5, 0).does(&[Legit(4), Mood(Of::Security, 3), Mood(Of::Labour, -3)]).mark("reindeer_shot").told("You had the police search for whoever cut the fences.").then("after", 80, 140),
                choose("Change the law", "Old rights shall begin next year.")
                    .does(&[Mood(Of::Business, 7), Mood(Of::Labour, 5), Legit(-8), Now(Prestige, -6)]).mark("reindeer_law").told("You changed the law on old rights.").then("after", 80, 140),
            ]).echo(&[
                (Did("reindeer_beside"), "The smaller mine stands on the same third."),
                (Did("reindeer_no"), "The company still remembers the coffee."),
                (Did("reindeer_slow"), "The slow trains have not hit an animal since."),
                (Did("reindeer_sum"), "The cheque for the hundred and six has never been cashed."),
            ]).act(Act::Climax),
        step("after", "The Road Sign", "path",
            "The herder has come to Stockholm a third time. Among all the old rights there is still the road sign. It should warn of reindeer, at a bend, in both languages. The road office replied to the first request nineteen years ago, and asked for a form. The herder has brought it, filled in, and a piece of lichen for your desk.",
            &[
                choose("Put up the sign today", "And give your word that nobody will be asked for a form again.")
                    .pay(6, 3).does(&[Legit(5), Mood(Of::Civic, 6), Mood(Of::CivilService, -4)]).told("The sign stands at the bend, in both languages. Somebody has added a small hat to the reindeer."),
                choose("Forward the form", "With a recommendation.")
                    .does(&[Mood(Of::CivilService, 2), Legit(-2)]).told("You forwarded the form. The road office has thanked you for your interest."),
            ]).echo(&[
                (Did("reindeer_table"), "The agreement on the third of the country fits on four pages, and took one winter."),
                (Did("reindeer_torn"), "The talks go on, in another town, behind a locked door."),
                (Did("reindeer_shot"), "The three who did it have been sentenced to a winter of herding, at the herder's own suggestion."),
                (Did("reindeer_law"), "Four courts abroad are now reading your definition of old."),
            ]).act(Act::Aftermath),
    ]).grows(&[
        ("swe_green_steel", "You wanted steel without coal, and it needed ore."),
        ("swe_sami", "You wrote down who owns the land in the north, and a company had already asked."),
    ]),

    chain("deed_shop", "The Last Shop", Nation("FIN"), &[Under(G::People, 20)], &[
        step("counter", "Open from Nine to Three", "buildings",
            "Your village services plan has saved a shop at the end of a road near the eastern border. It is also the post office, the pharmacy, the library and, on Wednesdays, the bank. Its owner knows everybody, all thirty-one of them. One is a widower who comes each day for a single egg. In the accounts, your auditor has found the egg, and asks what the state gets for it.",
            &[
                choose("Tell the auditor about the widower", "And strike out the question.")
                    .does(&[Mood(Of::Farmers, 4), Mood(Of::CivilService, -3)]).mark("shop_egg").told("You told the auditor what the egg was for.").then("ski", 60, 110),
                choose("Send a van instead", "One van serves nine villages, on alternate Tuesdays.")
                    .does(&[Now(Cash, 3), Mood(Of::Farmers, -6)]).mark("shop_van").told("You replaced the shop with a van on alternate Tuesdays.").then("ski", 60, 110),
                choose("Add the health centre to the shop", "Next to the fishing hooks.")
                    .pay(0, 4).does(&[Mood(Of::Farmers, 5), Mood(Of::Professionals, 2), Mood(Of::Business, -2)]).mark("shop_health").told("You added a health centre to the shop.").then("ski", 70, 120),
            ]).act(Act::Opening),
        step("ski", "Tracks That Come from the Wrong Side", "crosshair",
            "There are ski tracks behind the shop, and they come from the east. The border guard follows them to the back door and finds a boy of nineteen, in uniform, eating soup. He has walked away from a barracks on the other side. The owner has put him down in the book as the thirty-second inhabitant. A very polite inquiry has arrived from Moscow, about a pair of skis.",
            &[
                choose("Send back the skis", "Only the skis.")
                    .does(&[With("RUS", -7), Legit(3), Mood(Of::Civic, 4)]).mark("shop_skis").told("You sent back the skis, and kept quiet about the boy.").then("night", 50, 90),
                choose("Send back both", "There is a treaty, and it has kept the peace.")
                    .does(&[With("RUS", 5), Mood(Of::Civic, -7), Legit(-2)]).mark("shop_both").told("You sent back the skis and the boy.").then("night", 60, 100),
                choose("Ask Moscow for a promise first", "In writing, about what will happen to him.")
                    .pay(8, 0).odds(50, Abroad, &[], &[With("RUS", 2), Now(Prestige, 2)], &[With("RUS", -5)])
                    .told("You asked Moscow for a promise about the boy.")
                    .fates(("shop_promise", "It came by fax, and it was signed by his general."), ("shop_fax", "The fax machine answered with a blank page.")).then("night", 50, 90),
            ]).act(Act::Turn),
        step("night", "Lights along the Border", "warning",
            "There are lights on the other side, for eighty kilometres, and engines. It may be an exercise. The lines are down, and the only telephone that still works in the whole district is on the counter of the shop. The guards have come in to get warm. The owner has rung you directly. She describes what she can see, slowly and exactly, and asks whether she should close.",
            &[
                choose("Ring Moscow from the shop", "Put them through the counter. Speak about the snow first.")
                    .odds(50, Abroad, &[(Did("shop_promise"), 14, "the general has kept his word once"), (Did("shop_skis"), -6, "they still ask about the skis"), (Did("shop_both"), 8, "they owe you a favour")],
                        &[With("RUS", 8), Now(Prestige, 6), Now(Tension, -3), Legit(4)], &[With("RUS", -7), Now(Tension, 3), Now(Prestige, -3)])
                    .told("You spoke to Moscow through the telephone in the shop.")
                    .fates(("shop_snow", "It was an exercise, somebody said at last, and it was just ending."), ("shop_dead", "They let you wait on the line until the battery was empty.")).then("after", 80, 140),
                choose("Call up the reserves", "Quietly, by bicycle and by name.")
                    .pay(0, 7).does(&[Now(Readiness, 7), Mood(Of::Security, 6), With("RUS", -6), Now(Tension, 2)]).mark("shop_reserves").told("You called up the reserves of the district by name.").then("after", 80, 140),
                choose("Tell her to stay open", "If the lights go on in the shop, they are not alone.")
                    .does(&[Now(Approval, 5), Mood(Of::Farmers, 6), Now(Readiness, -3)]).mark("shop_open").told("You told her to stay open all night.").then("after", 70, 120),
            ]).echo(&[
                (Did("shop_egg"), "The widower has come as well, and brought back the egg, in case somebody needs it."),
                (Did("shop_van"), "The shop has been officially closed for months. It has simply never shut."),
                (Did("shop_health"), "The nurse has laid out blankets between the fishing hooks."),
                (Did("shop_fax"), "The blank page still hangs beside the telephone."),
            ]).act(Act::Climax),
        step("after", "Inventory", "book",
            "The owner is doing the yearly inventory, and has sent you a copy, as the rules require. Eggs, matches, one telephone, thirty-one inhabitants. Under losses she has written: none worth mentioning. She will be seventy in March, and nobody has applied to take over. Your auditor, of all people, has asked how much the shop costs.",
            &[
                choose("Let the auditor have it", "And write into law that no road may end without a counter.")
                    .pay(5, 5).does(&[Mood(Of::Farmers, 8), Legit(4), Mood(Of::CivilService, -2)]).told("The auditor stands behind the counter now, and gives credit for eggs."),
                choose("Let it close with her", "Everything has its time.")
                    .does(&[Now(Cash, 2), Mood(Of::Farmers, -6)]).told("The shop closed in March. The light over the door is still on, and nobody admits to paying for it."),
            ]).echo(&[
                (Did("shop_snow"), "She has asked who will pay for a call to Moscow of fifty-one minutes."),
                (Did("shop_dead"), "Under repairs, she has entered one battery."),
                (Did("shop_reserves"), "Four hundred reservists drank the coffee of a year in one night, and have all paid."),
                (Did("shop_open"), "She has not switched off the light since that night."),
            ]).act(Act::Aftermath),
    ]).grows(&[("fin_last_shop", "You promised that no village would lose its last shop.")]),
];
