//! Few pages at the start, more as the campaign grows.
//!
//! A government opens with the pages its first weeks need. Every other page joins the
//! rail after a while, or at once when the world gives it something to do. Nothing is out
//! of reach: "More pages" lists what is still to come and opens it, and so do letters,
//! warnings and links. The days are authored pacing. Rules and saves know nothing of this.
use super::*;

/// A page that is not on the rail from the first day.
struct Later {
    tab: Tab,
    /// The day it comes at the latest.
    day: u32,
    /// What it is good for, for the news that it is there.
    about: &'static str,
    /// What brings it sooner; nothing for a page that only its day brings.
    sooner: Option<&'static str>,
}
const fn later(tab: Tab, day: u32, about: &'static str, sooner: Option<&'static str>) -> Later {
    Later {
        tab,
        day,
        about,
        sooner,
    }
}
static LATER: &[Later] = &[
    later(
        Tab::Research,
        14,
        "your laboratories wait for a task",
        Some("when research needs you"),
    ),
    later(
        Tab::Politics,
        21,
        "your cabinet and how the state is run",
        None,
    ),
    later(
        Tab::Provinces,
        45,
        "roads, ports and the mood in each part of the country",
        Some("when a province is in trouble"),
    ),
    later(
        Tab::Military,
        60,
        "your forces, their stores and plans",
        Some("when a war, a crisis or an uprising touches you"),
    ),
    later(
        Tab::Population,
        75,
        "who your people are and how they live",
        None,
    ),
    later(
        Tab::Council,
        90,
        "world organisations, sanctions and intelligence",
        Some("when a crisis or a vote concerns you"),
    ),
    later(
        Tab::Standing,
        120,
        "your rank and how far your ambition has come",
        None,
    ),
    later(
        Tab::Finance,
        150,
        "bonds, the central bank and loans to others",
        Some("when debt becomes a problem"),
    ),
    later(
        Tab::Analysis,
        180,
        "charts of what has happened so far",
        None,
    ),
];
fn entry(tab: Tab) -> Option<&'static Later> {
    LATER.iter().find(|l| l.tab == tab)
}
/// Debt of this share of a year's output deserves its page, in basis points.
const HEAVY_DEBT: i64 = 6_000;

/// Whether the state of the world already gives this page something to do.
fn needed(content: &Content, world: &World, tab: Tab) -> bool {
    let Some(state) = &world.strategy else {
        return true;
    };
    let me = &world.player;
    if entry(tab).is_none_or(|l| world.day.units() >= l.day) {
        return true;
    }
    let crisis = || {
        let mut crises = state.statecraft.crises.iter();
        crises.any(|c| c.side(me).is_some())
    };
    match tab {
        Tab::Military => {
            state.wars_of(me).next().is_some() || advisor::foremost(world).is_some() || crisis()
        }
        Tab::Council => crisis(),
        Tab::Finance => {
            world.debt_share(content, me) >= HEAVY_DEBT || world.debt_trouble(content, me).is_some()
        }
        Tab::Research => suggest::ever(world, Task::Research),
        _ => false,
    }
}
/// Whether the page about nuclear weapons concerns this country at all.
fn nuclear_matters(content: &Content, world: &World) -> bool {
    let Some(state) = &world.strategy else {
        return true;
    };
    let me = &world.player;
    world.nuclear_power(content, me) || state.nuclear.standoffs.iter().any(|s| s.binds(me))
}

/// What the player has opened by hand or by need, kept beside the tour. It belongs to one
/// campaign, so a new one starts small again.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pages {
    /// Seed and country.
    campaign: String,
    opened: Vec<String>,
    /// The page about nuclear weapons inside Military was asked for.
    nuclear: bool,
    /// Every page, always, for those who know the game.
    pub all: bool,
}

