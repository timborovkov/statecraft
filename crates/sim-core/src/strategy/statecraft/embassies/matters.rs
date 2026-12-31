//! Small matters that do not stay small.
//!
//! An answer that gives no ground can bring an incident back some weeks later, if the
//! other government is as stubborn. The second card remembers how it began. Standing firm
//! again may turn it into a real crisis, which carries that beginning to its end.
//!
//! An unanswered card never grows: only what the player chose can do this. The odds, the
//! waiting times and every text are authored.
use super::tales::Side;
use super::*;
use TroubleKind as K;

/// One thing that happened in a matter between two governments.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MatterStep {
    pub day: CampaignDay,
    pub title: String,
    pub text: String,
}
/// The way back to a small beginning.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SmallMatter {
    /// What it is about, as in "the photographer".
    pub about: String,
    /// Oldest first, never empty.
    pub steps: Vec<MatterStep>,
}
impl SmallMatter {
    pub fn began(&self) -> CampaignDay {
        self.steps[0].day
    }
    pub(in crate::strategy) fn sound(&self, today: CampaignDay) -> bool {
        !self.steps.is_empty()
            && self.steps.is_sorted_by_key(|s| s.day)
            && self.steps.iter().all(|s| s.day <= today)
    }
}
/// A matter neither side has dropped, on its way back to the desk.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Festering {
    pub trouble: Trouble,
    pub returns: CampaignDay,
}
/// Where the answer that gives no ground stands among the answers of the second card.
pub const STAND_FIRM: usize = 0;
const GIVE_WAY_PRESTIGE: i32 = 3;
const COLD_SPELL: i32 = -12;

// The last answer is free and is what happens if nobody decides, as on every other card.
pub(super) const SECOND_ROUND: [Answer; 3] = [
    sure("Stand firm", 8, 0, NONE),
    sure(
        "Let two officials settle it over dinner",
        12,
        0,
        Outcome {
            opinion: 3,
            trust: 3,
            ..NONE
        },
    ),
    sure(
        "Give way and close the matter",
        0,
        0,
        Outcome {
            opinion: 4,
            prestige: -3,
            ..NONE
        },
    ),
];

/// Whether an answer gives no ground: always, or only when its gamble goes wrong.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Firm {
    Always,
    IfItFails,
}
fn firmness(kind: TroubleKind, side: Side, option: usize) -> Option<Firm> {
    use Firm::*;
    use Side::{Abroad, Home};
    Some(match (kind, side, option) {
        (K::Spies, Abroad, 2) => IfItFails,
        (K::Spies, Home, 0) => Always,
        (K::Asylum, Abroad, 2) => Always,
        (K::Asylum, Home, 0) => IfItFails,
        (K::Asylum, Home, 1) => Always,
        (K::Crowd, Abroad, 1) => IfItFails,
        (K::Crowd, Home, 1) => Always,
        (K::Accident, Abroad, 2) => Always,
        (K::Accident, Home, 0) => IfItFails,
        (K::Microphones, Abroad, 1) => Always,
        (K::Microphones, Home, 2) => Always,
        (K::Prisoner, Abroad, 0) => IfItFails,
        (K::Prisoner, Home, 2) => Always,
        _ => return None,
    })
}
/// The second card. `{about}` is what it all began with.
fn second_round(kind: TroubleKind, side: Side) -> &'static str {
    use Side::{Abroad, Home};
    match (kind, side) {
        (K::Spies, Abroad) => {
            "The trial has opened in {them}, and the news there speaks of nothing but {about}. Their government now wants an apology from yours, in public."
        }
        (K::Spies, Home) => {
            "{them} still denies everything about {about}, and calls your evidence a forgery. Your own papers ask when you will demand an apology."
        }
        (K::Asylum, Abroad) => {
            "Weeks have passed, and {about} is still in the news in {them}. Their police have cut the power to your embassy. Their government asks for the last time."
        }
        (K::Asylum, Home) => {
            "Weeks have passed, and the embassy of {them} has not changed its mind about {about}. It holds a press conference every morning. Your police ask what they are waiting for."
        }
        (K::Crowd, Abroad) => {
            "Nobody in {them} has been charged for what happened at your embassy. {about} has become a song there, and the windows have been broken a second time."
        }
        (K::Crowd, Home) => {
            "The embassy of {them} has sent you a bill for its broken windows, and its government wants an apology. At home people still talk about {about}."
        }
        (K::Accident, Abroad) => {
            "In {them} the family has not given up. Thousands walked through the capital because of {about}, and their government now wants an apology from yours."
        }
        (K::Accident, Home) => {
            "{them} has given its diplomat a medal and a new post. At home nobody has forgotten {about}, and the papers ask when you will demand an apology."
        }
        (K::Microphones, Abroad) => {
            "{them} says that you made up {about} yourself. Its papers print a drawing of your ambassador talking to a wall. Your foreign ministry wants an apology."
        }
        (K::Microphones, Home) => {
            "{them} has shown {about} to the ambassadors of thirty countries, over lunch. Its government wants an apology from yours."
        }
        (K::Prisoner, Abroad) => {
            "The prisoner in {them} has stopped eating. Candles burn in your squares, and every evening the news counts the days. Everybody at home knows about {about}."
        }
        (K::Prisoner, Home) => {
            "The prisoner from {them} has stopped eating. Their leader has read a letter from the family on television, and everybody there knows about {about}. They want the prisoner back."
        }
        (K::QuietWord, _) => "",
    }
}
/// Who would make a demand of whom, and which.
fn quarrel_over(t: &Trouble) -> (CountryId, CountryId, CrisisDemand) {
    let (owner, host) = (t.owner.clone(), t.host.clone());
    match t.kind {
        K::Spies | K::Accident => (host, owner, CrisisDemand::Apology),
        K::Asylum => (host, owner, CrisisDemand::HandOverDissidents),
        K::Crowd | K::Microphones | K::QuietWord => (owner, host, CrisisDemand::Apology),
        K::Prisoner => (owner, host, CrisisDemand::FreePrisoner),
    }
}

