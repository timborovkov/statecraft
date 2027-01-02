# Cabinet

Seven named ministers sit at your table in the [grand-strategy campaign](grand-strategy.md). The rules are
in `crates/sim-core/src/strategy/ministers/` and answer item 3 of the
[engagement review](engagement-review.md). They are the same under every system of rule. Only the
government you lead has a table; other governments are represented by their [leader](leaders.md).

## Who sits there

Each minister has skill, loyalty and ambition from 0 to 100, and belongs to a wing of the ruling party or
circle. Skill above or below 50 changes what the country gets out of the field:

| Post | Moves | One point for each |
|---|---|---:|
| Treasury | Income | 2 skill |
| Foreign affairs | Influence gain | 5 |
| Home affairs | Public mood | 20 |
| Defence | Combat strength | 10 |
| Industry and energy | Production | 15 |
| Health and welfare | Public mood | 14 |
| Education and science | Research | 7 |

Loyalty moves by up to 2 a month towards a value that the Government page explains: colleagues in one
government 62, less a third of the ambition, your approval, the mood of their wing, and fear after recent
dismissals.

## Changing a minister

Three people apply for every post: an expert with plans of their own, an old friend who owes you
everything, and the choice of the least contented wing. An appointment to an empty post costs 3
influence, a dismissal 10. A dismissal also costs

- the mood of the minister's wing, more for an ambitious one,
- 10 loyalty of every colleague from the same wing,
- 5 loyalty of the whole table for a year,
- approval for a year, if ambition is 55 or more: they turn against you in public.

If unrest is 20 or more, a dismissal lowers it by 5, because somebody has paid for the trouble. All of
this is shown before you decide. A minister who has just started stays for 60 days.

## What comes to the table

About every 75 days, at the earliest, one matter reaches your desk:

- **A plan.** A minister asks for something and a colleague speaks against it. Each of the 64 plans helps
  one thing and hurts another. 50 fit a [situation](#plans-for-every-situation) and come first there. In
  one campaign the ministers know two thirds of those that fit and five of the 14 everyday ones, so that
  no two countries hear the same.
- **A quarrel** between two ambitious ministers.
- **A leak**, when somebody is disloyal and ambitious enough. Finding out who it was depends on the skill
  at home affairs.
- **A resignation**, when loyalty falls below 20.

No answer is free and none is the best in every situation: plans, quarrels, leaks and resignations pass the
same check as [all other choices](politics.md#one-structure-for-every-choice). A compromise halves a plan,
with its losses rounded up, and still costs 3 loyalty of the colleague who spoke against it. Dismissing
somebody before they can go brings 2 approval and costs 6 loyalty of everybody else. In a tiny economy a
plan whose price or gain would be too small a sum for the books is not brought at all.

Every card says why it has come now: the ambition or loyalty behind it, and for a plan the situation of
the country that it fits.

The cabinet and the [stories](stories.md) share one desk with room for four cards a year. In a year without
trouble the last place is kept for the cabinet until it has brought something. Only a
[storyline](stories.md#storylines) that has begun may use it, because its chapters keep a pace of their own, and letters
and summits come on their day. A plan or a quarrel waits for its turn, but no longer than a year while the country is calm: then it
comes on a full desk, a week after the last card at the earliest. Who leaks or leaves does not wait: with a full desk it simply happens.

No card comes back within five years. When a second minister leaves the same post, or the cabinet
leaks again, it simply happens and you read about it.

## Plans for every situation

What a minister brings follows from the state of the campaign, never from the name of a country. Several
situations usually apply at once, and they change with the country: a junta that calls elections hears
other plans afterwards.

| Situation | Decided by | Examples |
|---|---|---|
| One party | System of rule | Village elections, party members who own companies |
| Absolute monarchy | System of rule | Smaller allowances for the family, a council that may ask questions |
| Officers | System of rule | A date for elections, the army runs the ports |
| Clergy | System of rule | More scripture, scholars who debate abroad |
| One strong man or woman | System of rule | A great square, governors who move every two years |
| Nobody can be voted out | System of rule | A guard that answers only to you, a new schoolbook |
| Rich, rich with elections | $9,000 a head or more | Part of the gold, waiting lists |
| Less rich, less rich with elections | Below $9,000 a head | Clean water, a tax on market stalls |
| Poor | Below $1,200 a head | Vaccines before the new hospital, land for foreign farms; school without fees where people pay for things |
| Planned economy | Its economic law | Markets for what people grow, pay by what is made |
| Small | Fewer than two million people | A flag for foreign ships, shared embassies |
| No coast | Provinces held today | A road through the friendliest neighbour |
| Energy exporter | Energy sold abroad above a twelfth of the economy | A fund for later, sales in advance |
| Bad neighbour | Relations of −40 or worse next door | Mines or a quiet telephone line |
| Sea power | A coast and one of the twelve strongest countries | Aircraft carriers |

Where a plan needs a place, it names your capital, your friendliest neighbour or your worst one.

## Advice

Up to three ministers comment on every decision card, on a crisis you lead one side of and before a
declaration of war: one sentence each, with the answer they would choose. Every minister looks only at
their own field, so they disagree whenever a decision helps one field and hurts another; different answers
are heard first. Where an answer is a gamble, they weigh both possible outcomes and name the one that
touches their field, in the words of the card: nobody quotes a percentage. An able minister adds the card's
estimate ("My guess: risky"); one with less than 45 skill takes a chance for a promise ("It cannot fail").
Nobody knows more than your government does. If one answer is best for everybody, they agree. Deputies keep quiet,
and the cabinet's own cards have no extra advice, because ministers already speak on them.

## After you

A successor from your own side keeps the able ministers. An election sends the ambitious ones into
opposition. After a coup or a revolution they end up in prison, exile or opposition, or serve the new
rulers. The page lists what became of them.

## Facts and inventions

All ministers and candidates are **invented** in every country. The plans are **authored**, and none belongs
to a named country: a test checks that every playable country has a full table, at least four plans for its
own situation, rivals and somebody who could follow its leader. All numbers are authored.

Old saves gain a cabinet on their next day.
