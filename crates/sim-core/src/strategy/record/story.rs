//! The history of the player's rule as plain text, to read and to share.
use super::super::views::name;
use super::*;
use std::fmt::Write;

impl TermReview {
    /// One line about how the term ended.
    pub fn ending(&self) -> String {
        match &self.vote {
            Some(v) => format!(
                "{} {} first with {}.{}% of the vote.",
                v.winner,
                if v.held {
                    "comes in"
                } else {
                    "takes over as the strongest party and comes in"
                },
                v.share / 10,
                v.share % 10
            ),
            None => format!("{}.", self.end.label()),
        }
    }
    /// "2 promises kept, 1 broken", if there were any.
    pub fn promises(&self) -> Option<String> {
        let many = |n: u32| if n == 1 { "promise" } else { "promises" };
        match (self.kept, self.broken) {
            (0, 0) => None,
            (k, 0) => Some(format!("{k} {} kept, none broken.", many(k))),
            (0, b) => Some(format!("{b} {} broken, none kept.", many(b))),
            (k, b) => Some(format!("{k} {} kept, {b} broken.", many(k))),
        }
    }
}
impl RuleChange {
    /// "better", "worse" or "about the same".
    pub fn word(&self) -> &'static str {
        match (self.better(), self.worse()) {
            (true, _) => "better",
            (_, true) => "worse",
            _ => "about the same",
        }
    }
}
impl World {
    /// The history of the player's rule in every country led so far.
    pub fn rule_story(&self, content: &Content) -> String {
        let mut out = String::new();
        let reigns = self.strategy.as_ref().map_or(&[][..], |s| &s.record.reigns);
        for r in reigns {
            if !out.is_empty() {
                out.push('\n');
            }
            self.tell_reign(content, r, &mut out);
        }
        out
    }
    fn tell_reign(&self, content: &Content, r: &Reign, out: &mut String) {
        let until = r.ended.unwrap_or(self.day);
        let place = name(content, &r.country);
        // Writing to a string cannot fail.
        let _ = writeln!(out, "{}", place.to_uppercase());
        let _ = writeln!(out, "{} to {}", spelled(r.began), spelled(until));
        let first = &r.years[0];
        let look = if r.ended.is_some() {
            r.years.last().expect("a look").clone()
        } else {
            self.rule_year(content, &r.country)
        };
        if until.units() >= r.began.units() + 30 {
            let _ = writeln!(out, "\nThen and now");
            for c in first.changes_to(&look) {
                let m = c.measure;
                let _ = writeln!(
                    out,
                    "- {}: from {} to {}",
                    m.label(),
                    m.show(c.from),
                    m.show(c.to)
                );
            }
        }
        let _ = writeln!(out, "\nWhat happened");
        if r.turning.is_empty() {
            let _ = writeln!(out, "- Nothing that will be in the history books yet.");
        }
        for t in &r.turning {
            let _ = writeln!(out, "- {}: {}", spelled(t.day), t.text);
        }
        for t in &r.reviews {
            let page = t.page();
            let _ = writeln!(
                out,
                "\nTerm {}, {} to {}\n{}: \"{}\"\n{}",
                t.number,
                spelled(t.began),
                spelled(t.ended),
                page.paper,
                page.headline,
                page.verdict
            );
            if let Some(p) = page.private {
                let _ = writeln!(out, "What people say at home: \"{p}\"");
            }
            let _ = writeln!(out, "{}: \"{}\"", page.speaker, page.rival);
            let _ = writeln!(out, "{}", with_articles(&t.ending()));
            if let Some(p) = t.promises() {
                let _ = writeln!(out, "{p}");
            }
        }
    }
}