impl Trouble {
    /// The heading of the second card, or none for an ordinary incident.
    pub fn returned(&self) -> Option<String> {
        let m = self.matter.as_ref()?;
        Some(format!("It is not over: {}", m.about))
    }
    pub(super) fn second_story(&self, me: &CountryId, matter: &SmallMatter) -> String {
        let text = second_round(self.kind, self.side(me)).replace("{about}", &matter.about);
        // A subject such as "the tractors" may open a sentence.
        let mut out = String::new();
        let mut opens = true;
        for c in text.chars() {
            if opens && c.is_lowercase() {
                out.extend(c.to_uppercase());
            } else {
                out.push(c);
            }
            opens = match c {
                '.' => true,
                ' ' => opens,
                _ => false,
            };
        }
        out
    }
}
impl World {
    /// Percent chance that the other government does not drop a matter either.
    pub fn stubbornness(&self, t: &Trouble) -> i32 {
        let me = &self.player;
        (45 - self.st().opinion(me, t.other(me)) / 2).clamp(15, 85)
    }
    /// Whether a refusal on both sides would become a crisis today, or only a cold spell.
    fn could_escalate(&self, content: &Content, t: &Trouble) -> bool {
        let (claimant, target, _) = quarrel_over(t);
        self.crisis_legal(content, &claimant, &target).is_ok()
    }
    /// What an answer that gives no ground may lead to, for the quote.
    pub(super) fn matter_lines(
        &self,
        content: &Content,
        t: &Trouble,
        option: usize,
    ) -> Vec<String> {
        let me = &self.player;
        let them = name(content, t.other(me));
        let odds = self.stubbornness(t);
        if t.matter.is_some() {
            if option != STAND_FIRM {
                return vec![];
            }
            let worse = if self.could_escalate(content, t) {
                format!("{them} stands firm too, and it becomes a crisis")
            } else {
                format!(
                    "{them} stands firm too: −{} opinion with {them}",
                    -COLD_SPELL
                )
            };
            return vec![
                format!("{odds}% chance: {worse}"),
                format!(
                    "{}% chance: {them} gives way: +{GIVE_WAY_PRESTIGE} prestige; −3 opinion with {them}",
                    100 - odds
                ),
            ];
        }
        match firmness(t.kind, t.side(me), option) {
            None => vec![],
            Some(Firm::Always) => vec![format!(
                "This gives no ground. The matter is {odds}% likely to come back"
            )],
            Some(Firm::IfItFails) => vec![format!(
                "If it goes wrong, the matter is {odds}% likely to come back"
            )],
        }
    }
    /// After an answer: does the other side let it rest? Only for answers the player gave.
    pub(super) fn may_fester(&mut self, content: &Content, t: &Trouble, option: usize, well: bool) {
        let me = self.player.clone();
        let firm = match firmness(t.kind, t.side(&me), option) {
            Some(Firm::Always) => true,
            Some(Firm::IfItFails) => !well,
            None => false,
        };
        let odds = self.stubbornness(t);
        if !firm
            || self.ties(&t.owner, &t.host) == Ties::Severed
            || self.roll(&format!("matter:{}", t.id), 100) >= odds
        {
            return;
        }
        let about = (t.about()).map_or_else(|| t.kind.label().to_lowercase(), str::to_string);
        let answer = t.answers(&me)[option].label;
        let mut trouble = t.clone();
        trouble.matter = Some(SmallMatter {
            about,
            steps: vec![
                MatterStep {
                    day: t.since,
                    title: "It began".into(),
                    text: t.story(content, &me),
                },
                MatterStep {
                    day: self.day,
                    title: "Your answer".into(),
                    text: format!("{answer}."),
                },
            ],
        });
        let wait = 40 + self.roll(&format!("matter-wait:{}", t.id), 60) as u32;
        let returns = CampaignDay::new(self.day.units() + wait);
        self.em_mut().festering.push(Festering { trouble, returns });
    }
    /// Bring back what is due. A matter that no longer fits the world is forgotten.
    pub(super) fn return_matters(&mut self, content: &Content) {
        let day = self.day;
        let due: Vec<Festering> = (self.em().festering.iter())
            .filter(|f| f.returns <= day)
            .cloned()
            .collect();
        if due.is_empty() {
            return;
        }
        self.em_mut().festering.retain(|f| f.returns > day);
        for mut f in due {
            let t = &mut f.trouble;
            if self.st().at_war(&t.owner, &t.host) || self.ties(&t.owner, &t.host) < Ties::Interests
            {
                continue;
            }
            // Wait for an empty chair: another incident with them, a full desk or a crisis.
            let them = t.other(&self.player).clone();
            let e = self.em();
            if e.troubles.len() >= 3
                || e.troubles.iter().any(|x| x.involves(&them))
                || self
                    .sc()
                    .crises
                    .iter()
                    .any(|c| c.leads(&self.player).is_some())
            {
                f.returns = CampaignDay::new(day.units() + 14);
                self.em_mut().festering.push(f);
                continue;
            }
            t.id = self.st_mut().allocate();
            t.since = day;
            t.expires = CampaignDay::new(day.units() + TROUBLE_DAYS);
            let me = self.player.clone();
            let story = t.story(content, &me);
            if let Some(m) = &mut t.matter {
                m.steps.push(MatterStep {
                    day,
                    title: "It came back".into(),
                    text: story.clone(),
                });
            }
            self.event(&me, true, story);
            let state = self.em_mut();
            state.troubles.push(f.trouble);
            state.last_trouble = Some(day);
        }
    }
    /// Neither the player nor the matter gives way. The other government decides.
    pub(super) fn stand_firm(&mut self, content: &Content, t: &Trouble) {
        let me = self.player.clone();
        let them = t.other(&me).clone();
        let who = name(content, &them);
        let Some(mut matter) = t.matter.clone() else {
            return;
        };
        let stubborn = self.roll(&format!("firm:{}", t.id), 100) < self.stubbornness(t);
        let about = matter.about.clone();
        if !stubborn {
            self.incident(&me, &them, &t.headline(), -3);
            self.nation_mut(&me).gain_prestige(GIVE_WAY_PRESTIGE);
            let text = format!(
                "{who} gives way in the matter of {about}, which began on {}.",
                spelled(matter.began())
            );
            self.event(&me, true, crate::strategy::with_articles(&text));
            return;
        }
        if !self.could_escalate(content, t) {
            self.incident(&me, &them, &t.headline(), COLD_SPELL);
            let text = format!(
                "Neither you nor {who} gives way in the matter of {about}, which began on {}. The two governments are not on speaking terms for a while.",
                spelled(matter.began())
            );
            self.event(&me, true, crate::strategy::with_articles(&text));
            return;
        }
        matter.steps.push(MatterStep {
            day: self.day,
            title: "Neither side gave way".into(),
            text: crate::strategy::with_articles(&format!("You stood firm, and so did {who}.")),
        });
        let (claimant, target, demand) = quarrel_over(t);
        self.open_crisis(content, &claimant, &target, &demand);
        let text = format!(
            "The crisis with {who} began with something small: {about}, on {}.",
            spelled(matter.began())
        );
        if let Some(c) = self.sc_mut().crises.last_mut() {
            c.origin = Some(matter);
        }
        self.event(&me, true, crate::strategy::with_articles(&text));
    }
}
#[cfg(test)]
mod tests;
