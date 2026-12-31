# Deeper economy, technologies and focus trees: vision and plan

**Proposal of 28 December 2026.** Lines that begin with *Status* say which parts are built; the rest is not. It says where goods, buildings, technologies and
focus trees should go, and in what order. What exists today is described in [the economy in play](economy.md),
[economy design](economy-design.md), [industry and research](industry-and-research.md) and [focus trees](focus-trees.md).

All names, numbers of entries and paths here are original design proposals, not facts about the world or about other
games. Statements about today's game were counted in the code and data on the date above. Figures marked ‡ are estimates.

- [Vision](#vision)
- [Where the game stands](#where-the-game-stands)
- [Part 1: goods and buildings](#part-1-goods-and-buildings)
- [Part 2: technologies](#part-2-technologies)
- [Part 3: focus trees](#part-3-focus-trees)
- [How the parts work together](#how-the-parts-work-together)
- [Technical plan](#technical-plan)
- [Order of work](#order-of-work)
- [Decisions to make](#decisions-to-make)
- [Risks](#risks)

## Vision

**A country is what it can make, what it must buy, and what it wants to become.**

- **The economy** says what a country can make and whom it depends on.
- **Technology** changes what can be made at all.
- **The focus tree** is the national argument about what to do with both.

Today the three mostly meet as percentages. They should meet as things: a mine, a chip plant, a supplier who may say no.

What that should feel like:

- **China** assembles the world's phones but buys the chips. It can stay the workshop, court foreign plants for their
  know-how, or spend decades on chip tools of its own. A rival can close the door at any point.
- **DR Congo** has cobalt that nobody much wants in 2000. If batteries take off, everybody does. It can sell ore, demand
  refineries, or lose the mines to an armed movement.
- **Germany** has a strong car industry built around engines. Electric cars need batteries it does not make. Moving early
  costs jobs in engine works, moving late costs the market.
- **Jamaica** will never make chips. Its game is tourism, bauxite, debt and people who leave, and that is a full game.

### Rules for everything on this page

1. **An entry must create a choice, a shortage or a dependency.** If a good, technology or focus only makes a list longer, leave it out.
2. **Depth in the simulation, calm on the screen.** A player who ignores details must do reasonably well. Officials and investors run what nobody touches.
3. **Nothing after 1 January 2000 is scripted.** Batteries or smartphones arrive because somebody researched, built and sold them.
4. **Computer governments play by the same rules** and must be able to use every new part.
5. **Every country is worth playing**, not only the eight with the largest trees.

## Where the game stands

| | Today | What is missing |
|---|---|---|
| Goods | 61, in 14 groups for diplomacy | The middle of the chain. Cars are made from steel, engines, glass and chips, without batteries. "Other metals" holds everything from nickel to rare earths. All chips are one good |
| Buildings | 74 kinds with 269 methods | Works for parts and refined materials, data centres, hotels, banks, solar farms |
| Technologies | 131 in 11 branches and 6 eras | 107 only change numbers, though some are steps towards a great project. 23 open one or more of 26 building methods, none in the eras from 2024 on. One adds a research team |
| Choices in research | 9 pairs that exclude each other | More real forks, and something that makes countries differ |
| Own focus trees | 36, each of 49 to 58 focuses | 12 focuses are shared by all, in the same place. Only 1 to 3 missions in a tree |
| Shared focus tree | 1 for 138 countries, with 8 situations | Beyond one chapter of five focuses, three goals and an opening burden, all 138 play the same |
| Link between them | A focus can give a factory from the 14 groups or a technology | A focus cannot name one of the 61 goods, a building method or a place |

The base is good. Goods already flow through markets, manufactured goods already go into other manufactured goods, and
technologies already open methods. The plan extends this; it replaces no system.

### Targets

| | Today | Target |
|---|---:|---:|
| Goods | 61 | 112 |
| Kinds of building | 74 | about 128 |
| Technologies | 131 | about 206 |
| Technologies that only change numbers | 107 | at most 40 |
| Either-or pairs in research | 9 | about 24 |
| Focuses in the tree of a great power | 50 to 55 | 120 to 150 |
| Modules for the 138 shared countries | 8 chapters | 42 modules |

Targets are ceilings, not quotas. If a wave of goods does not make the game better, the next one waits.

## Part 1: goods and buildings

### The shape of a chain

Every chain should have up to five steps, so that a country can be strong at one and weak at the next:

`raw material → refined material → component → machine → product or service`

Three chains as examples:

| Chain | Raw | Refined | Component | Product | Who holds whom |
|---|---|---|---|---|---|
| Electric cars | Lithium, cobalt, nickel, rare earths | Battery materials, magnets | Batteries, vehicle parts, chips | Electric cars | Ore is in a few countries, refining can end up in one |
| Phones | Copper ore, rare earths | Silicon, fine chemicals | Advanced chips, displays, electronic parts, batteries | Phones | Few can make advanced chips, and fewer the machines for them |
| Airliners | Bauxite, alloy metals | Aluminium, composites, special steel | Aircraft parts, instruments | Aircraft | Parts come from many countries, so a sanction hurts both sides |

**Loops are wanted.** Chip equipment needs instruments and advanced chips. Machinery needs machinery. A country that falls
out of such a loop cannot easily get back in.

### The 51 new goods

They come in five waves. Each wave is a complete chain that can be played and judged by itself.

**Wave A: chips, batteries and electric cars (15)**

| Good | Step | Replaces or splits | Why it is a decision |
|---|---|---|---|
| Lithium | raw | Other metals | Hardly wanted in 2000; the owner may get rich late |
| Cobalt | raw | Other metals | Concentrated in one troubled region |
| Nickel | raw | Other metals | Needed by steel and by batteries |
| Rare earths | raw | Other metals | Cheap, dirty and easy to cut off |
| Silicon | refined | Chemicals | Shared by chips and solar panels |
| Battery materials | refined | new | Refining can be a stronger grip than mining |
| Magnets | refined | Electrical equipment | Motors, wind turbines, missiles |
| Batteries | component | Electrical equipment | Cars, phones and grids compete for them |
| Advanced chips | component | Semiconductors | Few makers; the usual target of controls |
| Displays | component | Electronics | Large plants, thin profits |
| Electronic parts | component | Electrical equipment | The entry step for poor countries |
| Vehicle parts | component | Engines and parts | Feeds car plants abroad; ties neighbours together |
| Chip equipment | machine | Machinery | The narrowest gate in the economy |
| Phones | product | Electronics | Grow from a luxury to a need |
| Electric cars | product | Cars | Compete with cars for the same buyers |

**Wave B: basic industry (10)**

| Good | Step | Replaces or splits | Why it is a decision |
|---|---|---|---|
| Oilseeds | raw | Grain | Feed, cooking oil and fuel from the same field; forest or soy |
| Copper ore | raw | Copper | Sell ore or smelt it at home |
| Zinc, lead and tin | raw | Other metals | Steel coating, solder, old batteries |
| Precious metals | raw | Other metals | Catalysts and jewellery; a few sellers |
| Lumber | refined | Timber | Export logs or boards |
| Textiles | refined | Clothes | Cloth and sewing move to different countries |
| Petrochemicals | refined | Chemicals, plastics | What an oil state can make besides fuel |
| Fine chemicals | refined | Chemicals | Small volumes that stop chip and medicine works |
| Special steel | refined | Steel | Turbines, tools, arms |
| Metal products | component | Steel | The first step up for a steel country |

**Wave C: machines and energy (11)**

| Good | Step | Replaces or splits | Why it is a decision |
|---|---|---|---|
| Composites | refined | Plastics | Aircraft, wind blades, missiles |
| Nuclear fuel | refined | Uranium | Enrich at home, or trust a supplier; touches arms control |
| Hydrogen | refined | new | Late, costly, cleans steel and fertiliser |
| Instruments | component | Machinery | Sensors and optics for nearly every advanced chain |
| Turbines | component | Electrical equipment, machinery | Power stations wait for them |
| Industrial robots | machine | Machinery | Replace workers where they are scarce |
| Farm machinery | machine | Machinery | Frees people from the land, ready or not |
| Heavy machinery | machine | Machinery | Limits how fast a country can dig and build |
| Solar panels | product | Electrical equipment | Cheap power or home makers, seldom both |
| Lorries and buses | product | Cars | Transport depends on them |
| Rolling stock | product | Engines, steel | Railways, metros, high-speed lines |

**Wave D: medicine, aerospace and arms (8)**

| Good | Step | Replaces or splits | Why it is a decision |
|---|---|---|---|
| Drug ingredients | refined | Medicines | Nobody notices the supplier until an epidemic |
| Biologics and vaccines | product | Medicines | Few plants; who gets the first doses? |
| Medical devices | machine | Electrical equipment, medicines | Hospitals need them, few make them |
| Aircraft parts | component | Aircraft, engines | A seat in somebody else's airliner |
| Military electronics | component | Electrical equipment | Decides how good all other arms are |
| Drones | product | Aircraft | Cheap, fast to copy, used up in war |
| Satellites | product | Electrical equipment | Wanted by armies, telephones and farmers |
| Launch vehicles | product | Missiles | The way into space; shares its works with missiles |

**Wave E: services and the digital economy (7)**

| Good | Step | Replaces or splits | Why it is a decision |
|---|---|---|---|
| Finance | service, traded | Business services | A financial centre earns much and brings crises home |
| Engineering and design | service, traded | Business services | Owning the design pays more than building it |
| IT services | service, traded | Software, business services | Export work without exporting people |
| Tourism | service, traded | Shops and restaurants | Lives from peace, airports and good weather |
| Film and media | service, traded | Software and media | Money and influence abroad |
| Network equipment | component | Electronics | Who builds the network can listen in |
| Computing capacity | service, traded | new | Data centres that eat power and chips |

"Other metals" stays as **alloy metals** (manganese, chromium, tungsten, titanium and similar). A good that nobody can make yet, such as electric cars in 2000, stays hidden until the first country
holds the technology.

### New buildings

About 54 new kinds. A new good does not always need one: electric cars are a second line of the existing car
works, so an industry can convert and does not have to be built twice.

| Group | New kinds |
|---|---|
| Land and mines (7) | Oilseed farm; mines for lithium, cobalt, nickel, rare earths, zinc and precious metals |
| Refining and materials (14) | Sawmill, weaving mill, petrochemical plant, fine-chemical works, special steel mill, metal-products works, copper smelter, silicon plant, battery-material refinery, magnet works, composites works, drug-ingredient plant, nuclear-fuel plant, hydrogen plant |
| Components (9) | Advanced chip plant, display plant, electronic-parts works, battery plant, vehicle-parts works, aircraft-parts works, instrument works, network-equipment works, turbine works |
| Machines (8) | Works for robots, farm machinery, heavy machinery, chip equipment, medical devices, rolling stock, lorries, solar panels |
| Products (2) | Phone works, biologics plant |
| Services (6) | Bank quarter, engineering offices, IT campus, resort, film and broadcasting studios, data centre |
| Arms and space (4) | Drone works, military-electronics works, satellite works, launch works |
| Power (4) | Solar farm, geothermal station, grid storage, fusion station |

### New rules around the goods

Only four, because the present loop already does most of the work:

1. **Know-how.** For about 20 demanding buildings (chips, engines, batteries, reactors, biologics) each country has a level
   of experience. It grows with what is really produced, with foreign plants on its soil and with licences, and fades slowly
   without use. It sets how much of the full output a new plant reaches. A technology gives the right to build; know-how makes it good.
2. **Dependency.** For each good the game shows how much comes from abroad and from whom, what stops within weeks if the
   largest seller closes, and who could step in. The sums already exist for sanctions; this puts them on a page and gives them to computer governments.
3. **Substitution with a price.** A few methods avoid a scarce input at a cost: batteries without cobalt, motors without rare
   earths, steel from scrap. High prices make them pay, so a monopoly loses its hold over time.
4. **Strategic goods.** Reserves, export licences and joint embargoes can name a single good instead of one of the 14 groups.

### Keeping it playable

- **Chain view.** Pick a product and see its whole chain as a flow, with the weak link marked. This is the most important new screen.
- **Three levels.** Overview: is something short, too dear or dangerous? Then sectors, then single goods.
- **One order for a chain.** "Build up batteries" proposes the sites, their cost and the supplies still missing, and the player confirms once.
- **Advisers** report at most the three shortages that cost most, with their cause.
- **Defaults** run everything. A test campaign in which the player never opens the economy must stay healthy.

## Part 2: technologies

### What changes

**Every technology must open something**: a good, a building, a method, a unit, an order or a law. Percentages may come on top.
Of today's 131, the 107 that only change numbers are looked at one by one. Most get something to open from the lists in this
plan: Electric Vehicles opens electric cars, Cheap Solar opens solar panels and farms, Cloud Platforms opens data centres.

**From idea to industry.** About 20 flagship technologies pass three stages: *known* (one may build a pilot plant), *proven* (after some
production) and *mature* (cheap, spreads abroad faster). The first country pays most and leads longest. The second pays less.
Being too early is a real mistake one can make.

**Research needs the real economy.** Some steps ask for a condition in the world besides points: a chip plant that runs,
a reactor, enough graduates. A country without industry can study the theory and license the rest.

### The 75 new technologies

The number is the era: 0 = foundations, 1 = 2000, 2 = 2007, 3 = 2015, 4 = 2024, 5 = 2034. These are years from which research has no
premium, not dates on which anything happens. From era 4 on everything is speculative.

| Branch | New technologies | They open, among others |
|---|---|---|
| Industry (10) | Speciality Rolling 0, Carbon Composites 1, Rare-Earth Magnets 1, Machine Vision 2, Collaborative Robots 3, Critical-Metal Recycling 3, Low-Carbon Cement 3, Biochemical Plants 3, Automated Sewing 4, Hydrogen Steelmaking 4 | Special steel, composites, magnets, robots, metals from scrap |
| Transport (8) | Turbofan Engines 1, Hybrid Cars 1, Composite Airframes 2, Delivery Networks 2, Battery Platforms 3, Fast Charging 3, Ride Platforms 3, Ammonia Ships 4 | Aircraft parts, hybrid and electric car lines, charging in cities |
| Computing (11) | Flat-Panel Displays 1, Large Wafers 1, Contract Chipmaking 1, Integrated Chipmaking 1, Smartphones 2, Dense Memory 2, Digital Payments 2, Learning Chips 3, Organic Displays 3, Chip Stacking 4, Home-Grown Chip Tools 4 | Displays, advanced chips, phones, chip equipment without imports |
| Energy (12) | Gas Liquefaction 0, Gas Centrifuges 0, Crystalline Silicon 1, Lithium-Ion Cells 1, Iron-Phosphate Cells 2, High-Nickel Cells 2, Offshore Wind 2, Standard Reactors 2, Long-Distance Power Lines 2, Solid-State Cells 4, Sodium Cells 4, Small Modular Reactors 4 | Batteries with and without cobalt, silicon, nuclear fuel, power from far provinces |
| Farming (5) | Soil-Saving Tillage 1, Hybrid Rice 1, Industrial Feedlots 1, Fish Farming 1, Biofuels 2 | Farm methods; fuel from crops |
| Medicine (6) | Generic Medicines 0, Cell-Culture Biologics 1, Vaccine Plants 1, Rapid Diagnostics 2, Contract Drug Making 2, Robotic Surgery 3 | Drug ingredients, biologics, medical devices |
| Society (5) | Vocational Colleges 1, Outsourced Services 1, Creative Industries 1, Distance Learning 2, Public Data 2 | IT services, film and media, faster know-how |
| Space (5) | Commercial Launch 2, Small Satellites 2, Lunar Landers 4, Debris Removal 4, Direct-to-Phone Links 4 | Satellites and launch vehicles as goods |
| Land forces (5) | Layered Air Defence 2, Modular Armour 2, Loitering Munitions 3, Attack Drones 3, Counter-Drone Guns 3 | Drones, units that use them up, units against them |
| Air and sea (4) | Sensor Fusion 2, Long-Range Strike 2, Air-Independent Submarines 2, Naval Drones 3 | Uses of military electronics |
| Strategic (4) | Export Licensing 1, Supply Mapping 2, Critical Stockpiles 2, Satellite Jamming 3 | Controls on single goods, better dependency reports |

### Forks

Forks are the part players talk about. About 15 more pairs, each with a reason to go either way:

| One way | The other |
|---|---|
| Contract Chipmaking: make for everyone, depend on orders | Integrated Chipmaking: own designs, higher risk |
| High-Nickel Cells: long range, needs nickel and cobalt | Iron-Phosphate Cells: cheaper, safer, heavier |
| Standard Reactors: one type, cheap in series | Small Modular Reactors: late, flexible, sold abroad |
| Hybrid Cars: keeps the engine works alive | Battery Platforms: a clean break |
| Biofuels: farmers win, food gets dearer | Hybrid Rice: more food, fewer farm jobs |
| Attack Drones: many and cheap | Loitering Munitions: fewer and precise |

A fork closes the leading version of the other road, not the whole field. A country that chose wrongly can still buy a licence for the ordinary
method later, at a price.

### National specialities

Each country can hold up to three of twelve specialities, with three steps each: precision engineering, chips, oil and
gas, nuclear, farming, shipbuilding, medicine, aerospace, software and services, finance, arms, clean energy.

They are **earned**, by what a country produces, exports and researches over years, and can be lost again. The opening of
2000 gives each country what its industry of 2000 shows. Nobody is good at something by nature, so Vietnam can become a shipbuilder.
A speciality gives cheaper research in its field and one method or order that others lack.

### What the tree looks like

206 entries do not fit one page. The tree opens on one branch, with links to others as small doors. A second view follows a
product: "what do I still need for electric cars?" lists technologies, buildings and supplies together.

## Part 3: focus trees

### Three tiers

| Tier | Countries | Tree | Written |
|---|---|---|---|
| Great powers | 8: United States, China, Russia, India, Japan, Germany, France, Britain | 120 to 150 focuses, own structure, mission chains, one rule of their own | By hand |
| Regional powers | The other 28 that have a tree today | 50 to 60 focuses, less alike, one mission chain | By hand, revised |
| Everyone else | 138 | About 50 focuses, put together from modules | Modules by hand, combination by rule |

A country can be moved up a tier later without changing anything else. Brazil is the first candidate.

Status: the 28 regional plans have different skeletons and one mission chain each ([mission chains](focus-trees.md#mission-chains)), with named goods and buildings instead of the 14 groups. Know-how waits for wave A. Brazil stays among them for now and moves up first, after the eight.

**Why not 300 focuses?** A focus takes 149 days on average, so a government that never rests finishes about 73 in thirty years.
Forks close part of the tree. With 120 to 150 a player sees roughly half and has a reason to start again.

### What makes a large tree good

- **An opening question** that the first five years answer, and that shapes the rest.
- **Six arcs** of about 20 focuses, each with a fork near its root and an end worth reaching.
- **Mission chains.** Two or three per tree, of four to six missions each, with goals in the world: "sell more batteries than you
  buy", then "supply three allies", then "lead the world". Missing one opens a different next step, not a dead end.
- **One rule of its own**, built on systems the game already has.
- **Crossings between arcs.** A choice in the economy opens or closes something in foreign policy.
- **Answers to the campaign.** Some branches appear only after a lost war, a crash, a revolution or a new union.
- **The 12 shared focuses** stand in different places, go into larger ones or disappear where they do not fit.

### The eight great powers

All paths are authored possibilities. The background is that of 1 January 2000, and no later event is told as a fact.

| Country | Opening question | Six arcs | Its own rule |
|---|---|---|---|
| **United States** | What to do with being on top? | The surplus; the digital economy; old industry and trade; health and cities; alliances or home; forces and space | **Mandate.** Great focuses need votes in Congress and get cheaper after a clear election |
| **China** | How far may the market go? | Coast and interior; state firms and private ones; from workshop to inventor; city, village and one-child rule; the Party; the strait and the wider world | **Five-year plans.** Every five years two or three targets are set for goods, regions or science. Meeting them opens focuses, missing them strengthens the other wing |
| **Russia** | Who owns the country? | Tycoons and the state; oil, gas and pipes; industry after the collapse; centre and regions; Europe, the neighbours and Asia; army and arms | **The commanding heights.** Oil, metals and media are each held by the state, by loyal owners or by free ones, and every arc reads that |
| **India** | One great market or many states? | Software and services; factories and cotton; fields, water and food; faith and equality; the neighbourhood; atom, sea and space | **States.** Large reforms start in willing states and spread if they work |
| **Japan** | How does a rich country end stagnation? | Banks and debt; factories at home or abroad; robots and chips; ageing and newcomers; energy; the peace article and Asia | **The population clock.** Fewer workers each year; many focuses buy time in different ways |
| **Germany** | What is a united Germany for? | Labour and welfare; cars and machines; energy; the east; Europe and the euro; forces and responsibility | **The coalition contract.** Each government picks four focuses that are cheap; the rest cost trust between the partners |
| **France** | Grandeur or reform? | National champions; atom and energy; work and pensions; suburbs and republic; Europe; Africa and the forces | **The street.** Reforms build up pressure; talk, wait or force them through |
| **Britain** | Which way does the island face? | The City and finance; workshops and regions; public services; the four nations; Europe; Washington and the sea | **Two unions.** Closeness to Europe and unity at home are two scales that pull on each other |

### Example: the arc "From workshop to inventor" of China

It shows how focuses, goods and technologies are meant to meet.

1. **Special Zones for Electronics** (focus): a site for electronic parts in two coastal provinces, cheaper terms for foreign plants.
2. **Fork.** *Joint Ventures*: foreign firms must share know-how, and build less eagerly. *Open Assembly*: faster growth, no know-how.
3. **Rare-Earth Policy** (focus): sell cheaply, set a quota, or refine at home into magnets. A quota brings money and starts others looking for their own.
4. **Mission chain "Made Here"**: sell more phones than you buy → make half of your own chips → have an advanced chip plant running → make chip equipment.
5. **Closed Doors** (appears only if a rival controls chip equipment): opens Home-Grown Chip Tools, slow and dear, or a deal at a political price.
6. **End.** Speciality in chips and a place in every phone in the world, or cheap factories with nobody left to staff them.

### Modules for the other 138

A tree is put together from parts, by rules that read the country's data:

| Part | Focuses | Modules |
|---|---:|---|
| Core | 12 | The shared trunk |
| Own goals | 3 | From the country's own table, as today |
| Situation, one | 6 | 8, as today: fighting for existence, oil state, after the plan, rich and calm, island, inland, young, middle income |
| Region, one | 6 | 12: West Africa, Central and Southern Africa, East Africa and the Horn, North Africa, Middle East, Caucasus and Central Asia, Eastern Europe and the Balkans, Western and Northern Europe, South and South-East Asia, Pacific, Central America and Caribbean, South America |
| Economy, two | 12 | 10: oil and gas, mining, plantation crops, grain and cattle, sewing and assembly, electronics assembly, tourism, ports and transit, finance, money from abroad |
| Government, one | 6 | 6: new democracy, old democracy, monarchy, single party, soldiers or one strong leader, state being rebuilt |
| Trouble, one | 6 | 6: after a civil war, a region that wants to leave, debt, epidemic, hostile neighbour, drought and rising sea |
| **Total** | **51** | **42 modules, about 250 focuses** ‡ |

Three examples of what comes out:

- **Chad:** inland, Central and Southern Africa, plantation crops (cotton) and cattle, one strong leader, after a civil war. An oil module may come later in the campaign.
- **Jamaica:** island, Caribbean, tourism and mining, old democracy, debt.
- **Laos:** inland, South-East Asia, plantation crops and mining, single party, debt.

Status: 50 modules and 41 crossings are in the game, among them seven about the people that this plan did not have, chosen from the data of the opening day and exchanged as a country changes. Three of the
examples above came out differently because the game's own trade says so: Jamaica also gets mining, Laos gets forests and sewing, and Chad gets
plantation crops and money from abroad. A country born during a campaign can be given parts from its own data, once the game makes one playable. See [plans made of parts](focus-trees.md#plans-made-of-parts).

Rules for modules:

- **They change with the country.** After a coup the government module is exchanged. New oil brings the oil module. What is
  finished stays finished.
- **They name real things.** Texts use the names of the country's provinces, neighbours and main goods, so a page does not read as if it were written for nobody.
- **New countries get one too.** A state born in the campaign has a sensible tree on its first day.
- **They cross.** If two modules meet, one extra focus can appear: oil and a region that wants to leave gives *Sharing the Oil Money*.

### What focuses must be able to do

Status: everything in this table exists except what rests on know-how and specialities, which wait for the wave of goods and
technologies. [National focus trees](focus-trees.md#for-contributors) lists what is still open.

| New reward | New condition |
|---|---|
| Build a named building in a named kind of province | Makes, sells or imports a share of a good |
| Open or pay for a method | Depends on one seller for more than a share |
| Add know-how, or a step in a speciality | Has a running building of a kind, or a level of know-how |
| Put a licence or reserve on a single good | Holds a speciality |
| Promise foreign investors terms in one industry | A mission in the chain was met or missed |

## How the parts work together

| Moment | Economy | Technology | Focus tree |
|---|---|---|---|
| A mineral becomes precious | Price rises, mines open | A new method needs it | A resource module or branch opens |
| A rival closes a gate | Plants stop, prices jump | Substitutes become worth studying | Branches for self-reliance or for a deal |
| A technology matures | Old works lose money | Others catch up more cheaply | Towns that lose their works ask for an answer |
| An epidemic | Drug ingredients run short | Vaccine research is urgent | A letter: share, sell or keep the doses |

People feel all of it through jobs, pay and prices, which already move opinion, parties and unrest. That loop makes the detail matter,
so each wave should be judged by it.

## Technical plan

### What has to change first

- **A fixed list of goods.** `ECO_GOODS` is a constant, some arrays have that length, and saved prices and orders are lists
  by position. The length should come from the catalogue, and code should find goods by id, so that a wave is mostly data.
- **Older campaigns end with each wave.** This is [decided](#decisions-to-make). A save remembers the version of its
  catalogue. One with another version is refused with a plain message, and never opened with its goods mixed up.
- **Goods that do not exist yet.** Prices, trade and the opening must accept a good with no maker and no buyer.
- **The opening of 2000.** Splitting a good changes trade, employment and output on the first day. The opening solver already works back
  from demand through the chain, so it can carry this, but the check against published GDP must be repeated for all 182 countries after every wave.
- **Trees put together at run time.** Trees are fixed Rust data today; the shared one is built once for each country. Modules that change
  during a campaign need the list of modules in the save.

### Data

- **Trade in goods** comes from the BACI file for 2000 already used by `scripts/build_economy_trade.py`. It is at the
  six-digit level of HS 1992, so many of the new goods should be separable there. Each code has to be checked. Some goods will not be:
  chip equipment, for example, probably has no heading of its own in that version.
- **Mining** can come from the US Geological Survey yearbooks, already a source.
- **Services** are not in BACI. Travel, finance and similar exports need another source, probably the World Bank's series.
- Where nothing is found, the figure is authored and marked so, as today. Most outputs of factories in 2000 are already derived and not published.

### Speed and size

The weekly step grows with buildings and their inputs. Today a year of a whole campaign takes 9 to 13 seconds and
the economy adds 6.6 MB to a save, as recorded in the [population](population-design.md) and [economy](economy-design.md) designs. With nearly twice the goods and buildings, a save might grow by
about 5 MB ‡.

**Limit:** a year may take at most half as long again as before wave A. If a wave breaks that, it is made faster or cut before
the next one starts. Building kinds that a province does not have must cost nothing.

### Tests

- Money and goods still add up; opening output stays within today's distance from published figures.
- Every good has a maker and a buyer once its technology is known. No chain can lock itself for good.
- Every technology opens something or is on a short list of exceptions. Every fork can be reached from both sides.
- Every one of the 138 module trees is complete: no loops, no dead ends, no focus for something the country cannot have.
- Computer governments complete chains: in thirty-year campaigns somebody builds batteries and advanced chips, and not always the same countries.
- A campaign saved with the current goods opens and replays exactly. One with older goods is refused with a clear message.

## Order of work

Each step ends in something that can be played. The next begins when the one before is done, not at a date.

| Step | What | Done when |
|---|---|---|
| **0. Ground** | Goods by id, with a version that saves are checked against; goods that do not exist yet; baseline of a thirty-year campaign; the growth of China and other known faults looked at first | The game plays exactly as before with the new structure, and speed is measured |
| **1. Wave A** | 15 goods for chips, batteries and electric cars; know-how; their technologies; the chain view | A player can take a country from ore to electric cars, be cut off, and find a way out |
| **2. Focus tools** | New rewards and conditions; mission chains; modules that change during a campaign | Existing trees work unchanged and one test tree uses every new part |
| **3. China as the model** | The first large tree, on top of wave A | Two campaigns with different forks feel like different games |
| **4. Modules** | 42 modules for 138 countries | Chad, Jamaica and Laos have clearly different games |
| **5. Wave B** | Basic industry | Poor countries have a believable first step up |
| **6. Technology overhaul** | The remaining new technologies as their goods arrive; old ones that only change numbers; forks; specialities; new tree view | At most 40 technologies only change numbers |
| **7. Waves C and D** | Machines and energy; medicine, aerospace and arms | Wars and epidemics run into real supply limits |
| **8. Great powers** | United States, Russia, India, Germany, Japan, France, Britain, one at a time | Each passes the test that China passed |
| **9. Wave E** | Services and the digital economy | Service countries such as Britain, India and Jamaica live from what they really sell |
| **10. Regional powers** | The 28 trees revised | No tree has the same skeleton as another |

**Why this order.** Goods come before the focuses that name them. China comes early because it touches every new part, so mistakes show in one
tree and not in eight. Modules come before the other great powers because they improve 138 countries at once.

If the work stops after step 4, the game still has a deep chain, one large tree and 138 more varied countries.

### Requirements

The plan adds no requirement. It serves existing ones: supply chains P18-06, tariffs and licences P18-02, foreign investment P18-04,
industrial policy P19-03, tourism and culture P19-07, energy P14-02 and P14-03, technology P32-01 to P32-08, space P34-01 and
P34-02, military procurement P25-03, drones P26-06, vaccines P31-04, and differentiated countries P36-04 and P36-05. Their status changes only when something is built.

## Decisions to make

The first is decided; the others are open, with a recommendation.

| | Question | Recommendation |
|---|---|---|
| 1 | Must campaigns begun before a wave go on working? | **Decided on 28 December 2026: no.** They may break. The game says so instead of failing |
| 2 | Eight great powers, or others? | These eight. Brazil next, then Iran, Turkey and Saudi Arabia |
| 3 | How much detail must a player handle? | None by default. Every new part has an official who does it acceptably |
| 4 | Are goods after 2025 wanted? | Few, marked as speculative, and possible to switch off (P32-07) |
| 5 | Should the 14 groups of goods stay? | Yes, for treaties and stories. Licences, reserves and focuses may also name a single good |

## Risks

| Risk | Answer |
|---|---|
| **More goods hide problems of growth.** China grows by about 4% a year in tests where it really grew by 10.6% | Look at it in step 0. Know-how from foreign plants may help, but that is a guess to be tested |
| **It becomes work instead of play** | Chain view and officials arrive with wave A, not at the end |
| **Everything stops because one good is short** | Small missing inputs already do little harm; substitutes and gradual closures do the rest |
| **Computer governments cannot cope** | Each wave counts as finished only when they build its chains |
| **Large trees are long but dull** | One tree first, judged in play; a focus that decides nothing is cut |
| **Module trees read like forms** | Real names of places and goods, crossings between modules, and reading ten finished trees aloud |
| **Data for 2000 is missing** | Mark as authored; never present an estimate as a source |
