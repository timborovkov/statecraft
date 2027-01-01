//! The list of other countries: those that matter to this government first.
use super::*;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Sort {
    #[default]
    Closest,
    Opinion,
    Power,
    Name,
}
/// Why a country stands where it does in the list. Each stands once, in its first group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::grand) enum Circle {
    War,
    Near,
    Friends,
    Trade,
    Great,
    Rest,
}
impl Circle {
    fn label(self) -> &'static str {
        match self {
            Self::War => "At war with you",
            Self::Near => "Near you",
            Self::Friends => "Allies and rivals",
            Self::Trade => "Trade partners",
            Self::Great => "Great powers",
            Self::Rest => "Everyone else",
        }
    }
}
/// The strongest countries of the world, by rank.
const GREAT: usize = 8;
/// Sellers worth a place in the list beside those with an agreement.
const SELLERS: usize = 6;

/// Every other country, sorted into the groups that matter to the player's government.
pub(in crate::grand) fn circles(content: &Content, world: &World) -> Vec<(Circle, Vec<CountryId>)> {
    let (Some(state), Some(rules)) = (state(world), rules(content)) else {
        return vec![];
    };
    let me = &world.player;
    let ranking: Vec<CountryId> = (world.power_ranking(content).into_iter())
        .map(|s| s.country)
        .filter(|c| c != me)
        .collect();
    let near = rules.nearby(me);
    let great: Vec<CountryId> = ranking.iter().take(GREAT).cloned().collect();
    // Agreements first, then those who sell what the country uses most of.
    let mut partners = state.partners(me, Pact::Trade);
    partners.sort_by_key(|c| std::cmp::Reverse(world.trade_value(content, me, c)));
    for d in world.reliance(content, me) {
        if partners.len() >= SELLERS {
            break;
        }
        if !partners.contains(&d.seller) {
            partners.push(d.seller);
        }
    }
    let close = |c: &CountryId| {
        let bound = |x: &CountryId, y: &CountryId| {
            state.nations.get(x).and_then(|n| n.overlord.as_ref()) == Some(y)
                || state.statecraft.is_rival(x, y)
        };
        state.has_pact(me, c, Pact::Alliance)
            || state.has_pact(me, c, Pact::Sanctions)
            || bound(me, c)
            || bound(c, me)
            || !(-24..40).contains(&state.opinion(me, c))
    };
    let circle = |c: &CountryId| match () {
        () if state.at_war(me, c) => Circle::War,
        () if near.contains(c) => Circle::Near,
        () if close(c) => Circle::Friends,
        () if partners.contains(c) => Circle::Trade,
        () if great.contains(c) => Circle::Great,
        () => Circle::Rest,
    };
    let mut groups: Vec<(Circle, Vec<CountryId>)> = [
        Circle::War,
        Circle::Near,
        Circle::Friends,
        Circle::Trade,
        Circle::Great,
        Circle::Rest,
    ]
    .map(|c| (c, vec![]))
    .into();
    for c in ranking {
        let kind = circle(&c);
        let group = groups.iter_mut().find(|(k, _)| *k == kind);
        group.expect("every circle has a group").1.push(c);
    }
    groups.retain(|(_, list)| !list.is_empty());
    groups
}

/// Something worked out from the world, and kept until a day passes or an order is given.
#[derive(Default)]
pub(in crate::grand) struct Kept<T> {
    key: Option<(CountryId, u64, u32, usize)>,
    value: T,
}
impl<T> Kept<T> {
    pub(in crate::grand) fn get(&mut self, world: &World, make: impl FnOnce() -> T) -> &T {
        let key = (
            world.player.clone(),
            world.seed,
            world.day.units(),
            world.journal.len(),
        );
        if self.key.as_ref() != Some(&key) {
            self.value = make();
            self.key = Some(key);
        }
        &self.value
    }
}
/// A field that narrows a list of countries by name.
pub(in crate::grand) fn search(ui: &mut Ui, query: &mut String) {
    ui.add(
        egui::TextEdit::singleline(query)
            .hint_text("Find a country")
            .desired_width(f32::INFINITY),
    );
}
pub(in crate::grand) fn found(content: &Content, query: &str, id: &CountryId) -> bool {
    let query = query.trim().to_lowercase();
    name_of(content, &id.0).to_lowercase().contains(&query)
}

