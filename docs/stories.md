# Stories

Stories are chains of decisions in the [grand-strategy campaign](grand-strategy.md) whose earlier
answers matter months or years later. They use the same decision cards, orders and effects as every
other event. The tables live in `crates/sim-core/src/strategy/stories/`.

## Background and fiction

The situation a national story grows out of is well-known background about the country around
1 January 2000: an economy that leans on oil, a population that ages, a border that is disputed.
**Everything that happens in a story is invented**, and so is every price, chance and effect. No story
retells an event after that date, names a person, company, party or armed group, or claims to be a
forecast. The background is general knowledge; no source is cited for it, and it adds no historical
fact to the data packs. First situations are the exception: they say what was true on the first day, and
[their sources are listed](start-of-2000.md#first-situations).

Land that is disputed is described neutrally. Crimea is Ukrainian, and the fleet in Sevastopol is
there on a lease. Kashmir is "claimed by both", and Taiwan and the two Koreas take their own decisions
in the text. Attacks are never attributed to a real group, a religion or a people.

Four dated events of the pack no longer appear, because they replayed crises on their real dates:
`dotcom`, `september`, `epidemic` and `tsunami`. Shared stories of the same kind replace them, with
causes and without a date. The pack itself is unchanged; see
[the world of 1 January 2000](start-of-2000.md).

## How a story runs

- **Causes.** Each month a government with little on its plate may start living through another
  story. Which ones can begin, and how likely they are, depends on the simulated world: energy, prices,
  tension, disputes, approval, years in office, and how much this government has already done (one
  point for every three focuses finished or stories concluded). The calendar plays no part. The rest is a seeded roll, so the same story comes at a
  different time in another campaign, or not at all.
- **The kind of country.** A story belongs to one country, to a kind of place, to a kind of society or to
  anybody. Places are coasts, mountains, deserts, crops and neighbourhoods. Whether a country has a port or digs
  coal is read from the campaign; for the rest a list names the countries.
  Societies are poor or rich, small or large, mostly rural, oil producers, monarchies, one-party states and
  so on, as the country is today, so a reform or a boom closes some stories and opens others. National
  stories weigh 8, local ones 7, those of a society 5 and general ones 2. A new story weighs four times as
  much as one told before. While a new story about this kind of country could begin, general and repeated
  ones have a sixth of their weight.
- **Differences between campaigns.** Every country also has a fixed taste, from 1 to 6, for every story and
  occasional event. It depends on the seed, so two similar countries, or one country in two campaigns, meet
  different stories in a different order.
- **Memory.** When one government in twelve is living through a shared story, or did so in the last two
  years, no other computer government starts it, and it is a third as likely for you. The same holds
  for occasional events within a year.
- **Occasional events** of the pack also need a fitting country, and some are told differently: a
  scandal is a newspaper report where the press is free and a private letter where it is not. Words written
  for a narrower kind of country are more likely to be used, and an event waits when a chapter of a story is
  due within 75 days.
- **Chapters.** An answer sets the next chapter months or years ahead. Later chapters remember
  earlier choices, in their text and in their odds.
- **Answers.** Two to four per card. The card shows the price and every certain effect in figures. A
  gamble is an adviser's judgement in words: a verdict ("Risky, says the foreign ministry"), what happens
  if it works, what happens if it fails, and what speaks for and against it. Every loss is
  named. The same words always stand
  for the same range of chances, so a player learns to read them. At least one answer costs neither money
  nor influence. If nobody answers, the staff choose the last free one, and the card says which it is.
- **Somebody minds.** Every answer has a loser, a risk or a bill that hurts, and none is best in every
  situation. A [test](focus-trees.md#for-contributors) checks it for every playable country and system of
  rule. A government that faces no voters is not charged votes: its prices are the loyalty of its circle,
  the security services, officials or its good name. The pack fixes the effects of its occasional events, so
  what its free answers cost is written in `stories/minds.rs` and holds for every country.
- **Systems of rule.** Some answers exist only for elected governments, others only for closed ones.
  Stories about one system end when that system does.
- **Price stories.** A crash of share or house prices is never drawn by lot. It needs a
  [bubble](price-bubbles.md) that a government has let grow.
- **World stories.** One story can reach many governments within a few weeks, at most once in
  eighteen months. It asks only those it concerns: a wave asks its own region and possible donors, a food
  crisis asks poor countries and grain producers. The others read about it in the chronicle. Only the player's answer moves world tension and disputes.
- **Other governments** live through the same stories and pay the same prices. They weigh an answer
  by what it does for them now: cautious cabinets avoid gambles, shaky ones look after order first,
  poor ones count the money.

### First situations

Every playable country opens with a story instead of waiting for one. Its first card lies on the desk on
1 January 2000, after the welcome, which names the problem. Its second card comes a month or so after the
answer, as soon as no other decision is open, and remembers the answer. Neither the first card nor the wait
takes room from the pace of the other stories, and the story is never drawn by lot. Computer governments do
not have one. A campaign saved before first situations existed does not get one.

All openings are built the same way, whichever country it is:

1. **A situation** is a kind of position that any country can be in, such as a war at home, old loans or a
   vote within the year. There are 27, each with its own condition that the world has to meet on the first
   day: how much unrest there is, who rules, how large the debt is, how fast prices rise, how far the next
   vote is. Its answers, their prices and effects, and its second card are the same for everyone.
2. **A row** for every playable country in `data/first-situations-2000.json` names the most pressing of the
   situations it is in, with its real scene and the sentence that greets the player. If the world does not
   meet the condition of that situation, the story does not open.
3. **Words of its own** tell the situation for the 36 countries with a national plan of their own. They
   use the kinds of effects that the shared stories use, at most at their prices and sizes, and every
   system of rule can choose every answer.

Every answer has somebody who minds it, in the shared and in the written openings, and none is best in
every situation. The [test](focus-trees.md#for-contributors) for all other choices covers them too.

An event such as a storm, a trial or an illness leaves no number behind. For those the row is the only
source, and the condition only keeps out countries with greater trouble. The rules know no country by name,
and tests hold all three parts to this for all 175 playable countries.

No two countries read the same first card. Words of their own have Argentina, Brazil, Canada, China, Cuba,
DR Congo, Egypt, Ethiopia, Finland, France, Germany, Greece, India, Indonesia, Iran, Italy, Japan,
Kazakhstan, Mexico, Myanmar, the Netherlands, North Korea, Pakistan, Poland, Russia, Saudi Arabia, Serbia,
South Africa, South Korea, Spain, Sweden, Turkey, Ukraine, the United Kingdom, the United States and Vietnam.
The table lists the situations by the title of their shared story, and how many countries open with each.
The last column counts those that have words of their own for it.

| Situation | About | Countries | In words of their own |
|---|---|---:|---:|
| The War at Home | a war inside the country | 11 | 1 |
| The Unquiet Border | soldiers at a border that is not quiet, or beyond it | 9 | 1 |
| The Crown and the Voices | a crown and those who ask for a say | 4 | 0 |
| The Barracks and the Ballot | soldiers who govern | 4 | 2 |
| One Source of Income | a state that lives from one source of income | 11 | 2 |
| The Inner Circle | a small circle around one leader or party | 4 | 0 |
| The Creditors' Letter | old loans | 8 | 2 |
| Money to Spare | a rich country at peace | 14 | 5 |
| A Classroom without a Teacher | children without teachers | 2 | 0 |
| Looking for Work | people without work | 7 | 3 |
| A Peace on Paper | a peace that is still young | 10 | 0 |
| The Other Side of the Line | a part of the country outside its control | 4 | 0 |
| Guests without a Date | refugees in the country or from it | 1 | 0 |
| The Year of the Vote | a vote later in the year | 10 | 4 |
| The Result Nobody Accepts | a result that one side rejects | 5 | 0 |
| New Names on the Doors | a new government, or one that is about to change | 7 | 1 |
| A File That Will Not Close | a crime, accident or contract that waits for answers | 9 | 3 |
| Under One Roof | communities under one roof | 13 | 1 |
| After Dark | crime and gangs | 4 | 0 |
| Money That Melts | prices that run away | 5 | 0 |
| The Price of a Meal | the cost of living | 2 | 0 |
| The List from Brussels | the road into the European Union or its currency | 7 | 2 |
| The Open Door | opening to world trade | 3 | 2 |
| What Must Be Rebuilt | rebuilding after a disaster | 7 | 4 |
| Before the Next Harvest | food that does not last | 4 | 2 |
| A Quiet Emergency | an illness few talk about | 3 | 1 |
| The Next Ship | islands and coasts that live from the harbour | 6 | 0 |

### Storylines

A storyline grows out of **what your government did or has to live with**, not out of the calendar or a lot. All
storylines have one structure, and a story is only content on it:

1. **A measured cause** starts it: a focus you finished, or a *situation* that has lasted for 90 days.
2. **Conditions** say where it fits: a system of rule and facts about the country, never a name in a rule.
3. **A cast** is found in the campaign: a friend, a neighbour, a town, a works.
4. **Chapters** follow: a beginning, one or two turns, a climax, an aftermath. Answers act through the same
   list of effects as every other card.

Names and texts are data, and so are situations: one table (`stories/situations.rs`) that every country is measured
against once a month, with the day since which each has held.

| Situation | Holds while |
|---|---|
| The public debt | debt is at least 60% of a year's output |
| Slow offices | the administration works below 60 of 100 |
| Too little power, too little food | supply covers less than the need |
| Anger in the streets, a government in doubt | unrest is at least 25, legitimacy below 50 |
| A poor country, wealth and calm | output per head is below $9,000; or at least $8,000 with unrest below 25 |
| A free press, a silent press | the law on speech says so |
| More than one language | two languages are each spoken at home by a twentieth of the people |
| A treaty | one with another country is in force; it counts from the day it was signed |
| The last quarrel abroad | a crisis or war ended within three years; it counts from its end |
| A cold border | relations with a neighbour stand at −15 or worse |

The numbers are authored. A government that follows no plan at all therefore meets storylines too.

| Focus you finish | Or a situation | Storyline | What it is about | Where |
|---|---|---|---|---|
| Fiscal review | The public debt | The Last Shift | A works asks for a loan that nobody has planned for | Elected governments |
| Fiscal review | Slow offices, the public debt | Wages in Coupons | A works has had no cash for wages, and keeps two sets of books | Closed systems |
| Open budget | A free press | The Blue Folder | A reporter asks for a warning that ministers ignored | Elected governments |
| Open budget | A silent press | The Red Letterbox | Somebody writes that the harvest figures were invented, and could count | Closed systems where farming is a large part of the economy, at least a million people |
| Foreign service | A treaty, the last quarrel abroad | The Airfield | A stronger friend asks what your friendship is worth | Anywhere with a stronger friend |
| Energy security | Too little power | Lights from Next Door | Cheap power over the border, and who holds the switch | Land border |
| Energy security, export offensive | The public debt, a poor country | The Black Creek | More oil turns the water behind the wells black | Oil producers that are not rich |
| Export offensive | The public debt, a poor country | The Long Beach | Nine hundred hotel rooms where boats are pulled up by hand | Islands |
| Export offensive | Wealth and calm | The Marble Floor | A bank that pays too much wants to finance your plan | Wealthier countries, at least three million people |
| Harvest guarantee | Too little food, a poor country | The Empty Granary | What a harvest costs, and where it goes at night | Poor countries with a land border |
| Social contract | A poor country | The Last Doctor | A richer friend hires the doctors whom you trained | Poor and middling countries with a friend, at least a million people |
| Social contract, harvest guarantee | Wealth and calm | The Night Bus | Two hundred people arrive where nobody expected them | Rich countries where people vote |
| Social contract | A poor country, wealth and calm | Question Seven | The entrance examination was for sale | Anywhere |
| Civil service, budget review | Slow offices | The Ghosts of a town | The dead are on the payroll, and some of them are useful | Weak administration, at least a million people |
| Open budget, civil service | More than one language | Two Names for a town | A second name appears on a station sign | Several languages |
| Open budget, social contract | Anger in the streets, a government in doubt | The One Who Came Back | An exile takes you at your word | Unrest or low legitimacy, at least a million people |
| Force review, budget review | A government in doubt, the last quarrel abroad | The Garrison | You counted the army, and it noticed | Poor countries, military and personal rule, at least four million people |
| Joint command | A silent press, the last quarrel abroad | The Nephew's Regiment | A family asks who should command | Closed systems |
| Joint command | The last quarrel abroad, a treaty | Forty Helicopters | An order, a commission and a copper roof | Elected governments with two friends, at least three million people |
| Listening posts | The last quarrel abroad, a cold border | The Sentence on Tape | You overhear a friend talking about you | Anywhere with a friend |
| Foreign service, export offensive | A poor country, the public debt | A Harbour for a Friend | A gift with an appendix | Poor countries with a port and a friend |
| Foreign summits | A treaty, the last quarrel abroad | The Guest in Room Nine | A guest at your conference is wanted for a crime | Land border and a friend |
| Foreign summits, foreign service | A cold border | The Table in the Middle | A note about bird migration, from a rival | A neighbour with whom relations are bad |

The focuses are named here as in the shared plan; in Britain the fiscal review is *Binding Budget Rules*.

- **Cast.** A storyline speaks of a friend, a neighbour, a town or a works. The country, the place and the industry
  are looked up in the campaign on the day it begins, by weight and by the campaign's seed, and then stay the
  same to the end. The friend is an ally or a stronger country on good terms, the town lies outside the capital, and the
  works makes something the country really makes. A country without one of the parts does not get the story. Texts
  use the country's own capital, assembly and place names, and consequences reach the countries named.
- **Cause.** National plans give the same shared focus different names and contents: a fiscal review here, a currency
  reform there. A shared storyline is worded to hold for all of them, and the card names the focus as your own
  plan does.
- **Shape.** A beginning that follows from the cause, one or two turns, a climax in which something has to
  give, and an aftermath that depends on how the climax ended. Different answers lead to different turns, and in
  *The Airfield* to a different climax.
- **Start.** The first monthly check at least 30 days after the focus is finished starts it. If several fit the
  same deed, the campaign's seed decides which comes first. The first card arrives within 40 days of that, and a
  focus older than about three years no longer starts one. Only one storyline runs at a time; the oldest deed
  comes first. If no deed has a story to tell, a situation can begin one, at the earliest 300 days after the last
  storyline ended. It waits while you carry out a focus that has a story, and for the weeks after that. If the
  situation or a condition is gone before the first card arrives, the story is dropped and may come another time.
  Once you have answered, it is told to its end. Each is told once.
- **Memory.** Every card of a story lists what led to it, with dates: the policy or situation, each answer, and how each
  gamble ended. **Chronicle → Stories** keeps the last 60 stories to read from cause to end. The odds of
  later chapters name the earlier choices they depend on.
- **Pace.** Chapters are 40 to 160 days apart, so a storyline takes about a year. They need 30 quiet days, or
  seven once they have waited for a month, but do not wait for the yearly limit below. No other story begins on
  your desk meanwhile. A new war or crisis brings the ordinary limits back for up to three months. After that the
  chapter comes, also if you have left another card unanswered.
- **Regime.** A storyline about elections ends if elections do, and one about a closed system ends when it opens.

Computer-run governments live through them as well. A test starts the full world and checks that every playable
country has at least six storylines that fit it, each told in that country's own names, and that its opening
situation alone can begin at least three of them. Thirteen small countries have six or seven; all others have
eight or more.

#### Storylines of one country

A country whose focus tree was written by hand also has a storyline of its own, set off by a focus of that tree. It
is an entry in a shared catalogue (`roster/deeds/`), read by the same rules as every other. Like the shared ones it
also asks for measured facts, such as a poor country or one in which most people still live in villages, and does
not begin once they no longer hold. A test checks that they hold there in 2000 and are missing in at least twenty
other countries. It is as invented as the rest: the places are real, the people and what happens to them are not. If
the shared part of the plan has a fitting focus that comes earlier, that one sets it off as well. All other countries
rely on the shared storylines.

| Country | Storyline | Set off by |
|---|---|---|
| Argentina | The Price of a Steak | Independent Statistics |
| Brazil | The School on the Hill | Favela Public Services |
| Canada | The Last Boat Out | Recovery of the Cod Stocks |
| China | The Village That Went to the City | Household Registration or Rights for Migrant Workers |
| Cuba | The Best Table in Havana | Legal Small Businesses |
| DR Congo | A Stone as Big as a Fist | Licences for Small Miners or Mines for Foreign Firms |
| Egypt | The Weight of a Loaf | Bread Subsidy or Targeted Cash Support |
| Ethiopia | A Letter from Downstream | Dams on the Blue Nile |
| Finland | The Last Shop | Village Services |
| France | The Republic of Saint-Aubin | Decentralisation |
| Germany | The Pool of Niederau | Debt Brake |
| Greece | The Goats of Agathi | Earthquake Friendship or Firm Line in the Aegean |
| India | The Man Who Was Dead | National Identity Numbers |
| Indonesia | The Neighbours' Washing | Halt to Forest Clearing or Palm Oil and Mining |
| Iran | A Film without an Ending | Iranian Cinema |
| Italy | The Olive Grove | Fight the Mafia |
| Japan | The Last Pupil | Rural Revival Plan |
| Kazakhstan | The Ships in the Sand | Dam for the Northern Aral |
| Mexico | The City on the Lake | Water for the Capital |
| Myanmar | The Elephants Are Out of Work | Teak Forest Protection |
| Netherlands | The Farm in the River | Room for the Rivers |
| North Korea | The Grandmother's Batteries | Local Markets |
| Pakistan | The Buffalo in Class Two | Staff the Village Schools |
| Poland | The Brass Band of Pit Seven | Retrain the Miners or Keep the Mines Open |
| Russia | The Town at the End of the Rails | Far East Development |
| Saudi Arabia | The First Taxi | Women's Right to Drive |
| South Africa | The Street That Stayed Lit | End of Power Cuts or New Coal Power Stations or Karoo Solar Power |
| South Korea | Ten O'Clock at Night | Limit Evening Cram Schools |
| Spain | The Well between Two Regions | Ebro Water Transfer or Desalination and Leak Repair |
| Sweden | The Winter Pasture | Steel Without Coal or Sami Land Rights |
| Turkey | Number Fourteen | Earthquake-Safe Housing |
| Ukraine | An Auction on Television | Open Privatisation or Insider Privatisation |
| United Kingdom | The Last Pub on the Line | Industrial Renewal or Northern Rail Corridor |
| United States | The Town outside the Gate | Peace Dividend |
| Vietnam | The Field with Two Books | Land Use Certificates |
| Yugoslavia | The Box under the Bed | Frozen Savings Repaid |

### Occasional events and their causes

An occasional event needs a cause in the state of the world, and the card names it with its number or
date. Without the cause it does not happen, and a cause close to the government makes it likelier.
Examples: a strike wave needs unions whose mood is below 45 of 100, a border incident a neighbour you
are at odds with, refugees a war or rebellion within 3,000 km, a defector a hostile government, a royal
visit a friendly one you have close ties with.

A card of a story can have two boxes. *How it came to this* is its past: the cause and every answer so far,
with their dates. *Why now* is the present. The first chapter of a story says who is angry or pressing for
an answer, about what, and since when; then it adds a fact of today, or the groups its answers touch most.
These sentences stand in `stories/since.rs`, one for each story that begins by lot. A storyline goes
straight to the facts, because its cause stands in the first box. On the first card of a first situation
*Why now* gives the sentence that greeted you.

The concert, the whales, the laureate, the space programme, the bridge, the harvest and the games in
Athens wait in the [tray](statecraft.md#your-desk).

### Awaited occasions

Three occasions were already being prepared on 1 January 2000: the summit of the United Nations, the
notes and coins of the European currency union, and the games in Athens. They have no date. Each month
adds preparation, more in good conditions than in bad ones, and the occasion takes place when the
preparation is complete. High world tension holds up the summit, a banking panic or the end of the
union holds up the currency, and trouble or an empty treasury in Greece holds up the games. The points
needed and the speed are authored.

### Pace

A story or recurring occasion comes only if fewer than four cards came in the last 365 days, and at
least 80 days after the last card. In the first year of a war or crisis, and during an uprising, the limits are
two cards and 170 days, and new stories begin a third as often. After that the ordinary
pace returns, however long the trouble lasts. Cards about [disasters and epidemics](shocks.md#answering)
have their own limit and do not count here. A national story
is told once per campaign. A shared one can begin again after nine years at the earliest.

## Why a story comes to you

A storyline names the policy or situation it grew out of. Every other story at home, 183 of them, now names a dated
reason as well, in the box "How it came to this" from its first card on:

- **A part of your plan.** Each story lists the focuses that deal with its subject, the closest first. If you have
  finished one, the card names it with its date. If not, it names the one that is waiting in your plan, and since
  when. One that is under way, or that an earlier choice has ruled out, is passed over. A plan written by hand gives
  some shared focuses a subject of its own, so there a story relies only on the focuses that mean the same everywhere.
- **How the country stands.** If no part of your plan deals with the subject, the card gives the figure that does,
  on the day the story began: food, power, debt, unrest or the skill of your administration.
- **Your time in office.** Stories about the government itself, such as a challenge to the leader or a quarrel in a
  ruling family, name the day on which this government took office.

It is a cause and not only a sentence: a story whose part of the plan has not been carried out weighs half as much
again when the next story is drawn. Stories of the whole world, such as a pandemic, come from the state of the world
and name no policy of yours.

## The stories

| Belongs to | Stories |
|---|---|
| United Kingdom | A Winter of Flu (first situation); The Railways; The Pound and the Continent; The Last Easy Oil; Four Nations, One Kingdom; The Waiting List* |
| United States | What to Do with a Surplus; Cheap Gasoline; The Town the Factory Left; The Bill in the Envelope; The Machines on the Night Shift* |
| France | Thirty-Five Hours; The Other Side of the Ring Road; The Nuclear Bargain; Old Friends in Africa; The Age of Sixty* |
| Germany | The Eastern Bill; Four Million Letters; The Valve in the Snow; The Switch; Empty Classrooms* |
| Russia | The Men Who Bought Everything; The Mountains; The Neighbour's Valve; Villages Without Children; A Fleet in Someone Else's Harbour*; The Curse of Good Years* |
| China | The Door to the World; The Iron Rice Bowl; The Floating People; The Strait; Old Before Rich* |
| India | The Monsoon Wager; The Wire on the Pole; The Valley Between; The World's Night Shift; Ten Million New Neighbours* |
| Japan | The Ledger of the Living Dead; The Ninth Article; An Island Without Oil; The Bell at Eight* |
| Brazil | The Land Question; The Arc of Fire; Waiting for Rain; Visitors from Washington; The City on the Hill* |
| South Africa | The Long Queue at the Clinic; The Reserve Margin; The Deep Shafts; A Farm Called Welgevonden; Across the Limpopo* |
| Saudi Arabia | The Budget in Barrels; Half the Country Is Under Twenty; Wheat in the Desert; The Guests; After Oil* |
| Iran | The Newspaper Kiosk; Petrol Cheaper Than Water; The Salt Lake; The Foundations; The Departure Lounge* |
| Cuba | Two Currencies; The Last Harvest; Ninety Miles; Those Who Were Not There* |
| North Korea | After the Hunger; The Market Behind the Station; The Zone at the Border; The Dial That Turns* |
| Myanmar | Ceasefire Country; The Closed Campus; Two Neighbours, One Pipe; Soldiers in Suits* |
| Elected governments | The Honeymoon Is Over; The Fourth Estate; The Third Candidate |
| Single-party states | The Congress; The Numbers Are Excellent |
| Monarchies | A Matter of the Family; The Open Door |
| Theocracies | The Scholars Disagree; The Poor-Box |
| Military governments | The Officers' Mess; Temporary Measures |
| Personal rule | The Hall of Mirrors; The Court |
| Every closed system | The Man Who Told a Joke; The List |
| Poor countries | The Rains Fail; The Vaccination Teams; Power Cuts; Herders and Farmers; Money from Abroad; The Unlicensed Mines |
| Oil producers | The Oil Villages (poor); Jobs for the Young (middle income) |
| Richer monarchies | The Workers' Camps |
| Monarchies, further | The Family Allowances |
| Single-party states, further | The Village Land; The Model Factory |
| Mostly Muslim countries | The Pilgrim Season |
| Mostly Christian countries of middle income | The Parish School |
| Middle-income democracies | The Shipyard |
| Middle-income countries without a state press | Two Prices for a Doctor |
| Rich democracies | The Late Trains; The Waiting List |
| Small countries | The National Airline |
| Large poor countries | The City without a Plan |
| Kinds of place | The Eroding Coast; The Storm Season; Houses That Do Not Stand; The Dry Summer; The Fishing Grounds; The Narrow Passage; The Edge of the Desert; The Livestock Trade; The Neighbour's Port; Water from the Mountains; The Logging Concession; The Great Delta; The Hard Winter; The Far North; The Coffee Price; Cocoa and Cotton; The Garment Factories; The Coal Towns; The Discreet Banks; Disease on the Farms; The Mined Fields; After the Old Union; Objects from the Colonies; The Ancient Site; The High Plateau; Elephants and Villages; Life on the Gulf Coast; Pilgrims Abroad |
| Any government | A Morning in the Capital; The State of Your Health*; The Locked Archive; The Bridge That Needs a Name |
| The whole world | The Day the Tills Stood Still; The Tap and the Tanker; The Next Big Thing; People on the Road; The Summit on the Weather; The Price of Bread |

Stories marked * begin only when the government has a longer record of finished focuses and stories.
*The Price of Bread* waits for failed harvests. *The River Is Rising*, *The New Fever* and
*The Ground Moved* no longer begin: [floods, epidemics and earthquakes](shocks.md) now come from the
world itself. A campaign that is living through one finishes it.

## Measuring

`cargo run --release -p sim-core --example story_pace -- YEARS SEEDS CODE...` plays idle
campaigns that answer every card and prints how many cards came, how many were different and how the
world fared. Set `STORY_LIST=1` to list them.

One game with seed 2000 for each government. *Before* is from the time without stories, for the United
States, Russia, India, Saudi Arabia and Cuba. *Now* leaves India and China out:

| Measured | 10 years before | 10 years now | 30 years before | 30 years now |
|---|---|---|---|---|
| Cards | 64 | 32–35 | 178 | 89–100 |
| Different cards | 24–27 | 31–35 | 25–28 | 66–81 |
| Closest repeat | 435–525 days | one after 259 days | 405–480 days | one after 259 days, others 3036–3469 days |

Every [disaster](shocks.md) counts as a different card. While each one of the third size brought a card and
took the room of a story, they filled the desk in India and China. The same seeds before and after disasters were
measured against the size of the country and given a limit of their own. Papers wait without stopping the clock:

| Campaign, 30 years | Cards | Disasters | Epidemics | Stories | Other | Papers that wait | Most from nature in a year |
|---|---|---|---|---|---|---|---|
| India, seed 7 | 158 → 110 | 121 → 8 | 8 → 10 | 28 → 82 | 1 → 10 | 0 → 114 | 11 → 2 |
| China, seed 7 | 149 → 110 | 103 → 9 | 10 → 8 | 35 → 85 | 1 → 8 | 0 → 95 | 11 → 2 |
| India, seed 2000 | 184 → 109 | 163 → 14 | 7 → 5 | 14 → 79 | 0 → 11 | 0 → 149 | 12 → 2 |
| China, seed 2000 | 151 → 103 | 128 → 11 | 3 → 7 | 17 → 72 | 3 → 13 | 0 → 113 | 10 → 3 |
| United States, seed 2000 | 94 → 100 | 3 → 1 | 3 → 4 | 76 → 80 | 12 → 15 | 0 → 2 | 2 → 2 |
| Russia, seed 2000 | 98 → 101 | 6 → 3 | 4 → 5 | 73 → 69 | 15 → 24 | 0 → 3 | 2 → 2 |
| Saudi Arabia, seed 2000 | 95 → 92 | 4 → 4 | 2 → 3 | 65 → 66 | 24 → 19 | 0 → 0 | 2 → 2 |
| Cuba, seed 2000 | 89 → 92 | 11 → 8 | 2 → 2 | 63 → 64 | 13 → 18 | 0 → 3 | 2 → 2 |

Two cards a year is the rule. China's third was for full hospitals in an epidemic, which always stop
the clock.

These are single idle campaigns, not limits. Average approval, output, cash and debt stay close to
their earlier values. World tension runs a few points higher over the first ten years.

## Limits

- Consequences go through existing systems. A story does not create provinces, laws, people or
  organisations that the rest of the game knows about.
- Stories about a nuclear programme are left out here on purpose.
- Smaller states have no stories of their own.
- Stories finished before this version, and those of earlier governments you led, are not in the chronicle's
  list.
