# Contributing

This repository contains research documents and an initial playable Rust game. `sim-core` owns deterministic rules and content validation, `headless` provides the scenario runner and terminal game, and `desktop` presents the native egui/wgpu client. Behavioral tests cover accounting, policy implementation, commands, political transitions, persistence and replay.

## Rust development

Install [rustup](https://rustup.rs/) and your platform's native linker:

| Platform | Also needed |
|---|---|
| macOS | Xcode Command Line Tools |
| Windows | Visual Studio Build Tools with *Desktop development with C++* |
| Linux | A C compiler and linker. The desktop game also needs `pkg-config` and the ALSA headers for sound (`libasound2-dev` on Debian/Ubuntu), an X11 or Wayland session, libxkbcommon (`libxkbcommon-x11-0` on Debian/Ubuntu) and a Vulkan or OpenGL driver |

The repository pins the Rust toolchain, rustfmt and Clippy in `rust-toolchain.toml`. Keep `Cargo.lock` committed, including when only local workspace packages are present.

Run from the repository root:

```sh
python3 scripts/validate.py
```

This requires Python 3.11+ (use `python` on Windows). It runs every check, including document consistency, Rust documentation, the release runner and long replays. Use `--quick` for the subset that pull requests must pass, which skips release builds and the replay and recovery checks. Dependent build, lint and test commands complete first. Independent in-memory recovery examples then use four bounded workers; every original command and its complete output remain grouped in input order, and any nonzero result fails validation. Use `--recovery-workers 1` to run those examples serially when diagnosing a failure. Only the memory-only recovery example is eligible; future commands that write saves or depend on another case must remain serial. Use `--docs-only` for document-only changes. It has no third-party Python dependencies and works from any current directory.

Individual Rust commands:

```sh
cargo run --locked
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked
```

The test profile compiles `sim-core` at optimization level 3 because the long campaign/replay checks run several times faster that way, retaining debug assertions and overflow checks. Dependencies are optimised as well, because the interface tests draw and decode a lot. Link-time optimisation is off, which saves a third of the build and hardly slows the tests. The other workspace packages keep their default test settings, and the release runner separately validates the production build. Hosted validation allows 360 minutes per operating system for cold builds and the expanded transactional campaign/recovery suite.

The files in `crates/sim-core/tests/` are modules of two test programs, `strategy.rs` and `foundation.rs`, because building each file as its own program took most of an hour. The `sim-tests` package builds them, so that the tests themselves are not optimised, which took longer than building the simulation. List a new test file in one of the two programs; the validator fails when one is missing. Run one topic with `cargo test -p sim-tests --test strategy provinces::`.

The validator also fails when code outside the tests names a country, by its three-letter code, in a party or province key, or in the name of a type or function (`scripts/country_check.py`). A rule looks at a country's situation, constitution or laws. Facts, names and texts by country belong in one of the catalogues that the script lists, where only comparing with a country is an error. `scripts/known_countries.txt` holds the places that were there before the check, sorted into rules, facts and harmless ones; it may only shrink, so take a line off when you replace what it describes.

Use `cargo fmt --all` to apply formatting. Add meaningful behavioral tests as game systems are implemented. A passing empty test harness only verifies the initial workspace compiles. GitHub Actions runs the quick checks on Linux for pull requests, and the full validation on macOS, Linux and Windows nightly; platform checks are only confirmed after those jobs run. CPU UI rendering tests cover the current screens without a GPU. Native interaction checks require a display; [packages](docs/packaging.md) are built and started by their own workflow, and installers remain future work.

Dependencies are checked by [cargo-deny](https://embarkstudios.github.io/cargo-deny/) for known vulnerabilities, licences and sources, using `deny.toml`. It runs when dependencies change and weekly. Run it locally with `cargo install cargo-deny --locked` and `cargo deny check`. Dependabot proposes monthly updates to Cargo dependencies and GitHub Actions. Actions are pinned to commit hashes, with the version in a comment.

Keep the simulation independent of graphics, databases, networking and wall-clock time. Follow the boundaries in the [technical overview](docs/technical-research.md); introduce additional crates and dependencies as implemented features require them.

## Speed of a long campaign

The `campaign_speed` example times each year of an unattended world with all 175 countries. It also prints a hash of the complete state every month:

```sh
cargo run --release --locked -p sim-core --example campaign_speed -- 3 7 30 FRA ETH
```

The numbers are the years, the seed and the days asked for at once: 1 as the running clock of the game does, 30 as a long skip does. The countries follow. For a change that should only make the game faster, run it on `main` and on your branch with the same arguments and compare the `state` lines: they must all be the same. Compare seconds only between builds on the same otherwise idle computer, and take several runs in turn, because one run can differ from the next by a tenth or more.

## No hardcoded countries

The game is a sandbox, not a game about one country. Hardcoding a country is never an option:

- **Rules look at the situation, not the name.** Write "a state with a separatist region" or "a country that lives on one export", never `if country == "GBR"`, and never a type or function such as `Ambition::BritishUnion`.
- **Flavour is data.** Facts of the year 2000, names, texts, focus trees and stories may belong to a country, as entries in a catalogue that one shared system reads for all of them.
- **Everybody gets it.** A feature is done when it works for every playable country, at comparable depth and under every kind of regime. Trying it on one country first is fine; stopping there is not.
- **Tests show it.** Cover all playable countries where that is practical, and otherwise a varied set instead of the same country each time.

Every area follows the same structure: the situation in the campaign selects, a vocabulary shared by all countries acts, and what belongs to one country is data. Paths are below `crates/sim-core/src/strategy/`; a pull request number marks what is not on `main` yet.

| Area | What selects | What acts, the same for all | Where flavour lives as data | Test over all playable countries |
| --- | --- | --- | --- | --- |
| Focus trees | Exports, work, system of rule, revolt, debt and neighbours choose the parts of a plan (`focus/choose.rs`, #138) | The conditions and rewards in `focus/conditions.rs` and `focus/rewards.rs` | `focus/trees/`: whole plans, and parts any fitting country can get | `every_country_gets_parts_that_suit_it` (#138) |
| Stories and openings | Conditions of a story on the state of the world; for an opening, one of 27 situations that has to hold on the first day (#160) | The effects of `stories/` | Story catalogues in `stories/`, `data/first-situations-2000.json` (#160) | `every_playable_country_has_several_fitting_storylines` (#126), `every_country_opens_with_a_situation_that_is_measured_in_it` (#160) |
| Ambitions | Sanctions, regions that want self-rule, one main export, elections, debt, disputes (#111) | The goals in `ambitions/` | Names of a country's own regions, partners and goods, read from the campaign | `every_playable_country_has_ambitions_that_fit_it` (#111) |
| Leaders and ministers | System of rule, wealth, size, coast, neighbours (#146) | Temperaments, plans and deeds in `leaders/` and `ministers/` | Names and faces of real people | `no_playable_country_is_left_without_people` (#146) |
| Choices and laws | The constitution, the statutes in force and the measured state, such as the deficit | `laws/`, `constitution/` | Opening rows in `constitution/opening.rs` and the `facts/` catalogue | `plain_facts_hold_for_every_country_without_a_full_row`, `the_rule_binds_every_playable_country` (#151) |
| Economy | Buildings, workers, prices, schooling and trade | `economy/` | Published figures in `data/`; `facts/economy.rs` | `the_figures_by_group_are_those_of_the_buildings` |
| Disasters | Climate, ground, people and protection of a province; how grave a disaster is for the size of the country (#107) | `shocks/` | Risks in the shared tables of `shocks/` | `every_country_of_the_world_has_risks_and_protection` |
| Debt | Bills, bonds that fall due, rating and lenders | `finance/` | Published opening debts; `facts/economy.rs` | `every_country_opens_with_its_own_debt_rate_and_rating` |

`facts/` holds what was true on 1 January 2000, with the source beside each table. A table covers every country its source settles, and says what is missing. It describes the opening only: a rule must not ask it what a country is later.

`scripts/country_check.py` fails when code outside the catalogues names a country. `scripts/known_countries.txt` lists the older places that still do; it may only get shorter.

## Nothing is left behind

Most of what had to be cut from this repository was once useful: worlds kept so that old saves would open, the scripts that built them, and functions whose last caller was gone. To keep that from coming back:

- **Replacing includes removing.** The pull request that brings the new version takes out the old one, with its data, scripts, tests, settings and documentation. "Later" does not happen.
- **Old saves are no reason by themselves.** Keep an earlier world, rule set or save format only when the owner asks for it, and say in the code until when.
- **Extend what is there.** Look for a function, table or screen that already does the work before adding another. Nothing is built ahead for a feature that does not exist yet.
- **New rules are tested on the world people play**, not in a new world made for the test.
- **Warnings about unused code are answered by removing the code**, never with `allow(dead_code)`.

`scripts/unused_check.py` fails when no program reads a file in `data/`, when nothing uses or explains a script, when nothing else names a public item, when a warning about unused code is silenced, and when the number of worlds in `data/` changes without its limit, which may only go down. It compares names, so it does not notice code that only tests reach, or two things that do the same work. Look for those in the review.

## Native launch check

After the release build, run `python3 scripts/check_native_launch.py`. On Linux use a display or `xvfb-run -a -s "-screen 0 1600x1000x24" python3 scripts/check_native_launch.py` with Mesa/Vulkan and the X11 keyboard runtime (`libxkbcommon-x11-0` on Debian/Ubuntu) installed. The launcher uses an isolated temporary working directory, requires a nonuniform screenshot read back from the actual wgpu viewport and waits for a clean process exit. It refuses missing reports, failed exits, hangs and unexpected files. `--report NEWFILE.json` retains the platform, backend, adapter, dimensions and executable hash without overwriting existing evidence.

The underlying `desktop --developer --native-launch-check NEWFILE.json` mode opens the ordinary start screen with default preferences and the real map renderer, requests renderer readback and closes without starting or advancing a campaign. It writes its report only after the native event loop returns successfully. The `frames` counter records app updates, including any extra egui layout passes; it is not a GPU presentation or performance counter. Readiness comes from actual image readback and a clean exit. This is a launch check, not full interaction, installer or platform certification. The nightly workflow runs it on each supported operating system after full validation. A configured check is not a passing result; record observed platform outcomes separately.

## Documents and review

Keep requirements in `docs/implementation-order.md` synchronized with `docs/implementation-register.csv`. Preserve stable IDs and update the requirement count when adding or removing requirements. Keep source citations and evidence limitations explicit.

Before committing, run `python3 scripts/validate.py` for code, manifests, toolchain, validation or CI changes; use `--docs-only` for document-only edits. The document checks compare each requirement's ID, priority, subsystem, order and text between Markdown and CSV, summary counts, source counts, CSV structure and local Markdown file links. They do not verify remote URLs or Markdown fragment anchors. Review `git status --short` and the full diff, including new files, for unintended files or credentials. Keep build output and secrets ignored; keep `Cargo.lock` tracked.

Use descriptive commits and focused branches; do not rewrite shared history without authorization. After an authorized push, verify the remote commit and inspect the configured CI checks. Prefer a [stack of small pull requests](#stacked-pull-requests) to one large one. There is no release process yet; the [Packages workflow](docs/packaging.md) only keeps builds as artifacts.

## Issues

Search the open issues before opening one, and add to an existing issue if it covers the same thing. Use the [bug](.github/ISSUE_TEMPLATE/bug.md) or [feature](.github/ISSUE_TEMPLATE/feature.md) template. GitHub applies templates only in the browser, so an issue created through the API or a command needs the same headings and the type label added by hand.

Each issue gets one type label, `bug` or `enhancement`, and one priority label:

| Label | Meaning |
|---|---|
| `priority: high` | Do first: it hurts every campaign, or other work waits for it |
| `priority: medium` | Clearly improves the game; after the high ones |
| `priority: low` | Later: it waits for other work, or is polish |

These labels order the issues. They are separate from the priority numbers in the implementation register.

Link issues that depend on each other or belong together:

- **Blocked by**, GitHub's own relation, only when work cannot start before the other issue is closed. Name it under "Needs" as well.
- **Sub-issues** for the steps of a larger plan.
- **"See also"** in the text for everything else, with a few words on what connects them.

Close an issue when its main work is merged, and move what is left to a related issue or a new one. Close a duplicate with a link to the issue that stays, after moving over anything only the duplicate says.

## Pull requests and branch protection

`main` and `production` accept changes only through pull requests, and cannot be deleted or force-pushed. Both need every review conversation resolved, and both are squash-merged. A branch need not be up to date with its base. They differ in the status check they need:

| Branch | Purpose | Required check | What it runs |
|---|---|---|---|
| `main` | Daily work | **CI** | Quick checks on Linux, only for what changed |
| `production` | Released state | **Full validation** | Every test, release builds, long replays and native launch on Linux, macOS and Windows |

Auto-merge is available: turn it on for a pull request and it merges once its check passes and its conversations are resolved.

### CI on main

The **CI** check covers the same ground as `validate.py --quick` on Linux, and runs only what a change can affect:

| Files changed | What runs |
|---|---|
| Only `docs/` or Markdown | Document checks |
| Anything else, such as `crates/desktop` or `scripts` | Also data checks, formatting, Clippy, client tests and Rust docs |
| `crates/sim-core`, `crates/sim-tests`, `data`, the Cargo files, the toolchain or the CI workflow | Also the simulation tests, in parallel jobs |

Code that already passed is not tested again: each passing run is remembered by a hash of the files it covered, so a documentation commit on a pull request that already passed takes about a minute. A pull request sees its own passes and those of `main`. The longest simulation tests, `NIGHTLY` in `scripts/simulation_tests.py`, run only in the nightly full validation and when CI is started by hand. The parts of the others are balanced by `scripts/simulation_test_seconds.json`; when they drift apart, save their logs and run `python3 scripts/simulation_tests.py learn LOG...`. Start **Rust CI** by hand from the Actions tab to run everything regardless.

The **Full validation** workflow adds release builds, long replay and recovery checks, and native launch checks on Linux, macOS and Windows. It runs nightly when `main` has new commits, and does not block merging into `main`. Start it by hand from the Actions tab before merging changes to simulation rules, saves, replay or platform code.

### Stacked pull requests

Split work that has separable steps into a stack: the first branch starts from `main`, and each next one starts from the branch below it and uses that branch as its base. CI runs only on the pull request whose base is `main`, so turn on auto-merge only for that one.

A squash merge replaces the commits of the merged branch with one new commit, so the next branch still carries the old ones. After the bottom one merges, move the next branch to `main`, leaving those out:

```sh
git fetch origin
git rebase --onto origin/main MERGED_BRANCH NEXT_BRANCH
git push --force-with-lease origin NEXT_BRANCH
```

`MERGED_BRANCH` is the local branch that has just merged, as it was when it merged. If others work on the next branch, run `git merge origin/main` on it instead of rewriting it. Then set the base of its pull request to `main`, which starts CI. Repeat for each branch above.

### Releasing to production

Changes reach `production` only from `main`; fix a released problem on `main` first. Do not open a pull request from `main` itself: a squash merge does not record that `main` was merged, so the next release would conflict with the last. Instead make a release branch whose one commit gives `production` the exact files of `main`:

```sh
git fetch origin
git branch release/DATE "$(git commit-tree 'origin/main^{tree}' -p origin/production -m "Release main at $(git rev-parse --short origin/main)")"
git push origin release/DATE
```

Open its pull request with `production` as the base. Full validation takes up to several hours, so auto-merge is useful here.

### Rulesets

No approving review is required, so a sole maintainer can merge their own work. The rules are recorded in [`main.json`](.github/rulesets/main.json) and [`production.json`](.github/rulesets/production.json); GitHub does not read these files, so change the rulesets in the repository settings and the files together.
