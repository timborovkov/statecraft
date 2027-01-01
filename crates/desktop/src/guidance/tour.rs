//! The guided first campaign: one sentence at a time beside the real controls.
//!
//! The tour is short and solves the first problem of the country: what a decision costs,
//! the letter itself, the focus that answers it in the long run, and the clock. Every
//! other page has a note of its own that waits until the player first needs it.
//!
//! A step ends when the player has done the thing, in whatever way they liked. The
//! guide never takes the pointer, stops the clock or gives an order by itself.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Numbers,
    Letter,
    Focus,
    Clock,
    Farewell,
    Envoy,
    Law,
    Build,
    Research,
    Deal,
    Power,
    Trouble,
}
impl Step {
    /// The tour itself, in order.
    pub const TOUR: [Self; 5] = [
        Self::Numbers,
        Self::Letter,
        Self::Focus,
        Self::Clock,
        Self::Farewell,
    ];
    /// What waits for its page, the more urgent first.
    pub const NOTES: [Self; 7] = [
        Self::Trouble,
        Self::Power,
        Self::Law,
        Self::Build,
        Self::Research,
        Self::Envoy,
        Self::Deal,
    ];
    /// Written to the progress file.
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Numbers => "numbers",
            Self::Focus => "agenda",
            Self::Envoy => "envoy",
            Self::Law => "law",
            Self::Build => "build",
            Self::Research => "research",
            Self::Deal => "deal",
            Self::Clock => "clock",
            Self::Letter => "letter",
            Self::Power => "power",
            Self::Trouble => "trouble",
            Self::Farewell => "farewell",
        }
    }
    fn from_key(key: &str) -> Option<Self> {
        Self::TOUR.into_iter().find(|step| step.key() == key)
    }
    fn next(self) -> Option<Self> {
        let place = Self::TOUR.iter().position(|step| *step == self)?;
        Self::TOUR.get(place + 1).copied()
    }
    /// The steps of the tour in this campaign.
    fn planned(world: &World) -> impl Iterator<Item = Self> {
        let letter = world.first_situation().is_some();
        let all = Self::TOUR.into_iter();
        all.filter(move |step| letter || *step != Self::Letter)
    }
    /// Orders given before the guide got here count as done.
    fn task(self) -> Option<Task> {
        Some(match self {
            Self::Focus => Task::Focus,
            Self::Envoy => Task::Envoy,
            Self::Law => Task::Law,
            Self::Build => Task::Build,
            Self::Research => Task::Research,
            Self::Deal => Task::Deal,
            Self::Letter => Task::Letter,
            _ => return None,
        })
    }
    /// Ministry in which the step happens.
    fn tab(self) -> Option<Tab> {
        Some(match self {
            Self::Focus => Tab::Agendas,
            Self::Envoy => Tab::Influence,
            Self::Law | Self::Power => Tab::Factions,
            Self::Build => Tab::Industry,
            Self::Research => Tab::Research,
            Self::Deal => Tab::Diplomacy,
            _ => return None,
        })
    }
}

