# Disasters, epidemics and climate

In the [grand-strategy campaign](grand-strategy.md) nature and disease strike countries that did not
ask for it. Nothing comes on a date and nothing repeats real history. Where a disaster can happen
follows from geography, climate and the season; whether it does is chance; how bad it gets depends on
wealth, on the state and on what governments did in the years before. Every rate, chance and effect
is an authored game value unless this page names a source.

## Where and when

`data/hazards.json` holds a world grid with cells of 2.5 degrees, built from public-domain
observations before 2000 ([sources](../data/README.md#natural-hazards-and-climate)): strong
earthquakes, tropical cyclones and their month, volcanoes, rain, how much rain differs from year to
year, the wettest month, and the warmest month. Each province reads the cell it lies in and the cells
around it, so a province added later has its risks from its position and coast alone.

| Hazard | Follows from | Season |
|---|---|---|
| Earthquake, tsunami | Strong earthquakes near by; a tsunami needs a very strong one and a coast | None |
| Storm | Cyclone tracks; winter storms on coasts of the middle latitudes | Cyclone month, or winter |
| Flood | Rain of the wettest month, a wet year | Months around the wettest |
| Drought | How uneven rain is; a dry spell lasts months and covers whole regions | Harvest year |
| Heatwave, wildfire | Warmth of the warmest month, dryness | Around the warmest month |
| Volcano | Volcanoes that erupted in historical times | None |

Sizes follow a steep curve: most events are small and stay in the list of regional news, one twice as
strong is about half as frequent, and a great one is rare. No event can hit more than a quarter of a
province's people and industry, so chance alone never ruins a country.

## What it does

An event has a *force*, the part of the province that is hit hard. Deaths depend on force, hazard,
income a head and protection. Each blow also leaves lasting [devastation](provinces.md#devastation). The rest builds up and heals slowly:

- people: the dead leave the [population](population-design.md) at the end of the month, by province and
  age. Homeless people return over months, sooner with relief. Each month one in fifty of those still
  without a home gives up and moves to a large, near and unharmed province of the same country. Lost homes also count
  among the reasons to go abroad, which is the only way out of a country with one province;
- cities: ruins that take months or years to clear; roads and power lines that must be rebuilt;
- output: part of the province's industry stands still until it is repaired;
- harvest: a drought lowers what the country's farms bring in. Stores, imports, money and grain from
  countries that answer an appeal fill the gap. Where they do not, people die of hunger, the youngest and the oldest first,
  and the drought's record carries its part of them;
- drought also leaves reservoirs low, so hydropower delivers less;
- the public purse pays for relief and repair; the government is judged by its answer.

One function per system in `shocks/harm.rs` does the damage, so that other systems can take over their part.

## Preparing

Six kinds of protection, each set to a level from none to high. The page shows for each what it prevents, and for
every level the price at once and a year. Money is due at once and every year;
the protection itself grows over years and decays slowly when it is cut.

| Protection | Helps against | Time to build |
|---|---|---|
| Building rules | Earthquakes, storms | 15 years |
| Warning systems | Storms, tsunamis, heat, volcanoes | 3 years |
| Dykes and drainage | Floods, storm surges, tsunamis | 8 years |
| Food stores and irrigation | Droughts; stores are used up and refilled | 4 years |
| Disaster service | All, and repair | 4 years |
| Epidemic control | Finds outbreaks early, traces contacts | 4 years |

A state that is corrupt or cannot reach its regions gets only part of what it pays for; this is the
state capacity of the constitution. Countries open with protection by income and
risk. Computer-run governments buy more after a disaster if they can afford it, and cut it when bills
stay unpaid.

## Answering

**Every serious disaster is the player's decision.** Nothing is answered or paid for automatically. A
disaster of the third size or more is news and puts a paper on the desk, with 30 days to answer. How it
arrives depends on whether it is exceptional *for the country*:

- **Exceptional: the clock stops.** At least two dead for each million people, 0.6% of a year's output, or
  16% of the harvest. In a country of up to sixty million people that is nearly every one of them; in India
  or China it takes about two thousand dead. At most two such cards come within 365 days, counting disasters
  and first patients of an epidemic. A catastrophe, the highest size, and full hospitals always stop the
  clock, and count.
- **Ordinary: the paper waits** in the [tray](statecraft.md#your-desk). No window opens and the clock runs
  on. It stands under "What now?", leads the alert of the tray and is on the page of disasters. Exceptional
  ones and first patients beyond the two cards wait as well. A drought that gets worse while its paper waits
  becomes urgent.

Cards of nature are counted apart from [stories](stories.md#pace) and do not push them back. Computer-run
governments answer theirs themselves.

**Each answer has its own effects,** in the provinces that were hit and nowhere else:

| Answer | Price | Repairs there | Deaths afterwards | Trust |
|---|---|---|---|---|
| Leave it to the provinces | None | Slow to fair: roads and power, income and honest officials decide | 12 to 28% more | Falls, less where the province copes |
| Full national relief | About 12% of the damage | Fastest, less where officials do not deliver | 4% more | Rises |
| Ask other countries for help | About 8% of the damage, 1 prestige | Fast, faster with every helper | 4% more | Rises a little |
| Play the damage down | About 2% of the damage | Slow | 35% more | None now, a large loss if it comes out |
| Do nothing | None | Slowest | 35% more | Falls twice as far |

Letting the 30 days pass is the same as doing nothing, for an epidemic too: its rules stay as they are. Where nobody came, the mood of the province falls
while the damage lasts, and people without a home leave sooner. Playing it down is offered only where the
press is not free. Asking brings money from governments that think well of the country, and from rich ones.
When another country is hit, the player can send help, which its government remembers.

**Why India and China have so many.** They do not have more disasters than others: in thirty years of nature
alone (seed 7) India has 259 recorded ones, the United States 212, Japan 355. But a province there holds
tens of millions of people, so the same flood kills more, and a fixed number of dead made more than a third
of theirs *serious*. For comparison, the [UN
counts](https://www.undrr.org/publication/human-cost-disasters-overview-last-20-years-2000-2019) 321
disaster events in India, 577 in China and 467 in the United States for 2000 to 2019, by a broader
definition.

## Epidemics

An outbreak starts by chance, more often where many people live in villages, incomes are low and the
climate is warm, or after a large disaster in a poor place. Its contagiousness, severity and way of spreading
come from the campaign seed. Each week it spreads inside provinces, through towns to other provinces,
and abroad along borders, travel and migration. Most die out in their region. A pandemic needs a
contagious disease that nobody caught in time.

Early discovery and contact tracing stop small outbreaks. Later there are advice, restrictions and
lockdowns, which slow the disease and cost income and patience. Reporting an outbreak openly alerts
others but costs some trade while it lasts; hiding it lets it spread unnoticed. Research produces
a vaccine after one to three years, sooner with modern medicine and when countries share results.
Organisations can take *Common health service* into their charter: members warn each other and share
vaccines. Diseases are nature's work only; there are no biological weapons in this system.

## Climate

Emissions follow the size of the economy, the demand for power and the way electricity is made. They warm the world by about two
tenths of a degree in ten years at the level of 2000. Warmth makes heat, drought, fire, floods and
strong storms more frequent, and earthquakes no different. Carbon policy
has levels from none to strict; it costs income and the goodwill of business and lowers emissions over
years. Organisations can adopt a *Climate treaty*, which binds members to at least the first level.
One country alone changes little.

Computer-run governments have no date for this. They weigh the harm that weather did at home in the last three
years, the warmth so far, income, people who march for clean air, the example of trading partners and close
allies, and the coal, oil and gas they live from; every step makes the next one harder. A government that
loses the will gives a step up. The same view decides who proposes and who accepts a climate treaty, and bad
weather makes a movement for clean air more likely. The player sees these reasons for the own country.

## On the screen

Provinces, **Disasters** shows what happened, what still waits for a decision, the six kinds of protection, epidemics and rules, climate
policy, large disasters abroad and the risks of the own provinces. The map modes **Natural hazards**
and **Epidemics** colour every province. Exceptional events at home bring a card; the rest stay in the
chronicle, and foreign ones reach the news only when thousands die or the damage is very large.

## How often

`crates/sim-core/src/strategy/shocks/tests.rs` plays thirty years with three seeds in the world of 174
countries and checks the result: 15 to 45 damaging earthquakes a year, 90 to 220 floods and 30 to 90
storms, most of them small, one to five disasters a year with over a thousand dead, and no country that
loses one in twenty of its people. Large disasters of two campaigns hardly ever share day, kind and place.
Protection changes the damage and never whether, when or where something strikes.

Six seeds of thirty years gave about 25 earthquakes, 160 floods and 50 storms a year, and three to four disasters a
year with over a thousand dead.

Epidemics alone, with governments that set rules, in 40 campaigns of thirty years: 51 killed over a million people
(one in about 24 years), 8 over ten million (one in about 150 years) and none over fifty million. The same diseases
without any rules killed 587 million people instead of 321 million. `epidemics_of_many_campaigns` prints the list, and
`governments_lower_the_deaths_of_a_pandemic` checks that rules save lives.

## Limits

- Earthquake risk rests on the catalogue of 1950 to 1999. Regions whose great earthquakes came earlier, such as Gansu
  and Shaanxi, count as quieter than their longer history shows.
- Hazards are averages of large cells; rivers, faults and slopes inside a province are not known.
- In campaigns begun before every country became a full nation, the smaller states have fixed protection by income and
  stability, and their hunger is estimated.

The code is in `crates/sim-core/src/strategy/shocks/`.
