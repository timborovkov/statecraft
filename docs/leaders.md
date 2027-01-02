# Leaders

Heads of government in the [grand-strategy campaign](grand-strategy.md) are people. This page
describes the rules of `crates/sim-core/src/strategy/leaders/`. They answer item 1 of the
[engagement review](engagement-review.md) and hold for every system of rule.

## One structure for every country

No rule here asks which country or which person it is about. The constitution and the system of rule decide
who there is and what happens to them; facts about the country weigh the draws; names, birth years and looks
of real people are data that no rule reads.

| Question | Decided by | Elected government | One party, officers, clergy, strongman | Ruling monarch |
|---|---|---|---|---|
| Who leads | System of rule | Chair of the ruling party | Head of the strongest wing of the ruling circle | The crown |
| Who sits at the table | The same for all | Seven [ministers](cabinet.md) | Seven ministers | Seven ministers |
| Who wants the place | System of rule | Leader of the opposition, a wing, a minister | Two wings, a minister | Two wings, a minister |
| Who follows a death | System of rule, how settled the succession is | The party's choice | The agreed heir, or a struggle | The first in line |
| How you leave | System of rule | Party or voters | Heir or struggle | Abdication |
| How a leader acts | Traits, one scale for all | The same | The same | The same |

When a revolution, a coup or a settlement changes the system, all of this changes with it the same day.
The test `every_country_has_its_people_under_every_system` takes each playable country through all eight
systems of rule: table, rivals, possible successors, resignation and what follows.

## Temperament

Every leader has two or three traits. A trait does two things: it moves how assertive the whole
government is, on the scale of 0 to 100 that its crises, threats, rivalries and wars already use, and it
stands as a named reason in every answer that government gives ("Lionel Jospin is cautious").

| Trait | Assertive | What it changes |
|---|---:|---|
| Proud | +6 | Gives way in a crisis −8, accepts bases −8, compromise −5, peace terms −6 |
| Cautious | −12 | Gives way +8, non-aggression pacts +8, peace +6, compromise +4, other pacts and treaties −6 |
| Bold | +14 | Gives way −6, alliances +6, non-aggression −6, peace −5 |
| Vengeful | +4 | Gives way −3, compromise −6, peace −6 |
| Forgiving | −6 | Compromise +6, peace and non-aggression +4, gives way +2 |
| Dealmaker | −3 | Compromise +10, treaties +8, pacts +6, peace and bases +5, gives way +3; proposes treaties more often |
| Principled | 0 | Treaties and pacts +3 for a clean proposer, −9 for one with 20 infamy or more |
| Suspicious | +3 | Treaties, trade pacts and alliances −7, non-aggression and bases −4 |

Cautious excludes Bold, Vengeful excludes Forgiving and Dealmaker excludes Suspicious. The reputation of
your own leader counts a little when you propose: others sign more readily with a dealmaker, and give way
sooner to somebody bold.

### Who gets which traits

One rule gives every country its leaders. No trait is written down for a named country or person. Each
trait starts from the same point everywhere and is then made likelier or rarer by facts the game already
has about the country:

| Fact in 2000 | More often | Less often |
|---|---|---|
| An assertive government | Bold, Proud, Suspicious, Vengeful | Cautious, Forgiving |
| More enemies than friends abroad | Vengeful, Suspicious, Bold | Forgiving, Dealmaker |
| Many friends abroad | Forgiving, Dealmaker | Suspicious |
| Parliamentary government | Dealmaker, Forgiving | Proud |
| Presidential government | Bold, Proud | |
| Semi-presidential government | Cautious, Principled | |
| Single-party state | Cautious, Suspicious, Principled | Forgiving |
| Absolute monarchy | Proud, Dealmaker, Cautious | Forgiving |
| Theocracy | Principled, Suspicious | Forgiving |
| Personalist rule | Suspicious, Proud, Vengeful | Forgiving |
| Military government | Bold, Suspicious | Forgiving |