/// What one step says and where it leads in the present state.
#[derive(Clone, Debug, PartialEq)]
pub struct Lesson {
    pub title: String,
    pub text: String,
    /// Label and destination of the "take me there" button.
    pub go: Option<(String, Go)>,
    /// The first of these on screen is framed.
    pub spots: Vec<Spot>,
}
fn elected(world: &World) -> bool {
    world
        .politics_of(&world.player)
        .is_some_and(|p| p.regime.competitive())
}
/// The letter the campaign opened with has no answer yet.
fn letter_waits(world: &World) -> bool {
    world
        .first_situation()
        .is_some_and(|s| s.decision.is_some())
}
/// None when the step makes no sense today, such as a law while a bill is pending.
pub fn lesson(step: Step, content: &Content, world: &World, keys: &str) -> Option<Lesson> {
    let me = &world.player;
    let plain = |title: &str, text: String, spots: Vec<Spot>| Lesson {
        title: title.into(),
        text,
        go: None,
        spots,
    };
    let led = |title: &str, text: String, label: String, go: Go, spots: Vec<Spot>| Lesson {
        title: title.into(),
        text,
        go: Some((label, go)),
        spots,
    };
    Some(match step {
        Step::Numbers => {
            let text = "Decisions cost money, influence or public support. Rest the pointer on a number up here to see what it is made of.";
            let spots = vec![Spot::Readout("coins".into())];
            if letter_waits(world) {
                led(
                    "What a decision costs",
                    format!("{text} Then open your first letter: every answer shows its price."),
                    "Open the letter".into(),
                    Go::Alert(AlertTarget::Decisions),
                    spots,
                )
            } else {
                plain("What a decision costs", text.into(), spots)
            }
        }
        Step::Letter => {
            letter_waits(world).then_some(())?;
            led(
                "Answer your first letter",
                "It waits under the envelope flag. If you leave it too long, your staff will choose.".into(),
                "Open the letter".into(),
                Go::Alert(AlertTarget::Decisions),
                vec![Spot::Alerts],
            )
        }
        Step::Focus => {
            let focus = suggest::focus(content, world)?;
            let why = match suggest::goal(content, world).filter(|g| g.id != focus.id) {
                Some(goal) => format!(
                    "{} is the first step towards {}, a lasting answer.",
                    focus.name, goal.name
                ),
                None => format!("{} is a good first one.", focus.name),
            };
            led(
                "Choose a national focus",
                format!("Your government follows one step of its national plan at a time. {why}"),
                "Open the focus tree".into(),
                Go::Focus(focus.id),
                vec![Spot::Order(Task::Focus), Spot::Ministry(Tab::Agendas)],
            )
        }
        Step::Envoy => {
            let idle = world.envoy_slots(content, me)
                > world.strategy.as_ref()?.nations.get(me)?.envoys.len() as i32;
            let suggest::Posting { code, follows } =
                suggest::posting(content, world).filter(|_| idle)?;
            let name = grand::name_of(content, &code);
            led(
                "Send an envoy",
                match follows {
                    Some(months) => format!(
                        "Envoys win smaller states over, week by week. {name} could follow your lead in about {}.",
                        if months <= 1 {
                            "a month".into()
                        } else {
                            format!("{months} months")
                        }
                    ),
                    None => format!(
                        "Envoys build influence, week by week. {name} is a good place to begin."
                    ),
                },
                format!("Go to {name}"),
                Go::Posting(code),
                vec![Spot::Order(Task::Envoy), Spot::Ministry(Tab::Influence)],
            )
        }
        Step::Law => {
            let (law, odds) = suggest::law(content, world)?;
            let who = if elected(world) {
                "Parties and interest groups"
            } else {
                "The groups around the leadership"
            };
            led(
                "Propose a law",
                format!(
                    "{who} decide whether a law gets through. {} has a {odds}% chance.",
                    law.label()
                ),
                "Show me this law".into(),
                Go::Law(law),
                vec![
                    Spot::Order(Task::Law),
                    Spot::Choice("Laws".into()),
                    Spot::Ministry(Tab::Factions),
                ],
            )
        }
        Step::Build => {
            let (what, _, why) = suggest::works(content, world)?;
            led(
                "Build something",
                format!(
                    "New works bring jobs, goods and tax. A good choice today: {}. {why}",
                    what.to_lowercase()
                ),
                "Open industry".into(),
                Go::Open(Tab::Industry),
                vec![
                    Spot::Order(Task::Build),
                    Spot::Choice("Construction".into()),
                    Spot::Ministry(Tab::Industry),
                ],
            )
        }
        Step::Research => {
            let tech = suggest::study(content, world)?;
            led(
                "Start research",
                format!(
                    "Your laboratories work on what you choose. {} is quick and useful.",
                    tech.name
                ),
                "Open research".into(),
                Go::Open(Tab::Research),
                vec![
                    Spot::Order(Task::Research),
                    Spot::Choice("Laboratories".into()),
                    Spot::Ministry(Tab::Research),
                ],
            )
        }
        Step::Deal => {
            let found = [
                (sim_core::Pact::Trade, "a trade agreement"),
                (sim_core::Pact::Nonaggression, "a promise not to attack"),
            ]
            .into_iter()
            .find_map(|(pact, words)| {
                let (other, _) = suggest::partner(content, world, pact)?;
                Some((other, words))
            });
            let spots = vec![Spot::Order(Task::Deal), Spot::Ministry(Tab::Diplomacy)];
            if let Some((other, words)) = found {
                let name = grand::name_of(content, &other.0);
                led(
                    "Sign a deal",
                    format!("{name} would accept {words} today. A tick on the button means yes."),
                    format!("Go to {name}"),
                    Go::Country(other),
                    spots,
                )
            } else {
                led(
                    "Sign a deal",
                    "No power would sign with you today. Open the ones who like you best, and hover an offer to see what holds them back.".into(),
                    "Open diplomacy".into(),
                    Go::Open(Tab::Diplomacy),
                    spots,
                )
            }
        }
        Step::Clock => plain(
            "Let time run",
            format!(
                "{keys} starts and stops the clock, and 1 to 5 set the speed. Let a few days pass. Meanwhile, drag the map and scroll to look closer."
            ),
            vec![Spot::Clock],
        ),
        Step::Power => {
            let polity = world.politics_of(me)?;
            let text = if elected(world) {
                match suggest::next_vote(polity) {
                    Some(day) => format!(
                        "Voters decide whether you stay. The next election is on {}, so watch your approval.",
                        theme::long_date(day)
                    ),
                    None => "Voters decide whether you stay, so watch your approval.".into(),
                }
            } else {
                format!(
                    "Nobody votes you out here. Your inner circle can: its loyalty is {} of 100 and must stay above 35.",
                    polity.loyalty
                )
            };
            led(
                "Stay in power",
                text,
                "Open politics".into(),
                Go::Open(Tab::Factions),
                vec![Spot::Ministry(Tab::Factions)],
            )
        }
        Step::Trouble => {
            let first = grand::alerts::alerts(content, world).into_iter().next();
            let text = "Flags under the top bar warn you of trouble, and the red ones cannot wait. Click one to deal with it.";
            match first {
                Some(alert) => led(
                    "React to trouble",
                    text.into(),
                    alert.title,
                    Go::Alert(alert.target),
                    vec![Spot::Alerts],
                ),
                None => plain("React to trouble", text.into(), vec![]),
            }
        }
        Step::Farewell => {
            // The second card comes a month after the answer at the earliest.
            let ahead = world
                .first_situation()
                .filter(|_| world.day.units() < 30)
                .map_or_else(String::new, |s| format!("{} ", s.ahead));
            plain(
                "The country is yours",
                format!(
                    "{ahead}\"What now?\" lists the most useful next steps, and a short note explains each page when you first need it."
                ),
                vec![Spot::Ministry(Tab::Guide)],
            )
        }
    })
}

