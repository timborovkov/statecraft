# The world of 1 January 2000

The [grand-strategy campaign](grand-strategy.md) starts on 1 January 2000 and leaves everything after
that day open. Names, flags, terms of office and events follow what was true or already decided then.
What came later may happen in a campaign, but only through its own causes. A test compares the map, the
searches and the events with a list of later names.

## Events with a day

Three events have a day of their own, because each was on the calendar before the campaign began:

| Event | Agreed before 2000 | Condition in play |
|---|---|---|
| Millennium Summit, 6 September 2000 | [General Assembly resolution 53/239](https://digitallibrary.un.org/record/274342), 8 June 1999 | None |
| Euro notes and coins, 1 January 2002 | [Regulation (EC) No 974/98](https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:31998R0974), article 10, 3 May 1998 | The shared currency still exists |
| Olympic Games in Athens, August 2004 | [Chosen in September 1997](https://en.wikipedia.org/wiki/Bids_for_the_2004_Summer_Olympics) | Greece is independent |

Four other dated events of the published content pack are taken out while it is read: `dotcom`,
`september`, `epidemic` and `tsunami`. The file itself does not change, and a save made before the
correction still opens. The pack also named the Republican candidate chosen during 2000 as leader of his
party; the campaign now opens with the [Speaker of the House](https://en.wikipedia.org/wiki/Dennis_Hastert).

## First situations

Every playable country opens with a problem of its own: a decision card that waits on 1 January 2000. What
the card says about the country is sourced. The answers, their prices, their effects and the second card are
invented, as in every [story](stories.md#first-situations).

`data/first-situations-2000.json` holds one row for each of the 175 countries: the story it opens with, the
scene the card begins with and the sentence that greets the player. Most scenes rest on the row of the same
country in the [world table](world-countries.md), with its political sources and its statistics for 2000.
Where a scene says more than that row, or the country has none, the row names its own pages under
`sources`. The greeting sums up the scene and adds colour, such as an impatient minister; only the scene is
a statement about the real country. The statistics are those of the year 2000, so a scene that speaks of
rising prices or of people without work uses the figure of the year that begins.

Thirty-six countries open with a card written for them alone: those with a national plan of their own. Such a
card says more than its scene. This table gives the sources of the main facts in the rest of the first card;
what ministers, officials and visitors ask for on the card is invented:

| Country | What the first card says | Source |
|---|---|---|
| United Kingdom | Flu had spread through every region since early December, hospitals did little planned surgery to keep beds free, and intensive care was under strain | [House of Commons, 10 January 2000](https://api.parliament.uk/historic-hansard/commons/2000/jan/10/influenza) |
| United Kingdom | The government had promised to shorten waiting lists by 100,000 | [Written answer, 9 February 2000](https://api.parliament.uk/historic-hansard/written-answers/2000/feb/09/waiting-lists) and [House of Lords, 17 January 2000](https://api.parliament.uk/historic-hansard/lords/2000/jan/17/nhs-waiting-lists) |
| United Kingdom | It spent a smaller share of its income on health than most neighbours: about 6.8% in total, against an average of 8.0% for the rest of the European Union in 1998 | [House of Lords, 2 February 2000](https://api.parliament.uk/historic-hansard/lords/2000/feb/02/national-health-service), a figure given in a speech, and [written answer, 8 January 2002](https://api.parliament.uk/historic-hansard/written-answers/2002/jan/08/european-health-services), from OECD data |
| Germany | Children who also hold the passport of their parents had to choose one of the two between the ages of 18 and 23 | [Federal Foreign Office](https://www.auswaertiges-amt.de/en/newsroom/buergerservice/faq/-/606854) |
| Brazil | A bill on responsible budgets for all levels of government lay before Congress, and became law on 4 May 2000 | [Brookings](https://www.brookings.edu/research/brazils-fiscal-responsibility-law-and-the-quality-of-audit-institutions/) |
| Cuba | In November 1999 a boy who had left with a boat was rescued from the sea off Florida, and his father in Cuba wanted him back | [Elián González](https://en.wikipedia.org/wiki/Eli%C3%A1n_Gonz%C3%A1lez) |
| Mexico | The strike at the national university began in April 1999, against higher fees | [1999 UNAM strike](https://en.wikipedia.org/wiki/1999_UNAM_strike) |
| Netherlands | The government had sent the bill to open marriage to parliament on 8 July 1999; it was the first country to pass one | [Leiden University](https://scholarlypublications.universiteitleiden.nl/access/item%3A2883122/view) and [Same-sex marriage in the Netherlands](https://en.wikipedia.org/wiki/Same-sex_marriage_in_the_Netherlands) |
| Spain | The ceasefire lasted about 14 months and ended on 3 December 1999 | [NBC News](https://www.nbcnews.com/news/amp/wbna4505019) |
| South Korea | The meeting of June 2000 was the first between the leaders of the two countries | [2000 inter-Korean summit](https://en.wikipedia.org/wiki/2000_inter-Korean_summit) |
| Pakistan | The largest debtors of the state banks had until 16 November 1999 to pay, and most had not | [The Christian Science Monitor, 17 November 1999](https://www.csmonitor.com/1999/1117/p1s3.html) |
| South Africa | A member of parliament spoke in September 1999 of bribes in the arms contracts | [Corruption Watch](https://www.corruptionwatch.org.za/original-arms-deal-whistleblower-testifies/) |
| Finland | The new constitution took effect on 1 March 2000 and reduced what the president decides alone | [Constitution of Finland](https://en.wikipedia.org/wiki/Constitution_of_Finland) |
| Ukraine | Wages and pensions were in arrears, and part of the trade in electricity was barter | [CASE Ukraine](https://case-ukraine.com.ua/content/uploads/2020/09/Monetizing-a-barterized-economy.pdf) |
| Argentina | Public workers who were owed months of pay occupied a bridge in Corrientes in December 1999, the police cleared it, and the national government took over the province | [Refworld](https://webarchive.archive.unhcr.org/20230606195725oe_/https://www.refworld.org/docid/3ae6aa660.html) and [General Belgrano Bridge](https://en.wikipedia.org/wiki/General_Belgrano_Bridge) |
| Ethiopia | The rains of 1999 had failed in the south-east, and herds were dying | [International Committee of the Red Cross](https://www.icrc.org/en/doc/resources/documents/update/57jqc4.htm) |
| Kazakhstan | Two Proton rockets crashed after launches from Baikonur in July and October 1999, Protons stayed barred, and Russia paid the rent of 1999 half in kind | [Radio Free Europe](https://www.rferl.org/a/1092690.html), [Jamestown](https://jamestown.org/?p=46817) |
| Myanmar | The International Labour Organization had found widespread forced labour in 1998, and in 2000 it used its strongest measure for the first time | [International Labour Organization](https://www.ilo.org/resource/news/international-labour-conference-adopts-resolution-targeting-forced-labour) |
| Vietnam | The trade agreement with the United States was agreed in principle in July 1999, and disputes in the leadership delayed it for a year | [Congressional Research Service](https://www.everycrsreport.com/reports/RL30416.html) |

The British debate of 10 January looks back on the weeks before it. The card describes the first day in the
same words, without its figures, because those are from the days after.

## Elections

Opening dates are those fixed, or the latest ones allowed, by the law in force on 1 January 2000.
A government may still go to the polls early.

| Country | Vote | Why this day |
|---|---|---|
| United Kingdom | House of Commons, 30 May 2002 | Five years ([Parliament Act 1911](https://www.legislation.gov.uk/ukpga/Geo5/1-2/13/enacted)) from the first sitting on 7 May 1997, and 17 working days |
| France | Presidency, 5 May 2002, then every seven years | Seven-year term until the [referendum of September 2000](https://en.wikipedia.org/wiki/2000_French_constitutional_referendum); the focus "The Five-Year Mandate" shortens it in play |
| France | National Assembly, 24 March 2002 | Powers ended on the first Tuesday of April; a [law of 15 May 2001](https://www.legifrance.gouv.fr/loda/id/JORFTEXT000000404920) moved that to June |
| India | Lok Sabha, 3 October 2004 | Five years from the first sitting in October 1999 |
| Japan | House of Representatives, 15 October 2000 | Four years from the [election of 20 October 1996](https://en.wikipedia.org/wiki/1996_Japanese_general_election) |
| South Africa | Parliament, 2 June 2004 | Five years from the [election of 2 June 1999](https://en.wikipedia.org/wiki/1999_South_African_general_election) |
| China | Party congress, September 2002 | Five years from the [congress of September 1997](https://en.wikipedia.org/wiki/15th_National_Congress_of_the_Chinese_Communist_Party) |
| Cuba | National Assembly, 11 January 2003 | Five years from the [election of 11 January 1998](https://en.wikipedia.org/wiki/1998_Cuban_parliamentary_election) |
| Pakistan | None | The army suspended the assemblies in [October 1999](https://en.wikipedia.org/wiki/1999_Pakistani_coup_d%27%C3%A9tat) and named no day |

## Terms of office

`data/terms-2000.json` holds the day on which each leader of the opening took office: 174 dates, one for
every playable country with a government. Somalia had no central government and has none. The rules count
from the first day of the campaign and do not use these dates; the government window shows them for as
long as the leader of the opening is in office. 103 come from the World Factbook 2000, 67 from Wikidata
and 4 from Wikipedia. Where two sources differ by days, the day of taking office is used and not that of
the election. An earlier term counts only if it ran on into this one.

## Organisations

The Organisation of African Unity can become the African Union: its members had already asked for one in
the [Sirte Declaration of 9 September 1999](https://en.wikipedia.org/wiki/Sirte_Declaration). It needs a
cohesion of 36 or more. The Shanghai Five can widen their work when their two largest members get on well, and the
neighbour that thinks best of both asks to join. Three or more large states outside the military alliances
that are on good terms can found a forum. Names, odds and conditions are authored, no year is a condition
beyond the first, and the player is never signed up without asking.

## The map

`crates/desktop/src/names_2000.rs` holds one list of corrections to the modern reference atlas. It is
applied while the atlas is read, so labels, search, tooltips, the inspector and lists of towns agree. A
search for a later name still finds the place.

- **Countries:** Macedonia, Swaziland, Cape Verde and Yugoslavia. Southern Sudan is part of Sudan;
  Montenegro and Kosovo are part of Yugoslavia, Kosovo and East Timor under United Nations
  administration; Curaçao and Sint Maarten belong to the Netherlands Antilles; Saint-Barthélemy and
  Saint-Martin to Guadeloupe.
- **Capitals:** Yangon and Koror. [Naypyidaw](https://en.wikipedia.org/wiki/Naypyidaw) and the planned
  city of Amaravati in Andhra Pradesh are not drawn.
- **Towns:** thirty carry their name of 2000, among them Calcutta, Bangalore, Dnipropetrovsk, Astana,
  Semipalatinsk, Chittagong, Pietersburg and Nelspruit.
- **Divisions:** thirteen have the name or kind of 2000, such as Northern Province, Pondicherry and
  Newfoundland; Sevastopol is a city with special status in Ukraine. Eighteen that were cut out later,
  such as Jharkhand, are shown as part of the division they belonged to.
- **Disputed lines:** Yugoslavia stands where the reference has Serbia. The Lebanese claim to the Shebaa
  farms is left out: the earliest statement found is of May 2000.

Sources: Wikipedia's lists of renamed places in
[India](https://en.wikipedia.org/wiki/Renaming_of_cities_in_India),
[South Africa](https://en.wikipedia.org/wiki/List_of_renamed_places_in_South_Africa),
[Kazakhstan](https://en.wikipedia.org/wiki/List_of_renamed_cities_in_Kazakhstan) and
[Ukraine](https://en.wikipedia.org/wiki/List_of_Ukrainian_place_names_affected_by_derussification), and
the articles on [Şirvan](https://en.wikipedia.org/wiki/%C5%9Eirvan,_Azerbaijan),
[Naujaat](https://en.wikipedia.org/wiki/Naujaat),
[Whanganui](https://en.wikipedia.org/wiki/Whanganui) and
[Banqiao](https://en.wikipedia.org/wiki/Banqiao_District).

## Flags

`scripts/draw_flags_of_2000.py` draws the flags of [DR Congo](https://en.wikipedia.org/wiki/Flag_of_the_Democratic_Republic_of_the_Congo)
(1997 to 2006), the [Comoros](https://en.wikipedia.org/wiki/Flag_of_the_Comoros) (1996 to 2001) and
[Lesotho](https://en.wikipedia.org/wiki/Flag_of_Lesotho) (1987 to 2006), and the words on the flag of
[Iraq](https://en.wikipedia.org/wiki/Flag_of_Iraq) (1991 to 2004). They are simplified drawings. The rest
were compared with the [list of national flags](https://en.wikipedia.org/wiki/List_of_national_flags_of_sovereign_states).

## Limits

- The outlines of countries and divisions are modern. Small border changes since 2000 are not undone.
- A division that was cut out of several older ones, such as Olbia-Tempio in Sardinia, is shown with the
  one that gave most of its land.
- Rason in North Korea keeps its modern name, because the date of the change could not be verified.
- Later shades and small changes of drawing on flags are not undone.
- The focus trees look decades ahead. Later focuses open after a number of finished ones, which is
  authored pacing. Those that answer an event or a crisis now ask for its cause.
