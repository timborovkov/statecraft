//! What one leader holds against, or in favour of, another government, by deed.
//!
//! Every incident between governments has a depth. A trifle fades within two years,
//! something larger over a term of office, and only betrayals, wars and rescues last for
//! decades. A new leader inherits nothing but those. The strongest deed is quoted back to
//! whoever did it, in letters and across the table.
use super::*;

simple_enum!(
    /// How long a deed is remembered.
    Depth { Trifle => "Fades within two years", Term => "Remembered for a term of office", Lasting => "Remembered for decades" }
);
impl Depth {
    /// Months until the last trace is gone.
    pub(in crate::strategy) fn months(self) -> i32 {
        match self {
            Self::Trifle => 18,
            Self::Term => 54,
            Self::Lasting => 300,
        }
    }
}
/// The name of an incident, how deep it goes, and how the other side says it.
type Deed = (&'static str, Depth, &'static str);
const DEEDS: &[Deed] = &[
    // Betrayals, wars and rescues.
    ("War", Depth::Lasting, "You went to war with us"),
    (
        "Used nuclear weapons",
        Depth::Lasting,
        "You used nuclear weapons against us",
    ),
    (
        "Came when called",
        Depth::Lasting,
        "You came when we called",
    ),
    (
        "Refused a call to arms",
        Depth::Lasting,
        "You left us to fight alone",
    ),
    (
        "Stood aside when called",
        Depth::Lasting,
        "You stood aside when we called",
    ),
    (
        "Made a separate peace",
        Depth::Lasting,
        "You made your own peace and left us in the war",
    ),
    (
        "Won their freedom",
        Depth::Lasting,
        "You helped us win our freedom",
    ),
    (
        "Weapons for rebels",
        Depth::Lasting,
        "You armed rebels in our country",
    ),
    (
        "Help against the rebels",
        Depth::Lasting,
        "You helped us when rebels were at the gates",
    ),
    // Large enough for a term.
    ("Stood by them in a crisis", Depth::Term, "You stood by us"),
    (
        "Took the other side in a crisis",
        Depth::Term,
        "You took the other side",
    ),
    (
        "Gave way in a crisis",
        Depth::Term,
        "You forced us to give way",
    ),
    (
        "Set off a nuclear weapon as a warning",
        Depth::Term,
        "You set off a nuclear weapon to frighten us",
    ),
    (
        "A broken agreement",
        Depth::Term,
        "You broke an agreement with us",
    ),
    ("A broken treaty", Depth::Term, "You broke a treaty with us"),
    (
        "Threw off an imposed treaty",
        Depth::Term,
        "You tore up the treaty we had",
    ),
    (
        "Agents caught in the act",
        Depth::Term,
        "Your agents were caught in our country",
    ),
    (
        "Paid our agitators",
        Depth::Term,
        "You paid agitators in our country",
    ),
    (
        "Secret money for a movement",
        Depth::Term,
        "You sent secret money to those who would split our country",
    ),
    (
        "Support for a movement",
        Depth::Term,
        "You spoke up for those who would split our country",
    ),
    (
        "Sanctions imposed",
        Depth::Term,
        "You imposed sanctions on us",
    ),
    ("Fuel deliveries cut", Depth::Term, "You cut off our fuel"),
    (
        "Relations broken off",
        Depth::Term,
        "You broke off relations with us",
    ),
    (
        "Refused to join an attack",
        Depth::Term,
        "You would not come with us when we attacked",
    ),
    (
        "Kept the spoils of victory",
        Depth::Term,
        "You kept everything our common victory won",
    ),
    (
        "Shared the spoils of victory",
        Depth::Term,
        "You shared the victory with us",
    ),
    (
        "A crisis settled at the table",
        Depth::Term,
        "We settled our crisis at the table",
    ),
    (
        "Mediated a settlement",
        Depth::Term,
        "You brought us to the table when it mattered",
    ),
    ("A peace treaty at last", Depth::Term, "We made peace"),
    (
        "Walked away from a union",
        Depth::Term,
        "You walked away from our union",
    ),
    (
        "Took the quarrel to the council",
        Depth::Term,
        "You dragged us before the council",
    ),
    (
        "Joined the coalition against them",
        Depth::Term,
        "You joined the coalition against us",
    ),
    (
        "A rivalry laid to rest",
        Depth::Term,
        "You laid our rivalry to rest",
    ),
    (
        "Asked others for sanctions",
        Depth::Term,
        "You asked others to punish us",
    ),
    (
        "Stood in their way",
        Depth::Term,
        "You stood in our way when we asked to join",
    ),
    (
        "Spoke for their membership",
        Depth::Term,
        "You spoke for us when we asked to join",
    ),
    (
        "An imprisoned officer let go",
        Depth::Term,
        "You let our officer come home",
    ),
    (
        "A traitor on their payroll",
        Depth::Term,
        "You paid a traitor in our service",
    ),
    (
        "A defector taken in",
        Depth::Term,
        "You took in somebody who betrayed us",
    ),
    (
        "Forged papers",
        Depth::Term,
        "You held up forged papers against us",
    ),
    ("Shots fired", Depth::Term, "Your soldiers fired on ours"),
    (
        "Pipeline valve shut",
        Depth::Term,
        "You shut the valve of our pipeline",
    ),
    // Trifles worth a word while they are fresh.
    ("A state visit", Depth::Trifle, "You came to see us"),
    (
        "Turned down a union",
        Depth::Trifle,
        "You turned down our union",
    ),
    (
        "Left the organisation",
        Depth::Trifle,
        "You walked out of our organisation",
    ),
    (
        "Relations downgraded",
        Depth::Trifle,
        "You cut back our embassies",
    ),
    ("Aid received", Depth::Trifle, "You sent us aid"),
    (
        "Sanctions lifted",
        Depth::Trifle,
        "You lifted your sanctions",
    ),
    (
        "A public denunciation",
        Depth::Trifle,
        "You denounced us in public",
    ),
    (
        "A public ultimatum",
        Depth::Trifle,
        "You gave us an ultimatum",
    ),
    (
        "An ultimatum that came to nothing",
        Depth::Trifle,
        "You threatened us and backed down",
    ),
    ("Named a rival", Depth::Trifle, "You called us your rival"),
    (
        "Ignored a public warning",
        Depth::Trifle,
        "You ignored our warning",
    ),
    (
        "Vetoed their motion",
        Depth::Trifle,
        "You vetoed our motion",
    ),
    (
        "Voted against their membership",
        Depth::Trifle,
        "You voted to keep us out",
    ),
    (
        "Notice to end the alliance",
        Depth::Trifle,
        "You gave notice to end our alliance",
    ),
    (
        "Diplomats expelled",
        Depth::Trifle,
        "You sent our diplomats home",
    ),
];
/// Deeds whose name carries a place or a dispute, before or after the fixed words.
const PLACED: &[Deed] = &[
    ("Took ", Depth::Lasting, "You took {} from us"),
    (
        "Quarrel over ",
        Depth::Term,
        "You quarrelled with us over {}",
    ),
    (
        "Arms sent into a dispute: ",
        Depth::Term,
        "You armed the other side in the quarrel over {}",
    ),
    (
        "Arms for our side of a dispute: ",
        Depth::Term,
        "You sent us arms in the quarrel over {}",
    ),
    (
        "Helped settle a dispute: ",
        Depth::Term,
        "You helped us settle the quarrel over {}",
    ),
    (
        "A dispute settled: ",
        Depth::Term,
        "We settled our quarrel over {}",
    ),
    (
        ": ships refused",
        Depth::Term,
        "You refused our ships passage through {}",
    ),
    (
        ": ships held up",
        Depth::Term,
        "You held up our ships in {}",
    ),
];
/// An answer to a story card that moved a relationship this far is no trifle.
const GRAVE_CHOICE: i32 = 8;
fn deed(i: &Incident) -> Option<(Depth, String)> {
    if i.choice {
        let depth = if i.amount.abs() >= GRAVE_CHOICE {
            Depth::Term
        } else {
            Depth::Trifle
        };
        let sided = if i.amount > 0 {
            "You thought of us when you decided on"
        } else {
            "You did not think of us when you decided on"
        };
        return Some((depth, format!("{sided} “{}”", i.text)));
    }
    if let Some(d) = DEEDS.iter().find(|d| i.text == d.0) {
        return Some((d.1, d.2.into()));
    }
    PLACED.iter().find_map(|(name, depth, words)| {
        let place = (i.text.strip_prefix(name)).or_else(|| i.text.strip_suffix(name))?;
        Some((*depth, words.replace("{}", &in_a_sentence(place))))
    })
}
/// "the Persian Gulf", but "Kashmir".
fn in_a_sentence(place: &str) -> String {
    const COMMON: [&str; 11] = [
        "Peninsula",
        "Strait",
        "Gulf",
        "Balkans",
        "Horn",
        "Sea",
        "Caucasus",
        "Lakes",
        "Andes",
        "Levant",
        "Canal",
    ];
    let common = place.split(' ').any(|word| COMMON.contains(&word));
    if common && !place.starts_with("the ") {
        format!("the {place}")
    } else {
        place.into()
    }
}
pub fn depth_of(i: &Incident) -> Depth {
    deed(i).map_or(Depth::Trifle, |d| d.0)
}
/// The part of a grievance that no diplomat can talk away before its time.
pub fn never_soothed(i: &Incident) -> i32 {
    let size = i.amount.abs();
    match depth_of(i) {
        Depth::Trifle => 0,
        Depth::Term => (size / 4).max(1).min(size),
        Depth::Lasting => (size / 3).max(1).min(size),
    }
}
/// What is left of `amount` after so many months. The great deeds lose two thirds of their
/// weight within three years, so that peace can return, and keep the rest for decades.
fn faded(amount: i32, depth: Depth, span: i32, months: i32) -> i32 {
    let size = amount.abs();
    if depth != Depth::Lasting {
        return size * (span - months).max(0) / span;
    }
    const EARLY: i32 = 36;
    let rest = (size / 3).max(1);
    if months < EARLY {
        return rest + (size - rest) * (EARLY - months) / EARLY;
    }
    let span = span.max(EARLY + 1);
    (rest * (span - months).max(0) + span - EARLY - 1) / (span - EARLY)
}
/// Something a government did, in the words of the one it was done to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recalled {
    pub words: String,
    pub day: CampaignDay,
    pub depth: Depth,
    pub left: i32,
}
impl World {
    /// What `who` still has to say about the conduct of `with`, the strongest first.
    pub fn deeds_remembered(&self, who: &CountryId, with: &CountryId) -> Vec<Recalled> {
        let Some(s) = self.strategy.as_ref() else {
            return vec![];
        };
        let of_us = |i: &&Incident| &i.actor == with && &i.target == who && i.left != 0;
        let mut list: Vec<Recalled> = (s.statecraft.incidents.iter().filter(of_us))
            .filter_map(|i| {
                let (depth, words) = deed(i)?;
                // A trifle is old news after a year.
                let fresh = self.day.units() - i.day.units() <= 365;
                let about = i.about.as_ref().map_or(String::new(), |a| format!(" {a}"));
                (depth != Depth::Trifle || fresh).then(|| Recalled {
                    words: format!("{words}{about}."),
                    day: i.day,
                    depth,
                    left: i.left,
                })
            })
            .collect();
        list.sort_by_key(|r| std::cmp::Reverse((r.left.abs(), r.day)));
        list
    }
    /// The deed `who` would bring up first with `with`, if there is one worth a word.
    pub fn recalls(&self, who: &CountryId, with: &CountryId) -> Option<Recalled> {
        self.deeds_remembered(who, with).into_iter().next()
    }
    /// The same as a line for a letter, with the year once it lies some way back.
    pub fn letter_line(&self, who: &CountryId, with: &CountryId) -> Option<String> {
        Some(self.said(&self.recalls(who, with)?))
    }
    /// A deed with what it still means to them.
    pub(super) fn said(&self, r: &Recalled) -> String {
        let ago = (self.day.units() - r.day.units()) / 365;
        let end = match (ago, r.left > 0) {
            (0, true) => "We have not forgotten it.".to_owned(),
            (0, false) => "We have not forgotten that either.".to_owned(),
            (_, good) => {
                let year = 2000 + r.day.units() * 100 / 36_525;
                let verdict = if good {
                    "still counts here"
                } else {
                    "still weighs here"
                };
                format!("That was in {year}, and it {verdict}.")
            }
        };
        format!("{} {end}", r.words)
    }
    /// The latest deed was the answer to a story card.
    pub(in crate::strategy) fn was_choice(&mut self, actor: &CountryId, target: &CountryId) {
        let mut last = self.st_mut().statecraft.incidents.iter_mut().rev();
        if let Some(i) = last.find(|i| &i.actor == actor && &i.target == target) {
            i.choice = true;
        }
    }
    /// Say what the latest incident was about: "in the crisis over Bahrain".
    pub(in crate::strategy) fn about(&mut self, actor: &CountryId, target: &CountryId, what: &str) {
        let list = &mut self.st_mut().statecraft.incidents;
        let last = list.iter_mut().rev();
        if let Some(i) = last
            .into_iter()
            .find(|i| &i.actor == actor && &i.target == target)
        {
            i.about = Some(views::with_articles(what));
        }
    }
    /// Months by which this leader stretches or shortens a memory, as a percentage.
    fn memory_span(&self, who: &CountryId, bad: bool) -> i32 {
        let Some(l) = self.leader_of(who) else {
            return 100;
        };
        let has = |t| l.traits.contains(&t);
        match (bad, has(LeaderTrait::Vengeful), has(LeaderTrait::Forgiving)) {
            (true, true, _) => 180,
            (true, _, true) => 60,
            _ => 100,
        }
    }
    /// Once a month everything fades a little, at the pace of its depth.
    pub(in crate::strategy) fn deeds_fade(&mut self) {
        let today = self.day.units() as i32;
        let left: Vec<i32> = (self.st().statecraft.incidents.iter())
            .map(|i| {
                let depth = depth_of(i);
                let span = depth.months() * self.memory_span(&i.target, i.amount < 0) / 100;
                let months = (today - i.day.units() as i32) / 30;
                // Straight down to nothing. Good diplomats may already have done more.
                let rest = faded(i.amount, depth, span, months);
                i.left.signum() * i.left.abs().min(rest)
            })
            .collect();
        let list = &mut self.st_mut().statecraft.incidents;
        for (i, left) in list.iter_mut().zip(left) {
            i.left = left;
        }
        list.retain(|i| i.left != 0);
    }
    /// A new leader inherits only what lasts. Others keep half of what they held against,
    /// or in favour of, the one who has gone.
    pub(super) fn deeds_pass_on(&mut self, id: &CountryId) {
        let list = &mut self.st_mut().statecraft.incidents;
        list.retain(|i| &i.target != id || depth_of(i) == Depth::Lasting);
        for i in list.iter_mut().filter(|i| &i.actor == id) {
            if depth_of(i) != Depth::Lasting {
                i.left /= 2;
            }
        }
        list.retain(|i| i.left != 0);
        self.drop_forgotten_letters();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_of_deeds_do_not_hide_one_another() {
        for (i, d) in DEEDS.iter().enumerate() {
            let hit = DEEDS.iter().position(|e| d.0 == e.0);
            assert_eq!(hit, Some(i), "{}", d.0);
            assert!(d.2.starts_with("You") || d.2.starts_with("We"), "{}", d.2);
        }
    }
    #[test]
    fn deeds_with_a_place_or_a_choice_read_as_a_sentence() {
        let said = |text: &str, amount: i32, choice: bool| {
            let nobody = CountryId("AAA".into());
            deed(&Incident {
                day: CampaignDay::new(0),
                actor: nobody.clone(),
                target: nobody,
                text: text.into(),
                amount,
                left: amount,
                about: None,
                choice,
            })
        };
        let yes = |d, w: &str| Some((d, w.to_owned()));
        assert_eq!(said("Warships near their waters", -8, false), None);
        assert_eq!(
            said("Took Kashmir", -15, false),
            yes(Depth::Lasting, "You took Kashmir from us")
        );
        assert_eq!(
            said("Quarrel over a stopped convoy", -12, false),
            yes(Depth::Term, "You quarrelled with us over a stopped convoy")
        );
        assert_eq!(
            said("Helped settle a dispute: Persian Gulf", 8, false),
            yes(
                Depth::Term,
                "You helped us settle the quarrel over the Persian Gulf"
            )
        );
        assert_eq!(
            said("A Bridge Too Many", -12, true),
            yes(
                Depth::Term,
                "You did not think of us when you decided on “A Bridge Too Many”"
            )
        );
        assert_eq!(said("A Bridge Too Many", 3, true).unwrap().0, Depth::Trifle);
    }
    #[test]
    fn only_great_deeds_outlive_a_term() {
        let after = |d: Depth, size, years| faded(size, d, d.months(), years * 12);
        assert!(after(Depth::Trifle, -8, 1) > 0);
        assert_eq!(after(Depth::Trifle, -25, 2), 0);
        assert!(after(Depth::Term, 15, 3) > 0);
        assert_eq!(after(Depth::Term, 25, 5), 0);
        assert_eq!(after(Depth::Lasting, -40, 0), 40);
        assert_eq!(after(Depth::Lasting, -40, 3), 13);
        assert!(after(Depth::Lasting, -12, 20) > 0);
        assert_eq!(after(Depth::Lasting, -40, 26), 0);
    }
    fn after(years: u32, w: &World) -> World {
        let mut w = w.clone();
        w.day = CampaignDay::new(w.day.units() + years * 365);
        w.deeds_fade();
        w
    }
    #[test]
    fn letters_quote_great_deeds_for_years_and_forget_trifles() {
        let content = Content::grand_strategy_bundled().unwrap();
        let (me, them) = (CountryId("ZAF".into()), CountryId("IND".into()));
        let mut w = World::new(&content, me.clone(), 5).unwrap();
        // A country without a vengeful or forgiving leader keeps the plain span.
        let l = w.ld_mut().leaders.get_mut(&them).unwrap();
        l.traits = vec![LeaderTrait::Proud, LeaderTrait::Cautious];
        w.sc_mut().incidents.clear();
        w.remember(&me, &them, "A public denunciation", -8);
        assert!(
            w.letter_line(&them, &me)
                .unwrap()
                .starts_with("You denounced us")
        );
        assert_eq!(after(2, &w).letter_line(&them, &me), None);

        w.remember(&me, &them, "Stood by them in a crisis", 15);
        w.about(&me, &them, "in our crisis with Iraq");
        let line = after(3, &w).letter_line(&them, &me).unwrap();
        assert!(
            line.starts_with("You stood by us in our crisis with Iraq."),
            "{line}"
        );
        assert!(
            line.contains("in 2000") && line.contains("counts"),
            "{line}"
        );
        assert_eq!(after(5, &w).letter_line(&them, &me), None);

        w.remember(&me, &them, "Refused a call to arms", -20);
        let line = after(12, &w).letter_line(&them, &me).unwrap();
        assert!(line.starts_with("You left us to fight alone."), "{line}");
        assert_eq!(after(30, &w).letter_line(&them, &me), None);
        // They did nothing, so we have nothing to quote.
        assert_eq!(w.letter_line(&me, &them), None);
    }
    #[test]
    fn a_new_leader_inherits_only_what_lasts() {
        let content = Content::grand_strategy_bundled().unwrap();
        let (me, them) = (CountryId("CHN".into()), CountryId("RUS".into()));
        let mut w = World::new(&content, me.clone(), 5).unwrap();
        w.sc_mut().incidents.clear();
        w.remember(&me, &them, "Stood by them in a crisis", 15);
        w.remember(&me, &them, "Refused a call to arms", -20);
        w.remember(&them, &me, "A public denunciation", -8);
        w.welcome(
            &content,
            &them,
            Arrival::Election,
            Some("Somebody Else".into()),
        );
        let kept = w.deeds_remembered(&them, &me);
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].depth, Depth::Lasting);
        // Nobody blames a successor in full for what the last one said.
        assert_eq!(w.deeds_remembered(&me, &them)[0].left, -4);
    }
    #[test]
    fn a_full_memory_drops_trifles_first() {
        let content = Content::grand_strategy_bundled().unwrap();
        let (me, them) = (CountryId("SAU".into()), CountryId("TUR".into()));
        let mut w = World::new(&content, me.clone(), 5).unwrap();
        w.sc_mut().incidents.clear();
        w.remember(&me, &them, "War", -40);
        for _ in 0..500 {
            w.remember(&them, &me, "Diplomats expelled", -5);
        }
        assert_eq!(w.sc().incidents.len(), 240);
        assert_eq!(
            w.recalls(&them, &me).unwrap().words,
            "You went to war with us."
        );
    }
    #[test]
    fn diplomats_soften_great_deeds_but_nobody_forgets_them() {
        let content = Content::grand_strategy_bundled().unwrap();
        let (me, them) = (CountryId("JPN".into()), CountryId("BRA".into()));
        let mut w = World::new(&content, me.clone(), 5).unwrap();
        w.sc_mut().incidents.clear();
        w.remember(&me, &them, "Sanctions imposed", -8);
        w.remember(&me, &them, "Diplomats expelled", -5);
        for _ in 0..12 {
            w.advance(&content, DaySpan::new(30)).unwrap();
        }
        let left = w.deeds_remembered(&them, &me);
        let words: Vec<&str> = left.iter().map(|d| d.words.as_str()).collect();
        let who = (w.leader_of(&me), w.leader_of(&them));
        assert!(
            words.contains(&"You imposed sanctions on us."),
            "{words:?} {who:?}"
        );
        assert!(
            !words.contains(&"You sent our diplomats home."),
            "{words:?}"
        );
    }
}
