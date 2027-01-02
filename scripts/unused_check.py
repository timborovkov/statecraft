"""Find what was left behind: files nobody reads and functions nobody calls.

A change that replaces something also removes the old version (see "Nothing is left behind" in
CONTRIBUTING.md). The compiler reports unused code only inside a crate, so `pub` hides it. This
check looks at names over the whole repository. It cannot tell that code is reached only by
tests, or that two things do the same work; that is for the review.
"""

from collections import Counter
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]

# Worlds in data/ that tests or `--content` load, beside the tables of the played world. The
# number may only go down: new rules are tested on the world people play.
WORLDS = 51
WORLD = re.compile(r"data/(initial|synthetic)-[^/]*\.json")

# Files that no program reads, and why they stay.
RECORDS = {
    "data/README.md": "describes the folder",
    "data/reference-observations.json": "source of published figures in the worlds",
    "data/starter-observations.json": "source of published figures in the worlds",
}
CODE = (".rs", ".py", ".toml", ".yml")
COMMENT = re.compile(r"//.*")
NAME = re.compile(r"[\w.-]+")
ITEM = re.compile(
    r"\bpub(?:\([^)]*\))?\s+(?:const\s+|async\s+|unsafe\s+)*(?:fn|const|static|struct|enum|trait|type)\s+(\w+)"
)
SILENCED = re.compile(r"(?<![.\w])(?:allow|expect)\s*\([^)]*\b(?:dead_code|unused\w*)\b")


def find_unused(files, worlds=WORLDS):
    """`files` maps every path of the repository to its text, or to None where it is not read."""
    code = {path: text for path, text in files.items() if text is not None and path.endswith(CODE)}
    named = {path: set(NAME.findall(text)) for path, text in code.items()}
    pages = {path: set(NAME.findall(text)) for path, text in files.items() if text is not None and path.endswith(".md")}
    found = []

    def elsewhere(path, names, where):
        return any(other != path and names & words for other, words in where.items())

    # A folder in data/ counts as one: its files are listed in a manifest.
    for path in sorted({"/".join(p.split("/")[:2]) for p in files if p.startswith("data/")}):
        if path not in RECORDS and not elsewhere(path, {path.split("/")[1]}, named):
            found.append(f"{path}: no program reads it")
    for path in sorted(p for p in files if p.startswith("scripts/")):
        name = path.split("/")[-1]
        # A module is imported by its bare name. A tool run by hand is explained in a document.
        if not elsewhere(path, {name, name.removesuffix(".py")}, {**named, **pages}):
            found.append(f"{path}: no program uses it and no document explains it")

    rust = {path: COMMENT.sub("", text) for path, text in code.items() if path.endswith(".rs")}
    used = Counter(word for text in rust.values() for word in re.findall(r"\w+", text))
    for path, text in sorted(rust.items()):
        found += [f"{path}: nothing uses `{m[1]}`" for m in ITEM.finditer(text) if used[m[1]] == 1]
        if SILENCED.search(text):
            found.append(f"{path}: silences the warning about unused code; remove the code instead")

    count = sum(bool(WORLD.fullmatch(path)) for path in files)
    if count > worlds:
        found.append(f"data/: {count} worlds instead of {worlds}; test new rules on the played world")
    elif count < worlds:
        found.append(f"data/: only {count} worlds are left; lower WORLDS in scripts/unused_check.py")
    return found


def read_files():
    listed = subprocess.run(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
        cwd=ROOT, check=True, capture_output=True,
    ).stdout.decode("utf-8")
    paths = [path for path in listed.split("\0") if path and (ROOT / path).is_file()]
    return {
        path: (ROOT / path).read_text(encoding="utf-8") if path.endswith((*CODE, ".md")) else None
        for path in paths
    }


def check_unused():
    found = find_unused(read_files())
    if found:
        raise ValueError("Left behind, remove it (see CONTRIBUTING.md):\n  " + "\n  ".join(found))


if __name__ == "__main__":
    for line in find_unused(read_files()):
        print(line)
