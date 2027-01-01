//! Storylines that open in any country whose situation and policies fit.
//!
//! No country is named here. A storyline grows out of a focus that every national plan has
//! in some form, asks for a system of rule and for facts about the country, and speaks of
//! `{friend}`, `{near}`, `{town}` or `{works}`: `cast.rs` finds them in the campaign as it
//! stands that day. Everything that happens is invented, and nothing retells a real event.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    // ---- A works that is dying, where people vote -------------------------------------
    chain("line_works", "The Last Shift", System(ANY), &[], &[
        step("loan", "A Letter from {town}", "factory",
            "The {works} at {town} asks for a state loan to survive the year. Whole streets of the town live from it. The finance ministry answers that the money has been given out, and that a rescue was not on the list. {town} wants to know whether that is your last word.",
            &[
                choose("Lend the money quietly", "Call it a grant for roads, and hope that nobody reads the accounts.")
                    .pay(0, 12).does(&[Mood(Of::Labour, 4), Now(Approval, 1)]).mark("works_secret").told("You lent the money and hid it under roads and bridges.").then("ledger", 60, 110),
                choose("Look for a buyer abroad", "Spend your name and your contacts on finding a new owner.")
                    .pay(15, 0).odds(45, Abroad, &[], &[Mood(Of::Business, 4)], &[Mood(Of::Labour, -5), Now(Prestige, -1)])
                    .told("You looked for a buyer abroad.")
                    .fates(("works_buyer", "One signed, but only for half of the {works}."), ("works_no_buyer", "The last of them left after a week with the order books.")).then("gates", 60, 110),
                choose("Refuse the loan", "Keep the rules. The {works} will begin to close within weeks.")
                    .does(&[Mood(Of::Business, 4), Mood(Of::Labour, -7)]).mark("works_refused").told("You refused the loan, and {town} heard it on the radio.").then("gates", 50, 90),
            ]).act(Act::Opening),
        step("gates", "{town} at the Gates", "fist",
            "Half of the {works} stands still. Its workers have occupied the rest, and their families pass food through the gates. Buses arrive from other towns every morning. The unions speak of a march on {capital}.",
            &[
                choose("Go to the gates yourself", "Face the town without a platform between you and the crowd.")
                    .pay(10, 0).odds(50, Circle, &[(Did("works_buyer"), 10, "half of the {works} has a future"), (Did("works_refused"), -5, "the town heard the refusal on the radio")], &[Now(Approval, 3), Mood(Of::Labour, 6)], &[Now(Approval, -4), Mood(Of::Labour, -4)])
                    .told("You went to the gates yourself.")
                    .fates(("works_heard", "They shouted for two hours, and you stayed until the end."), ("works_driven", "Your car was driven back in front of the cameras.")).then("march", 50, 90),
                choose("Have the police clear it", "End the occupation, whatever the pictures look like.")
                    .does(&[Mood(Of::Business, 6), Mood(Of::Labour, -10), Unrest(5)]).mark("works_police").told("You had the police clear the {works} before dawn.").then("march", 40, 70),
                choose("Wait until the strike pay runs out", "Say nothing. Strike pay is low and savings are short.")
                    .does(&[Mood(Of::Labour, -5), Now(Approval, -2)]).mark("works_waited").told("You waited for the strike to end by itself.").then("march", 60, 100),
            ]).echo(&[
                (Did("works_buyer"), "The new owner wants only half of the workforce, and will not say which half."),
                (Did("works_no_buyer"), "A sign at the gate counts the days since the last buyer left."),
                (Did("works_refused"), "Your refusal is painted on the wall in letters two metres high."),
            ]).act(Act::Turn),
        step("ledger", "An Honest Accountant", "search",
            "An auditor has found the {works} under roads and bridges. The opposition has the figures and reads your own words about money aloud in {house}. The money is already spent. The unions fear that it was the last, and speak of a march on {capital}.",
            &[
                choose("Admit it and defend the town", "Say that you broke the rules on purpose, and why.")
                    .does(&[Mood(Of::Labour, 6), Mood(Of::Business, -7), Now(Prestige, -2)]).mark("works_admitted").told("You admitted the loan and defended it.").then("march", 50, 90),
                choose("Blame the ministry", "Claim that a senior official acted alone.")
                    .odds(40, Desk, &[], &[Now(Approval, 1)], &[Legit(-6), Votes(-8)])
                    .told("You blamed the ministry.")
                    .fates(("works_blamed", "An official took early retirement and kept silent."), ("works_caught", "The official had kept your letter.")).then("march", 50, 90),
                choose("Call the money back", "Obey the rules now, and close the {works} yourself.")
                    .does(&[Now(Cash, 6), Mood(Of::Labour, -10), Mood(Of::Business, 4)]).mark("works_called").told("You called the money back.").then("march", 40, 70),
            ]).act(Act::Turn),
        step("march", "The March on {capital}", "megaphone",
            "The people of {town} have reached {capital}, and half of the country has joined them on the way. Members of your own party from the industrial seats will vote against the budget tonight unless the {works} is saved. Your rules, the town or your majority: one of them will not survive the night.",
            &[
                choose("Break your own rules", "Take the {works} into public hands and explain it to the lenders in the morning.")
                    .pay(0, 30).does(&[Mood(Of::Labour, 10), Mood(Of::Business, -9), Votes(6), Legit(-4), For(Income, -6, 1400)]).mark("works_saved").told("You broke your own rules and bought the {works}.").then("after", 90, 150),
                choose("Offer {town} another trade", "Close it, and pay for new roads, workshops and a college instead.")
                    .pay(20, 14).does(&[Mood(Of::Labour, -4), Works(-1), For(Income, 5, 1400)]).mark("works_trade").told("You let the {works} go and promised {town} another trade.").then("after", 100, 160),
                choose("Hold the vote and win it", "Give nothing, and find out who your friends are.")
                    .odds(50, Circle, &[(Did("works_heard"), 12, "you stayed and listened at the gates"), (Did("works_admitted"), 6, "you did not hide the loan"), (Did("works_police"), -12, "the police cleared the {works}"), (Did("works_caught"), -12, "you blamed an innocent official")],
                        &[Legit(4), Mood(Of::Business, 7), Mood(Of::Labour, -8), Works(-1)], &[Now(LegislativeSupport, -9), Now(Approval, -5), Legit(-5), Mood(Of::Labour, 4)])
                    .told("You held the vote.")
                    .fates(("works_won", "You won it narrowly, and the {works} was closed that week."), ("works_lost", "You lost it narrowly, and the {works} was saved against your will.")).then("after", 80, 140),
            ]).echo(&[
                (Did("works_heard"), "Some of the marchers remember that you came to the gates."),
                (Did("works_driven"), "The pictures of your car turning back are on every second banner."),
                (Did("works_police"), "At the front walk the people whom the police carried out of the {works}."),
                (Did("works_waited"), "At the front walk the families who waited for months for a word from you."),
                (Did("works_admitted"), "A few banners thank you for the loan. Most ask what comes next."),
                (Did("works_called"), "The banners show the date on which you took the money back."),
            ]).act(Act::Climax),
        step("after", "{town} Votes", "envelope",
            "The mayor of {town} has resigned, and the vote for the office is the first chance its people have to answer you. Reporters have taken every hotel room in {town}. Whatever you say here will be quoted wherever a factory is in trouble.",
            &[
                choose("Campaign there in person", "Let the town judge you, with the whole country watching.")
                    .pay(10, 0).odds(40, Circle, &[(Did("works_saved"), 25, "the {works} is open"), (Did("works_trade"), 14, "the first new workshops have opened"), (Did("works_heard"), 6, "you came once before"), (Did("works_won"), -10, "the {works} is gone"), (Did("works_police"), -10, "the town remembers the police")],
                        &[Votes(8), Legit(4)], &[Votes(-7), Now(Approval, -3)])
                    .told("You campaigned in {town} yourself.")
                    .fates(("works_kept", "Your candidate won by a few hundred votes."), ("works_gone", "Your candidate lost, and you shook every hand on the way out.")),
                choose("Rewrite the budget rules", "Allow for towns like this one, and admit that the first version was wrong.")
                    .does(&[Mood(Of::Labour, 6), Mood(Of::Business, -6), Now(Prestige, -1), Legit(1)]).told("You rewrote the rules, with a clause that everybody calls the {town} clause."),
                choose("Send a junior minister", "Lose quietly and keep your distance.")
                    .does(&[Votes(-5), Now(Influence, 4), Mood(Of::Labour, -4)]).told("You sent a junior minister, who lost the vote and then the way to the station."),
            ]).echo(&[
                (Did("works_saved"), "The {works} is running again, at a loss that the finance ministry prints every month."),
                (Did("works_trade"), "Where the {works} stood there are workshops, with jobs for one in three of those who lost theirs."),
                (Did("works_won"), "The {works} is scrap. Your rules are intact, and both sides mention it."),
                (Did("works_lost"), "The {works} is open against your will. {town} knows whom to thank, and it is not you."),
            ]).act(Act::Aftermath),
    ]).grows(&[("growth_compact", "You decided where the money goes, and a rescue for one town was not on the list.")]).stirred(&[("in_debt", "The state had lived on borrowed money for so long that one more loan was one too many.")]).under(VOTE).about(&[P::Works, P::Town]),

    // ---- The same trouble, where nobody may strike ------------------------------------
    chain("line_quota", "Wages in Coupons", System(ANY), &[], &[
        step("coupons", "Paid in Coupons", "scroll",
            "For five months the {works} at {town} has had no cash for wages. Its director pays the workers in coupons that only the director's own shop accepts. The ministry reports that all targets are met. A foreman has written to you, and signed the letter with a full name.",
            &[
                choose("Send the wages in cash", "Pay what is owed, and ask no questions about the books.")
                    .pay(0, 14).does(&[Mood(Of::Labour, 6), Now(Approval, 2)]).mark("quota_paid").told("You sent the unpaid wages to {town} in cash.").then("books", 60, 110),
                choose("Send an inspector to {town}", "Find out what the {works} makes, and for whom.")
                    .pay(8, 0).does(&[Mood(Of::CivilService, -3)]).mark("quota_inspector").told("You sent an inspector to look at the books.").then("books", 50, 100),
                choose("Forward the letter to the director", "Let the {works} settle its own affairs.")
                    .does(&[Mood(Of::Labour, -6)]).mark("quota_forwarded").told("You forwarded the letter to the director, with the name on it.").then("silence", 40, 80),
            ]).act(Act::Opening),
        step("books", "Two Sets of Books", "book",
            "The {works} keeps two sets of books. In one of them it makes half of what it does in the other, and the difference has been sold abroad for years. The director is a cousin of somebody who sits very close to you, and says so on the telephone.",
            &[
                choose("Arrest the director", "Let {circle} learn it from the evening news.")
                    .odds(50, Desk, &[(Did("quota_inspector"), 12, "your inspector has copied both books")], &[Legit(4), Loyal(-3), Now(Cash, 8)], &[Loyal(-7), Now(Administration, -2)])
                    .told("You ordered the arrest of the director.")
                    .fates(("quota_arrested", "The director was found at the airport, with one of the two books."), ("quota_escaped", "The director had been warned, and left with both books.")).then("night", 60, 110),
                choose("Make the cousin pay it back", "Settle it in the family, and tell nobody.")
                    .does(&[Now(Cash, 6), Loyal(2), Legit(-3)]).mark("quota_family").told("You settled the matter in the family.").then("night", 60, 110),
                choose("Close both books", "The figures have been praised abroad. Leave them as they are.")
                    .does(&[Loyal(4), Now(Administration, -2)]).mark("quota_closed").told("You had both books locked away.").then("night", 50, 90),
            ]).act(Act::Turn),
        step("silence", "The Machines Stop", "fist",
            "The foreman who wrote to you has been dismissed, and on Monday the {works} did not start. Nobody calls it a strike. Everybody came to work, stood beside the machines and looked at the floor. In {town} the shops have begun to give credit.",
            &[
                choose("Take the foreman back", "Say that a mistake was made in the office.")
                    .does(&[Mood(Of::Labour, 5), Loyal(-3), Now(Prestige, -1)]).mark("quota_returned").told("You had the foreman taken back.").then("night", 60, 110),
                choose("Send troops to guard the {works}", "Protect the machines from the people who run them.")
                    .does(&[Mood(Of::Labour, -8), Unrest(5), Mood(Of::Security, 2)]).mark("quota_guarded").told("You sent soldiers to guard the machines.").then("night", 40, 80),
                choose("Cut the credit of the shops", "Hunger ends such things sooner than soldiers do.")
                    .does(&[Now(Approval, -4), Unrest(4)]).mark("quota_hungry").told("You cut off the credit of the shops in {town}.").then("night", 40, 80),
            ]).act(Act::Turn),
        step("night", "The Night in {town}", "fire",
            "The coupon shop is burning. The whole of {town} is in the square, and the local garrison has let people sit on its vehicles. The commander asks for a written order, and wants your signature on it. {circle} would like to know by midnight what you intend to do.",
            &[
                choose("Sign the order", "Clear the square before other towns hear of it.")
                    .odds(45, Force, &[(Did("quota_guarded"), 10, "troops are already in place"), (Did("quota_returned"), -8, "the foreman stands in the front row"), (Did("quota_arrested"), 6, "the garrison believes that you mean well")],
                        &[Loyal(5), Unrest(-4), Mood(Of::Labour, -10), Infamy(2)], &[Loyal(-8), Unrest(9), Legit(-7)])
                    .told("You signed the order.")
                    .fates(("quota_cleared", "By morning the square was empty, and somebody had washed it."), ("quota_refused", "The garrison read it aloud to the crowd, and stayed where it was.")).then("after", 80, 140),
                choose("Go to {town} tonight", "Go to the square before the order has to be written.")
                    .pay(20, 0).odds(45, Home, &[(Did("quota_paid"), 15, "you once sent the wages"), (Did("quota_returned"), 10, "the foreman will introduce you"), (Did("quota_closed"), -10, "someone in the crowd knows about the books"), (Did("quota_hungry"), -12, "the shops are empty")],
                        &[Legit(8), Mood(Of::Labour, 9), Loyal(-2)], &[Legit(-6), Loyal(-6), Unrest(5)])
                    .told("You went to {town} that night.")
                    .fates(("quota_spoke", "You spoke from the roof of a bus, and people went home at dawn."), ("quota_whistled", "They whistled until you stopped speaking.")).then("after", 80, 140),
                choose("Put the director on trial", "Announce a trial, a pay rise and an end to coupons.")
                    .pay(0, 16).does(&[Loyal(-6), Mood(Of::Labour, 7), Unrest(-3), Legit(1)]).mark("quota_trial").told("You announced a trial, a pay rise and the end of the coupons.").then("after", 80, 140),
                choose("Wait for daylight", "Sign nothing, promise nothing, and count who telephones.")
                    .does(&[Loyal(-5), Unrest(6)]).mark("quota_daylight").told("You waited for daylight.").then("after", 70, 120),
            ]).echo(&[
                (Did("quota_arrested"), "The director is in prison, and the coupons are still in use."),
                (Did("quota_escaped"), "The director sends greetings from abroad on a foreign radio station."),
                (Did("quota_family"), "The director still has the villa above the town, and tonight its lights are on."),
                (Did("quota_returned"), "The foreman is asking people to stay calm, and they listen."),
                (Did("quota_hungry"), "The first window to break was the baker's."),
            ]).act(Act::Climax),
        step("after", "A Medal for {town}", "medal",
            "A year is over and the {works} at {town} has met its target, an honest one this time. The ministry proposes a ceremony. The foreman is invited and has not answered. {circle} suggests that a town can also be forgotten, if nobody mentions it.",
            &[
                choose("Hold the ceremony there", "Hand out the medals in the square itself.")
                    .odds(45, Home, &[(Did("quota_spoke"), 25, "people remember the roof of the bus"), (Did("quota_trial"), 12, "wages are paid on time"), (Did("quota_cleared"), -20, "people remember who washed the square"), (Did("quota_whistled"), -8, "they have whistled at you before")],
                        &[Legit(5), Now(Approval, 3)], &[Legit(-5), Now(Prestige, -2)])
                    .told("You handed out the medals in the square of {town}.")
                    .fates(("quota_medals", "The foreman came, late, and shook your hand."), ("quota_empty", "The front rows were full of people from the ministry.")),
                choose("Let {town} elect its foremen", "It is only one factory, you tell {circle}.")
                    .does(&[Mood(Of::Labour, 8), Loyal(-6), Legit(3)]).told("You let the {works} elect its own foremen. Other factories have asked for the rules."),
                choose("Do not mention the town again", "Take it out of the weather report as well.")
                    .does(&[Loyal(4), Legit(-3)]).told("{town} disappeared from the news, and then from the weather report."),
            ]).echo(&[
                (Did("quota_cleared"), "In the square there are new paving stones, and flowers that nobody admits to."),
                (Did("quota_refused"), "The garrison has been moved to the far end of the country."),
                (Did("quota_trial"), "The trial lasted one afternoon, and the villa is now a kindergarten."),
                (Did("quota_daylight"), "That night ended by itself, and nobody knows why, which worries the police."),
                (Did("quota_whistled"), "There is a tune that people in {town} whistle when an official walks by."),
                (Did("quota_spoke"), "The bus on whose roof you stood is still in service on line two."),
            ]).act(Act::Aftermath),
    ]).grows(&[("growth_compact", "You decided where the money goes, and wages far from the capital had to wait.")]).stirred(&[("slow_offices", "Your offices had long passed on what they were told, and nobody had been told to ask about wages."), ("in_debt", "The state had lived on borrowed money for so long that wages far from the capital had to wait.")]).under(CLOSED).about(&[P::Works, P::Town]),

    // ---- A file somebody asks for -----------------------------------------------------
    chain("line_folder", "The Blue Folder", System(ANY), &[], &[
        step("request", "Request Number One Hundred", "envelope",
            "A reporter on a small paper in {town} has used the right to ask, and asked for one blue folder. It holds a ten-year-old warning about lead in the water pipes of the country's schools. Officials expect a panic. A state that answers to its citizens would have to answer.",
            &[
                choose("Publish the whole folder", "Unlock the file, and let every parent read it tomorrow.")
                    .does(&[Mood(Of::Civic, 5), Now(Approval, -3)]).mark("folder_open").told("You published the whole folder.").then("schools", 50, 90),
                choose("Black out the worst pages", "Publish the folder, without the pages that matter.")
                    .does(&[Mood(Of::CivilService, 3), Mood(Of::Civic, -3)]).mark("folder_black").told("You published it with the worst pages blacked out.").then("leak", 50, 90),
                choose("Refuse, to prevent a panic", "Find an exception for public safety, now that somebody has asked.")
                    .does(&[Now(Influence, 5), Mood(Of::Civic, -7)]).mark("folder_shut").told("You refused, to prevent a panic.").then("leak", 60, 100),
            ]).act(Act::Opening),
        step("schools", "Bottled Water at the School Gates", "drop",
            "The list of schools is in every paper. Parents carry bottled water to the gates, and some keep their children at home. Head teachers want to know who will pay for new pipes. Nobody yet asks who read the warning ten years ago, but somebody will.",
            &[
                choose("Replace every pipe at once", "Send engineers to every school on the list, whatever it costs.")
                    .pay(0, 22).does(&[Now(Approval, 4), Mood(Of::Professionals, 6)]).mark("folder_pipes").told("You had every pipe replaced within the year.").then("oath", 60, 110),
                choose("Begin with the worst schools", "Repair one in ten, and tell the others that they can wait.")
                    .pay(0, 7).does(&[Now(Approval, -1), Mood(Of::Professionals, 2)]).mark("folder_some").told("You repaired the worst schools and asked the rest to wait.").then("oath", 60, 110),
                choose("Leave it to the towns", "The pipes belong to them. So do the bills.")
                    .does(&[Now(Approval, -4), Mood(Of::Civic, -4)]).mark("folder_towns").told("You left the pipes and the bills to the towns.").then("oath", 50, 90),
            ]).act(Act::Turn),
        step("leak", "The Missing Pages", "newspaper",
            "Somebody has posted the missing pages to the reporter in {town}. They carry a note in the margin: not before the election. The paper will print them on Sunday, and they can only have come from inside the ministry.",
            &[
                choose("Hunt for the source", "Search desks, telephones and copying machines.")
                    .odds(50, Desk, &[], &[Now(Administration, 1), Mood(Of::Civic, -4)], &[Legit(-4), Mood(Of::CivilService, -7), Mood(Of::Civic, -5)])
                    .told("You hunted for the source.")
                    .fates(("folder_clerk", "A clerk of thirty years was found, and dismissed on the spot."), ("folder_wrong", "The wrong clerk was dismissed, and the right one wrote to the paper again.")).then("oath", 60, 110),
                choose("Ask a judge to stop the paper", "Win time in court, if a judge agrees that this is a secret.")
                    .pay(12, 0).odds(40, Luck, &[(Did("folder_shut"), -10, "the refusal looks like a cover-up")], &[Now(Approval, 1), Mood(Of::Civic, -5)], &[Now(Approval, -4), Legit(-4)])
                    .told("You asked a judge to stop the paper.")
                    .fates(("folder_gagged", "The paper appeared on Sunday with an empty front page."), ("folder_laughed", "The judge needed eleven minutes to refuse.")).then("oath", 60, 110),
                choose("Publish the pages on Saturday", "Get there one day before the paper, and take what comes.")
                    .does(&[Now(Approval, -4), Mood(Of::Civic, 3)]).mark("folder_first").told("You published the missing pages one day before the paper.").then("oath", 50, 90),
            ]).act(Act::Turn),
        step("oath", "Under Oath", "gavel",
            "A committee of {house} has called you as its last witness. Many ministers saw the folder over ten years, and you are the only one still in office. The room is full, the parents sit in the front row, and there is one question: when did you know?",
            &[
                choose("Tell them everything", "You were told in your first week, and you waited.")
                    .does(&[Legit(5), Now(Approval, -4), Votes(-8), Now(EliteSupport, -3)]).mark("folder_truth").told("Under oath, you said that you had known since your first week.").then("law", 80, 140),
                choose("Let the health minister resign", "Offer the committee a name before it finds one.")
                    .pay(15, 0).does(&[Now(LegislativeSupport, -6), Legit(-3), Now(Approval, 1)]).mark("folder_minister").told("Your health minister resigned an hour before you were due to speak.").then("law", 80, 140),
                choose("Say that you do not remember", "It is the safest answer, if there is no paper that says otherwise.")
                    .odds(45, Circle, &[(Did("folder_open"), 20, "you published the folder yourself"), (Did("folder_first"), 8, "you published the missing pages"), (Did("folder_black"), -10, "you blacked out the pages"), (Did("folder_clerk"), -10, "the dismissed clerk is the next witness"), (Did("folder_gagged"), -8, "everybody saw the empty front page")],
                        &[Now(Approval, 2)], &[Legit(-9), Now(Approval, -6), Votes(-10)])
                    .told("Under oath, you said that you did not remember.")
                    .fates(("folder_believed", "The committee chose to believe you."), ("folder_lied", "The next witness brought the minutes of the meeting.")).then("law", 70, 130),
            ]).echo(&[
                (Did("folder_pipes"), "Most of the parents say that at least the water is clean now."),
                (Did("folder_some"), "Many of the parents come from schools that were asked to wait."),
                (Did("folder_towns"), "The parents have brought the bills that the towns sent them."),
                (Did("folder_clerk"), "The dismissed clerk sits behind them with a folder of their own."),
                (Did("folder_wrong"), "Two clerks wait outside: the one you dismissed and the one you should have."),
                (Did("folder_gagged"), "One of them holds up the empty front page."),
                (Did("folder_laughed"), "One of them holds up the ruling of the judge."),
                (Did("folder_first"), "One of them holds up the pages that you published yourself."),
            ]).act(Act::Climax),
        step("law", "What Is Left of the Promise", "book",
            "The report of the committee has four volumes, and the reporter from {town} has won every prize there is. Now the rules that opened the folder are up for review. The ministries want them narrow, the papers want them wide, and both quote the same case.",
            &[
                choose("Open the archives", "Every file older than ten years, without asking first.")
                    .does(&[Mood(Of::Civic, 9), Legit(2), Mood(Of::CivilService, -8), Now(Administration, -2)]).told("You opened every file older than ten years. The next reporter is already reading."),
                choose("Close the loophole", "Advice to ministers stays secret, and there will be no second blue folder.")
                    .does(&[Mood(Of::CivilService, 6), Now(Administration, 2), Mood(Of::Civic, -10), Legit(-3)]).told("You made advice to ministers secret again. There will be no second blue folder."),
                choose("Leave the rules as they are", "One folder has been enough for one government.")
                    .does(&[Now(Influence, 4), Mood(Of::Civic, -2)]).told("You left the rules as they were."),
            ]).echo(&[
                (Did("folder_truth"), "One volume calls your evidence the only honest hour of the affair."),
                (Did("folder_minister"), "Your former health minister is writing a book about the week of the resignation."),
                (Did("folder_believed"), "One footnote says that the memory of the witness could not be tested."),
                (Did("folder_lied"), "One chapter is about you, and it is the one that people read."),
            ]).act(Act::Aftermath),
    ]).grows(&[("open_government", "You promised a state that answers to its citizens, and somebody asked it a question.")]).stirred(&[("free_press", "Your papers may ask whatever they like, and one of them asked the state.")]).under(VOTE).about(&[P::Town]),

    // ---- Openness from above ----------------------------------------------------------
    chain("line_box", "The Red Letterbox", System(ANY), &[Makes(Good::Grain, 12), Over(G::People, 1)], &[
        step("box", "The First Ten Thousand Letters", "envelope",
            "A red letterbox now hangs in every town, and anyone may write to you without a stamp. The first ten thousand letters are about roofs, buses and bribes. One from {town} has no sender. It says that the harvest figures you read out last year were invented, and by whom.",
            &[
                choose("Weigh the grain in {town}", "Send people with scales, not with questions.")
                    .pay(8, 0).odds(50, Desk, &[], &[Now(Administration, 2)], &[Mood(Of::CivilService, -4)])
                    .told("You had the grain in {town} weighed.")
                    .fates(("box_weighed", "The store held a third of what the books said."), ("box_painted", "The store was full, and the paint on the door was still wet.")).then("copy", 60, 110),
                choose("Read the letter out on the radio", "Show that somebody opens the box.")
                    .does(&[Mood(Of::Civic, 7), Loyal(-4), Mood(Of::CivilService, -4)]).mark("box_read").told("You read the letter out on the radio.").then("flood", 40, 80),
                choose("Find out who wrote it", "The box was meant for roofs and buses.")
                    .does(&[Loyal(3), Mood(Of::Civic, -6)]).mark("box_hunted").told("You ordered the police to find the writer.").then("copy", 50, 90),
            ]).act(Act::Opening),
        step("flood", "Boxes Emptied Twice a Day", "scroll",
            "The boxes now have to be emptied twice a day. People write about judges, about prisons, about the price of a place at the university. Some sign their names. The regional heads have come to {capital} together, which they have never done before, and ask you to take the boxes down.",
            &[
                choose("Dismiss the three worst heads", "Choose them by the number of letters.")
                    .odds(50, Circle, &[], &[Legit(5), Mood(Of::Civic, 5), Loyal(-2)], &[Loyal(-9)])
                    .told("You dismissed three regional heads.")
                    .fates(("box_heads", "They went, and their successors read their mail."), ("box_united", "The others resigned with them, and you had to ask all of them back.")).then("trial", 60, 110),
                choose("Answer only the signed ones", "Whoever wants an answer can give a name.")
                    .does(&[Mood(Of::Civic, -3), Now(Administration, 1)]).mark("box_signed").told("You answered only letters that were signed.").then("trial", 60, 110),
                choose("Take the boxes down for repair", "Rust, you explain.")
                    .does(&[Loyal(5), Mood(Of::Civic, -8), Unrest(3)]).mark("box_rust").told("You had the boxes taken down for repair.").then("trial", 60, 100),
            ]).act(Act::Turn),
        step("copy", "The Same Letter on Every Wall", "newspaper",
            "Copies of the letter hang in stairwells and buses, written out by hand by people who have never seen the first one. Each has a line added at the end. In {town} the line says: we are hungry as well. The police have collected nine hundred, in as many different hands.",
            &[
                choose("Admit that the figures were wrong", "Blame the arithmetic, not the people who did it.")
                    .does(&[Legit(3), Now(Prestige, -4), Loyal(-3)]).mark("box_admitted").told("You admitted that the harvest figures were wrong.").then("trial", 60, 110),
                choose("Send grain to {town} by night", "Fill the store before anybody else weighs it.")
                    .pay(0, 12).does(&[Now(Approval, 3), Now(Administration, -1)]).mark("box_filled").told("You had the store in {town} filled by night.").then("trial", 60, 110),
                choose("Test the handwriting of the town", "Everybody in {town} is to copy out one page of your speeches.")
                    .does(&[Loyal(3), Mood(Of::Civic, -8), Unrest(4)]).mark("box_handwriting").told("Everybody in {town} had to copy out a page for the police.").then("trial", 50, 90),
            ]).act(Act::Turn),
        step("trial", "The Teacher from {town}", "gavel",
            "The writer has been found: a teacher of arithmetic, who counted the carts on the road to the store for a whole harvest. The trial is tomorrow. The hall is full of former pupils, and {circle} expects a sentence that will be read by everyone who owns a pencil.",
            &[
                choose("Appoint the teacher to count", "Turn the accused into the new head of statistics.")
                    .odds(45, Home, &[(Did("box_weighed"), 15, "you know that the teacher is right"), (Did("box_admitted"), 12, "you have admitted the error"), (Did("box_united"), -10, "the regional heads are waiting for a mistake"), (Did("box_hunted"), -8, "it was you who ordered the search")],
                        &[Legit(9), Now(Administration, 3), Loyal(-4)], &[Loyal(-9), Now(Prestige, -2)])
                    .told("You offered the teacher the office of statistics.")
                    .fates(("box_counted", "The teacher accepted, and asked for more scales."), ("box_declined", "The teacher declined in front of the whole hall, and explained why.")).then("after", 80, 140),
                choose("Let the court be strict", "Ten years, and the sentence printed in full.")
                    .does(&[Loyal(6), Mood(Of::Civic, -11), Unrest(5), Infamy(2)]).mark("box_ten").told("The teacher was sentenced to ten years.").then("after", 80, 140),
                choose("Send the teacher abroad", "A sudden illness, a good clinic, no return ticket.")
                    .pay(10, 0).does(&[Loyal(-1), Now(Prestige, -3), Legit(-2)]).mark("box_abroad").told("The teacher was put on an aeroplane the night before the trial.").then("after", 80, 140),
            ]).echo(&[
                (Did("box_weighed"), "Your own scales have already proved the teacher right, and the judge has been told not to ask."),
                (Did("box_painted"), "The teacher wants to call the painter as a witness."),
                (Did("box_heads"), "The new regional heads sit in the third row and take notes."),
                (Did("box_rust"), "Outside, somebody has hung a red shoebox on a nail. It is full."),
                (Did("box_filled"), "The teacher has also counted the carts that came by night."),
                (Did("box_handwriting"), "The teacher's page was the only one in {town} without a spelling mistake."),
            ]).act(Act::Climax),
        step("after", "The Next Harvest", "grains",
            "Another harvest, and the figures lie on your desk. They are bad, and for the first time in years you have reason to believe them. You are to read them out on Sunday. Next to them lies a second page, in case you would rather read that one.",
            &[
                choose("Read out the true figures", "Then say what will be bought abroad, and with what.")
                    .pay(0, 10).does(&[Legit(5), Now(FoodCapacity, 2), Now(Prestige, -2), Loyal(-2)]).told("You read out the true figures. People listened to the end, for once."),
                choose("Read out the second page", "It is well written, and it is what everybody expects.")
                    .does(&[Loyal(5), Now(Prestige, 1), Now(Administration, -3), Legit(-4)]).told("You read out the second page. In {town} they counted along."),
                choose("Read out no figures at all", "Speak about the weather and the future.")
                    .does(&[Legit(-1), Now(Influence, 4)]).told("You spoke about the weather."),
            ]).echo(&[
                (Did("box_counted"), "Both pages are signed by the teacher from {town}, who has marked the second one with a red pencil."),
                (Did("box_declined"), "The post of head of statistics is still vacant. Nobody applies."),
                (Did("box_ten"), "A postcard from the prison has guessed the true figure to within one cart in a hundred."),
                (Did("box_abroad"), "A foreign radio station has already read out the true ones, in a voice that {town} knows."),
            ]).act(Act::Aftermath),
    ]).grows(&[("open_government", "You said that you wanted to hear from the country, and one of its people could count.")]).stirred(&[("silent_press", "The papers printed nothing but good news, so you put up letterboxes to hear the rest.")]).under(CLOSED).about(&[P::Town]),

    // ---- A friend who wants a runway --------------------------------------------------
    chain("line_airfield", "The Airfield", System(ANY), &[], &[
        step("runway", "A Runway near {town}", "airplane",
            "The government of {friend} asks for sole use of an old airfield near {town}, with a longer runway and no questions about cargo. Its generals call it the first proof of your friendship. The nearest village has nine hundred people, and its football ground is in the way.",
            &[
                choose("Agree, with your officers inside", "Insist on a commander of your own and a share of the control room.")
                    .pay(15, 0).does(&[With(FRIEND, 3), Mood(Of::Civic, -2)]).mark("field_shared").told("You granted {friend} the airfield, with your own officers inside the fence.").then("camp", 60, 110),
                choose("Grant sole use", "Give them the runway and do not ask.")
                    .does(&[With(FRIEND, 9), With(OTHER, -4), Mood(Of::Civic, -6), Now(Approval, -1)]).mark("field_sole").told("You granted sole use of the airfield and asked no questions.").then("camp", 50, 90),
                choose("Decline politely", "Friendship is about ideas, you explain, not about concrete.")
                    .does(&[With(FRIEND, -8), Mood(Of::Civic, 4)]).mark("field_declined").told("You declined, politely.").then("chill", 60, 110),
            ]).act(Act::Opening),
        step("camp", "Tents on the Football Ground", "house",
            "Several hundred people have moved onto the football ground beside the fence. They have a kitchen, a choir and a lawyer. The officers from {friend} want the road cleared before the first heavy aircraft arrive. The village has begun to bring blankets.",
            &[
                choose("Buy the village a new ground", "Move the footballers, and hope that the choir follows.")
                    .pay(5, 3).odds(50, Desk, &[], &[Now(Approval, 2)], &[Now(Approval, -2), Mood(Of::Civic, -3)])
                    .told("You bought the village a new football ground.")
                    .fates(("field_moved", "The village took it, and the camp grew smaller by the week."), ("field_unmoved", "The village took it, and lent the old one to the camp.")).then("fire", 60, 110),
                choose("Have the police clear the road", "The aircraft will come on time.")
                    .does(&[With(FRIEND, 4), Mood(Of::Civic, -9), Unrest(4)]).mark("field_cleared").told("The police cleared the camp in one night.").then("fire", 50, 90),
                choose("Let them stay", "It is a football ground, and they are not playing badly.")
                    .does(&[With(FRIEND, -5), Mood(Of::Civic, 4)]).mark("field_stay").told("You let the camp stay.").then("fire", 60, 110),
            ]).act(Act::Turn),
        step("chill", "A Cooler Wind", "globe",
            "The government of {friend} has offered its runway to somebody else, and with it a place in several joint projects. Your firms report cancelled meetings. The ambassador says that the door is still open. {other} has noticed too, and asks whether you are free for dinner.",
            &[
                choose("Offer the airfield after all", "Admit that ideas need concrete.")
                    .pay(10, 0).does(&[With(FRIEND, 6), Now(Prestige, -3)]).mark("field_late").told("You offered the airfield after all, on worse terms.").then("fire", 60, 110),
                choose("Accept the dinner", "Talk to {other} about technology, and be seen doing it.")
                    .does(&[With(OTHER, 7), With(FRIEND, -6), Mood(Of::Security, -4), Now(EliteSupport, -4)]).mark("field_dinner").told("You dined with the government of {other} and let yourself be photographed.").then("summits", 60, 110),
                choose("Wait for tempers to cool", "Friends have quarrelled before.")
                    .does(&[Mood(Of::Business, -4), Now(Prestige, -1)]).mark("field_patient").told("You waited for tempers to cool.").then("summits", 70, 120),
            ]).act(Act::Turn),
        step("fire", "Forty Minutes at the Fence", "fire",
            "At two in the morning a transport aircraft came down short of the runway and burned in a field near {town}. The crew got out alive. Your firefighters were kept outside the fence for forty minutes, and nobody will say what was on board. {friend} asks you to say nothing either. The village is awake.",
            &[
                choose("Demand an answer first", "Telephone {friend}, and speak in public only when you know.")
                    .pay(20, 0).odds(45, Abroad, &[(Likes(FRIEND, 55), 8, "you are close friends"), (Did("field_shared"), 10, "an officer of yours was in the control room")], &[Legit(3), Now(Prestige, 4), With(FRIEND, -3)], &[Now(Approval, -4), With(FRIEND, -6)])
                    .told("You demanded an answer from {friend} first.")
                    .fates(("field_answer", "It came by noon, and you read it out word for word: engines, and a load that nobody had mentioned to you."), ("field_silence", "It did not come, and you had to speak without one.")).then("treaty", 80, 140),
                choose("Open the fence", "Send in your own firefighters and inspectors, and let the cameras follow them.")
                    .does(&[Now(Approval, 4), Mood(Of::Civic, 6), With(FRIEND, -13), Trust(FRIEND, -10)]).mark("field_opened").told("You had the fence opened, in front of the cameras.").then("treaty", 80, 140),
                choose("Keep their secret", "Call it an exercise, and hope that nobody talks.")
                    .odds(45, Circle, &[(Did("field_shared"), 12, "your officers were inside and can vouch for it"), (Did("field_moved"), 8, "few people were left at the fence"), (Ruled(CLOSED), 12, "the papers print what they are given"), (Did("field_stay"), -12, "the camp saw everything"), (Did("field_cleared"), -8, "nobody believes the police any more")],
                        &[With(FRIEND, 9), Trust(FRIEND, 8), Mood(Of::Civic, -3)], &[Now(Approval, -6), Legit(-7), With(FRIEND, -3)])
                    .told("You called it an exercise.")
                    .fates(("field_kept", "The story lasted three days, and {friend} did not forget it."), ("field_told", "A firefighter talked, with the time on a stopped watch.")).then("treaty", 70, 130),
            ]).echo(&[
                (Did("field_stay"), "The camp on the football ground saw it all, and somebody there had a camera."),
                (Did("field_cleared"), "The camp is gone, but its lawyer lives in the village now."),
                (Did("field_moved"), "Only a handful of people were left in the camp to see it."),
                (Did("field_unmoved"), "The camp has been waiting for a night like this one."),
                (Did("field_shared"), "Your officer in the control room has written a report, and it is on your desk."),
            ]).act(Act::Climax),
        step("summits", "Two Summits on One Day", "compass",
            "{friend} will share no more secret reports until it knows who else reads them. {other} offers you a founding place in a technology programme. Both have invited you to a summit, both want your signature, and both have chosen the same day.",
            &[
                choose("Go to {friend}", "Mend the older friendship, and disappoint the newer one.")
                    .does(&[With(FRIEND, 11), With(OTHER, -10)]).mark("field_old").told("You went to {friend}, and left an empty chair at the other summit.").then("treaty", 80, 140),
                choose("Go to {other}", "Sign the programme, and let {friend} read about it.")
                    .pay(0, 8).does(&[With(OTHER, 12), With(FRIEND, -12), Plant(Good::Vehicles, 1)]).mark("field_new").told("You went to {other}, and signed.").then("treaty", 80, 140),
                choose("Invite both to {capital}", "Hold a third summit, on the same day, and see who comes.")
                    .odds(40, Abroad, &[(Did("field_dinner"), 6, "{other} owes you a dinner"), (Likes(FRIEND, 50), 8, "{friend} would rather not lose you")], &[Now(Prestige, 6), With(FRIEND, 3), With(OTHER, 3)], &[Now(Prestige, -5), With(FRIEND, -6), With(OTHER, -6)])
                    .told("You invited both to {capital}.")
                    .fates(("field_host", "Both came, and neither could say no in your house."), ("field_empty", "Nobody came, and the flags were taken down at night.")).then("treaty", 80, 140),
            ]).echo(&[
                (Did("field_dinner"), "The photograph from the dinner hangs in both embassies, for different reasons."),
                (Did("field_patient"), "Nobody's temper has cooled."),
            ]).act(Act::Climax),
        step("treaty", "Ten Pages with {friend}", "handshake",
            "What this friendship means has never been written down. After the last months both governments want it on paper. Your officials have brought a list of everything that went wrong, and so have those of {friend}. These ten pages will outlast both of you.",
            &[
                choose("Insist on equal terms", "Every page binds both sides, or there will be no pages.")
                    .pay(10, 0).odds(45, Abroad, &[(Did("field_kept"), 15, "you kept their secret"), (Did("field_answer"), 8, "they respect a hard question"), (Did("field_host"), 10, "you brought both sides to {capital}"), (Did("field_old"), 8, "you came when it mattered"), (Did("field_opened"), -10, "you opened their fence"), (Did("field_new"), -10, "you signed with {other} first")],
                        &[With(FRIEND, 7), Trust(FRIEND, 8), For(InfluenceGain, 6, 1400), Now(Prestige, 2)], &[With(FRIEND, -6), Now(Prestige, -3)])
                    .told("You insisted on equal terms.")
                    .fates(("field_equal", "They signed, and no aircraft lands today without your signature."), ("field_unsigned", "They left the ten pages on the table.")),
                choose("Sign what they bring", "They bring secrets, aircraft and a pen.")
                    .does(&[With(FRIEND, 9), For(Covert, 6, 1400), Now(Prestige, -4), Mood(Of::Civic, -5)]).told("You signed what they brought, and were thanked warmly."),
                choose("Leave it unwritten", "Some friendships are better without a contract.")
                    .does(&[With(FRIEND, -5), With(OTHER, 3), Mood(Of::Civic, 3)]).told("You left it unwritten, and each side remembers it differently."),
            ]).echo(&[
                (Did("field_opened"), "Page one is about fences."),
                (Did("field_answer"), "Page one is about cargo lists, and it is your page."),
                (Did("field_silence"), "Page one is about telephone calls that must be answered."),
                (Did("field_kept"), "They have not forgotten who kept quiet for them."),
                (Did("field_told"), "Both sides now begin with the stopped watch."),
                (Did("field_old"), "They have kept your chair."),
                (Did("field_new"), "They have read what you signed with {other}, twice."),
                (Did("field_host"), "They still speak of the day in {capital}."),
                (Did("field_empty"), "Nobody mentions the empty summit in {capital}, which is worse."),
            ]).act(Act::Aftermath),
    ]).grows(&[("foreign_service", "You looked for friends abroad, and {friend} asked for proof.")]).stirred(&[("bound", "You had signed a treaty, and {friend} wondered what else you might sign."), ("shaken", "After your last quarrel abroad you needed friends, and {friend} asked for proof.")]).about(&[P::Friend, P::Other, P::Town]),
];