The leader of 2000 stays close to this picture and is the same in every campaign. Those who come later
have their own luck, so a change of leader can change a country's manner. Their traits follow only from the
seed, the country and the name. That is why the profile of a country can show what the leader of its
opposition would be like before the vote. It is also why nobody's character changes with the system: the facts
of 2000 keep counting, whatever a country becomes.

Where a collective was in charge in 2000 and nobody held the office, the head of the strongest group speaks
for the country. That person is invented, and so are the ones who follow.

## New leaders

Successors are people already on the stage. An election brings the chair of the winning party, a coup or a
revolution the leader of the group behind it, and a ruling circle one of its own wings. A new leader may
want a fresh start with one country that was on bad terms (+16 to where the relationship settles) and may
turn on one that was on good terms (−18). Dealmakers and forgiving leaders do the first more often, proud,
bold and suspicious ones the second. The leaders of 2000 have neither: the opening relations are theirs.

Successors are invented, and a name does not say whether they are a king or a queen. From the first change on,
an office such as King, Sultan or Chairman is therefore called Monarch or Chair.

## Age, illness and death

Leaders age. Once a month the yearly risk of their age (the table monarchs already use) decides whether
they fall ill or die suddenly. An illness ends after two to seven months in recovery, resignation or death.
Elected leaders step down more often, others hold on. A government whose leader is ill is less assertive.
Where the press is not free, the world only hears rumours.

| System | Who follows |
|---|---|
| Elected | The ruling party chooses, usually its chair; partners and bills stay |
| Absolute monarchy | The crown's own line of succession |
| Other closed systems, succession at 60 or more | The strongest wing of the ruling circle, the same day |
| Other closed systems, succession below 60 | A struggle for power |

A struggle lasts 120 days. The strongest claimant holds the office meanwhile, unrest rises, the inner
circle is less loyal, and others hesitate to sign anything. You may put your government behind one
claimant once, for 30 influence. The odds are shown. If an embittered old guard loses and loyalty is low,
its officers begin to plot.

A ruling circle also replaces a living leader it no longer backs. Every point of elite backing missing to
40 adds 3% to that risk each month.

## Stepping down

You can resign on the Government page and play on as whoever follows, from the next day. The country and
everything under way stay the same.

| System | What happens |
|---|---|
| Elected | The party chooses its next leader, or you also call a vote within 30 days and may lose it |
| Absolute monarchy | You abdicate, and the first in line is crowned; not possible while no heir is named |
| Other closed systems, succession at 60 or more | The agreed heir takes over the same day |
| Other closed systems, succession below 60 | A struggle for power, and you go on as whoever wins |

**What it can bring.** Part of the anger leaves with you: half of the approval missing below 48, up to 14
points at once, and a third of the unrest above 12, up to 12 points for a year. A government that is not
unpopular gains nothing.

