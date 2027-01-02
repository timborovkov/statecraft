//! "Your rule": the years in office, what changed, what happened and what people said.
use super::*;

/// The colours of a printed page.
const PAPER: Color32 = Color32::from_rgb(232, 224, 204);
const PRINT: Color32 = Color32::from_rgb(34, 29, 24);
const FADED: Color32 = Color32::from_rgb(98, 86, 70);
const PRINT_GOOD: Color32 = Color32::from_rgb(28, 98, 62);
const PRINT_BAD: Color32 = Color32::from_rgb(150, 42, 34);

/// The lines drawn on the page, in order.
const CHARTS: [(RuleMeasure, Color32); 4] = [
    (RuleMeasure::Output, ECONOMY),
    (RuleMeasure::Jobless, MILITARY),
    (RuleMeasure::Approval, POLITICS),
    (RuleMeasure::Rank, DIPLOMACY),
];

#[derive(Default)]
pub struct Record {
    /// Which government, counted from the first; none is the present one.
    reign: Option<usize>,
    /// Which review, counted back from the latest.
    back: usize,
}
impl Record {
    /// Back to the latest review of the present government.
    pub fn open_latest(&mut self) {
        *self = Self::default();
    }
    pub fn show(&mut self, ui: &mut Ui, content: &Content, world: &World) {
        let record = state(world).map(|s| &s.record);
        let Some(record) = record.filter(|r| !r.is_empty()) else {
            let text =
                "Your first day in office has not begun. The record opens when the clock runs.";
            empty(ui, "book", text);
            return;
        };
        let latest = record.reigns.len() - 1;
        let mut chosen = self.reign.unwrap_or(latest).min(latest);
        if latest > 0 {
            let names: Vec<String> = (record.reigns.iter())
                .map(|r| name_of(content, &r.country.0))
                .collect();
            let options: Vec<(usize, &str)> =
                names.iter().enumerate().map(|(i, n)| (i, &**n)).collect();
            let before = chosen;
            tabs(ui, &mut chosen, &options);
            ui.add_space(6.0);
            if chosen != before {
                self.back = 0;
            }
            self.reign = (chosen != latest).then_some(chosen);
        }
        let reign = &record.reigns[chosen];
        // An earlier government is judged by its last day, the present one by today.
        let now = match reign.ended {
            Some(_) => reign.years.last().expect("a look").clone(),
            None => world.rule_year(content, &reign.country),
        };
        opening(ui, content, world, reign, &now);
        if !reign.reviews.is_empty() {
            theme::section(ui, "What the papers said");
            self.papers(ui, reign);
        }
        theme::section(ui, "Year by year");
        charts(ui, reign, &now);
        theme::section(ui, "Turning points");
        timeline(ui, reign);
    }
    fn papers(&mut self, ui: &mut Ui, reign: &Reign) {
        let count = reign.reviews.len();
        self.back = self.back.min(count - 1);
        let review = &reign.reviews[count - 1 - self.back];
        front_page(ui, review);
        if count > 1 {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let older = egui::Button::new("Earlier term");
                if ui.add_enabled(self.back + 1 < count, older).clicked() {
                    self.back += 1;
                }
                let newer = egui::Button::new("Later term");
                if ui.add_enabled(self.back > 0, newer).clicked() {
                    self.back -= 1;
                }
                note(ui, format!("{} of {count}", count - self.back));
            });
        }
    }
}
fn label(ui: &mut Ui, text: &str, font: FontId, color: Color32) -> Response {
    let text = RichText::new(theme::told(text)).font(font).color(color);
    ui.add(egui::Label::new(text).wrap())
}
/// The country, the time in office, and the sum of it in one sentence.
fn opening(ui: &mut Ui, content: &Content, world: &World, reign: &Reign, now: &RuleYear) {
    theme::card(ui, |ui| {
        ui.horizontal(|ui| {
            theme::flag(ui, &reign.country.0, 22.0);
            let name = name_of(content, &reign.country.0);
            label(ui, &name, display(20.0), PARCHMENT);
        });
        let until = reign.ended.unwrap_or(world.day);
        let days = until.units().saturating_sub(reign.began.units());
        let served = match reign.ended {
            Some(end) => format!(
                "You led it from {} to {}.",
                theme::long_date(reign.began),
                theme::long_date(end)
            ),
            None => format!(
                "In your hands since {}, {} so far.",
                theme::long_date(reign.began),
                span(days)
            ),
        };
        note(ui, served);
        ui.add_space(4.0);
        label(ui, &summary(reign, now), body(15.0), PARCHMENT);
        ui.add_space(6.0);
        let copy = ui
            .button("Copy as text")
            .on_hover_text("Puts the whole history of your rule on the clipboard, to share.");
        if copy.clicked() {
            ui.ctx().copy_text(theme::told(&world.rule_story(content)));
        }
    });
}
fn summary(reign: &Reign, now: &RuleYear) -> String {
    if now.day.units() < reign.began.units() + 30 {
        return "It is too early to say what will be remembered. The first figures are noted."
            .into();
    }
    let changes = reign.years[0].changes_to(now);
    let names = |pick: fn(&RuleChange) -> bool| {
        let mut list: Vec<&RuleChange> = changes.iter().filter(|c| pick(c)).collect();
        list.sort_by_key(|c| std::cmp::Reverse(c.points().abs()));
        let words = list.iter().take(3).map(|c| lower(c.measure.label()));
        words.collect::<Vec<_>>().join("; ")
    };
    let (better, worse) = (names(RuleChange::better), names(RuleChange::worse));
    match (better.is_empty(), worse.is_empty()) {
        (true, true) => "So far the country is much as you found it.".into(),
        (false, true) => format!("Better than you found it: {better}."),
        (true, false) => format!("Worse than you found it: {worse}."),
        _ => format!("Better than you found it: {better}. Worse: {worse}."),
    }
}
fn lower(text: &str) -> String {
    let mut chars = text.chars();
    (chars.next()).map_or_else(String::new, |c| {
        c.to_lowercase().collect::<String>() + chars.as_str()
    })
}

