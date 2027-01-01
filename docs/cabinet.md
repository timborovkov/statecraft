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

- **A plan.** A minister asks for something and a colleague speaks against it. Each of the 30 plans helps
  one thing and hurts another. Sixteen fit a situation and come first there: a rich country, a poorer one,
  a rich one with elections, a system without them, a sea power. In one campaign the ministers know two
  thirds of those that fit and five of the everyday ones, so that no two countries hear the same.
- **A quarrel** between two ambitious ministers.
- **A leak**, when somebody is disloyal and ambitious enough. Finding out who it was depends on the skill
  at home affairs.
- **A resignation**, when loyalty falls below 20.

Every card says why it has come now: the ambition or loyalty behind it, and for a plan the situation of
the country that it fits.

The cabinet and the [stories](stories.md) share one desk with room for four cards a year. In a year without
trouble the last place is kept for the cabinet until it has brought something. A plan or a
quarrel waits for its turn. Who leaks or leaves does not: with a full desk it simply happens.

No card comes back within five years. When a second minister leaves the same post, or the cabinet
leaks again, it simply happens and you read about it.

## Advice

Up to three ministers comment on every decision card, on a crisis you lead one side of and before a
declaration of war: one sentence each, with the answer they would choose. Every minister looks only at
their own field, so they disagree whenever a decision helps one field and hurts another; different answers
are heard first. A minister with less than 45 skill takes a chance for a promise ("It cannot fail"). Nobody
knows more than your government does. If one answer is best for everybody, they agree. Deputies keep quiet,
and the cabinet's own cards have no extra advice, because ministers already speak on them.

## After you

A successor from your own side keeps the able ministers. An election sends the ambitious ones into
opposition. After a coup or a revolution they end up in prison, exile or opposition, or serve the new
rulers. The page lists what became of them.

## Facts and inventions

All ministers and candidates are **invented** in every country. The plans are **authored**, and none belongs
to a named country. All numbers are authored.

Old saves gain a cabinet on their next day.
