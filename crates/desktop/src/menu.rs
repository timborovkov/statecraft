//! Title screen, and the choice of a country for a new campaign over the live world map.
use super::*;
use theme::{BRASS, BRASS_BRIGHT, GOOD, PARCHMENT, WARN};

/// The pages shown while no campaign is open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Front {
    #[default]
    Title,
    /// Choosing a country, its ambition and the difficulty.
    Country,
}

/// A campaign file found beside the current save path.
#[derive(Clone)]
pub struct SaveEntry {
    pub path: PathBuf,
    pub modified: std::time::SystemTime,
}

/// Newest first. Only names and dates are read; loading validates the file.
pub fn saves(folder: &std::path::Path) -> Vec<SaveEntry> {
    let mut found: Vec<_> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_name()?.to_str()?;
            if !name.ends_with(".json") || name == "ui-settings.json" {
                return None;
            }
            Some(SaveEntry {
                modified: entry.metadata().ok()?.modified().ok()?,
                path,
            })
        })
        .collect();
    found.sort_by(|a, b| b.modified.cmp(&a.modified).then(a.path.cmp(&b.path)));
    found
}

/// Campaigns in the save folder and in folders of earlier versions, newest first. Other
/// programs also have `saves` folders, so an earlier one lists only this game's files.
fn every_save() -> Vec<SaveEntry> {
    let mut found = saves(std::path::Path::new(player_files::SAVES));
    for folder in player_files::earlier_folders() {
        found.extend(
            saves(folder)
                .into_iter()
                .filter(|entry| is_campaign(&entry.path)),
        );
    }
    found.sort_by(|a, b| b.modified.cmp(&a.modified).then(a.path.cmp(&b.path)));
    found
}

/// The save that Continue opens.
pub(crate) fn newest_save() -> Option<SaveEntry> {
    every_save().into_iter().next()
}

fn is_campaign(path: &std::path::Path) -> bool {
    use std::io::Read;
    const OPENING: &[u8] = b"{\"schema\":";
    let mut start = [0; OPENING.len()];
    std::fs::File::open(path)
        .and_then(|mut file| file.read_exact(&mut start))
        .is_ok_and(|()| start == OPENING)
}

fn age(entry: &SaveEntry) -> String {
    let minutes = entry
        .modified
        .elapsed()
        .map_or(0, |elapsed| elapsed.as_secs() / 60);
    match minutes {
        0 => "just now".into(),
        1..60 => format!("{minutes} min ago"),
        60..1440 => format!("{} h ago", minutes / 60),
        1440..2880 => "1 day ago".into(),
        _ => format!("{} days ago", minutes / 1440),
    }
}

/// "autosave-GBR-00..-v43" reads as "Autosave · GBR"; other names stay as typed.
fn title(entry: &SaveEntry) -> String {
    let stem = entry
        .path
        .file_stem()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
    stem.strip_prefix("autosave-").map_or(stem.clone(), |rest| {
        format!("Autosave · {}", rest.split('-').next().unwrap_or(rest))
    })
}

/// How a save came to be, for the list.
fn kind(entry: &SaveEntry) -> &'static str {
    if title(entry).starts_with("Autosave") {
        "autosave"
    } else {
        "saved by you"
    }
}

pub fn difficulty_text(difficulty: Difficulty) -> &'static str {
    match difficulty {
        Difficulty::Relaxed => "More influence, calmer rivals",
        Difficulty::Standard => "Same rules for you and for other governments",
        Difficulty::Ruthless => "Less influence, sharper rivals",
    }
}
pub fn ambition_icon(ambition: Ambition) -> &'static str {
    use Ambition::*;
    match ambition {
        Peace => "peace",
        Embargo => "package",
        Reunion => "arrows_left_right",
        Union => "users_four",
        Poverty => "plant",
        OneExport => "stack",
        Regime => "fist",
        Opening => "megaphone",
        Dispute => "scales",
        OldIndustry => "factory",
        Bridge => "handshake",
        Survival => "shield",
        Membership => "seal",
        CatchUp => "trend_up",
        Debt => "bank",
        Supply => "lightning",
        Regions => "train",
        Ageing => "hourglass",
        Prosperity => "heart",
        Concert => "dove",
        Hegemony => "crown",
    }
}