**What it always costs.** Half of your influence, a third of the trust and warmth other governments feel,
and weaker ministers, who leave. The loyalty of the others moves halfway back to 40. Half of what each group at home
owes you, or holds against you, is forgotten. Governments abroad forget everything but
[lasting deeds](#memory-of-deeds) by half.

**Promises.** [Promises](politics.md#promises) given at home, to the people or to a wing, still bind the
successor, but by half: keeping one earns half as much, breaking one costs half as much, and the good mood it
brought is halved (all rounded up). Half of the anger over promises broken earlier leaves too. Allies dealt
with the country, not with one person, so they hold it to its word in full. After a flight or a second
resignation within four years nothing is forgiven, and every promise counts in full. This is the same in every
country and system of rule (`promises.rs`).

**Flight.** During a war or a crisis you lead, or with unrest at 60 or more, only a third of the relief is
left, and it costs 8 prestige and 8 legitimacy for a year. A second resignation within four years also
brings a third of the relief, and costs 6 legitimacy for a year. A leader who took over in play cannot
resign in the first 180 days.

The page says all of this before you confirm, and who you would be the day after.

## Memory of deeds

Every government remembers what others did to it. How long depends on the depth of the deed
(`leaders/deeds.rs`):

| Depth | Gone after | Examples |
|---|---|---|
| Trifle | 18 months | Aid, a denunciation, an ultimatum, a vetoed motion, expelled diplomats |
| Term | 54 months | Taking a side in a crisis, a broken treaty, sanctions, agents caught |
| Lasting | 25 years | War, nuclear weapons used, land taken, an ally helped or left alone, a separate peace, arming or fighting rebels |

Lasting deeds lose two thirds of their weight within three years, so that peace can return, and keep the
rest for decades. The other two fade evenly. Good embassies make grievances fade
sooner, but they never talk away the last third of a lasting deed or the last quarter of a term deed. A vengeful leader holds a grudge 1.8 times as long, a
forgiving one drops it after 0.6 of the time.

A new leader inherits only the lasting deeds. When your own leader changes, others keep half of the rest.

The strongest deed still remembered is quoted in letters and in crises ("You left us to fight alone in the
war with Iraq. That was in 2003, and it still weighs here."). A trifle is mentioned for one year at most.
The profile of a country lists everything its leader remembers of you.

**Letters about the past** (`leaders/letters.rs`). A government does not wait for another reason to write.
Once a term or lasting deed is more than a year old, its leader may send a letter about that deed alone. The
weightiest one comes first, with at least eight months between two letters. A term deed is raised once, a
lasting one again after eight years. Nobody writes while at war or in a
crisis with you, or during a struggle for power at home.

| The deed | Your answers |
|---|---|
| You helped | Ask for support (they owe you a favour), ask for money (the debt is mostly paid), or ask for nothing (+2 prestige, +5 opinion and −1 approval, because some at home ask what it brought; they go on remembering) |
| You did harm | Say that it was wrong (influence and prestige, half forgotten), pay (three quarters forgotten), or stand by it (+1 approval, −6 opinion) |

A vengeful leader lets go of less, a forgiving one of more, and a dealmaker takes money more gladly. A leader
who came to office after a lasting deed says so. Decisions on story cards count as deeds as well when they
moved a relationship by 8 or more.

`deed_letters` plays ten years with a government ruled by lot and counts these letters:
`cargo run --release -p sim-core --example deed_letters -- CHN,SAU,ZAF,PRK 10 1 2`.

## Portraits

Every person is drawn as a plain sketch by `crates/desktop/src/grand/faces.rs`, on profiles, letters,
crises, treaties, the cabinet, rivals and party pages. The same person always has the same face.

- Every real leader of 2000 is drawn, in every playable country. `faces/known.rs` holds hair, beard, glasses
  and dress for each of them and names the picture they were written from: the lead picture of the person's
  page on Wikipedia, looked at on 31 December 2026. Pictures from other years are not copied blindly: hair
  is as grey as the age in 2000 suggests, and dress or beard follow how the person appeared in office where
  that is known. The sketches claim no likeness.
- A test fails if a real leader has no sketch or a sketch no picture. Should one ever be missing, the flag of
  the country stands in, never an invented face.
- Invented people get a face from their name and from the mix of peoples of their country in 2000. Hair
  turns grey with age, and members of a military government wear uniform.

## Facts and inventions

- **From public biographies**: names of the opening leaders (already in the game) and the birth years in
  `leaders/known.rs`. Where no year is recorded there, the game draws an age and does not show it.
- **Authored**: every rule and number above.
- **Drawn**: all traits. They come from the rule for the country, also for real leaders, and say nothing
  about how a real person was.
- **Invented**: every successor. No illness, death or change of office in a campaign describes a real event.
  The two exceptions are the presidents-elect of Guatemala and Uruguay, whose elections were held in 1999.

Old saves gain leaders on their first day and keep playing.