// ---- The newspaper ---------------------------------------------------------

fn front_page(ui: &mut Ui, review: &TermReview) {
    let page = review.page();
    egui::Frame::new()
        .fill(PAPER)
        .stroke(Stroke::new(1.0_f32, FADED))
        .inner_margin(egui::Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.vertical_centered(|ui| {
                label(ui, page.paper, display(17.0), FADED);
                let dates = format!(
                    "{}. Term {}: {}",
                    theme::long_date(review.ended),
                    review.number,
                    review.length()
                );
                label(ui, &dates, body(12.5), FADED);
            });
            rule(ui);
            ui.vertical_centered(|ui| {
                label(ui, &page.headline, display(25.0), PRINT);
            });
            ui.add_space(2.0);
            label(ui, &page.verdict, body(14.5), PRINT);
            rule(ui);
            for change in &review.changes {
                figure(ui, change);
            }
            rule(ui);
            let mut facts = vec![with_articles(&review.ending())];
            facts.extend(review.promises());
            label(ui, &facts.join(" "), body(13.5), PRINT);
            for t in &review.turning {
                let text = format!("{}: {}", short_date(t.day), t.text);
                label(ui, &text, body(13.5), PRINT);
            }
            if let Some(private) = page.private {
                rule(ui);
                label(ui, "What people say at home", bold(12.5), FADED);
                label(ui, &format!("\"{private}\""), body(14.5), PRINT);
            }
            rule(ui);
            label(ui, &page.speaker, bold(12.5), FADED);
            label(ui, &format!("\"{}\"", page.rival), body(14.5), PRINT);
        });
}
fn rule(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 9.0), Sense::hover());
    let stroke = Stroke::new(1.0_f32, FADED);
    ui.painter().hline(rect.x_range(), rect.center().y, stroke);
}
/// One measured change: what, from and to, and whether it got better.
fn figure(ui: &mut Ui, change: &RuleChange) {
    let m = change.measure;
    let color = match (change.better(), change.worse()) {
        (true, _) => PRINT_GOOD,
        (_, true) => PRINT_BAD,
        _ => FADED,
    };
    let numbers = format!("{} to {}", m.show(change.from), m.show(change.to));
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 36.0), Sense::hover());
    let p = ui.painter();
    let (left, right) = (rect.left(), rect.right());
    let word = fit(p, change.word(), bold(13.5), color, rect.width() * 0.4);
    let room = rect.width() - word.size().x - 10.0;
    let top = Pos2::new(left, rect.top());
    line(p, top, Align2::LEFT_TOP, m.label(), bold(13.5), PRINT, room);
    let below = Pos2::new(left, rect.top() + 17.0);
    line(
        p,
        below,
        Align2::LEFT_TOP,
        &numbers,
        body(13.5),
        FADED,
        rect.width(),
    );
    p.galley(Pos2::new(right - word.size().x, rect.top()), word, color);
    let said = theme::told(&format!("{}: {numbers}, {}", m.label(), change.word()));
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &said));
}

// ---- Lines over the years --------------------------------------------------

