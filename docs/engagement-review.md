# Making the game engaging

A review of why the [grand-strategy campaign](grand-strategy.md) can feel mechanical, and a list of
changes in order of importance. **Everything under "Change" is a design proposal, except where the row
says "Built" or it stands under [Built so far](#built-so-far).**
It adds no requirement IDs. The formal scope stays in the [implementation order](implementation-order.md).

## Built so far

- Item 1: [leaders](leaders.md) with traits, age, illness, death and struggles for power. [One structure](leaders.md#one-structure-for-every-country) gives every country its people. In six campaigns of three years (Niger, Malta and China, `leader_guess`), governments whose leader's traits promise that they yield gave way in 35 crises, met halfway in 15 and held out in 2; those whose traits promise the opposite gave way in 3 of 31. Of two governments that like you equally, the traits name the more willing one in 80% of pairs. After 325 changes of leader abroad, 122 newcomers were warm or wary towards somebody, and 33 answers to you turned from yes to no or back.
- Item 2: governments [remember deeds](leaders.md#memory-of-deeds) by their depth and quote them in letters and crises.
- Item 3: a [cabinet](cabinet.md) of seven ministers under every system, with plans for fifteen kinds of [situation](cabinet.md#plans-for-every-situation). Able ministers are ambitious and soon have doubts, loyal ones are weak: after a year and a half in India five ministers of skill 75 to 89 had doubts, and the two loyal ones had 35 and 52.
- Item 4: two or three named [rivals at home](rivals.md), shown on the Government page with their standing and what raised it.
- Item 5: ministers [comment on big decisions](cabinet.md#advice) in one sentence each. They disagree and name what each option costs or risks.
- Item 6: [portraits](leaders.md#portraits) with age and dress, on letters, crises and at the treaty table. Every real leader of 2000 is drawn from a [named picture](leaders.md#portraits).
- Item 54: you can [step down](leaders.md#stepping-down) and play on as your successor under every system. It is a gamble, never a free reset. Promises at home are half forgotten, unless you run away. In four campaigns unrest reached 50 and went on three ways (`resign_trials`, seed 1): in Iraq the government was overthrown within the year when its leader stayed or left late, and survived when they left at once; in Sudan unrest a year later was 68 instead of 78; India and Pakistan gained nothing. Leaving only once it looked like flight never helped.

## In short

The simulation is deep and the map looks good. What is missing is mostly between the systems and the
player: people to care about, choices that hurt, and events that follow from what you did.
More systems will not fix that. Five changes matter most:

1. **Give the world faces.** Leaders with a character, aims and a memory of you.
2. **Make every choice cost something.** No option that is simply good.
3. **Turn loose cards into storylines** that grow out of the campaign.
4. **Open with a real problem** that belongs to the country you picked.
5. **Interrupt less, and only for things that matter.**

## What was seen

Version `75db7f3`, 28 December 2026. Britain, default settings, played by hand from 1 January to early
March 2000, plus a look at most ministries. In addition, that campaign was left to run without a player
until the end of January 2002 as Britain, Ukraine and Kenya.

| Seen | Why it feels mechanical |
|---|---|
| The first four cards for Britain: a treaty from Egypt, one from Singapore, one from Ireland, a protest at the embassy of Haiti | None has to do with Britain's situation in 2000 |
| Singapore and Ireland both offer Britain "arms sales" for a "modest payment": +4% combat strength, −3% force costs | Same picture, same terms, no words from the sender. Any economy above $60 billion counts as an arms exporter (`exports_arms`) |
| Thousands of Britons protest at Haiti's embassy. No reason is given; police protection costs £101 million | An event without a cause cannot be a story |
| The same diplomat "has run down a cyclist" in all three automatic campaigns | [Seven kinds of embassy incident](statecraft.md#embassies) serve the whole world |
| The EU votes on talks with Turkey: 0 for, 14 against, 1 undecided (you), unanimity needed | The answer changes nothing |
| "Freedom of Information" costs 10 influence and gives 10 influence, 3 approval and a happier interest group. "Binding Budget Rules" only gives money and binds nothing | No downside, so no decision |
| Britain does nothing. Approval goes from 52% to 57% in a month and stands at 62% after two years | Leading well and not leading look the same |
| Idle Britain goes from 18 allies to 12 in two years. "The alliance between X and Y ends as announced" is the most common world news | Alliances end by drift, without a quarrel you could have settled |
| Members of NATO and the EU sign non-aggression pacts with one another, such as Belgium with Germany. After two years, 10 to 12 pairs in NATO and 13 to 16 in the EU had one | The game does not treat membership as a promise, so the treaties look random |
| About 45 world news items a month, and fewer than 2 important ones about your country | What matters drowns |
| The leader's page shows a grey outline. All three cabinet posts are vacant, folded away in a list | Nobody to like, fear or dismiss |
| Every country has the same three ambitions | Cuba and the United States want the same things |

**Keep:** the map; reasons behind every number; the "What now?" list; the written national stories; the
focus trees with exclusive branches; prices and odds shown before a choice; the short confirmation after it.

## The list

**A** changes how the game feels, **B** makes it clearly better, **C** is polish.

### People

| # | Priority | Change | Done when |
|---|---|---|---|
| 1 | A | Every leader gets two or three traits (proud, cautious, vengeful, dealmaker) that visibly steer offers, threats and crises. Leaders also age, fall ill and die, dictators as well as kings, and a death without a settled heir starts a struggle for power. When an election, a term limit, a coup or a death brings someone new, the traits change with them: a friendly country can turn difficult overnight, and a hostile one can open up | A player can guess how a leader will react, is mostly right, and watches other countries’ elections because the result matters |
| 2 | A | Leaders remember you by deed: "You left us alone in the Suez crisis." Those words appear in later letters. How long depends on the deed: small things fade within a year or two, larger ones over a term, and only betrayals, wars and rescues last for decades. A new leader inherits only those | Big choices are quoted back years later, and nobody brings up a trifle from ten years ago |
| 3 | A | A real cabinet of six to eight ministers with skill, loyalty and ambition. They propose, quarrel, leak and resign. A new government brings new ministers. After a revolution or a coup, the old ones may go to prison, into exile or over to the opposition | Dismissing a minister is a hard decision |
| 4 | A | Two or three rivals at home, by name, who gain from your mistakes | The player knows who could replace them |
| 5 | B | Advisers disagree on each big decision, in one sentence each | Reading them helps to choose |
| 6 | B | Better portraits with age and dress to fit the person, and the leader's face on letters, treaties and crises | No grey outlines, no face that contradicts a known person |
| 54 | A | You can resign, and play on as your successor. Who that is depends on the system: the party chooses, the voters decide, or the heir or the strongest rival takes over. The new leader has their own traits, allies and enemies. Resigning in time can calm a scandal or save the party; resigning in a crisis looks like flight. Your promises are partly forgotten, your ministers may go, and friends abroad have to be won again | Resigning is sometimes the best move, never a free reset, and the country feels different afterwards |

### Decisions

| # | Priority | Change | Done when |
|---|---|---|---|
| 7 | A | Check every focus, law and card: each answer needs someone who loses, a risk, or a door that closes | No option is best in every situation |
| 8 | A | Rules that promise something also bind. Budget rules forbid large deficits; breaking them costs trust | The name of a choice describes what it does |
| 9 | A | Promises: tell voters, a party or an ally what you will do, with a date. Keeping and breaking them both count | The player acts because of a promise |
| 10 | B | Do not ask when the answer changes nothing. A lost vote becomes a chance to bargain or make a public stand | Every card can change the outcome. **Built** for [votes](organisations.md#charter): the clock stops only for a vote that your ballot, or up to three members you win over, can turn; on any other you can take a public stand. For the other cards, tests give every answer to each one in a year of Britain and 300 days of North Korea, and no two end the same |
| 11 | B | Show certain effects exactly, uncertain ones as an adviser's estimate ("risky, the unions may strike") | Cards read as situations, not as sums |
| 12 | B | Doing nothing has a price: problems grow, supporters lose patience, approval drifts down without results | An idle government gets into trouble with causes the player can see |
| 13 | B | Treaty partners bargain back once or twice, and ask for what they need | A deal feels like a negotiation |

### Stories and events

| # | Priority | Change | Done when |
|---|---|---|---|
| 14 | A | Link events into storylines: a cause in the campaign, two or three turns, a climax, an aftermath | A player can retell what happened and why. **Built** as [storylines](stories.md#storylines), which a policy or a lasting situation sets off in every country. Whether players do retell them is for a playtest |
| 15 | A | Pick events by relevance: neighbours, allies, rivals, trade partners, own laws and earlier choices first | Britain hears from Paris, Washington and Dublin before Haiti. **Built** by [closeness](statecraft.md#your-desk): a sum of named ties decides who writes |
| 16 | A | No card without a reason in its text: who is angry, about what, since when | Every card answers "why now?". **Built:** every letter, incident, vote, story and occasion has a [Why now](statecraft.md#your-desk), and every story opens with who is angry or pressing, about what, and since when. Disasters and epidemics have one too: when it struck, and why the clock stops or runs on |
| 17 | B | Many more embassy incidents, in versions by region and relationship, and none twice within some years | Two campaigns do not share a cyclist. **Built** as 116 [versions](statecraft.md#embassies), none told twice within 12 years. Two campaigns can still meet the same one by chance |
| 18 | B | Fewer cards, larger weight. Small treaties and routine votes go to a tray or to a minister with standing instructions | The clock stops only for something worth stopping for. **Built** as a [tray](statecraft.md#your-desk) with one alert. You can also leave [small matters](statecraft.md#your-desk) to the foreign minister |
| 19 | B | Small matters may grow: a jailed photographer can become a crisis if both sides stay stubborn | Some crises have a small, remembered beginning. **Built:** an incident can [come back](statecraft.md#embassies) and become a crisis that remembers how it began |

### A world that plays back

| # | Priority | Change | Done when |
|---|---|---|---|
| 20 | A | Each major government follows a visible aim for years ("Russia wants its neighbours back in line"). The aim belongs to the government, not to the country: if a revolt brings a liberal opposition leader to power in Russia, the aim may become joining Europe, and under a harder ruler it may become open empire. In your own country your choices set the aim, and others react when it turns | Players plan around the aims of others, and a change of power abroad makes them plan again |
| 21 | A | Alliances end for reasons, with a warning and a chance to save them. France and Belgium do not end their alliance with Britain just because time passed. Inside NATO or the EU, membership is the promise: members need no separate alliance and cannot sign non-aggression pacts with one another. Such pacts are for rivals and wary neighbours | Losing an ally is a story, not a notice, and no two members of NATO or the EU promise not to attack each other. **Built** for [non-aggression pacts](statecraft.md#treaties); alliances still end by drift |
| 22 | B | Offers have to make sense: only real arms makers sell arms, and to somebody who needs them | No absurd offers in the first year. **Built** for [treaties](statecraft.md#treaties): arms, energy and debt relief only from those who have it to those who lack it |
| 23 | B | One or two rivals react to your rise: they court your friends, copy your moves, spoil your plans | Success creates opposition |
| 24 | B | Regions have their own tension, shown on the map before a crisis breaks out | Crises are feared before they arrive |

### Goals and rewards

| # | Priority | Change | Done when |
|---|---|---|---|
| 25 | A | Ambitions that fit the country: hold a state together, outlast an embargo, reunite a divided nation, live on more than one export, keep the regime alive. The three general ones stay | The aim is a reason to pick a country. **Built** for [every playable country](grand-strategy.md#ambitions), from its situation |
| 26 | A | Steps on the way: aims for a month, a term and a generation, so that something is always about to finish. The campaign stays open-ended | There is a reason to play one more month |
| 27 | B | End of term as an event: promises kept, what changed, what the papers say, what the rival says | The player pauses and looks back. **Built** as a [review of each term](grand-strategy.md#your-rule), for elected and closed systems; its sentences repeat after some terms |
| 28 | B | A history of your rule, written from your own turning points, to read and share | Players tell others about their campaign. **Built** as the page [Your rule](grand-strategy.md#your-rule), shared as plain text, without pictures |
| 29 | B | Visible results: a finished bridge, a grown city, a changed skyline or border, shown by a short flight of the map | Big projects end in a sight, not a line of text |
| 30 | C | Achievements for strange and difficult campaigns, less for "sign five of these" | Achievements suggest a new way to play |

### Screens and flow

| # | Priority | Change | Done when |
|---|---|---|---|
| 31 | A | About twenty unlabelled icons become five or six places: Home, People, Money, World, War, Plans | A new player finds a page without trying icons |
| 32 | A | A desk as the home screen: today's three matters, who waits for you, what is about to finish | The player always knows what to do next, and why |
| 33 | B | Each page opens with one sentence and one or two actions. Tables come second | A page can be understood in five seconds |
| 34 | B | Join pages that share a subject: Government with Politics, Treasury with Public finance | No subject lives in two places |
| 35 | B | Act on the map: click a country and see offer, warn, help, threaten there | Common orders need two clicks |
| 36 | B | "Press a demand" starts from real disputes, not from a wall of more than a hundred flags | The first choices shown are plausible |
| 37 | B | A line of world news only if it touches you or changes the world; the rest as a monthly digest | Players read the news again |
| 38 | B | Different pictures and layouts for a treaty, a threat, a scandal and a disaster | The kind of card is clear before reading |
| 39 | C | The panel at the top right shows projects, promises and dangers from the first day, not only your rank | It is never empty |

### The first hour

| # | Priority | Change | Done when |
|---|---|---|---|
| 40 | A | A first situation for each larger country on day one, built from its real position in January 2000, with a decision in the first minutes | The first card is about your country. **Built** for every playable country, not only the larger ones, as [first situations](stories.md#first-situations) |
| 41 | A | A shorter tour that teaches while solving that first problem, one page when it is first needed. Today it has 13 steps, and the clock starts only at the ninth | A newcomer makes a meaningful decision within five minutes. **Built** as a [tour](grand-strategy.md#finding-your-way) that leads through the first problem of the country to the clock; notes explain the rest when it is first needed. How long a newcomer takes is not measured |
| 42 | B | Hide systems until they matter: no nuclear page for Kenya, no bond market on day one unless debt is the problem | Few pages at the start, more as the campaign grows. **Built:** nine [pages](grand-strategy.md#finding-your-way) join within six months, or at once when the world gives them something to do |
| 43 | B | "Good first countries" with a sentence on what kind of game each one gives | The choice of country is a choice of story. **Built:** the page for a new campaign names [six good starts](grand-strategy.md#finding-your-way), found by a rule and not by a list, each with the kind of game it gives |

### War and crises

Not played for this review; taken from the documents and the [war screen](images/war.png).

| # | Priority | Change | Done when |
|---|---|---|---|
| 44 | B | Wars have moments: a city about to fall, a general who disobeys, a ceasefire offer at a bad time | A war is remembered by events, not by a score |
| 45 | B | Crises face to face: both leaders, what each risks, and a clock | A crisis is the tensest screen in the game |
| 46 | B | The home front talks: families, papers, allies and parties react to losses | Winning and wanting to go on are different things |

### Atmosphere

| # | Priority | Change | Done when |
|---|---|---|---|
| 47 | B | Music that follows peace, tension and war. Today there are three background sounds and no music | Players hear a crisis coming |
| 48 | C | Newspaper front pages for turning points, in the tone of the country's press | Free and controlled press read differently |
| 49 | C | Big moments get a pause, a sound and a picture of their own: election night, a signed peace, a coup | Nobody misses a turning point |

### Faults that break the spell

| # | Priority | Fault |
|---|---|---|
| 50 | A | World news says "Israel sends arms to Israel" and "China sends arms to Beijing". **Built:** a party to a [dispute](statecraft.md#flashpoints) may strengthen its own side, and the news took the name of that side for a receiver. It now says that the country moves weapons into the area |
| 51 | B | The focus tree shows a reward in dollars ("+$1.6B a year") while its price is in pounds. **Built:** the rules write sums in dollars and each screen converts them; the rows with rewards, lasting moods and closed reasons did not. Laws, techniques and leaders' traits had the same fault |
| 52 | B | The national focus tree covers the whole screen, and cards appear on top of it |
| 53 | C | Notes and titles are cut off with "…", such as "Youth Employment …" and the notes under Policies |

## Suggested order

1. **Clean the first impression:** 50, 51, 15, 16, 22, 10, 18. Small changes to existing rules.
2. **People, choices, stories, aims and openings:** 1 to 4, 7, 14, 25, 40 and 41, for every country.
3. **Better focus trees** for every country, then the large ones.
4. **Play it through:** play the first hour with steps 1 to 3 together, as several very different countries, record it
   and fix what is dull, confusing or broken.
5. **Screens around it:** 31 to 34, once it is known what the player needs most.
6. **The rest of the list.**

No rule or system belongs to one country. What a country gets follows from its data and its situation, and texts written
for a country are data in a system that all of them use. An item is done when it works for every playable country.

These limits stay: an open world without quick wins, a slow clock, no event tied to its real date,
crises that good policy can prevent, and campaigns that differ.

## How to tell whether it works

Play the first hour in the real game with the first three steps together, as several very different countries: large and
small, rich and poor, elected and not. Record it, and fix what is dull, confusing or broken. No outside playtesters are
needed.

- Is there a decision that matters in the first five minutes?
- Can two leaders be named, with what they want?
- Can what happened be told as a story?
- How many cards ask to be clicked away unread?
- Is there a reason to go on after the hour?

## What others learned

- Henrik Fåhraeus of Paradox said of *Crusader Kings II* that he had spent too much time on systems such as
  technology and laws, and should have worked more on stories that emerge from play.
  [PCGamesN](https://pcgamesn.com/crusader-kings-ii/how-crusader-kings-2-caught-paradox-by-surprise)
- Early testers of *Victoria 3* liked the systems but often did not know why they should do something. Paradox
  added objectives to choose at the start, and warned that too much direction feels like being led.
  [Developer diary 52](https://www.paradoxinteractive.com/games/victoria-3/news/dev-diary-52-player-objectives)
- The *Crusader Kings III* team cut its tutorial of 67 text boxes to about a third and moved lessons into
  events. They had not yet published a result.
  [Game Developer](https://gamedeveloper.com/design/deep-dive-refreshing-the-crusader-kings-iii-tutorial-mode-through-optimized-ux)
- Sid Meier: a choice that players always make the same way is not interesting; good ones involve a trade-off,
  fit the situation and last. [Game Developer](https://www.gamedeveloper.com/design/gdc-2012-sid-meier-on-how-to-see-games-as-sets-of-interesting-decisions)

## Limits of this review

- One short session, played and judged by an AI assistant; no real players were watched.
- One campaign seed. The automatic runs show pacing, not how a played campaign feels.
- Not played: wars, crises, elections, closed systems of rule and anything after two years. Sound was not heard.
- The review was prompted by the remarks of a Paradox developer, passed on without details. Their own
  points are not in this list and should be added.
