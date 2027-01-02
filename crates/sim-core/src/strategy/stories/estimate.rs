//! An uncertain outcome as an adviser would put it: how safe it looks, what could come
//! of it and why. What is certain stays exact on the card.
use super::super::views::target_name;
use super::*;

/// What the cabinet's adviser says about a gamble. No figures.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoryEstimate {
    /// "Risky"
    pub verdict: &'static str,
    /// "the chief of staff"
    pub adviser: &'static str,
    /// "The unions could strike. Voters could turn away from you."
    pub hope: String,
    pub fear: String,
    /// The same outcomes one by one, in words with their weight, for ministers who look only
    /// at their own field.
    pub good: Vec<StoryTag>,
    pub bad: Vec<StoryTag>,
    /// "In your favour: ... Against you: ..."
    pub because: String,
}
/// Clauses an adviser gives for one outcome before it becomes a list. A loss is named
/// beyond that: nobody may learn of a price only after paying it.
const CLAUSES: usize = 3;

/// A chance in words. The same word always covers the same range.
pub fn chance_word(percent: i32) -> &'static str {
    match percent {
        85.. => "Close to certain",
        70..85 => "Likely to work",
        56..70 => "More likely than not",
        45..56 => "It could go either way",
        30..45 => "Risky",
        _ => "A long shot",
    }
}
impl StoryEstimate {
    /// The estimate as text: the verdict, both outcomes and the reasons.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = vec![
            format!("{}, says {}.", self.verdict, self.adviser),
            format!("If it works: {}", self.hope),
            format!("If it fails: {}", self.fear),
        ];
        if !self.because.is_empty() {
            lines.push(self.because.clone());
        }
        lines
    }
}
fn adviser(lean: Lean, closed: bool) -> &'static str {
    match lean {
        Lean::Home => "your chief of staff",
        Lean::Desk => "the head of the civil service",
        Lean::Abroad => "the foreign ministry",
        Lean::Force => "the chief of defence",
        Lean::Circle if closed => "a friend in the inner circle",
        Lean::Circle => "the party managers",
        Lean::Luck => "your chief of staff",
    }
}
/// Single outcomes as an adviser says them in one breath.
pub(in crate::strategy) fn spoken(list: &[StoryTag]) -> String {
    if list.is_empty() {
        return "Nothing would come of it.".into();
    }
    let said = list.iter().map(|t| format!("{}.", capital(&t.text)));
    said.collect::<Vec<_>>().join(" ")
}
fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters
        .next()
        .map_or(String::new(), |c| c.to_uppercase().chain(letters).collect())
}
fn group_clause(group: GroupKind, v: i32) -> String {
    let who = match group {
        GroupKind::Business => "business",
        GroupKind::Labour => "the unions",
        GroupKind::Farmers => "farmers",
        GroupKind::Professionals => "the professions",
        GroupKind::Security => "the security services",
        GroupKind::CivilService => "civil servants",
        GroupKind::Faith => "religious communities",
        GroupKind::Civic => "civic movements",
    };
    let what = match (group, v) {
        (_, 8..) => "come over to your side",
        (_, 0..8) => "be pleased",
        (GroupKind::Labour, ..=-6) => "strike",
        (GroupKind::Business, ..=-6) => "hold back investment",
        (GroupKind::Farmers, ..=-6) => "block the roads",
        (GroupKind::Professionals, ..=-6) => "walk out",
        (GroupKind::Security, ..=-6) => "stop taking orders gladly",
        (GroupKind::CivilService, ..=-6) => "drag their feet",
        (GroupKind::Faith, ..=-6) => "preach against you",
        (GroupKind::Civic, ..=-6) => "march against you",
        _ => "grumble",
    };
    format!("{who} could {what}")
}
fn effect_clause(kind: EffectKind, up: bool, whom: &str) -> String {
    use EffectKind as E;
    let (who, good, bad) = match kind {
        E::Approval => ("voters", "warm to you", "turn away from you"),
        E::EliteSupport => (
            "the powerful",
            "close ranks behind you",
            "lose faith in you",
        ),
        E::LegislativeSupport => ("parliament", "come round", "turn against you"),
        E::Administration => ("the ministries", "learn to deliver", "seize up"),
        E::EnergyCapacity => ("the power supply", "grow", "suffer"),
        E::FoodCapacity => ("the food supply", "grow", "suffer"),
        E::Cash => ("the treasury", "come out ahead", "be left with the bill"),
        E::Influence | E::InfluenceGain => ("your word abroad", "count for more", "count for less"),
        E::Prestige => ("the country's name", "shine", "suffer"),
        E::Tension => ("the world", "grow more tense", "calm down"),
        E::Readiness => ("the forces", "come out readier", "be worn out"),
        E::Army => ("the army", "come out stronger", "be weakened"),
        E::Navy => ("the navy", "come out stronger", "be weakened"),
        E::Air => ("the air force", "come out stronger", "be weakened"),
        E::Opinion => (whom, "be grateful", "be angry"),
        E::RegionInfluence => (whom, "look to you", "turn away from you"),
        E::Income => ("the budget", "gain for years", "lose money for years"),
        E::PublicMood => ("people", "thank you for years", "resent it for years"),
        E::Combat => ("the forces", "fight better", "fight worse"),
        E::Procurement => ("weapons", "get cheaper", "cost more"),
        E::EnvoyEffect | E::EnvoySlots => ("your diplomats", "gain ground", "lose ground"),
        E::Covert => ("the secret service", "grow sharper", "be laid bare"),
        E::Research => ("research", "speed up", "slow down"),
        E::Production => ("industry", "speed up", "slow down"),
    };
    format!("{who} could {}", if up { good } else { bad })
}
impl Fx {
    /// The same consequence as [`Fx::tag`], as something that may happen.
    pub(super) fn clause(self, world: &World, content: &Content, id: &CountryId) -> Option<String> {
        // Nothing to say where the card itself has nothing to show.
        self.tag(world, content, id)?;
        let elected = world.polity_of(id).regime.competitive();
        let who = |code: &str| target_name(content, code);
        let could = |who: &str, up: bool, good: &str, bad: &str| {
            format!("{who} could {}", if up { good } else { bad })
        };
        Some(match self.today(world, id)? {
            Self::Now(EffectKind::Approval, v) | Self::For(EffectKind::Approval, v, _)
                if !elected =>
            {
                could(
                    "ordinary people",
                    v > 0,
                    "warm to you",
                    "turn away from you",
                )
            }
            Self::Now(EffectKind::LegislativeSupport, v) if !elected => {
                could("the assembly", v > 0, "come round", "turn against you")
            }
            Self::Now(kind, v) | Self::For(kind, v, _) => effect_clause(kind, v > 0, ""),
            Self::With("all", v) => could(
                "other governments",
                v > 0,
                "think better of you",
                "think worse of you",
            ),
            Self::With(code, v) => effect_clause(EffectKind::Opinion, v > 0, &who(code)),
            Self::Sellers(good, v) => {
                let names: Vec<String> = (world.main_sellers(good, id).iter())
                    .map(|c| who(&c.0))
                    .collect();
                effect_clause(EffectKind::Opinion, v > 0, &names.join(" and "))
            }
            Self::Trust(code, v) => {
                could(&who(code), v > 0, "learn to trust you", "stop trusting you")
            }
            Self::Region(region, v) => {
                let regions = content.strategy.as_ref().map(|s| &s.regions);
                let place = regions
                    .and_then(|r| r.get(region))
                    .map_or(region, |r| r.as_str());
                effect_clause(EffectKind::RegionInfluence, v > 0, place)
            }
            Self::Land(code, 0, calm) => {
                could(&who(code), calm > 0, "settle down", "grow restless")
            }
            Self::Land(code, share, _) => {
                could(&who(code), share > 0, "look to you", "turn away from you")
            }
            Self::Mood(group, v) => group_clause(group, v),
            Self::People(folk, v) => could(
                &folk.label().to_lowercase(),
                v > 0,
                "turn loyal",
                "turn radical",
            ),
            Self::Legit(v) => could("your right to govern", v > 0, "stand firmer", "be doubted"),
            Self::Unrest(v) => could("the streets", v < 0, "calm down", "boil over"),
            Self::Loyal(v) => could(
                "the inner circle",
                v > 0,
                "close ranks",
                "begin to doubt you",
            ),
            Self::Heir(v) => could("the succession", v > 0, "look settled", "look open"),
            Self::Votes(v) => could("the governing party", v > 0, "gain votes", "lose votes"),
            Self::Infamy(v) => could(
                "the world",
                v < 0,
                "forgive a little",
                "hold it against you",
            ),
            Self::Plant(good, v) => could(
                &good.info().industry.to_lowercase(),
                v > 0,
                "grow",
                "lose a works",
            ),
            // Without a storyline there is no industry it could be about.
            Self::Works(_) => return None,
            Self::Science(v) => could("research", v > 0, "leap ahead", "lose time"),
            Self::Heat(place, v) => could(
                &format!("the dispute over {}", place.label()),
                v < 0,
                "cool",
                "flare up",
            ),
            Self::Sanction(code) => could(&who(code), false, "", "impose sanctions on you"),
            Self::Relief(code) => could(&who(code), true, "lift its sanctions", ""),
        })
    }
}
impl World {
    /// What could happen, in a few clauses without figures.
    fn outcomes(&self, content: &Content, id: &CountryId, list: &[Fx]) -> Vec<StoryTag> {
        let mut said: Vec<StoryTag> = vec![];
        for f in list {
            let (Some(clause), Some(mut tag)) =
                (f.clause(self, content, id), f.tag(self, content, id))
            else {
                continue;
            };
            tag.text = with_articles(&clause);
            let new = said.iter().all(|t| t.text != tag.text);
            if (tag.tone < 0 || said.len() < CLAUSES) && new {
                said.push(tag);
            }
        }
        said
    }
    pub(super) fn story_estimate(
        &self,
        content: &Content,
        id: &CountryId,
        g: &Gamble,
        percent: i32,
    ) -> StoryEstimate {
        let closed = !self.polity_of(id).regime.competitive();
        let (shift, why) = self.story_lean(id, g.lean);
        let own = self.storyline_of(id).and_then(|r| r.cast.as_ref());
        let (mut helped, mut held): (Vec<String>, Vec<String>) = (vec![], vec![]);
        if shift.abs() >= 3 {
            if shift > 0 { &mut helped } else { &mut held }.push(why.into());
        }
        for (fact, by, why) in g.swings {
            if self.story_fact(content, id, *fact) {
                let why = self.cast_words(content, id, own, why);
                if *by > 0 { &mut helped } else { &mut held }.push(why);
            }
        }
        let mut because = vec![];
        if !helped.is_empty() {
            because.push(format!("In your favour: {}.", helped.join("; ")));
        }
        if !held.is_empty() {
            because.push(format!("Against you: {}.", held.join("; ")));
        }
        let good = self.outcomes(content, id, g.good);
        let bad = self.outcomes(content, id, g.bad);
        StoryEstimate {
            verdict: chance_word(percent),
            adviser: adviser(g.lean, closed),
            hope: spoken(&good),
            fear: spoken(&bad),
            because: because.join(" "),
            good,
            bad,
        }
    }
}
