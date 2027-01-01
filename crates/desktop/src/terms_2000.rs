//! Since when the leaders of 1 January 2000 were in office.
//!
//! The rules count time from the first day of the campaign, so a term that began earlier has
//! no day there. This table gives it for display. It is keyed by the leader as well as the
//! country, so a pack that opens with somebody else shows no wrong day.
use std::{collections::BTreeMap, sync::OnceLock};

#[derive(serde::Deserialize)]
struct Table {
    sources: BTreeMap<String, String>,
    terms: Vec<Term>,
}
#[derive(serde::Deserialize)]
struct Term {
    country: String,
    holder: String,
    /// 1997-05-02
    since: String,
    source: String,
}

fn table() -> &'static BTreeMap<String, Term> {
    static TABLE: OnceLock<BTreeMap<String, Term>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let table: Table = serde_json::from_str(include_str!("../../../data/terms-2000.json"))
            .expect("bundled terms of office");
        for term in &table.terms {
            assert!(
                table.sources.contains_key(&term.source),
                "{}: unknown source",
                term.country
            );
        }
        table
            .terms
            .into_iter()
            .map(|term| (term.country.clone(), term))
            .collect()
    })
}

/// The day this leader took office, if the leader held it on 1 January 2000.
pub fn since(country: &str, holder: &str) -> Option<&'static str> {
    let term = table().get(country)?;
    (term.holder == holder).then_some(term.since.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim_core::Content;

    #[test]
    fn every_leader_of_the_opening_has_a_day_of_taking_office() {
        let content = Content::grand_strategy_world().unwrap();
        let missing: Vec<_> = content
            .countries
            .iter()
            .filter(|c| since(&c.id.0, &c.executive).is_none())
            .map(|c| c.id.0.as_str())
            .collect();
        // Nobody held an office there: the country opens without a central government.
        assert_eq!(missing, ["SOM"]);
        assert_eq!(table().len() + missing.len(), content.countries.len());
        for (code, term) in table() {
            let date = &term.since;
            assert!(
                date.len() == 10 && ("1950-01-01"..="2000-01-01").contains(&date.as_str()),
                "{code}: {date}"
            );
            assert!(!crate::theme::long_date_of(date).contains(" 0 "));
        }
    }

    #[test]
    fn another_leader_gets_no_day() {
        assert_eq!(since("GBR", "Tony Blair"), Some("1997-05-02"));
        assert_eq!(since("GBR", "William Hague"), None);
        assert_eq!(since("AUR", "Tony Blair"), None);
    }
}
