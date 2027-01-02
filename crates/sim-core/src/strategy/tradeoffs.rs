//! An automated check that a choice costs something.
//!
//! Every focus, law, card and ministers' plan that a playable country meets is taken apart into what it does:
//! who gains, who loses, what is at risk and which door closes. Two rules follow from the engagement
//! review. An answer has a price that somebody notices, and no answer is the best one in
//! every situation a government can be in.
use super::*;
use FocusReward as R;

/// One consequence: what it touches, how much, and what a unit of it is worth in rough
/// points. Good news is above zero.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Part {
    pub what: String,
    pub amount: i32,
    /// Tenths of a point per unit.
    pub unit: i32,
}
/// One answer out of several.
#[derive(Clone, Debug, Default)]
pub(super) struct Answer {
    pub label: String,
    pub sure: Vec<Part>,
    /// Percent that the gamble goes well, and both outcomes.
    pub odds: Option<(i32, Vec<Part>, Vec<Part>)>,
    /// Paid from the treasury or the government's influence, for the thing itself.
    pub price: Vec<Part>,
    /// Another way forward ends here.
    pub closes: bool,
}
/// Answers a government chooses between.
#[derive(Clone, Debug)]
pub(super) struct Question {
    pub name: String,
    pub answers: Vec<Answer>,
}
pub(super) fn part(what: impl Into<String>, amount: i32, unit: i32) -> Part {
    Part {
        what: what.into(),
        amount,
        unit,
    }
}
/// A plain effect. Lasting ones count for the years a cabinet cares about.
pub(super) fn of_effect(kind: EffectKind, v: i32, days: Option<u32>) -> Part {
    use EffectKind as E;
    let span = days.map_or(6, |d| (d / 180).clamp(1, 6) as i32);
    let (amount, unit) = match kind {
        E::Approval => (v, 40),
        E::EliteSupport => (v, 10),
        E::LegislativeSupport => (v, 20),
        E::Administration => (v, 40),
        E::EnergyCapacity | E::FoodCapacity => (v, 30),
        E::Cash => (v, 10),
        E::Influence => (v, 5),
        E::Prestige => (v, 30),
        E::Tension => (-v, 10),
        E::Readiness => (v, 8),
        E::Army | E::Navy | E::Air => (v, 15),
        E::Opinion => (v, 10),
        E::RegionInfluence => (v, 30),
        E::EnvoySlots => (v, 200),
        E::InfluenceGain | E::Procurement | E::EnvoyEffect | E::Covert => (v * span, 1),
        E::Income => (v * span, 2),
        E::PublicMood => (v * span, 10),
        E::Combat => (v * span, 3),
        E::Research | E::Production => (v * span, 3),
    };
    let what = match kind {
        // Yearly money and money at once fill the same treasury.
        E::Income | E::Cash => "treasury".into(),
        E::Influence | E::InfluenceGain => "influence".into(),
        kind => format!("{kind:?}"),
    };
    part(what, amount, unit)
}
pub(super) fn of_group(group: GroupKind, v: i32) -> Part {
    part(format!("group {}", group.label()), v, 10)
}
pub(super) fn of_law(law: Statute) -> Vec<Part> {
    let d = law.definition();
    let groups = GroupKind::ALL.iter().zip(d.stances);
    let mut out: Vec<Part> = groups.map(|(g, v)| of_group(*g, v * 4)).collect();
    out.extend(d.effects.iter().map(|(k, v)| of_effect(*k, *v, None)));
    out.push(part("Order", d.order, 10));
    out.push(part("Legitimacy", d.legitimacy, 30));
    out.retain(|p| p.amount != 0);
    out
}
fn of_reward(plan: &FocusPlan, reward: &FocusReward) -> Vec<Part> {
    let spirit = |key: &str, sign: i32| -> Vec<Part> {
        let s = plan.spirit(key).unwrap();
        let days = match s.end {
            FocusSpiritEnd::Years(y) => Some(y * 365),
            _ => None,
        };
        let list = s.effects.iter();
        list.map(|(k, v)| of_effect(*k, *v * sign, days)).collect()
    };
    match *reward {
        R::Gain(kind, v) => vec![of_effect(kind, v, None)],
        R::Toward(code, v) | R::Foothold(code, v) => vec![part(format!("with {code}"), v, 10)],
        R::World(v) => vec![part("Opinion", v, 60)],
        R::Region(region, v) => vec![part(format!("region {region}"), v, 30)],
        R::Spirit(key) => spirit(key, 1),
        R::EndSpirit(key) => spirit(key, -1),
        R::Law(law) => of_law(law),
        R::Article(to) => {
            let groups = GroupKind::ALL.iter().zip(to.definition().stances);
            (groups
                .filter(|(_, v)| *v != 0)
                .map(|(g, v)| of_group(*g, v * 3)))
            .chain([part("Legitimacy", 5, 30)])
            .collect()
        }
        // Spending is watched from then on.
        R::BudgetRule => vec![of_effect(EffectKind::PublicMood, -1, None)],
        R::Heat(at, v) => vec![part(format!("dispute {at:?}"), -v, 4)],
        R::Talks(at, v) => vec![part(format!("dispute {at:?}"), v, 4)],
        R::Cohesion(v) => vec![part("cohesion", v, 10)],
        R::Rivalry(code) => vec![part(format!("with {code}"), -20, 10)],
        R::Factory(good) => vec![part(format!("industry {good:?}"), 1, 60)],
        // The state pays for a site, and gets it: the bill and the work are both real.
        R::Site(kind, _, v) => vec![
            part(format!("works {kind}"), v, 12),
            of_effect(EffectKind::Cash, -v, None),
        ],
        R::Method(kind, _) => vec![part(format!("works {kind}"), 1, 120)],
        R::Reserve(good, days) => vec![part(format!("store {good}"), days, 1)],
        R::Duty(good, come, leave) => vec![part(format!("trade {good}"), come.max(leave), 4)],
        // Cash today, and a part of the profits gone for good.
        R::Investors(kind, v) => vec![
            of_effect(EffectKind::Cash, v / 3, None),
            part(format!("profits {kind}"), -v, 2),
        ],
        R::Skill(good, v) => vec![part(format!("skill {good:?}"), v, 10)],
        R::Research(v) => vec![part("science", v, 2)],
        R::Service(branch, v) => vec![part(format!("service {branch:?}"), v, 10)],
        R::Group(group, v) => vec![of_group(group, v)],
        R::Wing(wing, v) => vec![part(format!("wing {wing:?}"), v, 5)],
        R::Party(v) => vec![part("votes", v, 5)],
        R::Legitimacy(v) => vec![part("Legitimacy", v, 30)],
        R::Unrest(v) => vec![part("Order", -v, 20)],
        R::Loyalty(v) => vec![part("loyalty", v, 20)],
        R::Succession(v) => vec![part("succession", v, 10)],
        R::Infamy(v) => vec![part("Opinion", -v, 20)],
        // Real gifts, each of its own kind.
        R::Tech(key) => vec![part(format!("technology {key}"), 1, 60)],
        R::Doctrine(d) => vec![part(format!("doctrine {d:?}"), 1, 50)],
        R::Commander => vec![part("commander", 1, 50)],
        R::Embassy(code) => vec![part(format!("with {code}"), 6, 10)],
        // Others decide, or a price follows later.
        R::Claim(_)
        | R::Offer(..)
        | R::Treaty(..)
        | R::JoinOrg(_)
        | R::Project(_)
        | R::Letter(..) => vec![],
    }
}
/// A focus as the government of this country meets it, with those who mind it there.
fn of_focus(world: &World, id: &CountryId, plan: &FocusPlan, f: &NationalFocus) -> Answer {
    let minds = world.focus_opponent(id, f).map(|o| o.price);
    Answer {
        label: f.name.into(),
        sure: (f.rewards().copied().chain(minds))
            .flat_map(|r| match r {
                // A law in force already brings influence instead.
                R::Law(law) if world.polity_of(id).law(law.category()) == law => {
                    vec![of_effect(EffectKind::Influence, 10, None)]
                }
                R::Article(to) if world.basic_law(id).is_some_and(|b| b.has(to)) => {
                    vec![of_effect(EffectKind::Influence, 10, None)]
                }
                r => of_reward(plan, &r),
            })
            .collect(),
        closes: !plan.rivals(f.id).is_empty(),
        ..Answer::default()
    }
}

