//! What it costs to give up.
//!
//! Whoever was attacked and gives up gets the war that was declared on it. Whoever began the war
//! and gives up pays by how badly it stands: what the winner's position buys at the peace table,
//! and never less than the deal that was still to be had on the same day. The same rules hold
//! for every country and for the player. Prices and limits are those of [`super::peace`].
use super::super::views::money_text;
use super::*;

impl World {
    /// Terms of a victory that the loser did not price: the aim of the war, and land the winner
    /// once lost and now holds again.
    pub(in crate::strategy) fn dictated_terms(
        &self,
        content: &Content,
        war: &War,
        winner: &CountryId,
    ) -> Vec<Demand> {
        let loser = war.opponent(winner);
        let first = match self.first_term(war, winner) {
            // A victor who can no longer hold a client still wins the argument.
            Demand::Goal(WarGoal::Client) if self.client_legal(content, winner, loser).is_err() => {
                Demand::Goal(WarGoal::Humiliate)
            }
            aim => aim,
        };
        std::iter::once(first)
            .chain(self.reclaimed_ground(content, winner, loser))
            .collect()
    }
    /// What a government that gives up today has to sign.
    pub fn surrender_terms(&self, content: &Content, war: &War, loser: &CountryId) -> Vec<Demand> {
        let winner = war.opponent(loser);
        if &war.attacker != loser {
            return self.dictated_terms(content, war, winner);
        }
        let price = |d: &Demand| self.term_price(content, war, winner, d);
        // What the position buys, and the price at which the winner would have made peace.
        let position = (self.peace_budget(content, war, winner)).max(war.score_for(winner));
        let asked = self.settlement_acceptance(content, war, loser, &[], &[]);
        let purse = position.max(-asked.score());
        let (deal_goals, mut terms): (Vec<Demand>, Vec<Demand>) = self
            .lightest_concessions(content, war, loser)
            .unwrap_or_default()
            .into_iter()
            .partition(|d| matches!(d, Demand::Goal(_)));
        // A neighbour wants quiet on the border, a distant country its money back. Nobody can
        // collect from a state that is bankrupt.
        let near = (content.strategy.as_ref()).is_some_and(|r| r.adjacent(winner, loser));
        let (money, arms) = (
            Demand::Goal(WarGoal::Reparations),
            Demand::Goal(WarGoal::Disarm),
        );
        let hard = match (self.in_default(loser), near) {
            (true, _) => vec![arms],
            (_, true) => vec![arms, money],
            _ => vec![money, arms],
        };
        let shame = price(&Demand::Goal(WarGoal::Humiliate));
        let bought = hard
            .into_iter()
            .find(|d| (shame..=position).contains(&price(d)));
        let first = self.first_term(war, winner);
        let aim = Some(&first).filter(|d| matches!(d, Demand::Goal(_)));
        let goal = (deal_goals.into_iter().chain(bought))
            .chain(aim.cloned())
            .max_by_key(|d| price(d));
        let fits = |terms: &[Demand], more: &Demand| {
            let mut next = terms.to_vec();
            next.push(more.clone());
            self.settlement_legal(content, winner, loser, &next, &[])
                .is_ok()
        };
        // The deal, the defeat itself and the winner's own land come first, whatever they cost.
        let due = (goal.into_iter().chain([first]))
            .chain(self.reclaimed_ground(content, winner, loser))
            .filter(|d| !matches!(d, Demand::CedeProvince { province } if self.is_seat(loser, province)));
        for d in due {
            let second =
                matches!(d, Demand::Goal(_)) && terms.iter().any(|t| matches!(t, Demand::Goal(_)));
            if !second && fits(&terms, &d) {
                terms.push(d);
            }
        }
        for wish in self.peace_wishes(content, war, winner) {
            let spent: i32 = terms.iter().map(price).sum();
            let barred = match &wish {
                Demand::Goal(_) => true,
                Demand::CedeProvince { province } => self.is_seat(loser, province),
                Demand::Withdraw { state } => !self.matters_to(winner, state),
                _ => false,
            };
            if !barred && spent + price(&wish) <= purse && fits(&terms, &wish) {
                terms.push(wish);
            }
        }
        terms.sort_by_key(|d| !matches!(d, Demand::Goal(_)));
        terms
    }
    fn is_seat(&self, of: &CountryId, province: &str) -> bool {
        seat_province(of) == Some(province) || self.last_province_of_all(province)
    }
    /// One side gives up, and the other writes the peace.
    pub(in crate::strategy) fn surrender(
        &mut self,
        content: &Content,
        id: u64,
        loser: &CountryId,
        manner: &str,
    ) {
        let Some(war) = self.st().war(id) else {
            return;
        };
        let winner = war.opponent(loser).clone();
        let terms = (self.surrender_terms(content, war, loser).into_iter())
            .map(|d| (winner.clone(), loser.clone(), d))
            .collect();
        let verdict = Verdict {
            winner: Some(winner),
            terms,
        };
        self.settle_war(content, id, &verdict, manner);
    }
    /// A term as the country that signs it feels it.
    pub(in crate::strategy) fn given_text(
        &self,
        content: &Content,
        giver: &CountryId,
        demand: &Demand,
    ) -> String {
        let term = match demand {
            Demand::Goal(WarGoal::Humiliate) => "a public humiliation".into(),
            _ => self.demand_within(content, demand),
        };
        let share = |bps: i32| money_text(self.bps(content, giver, bps));
        let cost = match demand {
            Demand::Goal(WarGoal::Humiliate) => "−12 prestige".into(),
            Demand::Goal(WarGoal::Reparations) => format!("about {} at once", share(300)),
            Demand::Goal(WarGoal::Disarm) => {
                "−40% of all forces, and no new ones for five years".into()
            }
            Demand::Tribute => format!("about {} a year", share(TRIBUTE_BPS)),
            _ => return format!("You give: {}", term),
        };
        format!("You give: {} ({cost})", term)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAIRS: [(&str, &str); 6] = [
        ("PAK", "IRN"),
        ("CHN", "JPN"),
        ("IND", "PAK"),
        ("USA", "IRN"),
        ("NGA", "CMR"),
        ("TCD", "SDN"),
    ];
    fn id(code: &str) -> CountryId {
        CountryId(code.into())
    }
    /// A war between two countries in which the attacker stands as told.
    fn at_war(content: &Content, a: &str, d: &str, score: i32, tired: i32) -> (World, u64) {
        let mut world = World::new(content, id("BRA"), 1).unwrap();
        world.start_war(content, &id(a), &id(d), WarGoal::Reparations);
        let war = world.st().wars.last().unwrap().id;
        // The first day settles what a declaration changes, such as sanctions.
        world.advance(content, crate::DaySpan::new(1)).unwrap();
        for w in world.st_mut().wars.iter_mut().filter(|w| w.id == war) {
            w.score = score;
        }
        world.nation_mut(&id(a)).exhaustion = tired;
        (world, war)
    }
    fn worth(w: &World, content: &Content, war: &War, taker: &CountryId, all: &[Demand]) -> i32 {
        (all.iter())
            .map(|d| w.term_price(content, war, taker, d))
            .sum()
    }

    #[test]
    fn surrender_never_costs_less_than_the_deal_on_offer() {
        let content = Content::grand_strategy_world().unwrap();
        let mut deals = 0;
        for (a, d) in PAIRS {
            let (mut world, number) = at_war(&content, a, d, 0, 0);
            for (score, tired) in (0..=20).flat_map(|s| [0, 40, 80].map(|t| (-5 * s, t))) {
                for defender in [0, 60] {
                    let why = format!("{a} against {d}, {score}, {tired}, {defender}");
                    for w in world.st_mut().wars.iter_mut().filter(|w| w.id == number) {
                        w.score = score;
                    }
                    world.nation_mut(&id(a)).exhaustion = tired;
                    world.nation_mut(&id(d)).exhaustion = defender;
                    let war = world.st().war(number).unwrap();
                    let (loser, winner) = (id(a), id(d));
                    let terms = world.surrender_terms(&content, war, &loser);
                    let legal = world.settlement_legal(&content, &winner, &loser, &terms, &[]);
                    assert_eq!(legal, Ok(()), "{why}: {terms:?}");
                    assert!(!terms.is_empty(), "{why}");
                    for t in &terms {
                        assert_ne!(*t, Demand::Goal(WarGoal::Client), "{why}");
                        if let Demand::CedeProvince { province } = t {
                            assert_ne!(seat_province(&loser), Some(province.as_str()), "{why}");
                        }
                    }
                    let Some(deal) = world.lightest_concessions(&content, war, &loser) else {
                        continue;
                    };
                    deals += usize::from(!deal.is_empty());
                    let (paid, asked) = (
                        worth(&world, &content, war, &winner, &terms),
                        worth(&world, &content, war, &winner, &deal),
                    );
                    assert!(paid >= asked, "{why}: {terms:?} for {deal:?}");
                    // Whatever the deal would have taken is taken, one war aim apart.
                    let goal = |d: &&Demand| matches!(d, Demand::Goal(_));
                    for t in deal.iter().filter(|d| !goal(d)) {
                        assert!(terms.contains(t), "{why}: {t:?} in {terms:?}");
                    }
                }
            }
        }
        assert!(deals > 50, "only {deals} positions with a deal to compare");
    }

    #[test]
    fn the_worse_an_attacker_stands_the_more_it_pays() {
        let content = Content::grand_strategy_world().unwrap();
        for (a, d) in PAIRS {
            let paid = |score: i32| {
                let (world, number) = at_war(&content, a, d, score, 50);
                let war = world.st().war(number).unwrap();
                let terms = world.surrender_terms(&content, war, &id(a));
                (worth(&world, &content, war, &id(d), &terms), terms)
            };
            let (close, beaten) = (paid(-10), paid(-90));
            assert!(close.0 < beaten.0, "{a} against {d}");
            let hard = |t: &Demand| {
                matches!(
                    t,
                    Demand::Goal(WarGoal::Reparations | WarGoal::Disarm)
                        | Demand::Cede { .. }
                        | Demand::CedeProvince { .. }
                )
            };
            assert!(beaten.1.iter().any(hard), "{a} against {d}: {:?}", beaten.1);
        }
    }

    #[test]
    fn a_war_that_was_begun_and_lost_is_answered_for_at_home() {
        let content = Content::grand_strategy_world().unwrap();
        for (a, d) in PAIRS {
            let after = |loser: &str, score: i32| {
                let (mut world, number) = at_war(&content, a, d, score, 50);
                let before = world.countries[&id(loser)].approval;
                let lines = world.defeat_lines(world.st().war(number).unwrap(), &id(loser));
                world.surrender(&content, number, &id(loser), "Surrender");
                world.validate(&content).unwrap();
                let now = world.countries[&id(loser)].approval;
                let p = world.polity(&id(loser));
                let defeats = p.memories.iter().filter(|m| m.reason == "The lost war");
                // One memory for each of four topics: the blow is not counted twice.
                assert_eq!(defeats.count(), 4, "{loser}");
                (before - now, p.legitimacy, lines)
            };
            let (slight, heavy, attacked) = (after(a, -10), after(a, -90), after(d, 90));
            assert!(slight.0 > 0 && slight.0 <= heavy.0, "{a} against {d}");
            assert!(slight.1 >= heavy.1, "{a} against {d}");
            assert!(heavy.2.iter().any(|l| l.contains("approval")));
            assert_eq!(attacked.0, 0, "{d} was attacked");
            assert!(!attacked.2.iter().any(|l| l.contains("approval")));
        }
    }
}
