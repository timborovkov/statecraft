#[path = "map_alive.rs"]
mod alive;
#[path = "map_canvas.rs"]
mod canvas;
#[path = "map_cities.rs"]
mod cities;
#[path = "map_disputed.rs"]
mod disputed;
#[path = "map_field.rs"]
pub(crate) mod field;
#[path = "map_find.rs"]
mod find;
#[path = "map_labels.rs"]
pub(crate) mod labels;
#[path = "map_life.rs"]
mod life;
#[path = "map_miniature.rs"]
mod miniature;
#[path = "map_motion.rs"]
mod motion;
#[path = "map_presentation.rs"]
mod presentation;
#[path = "map_provinces.rs"]
mod provinces;
#[path = "map_routes.rs"]
pub(crate) mod routes;
#[path = "map_tones.rs"]
mod tones;
#[path = "map_trade.rs"]
mod trade;
#[path = "map_war.rs"]
mod war;
pub use canvas::{MapClick, Preview};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
pub use miniature::HEIGHT as MINIATURE_HEIGHT;
pub use motion::Comfort;
use sim_core::{
    Content, CountryId, PlayerView, PublicCountryReport, PublishedObservation, Viewer, World,
};
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub longitude: f32,
    pub latitude: f32,
    pub zoom: f32,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            longitude: 0.0,
            latitude: 0.0,
            zoom: 1.0,
        }
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Layer {
    Countries,
    Terrain,
    Spheres,
    Relations,
    Lens(crate::grand::lens::Lens),
    Approval,
    Needs,
    Debt,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum ReportTime {
    #[default]
    Latest,
    Published(u32),
}
impl ReportTime {
    fn for_layer(self, layer: Layer) -> Self {
        if !layer.statistical() {
            Self::Latest
        } else {
            self
        }
    }
    fn release(self, report: &PublicCountryReport) -> Option<&PublishedObservation> {
        match self {
            Self::Latest => report.latest.as_ref(),
            Self::Published(day) => report
                .history
                .iter()
                .filter(|release| release.day <= sim_core::CampaignDay::new(day))
                .max_by_key(|release| release.day),
        }
    }
    fn dates(view: Option<&PlayerView>) -> Vec<u32> {
        let Some(view) = view else {
            return Vec::new();
        };
        view.reports
            .values()
            .flat_map(|report| report.history.iter().map(|release| release.day))
            .filter(|day| *day <= view.day)
            .map(sim_core::CampaignDay::units)
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect()
    }
    fn normalize(&mut self, dates: &[u32]) {
        if let Self::Published(day) = *self
            && dates.binary_search(&day).is_err()
        {
            *self = Self::Latest;
        }
    }
    fn picker(&mut self, ui: &mut egui::Ui, dates: &[u32]) {
        ui.add_enabled_ui(!dates.is_empty(), |ui| {
            egui::ComboBox::from_label("Statistics")
                .selected_text(match *self { Self::Latest => "Latest releases".into(), Self::Published(day) => format!("As of {}", sim_core::date(sim_core::CampaignDay::new(day))) })
                .show_ui(ui, |ui| {
                    ui.selectable_value(self, Self::Latest, "Latest releases");
                    for day in dates.iter().rev() {
                        ui.selectable_value(self, Self::Published(*day), format!("Published {}", sim_core::date(sim_core::CampaignDay::new(*day))));
                    }
                }).response.on_hover_text("Changes the displayed statistical releases. Campaign time follows the time controls.");
        });
    }
}
impl Layer {
    /// Coloured from dated public releases.
    fn statistical(self) -> bool {
        matches!(self, Self::Approval | Self::Needs | Self::Debt)
    }
    fn icon(self) -> &'static str {
        match self {
            Self::Countries => "flag",
            Self::Terrain => "mountains",
            Self::Spheres => "globe",
            Self::Relations => "handshake",
            Self::Lens(lens) => lens.icon(),
            Self::Approval => "smiley",
            Self::Needs => "package",
            Self::Debt => "coins",
        }
    }
    fn about(self) -> &'static str {
        match self {
            Self::Countries => "Governments and their territories.",
            Self::Terrain => "Physical relief and land cover.",
            Self::Spheres => {
                "Whose influence leads in each regional state. Stripes mark a contest."
            }
            Self::Relations => "How each government sees yours.",
            Self::Lens(lens) => lens.about(),
            Self::Approval => "Published public approval.",
            Self::Needs => "Published share of household needs met.",
            Self::Debt => "Published debt against opening annual GDP.",
        }
    }
    fn title(self) -> &'static str {
        match self {
            Self::Countries => "Political",
            Self::Terrain => "Terrain",
            Self::Spheres => "Spheres of influence",
            Self::Relations => "Relations",
            Self::Lens(lens) => lens.title(),
            Self::Approval => "Approval",
            Self::Needs => "Needs met",
            Self::Debt => "Public debt",
        }
    }
}
fn layer_value(
    layer: Layer,
    report: Option<&PublicCountryReport>,
    time: ReportTime,
) -> Option<i32> {
    let report = report?;
    let release = time.release(report)?;
    match layer {
        Layer::Countries | Layer::Terrain | Layer::Spheres | Layer::Relations | Layer::Lens(_) => {
            None
        }
        Layer::Approval => Some(release.approval),
        Layer::Needs => Some(release.needs),
        Layer::Debt => Some((release.debt.0 * 100 / report.opening_gdp.0) as i32),
    }
}
/// Small presentation snapshot; geometry and campaign data are never copied into history.
#[derive(Clone, PartialEq)]
pub struct View {
    camera: Camera,
    layer: Layer,
    report_time: ReportTime,
    cities: bool,
    infrastructure: bool,
    reference_selection: Option<ReferenceSelection>,
    divisions: bool,
    selected_division: Option<crate::administrative::ReferenceDivisionId>,
    lakes: bool,
    rivers: bool,
}
impl View {
    pub fn same_reference(&self, other: &Self) -> bool {
        self.reference_selection == other.reference_selection
    }
}
#[derive(Clone, PartialEq)]
enum ReferenceSelection {
    Country(crate::reference_atlas::FeatureId),
    City(crate::reference_atlas::SettlementId),
}
pub struct WorldMap {
    reference: Option<std::sync::Arc<crate::reference_atlas::Atlas>>,
    tile_keys: Vec<crate::reference_atlas::TileKey>,
    diagnostic: std::sync::Arc<std::sync::Mutex<Option<String>>>,
    gpu: bool,
    finder: find::Finder,
    benchmark: Option<presentation::Benchmark>,
    land: Vec<(Vec<[f32; 2]>, Vec<usize>)>,
    atlas: crate::geometry::Atlas,
    hydrology: crate::hydrology::Hydrology,
    administrative: std::sync::Arc<crate::administrative::AdministrativeAtlas>,
    divisions: bool,
    selected_division: Option<crate::administrative::ReferenceDivisionId>,
    lakes: bool,
    rivers: bool,
    report_time: ReportTime,
    cities: bool,
    infrastructure: bool,
    reference_selection: Option<ReferenceSelection>,
    pub camera: Camera,
    layer: Layer,
    canvas: canvas::State,
}
impl WorldMap {
    pub fn view(&self) -> View {
        View {
            camera: self.camera,
            layer: self.layer,
            report_time: self.report_time,
            cities: self.cities,
            infrastructure: self.infrastructure,
            reference_selection: self.reference_selection.clone(),
            divisions: self.divisions,
            selected_division: self.selected_division.clone(),
            lakes: self.lakes,
            rivers: self.rivers,
        }
    }
    pub fn restore_view(&mut self, view: View) {
        self.camera = view.camera;
        self.canvas.release();
        self.layer = view.layer;
        self.report_time = view.report_time;
        self.cities = view.cities;
        self.infrastructure = view.infrastructure;
        self.reference_selection = view.reference_selection;
        self.divisions = view.divisions;
        self.selected_division = view.selected_division;
        self.lakes = view.lakes;
        self.rivers = view.rivers;
    }
    pub fn new() -> Self {
        let polygons: Vec<Vec<[f32; 2]>> =
            serde_json::from_str(include_str!("../../../data/land-110m.json"))
                .expect("bundled land geometry");
        let land = polygons
            .into_iter()
            .map(|points| {
                let flat: Vec<_> = points
                    .iter()
                    .flat_map(|p| [f64::from(p[0]), f64::from(p[1])])
                    .collect();
                let triangles = earcutr::earcut(&flat, &[], 2).expect("land triangulation");
                (points, triangles)
            })
            .collect();
        Self {
            reference: None,
            tile_keys: Vec::new(),
            diagnostic: Default::default(),
            gpu: false,
            finder: find::Finder::default(),
            benchmark: None,
            cities: true,
            infrastructure: false,
            reference_selection: None,
            land,
            atlas: crate::geometry::Atlas::bundled(),
            hydrology: crate::hydrology::Hydrology::bundled(),
            administrative: crate::administrative::AdministrativeAtlas::bundled(),
            divisions: false,
            selected_division: None,
            lakes: true,
            rivers: true,
            report_time: ReportTime::Latest,
            camera: Camera::default(),
            layer: Layer::Countries,
            canvas: Default::default(),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inspection_view_restores_all_map_controls_without_copying_geometry() {
        let mut map = WorldMap::new();
        map.camera = Camera {
            longitude: 11.6,
            latitude: 48.2,
            zoom: 8.0,
        };
        map.layer = Layer::Needs;
        map.report_time = ReportTime::Published(30);
        map.divisions = true;
        map.selected_division = Some(crate::administrative::ReferenceDivisionId(
            "DEU-1591".into(),
        ));
        map.lakes = false;
        map.rivers = false;
        let saved = map.view();
        map.camera = Camera::default();
        map.layer = Layer::Debt;
        map.report_time = ReportTime::Latest;
        map.divisions = false;
        map.selected_division = None;
        map.lakes = true;
        map.rivers = true;
        map.restore_view(saved.clone());
        assert!(map.view() == saved);
    }
    #[test]
    fn overlays_share_published_values_and_withhold_mismatched_campaign_reports() {
        let content = Content::bundled().unwrap();
        let mut world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        let id = world.player.clone();
        let opening = world.project(&content, Viewer::Observer).unwrap();
        assert_eq!(
            layer_value(
                Layer::Approval,
                opening.reports.get(&id),
                ReportTime::Latest
            ),
            None
        );
        world.advance(&content, sim_core::DaySpan::new(31)).unwrap();
        let before = world.hash();
        let view = world.project(&content, Viewer::Observer).unwrap();
        let report = &view.reports[&id];
        let release = report.latest.as_ref().unwrap();
        assert_eq!(release.day, sim_core::CampaignDay::new(30));
        assert_eq!(
            layer_value(Layer::Approval, Some(report), ReportTime::Latest),
            Some(release.approval)
        );
        assert_eq!(
            layer_value(Layer::Needs, Some(report), ReportTime::Latest),
            Some(release.needs)
        );
        assert_eq!(
            layer_value(Layer::Debt, Some(report), ReportTime::Latest),
            Some((release.debt.0 * 100 / report.opening_gdp.0) as i32)
        );
        assert_eq!(world.hash(), before);
    }
    #[test]
    fn historical_statistics_choose_the_last_release_by_cutoff_and_keep_gaps_unknown() {
        let content = Content::bundled().unwrap();
        let mut world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        world.advance(&content, sim_core::DaySpan::new(91)).unwrap();
        let before = world.hash();
        let mut view = world.project(&content, Viewer::Observer).unwrap();
        assert!(view.own.is_none());
        assert_eq!(ReportTime::dates(Some(&view)), vec![30, 60, 90]);
        let mut report = view.reports[&world.player].clone();
        assert_eq!(
            ReportTime::Published(30)
                .for_layer(Layer::Countries)
                .release(&report)
                .unwrap()
                .day,
            sim_core::CampaignDay::new(90)
        );
        assert_eq!(
            ReportTime::Published(30)
                .for_layer(Layer::Approval)
                .release(&report)
                .unwrap()
                .day,
            sim_core::CampaignDay::new(30)
        );
        assert_eq!(
            ReportTime::Latest.release(&report).unwrap().day,
            sim_core::CampaignDay::new(90)
        );
        for (cutoff, expected) in [
            (29, None),
            (30, Some(30)),
            (59, Some(30)),
            (60, Some(60)),
            (91, Some(90)),
        ] {
            assert_eq!(
                ReportTime::Published(cutoff)
                    .release(&report)
                    .map(|release| release.day),
                expected.map(sim_core::CampaignDay::new)
            );
        }
        report.history.reverse();
        assert_eq!(
            ReportTime::Published(59).release(&report).unwrap().day,
            sim_core::CampaignDay::new(30)
        );
        report
            .history
            .retain(|release| release.day >= sim_core::CampaignDay::new(60));
        assert!(ReportTime::Published(30).release(&report).is_none());
        assert_eq!(
            layer_value(Layer::Approval, Some(&report), ReportTime::Published(30)),
            None
        );
        let mut future = report.latest.clone().unwrap();
        future.day = sim_core::CampaignDay::new(120);
        view.reports
            .get_mut(&world.player)
            .unwrap()
            .history
            .push(future);
        assert_eq!(ReportTime::dates(Some(&view)), vec![30, 60, 90]);
        assert_eq!(world.hash(), before);
    }
}
