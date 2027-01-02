//! What comes to a head at the cabinet table: plans, quarrels, leaks and resignations. The
//! cards lie on the same desk as stories.
use super::proposals::{Fits, plan_by_key};
use super::*;

const CARD: &str = "cabinet:";
/// Days between one matter and the next.
const QUIET: u32 = 75;
/// Nobody reads the same card twice within this time.
const FRESH: u32 = 5 * 365;
/// Approval from throwing somebody out before they can go.
const BLAMED: i32 = 2;
/// Below this loyalty a minister wants to go.
const LEAVES: i32 = 20;
/// From this ambition on, ministers get in each other's way.
pub(super) const PROUD: i32 = 55;

pub(in crate::strategy) fn is_cabinet_card(event: &str) -> bool {
    event.starts_with(CARD)
}
enum Matter {
    Plan(&'static proposals::Plan),
    Rift(Post, Post),
    /// Who talked, unless the save is older than that note.
    Leak(Option<Post>),
    Leaving(Post),
}
fn post_at(text: &str) -> Option<Post> {
    Post::ALL.get(text.parse::<usize>().ok()?).copied()
}
fn read(event: &str) -> Option<Matter> {
    let mut parts = event.strip_prefix(CARD)?.split(':');
    Some(match parts.next()? {
        "plan" => Matter::Plan(plan_by_key(parts.next()?)?),
        "rift" => Matter::Rift(post_at(parts.next()?)?, post_at(parts.next()?)?),
        "leak" => Matter::Leak(parts.next().and_then(post_at)),
        "leaving" => Matter::Leaving(post_at(parts.next()?)?),
        _ => return None,
    })
}
fn tag(icon: &'static str, tone: i32, text: String) -> StoryTag {
    StoryTag { text, icon, tone }
}
fn signed(v: i32) -> String {
    if v < 0 {
        format!("−{}", -v)
    } else {
        format!("+{v}")
    }
}
fn answer(index: usize, label: &str, text: String, tags: Vec<StoryTag>) -> StoryOption {
    StoryOption {
        index,
        label: label.into(),
        text,
        tags,
        odds: None,
        silent: false,
        returns: false,
    }
}
/// Influence an answer costs.
fn price(matter: &Matter, option: usize) -> i32 {
    match (matter, option) {
        (Matter::Plan(_), 1) => 8,
        (Matter::Rift(..), 2) => 12,
        (Matter::Leak(_), 1) => 10,
        (Matter::Leaving(_), 1) => 15,
        _ => 0,
    }
}
impl World {
    /// Something may happen at the table every third month; trouble comes sooner when
    /// somebody has had enough. Cards share the places of the year with stories: a plan or a
    /// quarrel waits for its turn, a year at most while the country is calm, and who leaks or leaves on a crowded desk just does it.
    pub(super) fn cabinet_trouble(&mut self, content: &Content) {
        if self
            .st()
            .decisions
            .iter()
            .any(|d| is_cabinet_card(&d.event))
        {
            return;
        }
        let t = self.cabinet_table().expect("a cabinet").clone();
        let at = |p: Post| Post::ALL.iter().position(|x| *x == p).unwrap_or(0);
        let leaving = (t.ministers.iter())
            .filter(|m| !m.acting && m.loyalty < LEAVES)
            .min_by_key(|m| m.loyalty);
        if let Some(m) = leaving {
            let event = format!("{CARD}leaving:{}", at(m.post));
            if self.urgent_room() && !self.read_lately(&event) {
                return self.table_card(content, event);
            }
            // The last one was asked to stay, or nobody has time to ask.
            let text = self.walks_out(m.post);
            return self.table_news(&text);
        }
        if let Some(m) = t.weakest_link()
            && self.roll("cabinet:leak", 100) < m.menace() * 3
        {
            self.shift_approval(&self.player.clone(), -2);
            let event = format!("{CARD}leak:{}", at(m.post));
            if self.urgent_room() && !self.read_lately(&event) {
                return self.table_card(content, event);
            }
            let who = if self.open_press(&self.player) {
                "The newspapers know"
            } else {
                "The whole capital knows"
            };
            return self.table_news(&format!("{who} once more what the cabinet said."));
        }
        if !self.cabinet_room() {
            return;
        }
        let proud: Vec<&Minister> = (t.ministers.iter())
            .filter(|m| !m.acting && m.ambition >= PROUD)
            .collect();
        if proud.len() >= 2 && self.roll("cabinet:rift", 100) < 30 {
            let first = self.roll("cabinet:first", proud.len() as i32) as usize;
            let (a, b) = (proud[first], proud[(first + 1) % proud.len()]);
            // One order for both, so that the same quarrel counts as the same card.
            let (a, b) = (a.post.min(b.post), a.post.max(b.post));
            let event = format!("{CARD}rift:{}:{}", at(a), at(b));
            if !self.read_lately(&event) {
                return self.table_card(content, event);
            }
        }
        let mut open: Vec<_> = (self.plans_here(content).into_iter())
            .filter(|p| !t.heard.iter().any(|h| h == p.key))
            .filter(|p| !t.minister(p.post).acting)
            .filter(|p| !self.read_lately(&format!("{CARD}plan:{}", p.key)))
            .collect();
        // What belongs to the situation of the country comes before what could be said anywhere.
        if open.iter().any(|p| p.fits != Fits::Everybody) {
            open.retain(|p| p.fits != Fits::Everybody);
        }
        if open.is_empty() {
            return;
        }
        let plan = open[self.roll("cabinet:plan", open.len() as i32) as usize];
        self.table_mut().heard.push(plan.key.into());
        self.table_card(content, format!("{CARD}plan:{}", plan.key));
    }
    /// Whether the cabinet has put nothing on the desk for this many days.
    pub(in crate::strategy) fn cabinet_waits(&self, days: u32) -> bool {
        let today = self.day.units();
        self.cabinet_table()
            .is_some_and(|t| (t.cards.iter()).all(|(_, d)| d.units() + days <= today))
    }
    pub(super) fn read_lately(&self, event: &str) -> bool {
        let today = self.day.units();
        self.cabinet_table().is_some_and(|t| {
            // Every leak reads the same, whoever it was.
            let leak = format!("{CARD}leak");
            let same = |e: &str| e == event || (e.starts_with(&leak) && event.starts_with(&leak));
            (t.cards.iter()).any(|(e, day)| same(e) && day.units() + FRESH > today)
        })
    }
    /// Something that happens without a decision takes its turn like a card.
    fn table_news(&mut self, text: &str) {
        let (day, me) = (self.day, self.player.clone());
        self.table_mut().quiet_until = CampaignDay::new(day.units() + QUIET);
        self.record_politics(&me, true, text.into());
    }
    /// A minister resigns, and an ambitious one does so loudly.
    fn walks_out(&mut self, post: Post) -> String {
        let loud = self.minister(post).is_some_and(|m| m.ambition >= PROUD);
        let m = self.vacate(post, if loud { Fate::Rebel } else { Fate::Retired });
        if loud {
            self.smear_campaign(&m);
        }
        self.wing_mood(m.wing, -5);
        format!("{} resigns from the cabinet.", m.name)
    }
    /// What a plan does here. A sum too small for the books of a tiny country is left out.
    pub(super) fn plan_tags(
        &self,
        content: &Content,
        p: &proposals::Plan,
        half: bool,
    ) -> Vec<StoryTag> {
        let mut effects = p.effects(half);
        let sum = |v: i32| self.bps(content, &self.player, v);
        effects.retain(|e| e.kind != EffectKind::Cash || sum(e.amount) != 0);
        self.effect_tags(content, &effects)
    }
    /// Why something comes to the table today, from the people around it.
    fn table_cause(&self, event: &str) -> Option<String> {
        let t = self.cabinet_table()?;
        Some(match read(event)? {
            Matter::Plan(p) => {
                let m = t.minister(p.post);
                format!(
                    "{} runs this field and has not asked you for it before. {}",
                    m.name,
                    p.fits.reason()
                )
            }
            Matter::Rift(a, b) => {
                let (a, b) = (t.minister(a), t.minister(b));
                format!(
                    "Both want more than their post: {} has an ambition of {} of 100, {} of {}. From {PROUD} on, ministers get in each other's way.",
                    a.name, a.ambition, b.name, b.ambition
                )
            }
            Matter::Leak(_) => {
                let low = t.ministers.iter().map(|m| m.loyalty).min().unwrap_or(0);
                format!(
                    "Unhappy ministers with ambitions talk. The least loyal at your table stands at {low} of 100."
                )
            }
            Matter::Leaving(post) => {
                let m = t.minister(post);
                format!(
                    "The loyalty of {} has fallen to {} of 100. Below {LEAVES}, ministers want to go.",
                    m.name, m.loyalty
                )
            }
        })
    }
    pub(super) fn table_card(&mut self, content: &Content, event: String) {
        let Some(card) = self.cabinet_card(content, &event) else {
            return;
        };
        let cause = self.table_cause(&event);
        let (day, me) = (self.day, self.player.clone());
        let t = self.table_mut();
        t.quiet_until = CampaignDay::new(day.units() + QUIET);
        t.cards.retain(|(_, d)| d.units() + FRESH > day.units());
        t.cards.push((event.clone(), day));
        let state = self.st_mut();
        let id = state.allocate();
        state.decisions.push(PendingDecision {
            id,
            event,
            day,
            expires: CampaignDay::new(day.units() + 30),
            cause,
        });
        self.note_card();
        self.event(&me, true, format!("Decision needed: {}.", card.title));
    }
    /// A new government starts with an empty desk.
    pub(super) fn clear_cabinet_cards(&mut self) {
        self.st_mut()
            .decisions
            .retain(|d| !is_cabinet_card(&d.event));
    }
    pub(super) fn drop_cards_about(&mut self, post: Post) {
        self.st_mut().decisions.retain(|d| match read(&d.event) {
            Some(Matter::Plan(p)) => p.post != post,
            Some(Matter::Rift(a, b)) => a != post && b != post,
            Some(Matter::Leaving(p) | Matter::Leak(Some(p))) => p != post,
            _ => true,
        });
    }
    /// Loyalty as it will move, on one tag.
    fn feels(&self, post: Post, by: i32) -> StoryTag {
        let m = self.minister(post).expect("a minister");
        tag("user", by, format!("{} loyalty: {}", signed(by), m.name))
    }
    fn effect_tags(&self, content: &Content, list: &[Effect]) -> Vec<StoryTag> {
        list.iter()
            .map(|e| self.effect_tag(content, &self.player, e))
            .collect()
    }
    pub(in crate::strategy) fn cabinet_card(
        &self,
        content: &Content,
        event: &str,
    ) -> Option<StoryCard> {
        let t = self.cabinet_table()?;
        let matter = read(event)?;
        let influence = |option| {
            tag(
                "scroll",
                -1,
                format!("−{} influence", price(&matter, option)),
            )
        };
        let (title, icon, text, mut options) = match &matter {
            Matter::Plan(p) => {
                let (m, c) = (t.minister(p.post), t.critic(p.post));
                let mut yes = self.plan_tags(content, p, false);
                yes.extend([self.feels(m.post, 10), self.feels(c.post, -7)]);
                let mut half = self.plan_tags(content, p, true);
                half.insert(0, influence(1));
                half.extend([self.feels(m.post, 2), self.feels(c.post, -3)]);
                let no = vec![self.feels(m.post, -10), self.feels(c.post, 4)];
                (
                    self.plan_text(content, p.title),
                    p.post.icon(),
                    format!(
                        "{} ({}): “{}”\n\n{} ({}): “{}”",
                        m.name,
                        m.post.label(),
                        self.plan_text(content, p.pitch),
                        c.name,
                        c.post.label(),
                        self.plan_text(content, p.against)
                    ),
                    vec![
                        answer(0, "Agree", format!("{} gets the whole plan.", m.name), yes),
                        answer(
                            1,
                            "Make them meet halfway",
                            "Half the plan, and an evening of your time.".into(),
                            half,
                        ),
                        answer(2, "Refuse", format!("{} will not forget it.", m.name), no),
                    ],
                )
            }
            Matter::Rift(a, b) => {
                let (a, b) = (t.minister(*a), t.minister(*b));
                let side = |x: &Minister, y: &Minister| {
                    vec![self.feels(x.post, 10), self.feels(y.post, -14)]
                };
                (
                    format!("{} against {}", a.name, b.name),
                    "swap",
                    format!(
                        "{} ({}) and {} ({}) no longer speak to each other. Each says that the other tells everybody who will succeed you. The rest of the cabinet waits to see whom you believe.",
                        a.name,
                        a.post.label(),
                        b.name,
                        b.post.label()
                    ),
                    vec![
                        answer(
                            0,
                            &format!("Back {}", a.name),
                            format!("Skill {}, ambition {}.", a.skill, a.ambition),
                            side(a, b),
                        ),
                        answer(
                            1,
                            &format!("Back {}", b.name),
                            format!("Skill {}, ambition {}.", b.skill, b.ambition),
                            side(b, a),
                        ),
                        answer(
                            2,
                            "Send both out of the room",
                            "You settle it in person, and nobody is happy.".into(),
                            vec![influence(2), self.feels(a.post, -4), self.feels(b.post, -4)],
                        ),
                        answer(
                            3,
                            "Look away",
                            "Everybody will know by the weekend.".into(),
                            vec![
                                tag("smiley", -1, "−2 approval".into()),
                                self.feels(a.post, -3),
                                self.feels(b.post, -3),
                            ],
                        ),
                    ],
                )
            }
            Matter::Leak(_) => {
                let odds = self.leak_odds();
                let mut hunt = answer(
                    1,
                    "Find out who it was",
                    "The security service reads the telephone bills of seven ministers.".into(),
                    vec![influence(1)],
                );
                let good = vec![tag(
                    "eye",
                    1,
                    "the culprit could be named and go, and their wing would not mind".into(),
                )];
                let bad = vec![tag(
                    "user",
                    -1,
                    "nobody could be found, and every minister would feel watched".into(),
                )];
                // The skill at home affairs decides it.
                let because = match self.minister(Post::Home).map_or(0, |m| m.skill) {
                    60.. => "In your favour: an able hand at home affairs.",
                    45..60 => "",
                    _ => "Against you: a weak hand at home affairs.",
                };
                hunt.odds = Some(StoryOdds {
                    percent: odds,
                    estimate: StoryEstimate {
                        verdict: chance_word(odds),
                        adviser: "your chief of staff",
                        hope: spoken(&good),
                        fear: spoken(&bad),
                        because: because.into(),
                        good,
                        bad,
                    },
                });
                (
                    "Somebody in the cabinet talks".into(),
                    "newspaper",
                    format!(
                        "{} what was said in your cabinet room last night, word for word. Only seven people were there. Approval has already dropped by 2.",
                        if self.open_press(&self.player) {
                            "This morning the newspapers print"
                        } else {
                            "No newspaper may print it, but this morning the whole capital repeats"
                        }
                    ),
                    vec![
                        answer(
                            0,
                            "Say nothing",
                            "It will not be the last time.".into(),
                            vec![tag("scales", -1, "−2 legitimacy for 8 months".into())],
                        ),
                        hunt,
                        answer(
                            2,
                            "Warn them all",
                            "A short speech, and a long silence.".into(),
                            vec![tag("user", -1, "−3 loyalty: every minister".into())],
                        ),
                    ],
                )
            }
            Matter::Leaving(post) => {
                let m = t.minister(*post);
                let loud = m.ambition >= PROUD;
                let mut first = vec![tag(
                    "smiley",
                    1,
                    format!("+{BLAMED} approval: the failures were theirs"),
                )];
                if loud {
                    first.push(tag("smiley", 1, "Nobody believes them afterwards".into()));
                }
                first.extend([
                    tag(
                        "user",
                        -1,
                        format!("You lose {} (skill {})", m.name, m.skill),
                    ),
                    tag("user", -1, "−6 loyalty: every other minister".into()),
                ]);
                let mut go = vec![tag(
                    "user",
                    -1,
                    format!("You lose {} (skill {})", m.name, m.skill),
                )];
                if loud {
                    go.push(tag(
                        "smiley",
                        -1,
                        "They will speak against you for a year".into(),
                    ));
                }
                (
                    format!("{} wants to go", m.name),
                    m.post.icon(),
                    format!(
                        "A letter lies on your desk. {} ({}) can no longer defend what this government does and asks to be released.",
                        m.name,
                        m.post.label()
                    ),
                    vec![
                        answer(
                            0,
                            "Accept with thanks",
                            "A deputy takes the desk until you choose somebody.".into(),
                            go,
                        ),
                        answer(
                            1,
                            "Ask them to stay",
                            "A long walk in the garden, and a promise to listen.".into(),
                            vec![influence(1), self.feels(*post, 28)],
                        ),
                        answer(
                            2,
                            "Dismiss them first",
                            "You read out their failures before they can read out yours.".into(),
                            first,
                        ),
                    ],
                )
            }
        };
        let silent = match matter {
            Matter::Plan(_) => 2,
            Matter::Rift(..) => 3,
            _ => 0,
        };
        for o in &mut options {
            o.silent = o.index == silent;
        }
        Some(StoryCard {
            title,
            caption: "Cabinet".into(),
            icon: icon.into(),
            text,
            options,
            act: None,
            so_far: vec![],
        })
    }
    /// Percent chance that an inquiry names the right person.
    fn leak_odds(&self) -> i32 {
        30 + self.minister(Post::Home).map_or(0, |m| m.skill / 2)
    }
    pub(in crate::strategy) fn cabinet_card_terms(
        &self,
        content: &Content,
        event: &str,
        option: usize,
    ) -> Result<Quote, String> {
        let card = self.cabinet_card(content, event).ok_or("Unknown option.")?;
        let shown = card.options.iter().find(|o| o.index == option);
        let shown = shown.ok_or("Unknown option.")?;
        let mut q = Quote::default();
        if let Some(matter) = read(event) {
            q.influence = price(&matter, option);
            if let Matter::Plan(p) = matter
                && option < 2
            {
                let cost: i32 = (p.effects(option == 1).iter())
                    .filter(|e| e.kind == EffectKind::Cash && e.amount < 0)
                    .map(|e| -e.amount)
                    .sum();
                if cost > 0 {
                    q.cash.0 = self.bps(content, &self.player, cost);
                }
            }
        }
        q.lines.extend(shown.tags.iter().map(|t| t.text.clone()));
        Ok(q)
    }
    pub(in crate::strategy) fn table_feels(&mut self, post: Post, by: i32) {
        let m = self.table_mut().minister_mut(post);
        m.loyalty = (m.loyalty + by).clamp(0, 100);
    }
    pub(in crate::strategy) fn all_feel(&mut self, by: i32) {
        if self.cabinet_table().is_none() {
            return;
        }
        for post in Post::ALL {
            self.table_feels(*post, by);
        }
    }
    pub(in crate::strategy) fn resolve_cabinet(
        &mut self,
        content: &Content,
        event: &str,
        option: usize,
        lapsed: bool,
    ) {
        let me = self.player.clone();
        let Some(card) = self.cabinet_card(content, event) else {
            return;
        };
        let option = if lapsed {
            card.options
                .iter()
                .find(|o| o.silent)
                .map_or(0, |o| o.index)
        } else {
            option
        };
        let t = self.cabinet_table().expect("a cabinet").clone();
        let text = match (read(event).expect("a matter"), option) {
            (Matter::Plan(p), 0 | 1) => {
                let half = option == 1;
                let title = self.plan_text(content, p.title);
                self.apply_effects(content, &me, &p.effects(half), &title);
                let m = t.minister(p.post);
                if half {
                    self.table_feels(p.post, 2);
                    // Half of it is still more than the colleague wanted.
                    self.table_feels(t.critic(p.post).post, -3);
                    format!("“{}” becomes a compromise.", title)
                } else {
                    self.table_feels(p.post, 10);
                    self.table_feels(t.critic(p.post).post, -7);
                    format!("You back {}: “{}”.", m.name, title)
                }
            }
            (Matter::Plan(p), _) => {
                self.table_feels(p.post, -10);
                self.table_feels(t.critic(p.post).post, 4);
                format!(
                    "You turn down {}: “{}”.",
                    t.minister(p.post).name,
                    self.plan_text(content, p.title)
                )
            }
            (Matter::Rift(a, b), 0 | 1) => {
                let (won, lost) = if option == 0 { (a, b) } else { (b, a) };
                self.table_feels(won, 10);
                self.table_feels(lost, -14);
                format!("You take the side of {}.", t.minister(won).name)
            }
            (Matter::Rift(a, b), 2) => {
                self.table_feels(a, -4);
                self.table_feels(b, -4);
                "Two ministers leave your room without a word.".into()
            }
            (Matter::Rift(a, b), _) => {
                self.shift_approval(&me, -2);
                self.table_feels(a, -3);
                self.table_feels(b, -3);
                "The quarrel in the cabinet is on everybody's lips.".into()
            }
            (Matter::Leak(post), 1) => {
                let culprit = post.or_else(|| t.weakest_link().map(|m| m.post));
                match culprit.filter(|_| self.roll("cabinet:hunt", 100) < self.leak_odds()) {
                    Some(post) => {
                        let m = self.vacate(post, Fate::Retired);
                        format!("It was {}. They clear their desk the same evening.", m.name)
                    }
                    None => {
                        self.all_feel(-5);
                        "The inquiry finds nothing, and everybody feels watched.".into()
                    }
                }
            }
            (Matter::Leak(_), 2) => {
                self.all_feel(-3);
                "You warn the cabinet. Nobody meets your eye.".into()
            }
            (Matter::Leak(_), _) => {
                self.group_remember(
                    &me,
                    MemoryTopic::Legitimacy,
                    -2,
                    240,
                    "A cabinet that leaks",
                );
                "You let the leak pass.".into()
            }
            (Matter::Leaving(post), 1) => {
                self.table_feels(post, 28);
                format!("{} stays, for now.", t.minister(post).name)
            }
            (Matter::Leaving(post), 2) => {
                let m = self.vacate(post, Fate::Retired);
                self.all_feel(-6);
                self.shift_approval(&me, BLAMED);
                format!("You dismiss {} before the letter is public.", m.name)
            }
            (Matter::Leaving(post), _) => self.walks_out(post),
        };
        // Silence has its price too, but it was not the player's decision.
        let text = if lapsed {
            format!("{}: no answer came. {text}", card.title)
        } else {
            text
        };
        self.record_politics(&me, true, text);
    }
}
