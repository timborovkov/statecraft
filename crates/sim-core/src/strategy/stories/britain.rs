//! Britain's storylines: what three of its own policies set in motion.
//!
//! Background around 1 January 2000: heavy industry had been shrinking for decades, there
//! was no general right to see government papers, and American forces had used airfields in
//! the east of England since the 1940s. Everything that happens here is invented. No town,
//! firm, paper or person is named, and nothing retells an event after that date.
use super::prelude::*;

pub(super) static CHAINS: &[Chain] = &[
    chain("gbr_works", "The Last Furnace", Nation("GBR"), &[], &[
        step("loan", "A Letter from the Steelworks", "factory",
            "The largest employer in an estuary town asks for a state loan to survive the year. Four thousand people work there. The Treasury answers with your own words: the borrowing rules you have just made allow no rescue. The town wants to know whether you meant them.",
            &[
                choose("Lend the money quietly", "Call it a grant for roads, and hope that nobody reads the accounts.")
                    .pay(0, 12).does(&[Mood(Of::Labour, 4), Now(Approval, 1)]).mark("gbr_works_secret").told("You lent the money and hid it under roads and bridges.").then("ledger", 60, 110),
                choose("Look for a buyer abroad", "Spend your name and your contacts on finding a new owner.")
                    .pay(15, 0).odds(45, Abroad, &[], &[Mood(Of::Business, 4)], &[Mood(Of::Labour, -5), Now(Prestige, -1)])
                    .told("You looked for a buyer abroad.")
                    .fates(("gbr_works_buyer", "One signed, but only for half of the works."), ("gbr_works_no_buyer", "The last of them left after a week with the order books.")).then("gates", 60, 110),
                choose("Refuse the loan", "Keep the rules. The works will begin to close within weeks.")
                    .does(&[Mood(Of::Business, 4), Mood(Of::Labour, -7)]).mark("gbr_works_refused").told("You refused the loan, and the town heard it on the radio.").then("gates", 50, 90),
            ]).act(Act::Opening),
        step("gates", "The Town at the Gates", "fist",
            "The first furnace has gone cold. Workers have occupied the works, and their families pass food through the gates. Coaches arrive from other towns every morning. The unions speak of a march on London.",
            &[
                choose("Go to the gates yourself", "Face the town without a platform between you and the crowd.")
                    .pay(10, 0).odds(50, Circle, &[(Did("gbr_works_buyer"), 10, "half of the works has a future"), (Did("gbr_works_refused"), -5, "the town heard the refusal on the radio")], &[Now(Approval, 3), Mood(Of::Labour, 6)], &[Now(Approval, -4), Mood(Of::Labour, -4)])
                    .told("You went to the gates yourself.")
                    .fates(("gbr_works_heard", "They shouted for two hours, and you stayed until the end."), ("gbr_works_driven", "Your car was driven back in front of the cameras.")).then("march", 50, 90),
                choose("Have the police clear the works", "End the occupation, whatever the pictures look like.")
                    .does(&[Mood(Of::Business, 6), Mood(Of::Labour, -10), Unrest(5)]).mark("gbr_works_police").told("You had the police clear the works before dawn.").then("march", 40, 70),
                choose("Wait until the strike pay runs out", "Say nothing. Strike pay is low and savings are short.")
                    .does(&[Mood(Of::Labour, -5), Now(Approval, -2)]).mark("gbr_works_waited").told("You waited for the strike to end by itself.").then("march", 60, 100),
            ]).echo(&[
                (Did("gbr_works_buyer"), "The new owner wants only half of the workforce, and will not say which half."),
                (Did("gbr_works_no_buyer"), "A sign at the gate counts the days since the last buyer left."),
                (Did("gbr_works_refused"), "Your refusal is painted on the wall in letters two metres high."),
            ]).act(Act::Turn),
        step("ledger", "An Honest Accountant", "search",
            "An auditor has found the steelworks under roads and bridges. The opposition has the figures and reads your own borrowing rules aloud in the Commons. The works has already spent the money. The unions fear that it was the last, and speak of a march on London.",
            &[
                choose("Admit it and defend the town", "Say that you broke the rules on purpose, and why.")
                    .does(&[Mood(Of::Labour, 6), Mood(Of::Business, -7), Now(Prestige, -2)]).mark("gbr_works_admitted").told("You admitted the loan and defended it.").then("march", 50, 90),
                choose("Blame the department", "Claim that a senior official acted alone.")
                    .odds(40, Desk, &[], &[Now(Approval, 1)], &[Legit(-6), Votes(-8)])
                    .told("You blamed the department.")
                    .fates(("gbr_works_blamed", "An official took early retirement and kept silent."), ("gbr_works_caught", "The official had kept your letter.")).then("march", 50, 90),
                choose("Call the money back", "Obey the rules now, and close the works yourself.")
                    .does(&[Now(Cash, 6), Mood(Of::Labour, -10), Mood(Of::Business, 4)]).mark("gbr_works_called").told("You called the money back.").then("march", 40, 70),
            ]).act(Act::Turn),
        step("march", "Forty Thousand in Whitehall", "megaphone",
            "The march from the estuary has reached London. Forty thousand people stand in Whitehall. Members of your own party from the industrial seats will vote against the budget tonight unless the works is saved. Your rules, the town or your majority: one of them will not survive the night.",
            &[
                choose("Break your own rules", "Take the works into public hands and explain it to the markets in the morning.")
                    .pay(0, 30).does(&[Mood(Of::Labour, 10), Mood(Of::Business, -9), Votes(6), Legit(-4), For(Income, -6, 1400)]).mark("gbr_works_saved").told("You broke your own rules and bought the works.").then("after", 90, 150),
                choose("Offer the town another trade", "Close the furnace, and pay for a new harbour and a college instead.")
                    .pay(20, 14).does(&[Mood(Of::Labour, -4), Plant(Good::Steel, -1), For(Income, 5, 1400)]).mark("gbr_works_harbour").told("You let the furnace go and promised the town a harbour.").then("after", 100, 160),
                choose("Hold the vote and win it", "Give nothing, and find out who your friends are.")
                    .odds(50, Circle, &[(Did("gbr_works_heard"), 12, "you stayed and listened at the gates"), (Did("gbr_works_admitted"), 6, "you did not hide the loan"), (Did("gbr_works_police"), -12, "the police cleared the works"), (Did("gbr_works_caught"), -12, "you blamed an innocent official")],
                        &[Legit(4), Mood(Of::Business, 7), Mood(Of::Labour, -8), Plant(Good::Steel, -1)], &[Now(LegislativeSupport, -9), Now(Approval, -5), Legit(-5), Mood(Of::Labour, 4)])
                    .told("You held the vote.")
                    .fates(("gbr_works_won", "You won by nine votes, and the furnace was blown out that week."), ("gbr_works_lost", "You lost by four votes, and the Commons saved the works against you.")).then("after", 80, 140),
            ]).echo(&[
                (Did("gbr_works_heard"), "Some of the marchers remember that you came to the gates."),
                (Did("gbr_works_driven"), "The pictures of your car turning back are on every second banner."),
                (Did("gbr_works_police"), "At the front walk the men whom the police carried out of the works."),
                (Did("gbr_works_waited"), "At the front walk the families who waited for months for a word from you."),
                (Did("gbr_works_admitted"), "A few banners thank you for the loan. Most ask what comes next."),
                (Did("gbr_works_called"), "The banners show the date on which you took the money back."),
            ]).act(Act::Climax),
        step("after", "The Seat on the Estuary", "envelope",
            "The member for the estuary town has resigned, and the by-election is the first chance its people have to answer you. Reporters have taken every room above the harbour. Whatever you say here will be quoted wherever a factory is in trouble.",
            &[
                choose("Campaign there in person", "Let the town judge you, with the whole country watching.")
                    .pay(10, 0).odds(40, Circle, &[(Did("gbr_works_saved"), 25, "the works is open"), (Did("gbr_works_harbour"), 14, "the first ships use the new harbour"), (Did("gbr_works_heard"), 6, "you came once before"), (Did("gbr_works_won"), -10, "the works is gone"), (Did("gbr_works_police"), -10, "the town remembers the police")],
                        &[Votes(8), Legit(4)], &[Votes(-7), Now(Approval, -3)])
                    .told("You campaigned in the town yourself.")
                    .fates(("gbr_works_kept", "You kept the seat by a few hundred votes."), ("gbr_works_gone", "You lost it, and shook every hand on the way out.")),
                choose("Rewrite the borrowing rules", "Allow for towns like this one, and admit that the first version was wrong.")
                    .does(&[Mood(Of::Labour, 6), Mood(Of::Business, -6), Now(Prestige, -1), Legit(1)]).told("You rewrote the rules, with a clause that everybody calls by the name of the town."),
                choose("Send a junior minister", "Lose quietly and keep your distance.")
                    .does(&[Votes(-5), Now(Influence, 4)]).told("You sent a junior minister, who lost the seat and the way to the station."),
            ]).echo(&[
                (Did("gbr_works_saved"), "The furnace is burning again, at a loss that the Treasury prints every month."),
                (Did("gbr_works_harbour"), "Where the furnace stood there are cranes, and jobs for one in three of those who lost theirs."),
                (Did("gbr_works_won"), "The furnace is scrap. Your borrowing rules are intact, and both sides mention it."),
                (Did("gbr_works_lost"), "The works is open against your will. The town knows whom to thank, and it is not you."),
            ]).act(Act::Aftermath),
    ]).grows(&[("growth_compact", "Your new borrowing rules left no money for a rescue.")]).under(VOTE),

    chain("gbr_folder", "The Blue Folder", Nation("GBR"), &[], &[
        step("request", "Request Number One Hundred", "envelope",
            "A reporter on a small northern paper has used your new law to ask for one blue folder. It holds a ten-year-old warning about lead in the water pipes of three thousand schools. Officials expect a panic. The law that you made expects an answer.",
            &[
                choose("Publish the whole folder", "Obey your own law, and let every parent read it tomorrow.")
                    .does(&[Mood(Of::Civic, 5), Now(Approval, -3)]).mark("gbr_folder_open").told("You published the whole folder.").then("schools", 50, 90),
                choose("Black out the worst pages", "Publish the folder, without the pages that matter.")
                    .does(&[Mood(Of::CivilService, 3), Mood(Of::Civic, -3)]).mark("gbr_folder_black").told("You published it with the worst pages blacked out.").then("leak", 50, 90),
                choose("Refuse, to prevent a panic", "Use the exception for public safety, a month after the law was passed.")
                    .does(&[Now(Influence, 5), Mood(Of::Civic, -7)]).mark("gbr_folder_shut").told("You refused, to prevent a panic.").then("leak", 60, 100),
            ]).act(Act::Opening),
        step("schools", "Bottled Water at the School Gates", "drop",
            "The list of schools is in every paper. Parents carry bottled water to the gates, and some keep their children at home. Head teachers want to know who will pay for new pipes. Nobody yet asks who read the warning ten years ago, but somebody will.",
            &[
                choose("Replace every pipe at once", "Send engineers to three thousand schools, whatever it costs.")
                    .pay(0, 22).does(&[Now(Approval, 4), Mood(Of::Professionals, 6)]).mark("gbr_folder_pipes").told("You had every pipe replaced within the year.").then("oath", 60, 110),
                choose("Begin with the worst schools", "Repair two hundred, and tell the others that they can wait.")
                    .pay(0, 7).does(&[Now(Approval, -1), Mood(Of::Professionals, 2)]).mark("gbr_folder_some").told("You repaired two hundred schools and asked the rest to wait.").then("oath", 60, 110),
                choose("Leave it to the councils", "The pipes belong to them. So do the bills.")
                    .does(&[Now(Approval, -4), Mood(Of::Civic, -4)]).mark("gbr_folder_councils").told("You left the pipes and the bills to the councils.").then("oath", 50, 90),
            ]).act(Act::Turn),
        step("leak", "The Missing Pages", "newspaper",
            "Somebody has posted the missing pages to the reporter. They carry a note in the margin: not before the election. The paper will print them on Sunday, and they can only have come from inside the ministry.",
            &[
                choose("Hunt for the source", "Search desks, telephones and copying machines.")
                    .odds(50, Desk, &[], &[Now(Administration, 1), Mood(Of::Civic, -4)], &[Legit(-4), Mood(Of::CivilService, -7), Mood(Of::Civic, -5)])
                    .told("You hunted for the source.")
                    .fates(("gbr_folder_clerk", "A clerk of thirty years was found, and dismissed on the spot."), ("gbr_folder_wrong", "The wrong clerk was dismissed, and the right one wrote to the paper again.")).then("oath", 60, 110),
                choose("Ask a judge to stop the paper", "Win time in court, if a judge agrees that this is a secret.")
                    .pay(12, 0).odds(40, Luck, &[(Did("gbr_folder_shut"), -10, "the refusal looks like a cover-up")], &[Now(Approval, 1), Mood(Of::Civic, -5)], &[Now(Approval, -4), Legit(-4)])
                    .told("You asked a judge to stop the paper.")
                    .fates(("gbr_folder_gagged", "The paper appeared on Sunday with an empty front page."), ("gbr_folder_laughed", "The judge needed eleven minutes to refuse.")).then("oath", 60, 110),
                choose("Publish the pages on Saturday", "Get there one day before the paper, and take what comes.")
                    .does(&[Now(Approval, -4), Mood(Of::Civic, 3)]).mark("gbr_folder_first").told("You published the missing pages one day before the paper.").then("oath", 50, 90),
            ]).act(Act::Turn),
        step("oath", "Under Oath", "gavel",
            "A public inquiry has called you as its last witness. Ministers of two parties saw the folder over ten years, and you are the only one still in office. The room is full, the parents sit in the front row, and there is one question: when did you know?",
            &[
                choose("Tell them everything", "You were told in your first week, and you waited.")
                    .does(&[Legit(5), Now(Approval, -4), Votes(-8), Now(EliteSupport, -3)]).mark("gbr_folder_truth").told("Under oath, you told the inquiry that you had known since your first week.").then("law", 80, 140),
                choose("Let the health minister resign", "Offer the inquiry a name before it finds one.")
                    .pay(15, 0).does(&[Now(LegislativeSupport, -6), Legit(-3), Now(Approval, 1)]).mark("gbr_folder_minister").told("Your health minister resigned an hour before you were due to speak.").then("law", 80, 140),
                choose("Say that you do not remember", "It is the safest answer, if there is no paper that says otherwise.")
                    .odds(45, Circle, &[(Did("gbr_folder_open"), 20, "you published the folder yourself"), (Did("gbr_folder_first"), 8, "you published the missing pages"), (Did("gbr_folder_black"), -10, "you blacked out the pages"), (Did("gbr_folder_clerk"), -10, "the dismissed clerk is the next witness"), (Did("gbr_folder_gagged"), -8, "everybody saw the empty front page")],
                        &[Now(Approval, 2)], &[Legit(-9), Now(Approval, -6), Votes(-10)])
                    .told("Under oath, you said that you did not remember.")
                    .fates(("gbr_folder_believed", "The inquiry chose to believe you."), ("gbr_folder_lied", "The next witness brought the minutes of the meeting.")).then("law", 70, 130),
            ]).echo(&[
                (Did("gbr_folder_pipes"), "Most of the parents say that at least the water is clean now."),
                (Did("gbr_folder_some"), "Many of the parents come from schools that were asked to wait."),
                (Did("gbr_folder_councils"), "The parents have brought the bills that the councils sent them."),
                (Did("gbr_folder_clerk"), "The dismissed clerk sits behind them with a folder of their own."),
                (Did("gbr_folder_wrong"), "Two clerks wait outside: the one you dismissed and the one you should have."),
                (Did("gbr_folder_gagged"), "One of them holds up the empty front page."),
                (Did("gbr_folder_laughed"), "One of them holds up the ruling of the judge."),
                (Did("gbr_folder_first"), "One of them holds up the pages that you published yourself."),
            ]).act(Act::Climax),
        step("law", "What Is Left of the Law", "book",
            "The report of the inquiry has four volumes, and the reporter has won every prize there is. Now the law that opened the folder is up for review. The ministries want it narrow, the papers want it wide, and both quote the same case.",
            &[
                choose("Open the archives", "Every file older than ten years, without asking first.")
                    .does(&[Mood(Of::Civic, 9), Legit(2), Mood(Of::CivilService, -8), Now(Administration, -2)]).told("You opened every file older than ten years. The next reporter is already reading."),
                choose("Close the loophole", "Advice to ministers stays secret, and there will be no second blue folder.")
                    .does(&[Mood(Of::CivilService, 6), Now(Administration, 2), Mood(Of::Civic, -10), Legit(-3)]).told("You made advice to ministers secret again. There will be no second blue folder."),
                choose("Leave the law as it is", "One folder has been enough for one government.")
                    .does(&[Now(Influence, 4), Mood(Of::Civic, -2)]).told("You left the law as it was."),
            ]).echo(&[
                (Did("gbr_folder_truth"), "One volume calls your evidence the only honest hour of the affair."),
                (Did("gbr_folder_minister"), "Your former health minister is writing a book about the week of the resignation."),
                (Did("gbr_folder_believed"), "One footnote says that the memory of the witness could not be tested."),
                (Did("gbr_folder_lied"), "One chapter is about you, and it is the one that people read."),
            ]).act(Act::Aftermath),
    ]).grows(&[("open_government", "Under your own law, anybody could ask for any paper, and somebody did.")]).under(VOTE),

    chain("gbr_airfield", "The Airfield", Nation("GBR"), &[], &[
        step("runway", "A Runway in the East", "airplane",
            "Washington asks for sole use of an old airfield in the east of England, with a longer runway and no questions about cargo. Its generals call it the first proof of your new partnership. The nearest village has nine hundred people, and its cricket ground is in the way.",
            &[
                choose("Agree, with British officers inside", "Insist on a British commander and a share of the control room.")
                    .pay(15, 0).does(&[With("USA", 3), Mood(Of::Civic, -2)]).mark("gbr_field_shared").told("You granted the airfield, with British officers inside the fence.").then("camp", 60, 110),
                choose("Grant sole use", "Give them the runway and do not ask.")
                    .does(&[With("USA", 9), With("FRA", -4), Mood(Of::Civic, -6), Now(Approval, -1)]).mark("gbr_field_sole").told("You granted sole use of the airfield and asked no questions.").then("camp", 50, 90),
                choose("Decline politely", "The partnership is about ideas, you explain, not about concrete.")
                    .does(&[With("USA", -8), Mood(Of::Civic, 4)]).mark("gbr_field_declined").told("You declined, politely.").then("chill", 60, 110),
            ]).act(Act::Opening),
        step("camp", "Tents on the Cricket Ground", "house",
            "Several hundred people have moved onto the cricket ground beside the fence. They have a kitchen, a choir and a lawyer. The Americans want the road cleared before the first heavy aircraft arrive. The village has begun to bring blankets.",
            &[
                choose("Buy the village a new ground", "Move the cricketers, and hope that the choir follows.")
                    .pay(5, 3).odds(50, Desk, &[], &[Now(Approval, 2)], &[Now(Approval, -2), Mood(Of::Civic, -3)])
                    .told("You bought the village a new cricket ground.")
                    .fates(("gbr_field_moved", "The village took it, and the camp grew smaller by the week."), ("gbr_field_unmoved", "The village took it, and lent the old one to the camp.")).then("fire", 60, 110),
                choose("Have the police clear the road", "The aircraft will come on time.")
                    .does(&[With("USA", 4), Mood(Of::Civic, -9), Unrest(4)]).mark("gbr_field_cleared").told("The police cleared the camp in one night.").then("fire", 50, 90),
                choose("Let them stay", "It is a cricket ground, and they are not playing badly.")
                    .does(&[With("USA", -5), Mood(Of::Civic, 4)]).mark("gbr_field_stay").told("You let the camp stay.").then("fire", 60, 110),
            ]).act(Act::Turn),
        step("chill", "A Cooler Wind from Washington", "globe",
            "Washington has offered its runway to another ally, and with it a place in several joint projects. British aircraft makers report cancelled meetings. The ambassador says that the door is still open. Paris has noticed too, and asks whether you are free for dinner.",
            &[
                choose("Offer the airfield after all", "Admit that ideas need concrete.")
                    .pay(10, 0).does(&[With("USA", 6), Now(Prestige, -3)]).mark("gbr_field_late").told("You offered the airfield after all, on worse terms.").then("fire", 60, 110),
                choose("Have dinner in Paris", "Talk about European aircraft, and be seen doing it.")
                    .does(&[With("FRA", 6), With("DEU", 3), With("USA", -6)]).mark("gbr_field_paris").told("You had dinner in Paris and let yourself be photographed.").then("summits", 60, 110),
                choose("Wait for tempers to cool", "Allies have quarrelled before.")
                    .does(&[Mood(Of::Business, -4), Now(Prestige, -1)]).mark("gbr_field_patient").told("You waited for tempers to cool.").then("summits", 70, 120),
            ]).act(Act::Turn),
        step("fire", "Forty Minutes at the Fence", "fire",
            "At two in the morning a transport aircraft came down short of the runway and burned in a field. The crew got out alive. British firemen were kept outside the fence for forty minutes, and nobody will say what was on board. Washington asks you to say nothing either. The village is awake, and the cameras are on their way.",
            &[
                choose("Demand an answer first", "Call Washington, and speak to the cameras only when you know.")
                    .pay(20, 0).odds(45, Abroad, &[(Likes("USA", 55), 8, "you are close friends"), (Did("gbr_field_shared"), 10, "a British officer was in the control room")], &[Legit(3), Now(Prestige, 4), With("USA", -3)], &[Now(Approval, -4), With("USA", -6)])
                    .told("You demanded an answer from Washington first.")
                    .fates(("gbr_field_answer", "It came by noon, and you read it out word for word: engines, and a load you had not allowed."), ("gbr_field_silence", "It did not come, and you faced the cameras without one.")).then("treaty", 80, 140),
                choose("Open the fence", "Send in your own firemen and inspectors, and let the cameras follow them.")
                    .does(&[Now(Approval, 4), Mood(Of::Civic, 6), With("USA", -13), Trust("USA", -10)]).mark("gbr_field_opened").told("You had the fence opened, in front of the cameras.").then("treaty", 80, 140),
                choose("Keep their secret", "Call it an exercise, and hope that no fireman talks.")
                    .odds(45, Circle, &[(Did("gbr_field_shared"), 12, "British officers were inside and can vouch for it"), (Did("gbr_field_moved"), 8, "few people were left at the fence"), (Did("gbr_field_stay"), -12, "the camp saw everything"), (Did("gbr_field_cleared"), -8, "nobody believes the police any more")],
                        &[With("USA", 9), Trust("USA", 8), Mood(Of::Civic, -3)], &[Now(Approval, -6), Legit(-7), With("USA", -3)])
                    .told("You called it an exercise.")
                    .fates(("gbr_field_kept", "The story lasted three days, and Washington did not forget it."), ("gbr_field_told", "A fireman talked, with the time on his watch.")).then("treaty", 70, 130),
            ]).echo(&[
                (Did("gbr_field_stay"), "The camp on the cricket ground saw it all, and somebody there had a camera."),
                (Did("gbr_field_cleared"), "The camp is gone, but its lawyer lives in the village now."),
                (Did("gbr_field_moved"), "Only a handful of people were left in the camp to see it."),
                (Did("gbr_field_unmoved"), "The camp has been waiting for a night like this one."),
                (Did("gbr_field_shared"), "The British officer in the control room has written a report, and it is on your desk."),
            ]).act(Act::Climax),
        step("summits", "Two Summits on One Day", "compass",
            "Washington will share no more secret reports until it knows who else reads them. Paris offers you a founding place in a European aircraft programme. Both have invited you to a summit, both want your signature, and both have chosen the same day.",
            &[
                choose("Fly to Washington", "Mend the older friendship, and disappoint the newer one.")
                    .does(&[With("USA", 11), With("FRA", -9), With("DEU", -5)]).mark("gbr_field_west").told("You flew to Washington, and left an empty chair in Paris.").then("treaty", 80, 140),
                choose("Fly to Paris", "Sign the programme, and let Washington read about it.")
                    .pay(0, 8).does(&[With("FRA", 10), With("DEU", 6), With("USA", -12), Plant(Good::Vehicles, 1)]).mark("gbr_field_east").told("You flew to Paris, and signed.").then("treaty", 80, 140),
                choose("Invite both to London", "Hold a third summit, on the same day, and see who comes.")
                    .odds(40, Abroad, &[(Did("gbr_field_paris"), 6, "Paris owes you a dinner"), (Likes("USA", 50), 8, "Washington would rather not lose you")], &[Now(Prestige, 6), With("USA", 3), With("FRA", 3)], &[Now(Prestige, -5), With("USA", -6), With("FRA", -6)])
                    .told("You invited both to London.")
                    .fates(("gbr_field_host", "Both came, and neither could say no in your house."), ("gbr_field_empty", "Nobody came, and the flags were taken down at night.")).then("treaty", 80, 140),
            ]).echo(&[
                (Did("gbr_field_paris"), "The photograph from the dinner hangs in both embassies, for different reasons."),
                (Did("gbr_field_patient"), "Nobody's temper has cooled."),
            ]).act(Act::Climax),
        step("treaty", "Ten Pages with Washington", "handshake",
            "What the partnership means has never been written down. After the last months both governments want it on paper. Your officials have brought a list of everything that went wrong, and so have theirs. These ten pages will outlast both of you.",
            &[
                choose("Insist on equal terms", "Every page binds both sides, or there will be no pages.")
                    .pay(10, 0).odds(45, Abroad, &[(Did("gbr_field_kept"), 15, "you kept their secret"), (Did("gbr_field_answer"), 8, "they respect a hard question"), (Did("gbr_field_host"), 10, "you brought both sides to London"), (Did("gbr_field_west"), 8, "you came when it mattered"), (Did("gbr_field_opened"), -10, "you opened their fence"), (Did("gbr_field_east"), -10, "you signed in Paris first")],
                        &[With("USA", 7), Trust("USA", 8), For(InfluenceGain, 6, 1400), Now(Prestige, 2)], &[With("USA", -6), Now(Prestige, -3)])
                    .told("You insisted on equal terms.")
                    .fates(("gbr_field_equal", "They signed, and no aircraft lands today without a British signature."), ("gbr_field_unsigned", "They left the ten pages on the table.")),
                choose("Sign what they bring", "They bring secrets, aircraft and a pen.")
                    .does(&[With("USA", 9), For(Covert, 6, 1400), Now(Prestige, -4), Mood(Of::Civic, -5)]).told("You signed what they brought, and were thanked warmly."),
                choose("Leave it unwritten", "Some friendships are better without a contract.")
                    .does(&[With("USA", -5), With("FRA", 3), Mood(Of::Civic, 3)]).told("You left it unwritten, and each side remembers it differently."),
            ]).echo(&[
                (Did("gbr_field_opened"), "Page one is about fences."),
                (Did("gbr_field_answer"), "Page one is about cargo lists, and it is your page."),
                (Did("gbr_field_silence"), "Page one is about telephone calls that must be answered."),
                (Did("gbr_field_kept"), "They have not forgotten who kept quiet for them."),
                (Did("gbr_field_told"), "Both sides now begin with the fireman's watch."),
                (Did("gbr_field_west"), "They have kept your chair."),
                (Did("gbr_field_east"), "They have read what you signed in Paris, twice."),
                (Did("gbr_field_host"), "They still speak of the day in London."),
                (Did("gbr_field_empty"), "Nobody mentions the empty summit in London, which is worse."),
            ]).act(Act::Aftermath),
    ]).grows(&[
        ("gbr_3", "You offered to be the bridge to America, and Washington asked what may cross it."),
        ("gbr_ocean", "You called the relationship special, and Washington asked for proof."),
    ]).under(VOTE),
];
