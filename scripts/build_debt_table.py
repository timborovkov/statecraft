#!/usr/bin/env python3
"""Write data/world-debt-2000.json: what the smaller nations owed when 2000 began.

  python3 scripts/build_debt_table.py --source-dir DIR [--download]

`--download` first fetches the sources into DIR: the Global Debt Database and the World
Economic Outlook of the IMF, and the debtor reports of the World Bank. Nothing else is
read but the country codes of data/world-2000.json.

The debt is that of the end of 1999 or, where only that is published, of 2000, 1998 or
2001, from the first of these that knows the country:

  general   general government, Global Debt Database
  central   central government, Global Debt Database
  outlook   general government gross debt, World Economic Outlook
  bank      central government, World Development Indicators
  external  what the state owes abroad alone, International Debt Statistics
  estimated nothing is published; the value is a judgement written below

Of debt abroad the table keeps its part of the whole, and the interest and the principal
paid in 2000 as a part of what was owed. Uses only the standard library.
"""
import argparse
import json
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
YEARS = ["1999", "2000", "1998", "2001"]
IMF = "https://www.imf.org/external/datamapper/api/v1/"
BANK = "https://api.worldbank.org/v2/country/all/indicator/"
QUERY = "?format=json&date=1998:2001&per_page=2000"
SERIES = [
    ("general", "GG_DEBT_GDP"),
    ("central", "CG_DEBT_GDP"),
    ("outlook", "GGXWDG_NGDP"),
]
DEBTORS = (
    "https://api.worldbank.org/v2/sources/6/country/all/series/{}"
    "/counterpart-area/WLD/time/YR1998;YR1999;YR2000;YR2001?format=json&per_page=5000"
)
OWED = "DT.DOD.DPPG.CD"
INTEREST = "DT.INT.DPPG.CD"
REPAID = "DT.AMT.DPPG.CD"
CENTRAL = "GC.DOD.TOTL.GD.ZS"
OUTPUT = "NY.GDP.MKTP.CD"
# The first two were cut off from lenders and published nothing. Iraq owed far more than a year's
# output after two wars; Afghanistan owed Russia, whose claim was in dispute. East Timor
# under the United Nations had borrowed nothing.
ESTIMATES = {"AFG": 90, "IRQ": 240, "TLS": 0}


def fetch(folder):
    folder.mkdir(parents=True, exist_ok=True)
    wanted = [(code, IMF + code) for _, code in SERIES]
    wanted += [(c, DEBTORS.format(c)) for c in [OWED, INTEREST, REPAID]]
    wanted += [(c, BANK + c + QUERY) for c in [CENTRAL, OUTPUT]]
    for name, url in wanted:
        with urllib.request.urlopen(url, timeout=120) as answer:
            (folder / f"{name}.json").write_bytes(answer.read())


def imf(folder, code):
    values = json.loads((folder / f"{code}.json").read_text())["values"][code]
    return {c: {y: v for y, v in years.items() if y in YEARS} for c, years in values.items()}


def debtors(folder, code):
    answer = json.loads((folder / f"{code}.json").read_text())
    if answer["pages"] != 1:
        raise SystemExit(f"{code}: the answer has {answer['pages']} pages, one was expected")
    out = {}
    for row in answer["source"]["data"]:
        about = {v["concept"]: v["id"] for v in row["variable"]}
        if row["value"] is not None:
            out.setdefault(about["Country"], {})[about["Time"][2:]] = row["value"]
    return out


def bank(folder, code):
    head, rows = json.loads((folder / f"{code}.json").read_text())
    if head["pages"] != 1:
        raise SystemExit(f"{code}: the answer has {head['pages']} pages, one was expected")
    out = {}
    for row in rows:
        if row["value"] is not None:
            out.setdefault(row["countryiso3code"], {})[row["date"]] = row["value"]
    return out


def first(years):
    """The value of the best year and that year."""
    return next(((years[y], int(y)) for y in YEARS if years.get(y) is not None), None)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source-dir", type=Path, required=True)
    parser.add_argument("--download", action="store_true")
    args = parser.parse_args()
    if args.download:
        fetch(args.source_dir)
    series = [(name, imf(args.source_dir, code)) for name, code in SERIES]
    series.append(("bank", bank(args.source_dir, CENTRAL)))
    owed, interest, repaid = (debtors(args.source_dir, c) for c in [OWED, INTEREST, REPAID])
    output = bank(args.source_dir, OUTPUT)
    countries = json.loads((ROOT / "data/world-2000.json").read_text())["countries"]
    rows = []
    for code in sorted(c["code"] for c in countries):
        abroad = None
        year = next((y for y in YEARS[:2] if owed.get(code, {}).get(y)), None)
        if year and output.get(code, {}).get(year):
            abroad = 100 * owed[code][year] / output[code][year]
        found = next(
            ((name, *first(t[code])) for name, t in series if first(t.get(code, {}))), None
        )
        if found is None and abroad is not None:
            found = ("external", abroad, int(year))
        if found is None:
            rows.append({"code": code, "debt_pct": ESTIMATES[code], "source": "estimated"})
            continue
        source, percent, when = found
        row = {
            "code": code,
            "debt_pct": max(1, round(percent)),
            "source": source,
            "year": when,
        }
        paid = [t.get(code, {}).get("2000") for t in (interest, repaid)]
        if abroad is not None and None not in paid:
            row["foreign_pct"] = min(100, round(100 * abroad / max(percent, 1)))
            row["interest_bps"], row["repaid_bps"] = (
                round(10_000 * p / owed[code][year]) for p in paid
            )
        rows.append(row)
    table = {
        "sources": {
            "general, central": "IMF, Global Debt Database, " + IMF,
            "outlook": "IMF, World Economic Outlook, " + IMF,
            "bank": "World Bank, World Development Indicators, " + BANK + CENTRAL,
            "external, foreign_pct, interest_bps, repaid_bps": "World Bank, International "
            f"Debt Statistics, https://datatopics.worldbank.org/debt/ids/: {OWED}, {INTEREST}, {REPAID}",
            "estimated": "a judgement; see scripts/build_debt_table.py",
        },
        "read": "2026-12-31",
        "countries": rows,
    }
    lines = ",\n".join("  " + json.dumps(r) for r in rows)
    head = json.dumps({k: v for k, v in table.items() if k != "countries"}, indent=1)
    text = head[:-2] + ',\n "countries": [\n' + lines + "\n ]\n}\n"
    (ROOT / "data/world-debt-2000.json").write_text(text)


if __name__ == "__main__":
    main()
