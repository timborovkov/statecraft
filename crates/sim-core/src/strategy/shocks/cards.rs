//! Decision cards about disasters and epidemics. They lie on the same desk as stories.
use super::super::views::{money_text, target_name};
use super::*;

const DISASTER: &str = "shock:";
const FEVER: &str = "fever:";
/// Before the event of a paper that waits without stopping the clock.
const WAITS: &str = "wait:";
const YEAR: u32 = 365;
/// Cards about disasters and first patients in 365 days. Catastrophes and full hospitals
/// always bring one, and count.
pub const CALLS_A_YEAR: usize = 2;
pub(in crate::strategy) fn is_shock_card(event: &str) -> bool {
    read_call(event).is_some()
}
impl PendingDecision {
    /// It waits until the player looks at it: no window opens and the clock runs on.
    pub fn waits(&self) -> bool {
        self.event.starts_with(WAITS)
    }
}
enum Call {
    Disaster(u64),
    /// The first patients, then full hospitals.
    Fever(u64, bool),
}
fn read_call(event: &str) -> Option<Call> {
    let event = event.strip_prefix(WAITS).unwrap_or(event);
    if let Some(id) = event.strip_prefix(DISASTER) {
        return id.parse().ok().map(Call::Disaster);
    }
    let (id, stage) = event.strip_prefix(FEVER)?.split_once(':')?;
    Some(Call::Fever(id.parse().ok()?, stage == "full"))
}
fn tag(icon: &'static str, tone: i32, text: String) -> StoryTag {
    StoryTag { text, icon, tone }
}
/// The answer to a card about an epidemic that changes nothing, and the one that silence gives.
const KEEP: usize = 4;
/// Answers to a card about an epidemic: rules, and whether the world is told.
fn fever_choice(full: bool, option: usize, now: Curb) -> Option<(Curb, bool)> {
    let curb = match (full, option) {
        (false, 3) => return Some((Curb::None, true)),
        (_, 0) => Curb::Advice,
        (_, 1) => Curb::Restrict,
        (_, 2) => Curb::Lockdown,
        (true, 3) => Curb::None,
        (_, KEEP) => now,
        _ => return None,
    };
    Some((curb, false))
}
impl World {
    /// Put a card on the player's desk, once for each occasion: at once, or as a paper that
    /// waits. One that waits already may become urgent.
    pub(super) fn shock_calls(&mut self, content: &Content, event: &str, loud: bool) {
        let quiet = format!("{WAITS}{event}");
        if self.st().decisions.iter().any(|d| d.event == event) {
            return;
        }
        let before = self.st().decisions.iter().position(|d| d.event == quiet);
        if before.is_some() && !loud {
            return;
        }
        let Some(card) = self.shock_card(content, event) else {
            return;
        };
        let day = self.day;
        let me = self.player.clone();
        let state = self.st_mut();
        if let Some(at) = before {
            state.decisions.remove(at);
        }
        let id = state.allocate();
        state.decisions.push(PendingDecision {
            id,
            event: if loud { event.into() } else { quiet },
            day,
            expires: CampaignDay::new(day.units() + 30),
            cause: None,
        });
        if !loud {
            self.event(
                &me,
                false,
                format!("Waiting for your answer: {}.", card.title),
            );
            return;
        }
        // Counted apart from stories, so that nature does not take their room.
        let calls = &mut self.st_mut().shocks.calls;
        calls.retain(|d| day.units() - d.units() < YEAR);
        calls.push(day);
        self.event(&me, true, format!("Decision needed: {}.", card.title));
    }
    /// Whether nature may put another card on the desk this year.
    pub(super) fn call_room(&self) -> bool {
        let today = self.day.units();
        let recent = |d: &&CampaignDay| today - d.units() < YEAR;
        self.st().shocks.calls.iter().filter(recent).count() < CALLS_A_YEAR
    }
    /// Disasters that a card or a waiting paper asks about.
    pub(super) fn disasters_asked(&self) -> Vec<u64> {
        (self.st().decisions.iter())
            .filter_map(|d| match read_call(&d.event)? {
                Call::Disaster(id) => Some(id),
                Call::Fever(..) => None,
            })
            .collect()
    }
    /// The paper on the player's desk that asks about a disaster.
    pub fn disaster_paper(&self, disaster: u64) -> Option<&PendingDecision> {
        (self.st().decisions.iter())
            .find(|d| matches!(read_call(&d.event), Some(Call::Disaster(id)) if id == disaster))
    }
    pub(in crate::strategy) fn shock_card(
        &self,
        content: &Content,
        event: &str,
    ) -> Option<StoryCard> {
        match read_call(event)? {
            Call::Disaster(id) => self.disaster_card(content, id),
            Call::Fever(id, full) => self.fever_card(content, id, full),
        }
    }
    /// Why a card about a disaster or an epidemic has come, and why now or why it can wait.
    pub(in crate::strategy) fn shock_why(
        &self,
        content: &Content,
        d: &PendingDecision,
    ) -> Option<String> {
        let me = &self.player;
        let (id, full) = match read_call(&d.event)? {
            Call::Disaster(id) => return self.disaster_why(content, id, d.waits()),
            Call::Fever(id, full) => (id, full),
        };
        let land = self.st().shocks.outbreak(id)?.lands.get(&me.0)?;
        let rules = self.protection(me).curb.label().to_lowercase();
        Some(if full {
            format!(
                "At least one in 100,000 people died of it within a week. The disease has been in the country since {}, and the rules are: {rules}.",
                spelled(land.since)
            )
        } else {
            let room = if d.waits() {
                format!(
                    " It waits because {CALLS_A_YEAR} cards like this already came within a year."
                )
            } else {
                String::new()
            };
            format!(
                "Doctors found it on {}. The earlier people meet less, the fewer catch it. The rules are: {rules}.{room}",
                spelled(d.day)
            )
        })
    }
    fn disaster_why(&self, content: &Content, id: u64, waits: bool) -> Option<String> {
        let me = &self.player;
        let d = self.st().shocks.disaster(id)?;
        let from = self.asked_from(me);
        let dry = d.hazard == Hazard::Drought;
        let mut text = format!(
            "The {} {} on {}.",
            d.hazard.label().to_lowercase(),
            if dry { "began" } else { "struck" },
            spelled(d.day)
        );
        if !self.exceptional(content, d) {
            text.push_str(&if dry {
                " It is not exceptional for a country of your size, so the clock runs on.".into()
            } else {
                format!(
                    " In a country of your size a disaster is exceptional from {} dead, so the clock runs on.",
                    count_text(from)
                )
            });
            return Some(text);
        }
        let great = if d.size == 5 {
            "It is a catastrophe, the highest of five sizes".into()
        } else if d.dead >= from {
            format!(
                "It is exceptional for a country of your size, which it is from {} dead",
                count_text(from)
            )
        } else if dry {
            format!("It has cost {}% of the harvest", d.loss / 10)
        } else {
            "The damage is exceptional for an economy of your size".into()
        };
        text.push_str(&if waits {
            format!(" {great}. It waits because {CALLS_A_YEAR} cards like this already came within a year.")
        } else {
            format!(" {great}, so it cannot wait on a list.")
        });
        Some(text)
    }
    fn disaster_card(&self, content: &Content, id: u64) -> Option<StoryCard> {
        let me = &self.player;
        let d = self.st().shocks.disaster(id)?;
        let place = self.disaster_place(content, d);
        let dry = d.hazard == Hazard::Drought;
        let what = main_safeguard(d.hazard);
        let grip = self.protection_grip(me);
        let mut text = format!(
            "{} {} worked at {}% here.",
            disaster_words(d, &place),
            what.label(),
            d.ready / 10
        );
        if grip < 60 {
            text.push_str(
                " Many officials are poorly paid or corrupt, so part of any help will not arrive.",
            );
        }
        let options = (ReliefAnswer::ALL.iter().enumerate())
            .filter(|(_, a)| **a != ReliefAnswer::Hush || self.may_hush(me))
            .map(|(index, a)| {
                let mut tags = vec![];
                let price = self.relief_price(content, d, *a);
                if price > 0 {
                    tags.push(tag("coins", -1, format!("−{} cash", money_text(price))));
                }
                let (approval, legit) = self.relief_trust(me, d, *a);
                let sign = |v: i32| {
                    if v < 0 {
                        format!("−{}", -v)
                    } else {
                        format!("+{v}")
                    }
                };
                if approval != 0 {
                    tags.push(tag(
                        "smiley",
                        approval,
                        format!("{} approval", sign(approval)),
                    ));
                }
                if legit != 0 {
                    tags.push(tag("scales", legit, format!("{} legitimacy", sign(legit))));
                }
                if !dry {
                    let pace =
                        (self.repair_pace(&me.0) as i32 + self.relief_repair(d, *a)).clamp(10, 150);
                    // Half of the damage is gone after about this time.
                    tags.push(tag(
                        "house",
                        self.relief_repair(d, *a),
                        format!("Half repaired in {}", span_words(693 / pace)),
                    ));
                }
                match a {
                    ReliefAnswer::Abroad => {
                        tags.push(tag(
                            "handshake",
                            1,
                            "Money and teams from friendly governments".into(),
                        ));
                        tags.push(tag("star", -1, "−1 prestige".into()));
                    }
                    ReliefAnswer::Hush => tags.push(tag(
                        "warning",
                        -1,
                        format!("Risk of −{} legitimacy if it comes out", d.size * 2),
                    )),
                    _ => {}
                }
                StoryOption {
                    index,
                    label: a.label().into(),
                    text: a.about().into(),
                    tags,
                    odds: None,
                    silent: *a == ReliefAnswer::Nothing,
                    returns: false,
                }
            })
            .collect();
        Some(StoryCard {
            title: format!("{} in {place}", d.hazard.label()),
            caption: String::new(),
            icon: d.hazard.icon().into(),
            text,
            options,
            act: None,
            so_far: vec![],
        })
    }
    fn fever_card(&self, content: &Content, id: u64, full: bool) -> Option<StoryCard> {
        let me = &self.player;
        let o = self.st().shocks.outbreak(id)?;
        let l = o.lands.get(&me.0)?;
        let elsewhere = o.known_in().saturating_sub(1);
        let mut text = if full {
            format!(
                "Hospitals are filling up. About {} people died of {} last week, {} so far.",
                count_text(l.week),
                o.name,
                count_text(l.dead)
            )
        } else {
            format!(
                "Doctors have found patients with {} in {}. {}. {}. It passes {}.",
                o.name,
                target_name(content, &me.0),
                o.catching_word(),
                o.deadly_word(),
                o.way.label().to_lowercase()
            )
        };
        if elsewhere > 0 {
            text.push_str(&format!(
                " {elsewhere} other {} reported it.",
                if elsewhere == 1 {
                    "country has"
                } else {
                    "countries have"
                }
            ));
        }
        if !full {
            let tracing = self.protection_of(&me.0, Safeguard::Clinics);
            text.push_str(match tracing {
                ..=300 => " There are few laboratories, and contacts are hard to trace.",
                301..=650 => " Laboratories can test some of the contacts.",
                _ => " Laboratories and contact tracers are ready.",
            });
        }
        let quiet = !full && o.told.is_none() && self.may_hide_fever(me);
        let now = self.protection(me).curb;
        let options = (0..=KEEP)
            .filter_map(|index| Some((index, fever_choice(full, index, now)?)))
            // Rules already in force are kept by doing nothing.
            .filter(|(index, (curb, hide))| {
                *index == KEEP || if *hide { quiet } else { *curb != now }
            })
            .map(|(index, (curb, hide))| {
                let mut tags = vec![];
                if index == KEEP {
                    // No rule changes; what it costs is the disease itself.
                    let how = if curb == Curb::None { "freely" } else { "as before" };
                    tags.push(tag("warning", -1, format!("The disease spreads {how}")));
                } else if hide {
                    tags.push(tag("coins", 1, "Trade goes on".into()));
                    tags.push(tag("warning", -1, "Other countries are not warned".into()));
                } else {
                    if curb == Curb::None {
                        tags.push(tag("warning", -1, "The disease spreads freely".into()));
                    }
                    let (income, production) = curb.price();
                    let cut = 100 - curb.contacts() - self.curb_leak(me, curb);
                    if cut > 0 {
                        tags.push(tag("users", 1, format!("People meet {cut}% less")));
                    }
                    if income != 0 {
                        let sum = super::super::views::bps(content, me, -income);
                        tags.push(tag("coins", -1, format!("−{} income a year", money_text(sum))));
                    }
                    if production != 0 {
                        tags.push(tag("factory", -1, format!("−{}% production", -production)));
                    }
                }
                StoryOption {
                    index,
                    label: if index == KEEP {
                        "Do nothing".into()
                    } else if hide {
                        "Say nothing".into()
                    } else {
                        curb.label().into()
                    },
                    text: if index == KEEP {
                        format!("The rules stay as they are: {}.", curb.label().to_lowercase())
                    } else if hide {
                        "Doctors are told to keep quiet. The disease spreads without anybody looking for it.".into()
                    } else {
                        format!("{} You can change the rules at any time.", curb.about())
                    },
                    tags,
                    odds: None,
                    silent: index == KEEP,
                    returns: false,
                }
            })
            .collect();
        Some(StoryCard {
            title: if full {
                format!("{}: hospitals are full", capital(&o.name))
            } else {
                format!("{} reaches the country", capital(&o.name))
            },
            caption: o.reach().into(),
            icon: "medic".into(),
            text,
            options,
            act: None,
            so_far: vec![],
        })
    }
    pub(in crate::strategy) fn shock_card_terms(
        &self,
        content: &Content,
        event: &str,
        option: usize,
    ) -> Result<Quote, String> {
        let card = self.shock_card(content, event).ok_or("Unknown option.")?;
        let shown = (card.options.iter())
            .find(|o| o.index == option)
            .ok_or("Your laws do not allow this answer.")?;
        let mut q = Quote::default();
        if let Some(Call::Disaster(id)) = read_call(event)
            && let Some(d) = self.st().shocks.disaster(id)
        {
            q.cash.0 = self.relief_price(content, d, ReliefAnswer::ALL[option]);
        }
        q.lines.extend(shown.tags.iter().map(|t| t.text.clone()));
        Ok(q)
    }
    pub(in crate::strategy) fn resolve_shock(
        &mut self,
        content: &Content,
        event: &str,
        option: usize,
        lapsed: bool,
    ) {
        let me = self.player.clone();
        let option = if lapsed {
            let card = self.shock_card(content, event);
            let silence = card.and_then(|c| c.options.iter().find(|o| o.silent).map(|o| o.index));
            // Without a card the matter is over, and nothing is done about it.
            let Some(silence) = silence else {
                return;
            };
            silence
        } else {
            option
        };
        match read_call(event) {
            Some(Call::Disaster(id)) => {
                self.answer_disaster(content, &me, id, ReliefAnswer::ALL[option.min(4)]);
            }
            Some(Call::Fever(id, full)) => {
                let now = self.protection(&me).curb;
                let Some((curb, hide)) = fever_choice(full, option, now) else {
                    return;
                };
                if !full {
                    self.fever_answer(content, id, hide);
                }
                if curb != now {
                    self.set_curb(&me, curb);
                } else {
                    let text = if hide {
                        "Doctors are told to keep quiet about the outbreak."
                    } else {
                        "The rules against the epidemic stay as they are."
                    };
                    self.event(&me, false, text);
                }
            }
            None => {}
        }
    }
}
fn span_words(months: i32) -> String {
    match months {
        ..=1 => "a month".into(),
        2..=23 => format!("{months} months"),
        _ => format!("{} years", months / 12),
    }
}
fn capital(text: &str) -> String {
    let mut out = text.to_string();
    if let Some(first) = out.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    out
}

