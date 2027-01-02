"""Find rules that name a country.

The game is a sandbox: a rule looks at a country's situation, never at its name (see "No
hardcoded countries" in CONTRIBUTING.md). Facts about a country belong in the catalogues
below, which one shared system reads for all of them. Everything else that names a country
is listed in known_countries.txt until it is replaced. The check fails when a place is not
on that list, and when the list still holds a place that is gone, so it can only shrink.
"""

import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
KNOWN = ROOT / "scripts" / "known_countries.txt"
STRATEGY = "crates/sim-core/src/strategy/"
KINDS = ("rule", "fact", "harmless")

# Tables of facts, where one string may list many countries: "ARG BRA PRY URY".
FACTS = (STRATEGY + "facts/", STRATEGY + "statecraft/org/data.rs")

# Catalogues: files and folders that hold facts, names and texts by country. An entry may
# name its country here; comparing with one is still a rule and still reported.
CATALOGUES = (
    "crates/desktop/src/names_2000.rs",
    "crates/desktop/src/map_labels.rs",
    "crates/desktop/src/guidance/briefs.rs",
    STRATEGY + "constitution/world_crowns.rs",
    *FACTS,
    STRATEGY + "focus/trees/",
    STRATEGY + "industry/goods.rs",
    STRATEGY + "politics/agitators.rs",
    STRATEGY + "politics/nations.rs",
    STRATEGY + "politics/party_data.rs",
    STRATEGY + "roster/",
    STRATEGY + "routes/lines.rs",
    STRATEGY + "routes/straits.rs",
    STRATEGY + "statecraft/embassies/people.rs",
    STRATEGY + "statecraft/flashpoints.rs",
    STRATEGY + "statecraft/interests.rs",
    STRATEGY + "stories/americas.rs",
    STRATEGY + "stories/answers.rs",
    STRATEGY + "stories/asia.rs",
    STRATEGY + "stories/britain.rs",
    STRATEGY + "stories/europe.rs",
    STRATEGY + "stories/mideast_africa.rs",
    STRATEGY + "stories/openings/written.rs",
    STRATEGY + "stories/places.rs",
    STRATEGY + "stories/russia.rs",
    STRATEGY + "stories/since.rs",
)
TEST_FILE = re.compile(r"(^|/)(tests?|examples)/|(^|/)\w*tests\.rs$")
STRING = re.compile(r'"((?:[^"\\]|\\.)*)"')
ITEM = re.compile(r"(?<!')\b(?:fn|const|static)\s+(?!fn\b)(\w+)")
# Lower-case words that begin like a country code: "can_trade" is not about Canada.
WORDS = {"and", "are", "can", "mar", "nor", "per"}
# Parts of invented names that would single out a country, besides the names in the data.
PEOPLES = (
    "American Argentine Brazilian British Britain Burmese Canadian Chinese Cuban Dutch Egyptian "
    "English French German Greek Indian Iranian Iraqi Israeli Italian Japanese Korean Mexican "
    "Pakistani Polish Russian Saudi Spanish Swedish Swiss Taiwanese Turkish Ukrainian Usa"
).split()


def country_codes():
    """Codes of every country of 2000 that the data files describe."""
    def load(name):
        return json.loads((ROOT / "data" / name).read_text(encoding="utf-8"))

    codes = {row["code"] for row in load("world-2000.json")["countries"]}
    codes |= {code for pair in load("world-provinces.json")["borders"] for code in pair}
    codes |= {row["id"] for row in load("initial-2000-grand-strategy.json")["countries"]}
    # Not independent in 2000, but the map or an organisation knows them.
    return codes | {"GRL", "HKG", "KOS", "MNE", "PLW", "TWN"}


def country_names():
    rows = json.loads((ROOT / "data/world-2000.json").read_text(encoding="utf-8"))["countries"]
    pack = json.loads((ROOT / "data/initial-2000-grand-strategy.json").read_text(encoding="utf-8"))
    return {row["name"] for row in rows} | {row["name"] for row in pack["countries"]}


