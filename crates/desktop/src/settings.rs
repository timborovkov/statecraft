use crate::{
    audio::{self, Cue},
    map::Comfort,
    menu, player_files,
    screens::kit::*,
    theme,
};
use eframe::egui::{self, Key};
use serde_json::{Value, json};
use std::path::Path;

const FILE: &str = "saves/ui-settings.json";
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub pause: Key,
    pub save: Key,
    pub load: Key,
    pub next_event: Key,
    pub ui_scale: f32,
    pub pause_on_focus_loss: bool,
    /// Sums in the money of the country in play, not in US dollars.
    pub own_money: bool,
    /// Names beside the icons of the page list. Unset, the width of the window decides.
    pub page_names: Option<bool>,
    pub map: Comfort,
    pub sound: audio::Settings,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            pause: Key::Space,
            save: Key::F5,
            load: Key::F9,
            next_event: Key::N,
            ui_scale: 1.0,
            pause_on_focus_loss: true,
            own_money: true,
            page_names: None,
            map: Comfort::default(),
            sound: audio::Settings::default(),
        }
    }
}
/// Files from before the game had sound lack this part; whatever is missing keeps its default.
fn sound(value: &Value) -> audio::Settings {
    let base = audio::Settings::default();
    let volume = |name: &str, or: u8| value[name].as_u64().map_or(or, |v| v.min(100) as u8);
    let switch = |name: &str, or: bool| value[name].as_bool().unwrap_or(or);
    audio::Settings {
        master: volume("master", base.master),
        interface: volume("interface", base.interface),
        events: volume("events", base.events),
        ambience: volume("ambience", base.ambience),
        mute: switch("mute", base.mute),
        mute_in_background: switch("mute_in_background", base.mute_in_background),
    }
}
fn allowed(key: Key) -> bool {
    !matches!(
        key,
        Key::Escape
            | Key::Tab
            | Key::Enter
            | Key::ArrowLeft
            | Key::ArrowRight
            | Key::ArrowUp
            | Key::ArrowDown
            | Key::Home
            | Key::End
            | Key::PageUp
            | Key::PageDown
            | Key::F1
    )
}
impl Settings {
    /// Keys the player chose, so fixed shortcuts can stay out of their way.
    pub fn keys(&self) -> [Key; 4] {
        [self.pause, self.save, self.load, self.next_event]
    }
    /// Gives action `i` a key. An action that had it takes the old one in exchange.
    fn bind(&mut self, i: usize, key: Key) {
        let mut keys = self.keys();
        if let Some(other) = keys.iter().position(|k| *k == key) {
            keys[other] = keys[i];
        }
        keys[i] = key;
        [self.pause, self.save, self.load, self.next_event] = keys;
    }
    fn validate(&self) -> Result<(), String> {
        if !self.ui_scale.is_finite() || !(0.75..=2.0).contains(&self.ui_scale) {
            return Err("UI scale must be 0.75–2.0".into());
        }
        let keys = self.keys();
        if keys.iter().any(|k| !allowed(*k)) {
            return Err("Navigation keys and F1 are reserved".into());
        }
        if keys.iter().enumerate().any(|(i, k)| keys[..i].contains(k)) {
            return Err("Each action needs a different shortcut".into());
        }
        Ok(())
    }
    fn json(&self) -> Value {
        let s = &self.sound;
        let sound = json!({"master":s.master,"interface":s.interface,"events":s.events,"ambience":s.ambience,"mute":s.mute,"mute_in_background":s.mute_in_background});
        json!({"version":1,"sound":sound,"pause":self.pause.name(),"save":self.save.name(),"load":self.load.name(),"next_event":self.next_event.name(),"ui_scale":self.ui_scale,"pause_on_focus_loss":self.pause_on_focus_loss,"own_money":self.own_money,"page_names":self.page_names,"map":self.map.json()})
    }
    fn parse(value: &Value) -> Result<Self, String> {
        if value["version"].as_u64() != Some(1) {
            return Err("Unsupported UI settings version".into());
        }
        let key = |name: &str| {
            value[name]
                .as_str()
                .and_then(Key::from_name)
                .ok_or_else(|| format!("Invalid {name} shortcut"))
        };
        let settings = Self {
            pause: key("pause")?,
            save: key("save")?,
            load: key("load")?,
            next_event: key("next_event")?,
            ui_scale: value["ui_scale"].as_f64().ok_or("Missing UI scale")? as f32,
            pause_on_focus_loss: value["pause_on_focus_loss"]
                .as_bool()
                .ok_or("Missing focus preference")?,
            // Files from before the choice existed lack it.
            own_money: value["own_money"].as_bool().unwrap_or(true),
            page_names: value["page_names"].as_bool(),
            map: Comfort::parse(&value["map"])?,
            sound: sound(&value["sound"]),
        };
        settings.validate()?;
        Ok(settings)
    }
    fn read(path: &Path) -> Result<Self, String> {
        if std::fs::metadata(path).map_err(|e| e.to_string())?.len() > 65536 {
            return Err("UI settings file exceeds 64 KiB".into());
        }
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        Self::parse(&serde_json::from_slice(&bytes).map_err(|e| e.to_string())?)
    }
    fn write(&self, path: &Path) -> Result<(), String> {
        self.validate()?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let temp = path.with_extension("tmp");
        std::fs::write(
            &temp,
            serde_json::to_vec_pretty(&self.json()).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        std::fs::rename(temp, path).map_err(|e| e.to_string())
    }
}
pub fn shortcut(ctx: &egui::Context, key: Key, keyboard_owned: bool) -> bool {
    let function_key = key
        .name()
        .strip_prefix('F')
        .is_some_and(|name| name.parse::<u8>().is_ok());
    if keyboard_owned && !function_key {
        return false;
    }
    ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, key))
}
/// Setting name on the left, its control on the right.
fn row(ui: &mut egui::Ui, label: &str, control: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(28.0);
        ui.label(egui::RichText::new(label).color(theme::PARCHMENT));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), control);
    });
    let y = ui.min_rect().bottom() + 1.0;
    ui.painter().hline(
        ui.max_rect().x_range(),
        y,
        egui::Stroke::new(1.0_f32, theme::LINE.gamma_multiply(0.45)),
    );
}
#[derive(Default)]
pub struct Preferences {
    pub active: Settings,
    message: String,
    /// A cue the player asked to hear.
    pub sample: Option<Cue>,
    /// Changed here, but not in the file yet.
    unsaved: bool,
    /// Scale under the pointer. It applies on release: zooming would move the slider.
    scale: Option<f32>,
    /// What "Restore defaults" replaced.
    replaced: Option<Settings>,
}
impl Preferences {
    pub fn load() -> Self {
        let current = Path::new(FILE);
        // Until settings are changed here, use those of an earlier version.
        let earlier = player_files::earlier_folders()
            .iter()
            .map(|folder| folder.join("ui-settings.json"))
            .find(|path| path.exists());
        let path = match &earlier {
            Some(earlier) if !current.exists() => earlier,
            _ => current,
        };
        let (active, message) = if path.exists() {
            match Settings::read(path) {
                Ok(settings) => (settings, String::new()),
                Err(error) => (
                    Settings::default(),
                    format!(
                        "Your settings could not be read: {error}. The defaults apply. The file stays as it is until you change a setting."
                    ),
                ),
            }
        } else {
            (Settings::default(), String::new())
        };
        Self {
            active,
            message,
            ..Default::default()
        }
    }
    /// Brings the file up to date. Without `write`, as in tests, nothing reaches the disk.
    pub fn keep(&mut self, write: bool) {
        if !write {
            return;
        }
        self.message = match self.active.write(Path::new(FILE)) {
            Ok(()) => String::new(),
            Err(error) => format!("The settings apply, but could not be saved: {error}"),
        };
    }
    fn sound(&mut self, ui: &mut egui::Ui) {
        heading(ui, "Sound");
        let s = &mut self.active.sound;
        for (label, volume, sample) in [
            ("Volume", &mut s.master, None),
            ("Buttons and orders", &mut s.interface, Some(Cue::Order)),
            ("News and events", &mut s.events, Some(Cue::LawPassed)),
            ("Background", &mut s.ambience, None),
        ] {
            row(ui, label, |ui| {
                let hint = if s.mute {
                    "Sound is muted"
                } else {
                    "Hear an example"
                };
                match sample {
                    Some(cue) => {
                        let test = ui.add_enabled(!s.mute, egui::Button::new("Test"));
                        if test
                            .on_hover_text(hint)
                            .on_disabled_hover_text(hint)
                            .clicked()
                        {
                            self.sample = Some(cue);
                        }
                    }
                    None => {
                        // As wide as the button on the other rows.
                        ui.allocate_space(egui::vec2(46.0, 1.0));
                    }
                }
                ui.add(egui::Slider::new(volume, 0..=100).suffix("%"));
            });
        }
        row(ui, "Mute all sound", |ui| {
            ui.checkbox(&mut s.mute, "");
        });
        row(ui, "Mute when you switch windows", |ui| {
            ui.checkbox(&mut s.mute_in_background, "");
        });
    }
    fn display(&mut self, ui: &mut egui::Ui) {
        heading(ui, "Display");
        row(ui, "Interface scale", |ui| {
            let mut scale = self.scale.unwrap_or(self.active.ui_scale);
            let slider = ui.add(egui::Slider::new(&mut scale, 0.75..=2.0));
            self.scale = slider.dragged().then_some(scale);
            if self.scale.is_none() && scale != self.active.ui_scale {
                self.active.ui_scale = scale;
                ui.ctx().set_zoom_factor(scale);
            }
        });
        row(ui, "Page names beside their icons", |ui| {
            for (names, label) in [
                (Some(false), "Never"),
                (Some(true), "Always"),
                (None, "In wide windows"),
            ] {
                ui.selectable_value(&mut self.active.page_names, names, label);
            }
        });
        row(ui, "Pause when you switch windows", |ui| {
            ui.checkbox(&mut self.active.pause_on_focus_loss, "");
        });
        row(ui, "Show sums in", |ui| {
            ui.selectable_value(&mut self.active.own_money, false, "US dollars");
            ui.selectable_value(&mut self.active.own_money, true, "Own currency")
                .on_hover_text(crate::sums::EXPLAINED);
        });
        for (label, about, on) in self.active.map.entries() {
            row(ui, label, |ui| {
                ui.checkbox(on, "").on_hover_text(about);
            });
        }
    }
    fn keys(&mut self, ui: &mut egui::Ui) {
        heading(ui, "Keys");
        for (i, label) in ["Pause / play", "Save", "Load", "Next important event"]
            .into_iter()
            .enumerate()
        {
            row(ui, label, |ui| {
                egui::ComboBox::from_id_salt(label)
                    .selected_text(self.active.keys()[i].name())
                    .show_ui(ui, |ui| {
                        for candidate in Key::ALL.iter().filter(|k| allowed(**k)) {
                            let chosen = self.active.keys()[i] == *candidate;
                            if ui.selectable_label(chosen, candidate.name()).clicked() {
                                self.active.bind(i, *candidate);
                            }
                        }
                    });
            });
        }
        for (label, key) in [
            ("Settings", "F1"),
            ("Close what is open, then the game menu", "Esc"),
            ("Back and forward", "Alt + arrows"),
            ("Map modes", "Alt + 1 to 6"),
            ("Next trouble spot", "Full stop (.)"),
            ("Only the map", "F10"),
            ("Cheat console", "Key left of 1 (`)"),
        ] {
            row(ui, label, |ui| {
                ui.label(egui::RichText::new(key).color(theme::MUTED));
            });
        }
    }
    /// Every choice applies at once, and reaches the disk if `write` is set.
    pub fn show(&mut self, ui: &mut egui::Ui, write: bool) {
        page(
            ui,
            "gear",
            "Settings",
            "Changes apply at once and are saved for every campaign.",
        );
        if !self.message.is_empty() {
            callout(ui, theme::WARN, &self.message);
        }
        let before = self.active.clone();
        self.display(ui);
        self.sound(ui);
        self.keys(ui);
        if self.active != before {
            self.unsaved = true;
            self.replaced = None;
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let changed = self.active != Settings::default();
            let (label, other) = match &self.replaced {
                Some(replaced) => ("Undo", replaced.clone()),
                None => ("Restore defaults", Settings::default()),
            };
            let restoring = self.replaced.is_none();
            if (ui.add_enabled(!restoring || changed, egui::Button::new(label))).clicked() {
                let replaced = std::mem::replace(&mut self.active, other);
                self.replaced = restoring.then_some(replaced);
                self.unsaved = true;
                ui.ctx().set_zoom_factor(self.active.ui_scale);
            }
            if !restoring {
                ui.label(egui::RichText::new("The defaults are back.").color(theme::MUTED));
            }
        });
        // A slider on the move writes once, when it is let go.
        if self.unsaved && !ui.input(|i| i.pointer.any_down()) {
            self.unsaved = false;
            self.keep(write);
        }
        heading(ui, "Saved campaigns");
        menu::save_folder_line(ui);
        ui.fine("Charts list their exact values and map overlays carry numbers. Interface scale adds to your system's own scaling. Screen-reader support and translations are unfinished.");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn controls_roundtrip_and_reject_conflicts_or_reserved_navigation() {
        let mut settings = Settings {
            pause: Key::P,
            save: Key::F6,
            load: Key::F8,
            ..Default::default()
        };
        assert_eq!(Settings::parse(&settings.json()).unwrap(), settings);
        settings.load = Key::F6;
        assert!(settings.validate().is_err());
        settings.load = Key::Tab;
        assert!(settings.validate().is_err());
        settings.load = Key::F8;
        settings.ui_scale = f32::NAN;
        assert!(settings.validate().is_err());
    }
    #[test]
    fn a_taken_key_changes_places_and_no_two_actions_share_one() {
        let mut settings = Settings::default();
        settings.bind(0, Key::F5);
        assert_eq!(settings.keys(), [Key::F5, Key::Space, Key::F9, Key::N]);
        settings.bind(3, Key::P);
        assert_eq!(settings.keys(), [Key::F5, Key::Space, Key::F9, Key::P]);
        settings.validate().unwrap();
    }
    #[test]
    fn changes_apply_at_once_and_defaults_can_be_taken_back() {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        let mut preferences = Preferences::default();
        let click = |preferences: &mut Preferences, label: &str| {
            let mut frame = |events| {
                let input = egui::RawInput {
                    focused: true,
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(600.0, 1600.0),
                    )),
                    events,
                    ..Default::default()
                };
                crate::testing::frame(&ctx, input, |ui| preferences.show(ui, false))
            };
            frame(vec![]);
            let output = frame(vec![]);
            let at = output.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.text() == label => {
                    Some(t.pos + t.galley.size() / 2.0)
                }
                _ => None,
            });
            let pos = at.unwrap_or_else(|| panic!("{label} is missing"));
            for pressed in [true, false] {
                frame(vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ]);
            }
            frame(vec![]);
        };
        click(&mut preferences, "US dollars");
        click(&mut preferences, "Never");
        let chosen = preferences.active.clone();
        assert!(!chosen.own_money && chosen.page_names == Some(false));
        assert_eq!(Settings::parse(&chosen.json()).unwrap(), chosen);
        click(&mut preferences, "Restore defaults");
        assert_eq!(preferences.active, Settings::default());
        click(&mut preferences, "Undo");
        assert_eq!(preferences.active, chosen);
    }
    #[test]
    fn files_from_before_the_sound_settings_still_load() {
        let mut old = Settings::default().json();
        old.as_object_mut().unwrap().remove("sound");
        old.as_object_mut().unwrap().remove("own_money");
        assert_eq!(Settings::parse(&old).unwrap(), Settings::default());
        old["sound"] = json!({"master": 900, "events": "loud", "mute": true});
        let sound = Settings::parse(&old).unwrap().sound;
        let base = audio::Settings::default();
        assert_eq!((sound.master, sound.events), (100, base.events));
        assert!(sound.mute);
        let changed = Settings {
            sound,
            ..Default::default()
        };
        assert_eq!(Settings::parse(&changed.json()).unwrap(), changed);
    }
}