/// Disasters and epidemics write their own cards, so they are checked here in the same
/// way as `strategy/tradeoffs.rs` checks the rest: no answer comes free, anywhere.
#[test]
fn no_answer_to_a_disaster_is_free_in_any_country() {
    let content = Content::grand_strategy_world().unwrap();
    let base = World::new(&content, content.countries[0].id.clone(), 3).unwrap();
    let mut seen = [0; 2];
    for c in &content.countries {
        let place = (province_profiles().iter())
            .map(|p| &p.id)
            .find(|p| base.st().province_holder(p) == Some(&c.id.0));
        let place = place.unwrap();
        let mut w = base.clone();
        w.player = c.id.clone();
        for hazard in [Hazard::Quake, Hazard::Flood, Hazard::Drought] {
            w.disaster_strikes(&content, hazard, place, 900);
        }
        let mut dice = w.dice("test");
        w.fever_begins(&content, place, Spreads::Air, &mut dice);
        let mut events: Vec<String> = (w.st().shocks.disasters.iter())
            .filter(|d| d.holder == c.id.0)
            .map(|d| format!("{DISASTER}{}", d.id))
            .collect();
        for o in (w.st().shocks.outbreaks.iter()).filter(|o| o.lands.contains_key(&c.id.0)) {
            events.extend(["first", "full"].map(|stage| format!("{FEVER}{}:{stage}", o.id)));
        }
        for event in events {
            let card = w.shock_card(&content, &event).unwrap();
            assert!(card.options.len() > 2, "{} {event}", c.id.0);
            for o in &card.options {
                seen[usize::from(event.starts_with(FEVER))] += 1;
                let paid = o.tags.iter().any(|t| t.tone < 0);
                assert!(paid, "{} {}: {} is free", c.id.0, card.title, o.label);
            }
        }
    }
    assert!(seen[0] > 1000 && seen[1] > 1000, "{seen:?}");
}