def blank(match):
    return re.sub(r"[^\n]", " ", match.group())


def closing(text, start):
    """End of the bracket opened at `start`; strings must have been blanked."""
    pairs = {"(": ")", "[": "]", "{": "}"}
    stack = []
    for i in range(start, len(text)):
        if text[i] in pairs:
            stack.append(pairs[text[i]])
        elif stack and text[i] == stack[-1]:
            stack.pop()
            if not stack:
                return i
    return len(text)


def bare(source):
    """The source without comments, and the same with the contents of strings blanked."""
    out, code, i = [], [], 0
    token = re.compile(
        r'//[^\n]*|/\*.*?\*/|r(#+)".*?"\1|"(?:[^"\\]|\\.)*"|\'(?:[^\'\\\n]|\\[^\n]{1,8}?)\'', re.S)
    for m in token.finditer(source):
        out.append(source[i:m.start()])
        code.append(source[i:m.start()])
        if m.group().startswith("/"):
            out.append(blank(m))
            code.append(blank(m))
        else:
            out.append(m.group())
            code.append('"' + blank(m)[1:-1] + '"')
        i = m.end()
    return "".join(out) + source[i:], "".join(code) + source[i:]


def without_tests(text, code):
    """Blank the items that only exist in tests."""
    for m in re.finditer(r"#\[(?:cfg\(test\)|test)\]", code):
        if not code[m.start():m.end()].strip():
            continue  # Inside an item that is already blank.
        at = m.end()
        brace, semi = code.find("{", at), code.find(";", at)
        if semi != -1 and (brace == -1 or semi < brace):
            end = semi + 1
        else:
            end = closing(code, brace) + 1 if brace != -1 else len(code)
        hole = re.sub(r"[^\n]", " ", code[m.start():end])
        text = text[:m.start()] + hole + text[end:]
        code = code[:m.start()] + hole + code[end:]
    return text, code


def compared(code, start, end):
    """Whether the string at start..end is something a value is compared with."""
    if re.search(r"[=!]=\s*(?:Some\(\s*)?$", code[:start]) or re.match(r"\s*[=!]=", code[end:]):
        return True
    for m in re.finditer(r"matches!\s*\(", code[:start]):
        if closing(code, m.end() - 1) > end:
            return True
    # Innermost list around it: `["A", "B"].contains(..)`.
    depth = 0
    for i in range(start - 1, -1, -1):
        if code[i] in ")]}":
            depth += 1
        elif code[i] in "([{":
            if depth:
                depth -= 1
                continue
            if code[i] != "[":
                return False
            tail = code[closing(code, i) + 1:]
            return bool(re.match(r"\s*\.(?:contains|iter\(\)\s*\.(?:any|position))\(", tail))
    return False


