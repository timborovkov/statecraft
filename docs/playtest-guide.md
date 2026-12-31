# Playtest guide: Britain's first hour

How to run the test that decides whether the [engagement plan](engagement-review.md) continues
([issue 84](https://github.com/timborovkov/statecraft/issues/84), step 3): five people who do not know the game
play Britain for one hour each, watched without help. **No session has been held yet.** This page holds no results;
fill in a copy of the [result sheet](#result-sheet) for each person.

## Before you invite anyone

Run the test on one build that contains the Britain work: issues
[74](https://github.com/timborovkov/statecraft/issues/74), [75](https://github.com/timborovkov/statecraft/issues/75),
[76](https://github.com/timborovkov/statecraft/issues/76), [77](https://github.com/timborovkov/statecraft/issues/77),
[79](https://github.com/timborovkov/statecraft/issues/79) (item 25) and
[81](https://github.com/timborovkov/statecraft/issues/81). Testing earlier answers a different question. All five
people play the same build; write its commit on every sheet.

## Who

Five people, one at a time.

- They have never played Statecraft, seen it played or read its documents.
- They play some games. At least two know strategy games such as *Civilization* or a Paradox title, and at least
  two do not.
- They read English comfortably, because the game is text in English.
- They are not close friends or relatives of anybody who builds it, where that can be avoided. Friends are kind.

Tell them it takes 90 minutes, that the game is tested and not they, and that they can stop at any time. Ask before
recording screen or voice. Keep names out of the result sheets: use P1 to P5.

## Setup

One person plays, one person watches and writes. Have the game installed and started once before the player arrives.

1. **Get the build.** Start the [Packages workflow](https://github.com/timborovkov/statecraft/actions/workflows/package.yml)
   on `main` (**Run workflow**; needs write access to the repository). When it is green, open the run and download the
   package for your system under **Artifacts** (needs any GitHub account). Give players the file or a prepared
   computer, not the link. [Packages](packaging.md) lists what each system needs.
2. **Open it.** Unpack everything, then start Statecraft from the unpacked folder. Windows: **More info → Run anyway**.
   macOS: **System Settings → Privacy & Security → Open Anyway**. Or [play from source](../README.md#play-from-source).
3. **Check the computer.** A real graphics card, a mouse with a wheel, sound on, a window of at least 1440 × 900.
   Begin a campaign and let a month pass. If the map stutters, use another computer.
4. **Start clean.** Quit. Move the `Statecraft` folder with [saves and settings](packaging.md#campaigns-and-settings)
   to a safe place, so that the player gets the first-start experience. Do this again before every player.
5. **Expect different worlds.** Every campaign begun from the main menu gets its own seed, so storms and letters differ
   between players. Campaign setup can set one seed for all and keeps the ambition picked on the first screen, but it
   puts one more page in front of the player. Write each seed down instead: the autosave is called `autosave-GBR-`,
   then the seed in hexadecimal.
6. **Prepare** a screen recorder, a clock, and a printed or open copy of the result sheet.

If a newcomer has to install the game alone, watch that separately, before the hour starts. Trouble with an
unsigned download says nothing about play.

## The hour

Say only what stands in quotation marks. Everything else is for you.

| Minute | What happens |
|---|---|
| −10 | Welcome, consent, recorder on. "You lead a country from the year 2000. Please think aloud: say what you look at, what you expect and what you feel. I will not help, because I want to see where the game fails. There are no wrong moves." |
| 0 | Main menu on screen. "Please play as the United Kingdom. Choose whatever else you like." Start the clock. Do not mention ambitions, the tour or any page. |
| 0–5 | Write down the ambition, what was said about it, and the first decision the player cares about. |
| 5–55 | Free play. Fill in the sheet as you go. At 30 minutes ask once: "What are you trying to do right now?" |
| 55 | "Five more minutes." Note whether the player hurries to finish something. |
| 60 | "Time is up. You may stop or go on, as you like. I have some questions whenever you are done." Say nothing more for two minutes and see what the player does. |
| After | The questions below, in this order. Then save the campaign and keep the file with the sheet. |

**When the player asks you something,** answer "What would you try?" Help only when the program itself is broken, or
when the player has been stuck for five minutes and is about to give up. Write down each time you help: what, when
and the words you used. After help on a point, that point no longer counts as understood.

## What to watch for

- **First five minutes:** which choice made the player stop and think. Clicking the marked button is no decision.
- **Cards:** for each, read, skimmed or clicked away. Under three seconds on a card with more than one sentence
  counts as unread. Note the title of every unread one.
- **People:** names or offices the player says aloud without reading them off the screen.
- **Ambition:** whether it was read, whether the player opens **Standing** to look at it, and whether it changes an order.
- **Being lost:** icons tried in a row, a page opened and closed at once, "where was that?".
- **Dead time:** more than a minute in which only the clock runs, and what ended it.
- **Feeling:** laughter, swearing, leaning in, looking at a phone. Write the minute and the cause.

Write what happened, then what you think of it, and keep the two apart.

## Questions afterwards

The first five are the [questions of the review](engagement-review.md#how-to-tell-whether-it-works), put so that
they do not suggest an answer.

1. "What was the first thing you had to decide that mattered to you?" Compare it with the minute on your sheet.
2. "Which leaders do you remember? What do they want?" Accept a name, an office or a country with a leader.
3. "Tell me what happened in your country, as you would tell a friend." Do not interrupt, and write it down word for word.
4. Count the unread cards yourself. Then ask: "Were there messages you did not read? Why?"
5. "Would you go on now if I left the room?" Note first what the player did at minute 60; that counts more.

Then, for the ambition:

6. "What was your aim? Where did it come from?"
7. "Why would somebody pick Britain and not another country?"

Last: "What should I have asked?"

## Reading the results

These limits are a proposal. Agree on them before the first session, and do not move them afterwards.

| Question | A session counts as yes when |
|---|---|
| Cares about a decision within five minutes | The player names one, and the recording shows it before minute 5 |
| Names two leaders and what they want | Two right, without looking |
| Tells it as a story | At least one cause and its consequence, not a list of events |
| Reads the cards | At most one in four clicked away unread |
| Wants to go on | Goes on playing after minute 60, or asks to |
| The aim gives a reason | Names the ambition in own words and one order given because of it |

- **Four or five of five:** the item works. Carry it over to other countries.
- **Two or three:** change it for Britain and test again with new people.
- **None or one:** the plan is wrong on this point. Change the plan before building more, as the review says.

Five people show what goes wrong, not how often. Do not turn the counts into percentages, and do not compare the
five with one another. Post the filled-in sheets and what follows from them on issue 84; only then tick its step 3.

## Result sheet

Copy this for each session.

```text
Player: P_            Date:              Watched by:
Build (commit):       System and screen:
Knows strategy games: yes / no
Seed (hexadecimal, from the autosave's name):

Minute 0-5
  Ambition chosen:              Said about it:
  Took the tour: yes / no       Stopped it at step:
  First decision cared about:                          Minute:

Cards                 Read:      Skimmed:      Unread:
  Titles of unread cards:

Lost (minute, where, how it ended):

Dead time (minute, how long, what ended it):

Feelings (minute, cause):

Help given (minute, exact words):

Minute 30, "What are you trying to do right now?":

Minute 60, what the player did:

Questions
  1 First decision that mattered:
  2 Leaders and what they want:
  3 The story, word for word:
  4 Why cards were not read:
  5 Would go on:
  6 The aim, and where it came from:
  7 Why Britain:
  8 What I should have asked:

Yes or no: decision __  leaders __  story __  cards __  go on __  aim __
What the watcher thinks (keep apart from the above):
Faults found (link to issues):
```

## Has a newcomer's way in been tried?

Yes, by a machine, on 31 December 2026:

| Step | Result |
|---|---|
| Follow the README to the Packages workflow and download the newest Linux package | Works with a GitHub account. It came from the latest successful run, on a pull request branch whose game code equals `main` at `8b17597`. The latest run on `main` itself was from 28 December and older, so start a new one before the test |
| Unpack and start it with an empty home folder, using `scripts/package.py check` | Starts, draws the map, creates its save folder and leaves its own folder unchanged, on software graphics |
| Begin a campaign as the United Kingdom in that package | Works |
| Build from source with the README's command on a fresh Linux system | Stopped at `alsa-sys` until `libasound2-dev` was installed. The README named no packages then; it does now. With them the build succeeds |

Not tried: Windows, macOS, a real graphics card, the warnings about unsigned programs, and any real person.
