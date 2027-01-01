# Rivals at home

Two or three named people could replace you. The rules are in `crates/sim-core/src/strategy/rivals.rs`
and answer item 4 of the [engagement review](engagement-review.md). Like the [cabinet](cabinet.md), they
exist for the government you lead.

## Who they are

| Rival | Where | How they would come to power |
|---|---|---|
| Leader of the strongest opposition party | Systems with free elections | You lose the next election |
| Leader of a wing of your party | Free elections: one | Your party chooses them |
| Leaders of wings of the ruling circle | Closed systems: two | In the way of the system: the central committee, the family council, the clerical council, soldiers or the inner circle |
| A minister with 60 ambition or more | Every system | Waits at your own table |
| A former minister who works against you | Every system, if no minister does | Gathers everybody who is angry with you |

## Standing

Standing runs from 0 to 100. Once a month rivals gain from what went wrong: lost approval, trouble in the
streets, lost prestige, doubts about your right to govern, dismissed ministers. Bold and proud rivals gain
a little more. Rising approval costs them. A month without mistakes takes them back towards the people who
follow them anyway, by 2 points down or 3 up. The page shows the reasons.

| Rival | Rests at (always 15 to 50) |
|---|---|
| Leader of the opposition | Their party's support in percent |
| Leader of a wing | 10, half the weight of the wing and a tenth of its missing patience |
| Minister | Half their ambition |
| Former minister | 25 |

So good years make rivals harmless, but never make them disappear.

From 60 a rival is felt every month: the opposition gains appeal, a wing gains weight and loses patience,
a minister loses loyalty, a former minister stirs unrest. From 70 people speak of them as the next leader.

## What you can do

One move every 90 days, with all effects shown first:

- **Attack their record** for 15 influence. The odds depend on your approval and their standing; a failed
  attack helps them.
- **Bring them into the cabinet** for 8 influence, if they lead a wing of your side. They bring skill and
  ambition, but little loyalty.
- **Have them arrested** for 20 influence, only where courts are not free. It costs legitimacy, unrest and
  the loyalty of every minister. The wing chooses somebody else, also in a struggle for power.

## Facts and inventions

Rivals are the party leaders, wing leaders and ministers of the campaign, and all of those are
**invented**. Their traits are drawn from the seed; all numbers are authored.
