//! What set a story off: who is angry or pressing for an answer, about what, and since when.
//!
//! The simulated world knows moods and prices, but not why cracked rails become a matter for
//! the cabinet. Each story says that here in one sentence, which has to hold on any day of
//! any campaign: it refers to history before 2000 or to the story's own events.

pub(super) const SINCE: [(&str, &str); 193] = [
    (
        "gbr_rail",
        "British Rail was broken up and sold between 1994 and 1997, and passengers have been angry ever since that nobody answers for the track.",
    ),
    (
        "gbr_pound",
        "The Treasury's five tests date from October 1997, and employers have pressed for a verdict since.",
    ),
    (
        "gbr_north_sea",
        "British oil output has fallen since its peak in 1999, and offshore workers in Aberdeen fear for their jobs.",
    ),
    (
        "gbr_union",
        "The Scottish Parliament opened in 1999 with little power over taxes, and nationalists have complained of that since.",
    ),
    (
        "gbr_ward",
        "Waiting lists grew through the lean budgets of the 1990s, and patients and nurses have been angry since.",
    ),
    (
        "fra_hours",
        "The first law on the shorter week was passed in June 1998, and employers have protested against it since.",
    ),
    (
        "fra_ring_road",
        "The estates have seen riots since 1981, when cars burned near Lyon, and their young people are angry that they find no work.",
    ),
    (
        "fra_reactors",
        "Most of the reactors were ordered after the oil shock of 1973, and opponents of nuclear power want none of them replaced.",
    ),
    (
        "fra_africa",
        "French troops have stayed in West Africa since its states became independent in 1960, and critics there are angry that they protect unpopular rulers.",
    ),
    (
        "fra_sixty",
        "The right to retire at sixty dates from 1982, and the unions have defended it against every change since.",
    ),
    (
        "deu_east",
        "Unification came on 3 October 1990, and many easterners have felt forgotten since their factories closed.",
    ),
    (
        "deu_queue",
        "Unemployment has been high since the factories of the east closed after 1990, and people without work are angry at an office that cannot place them.",
    ),
    (
        "deu_valve",
        "The route has been studied since 1997, and Poland and Ukraine fear losing the fees they earn from the existing pipelines.",
    ),
    (
        "deu_switch",
        "Campaigners have demanded an end to nuclear power since the Chernobyl disaster of 1986, and they are losing patience.",
    ),
    (
        "deu_cradle",
        "Deaths have exceeded births in every year since 1972, and employers already complain that they cannot find apprentices.",
    ),
    (
        "rus_tycoons",
        "The largest deals were made at the auctions of 1995, and Russians who lost their savings in the same decade have been angry about them since.",
    ),
    (
        "rus_mountains",
        "Russian troops went back into Chechnya in 1999, and soldiers' families have been angry since about losses that the army does not admit.",
    ),
    (
        "rus_transit",
        "The price has been in dispute since the Soviet Union broke up in 1991, and the gas company is angry about unpaid bills.",
    ),
    (
        "rus_villages",
        "Deaths have exceeded births since 1992, and those who stayed in the villages are angry that clinics and schools have closed.",
    ),
    (
        "rus_fleet",
        "The lease was signed in 1997 for twenty years, and Ukrainian politicians have asked since then when the fleet will leave.",
    ),
    (
        "rus_curse",
        "The state defaulted in August 1998, when oil was cheap, and pensioners and soldiers who went unpaid then want their share now.",
    ),
    (
        "usa_surplus",
        "The budget went into surplus in 1998, for the first time since 1969, and both parties have quarrelled over the money since.",
    ),
    (
        "usa_gasoline",
        "Petrol cost about a dollar a gallon in early 1999, and drivers who got used to that price are angry.",
    ),
    (
        "usa_mill",
        "Cheap steel has poured in since the Asian crisis of 1997, and the steelworkers' union is angry that Washington lets it.",
    ),
    (
        "usa_envelope",
        "The last attempt at a general reform failed in 1994, and families with unpaid hospital bills have been angry since.",
    ),
    (
        "usa_mirror",
        "The companies have grown since the web opened to business in the 1990s, and small firms are angry that they now depend on them.",
    ),
    (
        "bra_land",
        "The landless movement has occupied estates since 1984, and its members are still angry about the nineteen people killed by police in 1996.",
    ),
    (
        "bra_forest",
        "Clearing reached a record in 1995, and the peoples of the forest have been angry since that the limits set after it are ignored.",
    ),
    (
        "bra_rain",
        "Demand for power has outgrown the building of new plants since the early 1990s, and households fear rationing.",
    ),
    (
        "bra_creditors",
        "The fund first came to the rescue in November 1998, and the unions have been angry about the cuts since.",
    ),
    (
        "bra_favela",
        "Residents have been angry since the police raids of the 1990s, which killed bystanders and changed nothing.",
    ),
    (
        "cub_two",
        "The dollar has been legal since 1993, after Soviet aid ended, and people who are paid in pesos feel cheated.",
    ),
    (
        "cub_sugar",
        "Soviet purchases ended in 1991, and mill workers have feared for their towns since.",
    ),
    (
        "cub_strait",
        "About 35,000 people left on rafts in the summer of 1994, and those who are turned back come home angry.",
    ),
    (
        "cub_after",
        "The same generation has led the country since 1959, and young people are angry that no decision ever reaches them.",
    ),
    (
        "chn_door",
        "China has sought entry since 1986, and farmers and state workers fear the foreign competition that comes with it.",
    ),
    (
        "chn_bowl",
        "State firms have laid off millions of people since 1997, and those dismissed are angry about unpaid wages and pensions.",
    ),
    (
        "chn_floating",
        "The registration system dates from 1958, and migrant workers are angry that it shuts them out of the cities they build.",
    ),
    (
        "chn_strait",
        "Direct links have been cut since 1949, and Taiwanese investors are tired of travelling by way of Hong Kong.",
    ),
    (
        "chn_grey",
        "The rule dates from 1980, and couples who wanted a second child have resented it since.",
    ),
    (
        "jpn_banks",
        "Property prices have fallen since 1991, and taxpayers are angry that they already had to rescue banks in 1998.",
    ),
    (
        "jpn_article",
        "Allies complained in 1991 that Japan sent money but no people to the Gulf, and its diplomats have pressed for an answer since.",
    ),
    (
        "jpn_island",
        "Industry has feared a cut in supplies since the oil shock of 1973, and people near reactors have been angry since the accident at Tokaimura in 1999.",
    ),
    (
        "jpn_cradle",
        "Births have fallen since 1973, and young women are angry that employers still make them choose between work and children.",
    ),
    (
        "ind_monsoon",
        "Seed and fertiliser have grown dearer since the reforms of 1991, and indebted farmers are angry that one dry season can ruin them.",
    ),
    (
        "ind_grid",
        "The state boards have sold power to farmers below cost since the 1970s, and factories are angry that they pay for it and still lose power.",
    ),
    (
        "ind_valley",
        "The fighting at Kargil in 1999 ended the last attempt at talks, and divided families have pressed for the road since.",
    ),
    (
        "ind_shift",
        "Software firms have grown since the reforms of 1991, and they are angry about power cuts and jammed roads.",
    ),
    (
        "ind_cities",
        "New districts have outgrown the water pipes since the 1990s, and residents are angry that only the tankers come.",
    ),
    (
        "mmr_borders",
        "The first ceasefires date from 1989, and the armed groups are angry that no political talks have followed.",
    ),
    (
        "mmr_campus",
        "Students have been angry since the uprising of 1988 was put down. Their last large protests, in December 1996, closed the universities again.",
    ),
    (
        "mmr_gas",
        "Gas has gone to Thailand by pipeline since the late 1990s, and people without electricity are angry that they see nothing of it.",
    ),
    (
        "mmr_suits",
        "The opposition won the election of 1990 and was never allowed to govern, and its supporters have been angry since.",
    ),
    (
        "prk_harvest",
        "The floods of 1995 turned shortage into famine, and families in the north-east resent that the capital was fed first.",
    ),
    (
        "prk_market",
        "Public rations largely stopped after 1995, and the women who have traded since then are angry when the police take their goods.",
    ),
    (
        "prk_zone",
        "A southern company has brought tourists to Mount Kumgang since 1998 and now wants more, while the generals object to opening the border.",
    ),
    (
        "prk_radio",
        "Traders have brought in cheap radios since the famine, and the security service is angry that its seals are broken.",
    ),
    (
        "sau_barrel",
        "Oil fell to about ten dollars a barrel in 1998, and contractors who were paid late then have not forgotten it.",
    ),
    (
        "sau_young",
        "Schools have grown since the oil boom of the 1970s faster than the civil service, and young men without work are angry.",
    ),
    (
        "sau_water",
        "The state has paid for wheat since the 1970s, and the farmers who grew rich on it are angry at any talk of ending that.",
    ),
    (
        "sau_guests",
        "More than a hundred pilgrims were crushed at the bridge in 1998, and their families have asked since what was done about it.",
    ),
    (
        "sau_after",
        "Plans for a life after oil are as old as the first development plan of 1970, and young people are impatient that little has come of them.",
    ),
    (
        "irn_kiosk",
        "The newspapers appeared after the election of 1997, and students have been angry since one was closed and their dormitory was raided in July 1999.",
    ),
    (
        "irn_petrol",
        "The largest refinery was destroyed in the war that began in 1980, and drivers have come to see cheap petrol as their right.",
    ),
    (
        "irn_lake",
        "The lake has shrunk since the middle of the 1990s, and farmers and villagers on its shore are angry with each other.",
    ),
    (
        "irn_foundations",
        "The foundations were set up in 1979, and merchants have been angry since that they compete with firms that pay no tax.",
    ),
    (
        "irn_lounge",
        "Graduates have left in large numbers since the revolution of 1979, and their families are angry that the country offers them so little.",
    ),
    (
        "zaf_clinic",
        "Infections have risen steeply since the early 1990s, and patients have campaigned for treatment since December 1998.",
    ),
    (
        "zaf_grid",
        "The state has known since 1998 that new plants were needed, and engineers are angry that nobody has decided.",
    ),
    (
        "zaf_shaft",
        "More than a hundred miners died in one accident at Vaal Reefs in May 1995, and their union has pressed for safer shafts since.",
    ),
    (
        "zaf_claim",
        "The law on the return of land dates from 1994, and claimants are angry that so few cases have been settled since.",
    ),
    (
        "zaf_river",
        "People have crossed the river since Zimbabwe's crisis began, and workers in the townships are angry about the competition for jobs.",
    ),
    (
        "vote_coalition",
        "The dinner was on Thursday and the remarks were in print by Saturday, and your colleagues are angry about what you said of them.",
    ),
    (
        "vote_press",
        "The helicopters were bought two years ago, and officers who had to fly them were angry enough to hand over the papers.",
    ),
    (
        "vote_outsider",
        "She founded the party last spring, and her voters are angry with politicians who, they say, have not listened for years.",
    ),
    (
        "party_congress",
        "Congresses are rare, and officials who were passed over at the last one have been angry since.",
    ),
    (
        "party_numbers",
        "The last harvest was reported in the same way, and people in the towns are angry about the empty shops that followed.",
    ),
    (
        "crown_brothers",
        "The succession was not discussed at last year's meeting, and the branches that feel passed over have been angry since.",
    ),
    (
        "crown_audience",
        "The well was taken last summer, and the herdsman's clan is angry that two courts have refused to hear him since.",
    ),
    (
        "clergy_scholars",
        "The clergy have run large enterprises since they came to power, and believers who struggle with their bills are angry with them.",
    ),
    (
        "clergy_alms",
        "An orphanage closed last year for lack of money, and donors have been angry since.",
    ),
    (
        "junta_barracks",
        "The last promotions went to relatives of the generals, and the captains have been angry since.",
    ),
    (
        "junta_emergency",
        "The curfew was first extended after two weeks without a reason, and shopkeepers have been angry since.",
    ),
    (
        "person_mirror",
        "Drivers in the north have been angry since spring, and their letters were stopped on the way to you.",
    ),
    (
        "person_court",
        "The licences were granted last year, and shoppers and rival importers have been angry since.",
    ),
    (
        "closed_joke",
        "The broadcast was last night, and the generals have been angry since morning, when the whole capital was repeating it.",
    ),
    (
        "closed_list",
        "The first arrests were made years ago, and the mothers have been angry since that nobody will say where their sons are.",
    ),
    (
        "order_opening",
        "The officers have been uneasy since the elections were announced, and they fear being called to account.",
    ),
    (
        "order_closing",
        "The judges have been angry since they learned of the plans from rumours and not from the government.",
    ),
    (
        "order_crown",
        "The family has been divided since the succession was last settled, and those passed over have not forgiven it.",
    ),
    (
        "order_interim",
        "The parties are angry that no date for an election has been set since the last parliament ended.",
    ),
    (
        "any_attack",
        "The police had received threats since last month, and the families of the victims are angry that nobody acted on them.",
    ),
    (
        "any_illness",
        "You have been unwell since the winter, and your family is angry that you put off the examination.",
    ),
    (
        "any_river",
        "It has rained without a break for two weeks, and villagers behind the dykes are angry that repairs were put off after the last flood.",
    ),
    (
        "any_archive",
        "Builders broke through a wall last week, and the victims' families are angry that officials had denied for years that the files exist.",
    ),
    (
        "any_line",
        "The ferry has been out of service since last month, and workers who lost wages are angry.",
    ),
    (
        "poor_rains",
        "The last harvest was thin as well, and farmers have been angry since that the promised grain store was never filled.",
    ),
    (
        "poor_clinic",
        "The first cases were reported a month ago, and parents are angry that no vaccinator had come to their villages.",
    ),
    (
        "poor_dark",
        "The cuts have grown longer since last year, and shopkeepers are angry about the price of diesel.",
    ),
    (
        "poor_pastures",
        "The route was ploughed last season without asking the herders, and they have been angry since.",
    ),
    (
        "poor_letters",
        "The agencies raised their fees last year, and the families who live on the money have been angry since.",
    ),
    (
        "poor_diggers",
        "A tunnel collapsed last month, and the diggers have been angry since that they are chased away and offered no other work.",
    ),
    (
        "oil_villages",
        "The pipe had leaked since the spring before anybody came to look, and the fishermen are angry.",
    ),
    (
        "oil_heirs",
        "The ministries stopped hiring every graduate a few years ago, and those who have waited since are angry.",
    ),
    (
        "crown_builders",
        "The men have refused to work since Sunday, when one of them died of the heat, and their own government is angry too.",
    ),
    (
        "crown_stipends",
        "The list has not been reviewed for a generation, and ministries whose budgets were cut last year are angry about it.",
    ),
    (
        "party_land",
        "The bulldozers came last week, before anybody in the villages had been told, and the farmers have been angry since.",
    ),
    (
        "party_factory",
        "The bank has covered the losses since they began, and it is tired of waiting for a plan.",
    ),
    (
        "faith_pilgrims",
        "The false tickets have been on sale since last autumn, and the stranded families are angry with the agents and with those who licensed them.",
    ),
    (
        "faith_bells",
        "The bishops renewed their claim at Easter, and teachers who fear for their posts have been angry since.",
    ),
    (
        "middle_yard",
        "No new order has come since last year, and the workers are angry that nobody tells them what comes next.",
    ),
    (
        "middle_queue",
        "The prices appeared on Monday, and patients have been angry since, as have doctors whose salaries have not risen for years.",
    ),
    (
        "rich_rails",
        "The trouble began with the first cold days, and commuters have been angry since.",
    ),
    (
        "rich_ward",
        "Waiting times have grown for several years, and patients and nurses are angry.",
    ),
    (
        "small_airline",
        "The offer arrived last week, and pilots and the towns on the small routes have been angry since.",
    ),
    (
        "large_city",
        "The order was given last week, and the families are angry that they were left to build for years and must now go within a month.",
    ),
    (
        "place_shore",
        "The highest tide came last month, and the villagers are angry that the sea wall promised after an earlier storm was never built.",
    ),
    (
        "place_storm",
        "The warning before the last great storm came too late, and families on the coast have been angry since.",
    ),
    (
        "place_tremor",
        "A building collapsed last year without any earthquake, and residents have been angry with builders and inspectors since.",
    ),
    (
        "place_fire",
        "The first fires broke out on Friday, and villagers have been angry since that help from the air came late.",
    ),
    (
        "place_nets",
        "Catches have fallen in every year for ten years, and the crews are angry about the foreign fleets outside the harbours.",
    ),
    (
        "place_straits",
        "The ship ran aground last night without a pilot on board, and the fishermen have been angry since.",
    ),
    (
        "place_sahel",
        "The rains have been unreliable since the great droughts of the 1970s, and villagers are angry that the wells they were promised were never dug.",
    ),
    (
        "place_herds",
        "The ban was announced last week, just before the main season, and herders are angry that nobody could prove their animals healthy.",
    ),
    (
        "place_transit",
        "The rules changed last Monday without notice, and traders and hospitals have been angry since.",
    ),
    (
        "place_glacier",
        "The lake has grown since last summer, and the villagers are angry that they first heard of it from shepherds.",
    ),
    (
        "place_forest",
        "The cutting began after the last rains, and the people of the forest are angry that nobody asked them.",
    ),
    (
        "place_delta",
        "The first fields were lost several years ago, and rice farmers have been angry since with the countries upstream.",
    ),
    (
        "place_steppe",
        "The ice came in the first week of winter after a dry summer, and herders are angry that the hay stores are empty.",
    ),
    (
        "place_north",
        "The company staked its claim last summer without speaking to the herders, and they have been angry since.",
    ),
    (
        "place_coffee",
        "Prices have swung widely since the export quotas between producers ended in 1989, and growers are angry at traders who still earn well.",
    ),
    (
        "place_gin",
        "The season ended six months ago, and the unpaid farmers have been angry since and speak of smuggling the next crop abroad.",
    ),
    (
        "place_looms",
        "The fire broke out on Saturday evening, and the workers are angry that inspectors had passed the building a month before.",
    ),
    (
        "place_pit",
        "A closure was first mentioned last winter, and the miners have been angry since.",
    ),
    (
        "place_ledger",
        "The report appeared on Tuesday, and the country concerned is angry that its letter of last year was never answered.",
    ),
    (
        "place_herd",
        "The market was held on Monday, and farmers are angry that nobody acted on the first sick animals ten days ago.",
    ),
    (
        "place_mines",
        "The mines have killed and injured people in every season since the fighting left the district, and farmers are angry that no clearing team has come.",
    ),
    (
        "place_union",
        "The savings were lost when the Soviet Union broke up in 1991, and the pensioners have been angry since.",
    ),
    (
        "place_museum",
        "The first request came decades ago, and people there have been angry since that it was met with silence.",
    ),
    (
        "place_ruins",
        "The number of guards was cut last winter, and archaeologists have been angry about the thefts since.",
    ),
    (
        "place_andes",
        "The blockade began on Sunday, after a promise of land titles was broken again, and the villagers are angry.",
    ),
    (
        "place_parks",
        "The elephants have come every night for two weeks, and the villagers are angry enough to load their rifles.",
    ),
    (
        "place_gulf",
        "The plan was presented last month, and the merchants who hold the present import licences have been angry since.",
    ),
    (
        "place_seats",
        "The auditors' report leaked last week, and savers have been angry since and want their money back.",
    ),
    (
        "world_crash",
        "The bank's losses had been rumoured for months, and savers and small firms are angry that nobody warned them.",
    ),
    (
        "world_oil",
        "The rise began a few weeks ago, and lorry drivers have been angry about the price of diesel since.",
    ),
    (
        "world_fever",
        "The first patients fell ill about a month ago, and doctors there are angry that their reports were held back.",
    ),
    (
        "world_boom",
        "Orders have doubled since last year, and firms are impatient because they cannot find enough engineers.",
    ),
    (
        "world_wave",
        "Survivors have been without clean water since the first day, and they are angry that help comes slowly.",
    ),
    (
        "world_exodus",
        "The roads have been full for weeks, and the neighbouring governments are angry that they are left to cope alone.",
    ),
    (
        "world_climate",
        "The talks follow the protocol adopted at Kyoto in 1997, and poorer countries are angry that the largest polluters have done so little since.",
    ),
    (
        "world_bread",
        "The first harvest failed last season, and people in importing countries have been angry about the price of bread since.",
    ),
    (
        "share_crash",
        "The fall began a few weeks ago after years of rising prices, and small savers are angry with the banks that sold them the shares.",
    ),
    (
        "homes_warning",
        "Prices have outrun wages for several years, and young families are angry that they cannot buy a home.",
    ),
    (
        "can_question",
        "The referendum of October 1995 failed by about one per cent of the vote, and both sides have been angry about the question since.",
    ),
    (
        "can_plank",
        "American sawmills have complained about Canadian timber since the early 1980s, and Canadian workers are angry that they pay for it again.",
    ),
    (
        "can_net",
        "The fishery was closed in 1992, and fishing families have been angry since with the officials who let the stocks collapse.",
    ),
    (
        "can_ice",
        "Washington has disputed Canada's claim since an American tanker made the passage in 1969, and people in the Arctic are angry that Ottawa is so far away.",
    ),
    (
        "egy_box",
        "Monitors reported widespread fraud at the election of 1995, and the opposition has been angry since.",
    ),
    (
        "egy_heir",
        "The post has been empty since October 1981, when the last president was murdered and his deputy took over, and politicians are impatient for a name.",
    ),
    (
        "egy_pound",
        "Dollars have been scarce since the attack on tourists at Luxor in 1997 and the fall in oil prices that followed, and importers are angry.",
    ),
    (
        "egy_river",
        "A treaty of 1959 shares the river between Egypt and Sudan alone, and Ethiopia has been angry since that it was left out.",
    ),
    (
        "egy_square",
        "Many Christians have felt unprotected since the attacks of the 1990s, and they are angry that those responsible are rarely punished.",
    ),
    (
        "fin_winter",
        "Finns have elected their president directly only since 1994, and voters are impatient with parties that avoid clear answers.",
    ),
    (
        "fin_atom",
        "Parliament rejected a fifth reactor in 1993, and the paper industry has pressed for one since.",
    ),
    (
        "fin_phone",
        "The company has dropped nearly everything but telephones since 1992, and older industries are angry that they are overlooked.",
    ),
    (
        "fin_school",
        "Hundreds of village schools have closed since the depression of the early 1990s, and parents are angry.",
    ),
    (
        "fin_border",
        "The two countries signed a new treaty of good neighbours in 1992, and guards on the border are impatient that it left such details open.",
    ),
    (
        "ita_majority",
        "Italy has had more than fifty governments since 1945, and allies who feel neglected know what their votes are worth.",
    ),
    (
        "ita_workshop",
        "Cheap imports have grown since the end of the 1990s, and the valley's manufacturers are angry that nobody checks them.",
    ),
    (
        "ita_landing",
        "Boats have come in growing numbers since the Albanian exodus of 1991, and islanders are angry that they are left alone with them.",
    ),
    (
        "ita_cradle",
        "Young families have left the mountain villages since the 1950s, and the mayors are angry that every closed school drives more away.",
    ),
    (
        "pak_oath",
        "The army took power on 12 October 1999, and lawyers have been angry since that the constitution is suspended.",
    ),
    (
        "pak_glacier",
        "The two governments came close to a withdrawal in 1989, and soldiers' families have been angry since about deaths that decide nothing.",
    ),
    (
        "pak_bakery",
        "The oldest of the foundations dates from 1954, and private firms have been angry for years that they pay the tax and lose the contracts.",
    ),
    (
        "pak_channels",
        "The state long held the only channels, and since that ended officers have been angry about questions nobody used to ask.",
    ),
    (
        "pol_cabinet",
        "The coalition was formed after the election of 1997, and its smaller partner has been angry since about reforms that were put off.",
    ),
    (
        "pol_blockade",
        "Farmers blocked roads across the country in early 1999, and they have been angry since that the promises made then were not kept.",
    ),
    (
        "pol_border",
        "The border opened to small trade after 1989, and the traders are angry that a visa may take their living away.",
    ),
    (
        "pol_home",
        "Emigration has grown since British and Irish firms began to recruit in Poland, and employers in the small towns are angry that nobody is left.",
    ),
    (
        "kor_table",
        "The two sides have had only an armistice since July 1953, and separated families are impatient to see each other again.",
    ),
    (
        "kor_keys",
        "The group has been in trouble since the financial crisis of 1997, and its workers are angry that the chairman left before them.",
    ),
    (
        "kor_crabs",
        "Sailors died in a battle on the same line in June 1999, and both navies have been angry since.",
    ),
    (
        "kor_evening",
        "A ban on private tuition dates from 1980 and was never kept, and parents are angry about a race they cannot leave.",
    ),
    (
        "tur_prices",
        "Prices have risen by more than half in most years since the late 1980s, and wage earners are angry that their pay never catches up.",
    ),
    (
        "tur_village",
        "The conflict with Kurdish fighters began in 1984, and the families have been angry since they were driven out that nobody lets them return.",
    ),
    (
        "tur_ferry",
        "The two countries nearly fought over an islet in January 1996, and people on both coasts are impatient for something better.",
    ),
    (
        "tur_tea",
        "Istanbul has grown without a plan since the 1950s, and residents are angry that they learn of the bulldozers from the newspapers.",
    ),
    (
        "ukr_two_halls",
        "The majority has been angry with the speaker since he was elected in 1998, and last week it lost patience.",
    ),
    (
        "ukr_valve",
        "The bill has been in dispute since independence in 1991, and Moscow is angry about gas that it says was taken without payment.",
    ),
    (
        "ukr_reactor",
        "The accident happened in April 1986, and Western governments are impatient because Ukraine promised in 1995 to close the plant.",
    ),
    (
        "ukr_key",
        "The families began to return in the late 1980s, and they are angry that officials give them neither land nor papers.",
    ),
    (
        "ukr_grandchildren",
        "The mothers began to leave when factories and farms stopped paying wages in the 1990s, and their children are angry that visits are so rare.",
    ),
];
/// The sentence of one story.
pub(super) fn since(chain: &str) -> Option<&'static str> {
    SINCE.iter().find(|(id, _)| *id == chain).map(|(_, s)| *s)
}
