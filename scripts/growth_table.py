#!/usr/bin/env python3
"""Compare the growth of a campaign with published growth.

Reads files that `cargo run --release -p headless --example growth_table` wrote, one for each seed:

    python3 scripts/growth_table.py seed1.jsonl seed2.jsonl seed3.jsonl
"""

from __future__ import annotations

import json
import statistics
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SHOWN = "USA DEU JPN GBR FIN KOR CHN IND BRA RUS UKR POL SAU NGA IDN VNM TUR ZAF STP SRB".split()
GROUPS = [("under $800", 0, 800), ("$800 to 3,000", 800, 3000),
          ("$3,000 to 10,000", 3000, 10_000), ("over $10,000", 10_000, 10**9)]
PARTS = ("people", "buildings", "tools", "use")


def read(path: str) -> dict[str, dict[int, dict]]:
    lands: dict[str, dict[int, dict]] = {}
    for line in Path(path).read_text().splitlines():
        try:
            row = json.loads(line)
        except json.JSONDecodeError:
            continue  # The last line of a campaign that still runs.
        lands.setdefault(row["land"], {})[row["year"]] = row
    return lands


def yearly(rows: dict[int, dict], first: int, last: int) -> float:
    return 100 * ((rows[last]["real"] / rows[first]["real"]) ** (1 / (last - first)) - 1)


def span(values: list[float]) -> str:
    low, high = min(values), max(values)
    return f"{low:.1f} to {high:.1f}" if f"{low:.1f}" != f"{high:.1f}" else f"{low:.1f}"


def correlation(pairs: list[tuple[float, float]]) -> float:
    return statistics.correlation([p[0] for p in pairs], [p[1] for p in pairs])


def main() -> int:
    if len(sys.argv) < 2:
        print(__doc__)
        return 2
    runs = [read(path) for path in sys.argv[1:]]
    last = min(10, *(max(next(iter(run.values()))) for run in runs))
    first = 0
    facts = json.loads((ROOT / "data/economy-2000.json").read_text())["countries"]
    real = {code: v["check"]["growth0010"] / 100 for code, v in facts.items()
            if "growth0010" in v.get("check", {})}
    grew = {code: [yearly(run[code], first, last) for run in runs] for code in runs[0]}
    print(f"{len(runs)} campaigns, {last} years; growth in % a year\n")
    print("| Country | Game | Real | " + " | ".join(p.capitalize() for p in PARTS) + " |")
    print("|---|---|---|" + "---|" * len(PARTS))
    for code in (c for c in SHOWN if c in grew):
        parts = [
            statistics.mean(run[code][y]["account"][i] / 100
                            for run in runs for y in range(first + 2, last + 1))
            for i in range(1, 5)
        ]
        print(f"| {code} | {span(grew[code])} | {real.get(code, float('nan')):.1f} | "
              + " | ".join(f"{p:.1f}" for p in parts) + " |")
    print("\n| GDP a head | Countries | Game, median | Real, median | Lowest | Highest |\n|---|---|---|---|---|---|")
    known = [c for c in grew if c in real]
    head = {c: runs[0][c][0]["gdp"] * 52 / 1 / max(runs[0][c][0]["people"], 1) for c in known}
    for name, low, high in GROUPS:
        codes = [c for c in known if low <= head[c] < high]
        if not codes:
            continue
        medians = [statistics.median(grew[c][i] for c in codes) for i in range(len(runs))]
        everyone = [v for c in codes for v in grew[c]]
        print(f"| {name} | {len(codes)} | {span(medians)} | {statistics.median(real[c] for c in codes):.1f}"
              f" | {min(everyone):.1f} | {max(everyone):.1f} |")
    mean = {c: statistics.mean(grew[c]) for c in known}
    miss = [abs(mean[c] - real[c]) for c in known]
    print(f"\nCorrelation with real growth {correlation([(mean[c], real[c]) for c in known]):.2f}, "
          f"half within {statistics.median(miss):.1f} points")
    if len(runs) > 1:
        print(f"Between campaigns a country differs by {statistics.median(max(v) - min(v) for v in grew.values()):.1f} points at the median")
    worst = sorted(known, key=lambda c: mean[c] - real[c])
    show = lambda codes: ", ".join(f"{c} {mean[c]:.1f} ({real[c]:.1f})" for c in codes)
    print("Too slow:", show(worst[:12]))
    print("Too fast:", show(worst[::-1][:12]))
    years = range(max(next(iter(runs[0].values()))) + 1)
    world = [sum(run[y]["real"] for run in runs[0].values()) for y in years]
    print("World output, % of the opening:", " ".join(f"{100 * w / world[0]:.0f}" for w in world))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
