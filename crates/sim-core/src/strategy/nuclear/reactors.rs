//! Whether a country may build new power stations with reactors: a law every government
//! can change, and the countries that barred them on 1 January 2000.
use super::*;
use std::sync::OnceLock;

simple_enum!(
    ReactorLaw { Allowed => "New reactors allowed", Barred => "No new reactors" }
);
impl ReactorLaw {
    pub(super) fn allowed(&self) -> bool {
        *self == Self::Allowed
    }
    pub(super) fn open() -> Self {
        Self::Allowed
    }
}
/// Why nothing new can be started under a bar.
pub(in crate::strategy) const REACTORS_BARRED: &str =
    "The law bars new reactors. You can change it under nuclear policy.";
/// Civil nuclear industry a country needs to design reactors of its own.
const REACTOR_INDUSTRY: i32 = 20;

#[derive(Deserialize)]
struct ReactorLaws {
    barred: Vec<ReactorBar>,
}
/// A bar in force on 1 January 2000 and where it is recorded.
#[derive(Deserialize)]
pub struct ReactorBar {
    pub code: String,
    pub by: String,
    pub source: String,
}
pub fn reactor_bars() -> &'static [ReactorBar] {
    static LAWS: OnceLock<ReactorLaws> = OnceLock::new();
    &LAWS
        .get_or_init(|| {
            serde_json::from_str(include_str!("../../../../../data/reactor-laws-2000.json"))
                .expect("the bundled reactor laws are valid")
        })
        .barred
}
pub(super) fn opening_reactor_law(code: &str) -> ReactorLaw {
    if reactor_bars().iter().any(|b| b.code == code) {
        ReactorLaw::Barred
    } else {
        ReactorLaw::Allowed
    }
}
impl World {
    pub fn reactor_law(&self, id: &CountryId) -> ReactorLaw {
        let known = self.st().nuclear.nations.get(id);
        known.map_or(ReactorLaw::Allowed, |n| n.policy.reactors)
    }
    /// Whether the laboratories of a country have a reason to design new reactors: the law
    /// allows building them, a civil industry exists and the state is not set on wind and sun.
    pub(in crate::strategy) fn wants_reactors(&self, id: &CountryId) -> bool {
        let known = self.st().nuclear.nations.get(id);
        known.is_some_and(|n| n.policy.reactors.allowed() && n.civil >= REACTOR_INDUSTRY)
            && self.law_in_force(id, LawCategory::Environment) != Statute::GreenTransition
    }
    /// A government that runs short of power lifts the bar, if it has an industry to build
    /// with and has not chosen a green transition.
    pub(in crate::strategy) fn ai_reactor_law(&mut self, content: &Content, id: &CountryId) {
        let industry = self.nuclear_nation(id).civil >= REACTOR_INDUSTRY;
        if industry
            && !self.reactor_law(id).allowed()
            && self.law_in_force(id, LawCategory::Environment) != Statute::GreenTransition
            && self.ai_chance(id, "reactor-law", 8)
        {
            let reactors = ReactorLaw::Allowed;
            self.nuclear_order(content, id, NuclearOrder::SetReactors { reactors });
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_bar_names_a_playable_country_an_act_and_a_source() {
        let content = Content::grand_strategy_world().unwrap();
        let bars = reactor_bars();
        assert!(bars.windows(2).all(|w| w[0].code < w[1].code));
        for b in bars {
            assert!(content.country(&CountryId(b.code.clone())).is_some());
            assert!(!b.by.is_empty() && b.source.starts_with("https://"));
        }
    }
}
