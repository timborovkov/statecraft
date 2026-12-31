"""Checks that rules naming a country are found, and that catalogues and tests are left alone."""
import unittest

from country_check import KNOWN, STRATEGY, differences, read_known, scan, scan_text

CODES = {"FRA", "GBR", "IRN", "USA"}
NAMES = frozenset({"France", "Saudi Arabia", "United States"})
RULES = STRATEGY + "war.rs"
CATALOGUE = STRATEGY + "stories/asia.rs"


def found(source, path=RULES):
    return scan_text(path, source, CODES, NAMES)


class CountryTests(unittest.TestCase):
    def test_every_way_to_name_a_country_in_a_rule_is_found(self):
        for body in ('if id.0 == "GBR" { 1 }', 'matches!(id.0.as_str(), "GBR" | "XXX")', '["GBR"].contains(&c)',
                     'chosen(Nation("GBR"))',
                     'match c { "GBR" => 2, _ => 1 }', '"GBR XXX GBR".len()+f("GBR")', 'party("GBR:labour")',
                     'province("GBR.scotland")', 'done("gbr_devolution")'):
            self.assertEqual(found(f"fn rule(id: &CountryId) {{ {body} }}"), {"rule": {"GBR"}}, body)
        self.assertEqual(found('const RICH: &str = "GBR USA";'), {"RICH": {"GBR", "USA"}})
        self.assertEqual(found('fn a() { match n { "United States" => 1 } }'), {"a": {"United States"}})

    def test_types_and_functions_named_after_a_country_are_found(self):
        self.assertEqual(found("enum Ambition {\n    BritishUnion,\n    Growth,\n}"), {"-": {"BritishUnion"}})
        self.assertEqual(found("fn french_reform() {}"), {"french_reform": {"french_reform"}})
        self.assertEqual(found("enum Sea {\n    SouthChinaSea,\n}"), {})

    def test_a_country_of_the_data_is_no_rule(self):
        for source in ('fn f() { "gbr"; "can_trade"; "XXX"; "Great Britain" }', '// if id.0 == "GBR"\nfn f() {}',
                       "fn f<'a>(x: &'a str) -> char { '\"' }"):
            self.assertEqual(found(source), {}, source)

    def test_tests_may_name_countries_and_do_not_hide_what_follows(self):
        source = """
#[cfg(test)]
#[test]
fn check() { assert!(rule("GBR")) }
fn rule(c: &str) -> bool { c == "FRA" }
#[cfg(test)]
mod tests {
    #[test]
    fn other() { rule("USA"); }
}
"""
        self.assertEqual(found(source), {"rule": {"FRA"}})

    def test_catalogues_hold_facts_but_no_comparisons(self):
        self.assertEqual(found('static S: &[Chain] = &[chain("tea", Nation("GBR"))];', CATALOGUE), {})
        self.assertEqual(found('fn size(c: &str) -> i32 { match c { "GBR" => 3, _ => 1 } }', CATALOGUE), {})
        self.assertEqual(found('fn f(c: &str) -> bool { c == "GBR" }', CATALOGUE), {"f": {"GBR"}})
        self.assertEqual(found('fn f(c: &str) -> bool { ["GBR", "FRA"].contains(&c) }', CATALOGUE), {"f": {"FRA", "GBR"}})

    def test_only_a_table_of_facts_lists_countries_in_one_string(self):
        table, facts = 'const UNION: &str = "GBR FRA";', STRATEGY + "facts/world.rs"
        self.assertEqual(found(table, facts), {})
        self.assertEqual(found(table, CATALOGUE), {"UNION": {"FRA", "GBR"}})
        self.assertEqual(found('fn f(c: &str) -> bool { among("GBR FRA", c) }', facts), {"f": {"FRA", "GBR"}})

    def test_the_list_can_only_shrink(self):
        known = read_known("# note\n\nrule | a.rs | f | GBR USA\nfact | b.rs | T | FRA\n")
        self.assertEqual(differences({("a.rs", "f"): {"GBR", "USA"}, ("b.rs", "T"): {"FRA"}}, known), [])
        self.assertEqual(len(differences({("a.rs", "f"): {"GBR", "IRN", "USA"}, ("b.rs", "T"): {"FRA"}}, known)), 1)
        self.assertIn("take it off", differences({("a.rs", "f"): {"GBR", "USA"}}, known)[0])
        with self.assertRaises(ValueError):
            read_known("rule | a.rs | f | GBR\nfact | a.rs | f | FRA")
        with self.assertRaises(ValueError):
            read_known("maybe | a.rs | f | GBR")

    def test_the_real_list_is_up_to_date(self):
        self.assertEqual(differences(scan(), read_known(KNOWN.read_text(encoding="utf-8"))), [])


if __name__ == "__main__":
    unittest.main()