impl GameApp {
    /// Whether the rail shows this page today.
    pub(crate) fn page_shown(&self, tab: Tab) -> bool {
        let pages = &self.guidance.saved.pages;
        let Some(world) = self.world.as_ref().filter(|w| w.strategy.is_some()) else {
            return true;
        };
        pages.all
            || entry(tab).is_none()
            || pages.opened.iter().any(|t| t == shell::tab_title(tab))
            || needed(&self.content, world, tab)
    }
    /// Remembers pages the world, a warning or the player brought up, and tells of new ones.
    pub(crate) fn keep_pages(&mut self, ctx: &egui::Context) {
        let Some(world) = self.world.as_ref().filter(|w| w.strategy.is_some()) else {
            return;
        };
        let campaign = format!("{}-{:x}", world.player.0, world.seed);
        let known = self.guidance.saved.pages.campaign == campaign;
        if !known {
            let all = self.guidance.saved.pages.all;
            self.guidance.saved.pages = Pages {
                campaign,
                all,
                ..Pages::default()
            };
            self.shell.fresh_pages.clear();
        }
        let pages = &self.guidance.saved.pages;
        let come: Vec<&Later> = LATER
            .iter()
            .filter(|l| !pages.opened.iter().any(|t| t == shell::tab_title(l.tab)))
            .filter(|l| {
                self.tab == l.tab
                    || self.shell.marks.iter().any(|(tab, _)| *tab == l.tab)
                    || needed(&self.content, world, l.tab)
            })
            .collect();
        let (now, day) = (ctx.input(|i| i.time), world.day);
        // Several at once means a campaign that was loaded or runs fast; nobody reads nine lines.
        let tell = known && day.units() > 0 && !pages.all && come.len() < 3;
        for page in come {
            let title = shell::tab_title(page.tab);
            self.guidance.saved.pages.opened.push(title.into());
            if tell && self.tab != page.tab {
                self.shell.fresh_pages.push(page.tab);
                let text = format!("New page: {title}, {}.", page.about);
                self.shell.notices.tell(text, day, page.tab, now);
            }
        }
        let open = self.tab;
        self.shell.fresh_pages.retain(|tab| *tab != open);
        let pages = &self.guidance.saved.pages;
        // Once nothing is held back any more, the list that leads to it is gone as well.
        let nuclear = pages.all
            || pages.nuclear
            || nuclear_matters(&self.content, world)
            || self.pages_to_come().is_empty();
        grand::military::offer_nuclear(ctx, nuclear);
    }
    /// Pages that are still to come.
    pub(crate) fn pages_to_come(&self) -> Vec<Tab> {
        let later = LATER.iter().map(|l| l.tab);
        later.filter(|tab| !self.page_shown(*tab)).collect()
    }
    /// The list behind "More pages".
    pub(crate) fn more_pages(&mut self, ui: &mut egui::Ui) {
        let Some(world) = &self.world else {
            return;
        };
        let today = world.day.units();
        let nuclear = !self.guidance.saved.pages.nuclear && !nuclear_matters(&self.content, world);
        ui.set_width(300.0);
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
            let text =
                "These pages join the list when you need them. You can open any of them now.";
            ui.label(RichText::new(text).font(theme::body(13.0)).color(PARCHMENT));
        });
        let mut open = None;
        for tab in self.pages_to_come() {
            let Some(page) = entry(tab) else { continue };
            let sooner = page
                .sooner
                .map_or_else(String::new, |s| format!(", or {s}"));
            let hint = format!(
                "{}: {}.\nComes in {}{sooner}.",
                shell::tab_title(tab),
                page.about,
                advisor::time(page.day.saturating_sub(today).max(1)),
            );
            let row = theme::menu_row(ui, shell::tab_icon(tab), shell::tab_title(tab));
            if row.on_hover_text(hint).clicked() {
                open = Some((tab, false));
                ui.close();
            }
        }
        if nuclear {
            let row = theme::menu_row(ui, "radioactive", "Nuclear weapons");
            let hint = "Your country has none. The page stands inside Military.";
            if row.on_hover_text(hint).clicked() {
                open = Some((Tab::Military, true));
                ui.close();
            }
        }
        ui.separator();
        if theme::menu_row(ui, "list", "Always show every page").clicked() {
            self.guidance.saved.pages.all = true;
            ui.close();
        }
        if let Some((tab, nuclear)) = open {
            if nuclear {
                self.guidance.saved.pages.nuclear = true;
                grand::military::open_page(ui.ctx(), grand::military::Page::Nuclear);
            }
            self.tab = tab;
        }
    }
    /// On the Guide page, the way back from "Always show every page".
    pub(super) fn pages_choice(&mut self, ui: &mut egui::Ui) {
        use screens::kit::advice;
        if !self.guidance.saved.pages.all {
            return;
        }
        let text = "New campaigns can start with the pages of the first weeks and show the others when you need them.";
        let labels = &["Show pages step by step"];
        if advice(ui, BRASS, "list", "Every page is shown", text, labels).is_some() {
            self.guidance.saved.pages.all = false;
        }
    }
    /// Optional advice waits for its page; duties never do.
    pub(super) fn leads_to_shown(&self, item: &advisor::Advice) -> bool {
        let tab = match &item.go {
            Go::Open(tab) => Some(*tab),
            Go::Alert(target) => strategy_ui::alert_tab(target),
            _ => None,
        };
        matches!(item.color, theme::BAD | theme::WARN) || tab.is_none_or(|t| self.page_shown(t))
    }
}