#[derive(Default)]
pub(super) struct Table {
    sort: Sort,
    query: String,
    /// Show the many countries with no special tie.
    all: bool,
    circles: Kept<Vec<(Circle, Vec<CountryId>)>>,
}
impl Table {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
    ) -> Option<Outcome> {
        let me = &world.player;
        let ranking = world.power_ranking(content);
        theme::section(ui, "Relations with the powers");
        pacts_in_force(ui, state, me);
        search(ui, &mut self.query);
        let mut outcome = None;
        let circles = self.circles.get(world, || circles(content, world));
        let mut rows = |ui: &mut Ui, list: &[CountryId]| {
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                for other in list {
                    if row_of(ui, content, state, me, other, &ranking) {
                        outcome = Some(Outcome::OpenDiplomacy(other.clone()));
                    }
                }
            });
        };
        let everyone = || circles.iter().flat_map(|(_, list)| list).cloned();
        if !self.query.trim().is_empty() {
            let list: Vec<_> = everyone()
                .filter(|c| found(content, &self.query, c))
                .collect();
            if list.is_empty() {
                note(ui, "No country has this name.");
            }
            rows(ui, &list);
            return outcome;
        }
        tabs(
            ui,
            &mut self.sort,
            &[
                (Sort::Closest, "Closest"),
                (Sort::Opinion, "By opinion"),
                (Sort::Power, "By power"),
                (Sort::Name, "By name"),
            ],
        );
        if self.sort == Sort::Closest {
            for (circle, list) in circles {
                let label = if *circle == Circle::Rest {
                    format!("{} ({})", circle.label(), list.len())
                } else {
                    circle.label().to_owned()
                };
                theme::section(ui, &label);
                if *circle != Circle::Rest || self.all {
                    rows(ui, list);
                } else if material::text_button(ui, true, "Show them", 13.0).clicked() {
                    self.all = true;
                }
            }
            return outcome;
        }
        let mut others: Vec<_> = everyone().collect();
        match self.sort {
            Sort::Closest => {}
            Sort::Opinion => {
                others.sort_by_key(|c| (std::cmp::Reverse(state.opinion(me, c)), c.clone()));
            }
            Sort::Power => {
                let place = |id: &CountryId| rank_of(&ranking, id).map_or(usize::MAX, |r| r.0);
                others.sort_by_key(|c| (place(c), c.clone()));
            }
            Sort::Name => others.sort_by_key(|c| name_of(content, &c.0)),
        }
        rows(ui, &others);
        outcome
    }
}
fn pacts_in_force(ui: &mut Ui, state: &StrategyState, me: &CountryId) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        for (pact, one, many) in [
            (Pact::Alliance, "ally", "allies"),
            (Pact::Trade, "trade partner", "trade partners"),
            (
                Pact::Nonaggression,
                "non-aggression pact",
                "non-aggression pacts",
            ),
            (Pact::Sanctions, "sanctions regime", "sanctions regimes"),
        ] {
            let n = state.partners(me, pact).len();
            if n > 0 {
                let (name, color) = pact_icon(pact);
                let word = if n == 1 { one } else { many };
                chip(ui, name, &format!("{n} {word}"), color);
            }
        }
    });
}
/// One country: flag, name, standing, opinion and pacts. True when it is clicked.
fn row_of(
    ui: &mut Ui,
    content: &Content,
    state: &StrategyState,
    me: &CountryId,
    other: &CountryId,
    ranking: &[PowerScore],
) -> bool {
    let opinion = state.opinion(me, other);
    let name = name_of(content, &other.0);
    let war = state.at_war(me, other);
    let (rect, response) = row(ui, 36.0, &name, false);
    let p = ui.painter();
    let y = rect.center().y;
    if war {
        p.rect_filled(
            Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())),
            0.0,
            BAD,
        );
    }
    paint_flag(
        ui.ctx(),
        p,
        Rect::from_center_size(Pos2::new(rect.left() + 28.0, y), Vec2::new(32.0, 24.0)),
        &other.0,
    );
    let name_width = (rect.width() * 0.26).clamp(92.0, 140.0);
    let left = rect.left() + 54.0;
    line(
        p,
        Pos2::new(left, rect.top() + 4.0),
        Align2::LEFT_TOP,
        &name,
        bold(14.5),
        PARCHMENT,
        name_width,
    );
    let standing = if war {
        "At war".to_owned()
    } else {
        match rank_of(ranking, other) {
            Some((position, _)) => {
                format!("{} power", ordinal(position))
            }
            None => opinion_word(opinion).to_owned(),
        }
    };
    line(
        p,
        Pos2::new(left, rect.bottom() - 4.0),
        Align2::LEFT_BOTTOM,
        &standing,
        body(12.0),
        if war { BAD } else { MUTED },
        name_width,
    );
    let icons = 88.0;
    let bar = Rect::from_x_y_ranges(
        left + name_width + 6.0..=rect.right() - icons - 42.0,
        y - 5.0..=y + 5.0,
    );
    opinion_bar(p, bar, opinion);
    p.text(
        Pos2::new(bar.right() + 36.0, y),
        Align2::RIGHT_CENTER,
        theme::signed(i64::from(opinion)),
        bold(14.0),
        opinion_color(opinion),
    );
    let mut x = rect.right() - 13.0;
    let relation = state.relation(me, other);
    for pact in relation.map_or(&[][..], |r| &r.pacts).iter().rev() {
        let (name, color) = pact_icon(*pact);
        glyph(p, Pos2::new(x, y), name, 17.0, color);
        x -= 21.0;
    }
    let response = response.on_hover_ui(|ui| {
        ui.set_max_width(260.0);
        ui.label(RichText::new(&name).font(display(16.0)).color(BRASS_BRIGHT));
        ui.label(
            RichText::new(format!(
                "{} ({})",
                opinion_word(opinion),
                theme::signed(i64::from(opinion))
            ))
            .color(opinion_color(opinion)),
        );
        if let Some(relation) = relation {
            for pact in &relation.pacts {
                ui.label(pact.label());
            }
        }
        note(ui, "Click to open diplomacy.");
    });
    response.clicked()
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::{expect, panel};
    use super::*;

    fn world(content: &Content, player: &str) -> World {
        World::new(content, id(player), 3).unwrap()
    }
    #[test]
    fn every_other_country_stands_once_in_the_first_group_it_belongs_to() {
        let content = Content::grand_strategy_world().unwrap();
        // An island, a landlocked state, one at war, a great power and a small coastal one.
        for player in ["FJI", "PRY", "ETH", "CHN", "CUB", "DJI"] {
            let world = world(&content, player);
            let state = state(&world).unwrap();
            let groups = circles(&content, &world);
            let mut all: Vec<_> = groups.iter().flat_map(|(_, list)| list).collect();
            assert_eq!(all.len(), state.nations.len() - 1, "{player}");
            all.sort();
            all.dedup();
            assert_eq!(all.len(), state.nations.len() - 1, "{player}");
            let of = |circle| {
                let group = groups.iter().find(|(c, _)| *c == circle);
                group.map_or(vec![], |(_, list)| list.clone())
            };
            for foe in of(Circle::War) {
                assert!(state.at_war(&world.player, &foe), "{player}: {foe:?}");
            }
            let near = of(Circle::Near).len() + of(Circle::War).len();
            assert!((4..=18).contains(&near), "{player}: {near}");
            // The groups on show are a short list; the many others are folded away.
            let shown = all.len() - of(Circle::Rest).len();
            assert!(shown < 60, "{player}: {shown}");
        }
        let at_war = world(&content, "ETH");
        assert_eq!(
            circles(&content, &at_war)[0],
            (Circle::War, vec![id("ERI")])
        );
    }
    #[test]
    fn a_search_finds_a_country_wherever_it_stands() {
        let content = Content::grand_strategy_world().unwrap();
        let world = world(&content, "FJI");
        let state = state(&world).unwrap();
        let words = |query: &str| {
            let mut table = Table {
                query: query.into(),
                ..Default::default()
            };
            panel(420.0, |ui| {
                table.show(ui, &content, &world, state);
            })
        };
        expect(&words(""), &["Near you", "Great powers", "Everyone else ("]);
        let found = words("  parag");
        expect(&found, &["Paraguay"]);
        assert!(!found.iter().any(|w| w == "Near you"), "{found:?}");
        expect(&words("atlantis"), &["No country has this name"]);
    }
}