/// What the player pressed on a lesson.
enum Press {
    None,
    Next,
    End,
    Go(Go),
}

#[derive(Default)]
pub struct Tour {
    /// Step and state the cached lesson belongs to.
    key: Option<(Step, u32, usize)>,
    lesson: Option<Lesson>,
    /// Step the fields below were noted for.
    since: Option<Step>,
    from_day: u32,
    /// Since when the pointer has rested on a number, and whether that was enough.
    reading: Option<f64>,
    read: bool,
    /// "Done" shown above the next card until this time.
    praise: Option<(Step, &'static str)>,
    height: f32,
}

/// A pulsing brass frame with a pointer, drawn over the panels but never in the way.
fn frame(ctx: &egui::Context, target: Rect, pointer: bool) {
    let screen = ctx.content_rect();
    let time = ctx.input(|i| i.time);
    let pulse = (0.5 + 0.5 * (time * 3.2).sin()) as f32;
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Middle,
        Id::unique("tour_frame"),
    ));
    let rect = target
        .expand(3.0 + 2.0 * pulse)
        .intersect(screen.shrink(1.0));
    for (grow, width, color) in [
        (3.0, 5.0_f32, BRASS.gamma_multiply(0.18 + 0.22 * pulse)),
        (0.0, 2.0, BRASS_BRIGHT),
    ] {
        painter.rect_stroke(
            rect.expand(grow),
            1.0,
            Stroke::new(width, color),
            egui::StrokeKind::Outside,
        );
    }
    // The pointer would only cover the neighbours of a wide button or a number.
    if !pointer || (150.0..400.0).contains(&target.width()) || rect.top() < 30.0 {
        ctx.request_repaint_after(Duration::from_millis(33));
        return;
    }
    // The pointer stands on whichever side has room.
    let reach = 13.0 + 5.0 * pulse;
    let (tip, out) = if rect.right() + 40.0 < screen.right() {
        (rect.right_center(), vec2(1.0, 0.0))
    } else if rect.bottom() + 40.0 < screen.bottom() {
        (rect.center_bottom(), vec2(0.0, 1.0))
    } else {
        (rect.left_center(), vec2(-1.0, 0.0))
    };
    let tip = tip + out * reach;
    let side = vec2(-out.y, out.x) * 9.0;
    painter.add(egui::Shape::convex_polygon(
        vec![tip, tip + out * 14.0 + side, tip + out * 14.0 - side],
        BRASS_BRIGHT,
        Stroke::new(1.0_f32, material::SEAM),
    ));
    ctx.request_repaint_after(Duration::from_millis(33));
}