fn charts(ui: &mut Ui, reign: &Reign, now: &RuleYear) {
    let mut looks: Vec<&RuleYear> = reign.years.iter().collect();
    if looks.last().is_some_and(|y| y.day < now.day) {
        looks.push(now);
    }
    if now.day.units() < reign.began.units() + 30 {
        empty(ui, "chart", "The lines begin after your first month.");
        return;
    }
    grid(ui, &CHARTS, action_columns(ui), |ui, (measure, color)| {
        let points: Vec<(CampaignDay, i64)> = (looks.iter())
            .filter_map(|y| Some((y.day, y.figure(*measure)?)))
            .collect();
        trend(ui, *measure, &points, *color);
        ui.add_space(6.0);
    });
    if looks.iter().any(|y| y.at_war) {
        note(ui, "Years that began at war");
        ui.horizontal_wrapped(|ui| {
            for y in looks.iter().filter(|y| y.at_war) {
                chip(ui, "sword", &year(y.day), MILITARY);
            }
        });
    }
}
fn year(day: CampaignDay) -> String {
    let long = theme::long_date(day);
    long.rsplit(' ').next().unwrap_or_default().into()
}
/// One small line with the first and the last figure at its ends.
fn trend(ui: &mut Ui, measure: RuleMeasure, points: &[(CampaignDay, i64)], color: Color32) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 104.0), Sense::hover());
    let p = ui.painter();
    material::well(p, rect);
    let inner = rect.shrink2(Vec2::new(10.0, 6.0));
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        let text = "No figures yet";
        line(
            p,
            inner.left_top(),
            Align2::LEFT_TOP,
            text,
            body(13.0),
            MUTED,
            inner.width(),
        );
        return;
    };
    let title = measure.label();
    line(
        p,
        inner.left_top(),
        Align2::LEFT_TOP,
        title,
        bold(13.0),
        PARCHMENT,
        inner.width(),
    );
    let plot = Rect::from_min_max(
        inner.min + Vec2::new(4.0, 26.0),
        inner.max - Vec2::new(4.0, 23.0),
    );
    let (low, high) = points.iter().fold((i64::MAX, i64::MIN), |(l, h), (_, v)| {
        (l.min(*v), h.max(*v))
    });
    let days = (last.0.units() - first.0.units()).max(1) as f32;
    let at = |(day, value): &(CampaignDay, i64)| {
        let x = (day.units() - first.0.units()) as f32 / days;
        let up = match high - low {
            0 => 0.5,
            range => (value - low) as f32 / range as f32,
        };
        // The first place among the powers belongs at the top.
        let up = if measure == RuleMeasure::Rank {
            1.0 - up
        } else {
            up
        };
        Pos2::new(
            plot.left() + x * plot.width(),
            plot.bottom() - up * plot.height(),
        )
    };
    let drawn: Vec<Pos2> = points.iter().map(at).collect();
    p.hline(
        plot.x_range(),
        plot.bottom() + 3.0,
        Stroke::new(1.0_f32, LINE),
    );
    if drawn.len() > 1 {
        p.add(Shape::line(drawn.clone(), Stroke::new(2.0_f32, color)));
    }
    for point in &drawn {
        p.circle_filled(*point, 2.5, color);
    }
    let half = inner.width() / 2.0 - 4.0;
    let says = |(day, v): &(CampaignDay, i64)| format!("{}: {}", year(*day), measure.show(*v));
    let (start, end) = (says(first), measure.show(last.1));
    line(
        p,
        inner.left_bottom(),
        Align2::LEFT_BOTTOM,
        &start,
        body(12.5),
        MUTED,
        half,
    );
    line(
        p,
        inner.right_bottom(),
        Align2::RIGHT_BOTTOM,
        &end,
        bold(13.0),
        color,
        half,
    );
    let all: Vec<String> = (points.iter())
        .map(|(d, v)| format!("{}: {}", short_date(*d), measure.show(*v)))
        .collect();
    let all = theme::told(&all.join("\n"));
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Label, true, format!("{title}. {all}"))
    });
    response.on_hover_text(&all);
}

// ---- Turning points --------------------------------------------------------

/// Sign and colour of a kind of turning point.
fn mark(kind: TurningKind) -> (&'static str, Color32) {
    use TurningKind as K;
    match kind {
        K::War => ("sword", BAD),
        K::Peace => ("handshake", INFO),
        K::Won => ("trophy", GOOD),
        K::Lost => ("flag", BAD),
        K::Gained => ("flag", GOOD),
        K::Ceded => ("flag", BAD),
        K::Government | K::Rule => ("bank", POLITICS),
        K::Constitution => ("scroll", POLITICS),
        K::Election => ("users", POLITICS),
        K::Kept => ("check", GOOD),
        K::Broken => ("prohibit", BAD),
        K::Revolt => ("barricade", WARN),
        K::Money => ("coins", WARN),
        K::Ties => ("globe", INFO),
        K::Plan => ("scroll", BRASS),
        K::Ambition => ("star", BRASS_BRIGHT),
        K::Disaster | K::Epidemic => ("siren", WARN),
    }
}
/// Newest year first, and in each year the newest day first.
fn timeline(ui: &mut Ui, reign: &Reign) {
    if reign.turning.is_empty() {
        let text = "Nothing yet that people will remember. Wars, elections, promises, \
                    finished plans and disasters will be written down here.";
        empty(ui, "book", text);
        return;
    }
    let mut shown = String::new();
    for t in reign.turning.iter().rev() {
        let now = year(t.day);
        if shown != now {
            ui.add_space(4.0);
            label(ui, &now, display(17.0), BRASS);
            shown = now;
        }
        let (icon, color) = mark(t.kind);
        ui.horizontal_top(|ui| {
            ui.label(icon_text(icon, 15.0, color))
                .on_hover_text(t.kind.label());
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                label(ui, &t.text, body(14.5), PARCHMENT);
                let mut day = short_date(t.day);
                day.truncate(day.len().saturating_sub(5));
                label(ui, &day, body(12.5), MUTED);
            });
        });
    }
}
#[cfg(test)]
mod tests;
