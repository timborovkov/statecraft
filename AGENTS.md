# Project instructions

- This repository contains research and an evolving Rust game (`sim-core`, `headless`, `desktop`). Consult the requirement register and development progress before claiming a feature or milestone is complete. Keep setup separate from implementation of game systems; add dependencies only when needed for requested work.
- The intended game is written in Rust for macOS, Linux and Windows, with government/country control and a default 2000 start.
- Dictatorships, single-party states, ideologies and other regime configurations are core systems, not optional expansions.
- The game is a sandbox in which every playable country counts equally. Never hardcode a country: no rule, type, branch or feature may single one out. A country's own flavour comes from data in systems that all countries share, and gameplay work is done only when it works for every playable country. See [No hardcoded countries](CONTRIBUTING.md#no-hardcoded-countries).
- Leave nothing behind. A change that replaces something also removes the old version with its data, scripts, tests and documentation, in the same pull request. Keep an old world, rule set or save format only when the user asks for it. Never silence a warning about unused code. See [Nothing is left behind](CONTRIBUTING.md#nothing-is-left-behind).
- Leave nothing behind. A change that replaces something also removes the old version with its data, scripts, tests and documentation, in the same pull request. Keep an old world, rule set or save format only when the user asks for it. Never silence a warning about unused code. See [Nothing is left behind](CONTRIBUTING.md#nothing-is-left-behind).
- Preserve the requested format: priority-ordered implementation requirements plus technical overview; do not add schedules or workload estimates unless asked.
- Preserve existing requirement IDs. Keep the Markdown specification, CSV requirement register and README counts consistent.
- Distinguish sourced historical facts, advertised game features, roadmap intentions and original design proposals. Preserve coverage limitations and citations.
- Preserve the existing Markdown documents and their local links.
- Follow CONTRIBUTING.md: inspect changes, run appropriate validation, review git status and diff, and verify remote state after an authorized push. Use its documented Cargo commands for Rust changes.
- Prefer stacked pull requests: split work with separable steps into small ones, each based on the one below. Follow the Stacked pull requests section of CONTRIBUTING.md.
- When creating an issue, always use the matching template in `.github/ISSUE_TEMPLATE/`, also through the API or a command, where GitHub does not apply it: keep its headings, leaving out only sections that do not apply, and set its type label and one priority label. Follow the Issues section of CONTRIBUTING.md for duplicates, links and closing.
- When interacting with Cloudflare, use the cf CLI unless the project has a Wrangler configuration file.