/// A plate of a menu. The way on is `Prime` and carries brass.
pub(crate) fn entry(
    ui: &mut egui::Ui,
    icon: &str,
    label: &str,
    enabled: bool,
    tone: material::Tone,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), 40.0),
        if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
    let p = ui.painter();
    let state = material::State::of(&response, enabled);
    let (ink, accent) = material::button(p, rect, tone, state);
    p.text(
        rect.left_center() + Vec2::new(24.0, 0.0),
        egui::Align2::CENTER_CENTER,
        theme::icon(icon),
        theme::icon_font(17.0),
        accent,
    );
    p.text(
        rect.left_center() + Vec2::new(46.0, -1.0),
        egui::Align2::LEFT_CENTER,
        label,
        theme::display(18.0),
        ink,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

fn fact(ui: &mut egui::Ui, icon: &str, label: &str, value: String) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        ui.label(theme::icon_text(icon, 17.0, BRASS));
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.label(
                RichText::new(value)
                    .font(theme::bold(15.0))
                    .color(PARCHMENT),
            );
            ui.label(
                RichText::new(label)
                    .font(theme::body(11.5))
                    .color(theme::MUTED),
            );
        });
    });
}

/// Where campaigns are kept, with a warning when they cannot be.
pub fn save_folder_line(ui: &mut egui::Ui) {
    let folder = player_files::save_folder();
    ui.label(
        RichText::new(format!("Save folder: {}", folder.display()))
            .font(theme::body(12.5))
            .color(theme::MUTED),
    );
    for earlier in player_files::earlier_folders() {
        ui.label(
            RichText::new(format!("Also listed: {}", earlier.display()))
                .font(theme::body(12.5))
                .color(theme::MUTED),
        );
    }
    if let Some(problem) = player_files::problem() {
        ui.label(RichText::new(problem).color(WARN));
    }
    if ui
        .add_enabled(folder.is_dir(), egui::Button::new("Open save folder"))
        .clicked()
    {
        player_files::open(&folder);
    }
    ui.add_space(6.0);
}

/// The newest campaign, one click away: its flag, country and day under the word.
fn continue_plate(ui: &mut egui::Ui, code: Option<&str>, about: &str) -> bool {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 62.0), egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Continue. {about}"))
    });
    let p = ui.painter();
    let state = material::State::of(&response, true);
    let (ink, accent) = material::button(p, rect, material::Tone::Prime, state);
    p.text(
        rect.left_center() + Vec2::new(24.0, 0.0),
        egui::Align2::CENTER_CENTER,
        theme::icon("play"),
        theme::icon_font(20.0),
        accent,
    );
    let mut room = rect.width() - 58.0;
    if let Some(code) = code {
        let cloth = egui::Rect::from_center_size(
            rect.right_center() - Vec2::new(36.0, 0.0),
            Vec2::new(44.0, 33.0),
        );
        theme::paint_flag(ui.ctx(), p, cloth, code);
        room -= 60.0;
    }
    let left = rect.left() + 46.0;
    p.text(
        egui::pos2(left, rect.top() + 21.0),
        egui::Align2::LEFT_CENTER,
        "Continue",
        theme::display(20.0),
        ink,
    );
    p.text(
        egui::pos2(left, rect.top() + 43.0),
        egui::Align2::LEFT_CENTER,
        about,
        grand::snug(p, about, theme::bold(13.0), 9.0, room),
        ink,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

/// One country of the list: flag, name and how hard its start is.
fn country_row(ui: &mut egui::Ui, id: &CountryId, name: &str, chosen: bool) -> bool {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW), egui::Sense::click());
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, chosen, name));
    let p = ui.painter();
    let lit = response.hovered() || response.has_focus();
    if chosen || lit {
        p.rect_filled(
            rect,
            5.0,
            if chosen { theme::CHOSEN } else { theme::RAISED },
        );
    }
    if chosen {
        p.rect_stroke(
            rect,
            5.0,
            Stroke::new(1.0_f32, BRASS),
            egui::StrokeKind::Inside,
        );
    }
    let cloth = egui::Rect::from_center_size(
        rect.left_center() + Vec2::new(24.0, 0.0),
        Vec2::new(29.3, 22.0),
    );
    theme::paint_flag(ui.ctx(), p, cloth, &id.0);
    let mut end = rect.right() - 8.0;
    if let Some(brief) = guidance::briefs::of(&id.0) {
        brief.challenge.dots(p, egui::pos2(end, rect.center().y));
        end -= 48.0;
    }
    let left = cloth.right() + 10.0;
    p.text(
        egui::pos2(left, rect.center().y),
        egui::Align2::LEFT_CENTER,
        name,
        grand::snug(p, name, theme::bold(14.5), 10.0, end - left),
        if chosen { BRASS_BRIGHT } else { PARCHMENT },
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(guidance::briefs::hint(id, name))
        .clicked()
}