impl GameApp {
    pub(crate) fn tour_start(&mut self, from_beginning: bool) {
        let saved = &mut self.guidance.saved;
        if from_beginning || saved.step.is_none() {
            saved.step = Some(Step::Numbers.key().into());
        }
        if from_beginning {
            saved.read.clear();
        }
        saved.running = true;
        saved.finished = false;
        saved.notes = true;
        self.guidance.tour = Tour::default();
    }
    fn tour_step(&self) -> Step {
        let key = self.guidance.saved.step.as_deref();
        key.and_then(Step::from_key).unwrap_or(Step::Numbers)
    }
    fn tour_go_on(&mut self) {
        let saved = &mut self.guidance.saved;
        let step = saved.step.as_deref().and_then(Step::from_key);
        match step.unwrap_or(Step::Numbers).next() {
            Some(next) => saved.step = Some(next.key().into()),
            None => {
                saved.running = false;
                saved.finished = true;
                saved.step = None;
            }
        }
    }
    fn tour_done(&mut self, ctx: &egui::Context, step: Step, marks: &[(Spot, Rect)]) -> bool {
        let Some(world) = &self.world else {
            return false;
        };
        let day = world.day.units();
        let tour = &mut self.guidance.tour;
        if tour.since != Some(step) {
            *tour = Tour {
                since: Some(step),
                from_day: day,
                praise: tour.praise,
                height: tour.height,
                ..Default::default()
            };
        }
        if let Some(task) = step.task() {
            return suggest::ever(world, task);
        }
        match step {
            Step::Numbers => {
                let over = ctx.input(|i| i.pointer.hover_pos()).is_some_and(|at| {
                    marks
                        .iter()
                        .any(|(spot, rect)| matches!(spot, Spot::Readout(_)) && rect.contains(at))
                });
                let now = ctx.input(|i| i.time);
                if over {
                    // A second is enough to read a line, and the player reads on at will.
                    let from = *tour.reading.get_or_insert(now);
                    tour.read |= now - from > 1.0;
                } else {
                    tour.reading = None;
                }
                // The button leads on when a letter waits; it should not open by surprise.
                tour.read && !over && !letter_waits(world)
            }
            Step::Clock => day >= tour.from_day + 3,
            // Whoever plays on has read it, and "What now?" needs the place.
            Step::Farewell => day >= tour.from_day + 10,
            _ => false,
        }
    }
    /// On the first day the tour says what a decision costs before the first letter opens.
    pub(crate) fn tour_holds_letter(&self) -> bool {
        self.guidance.saved.running
            && self.tour_step() == Step::Numbers
            && self
                .world
                .as_ref()
                .is_some_and(|w| w.day.units() == 0 && letter_waits(w))
    }
    /// Where the card of a running tour stands.
    pub(crate) fn tour_rect(&self, ctx: &egui::Context) -> Option<Rect> {
        let strategic = self.world.as_ref().is_some_and(|w| w.strategy.is_some());
        if !strategic || !self.guidance.saved.running {
            return None;
        }
        let slot = self.guide_slot(ctx)?;
        let height = self.guidance.tour.height.clamp(80.0, slot.height());
        Some(Rect::from_min_size(slot.min, vec2(slot.width(), height)))
    }
    /// The words of a step, renewed when an order was given or ten days have passed:
    /// advice that shifts with every passing day would be unreadable.
    fn lesson_of(&mut self, step: Step) -> Option<Lesson> {
        let world = self.world.as_ref()?;
        let tour = &mut self.guidance.tour;
        let (day, len) = (world.day.units(), world.journal.len());
        let stale = tour
            .key
            .is_none_or(|(s, d, l)| s != step || l != len || day >= d + 10);
        if stale {
            let keys = self.preferences.active.pause.name();
            tour.lesson = lesson(step, &self.content, world, keys);
            tour.key = Some((step, day, len));
        }
        tour.lesson.clone()
    }
    pub(super) fn tour_card(&mut self, ctx: &egui::Context, marks: &[(Spot, Rect)]) {
        let mut step = self.tour_step();
        if self.tour_done(ctx, step, marks) {
            self.tour_go_on();
            if self.guidance.saved.finished {
                self.advisor_board(ctx);
                return;
            }
            step = self.tour_step();
            self.guidance.tour.praise = Some((step, "Well done."));
        }
        // Steps that make no sense today are passed over.
        let lesson = loop {
            if self.world.is_none() {
                return;
            }
            if let Some(lesson) = self.lesson_of(step) {
                break lesson;
            }
            self.tour_go_on();
            step = self.tour_step();
        };
        let progress = self.world.as_ref().map(|world| {
            let steps: Vec<Step> = Step::planned(world).collect();
            let place = steps.iter().position(|s| *s == step).unwrap_or(0);
            (place, steps.len())
        });
        let last = step.next().is_none();
        let next = if last { "Start governing" } else { "Next" };
        let end = (!last).then_some(("End the tour", "You can pick it up again from the Guide."));
        match self.lesson_board(ctx, step, &lesson, marks, progress, (next, end)) {
            Press::None => {}
            Press::Next => {
                self.guidance.tour.praise = None;
                self.tour_go_on();
            }
            Press::End => self.guidance.saved.running = false,
            Press::Go(go) => {
                if step == Step::Numbers {
                    self.tour_go_on();
                }
                self.follow(ctx, go);
            }
        }
    }
    /// The note the open page still owes the player.
    pub(super) fn note_due(&self) -> Option<Step> {
        let saved = &self.guidance.saved;
        let world = self.world.as_ref().filter(|_| saved.notes)?;
        Step::NOTES.into_iter().find(|step| {
            !saved.read.iter().any(|key| key == step.key())
                && step.task().is_none_or(|task| !suggest::ever(world, task))
                && match step.tab() {
                    Some(tab) => tab == self.tab && self.selected_page_is_mine(*step),
                    // Only what is truly urgent calls for a word on trouble.
                    None => {
                        self.tab == Tab::Overview
                            && world.day.units() > 0
                            && grand::alerts::alerts(&self.content, world)
                                .iter()
                                .any(|a| a.color == theme::BAD)
                    }
                }
        })
    }
    /// Pages about home are explained at home.
    fn selected_page_is_mine(&self, step: Step) -> bool {
        matches!(step, Step::Envoy | Step::Deal)
            || self
                .world
                .as_ref()
                .is_some_and(|w| w.player == self.selected)
    }
    pub(super) fn note_card(&mut self, ctx: &egui::Context, step: Step, marks: &[(Spot, Rect)]) {
        let read = |app: &mut Self| app.guidance.saved.read.push(step.key().into());
        let Some(lesson) = self.lesson_of(step) else {
            // Nothing to do here today; the next visit may bring it.
            self.advisor_board(ctx);
            return;
        };
        let end = Some(("No more notes", "The tour in the Guide brings them back."));
        match self.lesson_board(ctx, step, &lesson, marks, None, ("Got it", end)) {
            Press::None => {}
            Press::Next => read(self),
            Press::End => self.guidance.saved.notes = false,
            Press::Go(go) => {
                if step.task().is_none() {
                    read(self);
                }
                self.follow(ctx, go);
            }
        }
    }
    /// One lesson on its plate, with the control it is about framed.
    fn lesson_board(
        &mut self,
        ctx: &egui::Context,
        step: Step,
        lesson: &Lesson,
        marks: &[(Spot, Rect)],
        progress: Option<(usize, usize)>,
        (next, end): (&str, Option<(&str, &str)>),
    ) -> Press {
        let Some(slot) = self.guide_slot(ctx) else {
            return Press::None;
        };
        // A panel that is already open needs no pointer to its sign.
        let open = step.tab() == Some(self.tab);
        let spot = lesson
            .spots
            .iter()
            .filter(|spot| !(open && matches!(spot, Spot::Ministry(_))))
            .find_map(|spot| marks.iter().find(|(found, _)| found == spot));
        if let Some((_, rect)) = spot {
            // Beside an open page the pointer would stand on its text.
            let beside_page = rect.width() < 60.0 && self.tab != Tab::Overview;
            frame(ctx, *rect, !beside_page);
        }
        let ordering = spot.is_some_and(|(spot, _)| matches!(spot, Spot::Order(_)));
        // The button would only open the page that is open.
        let there = open && matches!(&lesson.go, Some((_, Go::Open(tab))) if *tab == self.tab);
        let height = self.guidance.tour.height.clamp(80.0, slot.height());
        let rect = Rect::from_min_size(slot.min, vec2(slot.width(), height));
        // It stays as long as the step, so that no button moves under the pointer.
        let praise = self
            .guidance
            .tour
            .praise
            .filter(|(earned, _)| *earned == step)
            .map(|(_, text)| text);
        let mut press = Press::None;
        let icon = if progress.is_some() {
            "compass"
        } else {
            "info"
        };
        let used = board(ctx, "tour", rect, (icon, &lesson.title), |ui| {
            ui.spacing_mut().item_spacing.y = 7.0;
            // Progress as a divided strip along the foot, clear of any title.
            if let Some((place, count)) = progress {
                let share = (rect.width() - 20.0) / count as f32;
                for index in 0..count {
                    let left = rect.left() + 10.0 + index as f32 * share;
                    let color = if index <= place {
                        BRASS_BRIGHT
                    } else {
                        BRASS.gamma_multiply(0.3)
                    };
                    ui.painter().hline(
                        left..=left + share - 3.0,
                        rect.bottom() - 5.0,
                        Stroke::new(2.0_f32, color),
                    );
                }
            }
            if let Some(praise) = praise {
                ui.horizontal(|ui| {
                    ui.label(theme::icon_text("check_circle", 15.0, theme::GOOD));
                    ui.label(
                        RichText::new(praise)
                            .font(theme::bold(13.5))
                            .color(theme::GOOD),
                    );
                });
            }
            ui.add(
                egui::Label::new(
                    RichText::new(theme::told(&lesson.text))
                        .font(theme::body(14.5))
                        .color(PARCHMENT),
                )
                .wrap(),
            );
            if ordering {
                ui.label(
                    RichText::new("Press the framed button. Hover it first to see the price.")
                        .font(theme::body(13.0))
                        .color(BRASS),
                );
            }
            if let Some((label, target)) = &lesson.go
                && !ordering
                && !there
                && theme::primary_button_sized(ui, true, label, ui.available_width()).clicked()
            {
                press = Press::Go(target.clone());
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if material::text_button(ui, true, next, 13.0).clicked() {
                    press = Press::Next;
                }
                if let Some((label, hover)) = end
                    && material::text_button(ui, true, label, 13.0)
                        .on_hover_text(hover)
                        .clicked()
                {
                    press = Press::End;
                }
            });
            ui.add_space(4.0);
        });
        if (used - self.guidance.tour.height).abs() > 0.5 {
            self.guidance.tour.height = used;
            ctx.request_repaint();
        }
        press
    }

    /// The start of the Guide page: the tour, the keys and what to do now.
    pub(crate) fn guide_intro(&mut self, ui: &mut egui::Ui) {
        use screens::kit::*;
        if self.world.as_ref().is_some_and(|w| w.strategy.is_some()) {
            let saved = &self.guidance.saved;
            let (title, text, labels): (_, _, &[&str]) = if saved.running {
                (
                    "The guided tour is running",
                    "Its card stands on the map, under the row of flags.",
                    &["End the tour"],
                )
            } else if saved.step.is_some() && !saved.finished {
                (
                    "Pick up the guided tour",
                    "It waits where you left it. Things you have done since then count.",
                    &["Go on", "Start again"],
                )
            } else {
                (
                    "Guided tour",
                    "A few short steps on the real screens, starting with your first decision. Afterwards, a short note explains each page when you first need it.",
                    &["Show me around"],
                )
            };
            match (
                saved.running,
                advice(ui, BRASS, "compass", title, text, labels),
            ) {
                (true, Some(0)) => self.guidance.saved.running = false,
                (false, Some(index)) => {
                    self.tour_start(index == 1);
                    self.tab = Tab::Overview;
                }
                _ => {}
            }
        }
        self.pages_choice(ui);
        Drawer::new("Keys")
            .icon("list")
            .show(ui, |ui| self.key_list(ui));
    }
    fn key_list(&self, ui: &mut egui::Ui) {
        let keys = &self.preferences.active;
        let mut rows: Vec<(String, String)> = vec![
            (keys.pause.name().into(), "Start or stop the clock".into()),
            ("1 to 5".into(), "Speed of the clock".into()),
            (
                keys.next_event.name().into(),
                "Run to the next important event".into(),
            ),
            (keys.save.name().into(), "Save".into()),
            (keys.load.name().into(), "Load the current save file".into()),
            (
                "F1".into(),
                "Settings, where you can change these keys".into(),
            ),
            (
                "Esc".into(),
                "Close the open panel and stop the clock".into(),
            ),
            (
                "Alt + Left / Right".into(),
                "Back and forward through the screens you visited".into(),
            ),
        ];
        rows.extend(self.ministry_keys());
        egui::Grid::new("key_list")
            .num_columns(2)
            .spacing([18.0, 5.0])
            .show(ui, |ui| {
                for (key, what) in rows {
                    shell::key_cap(ui, &key);
                    ui.label(RichText::new(what).color(PARCHMENT));
                    ui.end_row();
                }
            });
    }
}