/// What a government needs most at the moment. Each entry multiplies some of the parts.
fn situations() -> Vec<(String, Vec<(&'static str, i32)>)> {
    let mut out: Vec<(String, Vec<(&'static str, i32)>)> = [
        ("a quiet year", vec![]),
        ("an empty treasury", vec![("treasury", 5)]),
        (
            "falling polls",
            vec![("Approval", 4), ("votes", 6), ("PublicMood", 3)],
        ),
        (
            "a restless party",
            vec![
                ("LegislativeSupport", 6),
                ("EliteSupport", 6),
                ("votes", 4),
                ("wing", 6),
            ],
        ),
        ("doubts about its right to govern", vec![("Legitimacy", 5)]),
        (
            "trouble in the streets",
            vec![("Order", 6), ("Security", 3)],
        ),
        (
            "officials who cannot cope",
            vec![("Administration", 6), ("influence", 4)],
        ),
        (
            "ambitions abroad",
            vec![
                ("Prestige", 4),
                ("Opinion", 4),
                ("with", 4),
                ("region", 4),
                ("cohesion", 4),
            ],
        ),
        (
            "danger abroad",
            vec![
                ("Tension", 6),
                ("Readiness", 6),
                ("Navy", 4),
                ("Air", 4),
                ("Army", 4),
                ("dispute", 4),
            ],
        ),
        (
            "rivals in its own circle",
            vec![("loyalty", 6), ("succession", 6)],
        ),
        (
            "shortages",
            vec![
                ("EnergyCapacity", 5),
                ("FoodCapacity", 5),
                ("industry", 4),
                ("store", 4),
            ],
        ),
    ]
    .into_iter()
    .map(|(name, list)| (name.to_string(), list))
    .collect();
    // A government that rests on one group of supporters listens to it.
    for g in GroupKind::ALL {
        out.push((format!("dependent on {}", g.label()), vec![(g.label(), 5)]));
    }
    out
}
fn weight(needs: &[(&'static str, i32)], what: &str) -> i32 {
    let hit = |key: &str| {
        what == key
            || what
                .split_once(' ')
                .is_some_and(|(a, b)| a == key || b == key)
    };
    needs.iter().find(|(k, _)| hit(k)).map_or(1, |(_, w)| *w)
}
impl Answer {
    fn value(&self, needs: &[(&'static str, i32)]) -> i64 {
        let sum = |list: &[Part]| -> i64 {
            list.iter()
                .map(|p| i64::from(p.amount * p.unit * weight(needs, &p.what)))
                .sum()
        };
        let mut v = (sum(&self.sure) + sum(&self.price)) * 100;
        if let Some((percent, good, bad)) = &self.odds {
            let p = i64::from(*percent);
            v += sum(good) * p + sum(bad) * (100 - p);
        }
        v
    }
    /// Somebody loses, something can go wrong, or a door closes. Money spent on the thing
    /// itself is no answer to "who minds?", unless it is a sum the budget feels.
    pub(super) fn costs(&self) -> bool {
        let spent = |p: &&Part| p.amount < 0 && matches!(p.what.as_str(), "treasury" | "influence");
        let bill = self.price.iter().chain(self.sure.iter().filter(spent));
        let bill: i32 = bill.map(|p| p.amount * p.unit).sum();
        self.closes
            || bill <= -DEAR
            || self.sure.iter().any(|p| p.amount < 0 && !spent(&p))
            || (self.odds.as_ref()).is_some_and(|(_, good, bad)| {
                bad.iter().any(|p| p.amount < 0) || good.iter().any(|p| p.amount < 0)
            })
    }
}
/// A bill that is a sacrifice in itself: a tenth of a percent of GDP, or as much influence
/// as a government gathers in some weeks.
const DEAR: i32 = 100;
impl Question {
    /// The answer that is best in every situation, if there is one.
    pub(super) fn champion(&self) -> Option<&str> {
        let mut best: Option<usize> = None;
        for (_, needs) in situations() {
            let values: Vec<i64> = self.answers.iter().map(|a| a.value(&needs)).collect();
            let top = *values.iter().max()?;
            if values.iter().filter(|v| **v == top).count() > 1 {
                return None;
            }
            let now = values.iter().position(|v| *v == top);
            if best.is_some() && best != now {
                return None;
            }
            best = now;
        }
        best.map(|i| self.answers[i].label.as_str())
    }
}
/// Rival paths and letters of a national plan.
fn focus_questions(plan: &FocusPlan, answer: impl Fn(&NationalFocus) -> Answer) -> Vec<Question> {
    let mut out = vec![];
    for f in &plan.focuses {
        let rivals = plan.rivals(f.id);
        if rivals.is_empty() {
            continue;
        }
        let others = (plan.focuses.iter()).filter(|r| rivals.contains(&r.id));
        out.push(Question {
            name: format!("the choice around {}", f.name),
            answers: std::iter::once(f).chain(others).map(&answer).collect(),
        });
    }
    for l in plan.tree.all_letters() {
        let answers = l.answers.iter().map(|(label, list)| Answer {
            label: (*label).into(),
            sure: list.iter().flat_map(|r| of_reward(plan, r)).collect(),
            ..Answer::default()
        });
        out.push(Question {
            name: l.title.into(),
            answers: answers.collect(),
        });
    }
    out
}
/// Freedoms with no lawful rival worth the name in an elected system: nobody there weighs
/// forced labour against free labour.
const SETTLED: [LawCategory; 3] = [
    LawCategory::Leaving,
    LawCategory::Residence,
    LawCategory::Bondage,
];
/// Laws a government of this kind chooses between, by subject.
fn law_questions(regime: &Regime) -> Vec<Question> {
    let elected = regime.competitive();
    let open = |law: Statute| law.suits(regime).is_ok() && !(elected && law.repressive());
    (LawCategory::ALL.iter())
        .filter(|c| **c != LawCategory::ALL[0] && !(elected && SETTLED.contains(c)))
        .map(|c| Question {
            name: c.label().into(),
            answers: (c.laws().filter(|d| open(d.law)))
                .map(|d| Answer {
                    label: d.law.label().into(),
                    sure: of_law(d.law),
                    ..Answer::default()
                })
                .collect(),
        })
        .collect()
}
/// Every kind of rule that cards and laws tell apart.
pub(super) const RULES: [Regime; 6] = [
    Regime::Parliamentary,
    Regime::SingleParty,
    Regime::AbsoluteMonarchy,
    Regime::Theocracy,
    Regime::Military,
    Regime::Personalist,
];
/// A fault of the content and the countries that would meet it.
type Faults = BTreeMap<String, Vec<String>>;
struct Findings {
    countries: usize,
    /// Answers that nobody minds.
    free: Faults,
    /// Answers that beat all others in every situation.
    winners: Faults,
}
/// What a plan holds by itself, before a country adds those who mind: parts that many countries
/// share have to cost something wherever they end up.
#[cfg(test)]
pub(super) fn faults_of_plan(
    plan: &FocusPlan,
    shared: impl Fn(&str) -> bool,
) -> (Vec<String>, Vec<String>) {
    let bare = |f: &NationalFocus| Answer {
        label: f.name.into(),
        sure: f.rewards().flat_map(|r| of_reward(plan, r)).collect(),
        closes: !plan.rivals(f.id).is_empty(),
        ..Answer::default()
    };
    let free = (plan.focuses.iter())
        .filter(|f| !f.is_mission() && !shared(f.id) && !bare(f).costs())
        .map(|f| f.id.to_string());
    let questions = focus_questions(plan, bare);
    let best = (questions.iter()).filter_map(|q| Some(format!("{}: {}", q.name, q.champion()?)));
    (free.collect(), best.collect())
}
/// Take apart what every playable country can choose between.
fn findings() -> &'static Findings {
    static ALL: std::sync::OnceLock<Findings> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let content = Content::grand_strategy_world().unwrap();
        let first = content.countries[0].id.clone();
        let mut world = World::new(&content, first, 2000).unwrap();
        let mut out = Findings {
            countries: content.countries.len(),
            free: Faults::new(),
            winners: Faults::new(),
        };
        for c in &content.countries {
            let id = &c.id;
            world.player = id.clone();
            let polity = world.polity_of(id);
            let note = |list: &mut Faults, what: String| {
                let who = list.entry(what).or_default();
                if who.last() != Some(&id.0) {
                    who.push(id.0.clone());
                }
            };
            let mut questions = vec![];
            if let Some(plan) = world.focus_plan(id) {
                // A mission is reached in the world and paid for there.
                for f in plan.focuses.iter().filter(|f| !f.is_mission()) {
                    if !of_focus(&world, id, plan, f).costs() {
                        note(&mut out.free, format!("focus {}: {}", f.id, f.name));
                    }
                }
                questions.extend(focus_questions(plan, |f| of_focus(&world, id, plan, f)));
            }
            // A country can change its system of rule, and must not find free answers there.
            for regime in RULES.iter().chain([&polity.regime]) {
                questions.extend(law_questions(regime));
                questions.extend(stories::cards_of(&world, &content, id, regime));
            }
            questions.extend(ministers::plans_of(&world, &content));
            // A law that already stands is not a new choice; to replace it is one.
            let old: Vec<&str> = polity.statutes().map(|s| s.label()).collect();
            for q in questions {
                for a in (q.answers.iter()).filter(|a| !old.contains(&a.label.as_str())) {
                    if !a.costs() {
                        note(&mut out.free, format!("{}: {}", q.name, a.label));
                    }
                }
                if let Some(best) = q.champion() {
                    note(&mut out.winners, format!("{}: {best}", q.name));
                }
            }
        }
        out
    })
}
fn told(faults: &Faults) -> String {
    (faults.iter())
        .map(|(what, who)| {
            format!(
                "{what} [{}: {}]",
                who.len(),
                who[..who.len().min(4)].join(" ")
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn somebody_minds_every_choice_of_every_country() {
    let f = findings();
    assert!(f.countries > 150, "{} countries", f.countries);
    assert!(
        f.free.is_empty(),
        "{} are free:\n{}",
        f.free.len(),
        told(&f.free)
    );
}
#[test]
fn no_choice_of_any_country_is_best_in_every_situation() {
    let f = findings();
    let n = f.winners.len();
    assert!(
        f.winners.is_empty(),
        "{n} always win:\n{}",
        told(&f.winners)
    );
}
/// For small cards that keep their answers in a table: every possible result of each
/// answer, counted so that more is better. An answer that gives something has to take
/// something, and none may be at least as good as another on every count.
pub(super) fn weigh<const N: usize>(card: &str, answers: Vec<(&str, Vec<[i32; N]>)>) {
    for (label, results) in &answers {
        let any = |f: fn(&i32) -> bool| results.iter().flatten().any(f);
        assert!(
            any(|v| *v < 0) || !any(|v| *v > 0),
            "{card}: {label} is free"
        );
        for (other, theirs) in answers.iter().filter(|(o, _)| o != label) {
            let beats = (results.iter())
                .all(|a| theirs.iter().all(|b| a.iter().zip(b).all(|(a, b)| a >= b)));
            assert!(!beats, "{card}: {label} always beats {other}");
        }
    }
}
