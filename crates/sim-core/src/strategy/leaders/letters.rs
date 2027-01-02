//! Letters about the past. A government that has carried a great deed of yours for more than
//! a year writes to you about it: to return a favour, or to hear what you mean to do about a
//! wrong. The rule is the same for every country and every system of rule. The answer
//! changes what they go on remembering.
use super::*;

const LETTER: &str = "deed:";
/// The youngest deed anybody writes about.
const OLD: u32 = 365;
/// Days between two such letters, whoever writes them.
const PAUSE: u32 = 240;
/// Decades-old matters may be raised again after this many days; others only once.
const AGAIN: u32 = 8 * 365;
/// The least that must be left of a deed before somebody puts it on paper.
const WEIGHTY: i32 = 3;

/// A deed somebody has already written about.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Raised {
    pub by: CountryId,
    pub deed: CampaignDay,
    pub day: CampaignDay,
}
pub(in crate::strategy) fn is_deed_letter(event: &str) -> bool {
    event.starts_with(LETTER)
}
/// The government that writes, for the picture beside a letter about the past.
pub fn deed_letter_from(event: &str) -> Option<CountryId> {
    let (code, _) = event.strip_prefix(LETTER)?.split_once(':')?;
    Some(CountryId(code.into()))
}
fn mark(icon: &'static str, tone: i32, text: String) -> StoryTag {
    StoryTag { text, icon, tone }
}
struct Terms {
    /// What the player pays, and what they receive.
    pay: i64,
    receive: i64,
    influence: i32,
    prestige: i32,
    approval: i32,
    opinion: i32,
    favour: bool,
    /// What they still remember afterwards, and before.
    left: i32,
    was: i32,
}
impl World {
    /// The deed a letter is about, as long as it is still remembered.
    fn deed_raised(&self, event: &str) -> Option<(CountryId, Recalled)> {
        let who = deed_letter_from(event)?;
        let day = event.rsplit_once(':')?.1.parse::<u32>().ok()?;
        let state = self.st();
        if !state.nations.contains_key(&who) || state.at_war(&who, &self.player) {
            return None;
        }
        let all = self.deeds_remembered(&who, &self.player);
        let deed = all.into_iter().find(|d| d.day.units() == day)?;
        Some((who, deed))
    }
    /// Called every day. Once a month somebody may put an old matter on paper.
    pub(super) fn raise_old_deeds(&mut self, content: &Content) {
        self.drop_forgotten_letters();
        if self.day.units() % 30 != 11 {
            return;
        }
        let (me, today) = (self.player.clone(), self.day.units());
        let state = self.st();
        let open = state.decisions.iter().any(|d| is_deed_letter(&d.event));
        let lately = state.leaders.raised.last();
        let late = lately.is_some_and(|r| r.day.units() + PAUSE > today);
        // A letter takes one of the places a year has for cards.
        if open || late || !self.urgent_room() {
            return;
        }
        let mut best: Option<(i32, CountryId, CampaignDay)> = None;
        for who in state.nations.keys().filter(|c| **c != me) {
            let crisis = state.statecraft.crises.iter();
            let busy = state.at_war(who, &me)
                || self.struggle_of(who).is_some()
                || crisis.into_iter().any(|c| {
                    [&c.claimant, &c.target].contains(&who)
                        && [&c.claimant, &c.target].contains(&&me)
                });
            if busy || self.leader_of(who).is_none() {
                continue;
            }
            for d in self.deeds_remembered(who, &me) {
                let raised = state.leaders.raised.iter().rev();
                let again = raised
                    .into_iter()
                    .find(|r| &r.by == who && r.deed == d.day)
                    .is_none_or(|r| d.depth == Depth::Lasting && r.day.units() + AGAIN <= today);
                let size = d.left.abs();
                if d.depth != Depth::Trifle
                    && d.day.units() + OLD < today
                    && size >= WEIGHTY
                    && again
                    && best.as_ref().is_none_or(|b| b.0 < size)
                {
                    best = Some((size, who.clone(), d.day));
                }
            }
        }
        let Some((_, by, deed)) = best else {
            return;
        };
        // Nobody can set the calendar by it.
        if self.roll("deed:letter", 100) >= 40 {
            return;
        }
        let event = format!("{LETTER}{}:{}", by.0, deed.units());
        let Some(card) = self.deed_card(content, &event) else {
            return;
        };
        let day = self.day;
        let cause = self.deed_cause(content, &event);
        self.ld_mut().raised.push(Raised { by, deed, day });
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
        self.event(&me, true, format!("Letter from abroad: {}.", card.title));
    }
    /// Why an old matter comes up now, with what it still weighs.
    fn deed_cause(&self, content: &Content, event: &str) -> Option<String> {
        let (who, d) = self.deed_raised(event)?;
        Some(format!(
            "More than a year has passed since {}, and what you did still counts {:+} in what {} thinks of you.",
            spelled(d.day),
            d.left,
            views::name(content, &who)
        ))
    }
    /// A letter is pointless once its writer has gone, the matter is forgotten or there is war.
    pub(super) fn drop_forgotten_letters(&mut self) {
        let stale: Vec<u64> = (self.st().decisions.iter())
            .filter(|d| is_deed_letter(&d.event) && self.deed_raised(&d.event).is_none())
            .map(|d| d.id)
            .collect();
        self.st_mut().decisions.retain(|d| !stale.contains(&d.id));
    }
    fn deed_answer(
        &self,
        content: &Content,
        who: &CountryId,
        d: &Recalled,
        option: usize,
    ) -> Terms {
        let me = &self.player;
        let has = |t| self.leader_of(who).is_some_and(|l| l.traits.contains(&t));
        let mut t = Terms {
            pay: 0,
            receive: 0,
            influence: 0,
            prestige: 0,
            approval: 0,
            opinion: 0,
            favour: false,
            left: d.left,
            was: d.left,
        };
        // Something always stays: nobody forgets because of one letter.
        let keep = |percent: i32| d.left.signum() * (d.left.abs() * percent / 100).max(1);
        if d.left > 0 {
            match option {
                0 => {
                    t.favour = true;
                    t.left = keep(50);
                }
                1 => {
                    // The books count in millions, and even the smallest state finds one.
                    t.receive = (self.bps(content, who, 4).min(self.bps(content, me, 12))).max(1);
                    t.left = keep(25);
                }
                _ => {
                    t.prestige = 2;
                    t.opinion = 5;
                    // At home some would have liked to hear what it brought.
                    t.approval = -1;
                }
            }
            return t;
        }
        let grudge = if has(LeaderTrait::Vengeful) {
            20
        } else if has(LeaderTrait::Forgiving) {
            -20
        } else {
            0
        };
        match option {
            0 => {
                t.influence = 6;
                t.prestige = -3;
                t.left = keep(50 + grudge);
            }
            1 => {
                t.pay = (self.bps(content, me, 6).min(self.bps(content, who, 20))).max(1);
                let deal = if has(LeaderTrait::Dealmaker) { 10 } else { 0 };
                t.left = keep(25 + grudge.max(-15) - deal);
            }
            _ => {
                t.approval = 1;
                t.opinion = -6;
            }
        }
        t
    }
    pub(in crate::strategy) fn deed_card(
        &self,
        content: &Content,
        event: &str,
    ) -> Option<StoryCard> {
        let (who, deed) = self.deed_raised(event)?;
        let leader = self.leader_of(&who)?;
        let them = with_articles(&views::name(content, &who));
        let good = deed.left > 0;
        let quote = self.said(&deed);
        // Only what lasts for decades outlives the leader it was done to.
        let inherited = if leader.since > deed.day {
            " I was not in office then, but my country was here."
        } else {
            ""
        };
        let (title, icon, ask, labels) = if good {
            (
                format!("A debt remembered: {them}"),
                "handshake",
                "The letter asks what they can do for you in return.",
                [
                    (
                        "Ask for their support abroad",
                        "They will stand with you when you call on it.",
                    ),
                    (
                        "Ask for money",
                        "A debt that is paid is also a debt that is over.",
                    ),
                    (
                        "Ask for nothing",
                        "You would do it again, you write. At home some ask what it brought.",
                    ),
                ],
            )
        } else {
            (
                format!("An old wound: {them}"),
                "scroll",
                "The letter asks what you mean to do about it.",
                [
                    (
                        "Say that it was wrong",
                        "A hard sentence, read out in their capital.",
                    ),
                    (
                        "Pay for the harm",
                        "Money does not undo it, but it is noticed.",
                    ),
                    ("Stand by what you did", "At home they like to hear it."),
                ],
            )
        };
        let options = (labels.into_iter().enumerate())
            .map(|(index, (label, text))| StoryOption {
                index,
                label: label.into(),
                text: text.into(),
                tags: self.deed_tags(&them, &self.deed_answer(content, &who, &deed, index)),
                odds: None,
                silent: index == 2,
                returns: false,
            })
            .collect();
        Some(StoryCard {
            title,
            caption: "Letter from abroad".into(),
            icon: icon.into(),
            text: format!("{} writes: “{quote}{inherited}”\n\n{ask}", leader.name),
            options,
            act: None,
            so_far: vec![],
        })
    }
    fn deed_tags(&self, them: &str, t: &Terms) -> Vec<StoryTag> {
        let signed = |v: i32| {
            if v < 0 {
                format!("−{}", -v)
            } else {
                format!("+{v}")
            }
        };
        let mut tags = vec![];
        if t.influence > 0 {
            tags.push(mark("scroll", -1, format!("−{} influence", t.influence)));
        }
        if t.favour {
            tags.push(mark("handshake", 1, format!("{them} owes you a favour")));
        }
        if t.receive > 0 {
            tags.push(mark("coins", 1, format!("+{} cash", money_text(t.receive))));
        }
        if t.pay > 0 {
            tags.push(mark("coins", -1, format!("−{} cash", money_text(t.pay))));
        }
        for (v, icon, what) in [
            (t.prestige, "trophy", "prestige"),
            (t.approval, "smiley", "approval"),
        ] {
            if v != 0 {
                tags.push(mark(icon, v.signum(), format!("{} {what}", signed(v))));
            }
        }
        if t.opinion != 0 {
            let text = format!("{} opinion: {them}", signed(t.opinion));
            tags.push(mark("handshake", t.opinion.signum(), text));
        }
        if t.left == t.was {
            tags.push(mark(
                "clock",
                t.was.signum(),
                "They go on remembering it".into(),
            ));
        } else {
            let text = format!("What they remember: {} → {}", signed(t.was), signed(t.left));
            tags.push(mark("clock", (t.left - t.was).signum(), text));
        }
        tags
    }
    pub(in crate::strategy) fn deed_card_terms(
        &self,
        content: &Content,
        event: &str,
        option: usize,
    ) -> Result<Quote, String> {
        let card = self
            .deed_card(content, event)
            .ok_or("The matter is closed.")?;
        let shown = card.options.iter().find(|o| o.index == option);
        let shown = shown.ok_or("Unknown option.")?;
        let (who, deed) = self.deed_raised(event).ok_or("The matter is closed.")?;
        let t = self.deed_answer(content, &who, &deed, option);
        let mut q = Quote {
            influence: t.influence,
            ..Quote::default()
        };
        q.cash.0 = t.pay;
        q.lines.extend(shown.tags.iter().map(|t| t.text.clone()));
        Ok(q)
    }
    pub(in crate::strategy) fn resolve_deed(
        &mut self,
        content: &Content,
        event: &str,
        option: usize,
        lapsed: bool,
    ) {
        let option = if lapsed { 2 } else { option };
        let Some((who, deed)) = self.deed_raised(event) else {
            return;
        };
        let (me, them) = (self.player.clone(), views::name(content, &who));
        // The letter has to be named before the answer changes what it is about.
        let title = self.deed_card(content, event).map(|c| c.title);
        let t = self.deed_answer(content, &who, &deed, option);
        if t.favour {
            self.owe_favour(&me, &who);
        }
        if t.receive > 0 {
            let paid = self.strategy_spend(
                &who,
                Account::External,
                t.receive,
                "An old debt repaid",
                false,
            );
            self.strategy_receive(&me, paid, "An old debt repaid");
        }
        if t.pay > 0 {
            // The influence was paid with the order; money changes hands here.
            let paid =
                self.strategy_spend(&me, Account::External, t.pay, "Amends for the past", false);
            self.strategy_receive(&who, paid, "Amends for the past");
        }
        if t.prestige != 0 {
            self.nation_mut(&me).gain_prestige(t.prestige);
        }
        if t.approval != 0 {
            self.shift_approval(&me, t.approval);
        }
        self.st_mut()
            .shift_opinion(&me, &who, t.opinion + (t.left - t.was).max(0));
        let list = self.st_mut().statecraft.incidents.iter_mut();
        for i in list {
            if i.actor == me && i.target == who && i.day == deed.day && i.left == deed.left {
                i.left = t.left;
                break;
            }
        }
        let text = match (deed.left > 0, option) {
            (true, 0) => format!("{them} owes you a favour for what you once did."),
            (true, 1) => format!("{them} pays an old debt."),
            (true, _) => format!("You ask {them} for nothing in return."),
            (false, 0) => format!("You tell {them} that it was wrong."),
            (false, 1) => format!("You pay {them} for the harm you did."),
            (false, _) => format!("You stand by what you did to {them}."),
        };
        let text = match title.filter(|_| lapsed) {
            Some(title) => format!("{title}: no answer came. {text}"),
            None => text,
        };
        self.event(&me, lapsed, text);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn id(code: &str) -> CountryId {
        CountryId(code.into())
    }
    /// A campaign in which `them` remembers one deed, some years later.
    fn years_after(me: &str, them: &str, deed: (&str, i32), years: u32) -> (Content, World) {
        let content = Content::grand_strategy_bundled().unwrap();
        let mut w = World::new(&content, id(me), 5).unwrap();
        w.sc_mut().incidents.clear();
        // The first situation was dealt with long ago.
        w.st_mut().decisions.clear();
        w.remember(&id(me), &id(them), deed.0, deed.1);
        w.day = CampaignDay::new(years * 365);
        (content, w)
    }
    fn letter(content: &Content, w: &mut World) -> Option<PendingDecision> {
        for _ in 0..24 {
            w.day = CampaignDay::new((w.day.units() / 30 + 1) * 30 + 11);
            w.raise_old_deeds(content);
            let open = w.st().decisions.iter();
            if let Some(d) = open.into_iter().find(|d| is_deed_letter(&d.event)) {
                return Some(d.clone());
            }
        }
        None
    }
    #[test]
    fn a_great_deed_comes_back_in_a_letter_and_a_trifle_never_does() {
        for (me, them) in [("PRK", "ZAF"), ("SAU", "IND"), ("BRA", "FRA")] {
            let (content, mut w) = years_after(me, them, ("Refused a call to arms", -20), 6);
            let d = letter(&content, &mut w).expect("a letter");
            assert_eq!(deed_letter_from(&d.event), Some(id(them)));
            let card = w.decision_card(&content, &d).unwrap();
            assert!(
                card.text.contains("You left us to fight alone."),
                "{}",
                card.text
            );
            assert!(card.text.contains("in 2000"), "{}", card.text);
            let why = w.why_decision(&content, &d).unwrap();
            assert!(
                why.contains("2000") && why.contains("still counts -"),
                "{why}"
            );
            // They wrote once, and do not write about the same thing every year.
            w.st_mut().decisions.clear();
            assert!(letter(&content, &mut w).is_none());

            let (content, mut w) = years_after(me, them, ("A public denunciation", -20), 1);
            assert!(letter(&content, &mut w).is_none());
        }
    }
    #[test]
    fn the_answer_changes_what_they_go_on_remembering() {
        let answer = |deed: (&str, i32), option: usize| {
            let (content, mut w) = years_after("TUR", "JPN", deed, 2);
            let traits = vec![LeaderTrait::Principled, LeaderTrait::Cautious];
            w.ld_mut().leaders.get_mut(&id("JPN")).unwrap().traits = traits;
            let d = letter(&content, &mut w).expect("a letter");
            let favours = w.sc().esteem(&id("TUR"), &id("JPN")).favours;
            let before = w.recalls(&id("JPN"), &id("TUR")).unwrap().left;
            let decision = d.id;
            let action = StrategyAction::ResolveDecision { decision, option };
            w.issue(&content, Action::Strategy { action }).unwrap();
            let after = w.recalls(&id("JPN"), &id("TUR")).unwrap().left;
            let owed = w.sc().esteem(&id("TUR"), &id("JPN")).favours - favours;
            (before, after, owed)
        };
        let helped = ("Came when called", 15);
        let (before, after, owed) = answer(helped, 0);
        assert!(after > 0 && after < before && owed == 1);
        assert!(answer(helped, 1).1 < after);
        let (before, after, owed) = answer(helped, 2);
        assert!(before == after && owed == 0);
        let wronged = ("Refused a call to arms", -20);
        let (before, sorry, _) = answer(wronged, 0);
        assert!(sorry < 0 && sorry > before);
        assert!(answer(wronged, 1).1 >= sorry);
        let (before, stood, _) = answer(wronged, 2);
        assert_eq!(before, stood);
    }
    #[test]
    fn a_letter_nobody_answers_is_told_as_silence() {
        for deed in [("Came when called", 15), ("Refused a call to arms", -20)] {
            let (content, mut w) = years_after("TUR", "JPN", deed, 2);
            let d = letter(&content, &mut w).expect("a letter");
            let title = w.decision_card(&content, &d).unwrap().title;
            w.resolve_deed(&content, &d.event, 0, true);
            let text = &w.events.last().unwrap().text;
            assert!(text.starts_with(&format!("{title}: no answer came. ")));
        }
    }
    #[test]
    fn a_letter_goes_when_its_writer_is_out_of_office() {
        let (content, mut w) = years_after("CHN", "RUS", ("Sanctions imposed", -20), 2);
        w.day = CampaignDay::new(500);
        letter(&content, &mut w).expect("a letter");
        let name = Some("Somebody Else".into());
        w.welcome(&content, &id("RUS"), Arrival::Election, name);
        assert!(!w.st().decisions.iter().any(|d| is_deed_letter(&d.event)));
    }
    /// Letters are checked like every other choice: see `strategy/tradeoffs.rs`.
    #[test]
    fn no_answer_to_an_old_deed_is_free_or_perfect_for_any_country() {
        let content = Content::grand_strategy_world().unwrap();
        let first = content.countries[0].id.clone();
        let mut w = World::new(&content, first, 5).unwrap();
        let all: Vec<CountryId> = content.countries.iter().map(|c| c.id.clone()).collect();
        let traits = [
            LeaderTrait::Vengeful,
            LeaderTrait::Forgiving,
            LeaderTrait::Dealmaker,
        ];
        for (i, me) in all.iter().enumerate() {
            w.player = me.clone();
            let who = &all[(i * 31 + 1) % all.len()];
            if who == me || w.leader_of(who).is_none() {
                continue;
            }
            for (t, left) in traits
                .iter()
                .flat_map(|t| [-40, -8, -3, 3, 8, 40].map(|v| (*t, v)))
            {
                w.ld_mut().leaders.get_mut(who).unwrap().traits = vec![t];
                w.sc_mut().incidents.clear();
                let what = if left > 0 {
                    "Came when called"
                } else {
                    "Refused a call to arms"
                };
                w.remember(me, who, what, left);
                let d = w.deeds_remembered(who, me).remove(0);
                let answers = ["first", "second", "third"].into_iter().enumerate();
                let answers = answers.map(|(option, label)| {
                    let t = w.deed_answer(&content, who, &d, option);
                    let money = (t.receive - t.pay).signum() as i32;
                    let result = [
                        i32::from(t.favour),
                        money,
                        -t.influence,
                        t.prestige,
                        t.approval,
                        t.opinion,
                        t.left - t.was,
                    ];
                    (label, vec![result])
                });
                let here = format!("{} to {}, {left}", me.0, who.0);
                super::super::tradeoffs::weigh(&here, answers.collect());
            }
        }
    }
}
