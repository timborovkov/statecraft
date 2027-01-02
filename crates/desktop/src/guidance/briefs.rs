//! What a newcomer should know about each country before choosing it.
use super::*;
use theme::{BAD, GOOD, MUTED, WARN};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Challenge {
    Gentle,
    Steady,
    Demanding,
    Harsh,
}
impl Challenge {
    pub fn label(self) -> &'static str {
        match self {
            Self::Gentle => "Gentle start",
            Self::Steady => "Steady start",
            Self::Demanding => "Demanding",
            Self::Harsh => "For experts",
        }
    }
    fn color(self) -> Color32 {
        match self {
            Self::Gentle => GOOD,
            Self::Steady => PARCHMENT,
            Self::Demanding => WARN,
            Self::Harsh => BAD,
        }
    }
    /// One to four lit points, ending at `right`.
    pub fn dots(self, painter: &egui::Painter, right: egui::Pos2) {
        for step in 0..4 {
            let lit = step <= self as i32;
            painter.circle_filled(
                pos2(right.x - 3.5 - (3 - step) as f32 * 11.0, right.y),
                3.5,
                if lit {
                    self.color()
                } else {
                    MUTED.gamma_multiply(0.35)
                },
            );
        }
    }
}
#[derive(Clone, Copy)]
pub struct Brief {
    pub country: &'static str,
    /// The part of the world it lies in.
    pub region: &'static str,
    pub challenge: Challenge,
    /// Why anybody would want to play it.
    pub appeal: &'static str,
    pub problems: [&'static str; 3],
    pub plan: [&'static str; 3],
}
/// Figures behind these notes are the opening values of the campaign data.
pub const BRIEFS: &[Brief] = &[
    Brief {
        country: "USA",
        region: "north_america",
        challenge: Challenge::Gentle,
        appeal: "The strongest economy and the largest armed forces, with interests in every region of the world.",
        problems: [
            "Alliances and spheres cost influence every day",
            "Large armed forces are expensive",
            "Voters care more about home than abroad",
        ],
        plan: [
            "Open the focus tree and choose a direction",
            "Hold your sphere before you widen it",
            "Add trade agreements while you are liked",
        ],
    },
    Brief {
        country: "JPN",
        region: "east_asia",
        challenge: Challenge::Steady,
        appeal: "A rich industrial exporter that depends on imports for much of its food and nearly all its fuel.",
        problems: [
            "Only about half of its food is grown at home",
            "Energy also comes by sea",
            "Small forces in an armed neighbourhood",
        ],
        plan: [
            "Fund a food programme first",
            "Sign trade agreements to keep goods coming",
            "Put your laboratories to work",
        ],
    },
    Brief {
        country: "DEU",
        region: "europe",
        challenge: Challenge::Gentle,
        appeal: "A wealthy economy in the middle of Europe, with strong institutions and good relations with its neighbours.",
        problems: [
            "Voters expect a lot and are hard to please",
            "Modest forces between larger powers",
            "Unspent money and influence bring no benefit",
        ],
        plan: [
            "Begin your first national focus",
            "Send envoys to neighbours in Central Europe",
            "Build factories while the budget is sound",
        ],
    },
    Brief {
        country: "GBR",
        region: "europe",
        challenge: Challenge::Gentle,
        appeal: "A global trading nation with a capable navy and close ties to both Washington and Europe.",
        problems: [
            "A quarter of its food must be bought abroad",
            "Energy falls a little short",
            "Alliances can draw you into distant wars",
        ],
        plan: [
            "Fund food or energy early",
            "Use your four envoys from the first day",
            "Sign trade agreements with willing partners",
        ],
    },
    Brief {
        country: "FRA",
        region: "europe",
        challenge: Challenge::Gentle,
        appeal: "Ample food and power, a strong army and influence across much of Africa.",
        problems: [
            "Rivals court the same African states",
            "Reforms are slow and meet resistance",
            "The armed forces take a large budget share",
        ],
        plan: [
            "Guard the states already in your sphere",
            "Pick one reform and see it through",
            "Export the goods you have in plenty",
        ],
    },
    Brief {
        country: "CHN",
        region: "east_asia",
        challenge: Challenge::Steady,
        appeal: "A fast-growing economy led by one party, with more than a billion people.",
        problems: [
            "Weak offices miss taxes and delay works",
            "Income per head is still low",
            "Growth unsettles older powers",
        ],
        plan: [
            "Build industry early and often",
            "Keep the party's inner circle loyal",
            "Strengthen the civil service",
        ],
    },
    Brief {
        country: "BRA",
        region: "latin_america",
        challenge: Challenge::Steady,
        appeal: "Plenty of food and energy, peaceful borders and the largest economy in South America.",
        problems: [
            "Weak tax collection",
            "Wide gaps between rich and poor",
            "Far from the great markets",
        ],
        plan: [
            "Send envoys to South American neighbours",
            "Raise services as money allows",
            "Sell food and look for investors",
        ],
    },
    Brief {
        country: "IND",
        region: "south_asia",
        challenge: Challenge::Demanding,
        appeal: "The world's largest democracy, on good terms with several rival powers.",
        problems: [
            "Power cuts: a fifth of the energy is missing",
            "Weak offices and low incomes",
            "Disputed borders and armed neighbours",
        ],
        plan: [
            "Start an energy programme at once",
            "Keep good relations with every power",
            "Put research on farming and power",
        ],
    },
    Brief {
        country: "RUS",
        region: "eurasia",
        challenge: Challenge::Demanding,
        appeal: "Vast energy reserves and a large nuclear arsenal, but a much smaller economy than its rivals.",
        problems: [
            "Income leans on energy prices",
            "Forces cost more than the budget allows",
            "Neighbours distrust you",
        ],
        plan: [
            "Turn energy income into factories",
            "Improve relations with your neighbours",
            "Feed the country: food falls short",
        ],
    },
    Brief {
        country: "SAU",
        region: "middle_east",
        challenge: Challenge::Demanding,
        appeal: "A monarchy with enough oil to move the world price, where the clergy holds great influence.",
        problems: [
            "Half of all food must be imported",
            "Nearly all income comes from oil",
            "No elections, so discontent stays hidden",
        ],
        plan: [
            "Start a food programme on the first day",
            "Keep the royal house and clergy content",
            "Use oil money to build other industries",
        ],
    },
    Brief {
        country: "ZAF",
        region: "africa",
        challenge: Challenge::Demanding,
        appeal: "A young democracy with wide respect abroad and the largest economy in its region.",
        problems: [
            "Many people are out of work",
            "Limited money for high expectations",
            "Small forces and few envoys",
        ],
        plan: [
            "Win your neighbours with envoys",
            "Spend on services with care",
            "Build industries that hire",
        ],
    },
    Brief {
        country: "IRN",
        region: "middle_east",
        challenge: Challenge::Harsh,
        appeal: "A republic with large energy reserves, where clerics share power with elected institutions.",
        problems: [
            "Few friends and strong opponents",
            "Reformers and hardliners pull apart",
            "Unrest can grow into a revolution",
        ],
        plan: [
            "Watch unrest and loyalty every month",
            "Seek a pact with one large power",
            "Raise approval before provoking rivals",
        ],
    },
    Brief {
        country: "CUB",
        region: "caribbean",
        challenge: Challenge::Harsh,
        appeal: "A small island under one party, close to a powerful and hostile neighbour.",
        problems: [
            "Short of both energy and food",
            "Tiny income, few trading partners",
            "If ignored, unrest can become revolution",
        ],
        plan: [
            "Fund food and energy before anything else",
            "Find buyers and lenders abroad",
            "Keep the ruling circle loyal",
        ],
    },
    Brief {
        country: "PRK",
        region: "east_asia",
        challenge: Challenge::Harsh,
        appeal: "A closed state with a very large army and severe shortages of food and energy.",
        problems: [
            "A third of food and energy is missing",
            "The administration barely works",
            "Nearly everyone distrusts you",
        ],
        plan: [
            "Fund food before the armed forces",
            "Rely on the few friends you have",
            "Offer lower tension in return for aid",
        ],
    },
    Brief {
        country: "MMR",
        region: "southeast_asia",
        challenge: Challenge::Harsh,
        appeal: "A fertile country under military rule, isolated by much of the world.",
        problems: [
            "The weakest administration of all",
            "A quarter of the energy is missing",
            "Officers may turn on each other",
        ],
        plan: [
            "Start an energy programme",
            "Keep the security services content",
            "Improve relations with each neighbour",
        ],
    },
];
pub fn of(country: &str) -> Option<Brief> {
    let first = BRIEFS.iter().copied().find(|b| b.country == country);
    first.or_else(|| {
        let (country, b) = sim_core::added_brief(country)?;
        let levels = [
            Challenge::Gentle,
            Challenge::Steady,
            Challenge::Demanding,
            Challenge::Harsh,
        ];
        Some(Brief {
            country,
            region: sim_core::home_region(country),
            challenge: *levels.get(usize::from(b.challenge))?,
            appeal: b.appeal,
            problems: b.problems,
            plan: b.plan,
        })
    })
}
/// How many countries the short list for a new campaign holds.
const FIRST_CHOICES: usize = 6;
/// A good country for a first campaign, and the kind of game it gives.
pub struct FirstChoice {
    pub country: CountryId,
    pub name: String,
    /// The kind of game in a word or two.
    pub game: &'static str,
    /// What greets the player there.
    pub lead: String,
}
impl FirstChoice {
    pub fn sentence(&self) -> String {
        format!("{} {}", self.game, self.lead)
    }
}
/// Good countries for a first campaign. The rule knows no country by name: it takes the
/// easiest starts, the largest economy first, and passes over any that opens with the same
/// situation, or lies in the same part of the world, as one it already has. In the order of
/// their names, so none comes first.
pub fn first_choices(content: &Content) -> Vec<FirstChoice> {
    if content.strategy.is_none() {
        return vec![];
    }
    let mut starts: Vec<_> = (content.countries.iter())
        .filter_map(|c| {
            let brief = of(&c.id.0).filter(|b| b.challenge <= Challenge::Steady)?;
            Some((brief, c, sim_core::opened_by(&c.id)?))
        })
        .collect();
    starts.sort_by_key(|(brief, c, _)| (brief.challenge, std::cmp::Reverse(c.gdp), &c.id));
    let mut taken: Vec<(&str, &str)> = vec![];
    let mut found = vec![];
    for (brief, c, opening) in starts {
        let known = |(r, s): &(&str, &str)| *r == brief.region || *s == opening.situation;
        if found.len() == FIRST_CHOICES || taken.iter().any(known) {
            continue;
        }
        taken.push((brief.region, opening.situation));
        found.push(FirstChoice {
            country: c.id.clone(),
            name: c.name.clone(),
            game: opening.game,
            lead: opening.lead.to_string(),
        });
    }
    found.sort_by(|a, b| a.name.cmp(&b.name));
    found
}
/// Name and challenge, for the list of countries.
pub fn hint(id: &CountryId, name: &str) -> String {
    of(&id.0).map_or_else(
        || name.to_owned(),
        |b| format!("{name} · {}", b.challenge.label()),
    )
}

fn list(ui: &mut egui::Ui, icon: &str, color: Color32, title: &str, lines: &[&str]) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.label(
            RichText::new(title)
                .font(theme::bold(13.5))
                .color(BRASS_BRIGHT),
        );
        for line in lines {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(theme::icon_text(icon, 12.5, color));
                ui.add(
                    egui::Label::new(
                        RichText::new(*line)
                            .font(theme::body(13.0))
                            .color(PARCHMENT),
                    )
                    .wrap(),
                );
            });
        }
    });
}
/// One country of the short list: flag, name and the kind of game.
fn choice(ui: &mut egui::Ui, c: &FirstChoice, full: bool, chosen: bool) -> bool {
    let flag = if full { 36.0 } else { 26.0 };
    let width = ui.available_width();
    let left = flag + 20.0;
    let p = ui.painter();
    let title = p.layout_no_wrap(c.name.clone(), theme::bold(14.0), PARCHMENT);
    let sentence = c.sentence();
    let words = match full {
        true => p.layout(
            sentence.clone(),
            theme::body(12.5),
            MUTED,
            width - left - 8.0,
        ),
        false => p.layout_no_wrap(c.game.into(), theme::body(12.5), MUTED),
    };
    let height = match full {
        true => title.size().y + words.size().y + 9.0,
        false => 25.0,
    };
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), egui::Sense::click());
    response.widget_info(|| {
        let label = format!("{}. {sentence}", c.name);
        egui::WidgetInfo::selected(egui::Role::Button, true, chosen, label)
    });
    if ui.is_rect_visible(rect) {
        let state = material::State::of(&response, true).on(chosen);
        material::button(ui.painter(), rect, material::Tone::Plain, state);
        let cloth = Rect::from_min_size(
            pos2(rect.left() + 9.0, rect.center().y - flag * 0.375),
            vec2(flag, flag * 0.75),
        );
        theme::paint_flag(ui.ctx(), ui.painter(), cloth, &c.country.0);
        let (at, below) = if full {
            let at = rect.min + vec2(left, 4.0);
            (at, at + vec2(0.0, title.size().y + 1.0))
        } else {
            let middle = |size: Vec2| rect.center().y - size.y / 2.0;
            (
                pos2(rect.left() + left, middle(title.size())),
                pos2(rect.right() - words.size().x - 8.0, middle(words.size())),
            )
        };
        ui.painter().galley(at, title, PARCHMENT);
        ui.painter().galley(below, words, MUTED);
    }
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if full {
        response.clicked()
    } else {
        response.on_hover_text(sentence).clicked()
    }
}
impl GameApp {
    /// The page for a new campaign opens on one of the short list by chance, so that no country is the
    /// first choice of the game itself.
    pub(crate) fn suggest_country(&mut self, chance: u64) {
        let mut choices = first_choices(&self.content);
        if !choices.is_empty() {
            let at = (chance % choices.len() as u64) as usize;
            self.choose_country(choices.swap_remove(at).country);
        }
    }
    /// The short list above all countries, while nobody is searched. With less than `room`
    /// for the sentences each country keeps one line and tells the rest when pointed at.
    /// Returns the country the player picked.
    pub(crate) fn first_choices(&self, ui: &mut egui::Ui, room: f32) -> Option<CountryId> {
        const FULL: f32 = 62.0;
        let found = first_choices(&self.content);
        if found.is_empty() {
            return None;
        }
        let full = room > FULL * found.len() as f32;
        let heading = |ui: &mut egui::Ui, text: &str| {
            ui.label(
                RichText::new(text)
                    .font(theme::bold(14.0))
                    .color(BRASS_BRIGHT),
            );
        };
        let mut picked = None;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            heading(ui, "Good first countries");
            for c in found {
                if choice(ui, &c, full, c.country == self.selected) {
                    picked = Some(c.country);
                }
            }
            heading(ui, "All countries");
        });
        picked
    }
    /// A plate between the list of countries and the nation card, at the foot of the map.
    pub(crate) fn country_brief(&mut self, ctx: &egui::Context, left: f32, right: f32, foot: f32) {
        let Some(brief) = of(&self.selected.0).filter(|_| self.content.strategy.is_some()) else {
            return;
        };
        let room = right - left - 24.0;
        if room < 230.0 {
            return;
        }
        let top = ctx.content_rect().top();
        let height = self
            .guidance
            .briefing_height
            .clamp(80.0, (foot - top - 24.0).max(80.0));
        let width = room.min(760.0);
        let rect = Rect::from_min_size(
            pos2((left + right - width) / 2.0, foot - height - 12.0),
            vec2(width, height),
        );
        let name = grand::name_of(&self.content, &self.selected.0);
        let used = board(ctx, "country_brief", rect, ("compass", &name), |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            // The challenge sits on the header, at its right end.
            let label = brief.challenge.label();
            let at = pos2(rect.right() - 12.0, rect.top() + 14.0);
            let drawn = ui.painter().text(
                at,
                egui::Align2::RIGHT_CENTER,
                label,
                theme::bold(13.5),
                brief.challenge.color(),
            );
            brief
                .challenge
                .dots(ui.painter(), pos2(drawn.left() - 8.5, at.y));
            ui.add(
                egui::Label::new(
                    RichText::new(brief.appeal)
                        .font(theme::body(14.0))
                        .italics()
                        .color(PARCHMENT),
                )
                .wrap(),
            );
            if let Some(line) = sim_core::first_line(&self.selected) {
                list(ui, "envelope", BRASS_BRIGHT, "On the first day", &[line]);
            }
            let problems = |ui: &mut egui::Ui| {
                list(ui, "warning", WARN, "What to worry about", &brief.problems);
            };
            let plan = |ui: &mut egui::Ui| {
                list(ui, "arrow_right", GOOD, "A first plan", &brief.plan);
            };
            if width > 440.0 {
                ui.columns(2, |cells| {
                    problems(&mut cells[0]);
                    plan(&mut cells[1]);
                });
            } else {
                problems(ui);
                plan(ui);
            }
        });
        if (used - self.guidance.briefing_height).abs() > 0.5 {
            self.guidance.briefing_height = used;
            ctx.request_repaint();
        }
    }
}
