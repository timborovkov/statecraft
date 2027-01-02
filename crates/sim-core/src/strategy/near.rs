//! Which countries a government meets first, from the map.
use super::provinces::province_distance;
use super::*;

/// How many countries count as near where few or none share a land border.
const CLOSE: usize = 5;

impl StrategyDefinition {
    /// Countries across a land border, then the closest ones until there are five. An
    /// island has only the second kind.
    pub fn nearby(&self, id: &CountryId) -> Vec<CountryId> {
        let places = |id: &CountryId| -> Vec<[i32; 2]> {
            let mine = province_profiles().iter().filter(|p| &p.country == id);
            mine.map(|p| p.at).collect()
        };
        let home = places(id);
        let mut list: Vec<(bool, i64, &CountryId)> = (self.nations.iter())
            .map(|n| &n.country)
            .filter(|c| *c != id)
            .map(|c| {
                let apart = (places(c).iter())
                    .flat_map(|a| home.iter().map(|b| province_distance(*a, *b)))
                    .min()
                    .unwrap_or(i64::MAX);
                let border = self.adjacent(id, c) || self.adjacent(c, id);
                (!border, apart, c)
            })
            .collect();
        list.sort();
        let across = list.iter().take_while(|(sea, ..)| !sea).count();
        let close = list.iter().take(across.max(CLOSE));
        close.map(|(.., c)| (*c).clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn near_countries_are_those_across_the_border_or_the_water() {
        let content = Content::grand_strategy_world().unwrap();
        let rules = content.strategy.as_ref().unwrap();
        for (code, near) in [
            ("FJI", vec!["TON", "VUT"]),
            ("MLT", vec!["ITA", "TUN"]),
            ("PRY", vec!["ARG", "BOL", "BRA"]),
            ("ETH", vec!["DJI", "ERI", "KEN", "SDN", "SOM"]),
            ("GBR", vec!["IRL", "FRA"]),
            ("CHN", vec!["IND", "MNG", "RUS", "VNM", "PRK"]),
            ("USA", vec!["CAN", "MEX"]),
            ("TUR", vec!["GRC", "SYR", "IRN", "BGR"]),
        ] {
            let list = rules.nearby(&CountryId(code.into()));
            assert!((CLOSE..=16).contains(&list.len()), "{code}: {list:?}");
            for other in near {
                assert!(list.iter().any(|c| c.0 == other), "{code}: {list:?}");
            }
        }
    }
}
