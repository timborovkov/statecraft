//! The desk of the national plan: what runs, what waits, what has arrived. The tree
//! itself opens on a wide table over the map.
use super::focus_tree::{FocusTable, focus_order, letter, spirits};
use super::*;

pub struct Agendas {
    table: FocusTable,
    /// Entering the tab opens the tree; the pass in which it was last drawn tells.
    pub(super) greet: bool,
    drawn: Option<u64>,
    /// Opened on a chosen focus, so the page must not turn to another.
    led: bool,
}
impl Default for Agendas {
    fn default() -> Self {
        Self {
            table: FocusTable::default(),
            greet: true,
            drawn: None,
            led: false,
        }
    }
}
impl Agendas {
    /// Opens the tree on one focus.
    pub fn open(&mut self, focus: &'static str) {
        self.table.show_at(Some(focus));
        self.led = true;
    }
    /// Puts the tree away and leaves the desk.
    pub fn close(&mut self) {
        self.table.open = false;
    }
    pub fn show(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
        let me = &world.player;
        let (Some(nation), Some(plan)) = (
            state(world).and_then(|s| s.nations.get(me)),
            world.focus_plan(me),
        ) else {
            empty(ui, "scroll", "This campaign has no national plan.");
            return None;
        };
        let pass = ui.ctx().cumulative_pass_nr();
        let entered = self.drawn.is_none_or(|p| pass > p + 2);
        self.drawn = Some(pass);
        let running = nation.agenda.as_ref().and_then(|a| plan.focus(&a.id));
        let desk = world.focus_desk(me);
        let led = std::mem::take(&mut self.led);
        if entered && !led && self.greet && desk.is_empty() {
            let start = running.map(|f| f.id);
            self.table.show_at(start);
            self.table.picked = None;
        }
        let mut outcome = self.table.show(ui.ctx(), content, world);
        let mut keep = |o: Option<Outcome>| {
            if o.is_some() {
                outcome = o;
            }
        };
        self.title(ui, content, world, plan);
        for (text, pending) in desk {
            keep(letter(ui, content, world, text, pending));
            ui.add_space(4.0);
        }
        theme::section(ui, "Under way");
        match &nation.agenda {
            None => empty(
                ui,
                "scroll",
                "No focus is under way. Open the tree and choose where the country goes next.",
            ),
            Some(run) => {
                if current(ui, content, world, run)
                    && let Some(f) = running
                {
                    self.table.show_at(Some(f.id));
                }
                if running.is_some() {
                    let pause = focus_order(FocusOrder::Pause);
                    keep(order_button(
                        ui,
                        content,
                        world,
                        pause,
                        "Lay aside",
                        "pause",
                    ));
                }
            }
        }
        let record = world.focus_record(me);
        for p in record.into_iter().flat_map(|r| &r.paused) {
            let Some(f) = plan.focus(&p.focus) else {
                continue;
            };
            let order = focus_order(FocusOrder::Start {
                focus: p.focus.clone(),
            });
            let label = format!("Take up {} again ({} of {} days)", f.name, p.done, p.days);
            keep(order_button(ui, content, world, order, &label, "play"));
        }
        let queue = record.map_or(&[][..], |r| &r.queue);
        if !queue.is_empty() {
            theme::section(ui, "Next in line");
            for (i, key) in queue.iter().enumerate() {
                let Some(f) = plan.focus(key) else { continue };
                if entry(ui, f, &format!("{}.", i + 1), &format!("{} days", f.days)) {
                    self.table.show_at(Some(f.id));
                }
            }
        }
        let stand = |f: &&NationalFocus| world.focus_status(content, me, f.id);
        let (missions, open): (Vec<&NationalFocus>, Vec<&NationalFocus>) = plan
            .focuses
            .iter()
            .filter(|f| stand(f) == FocusStatus::Open)
            .partition(|f| f.is_mission());
        if !missions.is_empty() {
            theme::section(ui, "Missions to claim");
            for f in missions {
                let order = focus_order(FocusOrder::Claim { focus: f.id.into() });
                keep(prime_order_button(
                    ui,
                    content,
                    world,
                    order,
                    f.name,
                    "flag_banner",
                ));
            }
        }
        theme::section(ui, "Open to you");
        if open.is_empty() {
            empty(
                ui,
                "lock",
                "Nothing is open today. The tree shows what each focus waits for.",
            );
        }
        for f in open
            .into_iter()
            .filter(|f| !queue.iter().any(|q| q == f.id))
        {
            if entry(ui, f, "", &format!("{} days", f.days)) {
                self.table.show_at(Some(f.id));
            }
        }
        if let Some(plan) = world.state_plan(me).filter(|_| world.plans_economy(me)) {
            theme::section(ui, "State plan");
            state_plan(ui, content, world, plan, &mut keep);
        }
        if let Some(mandate) = world.mandate(me) {
            theme::section(ui, "Mandate");
            houses(ui, world, &mandate);
        }
        if let Some(u) = world.two_unions(me) {
            theme::section(ui, "Two unions");
            unions(ui, content, world, &u);
        }
        if let Some(s) = world.street(me).filter(|s| s.pressure > 0) {
            theme::section(ui, "The street");
            outcome = outcome.or(street(ui, content, world, plan, s));
        }
        if let Some(c) = world.clock(me) {
            theme::section(ui, "Population clock");
            clock(ui, world, c);
        }
        if let Some(c) = world.contract(me) {
            theme::section(ui, "Coalition contract");
            if let Some(focus) = contract(ui, content, world, plan, c) {
                self.table.show_at(Some(focus));
            }
        }
        let held = world.heights(me);
        if held.len() > 1 {
            theme::section(ui, "Commanding heights");
            heights(ui, content, world, &held);
        }
        theme::section(ui, "National spirits");
        spirits(ui, content, world, me);
        outcome
    }
    fn title(&mut self, ui: &mut Ui, content: &Content, world: &World, plan: &FocusPlan) {
        ui.horizontal(|ui| {
            theme::flag(ui, &world.player.0, 34.0);
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                let name = name_of(content, &world.player.0);
                ui.label(RichText::new(name).font(display(20.0)).color(BRASS_BRIGHT));
                let motto = RichText::new(plan.tree.motto).font(body(13.5)).color(MUTED);
                ui.add(egui::Label::new(motto).wrap());
            });
        });
        ui.add_space(4.0);
        let least = ui.available_width().min(260.0);
        if theme::primary_button_sized(ui, true, "Open the focus tree", least).clicked() {
            self.table.show_at(None);
        }
        ui.add_space(4.0);
    }
}
/// Two scales that pull on each other.
fn unions(ui: &mut Ui, content: &Content, world: &World, u: &sim_core::TwoUnions) {
    let text = |ui: &mut Ui, text: String| {
        ui.add(egui::Label::new(RichText::new(text).font(body(13.0)).color(MUTED)).wrap());
    };
    for (label, value) in [
        ("Closeness to the customs union", u.abroad),
        ("Unity at home", u.home),
    ] {
        ui.label(RichText::new(label).font(body(13.5)));
        theme::meter(
            ui,
            value as f32 / 100.0,
            BRASS_BRIGHT,
            &format!("{value} of 100"),
        );
    }
    let heading = match (u.heading() - u.home).signum() {
        1 => format!("Unity rises towards {} at this closeness.", u.heading()),
        -1 => format!("Unity falls towards {} at this closeness.", u.heading()),
        _ => "Unity holds at this closeness.".into(),
    };
    text(ui, heading);
    text(
        ui,
        format!("{}.", world.unions_text(content, &world.player, u)),
    );
}
/// How much pressure reforms have built up, and what can be done about a crowd.
fn street(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    plan: &FocusPlan,
    s: &sim_core::Street,
) -> Option<Outcome> {
    let text = |ui: &mut Ui, text: String| {
        ui.add(egui::Label::new(RichText::new(text).font(body(13.0)).color(MUTED)).wrap());
    };
    let fills = sim_core::STREET_FILLS;
    text(
        ui,
        format!(
            "Pressure {} of 100. At {fills} a crowd gathers.",
            s.pressure
        ),
    );
    let crowd = s.crowd.as_ref()?;
    let name = plan
        .focus(&crowd.focus)
        .map_or("the government", |f| f.name);
    let since = crate::theme::long_date(crowd.since);
    text(
        ui,
        format!(
            "Crowds have been out against “{name}” since {since}: −2% industrial output and −1 public mood. Left alone, they tire where approval is 45 or more, and grow where it is lower."
        ),
    );
    let mut outcome = None;
    for (answer, icon) in [
        (sim_core::StreetAnswer::Talk, "chats"),
        (sim_core::StreetAnswer::Force, "shield_warning"),
    ] {
        let order = focus_order(FocusOrder::Street { answer });
        outcome = outcome.or(order_button(
            ui,
            content,
            world,
            order,
            answer.label(),
            icon,
        ));
    }
    outcome
}
/// Who will stop working and who will begin, and what the country loses with them.
fn clock(ui: &mut Ui, world: &World, c: &sim_core::Clock) {
    let v = world.population_clock(&world.player);
    let text = |ui: &mut Ui, text: String| {
        ui.add(egui::Label::new(RichText::new(text).font(body(13.0)).color(MUTED)).wrap());
    };
    let count = sim_core::count_text;
    text(
        ui,
        format!(
            "In ten years {} people stop working and {} begin: {} fewer for every hundred workers.",
            count(v.stop),
            count(v.begin),
            format_args!("{}.{}", v.short().max(0) / 10, v.short().max(0) % 10),
        ),
    );
    let now = match (c.still, v.runs()) {
        (_, false) => "Enough young people begin again, and the loss shrinks.".into(),
        (Some(day), _) => format!(
            "The clock stands still until {}.",
            crate::theme::long_date(day)
        ),
        (None, _) => "The clock runs: each year a little more know-how retires.".into(),
    };
    text(ui, format!("−{}% industrial output. {now}", c.lost));
}
/// What the parties in government agreed on, and how far they trust each other.
fn contract(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    plan: &FocusPlan,
    c: &sim_core::Contract,
) -> Option<&'static str> {
    let me = &world.player;
    let mut shown = None;
    let names: Vec<_> = (c.partners.iter())
        .map(|p| world.party_name(content, me, p))
        .collect();
    let text = |ui: &mut Ui, text: String| {
        ui.add(egui::Label::new(RichText::new(text).font(body(13.0)).color(MUTED)).wrap());
    };
    text(ui, names.join(", "));
    let done = |f: &str| matches!(world.focus_status(content, me, f), FocusStatus::Done(_));
    for f in c.points.iter().filter_map(|p| plan.focus(p)) {
        let state = if done(f.id) { "done" } else { "agreed" };
        if entry(ui, f, "", state) {
            shown = Some(f.id);
        }
    }
    let left = sim_core::CONTRACT_POINTS - c.points.len().min(sim_core::CONTRACT_POINTS);
    if world.day < c.talks_end() {
        let until = crate::theme::long_date(c.talks_end());
        text(
            ui,
            format!("Room for {left} more focuses, to be chosen in the tree before {until}."),
        );
    } else if c.points.is_empty() {
        text(ui, "The partners agreed on nothing in particular.".into());
    }
    text(
        ui,
        format!(
            "Trust {} of 100. {}.",
            c.trust,
            world.trust_text(content, me)
        ),
    );
    shown
}
/// Who holds oil and gas, metals and the press, and what that means from month to month.
fn heights(ui: &mut Ui, content: &Content, world: &World, held: &[sim_core::HeightView]) {
    for v in held {
        let name = v.height.label();
        let (rect, _) = row(ui, 40.0, name, false);
        let p = ui.painter();
        glyph(
            p,
            rect.left_center() + Vec2::new(18.0, 0.0),
            v.height.icon(),
            17.0,
            BRASS,
        );
        let who = match v.state {
            Some(part) => format!("{} ({part}% public)", v.holder.label()),
            None => v.holder.label().into(),
        };
        let end = line(
            p,
            rect.right_top() + Vec2::new(-10.0, 5.0),
            Align2::RIGHT_TOP,
            &who,
            body(13.0),
            PARCHMENT,
            190.0,
        );
        let left = rect.left() + 36.0;
        line(
            p,
            Pos2::new(left, rect.top() + 4.0),
            Align2::LEFT_TOP,
            name,
            bold(14.0),
            PARCHMENT,
            end.left() - left - 8.0,
        );
        line(
            p,
            Pos2::new(left, rect.bottom() - 4.0),
            Align2::LEFT_BOTTOM,
            &world.height_effects(content, &world.player, v),
            body(12.0),
            MUTED,
            rect.right() - left - 10.0,
        );
    }
}
/// The houses that must agree to great work, and what that means for its price.
fn houses(ui: &mut Ui, world: &World, mandate: &sim_core::Mandate) {
    for h in &mandate.houses {
        let (rect, _) = row(ui, 40.0, &h.name, false);
        let p = ui.painter();
        let color = if h.short() == 0 { GOOD } else { BAD };
        glyph(
            p,
            rect.left_center() + Vec2::new(18.0, 0.0),
            "bank",
            17.0,
            color,
        );
        let end = line(
            p,
            rect.right_top() + Vec2::new(-10.0, 6.0),
            Align2::RIGHT_TOP,
            &format!("{} of {} needed", h.ours, h.need),
            body(13.0),
            color,
            140.0,
        );
        let left = rect.left() + 36.0;
        line(
            p,
            Pos2::new(left, rect.top() + 5.0),
            Align2::LEFT_TOP,
            &h.name,
            bold(14.0),
            PARCHMENT,
            end.left() - left - 8.0,
        );
        let track = Rect::from_min_max(
            Pos2::new(left, rect.bottom() - 10.0),
            Pos2::new(rect.right() - 10.0, rect.bottom() - 6.0),
        );
        p.rect_filled(track, 1.0, INK);
        let share = |seats: i32| track.width() * seats as f32 / h.seats.max(1) as f32;
        let mut ours = track;
        ours.set_width(share(h.ours));
        p.rect_filled(ours, 1.0, color);
        let mark = track.left() + share(h.need);
        let mark = Rect::from_x_y_ranges(
            mark - 1.0..=mark + 1.0,
            track.top() - 3.0..=track.bottom() + 3.0,
        );
        p.rect_filled(mark, 0.0, BRASS);
    }
    let mut lines = world.mandate_lines(&world.player);
    if lines.is_empty() {
        lines.push("Great focuses, those of more than 140 days, cost what they usually do.".into());
    } else {
        lines.insert(0, "Great focuses, those of more than 140 days:".into());
    }
    for text in lines {
        ui.add(egui::Label::new(RichText::new(text).font(body(13.0)).color(MUTED)).wrap());
    }
}
/// The targets that run, and in the last year of a plan the choice of the next ones.
fn state_plan(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    plan: &sim_core::StatePlan,
    keep: &mut impl FnMut(Option<Outcome>),
) {
    let me = &world.player;
    let muted = |ui: &mut Ui, text: String| {
        ui.add(egui::Label::new(RichText::new(text).font(body(13.0)).color(MUTED)).wrap());
    };
    let last = sim_core::CampaignDay::new(plan.ends.units() - 1);
    if !plan.targets.is_empty() {
        muted(ui, format!("Targets until {}", sim_core::date(last)));
    }
    for t in world.state_targets(me) {
        let (rect, _) = row(ui, 40.0, &t.text, false);
        let p = ui.painter();
        let share = (t.now - t.from) as f32 / (t.goal - t.from).max(1) as f32;
        let met = t.now >= t.goal;
        let color = if met { GOOD } else { INFO };
        glyph(
            p,
            rect.left_center() + Vec2::new(18.0, 0.0),
            t.aim.icon(),
            17.0,
            color,
        );
        let told = if met {
            "on course".into()
        } else {
            format!("{}% of the way", (share * 100.0).clamp(0.0, 99.0) as i32)
        };
        let end = line(
            p,
            rect.right_top() + Vec2::new(-10.0, 6.0),
            Align2::RIGHT_TOP,
            &told,
            body(13.0),
            color,
            120.0,
        );
        let left = rect.left() + 36.0;
        line(
            p,
            Pos2::new(left, rect.top() + 5.0),
            Align2::LEFT_TOP,
            &t.text,
            bold(14.0),
            PARCHMENT,
            end.left() - left - 8.0,
        );
        let track = Rect::from_min_max(
            Pos2::new(left, rect.bottom() - 10.0),
            Pos2::new(rect.right() - 10.0, rect.bottom() - 6.0),
        );
        p.rect_filled(track, 1.0, INK);
        let mut done = track;
        done.set_width(track.width() * share.clamp(0.0, 1.0));
        p.rect_filled(done, 1.0, color);
    }
    let choices = world.state_choices(me);
    if choices.is_empty() {
        return;
    }
    let most = sim_core::STATE_TARGETS;
    let begins = if plan.targets.is_empty() {
        plan.begins
    } else {
        plan.ends
    };
    muted(
        ui,
        format!(
            "Choose up to {most} targets for the plan from {}. Officials choose if you do not.",
            sim_core::date(begins)
        ),
    );
    for t in choices {
        let set = !plan.draft.contains(&t.aim);
        let order = focus_order(FocusOrder::Aim { aim: t.aim, set });
        let label = if set {
            t.text.clone()
        } else {
            format!("In the draft: {}", t.text)
        };
        let symbol = if set { t.aim.icon() } else { "check" };
        keep(order_button(ui, content, world, order, &label, symbol));
    }
}
fn entry(ui: &mut Ui, f: &NationalFocus, before: &str, after: &str) -> bool {
    let (rect, response) = row(ui, 30.0, f.name, false);
    let p = ui.painter();
    let color = focus_tree::limb_color(f.limb);
    glyph(
        p,
        rect.left_center() + Vec2::new(18.0, 0.0),
        f.icon,
        17.0,
        color,
    );
    let end = line(
        p,
        rect.right_center() - Vec2::new(10.0, 0.0),
        Align2::RIGHT_CENTER,
        after,
        body(13.0),
        MUTED,
        90.0,
    );
    let text = if before.is_empty() {
        f.name.to_owned()
    } else {
        format!("{before} {}", f.name)
    };
    let left = rect.left() + 36.0;
    line(
        p,
        Pos2::new(left, rect.center().y),
        Align2::LEFT_CENTER,
        &text,
        bold(14.0),
        PARCHMENT,
        end.left() - left - 8.0,
    );
    response.clicked()
}
/// Clockwise progress ring starting at the top.
pub(crate) fn ring(p: &Painter, center: Pos2, radius: f32, share: f32, color: Color32) {
    p.circle_stroke(center, radius, Stroke::new(3.0_f32, INK));
    let steps = (48.0 * share.clamp(0.0, 1.0)).ceil() as usize;
    if steps == 0 {
        return;
    }
    let points = (0..=steps)
        .map(|i| {
            let a = std::f32::consts::TAU * share.clamp(0.0, 1.0) * i as f32 / steps as f32
                - std::f32::consts::FRAC_PI_2;
            center + radius * Vec2::new(a.cos(), a.sin())
        })
        .collect();
    p.add(Shape::line(points, Stroke::new(3.0_f32, color)));
}
/// Name and icon of a focus, or of work from an older plan.
pub(crate) fn focus_label(
    content: &Content,
    world: &World,
    id: &CountryId,
    focus: &str,
) -> (String, &'static str) {
    let symbol = world
        .focus_plan(id)
        .and_then(|p| p.focus(focus))
        .map_or("scroll", |f| f.icon);
    (world.focus_title(content, id, focus), symbol)
}
fn current(ui: &mut Ui, content: &Content, world: &World, run: &ActiveAgenda) -> bool {
    let (name, symbol) = focus_label(content, world, &world.player, &run.id);
    let (rect, response) = row(ui, 44.0, &format!("Under way: {name}"), true);
    let total = run.ready.units().saturating_sub(run.started.units()).max(1);
    let left = days_left(world, run.ready);
    let p = ui.painter();
    let center = Pos2::new(rect.left() + 28.0, rect.center().y);
    ring(p, center, 16.0, 1.0 - left as f32 / total as f32, INFO);
    glyph(p, center, symbol, 16.0, PARCHMENT);
    let remaining = line(
        p,
        rect.right_center() - Vec2::new(12.0, 0.0),
        Align2::RIGHT_CENTER,
        &format!("{} left", span(left)),
        bold(14.5),
        INFO,
        140.0,
    );
    let room = remaining.left() - rect.left() - 66.0;
    line(
        p,
        Pos2::new(rect.left() + 54.0, rect.top() + 6.0),
        Align2::LEFT_TOP,
        "Current focus",
        body(12.0),
        MUTED,
        room,
    );
    line(
        p,
        Pos2::new(rect.left() + 54.0, rect.bottom() - 6.0),
        Align2::LEFT_BOTTOM,
        &name,
        bold(15.0),
        PARCHMENT,
        room,
    );
    response.clicked()
}
