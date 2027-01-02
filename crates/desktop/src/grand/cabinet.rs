//! The cabinet table: seven people, what each is worth, and what replacing one costs.
use super::*;

/// Wing colour, so that friends at the table can be told at a glance.
fn wing_color(wing: Wing) -> Color32 {
    match wing {
        Wing::Reform => INFO,
        Wing::Centre => BRASS,
        Wing::OldGuard => BAD,
    }
}
fn worth(m: &Minister) -> String {
    let (kind, v) = m.yields();
    let field = match kind {
        EffectKind::Income => return format!("{} of GDP a year", percent_of(v)),
        EffectKind::InfluenceGain => {
            let sign = if v < 0 { "−" } else { "+" };
            return format!("{sign}{:.2} influence a day", f64::from(v.abs()) / 100.0);
        }
        EffectKind::PublicMood => "public mood",
        EffectKind::Combat => "% combat strength",
        EffectKind::Production => "% production",
        EffectKind::Research => "% research speed",
        _ => "",
    };
    let gap = if field.starts_with('%') { "" } else { " " };
    format!("{}{gap}{field}", theme::signed(i64::from(v)))
}
fn percent_of(bps: i32) -> String {
    let sign = if bps < 0 { "−" } else { "+" };
    format!("{sign}{:.2}%", f64::from(bps.abs()) / 100.0)
}
/// Skill, loyalty and ambition as three short bars on one line.
fn qualities(ui: &mut Ui, skill: i32, loyalty: i32, ambition: i32) {
    ui.columns(3, |cells| {
        for (ui, (label, v, color)) in cells.iter_mut().zip([
            ("Skill", skill, theme::grade(skill, 40, 60)),
            ("Loyalty", loyalty, theme::grade(loyalty, 35, 55)),
            ("Ambition", ambition, INFO),
        ]) {
            theme::meter(ui, v as f32 / 100.0, color, &format!("{label} {v}"));
        }
    });
}
pub(crate) fn show(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let table = world.cabinet_table()?;
    let mut outcome = None;
    theme::section(ui, "Cabinet");
    note(
        ui,
        "Skill decides what a field gives you. Loyalty decides whether they keep quiet. Ambition decides what they do when they no longer want to. Click a name to replace somebody.",
    );
    if let Some(m) = table.weakest_link() {
        ui.horizontal_wrapped(|ui| {
            chip(
                ui,
                "warning",
                &format!("Watch {}: {}", m.name, m.mood().to_lowercase()),
                WARN,
            );
        });
    }
    let key = ui.scope_id().with("cabinet-open");
    let mut open: Option<Post> = ui.data(|d| d.get_temp(key)).flatten();
    for m in &table.ministers {
        if row(ui, world, m, open == Some(m.post)).clicked() {
            open = if open == Some(m.post) {
                None
            } else {
                Some(m.post)
            };
        }
        if open == Some(m.post) {
            outcome = detail(ui, content, world, m).or(outcome.take());
        }
    }
    ui.data_mut(|d| d.insert_temp(key, open));
    if !table.former.is_empty() {
        theme::section(ui, "Where the old ones are now");
        for f in table.former.iter().take(10) {
            let color = match f.fate {
                Fate::Rebel | Fate::Turncoat => BAD,
                Fate::Prison | Fate::Exile => WARN,
                Fate::Opposition => INFO,
                Fate::Retired => MUTED,
            };
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                ui.label(RichText::new(&f.name).font(bold(14.0)).color(PARCHMENT));
                chip(ui, "user", f.fate.label(), color);
                ui.label(
                    RichText::new(format!(
                        "{}, until {}",
                        f.post.label(),
                        theme::long_date(f.left)
                    ))
                    .font(body(12.5))
                    .color(MUTED),
                );
            });
        }
    }
    outcome
}
fn row(ui: &mut Ui, world: &World, m: &Minister, open: bool) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 58.0), Sense::click());
    let p = ui.painter();
    theme::tile(p, rect, 4.0);
    if open || response.hovered() {
        p.rect_stroke(
            rect,
            3.0,
            egui::Stroke::new(1.0, BRASS),
            egui::StrokeKind::Inside,
        );
    }
    let face = Rect::from_center_size(
        Pos2::new(rect.left() + 32.0, rect.center().y),
        Vec2::splat(44.0),
    );
    faces::portrait(p, face, &m.name, &world.player.0, wing_color(m.wing));
    let left = rect.left() + 64.0;
    let right = rect.right() - 12.0;
    let mid = left + (right - left) * 0.56;
    let line = |x, y, text: &str, font, color, room: f32| {
        let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
        job.wrap = egui::text::TextWrapping::truncate_at_width(room);
        let g = p.layout_job(job);
        p.galley(Pos2::new(x, y), g, color);
    };
    let title = if m.acting {
        format!("{} · deputy", m.post.label())
    } else {
        m.post.label().to_owned()
    };
    line(
        left,
        rect.top() + 8.0,
        &m.name,
        bold(15.5),
        PARCHMENT,
        mid - left - 6.0,
    );
    line(
        left,
        rect.top() + 31.0,
        &title,
        body(13.0),
        MUTED,
        mid - left - 6.0,
    );
    line(
        mid,
        rect.top() + 8.0,
        &format!("Skill {}  ·  {}", m.skill, worth(m)),
        body(13.5),
        theme::grade(m.skill, 40, 60),
        right - mid,
    );
    let mood = if m.acting {
        "Until you choose somebody"
    } else {
        m.mood()
    };
    line(
        mid,
        rect.top() + 31.0,
        mood,
        body(13.0),
        theme::grade(m.loyalty, 35, 55),
        right - mid,
    );
    response.on_hover_ui(|ui| {
        ui.set_max_width(320.0);
        ui.label(RichText::new(&m.name).font(bold(15.0)).color(BRASS_BRIGHT));
        note(ui, format!("Loyalty {} is moving towards:", m.loyalty));
        for (why, v) in world.loyalty_parts(m) {
            note(ui, format!("{}  {why}", theme::signed(i64::from(v))));
        }
    })
}
fn detail(ui: &mut Ui, content: &Content, world: &World, m: &Minister) -> Option<Outcome> {
    let mut outcome = None;
    let regime = world.politics_of(&world.player).map(|p| p.regime.clone());
    theme::card(ui, |ui| {
        qualities(ui, m.skill, m.loyalty, m.ambition);
        let lines = world.dismissal_lines(m.post);
        if !lines.is_empty() {
            ui.label(
                RichText::new(format!("If you dismiss {}", m.name))
                    .font(bold(14.0))
                    .color(BRASS_BRIGHT),
            );
            for (tone, text) in &lines {
                let color = if *tone < 0 { BAD } else { GOOD };
                ui.label(RichText::new(text).font(body(13.5)).color(color));
            }
        }
        ui.add_space(4.0);
        ui.label(
            RichText::new("Who could take the post")
                .font(bold(14.0))
                .color(BRASS_BRIGHT),
        );
        for (i, c) in world.candidates(m.post).iter().enumerate() {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::hover());
                faces::portrait(
                    ui.painter(),
                    rect,
                    &c.name,
                    &world.player.0,
                    wing_color(c.wing),
                );
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(RichText::new(&c.name).font(bold(14.5)).color(PARCHMENT));
                    let wing = regime.as_ref().map_or("", |r| wing_name(r, c.wing));
                    ui.label(
                        RichText::new(format!("{} · {wing}", c.note))
                            .font(body(12.5))
                            .color(MUTED),
                    );
                });
            });
            qualities(ui, c.skill, c.loyalty, c.ambition);
            let action = StrategyAction::Cabinet(CabinetOrder::Appoint {
                post: m.post,
                candidate: i,
            });
            let label = format!("Appoint {}", c.name);
            outcome = order_button(ui, content, world, action, &label, "check").or(outcome.take());
            ui.add_space(5.0);
        }
    });
    outcome
}

/// What ministers say before a decision, one sentence each.
pub(crate) fn voices(ui: &mut Ui, home: &str, list: &[Advice]) {
    if list.is_empty() {
        return;
    }
    for a in list {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
            faces::portrait(ui.painter(), rect, &a.name, home, BRASS);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(
                        RichText::new(&a.choice)
                            .font(bold(13.5))
                            .color(BRASS_BRIGHT),
                    );
                    ui.label(
                        RichText::new(format!(
                            "{} · {} · skill {}",
                            a.name,
                            a.post.label(),
                            a.skill
                        ))
                        .font(body(12.0))
                        .color(FAINT),
                    );
                });
                ui.add(
                    egui::Label::new(
                        RichText::new(theme::told(&format!("“{}”", a.words)))
                            .font(body(13.5))
                            .color(MUTED),
                    )
                    .wrap(),
                );
            });
        });
    }
    ui.add_space(2.0);
}