/// Width of the board with the countries, and height of one of its rows.
const MENU_WIDTH: f32 = 312.0;
const ROW: f32 = 34.0;

impl GameApp {
    /// Drawn over the map while no campaign is active.
    pub(crate) fn main_menu(&mut self, ctx: &egui::Context) {
        match self.shell.front {
            Front::Title => self.title_screen(ctx),
            Front::Country => self.country_screen(ctx),
        }
    }

    /// The first thing the game shows: its name and the ways on, over a drifting world.
    fn title_screen(&mut self, ctx: &egui::Context) {
        let screen = ctx.content_rect();
        // The menu stays readable beside an open page of settings or of the guide.
        let margin = (screen.width() * 0.1 - 66.0).clamp(24.0, 110.0);
        let width = (screen.width() - shell::PANEL_WIDTH - margin - 12.0).clamp(270.0, 340.0);
        shell::ground(ctx, "title_screen", screen, |ui| {
            let p = ui.painter();
            p.rect_filled(screen, 0.0, theme::INK.gamma_multiply(0.35));
            let shade = egui::Rect::from_min_size(
                screen.min,
                Vec2::new((margin + width) * 1.9, screen.height()),
            );
            material::fade(p, shade, false, theme::INK);
            material::fade(p, shade, false, theme::INK.gamma_multiply(0.7));
            let height = 470.0;
            let top = screen.top() + ((screen.height() - height) * 0.42).max(16.0);
            let size = (width * 0.198).min(70.0);
            let at = egui::pos2(screen.left() + margin, top + 40.0);
            for (drop, color) in [(3.0, Color32::from_black_alpha(200)), (0.0, BRASS_BRIGHT)] {
                p.text(
                    at + Vec2::new(0.0, drop),
                    egui::Align2::LEFT_CENTER,
                    "Statecraft",
                    theme::display(size),
                    color,
                );
            }
            p.text(
                at + Vec2::new(3.0, 48.0),
                egui::Align2::LEFT_CENTER,
                "A New Century",
                theme::bold(18.0),
                BRASS,
            );
            p.text(
                screen.right_bottom() - Vec2::new(16.0, 12.0),
                egui::Align2::RIGHT_BOTTOM,
                concat!("Version ", env!("CARGO_PKG_VERSION")),
                theme::body(12.5),
                theme::MUTED,
            );
            let list = egui::Rect::from_min_max(
                egui::pos2(at.x, top + 124.0),
                egui::pos2(at.x + width, screen.bottom() - 10.0),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(list), |ui| {
                ui.spacing_mut().item_spacing.y = 7.0;
                self.title_entries(ui);
            });
        });
    }

    fn title_entries(&mut self, ui: &mut egui::Ui) {
        use material::Tone::{Plain, Prime};
        let newest = (self.shell.saves)
            .get_or_insert_with(every_save)
            .first()
            .cloned();
        // Without a campaign to go on with, a new one is the way on.
        let begin = if newest.is_some() { Plain } else { Prime };
        if let Some(save) = newest {
            let standing = self.guidance.comfort.standing(&save);
            let about = self
                .guidance
                .comfort
                .describe(&self.content, &save)
                .unwrap_or_else(|| title(&save));
            let code = standing.as_ref().map(|(code, _)| code.as_str());
            if continue_plate(ui, code, &format!("{about} · saved {}", age(&save))) {
                self.load_file(save.path);
            }
        }
        if entry(ui, "scroll", "New campaign", true, begin) {
            self.tab = Tab::Overview;
            self.shell.front = Front::Country;
            self.shell.find.clear();
            self.shell.listed = None;
            self.choose_country(self.selected.clone());
        }
        if entry(ui, "folder", "Load campaign", true, Plain) {
            self.shell.browse_saves = true;
            self.shell.saves = None;
        }
        if entry(ui, "question", "How to play", true, Plain) {
            self.tab = Tab::Guide;
        }
        if entry(ui, "gear", "Settings", true, Plain) {
            self.tab = Tab::Settings;
        }
        if entry(ui, "exit", "Quit", true, Plain) {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if let Some(problem) = player_files::problem() {
            ui.label(RichText::new(problem).color(WARN));
        }
    }

    /// The list of countries on the left, the map, and what there is to know about the
    /// chosen one.
    fn country_screen(&mut self, ctx: &egui::Context) {
        let screen = ctx.content_rect();
        let board = egui::Rect::from_min_size(screen.min, Vec2::new(MENU_WIDTH, screen.height()));
        shell::ground(ctx, "menu_countries", board, |ui| {
            theme::glass(ui.painter(), board, 0.0);
            let head = egui::Rect::from_min_size(
                board.min + Vec2::splat(1.0),
                Vec2::new(board.width() - 2.0, 84.0),
            );
            shell::panel_header(ui, head, "globe", theme::NATION);
            ui.painter().text(
                head.left_top() + Vec2::new(18.0, 32.0),
                egui::Align2::LEFT_CENTER,
                "New campaign",
                theme::display(27.0),
                BRASS_BRIGHT,
            );
            ui.painter().text(
                head.left_top() + Vec2::new(19.0, 60.0),
                egui::Align2::LEFT_CENTER,
                "Choose a country here or on the map",
                theme::body(13.5),
                PARCHMENT,
            );
            let inner = egui::Rect::from_min_max(
                egui::pos2(board.left() + 14.0, head.bottom() + 12.0),
                board.max - Vec2::splat(14.0),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                ui.spacing_mut().item_spacing.y = 7.0;
                self.country_list(ui, inner.bottom() - 2.0 * 47.0 - 4.0);
                ui.add_space(4.0);
                if entry(ui, "scroll", "Campaign setup", true, material::Tone::Plain) {
                    self.open_new_campaign();
                }
                if entry(ui, "caret_left", "Back", true, material::Tone::Plain) {
                    self.shell.front = Front::Title;
                }
            });
        });
        if !matches!(self.tab, Tab::Overview | Tab::Country) {
            return;
        }
        self.nation_card(ctx);
        let card = (screen.width() * 0.32).clamp(300.0, 372.0);
        self.country_brief(
            ctx,
            screen.left() + MENU_WIDTH,
            screen.right() - card,
            screen.bottom(),
        );
    }

