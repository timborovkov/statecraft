//! What ministers say before a big decision: one sentence each, from where they sit.
//!
//! Every minister looks at the same consequences and sees only their own field, so they
//! disagree whenever a decision helps one field and hurts another. They never know more
//! than the player's own government does.
use super::*;

/// Skill below which a minister mistakes a chance for a promise.
const SOBER: i32 = 45;
/// Voices the player hears at most.
const VOICES: usize = 3;

/// One minister's view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Advice {
    pub post: Post,
    pub name: String,
    pub skill: i32,
    /// What they would do, in the words of the button.
    pub choice: String,
    pub words: String,
    /// How much is at stake for their field.
    pub weight: i32,
}
/// Whose business a consequence is, by the mark it carries on the card.
fn field(icon: &str) -> Option<Post> {
    Some(match icon {
        "coins" => Post::Treasury,
        "handshake" | "globe" | "star" | "briefcase" | "warning" | "prohibit" | "fire" => {
            Post::Foreign
        }
        "smiley" | "fist" | "scales" | "gavel" | "megaphone" | "crown" | "bank" | "detective" => {
            Post::Home
        }
        "shield" | "jeep" | "boat" | "airplane" | "sword" => Post::Defence,
        "factory" | "lightning" => Post::Industry,
        "grains" | "users" | "people" | "first_aid" => Post::Health,
        "cpu" => Post::Education,
        _ => return None,
    })
}
/// Marks count in different units; a tenfold number is not ten times the matter.
fn weight(tag: &StoryTag) -> i32 {
    let size = tag.tone.unsigned_abs().min(1_000);
    tag.tone.signum() * (4 + 3 * (size + 1).ilog2() as i32)
}
fn sum(tags: &[StoryTag], post: Post) -> i32 {
    let own = tags.iter().filter(|t| field(t.icon) == Some(post));
    own.map(weight).sum()
}
/// What an answer is worth to one field, in hundredths.
fn worth(o: &StoryOption, m: &Minister) -> i32 {
    let mut total = sum(&o.tags, m.post) * 100;
    if let Some(odds) = &o.odds {
        let e = &odds.estimate;
        let chance = if m.skill < SOBER { 100 } else { odds.percent };
        total += sum(&e.good, m.post) * chance + sum(&e.bad, m.post) * (100 - chance);
    }
    total
}
/// The consequence a minister would point at: the best or the worst for their field.
fn strongest(tags: &[StoryTag], post: Post, good: bool) -> Option<&StoryTag> {
    let sign = if good { 1 } else { -1 };
    let own = tags.iter().filter(|t| field(t.icon) == Some(post));
    own.map(|t| (weight(t) * sign, t))
        .filter(|(w, _)| *w > 0)
        .max_by_key(|(w, _)| *w)
        .map(|(_, t)| t)
}
fn for_it(post: Post) -> &'static str {
    match post {
        Post::Treasury => "The books speak for it",
        Post::Foreign => "Abroad they will notice",
        Post::Home => "People at home will thank you",
        Post::Defence => "The forces need this",
        Post::Industry => "The factories would feel it at once",
        Post::Health => "Think of those it reaches first",
        Post::Education => "This is where the future is made",
    }
}
fn against_it(post: Post) -> &'static str {
    match post {
        Post::Treasury => "I cannot find the money",
        Post::Foreign => "The embassies would be on the telephone all night",
        Post::Home => "I would have to explain it in the street",
        Post::Defence => "My generals would not forgive it",
        Post::Industry => "You would hear the machines stop",
        Post::Health => "I would hear about it from those it hits",
        Post::Education => "We would lose years",
    }
}
/// Different answers first, the strongest feelings before the others.
fn choose(mut all: Vec<Advice>) -> Vec<Advice> {
    all.retain(|a| a.weight > 0);
    all.sort_by_key(|a| (std::cmp::Reverse(a.weight), a.post));
    let mut heard: Vec<Advice> = vec![];
    while heard.len() < VOICES && !all.is_empty() {
        let new = |a: &Advice| heard.iter().all(|h| h.choice != a.choice);
        let next = all.iter().position(new).unwrap_or(0);
        heard.push(all.remove(next));
    }
    heard
}
impl World {
    /// The desks somebody really holds; a deputy keeps quiet.
    fn voices(&self) -> Vec<&Minister> {
        self.cabinet_table()
            .map(|t| t.ministers.iter().filter(|m| !m.acting).collect())
            .unwrap_or_default()
    }
    /// What ministers think of the answers on a decision card.
    pub fn card_advice(&self, d: &PendingDecision, card: &StoryCard) -> Vec<Advice> {
        // At their own table they are already speaking.
        if is_cabinet_card(&d.event) || card.options.len() < 2 {
            return vec![];
        }
        let views = self.voices().into_iter().filter_map(|m| view(m, card));
        choose(views.collect())
    }
    /// What ministers think about a crisis the player leads one side of.
    pub fn crisis_advice(&self, content: &Content, c: &Crisis) -> Vec<Advice> {
        let me = &self.player;
        let Some(claimant) = c.leads(me) else {
            return vec![];
        };
        let foe = c.leader(!claimant);
        let them = views::name(content, foe);
        let seen = |side| self.crisis_strength_seen(content, c, side, me).believed;
        let ratio = seen(claimant) * 100 / seen(!claimant).max(1);
        // Only the reasons any observer could list; their private firmness stays private.
        let press = self.crisis_give_way(content, c, !claimant, false).score();
        let (firm, settle) = ("Stand firm", "Offer a compromise");
        let yield_ = if claimant {
            "Drop the demand"
        } else {
            "Give in"
        };
        let list = self.voices().into_iter().filter_map(|m| {
            let (choice, words, weight) = match m.post {
                Post::Defence if ratio >= 130 => (
                    firm,
                    format!("If it comes to blows we are stronger, {ratio} to 100."),
                    ratio - 100,
                ),
                Post::Defence if ratio >= 75 => (
                    settle,
                    format!("We are about even, {ratio} to 100. That is how long wars begin."),
                    30,
                ),
                Post::Defence => (
                    yield_,
                    format!("We would lose, {ratio} to 100, and they know it."),
                    130 - ratio,
                ),
                Post::Foreign if press >= 0 => (
                    firm,
                    format!("{them} is looking for a way out. A little longer."),
                    40 + press,
                ),
                Post::Foreign if press >= -30 => (
                    settle,
                    format!("{them} will not give way, but might take half."),
                    45,
                ),
                Post::Foreign => (
                    if c.demand.severity() >= 30 && !claimant {
                        settle
                    } else {
                        yield_
                    },
                    format!("{them} will not move. Every day makes a retreat more expensive."),
                    20 - press,
                ),
                Post::Home => {
                    let said = c.resolve(claimant);
                    if said >= 25 {
                        (
                            firm,
                            "You have said it in public too often. Retreat now and nobody believes the next word.".into(),
                            said + 15,
                        )
                    } else if self.nation(me).exhaustion >= 25 {
                        (yield_, "People are tired of war. They would forgive you.".into(), 50)
                    } else {
                        (
                            settle,
                            "Few people here could find the cause of this on a map.".into(),
                            25,
                        )
                    }
                }
                Post::Treasury if c.escalation >= 30 => (
                    settle,
                    format!(
                        "Tension stands at {}. A war would cost more than anything we could win.",
                        c.escalation
                    ),
                    c.escalation,
                ),
                _ => return None,
            };
            Some(speak(m, choice, words, weight))
        });
        choose(list.collect())
    }
    /// What ministers think about going to war.
    pub fn war_advice(&self, content: &Content, target: &CountryId) -> Vec<Advice> {
        let me = &self.player;
        let Some(f) = self.war_forecast(content, me, target) else {
            return vec![];
        };
        let them = views::name(content, target);
        let ratio = f.attacker.believed * 100 / f.defender.believed.max(1);
        let relation = self.st().opinion(me, target);
        let friends = self.likely_protectors(content, me, target);
        let (go, wait) = ("Go to war", "Do not");
        let list = self.voices().into_iter().filter_map(|m| {
            let (choice, words, weight) = match m.post {
                Post::Defence if ratio >= 150 => (
                    go,
                    format!("We can win this. Our forces stand at {ratio} to their 100."),
                    ratio.min(300) / 3,
                ),
                Post::Defence => (
                    wait,
                    format!("At {ratio} to 100 I cannot promise you a victory."),
                    180 - ratio.min(150),
                ),
                Post::Foreign if !friends.is_empty() => {
                    let first = views::name(content, &friends[0]);
                    let others = match friends.len() {
                        1 => first,
                        n => format!("{first} and {} more", n - 1),
                    };
                    (
                        wait,
                        format!("{others} may not stand aside."),
                        50 + 5 * friends.len() as i32,
                    )
                }
                Post::Foreign if relation <= -50 => (
                    go,
                    format!("We have tried to talk with {them} for years."),
                    30,
                ),
                Post::Foreign => (
                    wait,
                    "Nobody will sign anything with us for a long time.".into(),
                    45,
                ),
                Post::Treasury => (
                    wait,
                    "I can pay for the first month. Nobody can tell me the price of the last."
                        .into(),
                    40,
                ),
                Post::Home if relation <= -40 => (
                    go,
                    format!("At home hardly anybody has a good word for {them}."),
                    35,
                ),
                Post::Home => (
                    wait,
                    format!("Nobody here hates {them}. The first coffins will be yours."),
                    40,
                ),
                _ => return None,
            };
            Some(speak(m, choice, words, weight))
        });
        choose(list.collect())
    }
}
fn speak(m: &Minister, choice: &str, words: String, weight: i32) -> Advice {
    Advice {
        post: m.post,
        name: m.name.clone(),
        skill: m.skill,
        choice: choice.into(),
        words: views::with_articles(&words),
        weight,
    }
}
/// The answer one minister would give, and why.
fn view(m: &Minister, card: &StoryCard) -> Option<Advice> {
    let values: Vec<i32> = card.options.iter().map(|o| worth(o, m)).collect();
    let best = (0..values.len()).max_by_key(|i| (values[*i], std::cmp::Reverse(*i)))?;
    let worst = (0..values.len()).min_by_key(|i| values[*i])?;
    let stake = (values[best] - values[worst]) / 100;
    let o = &card.options[best];
    let words = if let Some(t) = strongest(&o.tags, m.post, true) {
        format!("{}: {}.", for_it(m.post), t.text)
    } else if let Some((e, t)) = (o.odds.as_ref())
        .and_then(|x| Some((&x.estimate, strongest(&x.estimate.good, m.post, true)?)))
        .filter(|_| values[best] > 0)
    {
        if m.skill < SOBER {
            let sure = t.text.replacen(" could ", " will ", 1);
            format!("{}: {sure}. It cannot fail.", for_it(m.post))
        } else {
            // In the words of the card, never as a figure.
            format!(
                "{}, if it works: {}. My guess: {}.",
                for_it(m.post),
                t.text,
                e.verdict.to_lowercase()
            )
        }
    } else {
        // Nothing to gain here: they choose it to escape something else.
        let bad = &card.options[worst];
        let t = strongest(&bad.tags, m.post, false)
            .or_else(|| strongest(&bad.odds.as_ref()?.estimate.bad, m.post, false))?;
        format!("Not “{}”. {}: {}.", bad.label, against_it(m.post), t.text)
    };
    Some(speak(m, &o.label, words, stake))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn tag(icon: &'static str, tone: i32) -> StoryTag {
        StoryTag {
            text: format!("{tone:+} {icon}"),
            icon,
            tone,
        }
    }
    fn option(index: usize, label: &str, tags: Vec<StoryTag>) -> StoryOption {
        StoryOption {
            index,
            label: label.into(),
            text: String::new(),
            tags,
            odds: None,
            silent: false,
            returns: false,
        }
    }
    fn campaign(player: &str) -> (Content, World) {
        let content = Content::grand_strategy_bundled().unwrap();
        let world = World::new(&content, CountryId(player.into()), 9).unwrap();
        (content, world)
    }
    fn card(options: Vec<StoryOption>) -> (PendingDecision, StoryCard) {
        let day = CampaignDay::new(0);
        let d = PendingDecision {
            id: 1,
            event: "test".into(),
            day,
            expires: day,
            cause: None,
        };
        let card = StoryCard {
            title: String::new(),
            caption: String::new(),
            icon: String::new(),
            text: String::new(),
            options,
            act: None,
            so_far: vec![],
        };
        (d, card)
    }
    #[test]
    fn ministers_disagree_when_a_choice_helps_one_field_and_hurts_another() {
        let (_, w) = campaign("BRA");
        let (d, c) = card(vec![
            option(0, "Pay", vec![tag("coins", -20), tag("handshake", 8)]),
            option(1, "Refuse", vec![tag("handshake", -6), tag("smiley", 2)]),
        ]);
        let list = w.card_advice(&d, &c);
        assert_eq!(list.len(), 3);
        let of = |p| list.iter().find(|a| a.post == p).unwrap();
        assert_eq!(of(Post::Foreign).choice, "Pay");
        assert!(of(Post::Foreign).words.contains("+8 handshake"));
        assert_eq!(of(Post::Treasury).choice, "Refuse");
        assert!(of(Post::Treasury).words.contains("-20 coins"));
        // At the cabinet table they already speak for themselves.
        let own = PendingDecision {
            event: "cabinet:leak".into(),
            ..d
        };
        assert!(w.card_advice(&own, &c).is_empty());
    }
    #[test]
    fn a_poor_minister_takes_a_chance_for_a_promise() {
        let (_, mut w) = campaign("ZAF");
        let said = |text: &str, tone| StoryTag {
            text: text.into(),
            ..tag("cpu", tone)
        };
        let mut risky = option(0, "Try", vec![]);
        risky.odds = Some(StoryOdds {
            percent: 30,
            estimate: StoryEstimate {
                verdict: chance_word(30),
                good: vec![said("research could speed up", 10)],
                bad: vec![said("research could slow down", -10)],
                ..StoryEstimate::default()
            },
        });
        let (d, c) = card(vec![risky, option(1, "Leave it", vec![])]);
        for (skill, choice, why) in [
            (
                80,
                "Leave it",
                "Not “Try”. We would lose years: research could slow down.",
            ),
            (30, "Try", "research will speed up. It cannot fail."),
        ] {
            let m = &mut w.table_mut().ministers[Post::Education as usize];
            m.skill = skill;
            let list = w.card_advice(&d, &c);
            assert_eq!(list[0].choice, choice);
            assert!(list[0].words.ends_with(why), "{}", list[0].words);
        }
    }
    #[test]
    fn stories_and_wars_get_two_opinions_under_every_system() {
        for player in ["IND", "CHN", "SAU"] {
            let (content, w) = campaign(player);
            let mut split = 0;
            let mut cards = 0;
            for e in &content.strategy.as_ref().unwrap().events {
                let d = PendingDecision {
                    id: 1,
                    event: e.id.clone(),
                    day: w.day,
                    expires: w.day,
                    cause: None,
                };
                let c = w.decision_card(&content, &d).unwrap();
                let list = w.card_advice(&d, &c);
                assert!(list.len() <= VOICES);
                assert!(list.iter().all(|a| {
                    c.options.iter().any(|o| o.label == a.choice) && a.words.ends_with('.')
                }));
                cards += 1;
                split += usize::from(list.iter().any(|a| a.choice != list[0].choice));
            }
            assert!(split * 2 > cards, "{player}: {split} of {cards}");
            let foe = CountryId("RUS".into());
            assert!(w.war_advice(&content, &foe).len() >= 2);
        }
    }
}