def scan_text(path, source, codes, names=frozenset()):
    """Places in one file that name a country: {item: {code, ..}}."""
    text, code = without_tests(*bare(source))
    catalogue = any(path == c or (c.endswith("/") and path.startswith(c)) for c in CATALOGUES)
    lower = {c.lower(): c for c in codes if c.lower() not in WORDS}
    tables = [(m.start(), m.group().startswith(("const", "static"))) for m in ITEM.finditer(code)]
    items = [(m.start(), m.group(1)) for m in ITEM.finditer(code)]
    found = {}

    def add(at, what):
        name = next((n for s, n in reversed(items) if s <= at), "-")
        found.setdefault(name, set()).update(what)

    for m in STRING.finditer(text):
        # Quotes that the lexer above did not open a string with are not strings.
        if code[m.start()] != '"':
            continue
        value = m.group(1)
        words = value.split(" ")
        if all(w in codes for w in words):
            hits = set(words)
            joined = len(words) > 1
        elif (p := re.fullmatch(r"([A-Z]{3})[:.][\w.:-]+", value)) and p.group(1) in codes:
            hits, joined = {p.group(1)}, False
        elif (p := re.fullmatch(r"([a-z]{3})_\w+", value)) and p.group(1) in lower:
            hits, joined = {lower[p.group(1)]}, False
        elif value in names and re.match(r"\s*(?:\||=>)", code[m.end():]):
            hits, joined = {value}, False
        else:
            continue
        if joined and path.startswith(FACTS):
            joined = not next((table for s, table in reversed(tables) if s <= m.start()), False)
        if not catalogue or joined or compared(code, m.start(), m.end()):
            add(m.start(), hits)
    if not catalogue:
        parts = {p for n in names for p in n.split() if len(p) > 3 and p.isalpha()} & {
            n for n in names} | set(PEOPLES)
        declared = r"\b(?:fn|struct|enum|const|static|type|trait)\s+(\w+)|^\s+([A-Z]\w+)\s*(?:[,({]|=>)"
        for m in re.finditer(declared, code, re.M):
            name = m.group(1) or m.group(2)
            if name.endswith(("Ocean", "Sea")):
                continue
            pieces = {p.capitalize() for p in re.findall(r"[A-Z]?[a-z]+|[A-Z]+(?![a-z])", name)}
            if pieces & parts:
                add(m.start(), {name})
    return found


def test_modules(files):
    """Files that another file only includes in tests."""
    found = set()
    for file in files:
        for name in re.findall(r"#\[cfg\(test\)\]\s*mod (\w+);", file.read_text(encoding="utf-8")):
            home = file.parent if file.stem in ("mod", "lib", "main") else file.with_suffix("")
            found |= {home / f"{name}.rs", home / name / "mod.rs"}
    return found


def scan(root=ROOT):
    """Every place outside the tests: {(path, item): {code, ..}}."""
    codes, names = country_codes(), country_names()
    files = sorted((root / "crates").rglob("*.rs"))
    tests = test_modules(files)
    places = {}
    for file in files:
        path = file.relative_to(root).as_posix()
        if TEST_FILE.search(path) or file in tests:
            continue
        for item, what in scan_text(path, file.read_text(encoding="utf-8"), codes, names).items():
            places[path, item] = what
    return places


def read_known(text):
    known = {}
    for number, line in enumerate(text.splitlines(), 1):
        if not line.strip() or line.startswith("#"):
            continue
        fields = [f.strip() for f in line.split("|")]
        if len(fields) != 4 or fields[0] not in KINDS or not fields[3]:
            raise ValueError(f"known_countries.txt:{number}: expected kind | file | item | names")
        key = (fields[1], fields[2])
        if key in known:
            raise ValueError(f"known_countries.txt:{number}: {' '.join(key)} is listed twice")
        known[key] = (fields[0], set(fields[3].split()))
    return known


def differences(places, known):
    """Problems, in words: new places, and listed ones that are gone."""
    out = []
    for key in sorted(places.keys() | known.keys()):
        now = places.get(key, set())
        # A name of several words is written with underscores in the list.
        now = {n.replace(" ", "_") for n in now}
        listed = known.get(key, (None, set()))[1]
        where = f"{key[0]} ({key[1]})"
        if now - listed:
            out.append(f"{where} names {', '.join(sorted(now - listed))}")
        if listed - now:
            out.append(f"{where} no longer names {', '.join(sorted(listed - now))}: "
                       "take it off scripts/known_countries.txt")
    return out


def check_countries():
    problems = differences(scan(), read_known(KNOWN.read_text(encoding="utf-8")))
    if problems:
        raise ValueError(
            "No rule may name a country (see \"No hardcoded countries\" in CONTRIBUTING.md). "
            "Look at the country's situation, or put the fact in a shared catalogue:\n  "
            + "\n  ".join(problems))


if __name__ == "__main__":
    for (path, item), what in scan().items():
        print(f"{path} | {item} | {' '.join(sorted(n.replace(' ', '_') for n in what))}")