    pub(crate) fn choose_country(&mut self, id: CountryId) {
        if let Some(c) = self.content.country(&id) {
            // Aim left of the country so the card does not cover it.
            self.map
                .focus(c.longitude as f32 + 10.0, c.latitude as f32, 2.6);
        }
        self.selected = id;
        self.map.select_country(&self.selected);
    }
    /// A field to search and the countries below it, the largest economies first.
    fn country_list(&mut self, ui: &mut egui::Ui, foot: f32) {
        let mut countries: Vec<_> = self
            .content
            .countries
            .iter()
            .map(|c| (c.id.clone(), c.name.clone(), c.gdp.units()))
            .collect();
        countries.sort_by_key(|(_, _, gdp)| std::cmp::Reverse(*gdp));
        let wanted = self.shell.find.trim().to_lowercase();
        if !wanted.is_empty() {
            countries.retain(|(id, name, _)| {
                name.to_lowercase().contains(&wanted) || id.0.to_lowercase() == wanted
            });
        }
        let typed = ui.add(
            egui::TextEdit::singleline(&mut self.shell.find)
                .hint_text("Find a country")
                .margin(egui::vec2(8.0, 6.0))
                .desired_width(f32::INFINITY),
        );
        let mut picked = None;
        // Enter takes the country of that very name, or the first one shown.
        if typed.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !wanted.is_empty()
        {
            picked = (countries.iter())
                .find(|(_, name, _)| name.to_lowercase() == wanted)
                .or(countries.first())
                .map(|(id, ..)| id.clone());
        }
        if wanted.is_empty() {
            let room = foot - ui.next_widget_position().y - ROW * 6.0;
            picked = picked.or(self.first_choices(ui, room));
        }
        let height = (foot - ui.next_widget_position().y).max(ROW * 2.0);
        ui.allocate_ui(Vec2::new(ui.available_width(), height), |ui| {
            ui.set_min_height(height);
            if countries.is_empty() {
                ui.label(RichText::new("No country has that name.").color(theme::MUTED));
                return;
            }
            const GAP: f32 = 2.0;
            ui.spacing_mut().item_spacing.y = GAP;
            let mut area = egui::ScrollArea::vertical()
                .id_salt("menu_country_list")
                .auto_shrink([false, false]);
            // A country chosen on the map or by name is brought into view.
            if self.shell.listed.as_ref() != Some(&self.selected) {
                if let Some(at) = countries.iter().position(|(id, ..)| *id == self.selected) {
                    let middle = at as f32 * (ROW + GAP) - (height - ROW) / 2.0;
                    area = area.vertical_scroll_offset(middle.max(0.0));
                }
                self.shell.listed = Some(self.selected.clone());
            }
            area.show_rows(ui, ROW, countries.len(), |ui, rows| {
                for (id, name, _) in &countries[rows] {
                    if country_row(ui, id, name, *id == self.selected) {
                        // It is in view already, so the list stays where it is.
                        self.shell.listed = Some(id.clone());
                        picked = Some(id.clone());
                    }
                }
            });
        });
        if let Some(id) = picked {
            self.choose_country(id);
        }
    }

