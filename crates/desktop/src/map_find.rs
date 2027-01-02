//! One search for everything with a name on the map: countries, cities, regions, lakes
//! and rivers.
use super::*;
use crate::{
    administrative::ReferenceDivisionId,
    hydrology::{ReferenceMatch, WaterKind, search_key},
    names_2000::answers_to,
    reference_atlas::{Atlas, FeatureId, SettlementId},
};

enum Goal {
    Country(FeatureId, String),
    City(SettlementId, [f32; 2]),
    Region(ReferenceDivisionId),
    Water(ReferenceMatch),
}
struct Hit {
    name: String,
    /// What kind of place it is. Countries need no explanation.
    about: String,
    goal: Goal,
}
#[derive(Default)]
pub(super) struct Finder {
    query: String,
    /// Results with the search they belong to.
    found: Option<(String, Vec<Hit>)>,
}

impl WorldMap {
    fn find_places(&self, content: &Content, atlas: Option<&Atlas>, query: &str) -> Vec<Hit> {
        let query = search_key(query.trim());
        let (countries, cities) =
            atlas.map_or((&[][..], &[][..]), |a| (&a.countries[..], &a.cities[..]));
        let country = |id: &FeatureId| {
            let found = countries.iter().find(|c| c.id == *id);
            found.map_or("", |c| c.name.as_str())
        };
        let mut hits: Vec<Hit> = countries
            .iter()
            .filter(|c| answers_to(&c.name, &c.later, &query) || search_key(&c.code) == query)
            .map(|c| Hit {
                name: c.name.clone(),
                about: String::new(),
                goal: Goal::Country(c.id.clone(), c.code.clone()),
            })
            .collect();
        if query.chars().count() >= 2 {
            hits.extend(
                cities
                    .iter()
                    .filter(|c| answers_to(&c.name, &c.later, &query))
                    .map(|c| Hit {
                        name: c.name.clone(),
                        about: format!("city, {}", country(&c.country)),
                        goal: Goal::City(c.id.clone(), c.position),
                    }),
            );
            hits.extend(
                (self.administrative.matches(content, &query).into_iter()).map(|d| Hit {
                    name: d.display_name().to_owned(),
                    about: content
                        .country(&d.country)
                        .map_or_else(String::new, |c| format!("region, {}", c.name)),
                    goal: Goal::Region(d.id.clone()),
                }),
            );
            hits.extend(
                (self.hydrology.matches(&query).into_iter()).map(|water| Hit {
                    name: water.name.clone(),
                    about: match water.kind {
                        WaterKind::Lake => "lake".into(),
                        WaterKind::River => "river".into(),
                    },
                    goal: Goal::Water(water),
                }),
            );
        }
        // The best match leads, because Enter goes there. Countries come first among equals.
        hits.sort_by_cached_key(|hit| {
            let name = search_key(&hit.name);
            let rank = match name.find(&query) {
                Some(0) if name.len() == query.len() => 0,
                Some(0) => 1,
                Some(_) => 2,
                None => 3,
            };
            let kind = match hit.goal {
                Goal::Country(..) => 0,
                Goal::City(..) => 1,
                Goal::Region(_) => 2,
                Goal::Water(_) => 3,
            };
            (rank, kind, name)
        });
        hits
    }
    /// The search field with its results. `opened` starts a new search.
    pub(super) fn place_search(
        &mut self,
        ui: &mut egui::Ui,
        content: &Content,
        atlas: Option<&Atlas>,
        selected: &mut CountryId,
        opened: bool,
    ) {
        if opened {
            self.finder = Finder::default();
        }
        ui.set_width(290.0);
        let edit = ui.add(
            egui::TextEdit::singleline(&mut self.finder.query)
                // Enter goes to the first result and must not reach the game.
                .return_key(None)
                .desired_width(f32::INFINITY)
                .hint_text("Country, city, region, lake or river"),
        );
        if opened {
            edit.request_focus();
        }
        let query = self.finder.query.clone();
        let hits = match self.finder.found.take() {
            Some((searched, hits)) if searched == query => hits,
            _ => self.find_places(content, atlas, &query),
        };
        let enter = edit.has_focus()
            && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
        let mut chosen = (enter && !query.trim().is_empty() && !hits.is_empty()).then_some(0);
        if hits.is_empty() {
            ui.label("Nothing of that name.");
        }
        let mut scroll = egui::ScrollArea::vertical()
            .id_salt("place_search_results")
            .max_height(240.0);
        if edit.changed() {
            scroll = scroll.vertical_scroll_offset(0.0);
        }
        let row = ui.spacing().interact_size.y;
        scroll.show_rows(ui, row, hits.len(), |ui, range| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
            ui.set_width(ui.available_width());
            for i in range {
                let hit = &hits[i];
                let text = if hit.about.is_empty() {
                    hit.name.clone()
                } else {
                    format!("{} · {}", hit.name, hit.about)
                };
                if ui.selectable_label(false, text).clicked() {
                    chosen = Some(i);
                }
            }
        });
        if let Some(hit) = chosen.and_then(|i| hits.get(i)) {
            self.visit(content, &hit.goal, selected);
            ui.close();
        }
        self.finder.found = Some((query, hits));
    }
    fn visit(&mut self, content: &Content, goal: &Goal, selected: &mut CountryId) {
        // The inspection box describes the place found now, not the one before.
        self.canvas.water = None;
        self.selected_division = None;
        self.reference_selection = None;
        match goal {
            Goal::Country(id, code) => {
                self.reference_selection = Some(ReferenceSelection::Country(id.clone()));
                self.focus_code(content, code);
                let id = CountryId(code.clone());
                if content.country(&id).is_some() {
                    *selected = id;
                }
            }
            Goal::City(id, position) => {
                self.reference_selection = Some(ReferenceSelection::City(id.clone()));
                self.focus(position[0], position[1], 10.0);
                self.cities = true;
            }
            Goal::Region(id) => {
                let Some(division) = self.administrative.division(id) else {
                    return;
                };
                let bounds = division.focus_bounds;
                *selected = division.country.clone();
                self.frame_bounds(bounds);
                self.select_country(selected);
                self.selected_division = Some(id.clone());
                self.divisions = true;
            }
            Goal::Water(water) => {
                self.frame_bounds(water.bounds);
                match water.kind {
                    WaterKind::Lake => self.lakes = true,
                    WaterKind::River => self.rivers = true,
                }
                self.canvas.water = Some(water.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_search_finds_every_kind_of_place_with_the_best_match_first() {
        let content = Content::grand_strategy_world().unwrap();
        let (atlas, _, _) = Atlas::load().unwrap();
        let mut map = WorldMap::new();
        let first = |map: &WorldMap, query: &str| {
            let hits = map.find_places(&content, Some(&atlas), query);
            let hit = hits.into_iter().next();
            hit.unwrap_or_else(|| panic!("{query} is not found"))
        };
        for (query, name) in [
            ("kenya", "Kenya"),
            ("FJI", "Fiji"),
            ("nairobi", "Nairobi"),
            ("amazon", "Amazon"),
            ("lake superior", "Lake Superior"),
            ("bavaria", "Bayern"),
        ] {
            assert_eq!(first(&map, query).name, name);
        }
        assert!(
            map.find_places(&content, Some(&atlas), "zzzz").is_empty(),
            "nothing has that name"
        );
        let mut selected = CountryId("KEN".into());
        map.visit(&content, &first(&map, "amazon").goal, &mut selected);
        assert!(map.rivers && map.canvas.water.is_some() && selected.0 == "KEN");
        map.visit(&content, &first(&map, "bavaria").goal, &mut selected);
        assert!(map.selected_division.is_some() && map.canvas.water.is_none());
        assert_eq!(selected.0, "DEU");
        map.visit(&content, &first(&map, "fiji").goal, &mut selected);
        assert_eq!(selected.0, "FJI");
        // Each find replaces the one before, whatever kinds of place they are.
        let places = ["lake superior", "bavaria", "nairobi", "fiji"];
        for before in places {
            for now in places.into_iter().filter(|p| *p != before) {
                map.visit(&content, &first(&map, before).goal, &mut selected);
                map.visit(&content, &first(&map, now).goal, &mut selected);
                let shown = (
                    map.canvas.water.is_some(),
                    map.selected_division.is_some(),
                    map.reference_selection.is_some(),
                );
                let only = (
                    now == "lake superior",
                    now == "bavaria",
                    now == "nairobi" || now == "fiji",
                );
                assert_eq!(shown, only, "{before}, then {now}");
            }
        }
    }
}
