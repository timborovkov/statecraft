"""Checks that what is left behind is found, and that what is used is left alone."""
import unittest

from unused_check import find_unused

USED = {
    "data/cities.json": None,
    "data/map/1.jpg": None,
    "data/synthetic-test.json": None,
    "scripts/build.py": "import helper\n",
    "scripts/helper.py": "",
    "docs/guide.md": "Run `scripts/build.py`.",
    "src/lib.rs": 'pub fn cities() { read("data/cities.json"); read("data/map"); read("../data/synthetic-test.json") }',
    "src/main.rs": "fn main() { cities() }",
}


class UnusedTests(unittest.TestCase):
    def test_what_is_used_is_left_alone(self):
        self.assertEqual(find_unused(USED, 1), [])

    def test_a_file_that_only_a_document_names_is_found(self):
        lines = find_unused({**USED, "data/old.json": None, "docs/old.md": "See data/old.json."}, 1)
        self.assertEqual(lines, ["data/old.json: no program reads it"])

    def test_a_script_that_only_names_itself_is_found(self):
        lines = find_unused({**USED, "scripts/old.py": '"""Run scripts/old.py."""'}, 1)
        self.assertEqual(lines, ["scripts/old.py: no program uses it and no document explains it"])

    def test_a_public_item_that_only_a_comment_names_is_found(self):
        lines = find_unused({**USED, "src/old.rs": "/// Like [`old_rule`].\npub(super) const fn old_rule() {}"}, 1)
        self.assertEqual(lines, ["src/old.rs: nothing uses `old_rule`"])

    def test_silencing_the_warning_is_found(self):
        for mark in ("#[allow(dead_code)]", "#![allow(clippy::all, unused_variables)]", '#[expect(dead_code, reason = "x")]'):
            self.assertEqual(len(find_unused({**USED, "src/old.rs": mark}, 1)), 1, mark)
        self.assertEqual(find_unused({**USED, "src/old.rs": 'x.expect("unused money")'}, 1), [])

    def test_worlds_may_only_become_fewer(self):
        self.assertIn("1 worlds instead of 0", find_unused(USED, 0)[0])
        self.assertIn("lower WORLDS", find_unused(USED, 2)[0])


if __name__ == "__main__":
    unittest.main()