    fn nation_card(&mut self, ctx: &egui::Context) {
        let screen = ctx.content_rect();
        let d = self
            .content
            .country(&self.selected)
            .expect("selection")
            .clone();
        let profile = self
            .content
            .strategy
            .as_ref()
            .and_then(|rules| rules.nations.iter().find(|n| n.country == d.id))
            .cloned();
        let width = (screen.width() * 0.32).clamp(300.0, 372.0);
        let tallest = screen.height() - 14.0;
        let height = tallest.min(self.shell.card_height.max(300.0));
        let card = egui::Rect::from_min_size(
            egui::pos2(screen.right() - width, screen.top()),
            Vec2::new(width, height),
        );
        let mut used = height;
        shell::ground(ctx, "menu_nation", card, |ui| {
            theme::glass(ui.painter(), card, 0.0);
            let head = egui::Rect::from_min_size(
                card.min + Vec2::splat(1.0),
                Vec2::new(card.width() - 2.0, 84.0),
            );
            shell::panel_header(ui, head, "flag", theme::NATION);
            let cloth =
                egui::Rect::from_min_size(head.min + Vec2::new(15.0, 15.0), Vec2::new(66.0, 49.5));
            ui.painter().rect_stroke(
                cloth.expand(3.0),
                0.0,
                Stroke::new(1.0_f32, BRASS),
                egui::StrokeKind::Inside,
            );
            theme::paint_flag(ui.ctx(), ui.painter(), cloth, &d.id.0);
            let beside = cloth.right_top() + Vec2::new(14.0, 0.0);
            let room = head.right() - beside.x - 8.0;
            let font = grand::shrink(ui.painter(), &d.name, 25.0, room);
            ui.painter().text(
                beside + Vec2::new(0.0, 14.0),
                egui::Align2::LEFT_CENTER,
                &d.name,
                font,
                BRASS_BRIGHT,
            );
            let leader = format!("{} {}", d.office, d.executive);
            let font = grand::snug(ui.painter(), &leader, theme::body(13.5), 10.0, room);
            ui.painter().text(
                beside + Vec2::new(0.0, 39.0),
                egui::Align2::LEFT_CENTER,
                leader,
                font,
                PARCHMENT,
            );
            let inner = egui::Rect::from_min_max(
                egui::pos2(card.left() + 15.0, head.bottom() + 10.0),
                card.max - Vec2::new(15.0, 12.0),
            );
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                ui.spacing_mut().item_spacing.y = 5.0;
                ui.label(
                    RichText::new(format!("{} · {}", d.regime.label(), d.capital))
                        .font(theme::body(13.0))
                        .color(theme::MUTED),
                );
                let footer = 40.0;
                egui::ScrollArea::vertical()
                    .id_salt("menu_nation_scroll")
                    .max_height(tallest - 145.0 - footer)
                    .show(ui, |ui| {
                        egui::Grid::new("menu_facts")
                            .num_columns(2)
                            .min_col_width((width - 44.0) / 2.0)
                            .spacing([8.0, 6.0])
                            .show(ui, |ui| {
                                fact(
                                    ui,
                                    "people",
                                    "Population",
                                    format!("{:.1} million", d.population.0 as f64 / 1e6),
                                );
                                fact(
                                    ui,
                                    "coins",
                                    if output_is_estimated(&d) {
                                        "Economy a year, estimated"
                                    } else {
                                        "Economy a year"
                                    },
                                    theme::dollars(d.gdp.units()),
                                );
                                ui.end_row();
                                fact(
                                    ui,
                                    "lightning",
                                    "Own energy / food",
                                    format!("{}% / {}%", d.energy, d.food),
                                );
                                fact(
                                    ui,
                                    "briefcase",
                                    "Tax administration",
                                    format!("{}%", d.capacity),
                                );
                                ui.end_row();
                                if let Some(p) = &profile {
                                    fact(
                                        ui,
                                        "shield",
                                        "Army / navy / air",
                                        format!("{} / {} / {}", p.army, p.navy, p.air),
                                    );
                                    fact(
                                        ui,
                                        "envelope",
                                        "Envoys / prestige",
                                        format!("{} / {}", p.envoys, p.prestige),
                                    );
                                    ui.end_row();
                                }
                            });
                        if let Some(p) = &profile {
                            theme::card(ui, |ui| {
                                ui.label(
                                    RichText::new(&p.trait_name)
                                        .font(theme::display(16.0))
                                        .color(BRASS_BRIGHT),
                                );
                                ui.label(RichText::new(p.quality()).font(theme::body(13.5)));
                            });
                            self.mandate_choices(ui);
                        }
                    });
                ui.add_space(2.0);
                if theme::primary_button_sized(
                    ui,
                    true,
                    &sim_core::with_articles(&format!("Begin as {}", d.name)),
                    width - 32.0,
                )
                .clicked()
                {
                    self.begin_from_menu();
                }
                used = ui.min_rect().bottom() - card.top() + 13.0;
            });
        });
        if (used - self.shell.card_height).abs() > 0.5 {
            self.shell.card_height = used;
            ctx.request_repaint();
        }
    }

    /// Ambition and difficulty are fixed by the opening-day order.
    fn mandate_choices(&mut self, ui: &mut egui::Ui) {
        ui.label(
            RichText::new("Your ambition")
                .font(theme::display(16.0))
                .color(BRASS_BRIGHT),
        );
        ui.label(
            RichText::new("A long-term aim. The campaign goes on after you reach it.")
                .font(theme::body(12.5))
                .color(theme::MUTED),
        );
        let known = self.shell.openings.aims(
            ui.ctx(),
            &self.content,
            self.seed,
            self.scenario,
            &self.selected,
        );
        if known.is_none() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(
                    RichText::new("Looking at the situation of the country…")
                        .font(theme::body(12.5))
                        .color(theme::MUTED),
                );
            });
        }
        let choices = known.map_or(vec![], <[_]>::to_vec);
        // What the situation calls for is the reason to pick a country, so the first of
        // these aims is marked until the player decides otherwise.
        let offered = choices.iter().any(|(a, _)| *a == self.shell.ambition);
        if let Some((first, _)) = choices.first()
            && (!self.shell.ambition_picked || !offered)
        {
            self.shell.ambition = *first;
            self.shell.ambition_picked = false;
        }
        for (i, (ambition, text)) in choices.into_iter().enumerate() {
            if i == 0 || ambition == Ambition::Prosperity {
                ui.label(
                    RichText::new(if ambition.general() {
                        "For any country"
                    } else {
                        "What the situation calls for"
                    })
                    .font(theme::bold(12.5))
                    .color(PARCHMENT),
                );
            }
            let selected = self.shell.ambition == ambition;
            let response = egui::Frame::new()
                .fill(if selected {
                    theme::CHOSEN
                } else {
                    theme::RAISED
                })
                .stroke(Stroke::new(
                    1.0_f32,
                    if selected { BRASS } else { theme::LINE },
                ))
                .inner_margin(egui::Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(theme::icon_text(ambition_icon(ambition), 20.0, BRASS));
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.label(
                                RichText::new(ambition.label())
                                    .font(theme::bold(14.5))
                                    .color(PARCHMENT),
                            );
                            ui.label(
                                RichText::new(text)
                                    .font(theme::body(12.5))
                                    .color(theme::MUTED),
                            );
                        });
                    });
                })
                .response
                .interact(egui::Sense::click());
            response.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::Role::RadioButton,
                    true,
                    selected,
                    ambition.label(),
                )
            });
            if response.clicked() {
                self.shell.ambition = ambition;
                self.shell.ambition_picked = true;
            }
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for difficulty in Difficulty::ALL.iter().copied() {
                let color = match difficulty {
                    Difficulty::Relaxed => GOOD,
                    Difficulty::Standard => PARCHMENT,
                    Difficulty::Ruthless => WARN,
                };
                ui.selectable_value(
                    &mut self.shell.difficulty,
                    difficulty,
                    RichText::new(difficulty.label()).color(color),
                )
                .on_hover_text(difficulty_text(difficulty));
            }
        });
        ui.label(
            RichText::new(difficulty_text(self.shell.difficulty))
                .font(theme::body(12.5))
                .color(theme::MUTED),
        );
    }

    pub(crate) fn begin_from_menu(&mut self) {
        let result = new_game::Setup::pinned(&self.content, &self.selected, self.seed)
            .map(|mut setup| {
                setup.scenario = self.scenario;
                setup
            })
            .and_then(|setup| self.begin_new_campaign(&setup, false));
        if let Err(error) = result {
            self.status = error;
        }
    }

    pub(crate) fn load_file(&mut self, path: PathBuf) {
        self.save_path = path.display().to_string();
        self.load();
        if self.world.is_some() && self.recovery.is_empty() {
            self.shell.browse_saves = false;
            self.tab = Tab::Overview;
        }
    }

    /// Lists campaign files; loading still goes through full validation.
    pub(crate) fn save_browser(&mut self, ctx: &egui::Context) {
        if !self.shell.browse_saves {
            return;
        }
        if self.shell.saves.is_none() {
            self.shell.saves = Some(every_save());
        }
        let entries = self.shell.saves.clone().unwrap_or_default();
        let mut open = true;
        let mut chosen = None;
        let modal = egui::Modal::new(egui::Id::unique("save_browser"))
            .frame(theme::window_frame())
            .show(ctx, |ui| {
                ui.set_width(460.0);
                theme::on_material(ui, Vec2::splat(14.0), |ui| {
                    theme::section(ui, "Load campaign");
                    if entries.is_empty() {
                        ui.label("No saved campaigns yet. Autosaves appear here every month.");
                    }
                    egui::ScrollArea::vertical()
                        .max_height(330.0)
                        .show(ui, |ui| {
                            for entry in entries.iter().take(40) {
                                let response = egui::Frame::new()
                                    .fill(theme::RAISED)
                                    .stroke(Stroke::new(1.0_f32, material::SEAM))
                                    .inner_margin(egui::Margin::symmetric(12, 7))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.label(theme::icon_text("save", 18.0, BRASS));
                                            ui.label(
                                                RichText::new(
                                                    self.guidance
                                                        .comfort
                                                        .describe(&self.content, entry)
                                                        .map_or_else(
                                                            || title(entry),
                                                            |about| {
                                                                format!("{about} · {}", kind(entry))
                                                            },
                                                        ),
                                                )
                                                .font(theme::bold(15.0))
                                                .color(PARCHMENT),
                                            );
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    ui.label(
                                                        RichText::new(age(entry))
                                                            .color(theme::MUTED),
                                                    )
                                                },
                                            );
                                        });
                                    })
                                    .response
                                    .interact(egui::Sense::click())
                                    .on_hover_text(entry.path.display().to_string());
                                if response.clicked() {
                                    chosen = Some(entry.path.clone());
                                }
                            }
                        });
                    ui.add_space(6.0);
                    save_folder_line(ui);
                    if material::text_button(ui, true, "Close", 14.0).clicked() {
                        open = false;
                    }
                });
            });
        if modal.should_close() {
            open = false;
        }
        if let Some(path) = chosen {
            self.request_load(path);
            open = false;
        }
        self.shell.browse_saves = open;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn save_listing_ignores_preferences_backups_and_orders_newest_first() {
        let folder = std::env::temp_dir().join(format!("statecraft-menu-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        for name in [
            "autosave-GBR-1-2-3-v43.json",
            "ui-settings.json",
            "campaign.json.bak",
        ] {
            std::fs::write(folder.join(name), "{}").unwrap();
        }
        let found = saves(&folder);
        assert_eq!(found.len(), 1);
        assert_eq!(title(&found[0]), "Autosave · GBR");
        assert!(!is_campaign(&found[0].path));
        std::fs::write(&found[0].path, "{\"schema\":43,\"checksum\":0}").unwrap();
        assert!(is_campaign(&found[0].path));
        assert!(saves(&folder.join("missing")).is_empty());
        std::fs::remove_dir_all(folder).unwrap();
    }

    fn words(
        app: &mut GameApp,
        ctx: &egui::Context,
        size: Vec2,
        events: Vec<egui::Event>,
    ) -> Vec<(String, egui::Rect, egui::Rect)> {
        let input = egui::RawInput {
            focused: true,
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            events,
            ..Default::default()
        };
        let output = crate::testing::frame(ctx, input, |ui| app.render(ui));
        (output.shapes.iter())
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some((
                    t.galley.text().to_owned(),
                    egui::Rect::from_min_size(t.pos, t.galley.size()),
                    s.clip_rect,
                )),
                _ => None,
            })
            .collect()
    }
    fn press(app: &mut GameApp, ctx: &egui::Context, size: Vec2, label: &str) {
        words(app, ctx, size, vec![]);
        let seen = words(app, ctx, size, vec![]);
        let pos = (seen.iter().rev())
            .find(|(text, ..)| text == label)
            .unwrap_or_else(|| panic!("{label} is missing: {seen:?}"))
            .1
            .center();
        for pressed in [true, false] {
            let button = egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            words(app, ctx, size, vec![egui::Event::PointerMoved(pos), button]);
        }
    }
    fn escape(app: &mut GameApp, ctx: &egui::Context, size: Vec2) {
        let key = egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        words(app, ctx, size, vec![key]);
    }
    fn fresh(ctx: &egui::Context) -> GameApp {
        let content = sim_core::Content::grand_strategy_world().unwrap();
        let mut app = GameApp::from_context(ctx, content, settings::Preferences::default());
        // Whatever campaigns this computer holds, the test starts without any.
        app.shell.saves = Some(vec![]);
        app
    }

    #[test]
    fn the_game_opens_on_a_title_that_leads_to_every_page_and_back() {
        // The usual window, the smallest one, and a laptop at 140%.
        for size in [
            Vec2::new(1440.0, 940.0),
            Vec2::new(960.0, 600.0),
            Vec2::new(914.0, 571.0),
        ] {
            let ctx = egui::Context::default();
            let mut app = fresh(&ctx);
            words(&mut app, &ctx, size, vec![]);
            let seen = words(&mut app, &ctx, size, vec![]);
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
            for label in [
                "Statecraft",
                "New campaign",
                "Load campaign",
                "How to play",
                "Settings",
                "Quit",
            ] {
                let (_, place, clip) = (seen.iter().find(|(text, ..)| text == label))
                    .unwrap_or_else(|| panic!("{label} is missing at {size}"));
                assert!(
                    screen.contains_rect(*place) && clip.contains_rect(*place),
                    "{label} is cut off at {size}"
                );
            }
            // Nothing to continue, and no country forced on anybody yet.
            for gone in ["Continue", "Campaign setup", "Your ambition"] {
                assert!(!seen.iter().any(|(text, ..)| text == gone), "{gone}");
            }
            press(&mut app, &ctx, size, "Settings");
            assert!(app.tab == Tab::Settings && app.shell.front == Front::Title);
            escape(&mut app, &ctx, size);
            assert!(app.tab == Tab::Overview);
            press(&mut app, &ctx, size, "New campaign");
            assert_eq!(app.shell.front, Front::Country);
            press(&mut app, &ctx, size, "Back");
            assert_eq!(app.shell.front, Front::Title);
            press(&mut app, &ctx, size, "New campaign");
            escape(&mut app, &ctx, size);
            assert_eq!(app.shell.front, Front::Title);
            assert!(app.world.is_none());
        }
    }

    #[test]
    fn the_title_continues_the_newest_campaign() {
        let content = sim_core::Content::grand_strategy_world().unwrap();
        let folder = std::env::temp_dir().join(format!("statecraft-title-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let world = World::new(&content, CountryId("KEN".into()), 17).unwrap();
        persistence::save(&folder.join("mine.json"), &world, &content).unwrap();
        let ctx = egui::Context::default();
        let size = Vec2::new(1440.0, 940.0);
        let mut app = fresh(&ctx);
        app.shell.saves = Some(saves(&folder));
        let seen = words(&mut app, &ctx, size, vec![]);
        assert!(
            seen.iter()
                .any(|(text, ..)| text.starts_with("Kenya · 1 January 2000 · ")),
            "{seen:?}"
        );
        press(&mut app, &ctx, size, "Continue");
        assert_eq!(app.world.as_ref().unwrap().hash(), world.hash());
        // Leaving a campaign ends on the title, wherever that campaign began.
        app.shell.front = Front::Country;
        app.quit_to_menu();
        assert!(app.world.is_none());
        assert_eq!(app.shell.front, Front::Title);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn every_playable_country_can_be_found_in_the_list_and_is_scrolled_to() {
        let ctx = egui::Context::default();
        let size = Vec2::new(1440.0, 940.0);
        let mut app = fresh(&ctx);
        app.shell.front = Front::Country;
        let countries: Vec<_> = (app.content.countries.iter())
            .map(|c| (c.id.clone(), c.name.clone()))
            .collect();
        for (id, name) in countries {
            // As a click on the map does.
            app.selected = id;
            words(&mut app, &ctx, size, vec![]);
            let seen = words(&mut app, &ctx, size, vec![]);
            assert!(
                seen.iter().any(|(text, place, clip)| *text == name
                    && place.right() < MENU_WIDTH
                    && clip.contains_rect(*place)),
                "{name} is not in view"
            );
        }
        app.shell.find = "nowhere at all".into();
        let seen = words(&mut app, &ctx, size, vec![]);
        assert!(
            seen.iter()
                .any(|(text, ..)| text == "No country has that name.")
        );
    }
}
