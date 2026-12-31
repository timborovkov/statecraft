//! Storylines about land, work and money: power from next door, oil, bread, beaches,
//! banks, doctors and people who arrive. Like all shared storylines they name no country.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    // ---- Electricity from across the border -------------------------------------------
    chain("line_lights", "Lights from Next Door", System(ANY), &[], &[
        step("offer", "The Cable from {near}", "lightning",
            "There is a gap in your supply of power, and {near} offers to fill it. One cable, twenty years, cheap power from the day it is switched on. Your engineers like the price. They like it less that the switch stands on the other side of the border.",
            &[
                choose("Sign for twenty years", "Take the cheap power and close the oldest plants.")
                    .does(&[Now(EnergyCapacity, 3), With(NEAR, 6), Mood(Of::Business, 4), Legit(-3), Mood(Of::Civic, -4)]).mark("lights_long").told("You signed for twenty years and closed your oldest power plants.").then("winter", 90, 150),
                choose("Sign for five years", "Pay more, and keep the old plants warm.")
                    .pay(0, 8).does(&[Now(EnergyCapacity, 2), With(NEAR, 2), Mood(Of::Business, -2)]).mark("lights_short").told("You signed for five years and kept the old plants warm.").then("winter", 90, 150),
                choose("Build your own plant at {town}", "Refuse the cable, and ask people for patience.")
                    .pay(0, 18).does(&[With(NEAR, -4), Now(Approval, -1)]).mark("lights_own").told("You refused the cable and began to build a plant at {town}.").then("site", 80, 130),
            ]).act(Act::Opening),
        step("winter", "A New Price by Telephone", "coins",
            "The energy minister of {near} has telephoned: the price will double on the first of the month. It is not in the contract. It is not politics either, the minister says, and then mentions a vote in an international organisation that will take place on the second.",
            &[
                choose("Pay the new price", "It is still cheaper than darkness.")
                    .pay(0, 12).does(&[With(NEAR, 3), Now(Prestige, -2)]).mark("lights_paid").told("You paid the new price.").then("night", 60, 110),
                choose("Read the contract aloud", "Publish it, with the telephone call.")
                    .does(&[With(NEAR, -8), Now(Prestige, 2), Legit(2), Mood(Of::Business, -6), Now(Approval, -3)]).mark("lights_aloud").told("You published the contract and the telephone call.").then("night", 40, 80),
                choose("Vote as they wish", "Nobody at home follows such votes.")
                    .does(&[With(NEAR, 6), Now(Prestige, -4), Mood(Of::Civic, -4)]).mark("lights_voted").told("You voted as {near} wished, and the price stayed as it was.").then("night", 70, 120),
            ]).echo(&[
                (Did("lights_long"), "The plants that you closed have already been sold for scrap."),
                (Did("lights_short"), "Your own old plants could carry two thirds of the load, if they start."),
            ]).act(Act::Turn),
        step("site", "Nobody Asked {town}", "crosshair",
            "The plant at {town} is already months behind and a third over budget. A row of houses is in the way, and an old woman in the last of them has had her picture in every paper. {near} lets it be known that the cable is still for sale, at a higher price.",
            &[
                choose("Build around the house", "Move the wall, the road and one of the chimneys.")
                    .pay(0, 10).does(&[Now(Approval, 3), Mood(Of::Civic, 3)]).mark("lights_around").told("You had the plant built around one house.").then("night", 70, 120),
                choose("Clear the row", "A country cannot wait for one kitchen.")
                    .does(&[Now(Approval, -4), Mood(Of::Civic, -5), Mood(Of::Business, 4)]).mark("lights_row").told("You had the whole row cleared.").then("night", 50, 90),
                choose("Buy the cable after all", "On their terms, and on television.")
                    .does(&[With(NEAR, 5), Now(Prestige, -4), Now(EnergyCapacity, 2)]).mark("lights_late").told("You bought the cable after all, on worse terms.").then("night", 60, 110),
            ]).act(Act::Turn),
        step("night", "Eleven Minutes Past Seven", "warning",
            "At eleven minutes past seven the lights went out in half of the country. The control room in {capital} says that the fault came over the border. The control room of {near} says the same. Lifts stand between floors, hospitals have power for six hours, and it is the evening of the cup final.",
            &[
                choose("Cut {near} off and start alone", "Pull the plug and bring the country up from nothing.")
                    .odds(45, Desk, &[(Did("lights_short"), 18, "the old plants are still warm"), (Did("lights_around"), 15, "the plant at {town} is ready"), (Did("lights_row"), 15, "the plant at {town} is ready"), (Did("lights_long"), -12, "the old plants are scrap")],
                        &[Legit(6), Now(Approval, 5), Now(Prestige, 3), With(NEAR, -6)], &[Now(Approval, -8), Legit(-4), With(NEAR, -6)])
                    .told("You cut the line to {near} and started the grid alone.")
                    .fates(("lights_alone", "The capital was lit again before midnight, by its own power."), ("lights_dark", "It took three days, and people still speak of them by number.")).then("after", 80, 140),
                choose("Call the engineers of {near}", "Leave the ministers out of it.")
                    .pay(10, 0).odds(55, Abroad, &[(Did("lights_paid"), 10, "you have always paid"), (Did("lights_voted"), 8, "they think that they owe you something"), (Did("lights_aloud"), -12, "they have read their own call in the papers")],
                        &[Now(Approval, 3), With(NEAR, 5)], &[Now(Approval, -5), With(NEAR, -4)])
                    .told("You let the engineers of both sides talk to each other.")
                    .fates(("lights_engineers", "They found it together: a burnt relay, older than both governments."), ("lights_lawyers", "They were told to hang up, and lawyers rang back instead.")).then("after", 80, 140),
                choose("Send power to the hospitals only", "Let the rest of the country use candles.")
                    .does(&[Now(Approval, -4), Mood(Of::Professionals, 5), Mood(Of::Business, -6)]).mark("lights_candles").told("You gave what was left to the hospitals, and the country used candles.").then("after", 70, 120),
            ]).echo(&[
                (Did("lights_paid"), "You have paid double for months, and this is what it bought."),
                (Did("lights_aloud"), "Half of the country is sure that this is the answer to the telephone call you published."),
                (Did("lights_late"), "The cable that you bought so late is the first thing that failed."),
                (Did("lights_own"), "An old, thin line still joins the two grids, and nobody had thought of it."),
                (Did("lights_around"), "In {town} one house is lit. It has always had its own generator."),
            ]).act(Act::Climax),
        step("after", "Who Holds the Switch", "scales",
            "The candles are back in their drawers, and the report on the night is on your desk. It says that the fault was small and the silence was large. {near} proposes a common control room on the border, with two flags and one switch. Your own people have three opinions, all of them loud.",
            &[
                choose("Build the common room", "Two flags, one switch, and somebody to call at night.")
                    .pay(8, 5).does(&[With(NEAR, 9), Trust(NEAR, 6), Now(Prestige, 1), Mood(Of::Business, 3), Mood(Of::Security, -3)]).told("You built a control room on the border. Its coffee machine was the first thing to be shared."),
                choose("Never need them again", "Spend whatever it takes on plants of your own.")
                    .pay(0, 20).does(&[Now(EnergyCapacity, 4), With(NEAR, -6), Legit(2)]).told("You built plants of your own, and the line to {near} ends in a field."),
                choose("Leave it as it was", "The night will not come back, probably.")
                    .does(&[Now(Influence, 4), Now(Approval, -2)]).told("You left everything as it was. People have kept the candles."),
            ]).echo(&[
                (Did("lights_alone"), "The grid has run alone since that night, and nobody dares to connect it again."),
                (Did("lights_dark"), "Children born nine months later are already being counted in jokes."),
                (Did("lights_engineers"), "The two engineers who found the relay send each other cards on the anniversary."),
                (Did("lights_lawyers"), "The lawyers of both sides have agreed on one thing, their fees."),
                (Did("lights_candles"), "No patient was lost that night, and the hospitals have written to say so."),
            ]).act(Act::Aftermath),
    ]).grows(&[("energy_security", "Your plans for energy counted on power that somebody had to deliver.")]).stirred(&[("short_of_power", "Your country had long needed more power than it made, and a neighbour had some to spare.")]).about(&[P::Near, P::Town]),

    // ---- A village on top of the oil --------------------------------------------------
    chain("line_creek", "The Black Creek", System(ANY), &[Makes(Good::Oil, 3), Under(G::Wealth, 9000)], &[
        step("creek", "The Water Has Changed Colour", "drop",
            "Production near {town} has grown month after month, and the water behind the wells has turned black. Families who live from it have brought you a bottle of it, tied with a ribbon. The company calls the bottle a provocation. The ministry calls it a sample, and has lost it.",
            &[
                choose("Stop the wells for a month", "Clean the water, and count what it costs.")
                    .pay(0, 14).does(&[Mood(Of::Farmers, 6), Mood(Of::Business, -7)]).mark("creek_stopped").told("You stopped the wells near {town} for a month.").then("list", 70, 120),
                choose("Pay the families", "A sum for each door, and a signature for each sum.")
                    .pay(0, 6).does(&[Now(Approval, 1), Mood(Of::Farmers, 2), Mood(Of::Business, -3)]).mark("creek_paid").told("You paid each family, against a signature.").then("tap", 60, 110),
                choose("Let the company deal with it", "They know their pipes better than you do.")
                    .does(&[Mood(Of::Business, 5), Mood(Of::Farmers, -7), Now(Cash, 5)]).mark("creek_company").told("You left the water to the company.").then("tap", 50, 90),
            ]).act(Act::Opening),
        step("list", "What {town} Wants", "scroll",
            "The water is brown again, which is progress. During the quiet month the people of {town} wrote a list: a tenth of the oil money, a doctor, and jobs that are not night watches. The company starts its pumps on Monday, with the list or without it.",
            &[
                choose("Grant the tenth", "Money for {town}, paid where people can see it.")
                    .pay(0, 12).does(&[Mood(Of::Farmers, 7), Loyal(-3), Legit(3)]).mark("creek_tenth").told("You granted {town} a tenth of the oil money.").then("fire", 80, 130),
                choose("Send the doctor first", "Start with the smallest line on the list.")
                    .pay(0, 3).does(&[Now(Approval, 2), Mood(Of::Farmers, -2)]).mark("creek_doctor").told("You sent {town} a doctor and asked it to wait for the rest.").then("fire", 60, 110),
                choose("Oil belongs to everybody", "Thank them for the list, and start the pumps.")
                    .does(&[Mood(Of::Farmers, -6), Mood(Of::Business, 4), Unrest(3)]).mark("creek_everybody").told("You told {town} that the oil belongs to everybody.").then("fire", 50, 90),
            ]).act(Act::Turn),
        step("tap", "Somebody Has Drilled a Tap", "gear",
            "The pipeline loses a tenth of its load between two hills near {town}. At night there are lanterns and jerry cans. Children sell petrol in lemonade bottles by the road, a soldier keeps the queue in order, and the company asks for permission to use its own guards.",
            &[
                choose("Allow the guards", "Private guards, private rules, on your soil.")
                    .does(&[Mood(Of::Business, 5), Mood(Of::Farmers, -6), Unrest(4)]).mark("creek_guards").told("You let the company bring its own guards.").then("fire", 50, 90),
                choose("Buy the lanterns out", "Offer the tappers work as pipeline wardens.")
                    .pay(0, 7).odds(50, Desk, &[(Did("creek_paid"), 8, "they know that you pay")], &[Mood(Of::Labour, 4)], &[Now(Administration, -2)])
                    .told("You offered the tappers work as wardens.")
                    .fates(("creek_wardens", "Forty of them took the uniform and closed the tap."), ("creek_both", "Forty of them took the uniform and kept the tap.")).then("fire", 70, 120),
                choose("Look away", "A tenth is what order costs there.")
                    .does(&[Now(Administration, -2), Now(Approval, 1)]).mark("creek_away").told("You looked away from the tap.").then("fire", 50, 90),
            ]).act(Act::Turn),
        step("fire", "The Hill Is Burning", "fire",
            "The pipeline has exploded at dawn, where people were queuing at a tap that somebody had drilled. The hill near {town} is on fire, and the hospital has nine beds. The company says that the line was tapped. The people say that it was thirty years old. Both are right, and you are expected to say which of them you mean.",
            &[
                choose("Go to the hospital", "Stand between the nine beds, without a speech.")
                    .pay(8, 0).odds(50, Home, &[(Did("creek_tenth"), 12, "{town} has had its share"), (Did("creek_doctor"), 12, "the doctor you sent is running the ward"), (Did("creek_guards"), -14, "the guards had shot at the queue"), (Did("creek_company"), -8, "you left the water to the company")],
                        &[Legit(6), Now(Approval, 5), Mood(Of::Farmers, 6)], &[Legit(-6), Now(Approval, -4)])
                    .told("You went to the hospital in {town}.")
                    .fates(("creek_beds", "Somebody gave you a chair, and you stayed until evening."), ("creek_door", "The families closed the door, and you waited in the yard.")).then("after", 80, 140),
                choose("Take the wells from the company", "A decree tonight, lawyers tomorrow.")
                    .does(&[Mood(Of::Business, -11), Mood(Of::Labour, 7), Now(Cash, -8), For(Income, 5, 1400)]).mark("creek_taken").told("You took the wells from the company by decree.").then("after", 90, 150),
                choose("Blame the thieves", "It was their tap, and their lantern.")
                    .does(&[Mood(Of::Business, 5), Mood(Of::Farmers, -11), Unrest(6), Legit(-3)]).mark("creek_blamed").told("You blamed the people who had stood in the queue.").then("after", 70, 120),
            ]).echo(&[
                (Did("creek_wardens"), "Nine of the dead are your own wardens, who had come to close a second tap."),
                (Did("creek_both"), "The first body to be named was wearing your uniform."),
                (Did("creek_away"), "Everybody knew about the tap, and everybody says so now."),
                (Did("creek_everybody"), "On a burnt wall somebody has written: this belongs to everybody."),
            ]).act(Act::Climax),
        step("after", "What Grows on the Hill", "tractor",
            "Months have gone by, and grass has come up on the hill near {town}. The new line runs deeper. The families have asked for a stone with the names on it. The builders of the line would pay for the stone, on condition that it may choose the sentence underneath.",
            &[
                choose("Let {town} write the sentence", "Whatever it says, and whoever it names.")
                    .does(&[Mood(Of::Farmers, 6), Legit(3), Mood(Of::Business, -5), Now(Prestige, -1)]).told("The sentence on the stone is one line long, and the line gives a year of construction."),
                choose("Put money aside for the time after oil", "A fund that no government may open, yours included.")
                    .pay(5, 15).does(&[For(Income, 6, 2000), Legit(4), Mood(Of::Business, 2)]).told("You started a fund for the time after the oil. It has one rule and forty exceptions, so far refused."),
                choose("No stone", "The hill is a working area.")
                    .does(&[Mood(Of::Business, 4), Mood(Of::Farmers, -5)]).told("You allowed no stone. Somebody plants bottles there, each tied with a ribbon."),
            ]).echo(&[
                (Did("creek_beds"), "The hospital has forty beds now, and a chair that nobody else uses."),
                (Did("creek_door"), "The families still write to you, and still do not invite you."),
                (Did("creek_taken"), "The wells are yours now, and so are the letters about the water."),
                (Did("creek_blamed"), "The courts have sentenced six people for a lantern."),
            ]).act(Act::Aftermath),
    ]).grows(&[
        ("export_offensive", "You asked for more to sell abroad, and the wells were opened wide."),
        ("energy_security", "You asked for more energy, and the wells were opened wide."),
    ]).stirred(&[("in_debt", "The state needed money to pay its debts, and the wells were opened wide."), ("poor", "The country was poor and its oil was not, and the wells were opened wide.")]).about(&[P::Town]),

    // ---- Bread in a poor country ------------------------------------------------------
    chain("line_grain", "The Empty Granary", System(ANY), &[Under(G::Wealth, 4500)], &[
        step("price", "A Fair Price for Grain", "grains",
            "The state is buying grain again, and this year's harvest is good. The question is the price. The farmers around {town} want what traders in {near} pay. The cities want what they have always paid. The granaries stand open, freshly painted and empty.",
            &[
                choose("Pay what {near} pays", "Buy everything, and let the cities complain.")
                    .pay(0, 16).does(&[Mood(Of::Farmers, 8), Mood(Of::Labour, -3)]).mark("grain_dear").told("You paid the farmers what traders in {near} would have paid.").then("rats", 80, 130),
                choose("Fix a low price by law", "Bread first. Farmers have always managed.")
                    .does(&[Mood(Of::Farmers, -8), Now(Approval, 3)]).mark("grain_cheap").told("You fixed a low price for grain by law.").then("border", 60, 110),
                choose("Buy half and trust the market", "Fill the granaries to the windows.")
                    .pay(0, 7).does(&[Mood(Of::Farmers, 2), Mood(Of::Labour, -2)]).mark("grain_half").told("You filled the granaries halfway.").then("border", 70, 120),
            ]).act(Act::Opening),
        step("rats", "Rats as Large as Cats", "search",
            "The granary at {town} reports a loss of four thousand tonnes, eaten by rats. An assistant has worked out how many rats that would take, and how large. The manager has a new roof, a new car and an uncle in the ministry, and shows visitors a stuffed rat of ordinary size.",
            &[
                choose("Weigh every granary", "On one day, everywhere, by people who are strangers there.")
                    .pay(10, 0).odds(50, Desk, &[], &[Now(Administration, 3), Legit(3)], &[Now(Administration, -2), Mood(Of::CivilService, -5)])
                    .told("You had every granary weighed on one day.")
                    .fates(("grain_weighed", "Nine managers were dismissed, and the losses stopped."), ("grain_warned", "By that morning, all scales in the country agreed with each other.")).then("drought", 80, 130),
                choose("Dismiss the manager", "One new roof, one lesson.")
                    .does(&[Now(Approval, 2), Now(Administration, -1)]).mark("grain_manager").told("You dismissed the manager in {town}.").then("drought", 70, 120),
                choose("Order more poison", "Accept the report, and answer it in kind.")
                    .does(&[Mood(Of::CivilService, 4), Legit(-3)]).mark("grain_poison").told("You accepted the report and ordered more poison.").then("drought", 60, 110),
            ]).act(Act::Turn),
        step("border", "Lorries without Lights", "path",
            "Grain costs twice as much in {near}, and every night lorries drive there without lights. Whole harvests vanish from the fields around {town} between one inspection and the next. The border guards have stopped asking for higher wages, which worries the officer who pays them.",
            &[
                choose("Close the border at night", "Soldiers on the road, and searchlights.")
                    .does(&[Mood(Of::Farmers, -6), With(NEAR, -5), Mood(Of::Security, 3)]).mark("grain_closed").told("You closed the border at night.").then("drought", 60, 110),
                choose("Raise the price", "Late, and for those who have something left.")
                    .pay(0, 12).does(&[Mood(Of::Farmers, 6), Now(Approval, -1)]).mark("grain_raised").told("You raised the price after all.").then("drought", 70, 120),
                choose("Tax the lorries", "If it leaves anyway, let it pay.")
                    .does(&[Now(Cash, 7), Now(Approval, -3), Legit(-2)]).mark("grain_taxed").told("You taxed the lorries and let them drive.").then("drought", 60, 100),
            ]).act(Act::Turn),
        step("drought", "The Dry Year", "warning",
            "The new harvest has failed, everywhere at once. In {town} bread is sold by the slice. Families walk towards {capital} along the main road, and the first of them have arrived at the edge of the city. What you have in your granaries is what you have. It will not be enough for everybody, and everybody can count.",
            &[
                choose("Open every granary now", "Feed them on the road, and pray for the next harvest.")
                    .odds(45, Desk, &[(Did("grain_dear"), 12, "the farmers sold you all they had"), (Did("grain_weighed"), 15, "every granary has been weighed once"), (Did("grain_warned"), -12, "the books are lies"), (Did("grain_poison"), -12, "the books are lies"), (Did("grain_cheap"), -10, "nobody sold you much"), (Did("grain_raised"), 8, "the last price brought grain in")],
                        &[Now(Approval, 6), Legit(6), Unrest(-4)], &[Now(Approval, -7), Legit(-6), Unrest(6)])
                    .told("You opened every granary.")
                    .fates(("grain_enough", "It lasted for nineteen weeks, and in the twentieth there was new grain."), ("grain_empty", "Behind the first row of sacks, in too many of them, there were bricks.")).then("after", 90, 150),
                choose("Ask the world for help", "Show the empty granaries to every camera that will come.")
                    .pay(10, 0).does(&[Now(FoodCapacity, 2), Now(Prestige, -7), Now(Approval, 1)]).mark("grain_help").told("You asked the world for help and showed the cameras everything.").then("after", 90, 150),
                choose("Feed {capital} first", "Governments fall in cities, not in fields.")
                    .does(&[Mood(Of::Farmers, -12), Loyal(4), Unrest(5), Legit(-4)]).mark("grain_capital").told("You fed the capital first and stopped the families on the main road.").then("after", 80, 140),
            ]).echo(&[
                (Did("grain_closed"), "Now the lorries come the other way, and your searchlights show them the road."),
                (Did("grain_taxed"), "The grain that you taxed is for sale in {near}, at four times the price."),
                (Did("grain_manager"), "The new manager at {town} has a new roof as well."),
            ]).act(Act::Climax),
        step("after", "Green Fields", "grains",
            "The bad year is over, and the fields around {town} are green. Nobody sleeps better yet. The farmers want to know this year's price before they sow. Your ministers bring the old plan, with the date changed.",
            &[
                choose("Let villages keep their own stores", "Many small doors, and a neighbour at each.")
                    .pay(0, 6).does(&[Mood(Of::Farmers, 8), Now(FoodCapacity, 2), Now(Administration, -2)]).told("You gave the keys to the villages. In {town} three grandmothers hold them, and they do not lend them out."),
                choose("Build bigger granaries", "Concrete, numbered, with your name over the gate.")
                    .pay(0, 14).does(&[Now(FoodCapacity, 3), Loyal(3), Mood(Of::Business, 3)]).told("You built bigger granaries. They can be seen from the border."),
                choose("Change the date and sign", "It was a good plan, apart from the weather.")
                    .does(&[Mood(Of::Farmers, -4), Now(Influence, 5)]).told("You changed the date on the old plan and signed it."),
            ]).echo(&[
                (Did("grain_enough"), "People still say nineteen weeks when they mean a long time, and they say it kindly."),
                (Did("grain_empty"), "One of the bricks lies on the desk of every inspector in the country."),
                (Did("grain_help"), "The foreign sacks have been sewn into shirts, and the flags on them do not wash out."),
                (Did("grain_capital"), "Nobody has counted those who turned back on the main road. In {town} they do it on Sundays."),
            ]).act(Act::Aftermath),
    ]).grows(&[("harvest_guarantee", "You promised the country better harvests, and somebody painted the granaries.")]).stirred(&[("short_of_food", "For months the country had grown less than it ate, and the state began to buy grain again."), ("poor", "In a poor country bread decides who governs, and the state began to buy grain again.")]).about(&[P::Near, P::Town]),

    // ---- A beach on an island ---------------------------------------------------------
    chain("line_beach", "The Long Beach", System(ANY), &[Alone], &[
        step("hotel", "Nine Hundred Rooms with a View", "waves",
            "A foreign group wants to build nine hundred rooms on the long beach near {port}. It is the last beach where boats are pulled up by hand. The group brings a model in a glass case, with tiny sunshades. There are no boats in the model, and it has a name for the bay that nobody here has heard.",
            &[
                choose("Approve the model as it is", "Nine hundred rooms, two thousand wages.")
                    .does(&[Mood(Of::Business, 7), Mood(Of::Farmers, -6), Now(Cash, 6)]).mark("beach_all").told("You approved nine hundred rooms.").then("wall", 80, 130),
                choose("Half the rooms, and the boats stay", "Put the boats into the glass case.")
                    .pay(8, 0).does(&[Mood(Of::Business, 2), Mood(Of::Farmers, 2), Now(EliteSupport, -2)]).mark("beach_half").told("You approved half of the rooms and kept a place for the boats.").then("wall", 80, 130),
                choose("Give the beach to {port}", "Let the fishing families run a few small houses.")
                    .does(&[Mood(Of::Farmers, 7), Mood(Of::Business, -6)]).mark("beach_families").told("You left the beach to the fishing families.").then("season", 80, 130),
            ]).act(Act::Opening),
        step("wall", "The Wall in the Water", "house",
            "To keep its sand, the hotel has built a wall out into the sea. The sand stays in front of the hotel. It is leaving everywhere else, and at {port} the waves now reach the coast road. An old captain has written to you that the last time anybody built in that water was before the great storm.",
            &[
                choose("Have the wall removed", "At their cost, before the season.")
                    .odds(45, Desk, &[], &[Mood(Of::Farmers, 6), Mood(Of::Business, -3)], &[Now(Cash, -8), Mood(Of::Business, -6)])
                    .told("You ordered the wall out of the water.")
                    .fates(("beach_removed", "It came down stone by stone, and the sand came back slowly."), ("beach_court", "A court abroad ordered you to pay for it, and it is still there.")).then("storm", 70, 120),
                choose("Build a second wall for {port}", "If walls work, let the town have one.")
                    .pay(0, 13).does(&[Now(Approval, 2)]).mark("beach_walls").told("You built a wall for {port} as well.").then("storm", 80, 130),
                choose("Thank the captain for the letter", "Storms are rare, and guests are not.")
                    .does(&[Mood(Of::Business, 4), Mood(Of::Farmers, -5)]).mark("beach_thanked").told("You thanked the old captain for the letter.").then("storm", 60, 110),
            ]).act(Act::Turn),
        step("season", "A Good Season, Badly Shared", "coins",
            "The small houses are full, and a foreign magazine has called the bay a secret, which ended it. Now everybody rents a room, a roof or a boat. The families who own the beach have become rich. The families behind the road clean for them, and have started to say so.",
            &[
                choose("Tax every bed", "One coin a night, for a school and a storm shelter.")
                    .does(&[Now(Cash, 5), Mood(Of::Business, -4), Mood(Of::Labour, 4)]).mark("beach_shelter").told("You taxed every bed to pay for a school and a storm shelter.").then("storm", 80, 130),
                choose("Let the others build too", "Behind the road, along the shore, wherever there is a view.")
                    .does(&[Mood(Of::Labour, 5), Now(Administration, -2)]).mark("beach_hill").told("You let everybody build, behind the road and along the shore.").then("storm", 70, 120),
                choose("Do nothing in a good year", "People quarrel about money when there is some.")
                    .does(&[Mood(Of::Labour, -4), Now(Influence, 4)]).mark("beach_quarrel").told("You did not interfere in a good year.").then("storm", 60, 110),
            ]).act(Act::Turn),
        step("storm", "The Storm Has a Name", "warning",
            "It will reach {port} in thirty hours. There are guests at the beach, families behind the road and one road out. The harbour master says that it may still turn. If you empty the coast and it turns, the season is over for nothing. The last government that waited has a square named after its victims.",
            &[
                choose("Empty the coast tonight", "Guests and families, in the same buses.")
                    .odds(60, Desk, &[(Did("beach_shelter"), 20, "there is a storm shelter"), (Did("beach_hill"), -12, "the shore is full of new houses"), (Did("beach_removed"), 6, "the sand still breaks the waves"), (Did("beach_all"), -6, "there are nine hundred rooms to empty")],
                        &[Legit(7), Now(Approval, 6), Now(Cash, -6), Mood(Of::Business, -7)], &[Now(Approval, -5), Now(Cash, -10), Unrest(3), Mood(Of::Business, -7)])
                    .told("You emptied the coast in one night.")
                    .fates(("beach_saved", "The storm took four hundred houses and nobody in them."), ("beach_jam", "The road jammed at the bridge, and the water found the last buses.")).then("after", 80, 140),
                choose("Send the guests out first", "They have aeroplanes waiting, and lawyers at home.")
                    .does(&[Mood(Of::Business, 5), Now(Approval, -8), Unrest(5), Now(Prestige, 2)]).mark("beach_guests").told("You sent the guests out first.").then("after", 80, 140),
                choose("Wait until morning", "It may still turn.")
                    .odds(30, Luck, &[(Did("beach_walls"), 6, "{port} has its wall")], &[Now(Approval, 2), Mood(Of::Business, 5)], &[Legit(-9), Now(Approval, -10), Now(Cash, -12)])
                    .told("You waited until morning.")
                    .fates(("beach_turned", "It turned, forty miles out, and took a lighthouse."), ("beach_waited", "It did not turn, and by morning the road was gone.")).then("after", 80, 140),
            ]).echo(&[
                (Did("beach_thanked"), "The old captain has already carried the family pictures inland."),
                (Did("beach_court"), "The wall is still in the water, and it points at {port}."),
                (Did("beach_half"), "The fishermen have offered their boats, if somebody will pay for the fuel."),
                (Did("beach_families"), "The families have taken their guests into their own houses and wait for your word."),
            ]).act(Act::Climax),
        step("after", "The Beach after the Warning", "anchor",
            "Storm or no storm, the sea has moved the beach a little to the left. The foreign group is back with its glass case, and this time the boats in it are painted. {port} has a meeting about the matter tonight. They have kept a chair for you, and it is not at the front.",
            &[
                choose("Take the chair and listen", "Say nothing until everybody else has.")
                    .pay(6, 0).does(&[Legit(4), Mood(Of::Farmers, 6), Mood(Of::Business, -4)]).told("You sat in the third row until midnight. The new rule, that nobody builds below the old captain's mark, is theirs."),
                choose("Sign with the group again", "The island has to live from something.")
                    .does(&[Mood(Of::Business, 7), For(Income, 5, 1400), Mood(Of::Farmers, -6), Now(Approval, -2)]).told("You signed with the group again. The boats in the glass case were to scale."),
                choose("Leave the new beach empty", "Let the sea keep something.")
                    .does(&[Now(Prestige, 2), Mood(Of::Business, -5), Mood(Of::Civic, 4)]).told("You left the new beach empty. Rare birds have been seen on it, and photographed too often."),
            ]).echo(&[
                (Did("beach_saved"), "The bus drivers of that night have never paid for a drink since."),
                (Did("beach_jam"), "There is a new bridge, twice as wide, with seven names on it."),
                (Did("beach_guests"), "On a wall by the airport is written: we were here first and left last."),
                (Did("beach_turned"), "Everybody here now believes that storms turn, and that worries the harbour master."),
                (Did("beach_waited"), "{port} has a new square, and your government is mentioned on its stone."),
            ]).act(Act::Aftermath),
    ]).grows(&[("export_offensive", "You asked what the islands could sell abroad, and somebody offered to sell the view.")]).stirred(&[("in_debt", "The islands owed more than they earned, and somebody offered to buy the view."), ("poor", "The islands had little to sell, and somebody offered to buy the view.")]).about(&[P::Port]),

    // ---- A bank that grew too fast ----------------------------------------------------
    chain("line_bank", "The Marble Floor", System(ANY), &[Over(G::Wealth, 8000), Over(G::People, 3)], &[
        step("rate", "Eight Percent and a Free Umbrella", "bank",
            "A small bank from {town} pays eight percent and gives every customer an umbrella. It has opened two hundred branches, all with marble floors. Your supervisor cannot say how it earns eight percent. Its founder has asked to finance your exporters, and to be photographed with you while doing so.",
            &[
                choose("Send in the supervisor", "Ask where the eight percent comes from.")
                    .pay(8, 0).does(&[Mood(Of::Business, -5), Now(Administration, 1)]).mark("bank_asked").told("You sent the supervisor into the bank.").then("answer", 60, 110),
                choose("Take the money, not the picture", "Accept the loan for the plan and stay out of the photograph.")
                    .does(&[Now(Cash, 14), Mood(Of::Business, 3), Legit(-2)]).mark("bank_loan").told("You took the loan and refused the photograph.").then("queue", 70, 120),
                choose("Smile for the photograph", "It is a success story, and your plan needs one.")
                    .does(&[Now(Cash, 14), Now(Approval, 2), Mood(Of::Business, 6), Legit(-4), Now(Administration, -1)]).mark("bank_picture").told("You took the loan and smiled for the photograph.").then("queue", 60, 110),
            ]).act(Act::Opening),
        step("answer", "A Very Honest Supervisor", "search",
            "The answer has arrived: the eight percent comes from next month's customers. The supervisor is sure, and has slept badly. If this becomes known, six hundred thousand savers lose their money on the same day. If it does not, it will soon be eight hundred thousand.",
            &[
                choose("Close it on Friday evening", "One weekend, all branches, no warning.")
                    .odds(50, Desk, &[], &[Legit(3), Now(Cash, -8)], &[Now(Approval, -4), Now(Cash, -12)])
                    .told("You had the bank closed on a Friday evening.")
                    .fates(("bank_friday", "The doors were shut before anybody could run, and every saver had a letter that promised an answer."), ("bank_leaked", "On Friday noon somebody told somebody.")).then("run", 40, 80),
                choose("Find a stronger bank to swallow it", "Quietly, and with a present for the trouble.")
                    .pay(12, 12).does(&[Mood(Of::Business, 4)]).mark("bank_swallowed").told("You paid a stronger bank to swallow it.").then("run", 70, 120),
                choose("Give the founder three months", "Perhaps the ships will come in.")
                    .does(&[Mood(Of::Business, 3), Legit(-2)]).mark("bank_months").told("You gave the founder three months.").then("run", 60, 100),
            ]).act(Act::Turn),
        step("queue", "The Queue in {town}", "users",
            "It rained in {town} on Tuesday, and forty people waited under forty identical umbrellas in front of the bank for it to open. A newspaper printed the picture. On Wednesday there were four thousand. The founder calls it proof of the bank's popularity.",
            &[
                choose("Stand in the queue yourself", "Pay something in, in front of everybody.")
                    .odds(40, Circle, &[(Did("bank_picture"), -10, "people have seen you there before")], &[Now(Approval, 3), Mood(Of::Business, 5)], &[Now(Approval, -4), Legit(-3)])
                    .told("You stood in the queue and paid something in.")
                    .fates(("bank_calm", "The queue went home, for the time being."), ("bank_joke", "The queue laughed, and doubled.")).then("run", 60, 110),
                choose("Guarantee every deposit", "Up to the last coin, in one sentence.")
                    .does(&[Now(Approval, 5), Mood(Of::Business, 4), Now(Cash, -10)]).mark("bank_guarantee").told("You guaranteed every deposit in one sentence.").then("run", 60, 110),
                choose("Say that it is a private bank", "It is, and now everybody knows it.")
                    .does(&[Now(Approval, -4), Mood(Of::Business, -5)]).mark("bank_private").told("You said that it was a private bank.").then("run", 40, 80),
            ]).act(Act::Turn),
        step("run", "Monday, Nine O'Clock", "clock",
            "The founder was seen on an aeroplane on Sunday, without an umbrella. At nine o'clock on Monday savers stood in front of two hundred shut branches, and by ten the queues stood in front of the other banks as well. The central bank gives you until noon. After that, it says, there will be nothing left to decide.",
            &[
                choose("Save the savers, not the bank", "Pay out small accounts from the treasury and let the rest fall.")
                    .pay(0, 24).does(&[Now(Approval, 5), Mood(Of::Labour, 6), Mood(Of::Business, -8), Legit(3)]).mark("bank_small").told("You paid the small savers and let the bank fall.").then("after", 80, 140),
                choose("Close every bank for a week", "Weigh them one by one behind closed doors.")
                    .odds(45, Desk, &[(Did("bank_asked"), 15, "your supervisor knows where to look"), (Did("bank_months"), -12, "everybody will ask what you knew"), (Did("bank_guarantee"), 8, "people have your word")],
                        &[Legit(5), Now(Administration, 2)], &[Now(Approval, -7), Mood(Of::Business, -8), Unrest(5)])
                    .told("You closed every bank for a week.")
                    .fates(("bank_week", "On the eighth day they opened, and the queues were short."), ("bank_barter", "By the fifth day people were paying with cigarettes.")).then("after", 80, 140),
                choose("Let it fall", "Eight percent was never a promise of yours.")
                    .does(&[Now(Approval, -8), Mood(Of::Labour, -7), Mood(Of::Business, 3), Now(Prestige, 1)]).mark("bank_fell").told("You let the bank fall.").then("after", 70, 120),
            ]).echo(&[
                (Did("bank_picture"), "Every paper has found the photograph."),
                (Did("bank_loan"), "Your export plan is among the first things that the bank can no longer pay for."),
                (Did("bank_leaked"), "The names of those who came on that Friday noon are being read out on the radio."),
                (Did("bank_swallowed"), "The stronger bank is no longer the stronger bank."),
                (Did("bank_calm"), "The people who trusted you in the queue are at the front of it again."),
                (Did("bank_private"), "Somebody has written the word private over the door."),
            ]).act(Act::Climax),
        step("after", "What to Do with the Marble", "gavel",
            "The founder has been found in a very warm country, and will be brought back if you insist. Two hundred marble floors are for sale. In {town} the main branch stands empty, and the umbrellas have become a kind of badge. People hold them up in the rain without a word when an official walks past.",
            &[
                choose("Insist on a trial", "In {town}, in the main branch, on the marble.")
                    .pay(12, 0).does(&[Legit(5), Mood(Of::Business, -4), Now(Prestige, 1)]).told("The trial took place on the marble floor. The accused asked for an umbrella and was given one."),
                choose("Write rules that bore everybody", "Three hundred pages on where interest may come from.")
                    .does(&[Now(Administration, 2), Mood(Of::Business, -6), Legit(1)]).told("You wrote three hundred pages of rules, and nobody has been given an umbrella since."),
                choose("Let the matter dry", "The warm country has no treaty with yours.")
                    .does(&[Now(Approval, -3), Mood(Of::Business, 4)]).told("You let the matter dry. It has rained a good deal since."),
            ]).echo(&[
                (Did("bank_small"), "The small savers have their money. The large ones have lawyers."),
                (Did("bank_week"), "Bankers now call it the quiet week, and economists come to study it."),
                (Did("bank_barter"), "In some villages prices are still quoted in cigarettes."),
                (Did("bank_fell"), "Half of {town} works a second job to earn the first one back."),
            ]).act(Act::Aftermath),
    ]).grows(&[("export_offensive", "Your exporters needed credit, and somebody was very eager to lend.")]).stirred(&[("rich_and_calm", "Things had gone well for so long that nobody asked how anybody earned eight percent.")]).about(&[P::Town]),

    // ---- Doctors who leave ------------------------------------------------------------
    chain("line_doctors", "The Last Doctor", System(ANY), &[Under(G::Wealth, 9000), Over(G::People, 1)], &[
        step("letter", "Fourteen Envelopes", "medic",
            "This month all fourteen doctors of the hospital in {town} received the same envelope from {friend}: a contract, a flat and twelve times the wage. Nine have packed. The old surgeon has sent you the fifteenth envelope, which was addressed to the porter.",
            &[
                choose("Pay them more", "Not twelve times. Three times, and a house.")
                    .pay(0, 14).does(&[Mood(Of::Professionals, 7), Mood(Of::Labour, -2)]).mark("doctors_paid").told("You offered your doctors three times the wage and a house.").then("ward", 70, 120),
                choose("Bind them for five years", "The country paid for their studies. Let it have something back.")
                    .does(&[Mood(Of::Professionals, -8), Now(Approval, 2)]).mark("doctors_bound").told("You bound every doctor to the country for five years.").then("ward", 60, 110),
                choose("Let them go", "They will send money home. Money is also medicine.")
                    .does(&[Now(Cash, 4), With(FRIEND, 3), Now(Approval, -2)]).mark("doctors_gone").told("You let the doctors go.").then("ward", 60, 110),
            ]).act(Act::Opening),
        step("ward", "The Night Nurse Decides", "bell",
            "In the hospital at {town} the night nurse has begun to operate, because nobody else was there. The first four patients lived. A paper calls the nurse a saint, the medical board calls it a crime, and the health ministry of {friend} asks politely whether nurses are for hire as well.",
            &[
                choose("Make it legal", "Train nurses to do what they already do.")
                    .pay(5, 4).odds(55, Desk, &[], &[Mood(Of::Labour, 4), Now(Approval, 3)], &[Now(Approval, -3), Mood(Of::Professionals, -5)])
                    .told("You let nurses do what they were already doing.")
                    .fates(("doctors_nurses", "Within months there were two hundred of them."), ("doctors_fifth", "The fifth patient died, and the board held a press conference.")).then("fever", 70, 120),
                choose("Ask {friend} for a doctor back", "One for every ten they took, on loan.")
                    .pay(10, 0).odds(45, Abroad, &[(Did("doctors_gone"), 8, "you let them go without a word")], &[With(FRIEND, 3), Mood(Of::Professionals, 3)], &[With(FRIEND, -4), Now(Prestige, -2)])
                    .told("You asked {friend} to lend you some of your own doctors.")
                    .fates(("doctors_loan", "Six came, for a year, with their own tents."), ("doctors_brochure", "You received a brochure about working abroad.")).then("fever", 70, 120),
                choose("Uphold the board", "Rules are what a hospital has when it has nothing else.")
                    .does(&[Mood(Of::Professionals, 5), Mood(Of::Labour, -6), Now(Approval, -3)]).mark("doctors_board").told("You upheld the board, and the night nurse was suspended.").then("fever", 50, 90),
            ]).echo(&[
                (Did("doctors_bound"), "Your doctors may not leave the country, so they have left {town} for {capital}."),
                (Did("doctors_paid"), "Three times the wage came too late for the nine who had packed."),
        ]).act(Act::Turn),
        step("fever", "Forty Beds, Three Hundred Patients", "warning",
            "A fever has come to {town} with the rains. There are forty beds and three hundred patients, and the old surgeon has not slept since Thursday. {friend} has stopped flights from your country. Someone there has noticed that half of the doctors who know this fever are yours, and work in clinics for the tired and rich.",
            &[
                choose("Call your doctors home", "On the radio, by name, one after the other.")
                    .odds(40, Home, &[(Did("doctors_paid"), 15, "there are houses waiting for them"), (Did("doctors_bound"), -10, "they remember the five years"), (Did("doctors_gone"), 8, "you had let them go in peace"), (Did("doctors_board"), -6, "they know what happened to the nurse")],
                        &[Legit(8), Now(Approval, 6), Mood(Of::Professionals, 6), With(FRIEND, -8)], &[Now(Approval, -5), Legit(-4), With(FRIEND, -8)])
                    .told("You read the names of your doctors on the radio.")
                    .fates(("doctors_home", "Two hundred and eight of them came, on some very odd aeroplanes."), ("doctors_silence", "Four of them came, and one was the porter's daughter.")).then("after", 80, 140),
                choose("Close {town}", "Nobody in, nobody out, until the fever burns out.")
                    .does(&[Now(Approval, -5), Unrest(6), Mood(Of::Security, 3), With(FRIEND, 4)]).mark("doctors_closed").told("You closed {town} until the fever had burned out.").then("after", 80, 140),
                choose("Send every medical student", "Second year and above. Give them the old surgeon's notes.")
                    .pay(0, 5).odds(50, Luck, &[(Did("doctors_nurses"), 18, "two hundred trained nurses are with them"), (Did("doctors_loan"), 10, "six doctors with tents know what to do")],
                        &[Now(Approval, 6), Mood(Of::Professionals, 5)], &[Now(Approval, -7), Legit(-5)])
                    .told("You sent every medical student to {town}.")
                    .fates(("doctors_students", "They learned in three weeks what usually takes six years."), ("doctors_wall", "Nine of them are on the wall of the faculty now.")).then("after", 80, 140),
            ]).echo(&[
                (Did("doctors_board"), "The suspended nurse has come back without asking, and nobody has mentioned the rules."),
                (Did("doctors_fifth"), "People remember the fifth patient, and bring the sick too late."),
                (Did("doctors_brochure"), "The brochure has a picture of the old surgeon's best pupil on it."),
            ]).act(Act::Climax),
        step("after", "The Fifteenth Envelope", "envelope",
            "The fever is over. The old surgeon has retired, and left you the envelope that was meant for the porter, still closed. {friend} proposes an agreement: it would pay for each doctor it takes. The ministry has worked out a price per head. The faculty asks you not to call it that.",
            &[
                choose("Take the money and build a faculty", "Train two for each one that leaves.")
                    .does(&[Now(Cash, 7), With(FRIEND, 4), Mood(Of::Professionals, -4), For(Research, 2, 1400)]).told("You took the money and trained two for every one who left. Some of the second ones stay."),
                choose("Refuse to name a price", "Raise wages at home, every year a little.")
                    .pay(0, 14).does(&[Mood(Of::Professionals, 7), Legit(3), Now(Prestige, 2)]).told("You named no price. The hospital in {town} has fourteen doctors, and one of them is homesick for somewhere else."),
                choose("Open the envelope", "See what they offered a porter.")
                    .does(&[Now(Influence, 4), Now(Approval, -1)]).told("You opened the envelope. It was a better offer than yours."),
            ]).echo(&[
                (Did("doctors_home"), "Of those who came home for the fever, sixty have not gone back."),
                (Did("doctors_silence"), "The four who came have a ward each."),
                (Did("doctors_closed"), "In {town} the barrier still stands by the road, and children swing on it."),
                (Did("doctors_students"), "The students of that year are allowed to skip one examination. They choose which."),
                (Did("doctors_wall"), "At the faculty nine lamps are lit every year, and the parents come."),
            ]).act(Act::Aftermath),
    ]).grows(&[("social_contract", "You promised to look after everybody, and somebody richer needed your doctors as well.")]).stirred(&[("poor", "Your country could train doctors, but had long been unable to pay them.")]).about(&[P::Friend, P::Town]),

    // ---- People who arrive ------------------------------------------------------------
    chain("line_arrivals", "The Night Bus", System(ANY), &[Over(G::Wealth, 9500)], &[
        step("bus", "Two Hundred People at the School", "users",
            "Your country has a good name, your factories need hands, and the news has travelled. Last night one bus drove to and fro until two hundred people were in {town}, where nobody expected them. They slept in the gymnasium. This morning the school wants its gymnasium back, and the mayor wants to know who decided this. Nobody did.",
            &[
                choose("Give them papers and work", "The nearest factory has been looking for a year.")
                    .does(&[Mood(Of::Business, 6), Mood(Of::Labour, -5), Mood(Of::Civic, 4)]).mark("bus_papers").told("You gave the people from the bus papers and work.").then("street", 80, 130),
                choose("Spread them over the country", "Ten here, ten there, and no more buses at night.")
                    .pay(6, 5).does(&[Now(Administration, 1), Mood(Of::Farmers, -3)]).mark("bus_spread").told("You spread them over the country, ten at a time.").then("street", 70, 120),
                choose("Send the bus back", "It still has fuel, and the driver knows the way.")
                    .does(&[Mood(Of::Civic, -8), Now(Approval, 2), Now(Prestige, -2)]).mark("bus_on").told("You sent the bus back the way it had come.").then("street", 60, 110),
            ]).act(Act::Opening),
        step("street", "One Street, Two Bakeries", "house",
            "There is a street in {town} with two bakeries now, and a queue in front of only one of them. A window has been broken, then another. A local politician walks through the street every evening with a camera, and calls it an inspection. The two bakers have not yet spoken to each other.",
            &[
                choose("Go and buy bread, twice", "Eat both, slowly, in front of the camera.")
                    .odds(50, Circle, &[(Did("bus_on"), -10, "people know what you did with the bus")], &[Mood(Of::Civic, 5), Now(Approval, 3)], &[Now(Approval, -3), Votes(-3)])
                    .told("You bought bread in both shops.")
                    .fates(("bus_bread", "The two bakers were introduced to each other by the crowd."), ("bus_crumbs", "The picture of you chewing was not a success.")).then("vigil", 60, 110),
                choose("Send more police", "One officer for each window.")
                    .does(&[Mood(Of::Security, 4), Now(Approval, 1), Mood(Of::Civic, -3)]).mark("bus_police").told("You sent more police into the street.").then("vigil", 60, 110),
                choose("Promise an end to buses", "Take the wind out of the politician's walk.")
                    .does(&[Now(Approval, 3), Mood(Of::Business, -6), Mood(Of::Civic, -6)]).mark("bus_ended").told("You promised that no more buses would come.").then("vigil", 50, 90),
            ]).act(Act::Turn),
        step("vigil", "The Fire in the Second Bakery", "fire",
            "The second bakery burned last night, and two people were asleep above it. Both sides of the street are out with candles, on opposite pavements. The politician with the camera has announced a march through {town} on Saturday. So has everybody else. Between the two pavements there are six metres and forty police officers.",
            &[
                choose("Forbid both marches", "Nobody walks on Saturday.")
                    .odds(50, Desk, &[(Did("bus_police"), 12, "the officers know the street"), (Did("bus_ended"), -8, "one side thinks that you belong to it")], &[Unrest(-3), Legit(2)], &[Unrest(7), Legit(-5)])
                    .told("You forbade both marches.")
                    .fates(("bus_still", "On Saturday the street was empty, and somebody swept it."), ("bus_both", "Both of them walked, and met.")).then("after", 80, 140),
                choose("Walk with the candles", "On which pavement? In the middle.")
                    .pay(8, 0).odds(45, Home, &[(Did("bus_bread"), 20, "both bakers walk beside you"), (Did("bus_papers"), 6, "the factory has closed for the day"), (Did("bus_crumbs"), -8, "nobody takes you quite seriously there"), (Did("bus_on"), -10, "nobody has forgotten the first bus")],
                        &[Legit(8), Mood(Of::Civic, 8), Now(Approval, 3)], &[Now(Approval, -6), Votes(-6), Unrest(3)])
                    .told("You walked down the middle of the street.")
                    .fates(("bus_middle", "By the end of it there was only one pavement."), ("bus_alone", "You reached the end of the street with your driver.")).then("after", 80, 140),
                choose("Close the border on Saturday", "Give the march something to celebrate, and hope that it goes home.")
                    .does(&[Now(Approval, 4), Mood(Of::Civic, -10), Mood(Of::Business, -6), Now(Prestige, -4)]).mark("bus_border").told("You closed the border on the Saturday of the march.").then("after", 80, 140),
            ]).act(Act::Climax),
        step("after", "The Gymnasium", "graduation",
            "The school in {town} has its gymnasium back, and in it the last class of the year receives its papers. A girl who came on a night bus has the best marks and will speak for the class. The school has asked you to come. So has the politician, who will be standing outside with the camera.",
            &[
                choose("Sit in the front row", "And write a law about who may stay, so that nobody has to guess.")
                    .pay(8, 0).does(&[Legit(4), Mood(Of::Civic, 6), Mood(Of::Business, 4), Now(Approval, -2)]).told("You sat in the front row. She spoke about the night, the bus, and who had brought blankets."),
                choose("Send your regards", "There are many schools, and this one is watched.")
                    .does(&[Now(Influence, 4), Mood(Of::Civic, -2)]).told("You sent your regards, and they were read out last."),
                choose("Talk to the politician outside", "Half of the country is standing there too.")
                    .does(&[Now(Approval, 3), Votes(4), Mood(Of::Civic, -7)]).told("You spent the hour outside with the camera. Through the window one could hear the applause."),
            ]).echo(&[
                (Did("bus_still"), "The street has one bakery again, with two names over the door."),
                (Did("bus_both"), "The windows are new, and thicker."),
                (Did("bus_middle"), "Every year on that Saturday the street is closed to cars, and tables are carried out."),
                (Did("bus_alone"), "Your driver has been invited too, as a guest of honour."),
                (Did("bus_border"), "The factory at the edge of the town has moved to where the hands are."),
            ]).act(Act::Aftermath),
    ]).grows(&[
        ("social_contract", "You promised security to everyone in the country, and more people came into it."),
        ("harvest_guarantee", "You wanted good harvests, and somebody has to bring them in."),
    ]).stirred(&[("rich_and_calm", "Life in your country had been good for so long that the news of it had travelled.")]).under(VOTE).about(&[P::Town]),
];
