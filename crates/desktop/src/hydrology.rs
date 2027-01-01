//! Generalized physical reference features, independent of country picking and simulation.
use crate::geometry::Polygon;
use eframe::egui::{self, Color32, Painter, Pos2, Rect, Stroke};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Feature {
    pub id: String,
    pub name: String,
    pub alternate_name: String,
    pub scalerank: u8,
}
#[derive(Deserialize)]
struct RawLake {
    #[serde(flatten)]
    feature: Feature,
    polygons: Vec<Vec<Vec<[f32; 2]>>>,
}
#[derive(Deserialize)]
struct River {
    #[serde(flatten)]
    feature: Feature,
    parts: Vec<Vec<[f32; 2]>>,
}
#[derive(Deserialize)]
struct RawAtlas {
    lakes: Vec<RawLake>,
    rivers: Vec<River>,
}
struct Lake {
    feature: Feature,
    polygons: Vec<Polygon>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaterKind {
    Lake,
    River,
}
impl WaterKind {
    fn label(self) -> &'static str {
        match self {
            Self::Lake => "lake",
            Self::River => "river",
        }
    }
}
#[derive(Clone, Debug)]
pub struct ReferenceMatch {
    pub id: String,
    pub name: String,
    pub alternate_name: String,
    pub kind: WaterKind,
    /// Geographic longitude/latitude bounds, unrelated to country authority.
    pub bounds: Rect,
}
pub struct Hydrology {
    lakes: Vec<Lake>,
    rivers: Vec<River>,
}
impl Hydrology {
    pub fn bundled() -> Self {
        let raw: RawAtlas = serde_json::from_str(include_str!("../../../data/hydrology-110m.json"))
            .expect("bundled physical reference geometry");
        Self {
            lakes: raw
                .lakes
                .into_iter()
                .map(|lake| Lake {
                    feature: lake.feature,
                    polygons: lake.polygons.into_iter().map(Polygon::new).collect(),
                })
                .collect(),
            rivers: raw.rivers,
        }
    }
    pub fn paint(
        &self,
        painter: &Painter,
        project: impl Fn([f32; 2]) -> Pos2,
        lakes: bool,
        rivers: bool,
    ) {
        if lakes {
            let mut mesh = egui::Mesh::default();
            for lake in &self.lakes {
                for polygon in &lake.polygons {
                    let base = mesh.vertices.len() as u32;
                    for point in &polygon.points {
                        mesh.colored_vertex(project(*point), Color32::from_rgb(20, 57, 77));
                    }
                    for index in &polygon.triangles {
                        mesh.indices.push(base + *index as u32);
                    }
                }
            }
            painter.add(egui::Shape::mesh(mesh));
        }
        if rivers {
            for river in &self.rivers {
                for part in &river.parts {
                    painter.add(egui::Shape::line(
                        part.iter().map(|p| project(*p)).collect(),
                        Stroke::new(
                            if river.feature.scalerank <= 1 {
                                1.2_f32
                            } else {
                                0.9_f32
                            },
                            Color32::from_rgb(91, 151, 181),
                        ),
                    ));
                }
            }
        }
    }
    pub fn matches(&self, query: &str) -> Vec<ReferenceMatch> {
        let query = search_key(query);
        let matches = |feature: &Feature, kind: WaterKind| {
            let haystack = search_key(&format!(
                "{} {} {} {}",
                feature.name,
                feature.alternate_name,
                feature.id,
                kind.label()
            ));
            query.split_whitespace().all(|term| haystack.contains(term))
        };
        let entry = |feature: &Feature, kind, bounds| ReferenceMatch {
            id: feature.id.clone(),
            name: feature.name.clone(),
            alternate_name: feature.alternate_name.clone(),
            kind,
            bounds,
        };
        let mut result = Vec::new();
        for lake in &self.lakes {
            if matches(&lake.feature, WaterKind::Lake) {
                let bounds = bounds(lake.polygons.iter().flat_map(|p| p.points.iter().copied()));
                result.push(entry(&lake.feature, WaterKind::Lake, bounds));
            }
        }
        for river in &self.rivers {
            if matches(&river.feature, WaterKind::River) {
                let bounds = bounds(river.parts.iter().flat_map(|part| part.iter().copied()));
                result.push(entry(&river.feature, WaterKind::River, bounds));
            }
        }
        result.sort_by(|a, b| {
            search_key(&a.name)
                .cmp(&search_key(&b.name))
                .then_with(|| a.id.cmp(&b.id))
        });
        result
    }
}
// Match Latin-label accents without changing the attributed display/source names.
pub(crate) fn search_key(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ā' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'ē' => 'e',
            'í' | 'ì' | 'î' | 'ï' | 'ī' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'ō' => 'o',
            'ú' | 'ù' | 'û' | 'ü' | 'ū' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            _ => c,
        })
        .collect()
}
fn bounds(points: impl Iterator<Item = [f32; 2]>) -> Rect {
    let mut bounds = Rect::NOTHING;
    for p in points {
        bounds.extend_with(Pos2::new(p[0], p[1]));
    }
    bounds
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reference_search_matches_aliases_accents_ids_and_separate_named_segments() {
        let h = Hydrology::bundled();
        assert_eq!(h.matches("").len(), 39);
        for (query, expected) in [
            ("PARANA", "Paraná"),
            ("vanern", "Vänern"),
            ("lake balkhash", "Balqash Köli"),
            ("RIVER-0012", "Amazon"),
        ] {
            let found = h.matches(query);
            assert_eq!(found.len(), 1, "{query}");
            assert_eq!(found[0].name, expected);
            assert!(found[0].bounds.is_finite() && found[0].bounds.is_positive());
        }
        let peace = h.matches("  river   peace ");
        assert_eq!(peace.len(), 2);
        assert_ne!(peace[0].id, peace[1].id);
        assert_ne!(peace[0].bounds, peace[1].bounds);
        assert!(h.matches("not a recorded feature").is_empty());
        assert_eq!(
            h.matches("lake balkhash")[0].name,
            "Balqash Köli",
            "search normalization must preserve source labels"
        );
    }
    #[test]
    fn water_features_keep_their_parts_apart() {
        let h = Hydrology::bundled();
        assert_eq!((h.lakes.len(), h.rivers.len()), (25, 14));
        assert_eq!(
            h.rivers
                .iter()
                .filter(|r| r.feature.name == "Peace")
                .count(),
            2,
            "separate source features must not join across gaps"
        );
        for lake in &h.lakes {
            assert!(!lake.feature.name.contains("\\r"));
            for polygon in &lake.polygons {
                assert!(!polygon.triangles.is_empty());
            }
        }
        for river in &h.rivers {
            for part in &river.parts {
                assert!(
                    part.windows(2)
                        .all(|p| (p[0][0] - p[1][0]).abs() <= 180.001 && p[0] != p[1])
                );
            }
        }
    }
}
