use crate::{material, theme};
use eframe::egui;
use sim_core::*;

/// A world of its own for every new campaign: the clock picks the number.
pub fn fresh_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(2000, |t| t.as_millis() as u64 % 1_000_000)
}

pub enum Choice {
    Waiting,
    Cancel,
    Start { save_current: bool },
}
pub struct Setup {
    pub content: Content,
    pub player: CountryId,
    pub seed: String,
    pub scenario: Scenario,
    /// Empty for a file named after the country and seed.
    pub save_path: String,
    pub error: Option<String>,
}
/// A setting's name on the left, its control beside it.
fn field(ui: &mut egui::Ui, name: &str, control: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(190.0, 28.0), egui::Sense::hover());
        ui.painter().text(
            rect.left_center(),
            egui::Align2::LEFT_CENTER,
            name,
            theme::body(14.0),
            theme::MUTED,
        );
        control(ui);
    });
}
impl Setup {
    pub fn new(
        current: &Content,
        player: &CountryId,
        seed: u64,
        bundled_catalog: bool,
    ) -> Result<Self, String> {
        let content = if bundled_catalog {
            Content::grand_strategy_world()?
        } else {
            current.clone()
        };
        let selected = if content.country(player).is_some() {
            player.clone()
        } else {
            content.countries[0].id.clone()
        };
        Ok(Self {
            content,
            player: selected,
            seed: seed.to_string(),
            scenario: Scenario::Sandbox,
            save_path: String::new(),
            error: None,
        })
    }
    /// Start the pack already on screen, exactly as the menu describes it.
    pub fn pinned(current: &Content, player: &CountryId, seed: u64) -> Result<Self, String> {
        Self::new(current, player, seed, false)
    }
    pub fn prepare(&self) -> Result<World, String> {
        let save_path = self.save_path.trim();
        if !save_path.is_empty() && std::path::Path::new(save_path).exists() {
            return Err("That save file already exists. Choose another name.".into());
        }
        let seed = self
            .seed
            .trim()
            .parse::<u64>()
            .map_err(|_| "Seed must be an unsigned 64-bit integer.")?;
        World::new_scenario(&self.content, self.player.clone(), seed, self.scenario)
    }
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        active: bool,
        can_start: bool,
        current_save_path: &str,
    ) -> Choice {
        let mut choice = Choice::Waiting;
        let width = (ctx.content_rect().width() - 60.0).clamp(280.0, 600.0);
        let height = (ctx.content_rect().height() - 64.0).clamp(280.0, 720.0);
        let id = egui::Id::unique("new_campaign_setup");
        let response = egui::Modal::new(id)
            .area(egui::Modal::default_area(id).default_size(egui::vec2(width + 32.0, height + 32.0)))
            .frame(theme::window_frame())
            .show(ctx, |ui| theme::on_material(ui, egui::Vec2::splat(14.0), |ui| {
            ui.set_min_size(egui::vec2(width, height));
            ui.set_max_width(width);
            theme::section(ui, "New campaign");
            egui::ScrollArea::vertical().max_height(height - 96.0).auto_shrink([false, false]).show(ui, |ui| {
                if active {
                    ui.label("This replaces your active campaign. Save and start keeps a copy of it; without saving, unsaved progress is lost.")
                        .on_hover_text(format!("Saved to {current_save_path}, with a separate archived copy."));
                }
                let played = self.content.strategy.is_some();
                if played {
                    ui.label(egui::RichText::new("A New Century").font(theme::display(22.0)).color(theme::BRASS_BRIGHT));
                    ui.label("Lead one of the powers of the year 2000. Follow a national focus tree, court smaller states, sign pacts, build forces and answer crises while keeping your country fed, solvent and governable.");
                } else {
                    ui.strong(&self.content.name);
                    let start = theme::long_date(sim_core::CampaignDay::new(0));
                    ui.label(format!("{} playable countries, starting {start}", self.content.countries.len()));
                }
                theme::section(ui, "Your country");
                field(ui, "Country", |ui| { egui::ComboBox::from_id_salt("setup_country").width(260.0).selected_text(&self.content.country(&self.player).expect("selected country").name).show_ui(ui, |ui| {
                    for country in &self.content.countries { ui.selectable_value(&mut self.player, country.id.clone(), &country.name); }
                }); });
                let country = self.content.country(&self.player).expect("selected country");
                theme::card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        theme::flag(ui, &country.id.0, 44.0);
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new(&country.name).font(theme::display(20.0)).color(theme::BRASS_BRIGHT));
                            ui.label(egui::RichText::new(format!("{} · {}", country.regime.label(), country.capital)).color(theme::MUTED));
                        });
                    });
                    ui.label(format!("{:.1} million people and an economy of {}{} a year.", country.population.0 as f64 / 1_000_000.0, if output_is_estimated(&country.id.0) { "an estimated " } else { "" }, theme::dollars(country.gdp.units())));
                    ui.label(format!("It makes {}% of its energy and {}% of its food, and collects {}% of the taxes due.", country.energy, country.food, country.capacity));
                    ui.label(crate::screens::kit::decision_rules(&country.government));
                });
                theme::section(ui, "Opening");
                let scenario = match self.scenario { Scenario::Sandbox => "As it was in 2000", Scenario::FiscalSupplyCrisis => "Money and supply crisis" };
                field(ui, "Situation", |ui| { egui::ComboBox::from_id_salt("setup_scenario").width(260.0).selected_text(scenario).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.scenario, Scenario::Sandbox, "As it was in 2000");
                    ui.selectable_value(&mut self.scenario, Scenario::FiscalSupplyCrisis, "Money and supply crisis");
                }); });
                if self.scenario == Scenario::FiscalSupplyCrisis { ui.label("An invented hard start: short supplies, a weak administration, low taxes, high spending and little approval. People and economy stay as they were."); }
                ui.label(format!("The country judges you on {}: energy and food at 90% or more, approval at 50% or more, no unpaid bills, and debt no larger than the economy. You play on afterwards.", theme::long_date(self.content.review_day().expect("validated content"))));
                ui.collapsing("Save file and world seed", |ui| {
                    field(ui, "Save file", |ui| { ui.add(egui::TextEdit::singleline(&mut self.save_path).hint_text("Named for country and seed").desired_width(252.0)); });
                    field(ui, "World seed", |ui| { ui.add(egui::TextEdit::singleline(&mut self.seed).desired_width(252.0)); });
                    ui.label(egui::RichText::new("The same seed and the same orders give the same world.").color(theme::MUTED));
                });
                // The played world explains itself in the game; a world from a file says what it has.
                if !played { ui.collapsing("What this world models", |ui| {
                if self.content.production.is_some() { ui.label("Infrastructure sectors use paid worker-days, equipment and stored inputs. Funded construction needs actual assembly packages; service inputs and maintenance can constrain delivery. These auxiliary quantities are authored assumptions, separate from civilian food and energy."); }
                if self.content.social_memberships.is_some() { ui.label("Social groups can overlap while each resident stays in one population account. Household inspection compares any/every selected membership through authored joint profiles; these are not observed national memberships or extra votes, cash or powers."); }
                if self.content.demographics.is_some() { ui.label("Authored population change: residents and family units evolve; opening physical capacity stays fixed until funded construction. Statistical releases are dated estimates. These rates and migration corridors are scenario assumptions, not historical national vital statistics."); }
                if self.content.legislation.is_some() { ui.label("Higher service targets may need an enacted law. Laws, programme funding and delivery are separate decisions."); }
                    ui.label(format!("Loaded scenario: {}", self.content.name));
                    if self.content.private_payroll.is_some() { ui.label("Private employment contracts, wage claims, earnings and equipment are enabled. Only actual wages paid enter household cash; hiring, dismissals and formal insolvency remain unfinished."); } else if self.content.private_investment.is_some() { ui.label("Private businesses can purchase, install and depreciate equipment against observed import costs and protected cash. Formal insolvency remains unfinished."); } else if self.content.business_finance.is_some() { ui.label("Industry, delivered household consumption and earnings-based business payouts are enabled. Businesses protect unfinished client advances; private investment and formal insolvency remain unfinished."); }
                }); }
                if let Some(error) = &self.error { ui.colored_label(theme::WARN, error); }
                if !can_start { ui.label("Stopping the current advance at a day boundary. Starting is available once it finishes."); }
            });
            ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    if active && theme::primary_button(ui, can_start, "Save and start").clicked() { choice = Choice::Start { save_current: true }; }
                    let start = if active { material::text_button(ui, can_start, "Start without saving", 14.0) } else { theme::primary_button(ui, can_start, "Start campaign") };
                    if start.clicked() { choice = Choice::Start { save_current: false }; }
                    if material::text_button(ui, true, "Cancel", 14.0).clicked() { choice = Choice::Cancel; }
                });
        }));
        if response.should_close() {
            Choice::Cancel
        } else {
            choice
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every word a few frames of the dialog put on the screen.
    fn words(setup: &mut Setup, scale: f32) -> Vec<String> {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        ctx.set_zoom_factor(scale);
        let mut seen = vec![];
        for _ in 0..3 {
            let output = crate::testing::frame(
                &ctx,
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440. / scale, 1400. / scale),
                    )),
                    ..Default::default()
                },
                |_ui| {
                    assert!(matches!(
                        setup.show(&ctx, true, true, "saves/unchanged.json"),
                        Choice::Waiting
                    ));
                },
            );
            seen = output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) => Some(text.galley.text().to_string()),
                    _ => None,
                })
                .collect();
        }
        seen
    }

    #[test]
    fn a_new_campaign_offers_the_played_world_and_no_list_of_others() {
        let content = Content::grand_strategy_world().unwrap();
        for (country, scale) in [("KEN", 1.), ("FJI", 1.4)] {
            let mut setup = Setup::new(&content, &CountryId(country.into()), 17, true).unwrap();
            let seen = words(&mut setup, scale);
            assert!(seen.iter().any(|text| text == "A New Century"), "{seen:?}");
            for gone in [
                "Other campaign systems",
                "World pack",
                "What this world models",
            ] {
                assert!(!seen.iter().any(|text| text.contains(gone)), "{gone}");
            }
            assert!(setup.save_path.is_empty());
            let world = setup.prepare().unwrap();
            world.validate(&setup.content).unwrap();
            assert_eq!(world.player.0, country);
            assert_eq!(world.seed, 17);
            // A file that is there already stays as it is.
            setup.save_path = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml").into();
            assert!(setup.prepare().is_err());
        }
    }

    #[test]
    fn a_world_from_a_file_starts_as_it_was_given() {
        let pack = Content::bundled().unwrap();
        let mut setup = Setup::new(&pack, &CountryId("BRA".into()), 17, false).unwrap();
        let seen = words(&mut setup, 1.);
        assert!(seen.iter().any(|text| *text == pack.name), "{seen:?}");
        assert!(seen.iter().any(|text| text == "What this world models"));
        let world = setup.prepare().unwrap();
        assert_eq!(world.content_hash, pack.hash());
        assert_eq!(world.player.0, "BRA");
    }
}
