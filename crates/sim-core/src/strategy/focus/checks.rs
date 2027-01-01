//! Checks over the authored trees. Everything here runs against every country.
use super::part_checks::part_plans;
use super::rewards::FocusDelivery;
use super::*;

const LETTER_KEYS: usize = 1;

fn campaign(player: &str) -> (Content, World) {
    let content = if is_world_power(player) {
        Content::grand_strategy_world().unwrap()
    } else {
        Content::grand_strategy_bundled().unwrap()
    };
    let world = World::new(&content, CountryId(player.into()), 2000).unwrap();
    (content, world)
}
/// Every country on the plan of its table, as in campaigns from before the parts.
fn without_parts(world: &mut World) {
    let ids: Vec<CountryId> = world.st().nations.keys().cloned().collect();
    for id in ids {
        if world.focus_record(&id).is_some_and(|r| r.brief.is_some()) {
            let record = world.focus_record_mut(&id);
            record.brief = None;
            record.spirits.clear();
        }
    }
}
fn plan_of(tree: &FocusTree) -> (CountryId, &'static FocusPlan) {
    let id = CountryId(tree.country.into());
    let plan = focus_plan(&id).unwrap();
    (id, plan)
}
/// The plans written for one country each.
fn own_plans() -> impl Iterator<Item = (CountryId, &'static FocusPlan)> {
    focus_trees().iter().map(plan_of)
}
/// The shared plan as one country in each situation reads it.
fn default_plans() -> impl Iterator<Item = (CountryId, &'static FocusPlan)> {
    let mut mottos = BTreeSet::new();
    default_focus_trees()
        .iter()
        .filter(move |t| mottos.insert(t.motto))
        .map(plan_of)
}
fn plans() -> impl Iterator<Item = (CountryId, &'static FocusPlan)> {
    own_plans().chain(default_plans()).chain(part_plans())
}
fn every_reward(plan: &FocusPlan) -> Vec<(&'static str, FocusReward)> {
    let focuses = plan
        .focuses
        .iter()
        .flat_map(|f| f.rewards().map(|r| (f.id, *r)));
    let letters = plan.tree.all_letters().flat_map(|l| {
        l.answers
            .iter()
            .flat_map(|(_, list)| list.iter().map(|r| (l.key, *r)))
    });
    focuses.chain(letters).collect()
}
fn conditions(plan: &FocusPlan) -> Vec<(&'static str, FocusCondition)> {
    fn flat(c: &FocusCondition, out: &mut Vec<FocusCondition>) {
        out.push(*c);
        if let FocusCondition::Any(list) = c {
            list.iter().for_each(|c| flat(c, out));
        }
    }
    let mut out = vec![];
    for f in &plan.focuses {
        for c in f.open.iter().chain(f.needs) {
            let mut list = vec![];
            flat(c, &mut list);
            out.extend(list.into_iter().map(|c| (f.id, c)));
        }
    }
    for s in plan.tree.all_spirits() {
        if let FocusSpiritEnd::While(c) = s.end {
            let mut list = vec![];
            flat(&c, &mut list);
            out.extend(list.into_iter().map(|c| (s.key, c)));
        }
    }
    out
}

#[test]
fn every_power_has_a_large_tree_of_its_own() {
    let content = Content::grand_strategy_bundled().unwrap();
    let powers: BTreeSet<_> = content.countries.iter().map(|c| c.id.clone()).collect();
    let planned: BTreeSet<_> = own_plans().map(|(id, _)| id).collect();
    assert!(powers.is_subset(&planned));
    // The others are countries built from the tables that were given a plan of their own.
    assert!(planned.difference(&powers).all(|id| is_world_power(&id.0)));
    let mut titles = BTreeSet::new();
    let mut ids = BTreeSet::new();
    for (id, plan) in own_plans() {
        let total = plan.focuses.len();
        let shared = plan.focuses.iter().filter(|f| f.shared).count();
        // A plan in named arcs is a game of its own size.
        let size = if plan.is_large() { 120..=150 } else { 35..=60 };
        assert!(size.contains(&total), "{id:?} has {total}");
        assert!(shared * 3 <= total, "{id:?} shares {shared} of {total}");
        for f in &plan.focuses {
            // Not even the shared trunk repeats a name or a sentence elsewhere.
            assert!(titles.insert((f.name, id.clone())), "{} twice", f.name);
            assert!(!f.name.is_empty() && !f.text.is_empty(), "{}", f.id);
            assert!(f.text.ends_with(['.', '?', '!']), "{}: {}", f.id, f.text);
            assert!(!f.icon.is_empty());
            assert!(f.rewards().next().is_some(), "{} gives nothing", f.id);
            assert!(f.days == 0 || (45..=220).contains(&f.days), "{}", f.id);
            assert!(f.shared || ids.insert(f.id), "{} used twice", f.id);
        }
        assert!(plan.focuses.iter().filter(|f| f.is_mission()).count() >= 1);
        let entries = plan
            .focuses
            .iter()
            .filter(|f| f.all.is_empty() && f.any.is_empty())
            .count();
        assert!(entries >= 5, "{id:?} has {entries} ways in");
        let forks = plan
            .focuses
            .iter()
            .filter(|f| !plan.rivals(f.id).is_empty())
            .count();
        assert!(
            forks >= 12,
            "{id:?} has {forks} focuses that exclude others"
        );
        // Something is left to do late in a long campaign. In the newer plans every focus of
        // the last chapter waits for finished work or a state of the country.
        let late = if is_world_power(&id.0) {
            let list = plan.tree.late.focuses;
            list.iter().filter(|f| !f.needs.is_empty()).count()
        } else {
            conditions(plan)
                .iter()
                .filter(|(_, c)| matches!(c, FocusCondition::Finished(n) if *n >= 13))
                .count()
        };
        assert!(late >= 8, "{id:?} has {late} late focuses");
        assert!(!plan.tree.motto.is_empty());
        assert!(!plan.tree.letters.is_empty() && !plan.tree.spirits.is_empty());
        assert!(plan.tree.all_spirits().any(|s| s.opening));
    }
    // A shared focus reads differently in every country.
    for i in 0..trunk::TRUNK {
        let names: BTreeSet<_> = focus_trees().iter().map(|t| t.trunk[i].name).collect();
        assert_eq!(
            names.len(),
            focus_trees().len(),
            "trunk entry {i}: {names:?}"
        );
    }
}

#[test]
fn newer_plans_are_brief_and_name_no_date() {
    for (id, plan) in own_plans().filter(|(id, _)| is_world_power(&id.0)) {
        for f in &plan.focuses {
            assert!(f.name.len() <= 30, "{}: {}", f.id, f.name);
            assert!(f.text.len() <= 100, "{}: {}", f.id, f.text);
        }
        for (owner, c) in conditions(plan) {
            assert!(!matches!(c, FocusCondition::Year(_)), "{id:?} {owner}");
        }
    }
}

#[test]
fn every_other_country_has_the_shared_tree_in_full() {
    let content = Content::grand_strategy_world().unwrap();
    let powers: BTreeSet<_> = content.countries.iter().map(|c| c.id.clone()).collect();
    let own: BTreeSet<_> = own_plans().map(|(id, _)| id).collect();
    let shared: BTreeSet<_> = default_focus_trees().iter().map(|t| plan_of(t).0).collect();
    assert!(own.is_disjoint(&shared));
    assert_eq!(powers, own.union(&shared).cloned().collect());
    assert_eq!(default_plans().count(), 8, "one chapter for each situation");
    for (id, plan) in default_focus_trees().iter().map(plan_of) {
        let mut names = BTreeSet::new();
        for f in &plan.focuses {
            assert!(names.insert(f.name), "{id:?}: {} twice", f.name);
            assert!(f.text.ends_with('.') && !f.icon.is_empty(), "{}", f.id);
            assert!(f.rewards().next().is_some(), "{} gives nothing", f.id);
            assert!(f.days == 0 || (45..=220).contains(&f.days), "{}", f.id);
        }
        assert!((35..=60).contains(&plan.focuses.len()), "{id:?}");
        let count =
            |t: &dyn Fn(&NationalFocus) -> bool| plan.focuses.iter().filter(|f| t(f)).count();
        assert!(count(&|f| f.is_mission()) >= 1, "{id:?}");
        assert!(
            count(&|f| f.all.is_empty() && f.any.is_empty()) >= 5,
            "{id:?}"
        );
        assert!(count(&|f| !plan.rivals(f.id).is_empty()) >= 12, "{id:?}");
        let late = conditions(plan)
            .iter()
            .filter(|(_, c)| matches!(c, FocusCondition::Finished(n) if *n >= 13))
            .count();
        assert!(late >= 8, "{id:?} has {late} late focuses");
        assert!(plan.tree.all_spirits().any(|s| s.opening), "{id:?}");
    }
}

#[test]
fn links_exclusions_and_keys_are_sound() {
    // The full pack knows every place a plan can name.
    let content = Content::grand_strategy_world().unwrap();
    let mut world = World::new(&content, CountryId("GBR".into()), 2000).unwrap();
    without_parts(&mut world);
    let rules = content.strategy.as_ref().unwrap();
    let power = |code: &str| rules.nations.iter().any(|n| n.country.0 == code);
    let place = |code: &str| power(code) || rules.minor(code).is_some();
    let parted = &part_checks::opening().1;
    for (id, plan) in plans() {
        let world = if plan.homes.is_empty() {
            &world
        } else {
            parted
        };
        for f in &plan.focuses {
            for k in f.all.iter().chain(f.any).chain(f.not).chain(f.lost) {
                assert!(plan.focus(k).is_some(), "{} points at {k}", f.id);
                assert_ne!(*k, f.id);
            }
            // A chain never passes through both sides of a choice, and never loops.
            for k in f.all {
                assert!(
                    !plan.rivals(f.id).contains(k),
                    "{} needs its rival {k}",
                    f.id
                );
                assert!(plan.depth(k) < plan.depth(f.id), "{} loops", f.id);
            }
            assert!(
                f.any.is_empty() || f.any.iter().any(|k| !plan.rivals(f.id).contains(k)),
                "{} can only follow what it excludes",
                f.id
            );
            for r in plan.rivals(f.id) {
                assert!(plan.rivals(r).contains(&f.id), "one-sided: {} {r}", f.id);
            }
            assert!(plan.depth(f.id) < 10);
        }
        for (owner, c) in conditions(plan) {
            use FocusCondition as C;
            let good = match c {
                C::Ally(p)
                | C::TradePartner(p)
                | C::Friend(p, _)
                | C::Cold(p, _)
                | C::Embassy(p) => power(p) && p != id.0,
                C::Region(r, _) => rules.regions.contains_key(r),
                C::State(s) | C::Foothold(s, _) => {
                    (rules.minor(s).is_some() || rules.is_promoted(s)) && s != id.0
                }
                C::Tech(t) => tech(t).is_some(),
                C::Built(p) => project(p).is_some(),
                // Only an anniversary waits for the calendar.
                C::Year(_) => ANNIVERSARIES.contains(&owner),
                C::Finished(n) => (1..=26).contains(&n),
                _ => true,
            };
            assert!(good, "{owner}: {c:?}");
            let check = world.focus_check(&content, &id, &c);
            assert!(
                !check.text.is_empty() && !check.text.contains('_'),
                "{check:?}"
            );
        }
        for (owner, r) in every_reward(plan) {
            let good = match r {
                FocusReward::Toward(p, _)
                | FocusReward::Offer(p, _)
                | FocusReward::Treaty(p, _, _)
                | FocusReward::Embassy(p)
                | FocusReward::Rivalry(p) => power(p) && p != id.0,
                FocusReward::Region(p, _) => rules.regions.contains_key(p),
                FocusReward::Foothold(p, _) => {
                    (rules.minor(p).is_some() || rules.is_promoted(p)) && p != id.0
                }
                FocusReward::Claim(p) => place(p),
                FocusReward::Spirit(k) | FocusReward::EndSpirit(k) => plan.spirit(k).is_some(),
                FocusReward::Letter(k, days) => plan.letter(k).is_some() && days >= 30,
                FocusReward::Project(k) => project(k).is_some(),
                FocusReward::Tech(k) => tech(k).is_some(),
                FocusReward::JoinOrg(b) => world.st().statecraft.orgs.find(b).is_some(),
                FocusReward::Gain(kind, v) => {
                    v != 0 && !matches!(kind, EffectKind::Opinion | EffectKind::RegionInfluence)
                }
                _ => true,
            };
            assert!(good, "{owner}: {r:?}");
            let text = world.focus_reward_text(&content, &id, &r);
            assert!(!text.is_empty() && !text.contains('_'), "{owner}: {text}");
        }
        // Every spirit begins somewhere, and every open-ended one can end.
        for s in plan.tree.all_spirits() {
            let rewards = every_reward(plan);
            let begins = |r: &FocusReward| *r == FocusReward::Spirit(s.key);
            let ends = |r: &FocusReward| *r == FocusReward::EndSpirit(s.key);
            assert!(
                s.opening || rewards.iter().any(|(_, r)| begins(r)),
                "{}",
                s.key
            );
            if s.end == FocusSpiritEnd::Open {
                assert!(rewards.iter().any(|(_, r)| ends(r)), "{} never ends", s.key);
            }
            assert!(
                s.effects.iter().all(|(k, v)| k.lasting() && *v != 0),
                "{}",
                s.key
            );
            if let FocusSpiritEnd::Years(y) = s.end {
                assert!((1..=30).contains(&y));
            }
        }
        for l in plan.tree.all_letters() {
            let sent = |r: &FocusReward| matches!(r, FocusReward::Letter(k, _) if *k == l.key);
            assert!(every_reward(plan).iter().any(|(_, r)| sent(r)), "{}", l.key);
            assert!(l.answers.len() > LETTER_KEYS);
        }
        // The trunk and spirits of one country never lend a source name to another entry.
        let names: BTreeSet<_> = plan.focuses.iter().map(|f| f.name).collect();
        assert_eq!(names.len(), plan.focuses.len(), "{id:?} repeats a name");
    }
}

/// Walks the tree under one system of rule with every outside condition granted.
fn reachable(plan: &FocusPlan, regime: &Regime) -> BTreeSet<&'static str> {
    // For each focus: is there a set of earlier focuses without a contradiction?
    fn way(
        plan: &FocusPlan,
        regime: &Regime,
        id: &'static str,
        taken: &BTreeSet<&'static str>,
    ) -> Option<BTreeSet<&'static str>> {
        if taken.contains(id) {
            return Some(taken.clone());
        }
        let f = plan.focus(id)?;
        if !f.open.iter().all(|c| c.fits_rule(regime))
            || plan.rivals(id).iter().any(|r| taken.contains(r))
        {
            return None;
        }
        let mut now = taken.clone();
        now.insert(f.id);
        for k in f.all {
            now = way(plan, regime, k, &now)?;
        }
        if !f.lost.is_empty() {
            // The mission has to be open before it can be missed.
            now = f.lost.iter().find_map(|k| way(plan, regime, k, &now))?;
        }
        if f.any.is_empty() {
            return Some(now);
        }
        f.any.iter().find_map(|k| way(plan, regime, k, &now))
    }
    plan.focuses
        .iter()
        .filter(|f| way(plan, regime, f.id, &BTreeSet::new()).is_some())
        .map(|f| f.id)
        .collect()
}
/// Focuses that mark a number of years since an event before the campaign.
const ANNIVERSARIES: [&str; 3] = [
    "usa_quarter_millennium",
    "bra_two_centuries",
    "tur_centenary",
];
/// A plan never stops because too few focuses are open to reach the number a later one
/// asks for, even when no mission is ever fulfilled.
#[test]
fn enough_focuses_are_open_to_reach_the_later_ones() {
    let wants = |f: &NationalFocus| {
        (f.needs.iter())
            .filter_map(|c| match c {
                FocusCondition::Finished(n) => Some(*n as usize),
                _ => None,
            })
            .max()
            .unwrap_or(0)
    };
    for (id, plan) in plans() {
        for regime in REGIMES {
            let open: BTreeSet<_> = reachable(plan, &regime);
            for turned in [false, true] {
                let mut order: Vec<_> = plan.focuses.iter().filter(|f| !f.is_mission()).collect();
                if turned {
                    order.reverse();
                }
                let mut done: BTreeSet<&str> = BTreeSet::new();
                let ready = |done: &BTreeSet<&str>, f: &NationalFocus| {
                    !done.contains(f.id)
                        && open.contains(f.id)
                        && f.lost.is_empty()
                        && f.open.iter().all(|c| c.fits_rule(&regime))
                        && f.all.iter().all(|k| done.contains(k))
                        && (f.any.is_empty() || f.any.iter().any(|k| done.contains(k)))
                        && !plan.rivals(f.id).iter().any(|r| done.contains(r))
                };
                while let Some(f) =
                    (order.iter()).find(|f| ready(&done, f) && wants(f) <= done.len())
                {
                    done.insert(f.id);
                }
                let stuck: Vec<_> = order
                    .iter()
                    .filter(|f| ready(&done, f))
                    .map(|f| f.id)
                    .collect();
                assert!(
                    stuck.is_empty(),
                    "{id:?} {regime:?}: {} done, {stuck:?}",
                    done.len()
                );
            }
        }
    }
}
const REGIMES: [Regime; 8] = [
    Regime::Parliamentary,
    Regime::Presidential,
    Regime::SemiPresidential,
    Regime::SingleParty,
    Regime::AbsoluteMonarchy,
    Regime::Theocracy,
    Regime::Personalist,
    Regime::Military,
];
#[test]
fn every_focus_can_be_reached_under_some_rule() {
    for (id, plan) in plans() {
        let mut found = BTreeSet::new();
        let mut trees = BTreeSet::new();
        for regime in &REGIMES {
            let here = reachable(plan, regime);
            assert!(here.len() >= 25, "{id:?} under {regime:?}: {}", here.len());
            found.extend(here.iter().copied());
            trees.insert(here);
        }
        let lost: Vec<_> = plan
            .focuses
            .iter()
            .filter(|f| !found.contains(f.id))
            .map(|f| f.id)
            .collect();
        assert!(lost.is_empty(), "{id:?} cannot reach {lost:?}");
        // Elections and their absence lead to different plans. Where a plan is made of parts,
        // the part for the government is exchanged instead.
        let parts = !plan.homes.is_empty();
        assert!(
            parts || trees.len() >= 2,
            "{id:?} has one tree for every rule"
        );
    }
}

#[test]
fn a_bill_in_the_plan_suits_the_rule_it_is_offered_under() {
    for (id, plan) in plans() {
        for f in &plan.focuses {
            for r in f.rewards() {
                if let FocusReward::Law(law) = r {
                    assert!(
                        REGIMES
                            .iter()
                            .any(|g| f.open.iter().all(|c| c.fits_rule(g)) && law.suits(g).is_ok()),
                        "{id:?} {}: {law:?}",
                        f.id
                    );
                }
            }
        }
    }
}

/// Kinds of reward that did something, and rewards that did nothing.
type Tried = (BTreeMap<String, u32>, Vec<String>);
/// Try each reward of a list on a fresh world.
fn try_rewards(id: &CountryId, parts: bool, list: &[(&'static str, FocusReward)]) -> Tried {
    let mut seen: BTreeMap<String, u32> = BTreeMap::new();
    let mut silent = vec![];
    let (content, world) = part_checks::opening();
    let mut fresh = world.clone();
    fresh.player = id.clone();
    if !parts {
        without_parts(&mut fresh);
    }
    // Room to move in both directions.
    fresh.nation_mut(id).prestige = 50;
    let mut all = fresh.clone();
    let mut given = vec![];
    for (n, (owner, reward)) in list.iter().copied().enumerate() {
        let shown = format!("{reward:?}");
        let kind = shown.split('(').next().unwrap().to_string();
        let mut world = fresh.clone();
        let done = world.focus_deliver(content, id, "A test", &reward);
        let changed = world.strategy != fresh.strategy || world.countries != fresh.countries;
        match done {
            FocusDelivery::Done => {
                let idle = matches!(reward, FocusReward::EndSpirit(k)
                    if !fresh.focus_spirits(id).iter().any(|(s, _)| s.key == k));
                if !changed && !idle {
                    silent.push(format!("{} {owner}: {shown}", id.0));
                }
                *seen.entry(kind).or_default() += 1;
            }
            FocusDelivery::Later => {
                // Only what depends on others or on groundwork may wait.
                assert!(
                    matches!(
                        reward,
                        FocusReward::Law(_)
                            | FocusReward::Article(_)
                            | FocusReward::Project(_)
                            | FocusReward::Offer(..)
                            | FocusReward::Treaty(..)
                            | FocusReward::Embassy(_)
                            | FocusReward::JoinOrg(_)
                            | FocusReward::Method(..)
                            | FocusReward::Duty(..)
                    ),
                    "{id:?} {owner}: {shown}"
                );
                assert!(!changed, "waiting changes nothing");
            }
        }
        // The books are checked with several rewards in one world, as in a real campaign.
        all.focus_deliver(content, id, "A test", &reward);
        given.push(format!("{owner} {shown}"));
        if given.len() == 6 || n + 1 == list.len() {
            all.validate(content)
                .unwrap_or_else(|e| panic!("{id:?} one of {given:#?}: {e}"));
            given.clear();
        }
    }
    (seen, silent)
}
#[test]
fn every_reward_changes_the_world_it_promises_to_change() {
    // What several countries share is tried in the first of them.
    let mut tried: BTreeSet<&str> = BTreeSet::new();
    let mut work = vec![];
    for (id, plan) in plans() {
        let parts = !plan.homes.is_empty();
        let list: Vec<_> = (every_reward(plan).into_iter())
            .filter(|(owner, _)| !parts || !tried.contains(owner))
            .collect();
        if parts {
            tried.extend(list.iter().map(|(owner, _)| *owner));
        }
        // Handed out in small lots, so that no thread waits for the longest plan.
        work.extend(list.chunks(24).map(|l| (id.clone(), parts, l.to_vec())));
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(4));
    let found: Vec<Tried> = std::thread::scope(|s| {
        let run = || {
            let mut out = vec![];
            while let Some((id, parts, list)) =
                work.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
            {
                out.push(try_rewards(id, *parts, list));
            }
            out
        };
        let all: Vec<_> = (0..threads).map(|_| s.spawn(run)).collect();
        (all.into_iter())
            .flat_map(|t| t.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    });
    let mut seen: BTreeMap<String, u32> = BTreeMap::new();
    let mut silent = vec![];
    for (kinds, quiet) in found {
        silent.extend(quiet);
        for (kind, n) in kinds {
            *seen.entry(kind).or_default() += n;
        }
    }
    assert!(silent.is_empty(), "nothing happened: {silent:#?}");
    for kind in [
        "Gain",
        "Toward",
        "World",
        "Region",
        "Foothold",
        "Spirit",
        "EndSpirit",
        "Law",
        "Claim",
        "Heat",
        "Talks",
        "Offer",
        "Treaty",
        "Embassy",
        "Cohesion",
        "Rivalry",
        "Factory",
        "Skill",
        "Tech",
        "Research",
        "Doctrine",
        "Commander",
        "Service",
        "Group",
        "Wing",
        "Party",
        "Legitimacy",
        "Unrest",
        "Loyalty",
        "Succession",
        "Infamy",
        "Letter",
    ] {
        // Research points are handed over by other rewards and need no focus of their own.
        assert!(
            kind == "Research" || seen.contains_key(kind),
            "{kind} is never used or never works"
        );
    }
}

#[test]
fn words_keep_the_promises_of_the_project() {
    // No jargon, no ids, and no claim about disputed ground.
    let banned = ["TODO", "AI ", "modifier", "regime:", "  ", "Crimea is"];
    for (id, plan) in plans() {
        let words = plan
            .focuses
            .iter()
            .flat_map(|f| [f.name, f.text])
            .chain(plan.tree.all_spirits().flat_map(|s| [s.name, s.text]))
            .chain(plan.tree.all_letters().flat_map(|l| [l.title, l.text]))
            .chain(plan.tree.limbs)
            .chain([plan.tree.motto]);
        for text in words {
            for b in banned {
                assert!(!text.contains(b), "{id:?}: {text}");
            }
            assert!(text.chars().count() < 260, "{text}");
        }
        assert!(plan.focuses.iter().all(|f| f.name.chars().count() <= 48));
    }
}
/// Words in a name that promise a rule. Such a focus has to put one in place.
#[test]
fn a_focus_that_is_named_after_a_rule_puts_one_in_place() {
    // Named after laws that stand already, or that other states and courts made.
    const STANDING: [&str; 5] = [
        "Renew the Emergency Law",
        "Keep the Security Law",
        "Law Between Nations",
        "Host of International Law",
        "European Law Reform",
    ];
    let mut empty = BTreeSet::new();
    for (id, plan) in focus_trees()
        .iter()
        .chain(default_focus_trees())
        .map(plan_of)
    {
        for f in &plan.focuses {
            let mut words = f.name.split([' ', '-']);
            let named =
                words.any(|w| matches!(w, "Law" | "Laws" | "Act" | "Rules" | "Brake" | "Decree"));
            let binds = f.rewards().any(|r| {
                matches!(
                    r,
                    FocusReward::Law(_)
                        | FocusReward::BudgetRule
                        | FocusReward::Spirit(_)
                        | FocusReward::EndSpirit(_)
                )
            });
            if named && !binds && !STANDING.contains(&f.name) {
                empty.insert(format!("{} {}: {}", id.0, f.name, f.text));
            }
            // Whoever promises to limit the deficit is measured by it.
            let text = f.text.to_lowercase();
            if text.contains("deficit")
                && ["limit", "reduce", "keep"].iter().any(|w| text.contains(w))
                || text.contains("limits on new borrowing")
                || f.name.contains("Balanced Budget")
            {
                let rule = f.rewards().any(|r| matches!(r, FocusReward::BudgetRule));
                assert!(rule, "{} {}: {}", id.0, f.name, f.text);
            }
        }
    }
    assert!(empty.is_empty(), "{empty:#?}");
}

// ---- Parts that come and go ------------------------------------------------------------

/// Ghana with the trial parts: a real campaign, only the parts are made up.
fn trial(government: &str) -> (Content, World, CountryId) {
    let (content, mut world) = campaign("GHA");
    let id = CountryId("GHA".into());
    world
        .focus_exchange(&content, &id, trial_brief(government))
        .unwrap();
    world.validate(&content).unwrap();
    (content, world, id)
}
fn trial_brief(government: &str) -> FocusBrief {
    let words = [
        ("land", "Ghana"),
        ("capital", "Accra"),
        ("second", "Ashanti and Brong Ahafo"),
        ("poorest", "the Northern Savanna"),
        ("restive", "the Northern Savanna"),
        ("coast", "Accra"),
        ("near", "TGO"),
        ("near_name", "Togo"),
        ("next", "BFA"),
        ("next_name", "Burkina Faso"),
        ("region", "africa"),
        ("region_name", "Central Africa"),
        ("mine", "gold_mine"),
        ("ore", "gold"),
        ("ore_name", "gold"),
        ("estate", "fibre_estate"),
        ("crop", "fibres"),
        ("crop_name", "cotton"),
        ("maker", "textile_mill"),
        ("ore_goal", "22"),
        ("fuel_goal", "1"),
        ("meat_goal", "1"),
        ("machine_tools_goal", "1"),
        ("fuel_home_goal", "10"),
        ("meat_home_goal", "90"),
        ("machine_tools_home_goal", "10"),
        ("mine_goal", "40"),
        ("debt_goal", "60"),
        ("thaw_goal", "5"),
        ("idle_goal", "10"),
        ("fields_goal", "50"),
        ("taught_goal", "40"),
    ];
    let words = words.map(|(k, w)| (k.to_string(), w.to_string()));
    FocusBrief::new(vec![government.into(), "trial_mines".into()], words.into())
}
fn done(content: &Content, world: &mut World, id: &CountryId, focus: &str) {
    world.focus_complete(content, id, focus);
    world.validate(content).unwrap();
}

#[test]
fn a_plan_of_parts_uses_every_new_means() {
    let (content, mut world, id) = trial("trial_votes");
    let plan = world.focus_plan(&id).unwrap();
    assert_eq!(plan.module_of("trial_pit").unwrap().key, "trial_mines");
    // The words of the country are filled in, also at the start of a sentence.
    let pit = plan.focus("trial_pit").unwrap();
    assert_eq!(pit.name, "Pits of the Northern Savanna");
    assert_eq!(
        pit.text,
        "The Northern Savanna has gold, and Togo wants it."
    );
    for f in &plan.focuses {
        assert!(
            !f.name.contains(['{', '@']) && !f.text.contains(['{', '@']),
            "{}",
            f.id
        );
    }
    for (owner, r) in every_reward(plan) {
        let text = world.focus_reward_text(&content, &id, &r);
        assert!(!text.contains(['{', '@', '_']), "{owner}: {text}");
    }
    let economy = |w: &World| w.st().economy.clone();
    let before = economy(&world);
    let shares = |e: &EcoState| -> i64 {
        (e.places_of("GHA").flat_map(|p| &p.buildings))
            .map(|b| b.abroad)
            .sum()
    };
    done(&content, &mut world, &id, "trial_pit");
    assert_eq!(
        economy(&world).lands["GHA"].queue.len(),
        before.lands["GHA"].queue.len() + 1,
        "a named building is on order"
    );
    done(&content, &mut world, &id, "trial_way");
    done(&content, &mut world, &id, "trial_licence");
    let gold = eco_table().good("gold").unwrap() as u8;
    let grain = eco_table().good("grain").unwrap() as u8;
    assert_eq!(economy(&world).books["GHA"].border[&gold], [0, 10]);
    assert!(economy(&world).lands["GHA"].stores[&gold].goal > 0);
    done(&content, &mut world, &id, "trial_investors");
    assert!(shares(&economy(&world)) > shares(&before));
    for (owner, c) in conditions(plan) {
        let text = world.focus_check(&content, &id, &c).line();
        assert!(!text.contains(['{', '@', '_']), "{owner}: {text}");
    }
    world.advance(&content, DaySpan::new(60)).unwrap();
    world.validate(&content).unwrap();
    assert!(economy(&world).lands["GHA"].stores[&grain].goal > 0);
}

#[test]
fn a_missed_mission_opens_another_step() {
    let (content, mut world, id) = trial("trial_votes");
    let status = |w: &World, f: &str| w.focus_status(&content, &w.player.clone(), f);
    assert!(matches!(
        status(&world, "trial_second"),
        FocusStatus::Locked(_)
    ));
    done(&content, &mut world, &id, "trial_pit");
    world.advance(&content, DaySpan::new(20)).unwrap();
    let end = world.focus_term(&id, "trial_first").expect("time runs");
    assert!(world.focus_path(&content, &id, "trial_second").is_empty());
    let text = crate::persistence::encode(&world, &content).unwrap();
    world = crate::persistence::decode(&text, &content).unwrap();
    assert_eq!(world.focus_term(&id, "trial_first"), Some(end));
    let left = end.units() - world.day.units() + 10;
    world.advance(&content, DaySpan::new(left)).unwrap();
    world.validate(&content).unwrap();
    assert!(matches!(
        status(&world, "trial_first"),
        FocusStatus::Closed(_)
    ));
    assert_eq!(status(&world, "trial_second"), FocusStatus::Open);
    // The chain goes on from there.
    done(&content, &mut world, &id, "trial_second");
    world.advance(&content, DaySpan::new(20)).unwrap();
    assert!(world.focus_term(&id, "trial_third").is_some());
    assert_eq!(status(&world, "trial_third"), FocusStatus::Open);
}

#[test]
fn parts_are_exchanged_and_what_was_done_stays() {
    let (content, mut world, id) = trial("trial_votes");
    for f in ["trial_pit", "trial_ballot", "trial_count"] {
        done(&content, &mut world, &id, f);
    }
    assert!(world.focus_plan(&id).unwrap().focus("trial_met").is_none());
    world
        .focus_exchange(&content, &id, trial_brief("trial_army"))
        .unwrap();
    world.validate(&content).unwrap();
    let plan = world.focus_plan(&id).unwrap();
    // Finished work is still there and still counts; the mark of the old rule is gone.
    assert!(plan.focus("trial_ballot").is_some() && plan.focus("trial_met").is_some());
    assert!(matches!(
        world.focus_status(&content, &id, "trial_ballot"),
        FocusStatus::Done(Some(_))
    ));
    let marks: Vec<&str> = world
        .focus_spirits(&id)
        .iter()
        .map(|(s, _)| s.key)
        .collect();
    assert!(marks.contains(&"trial_curfew") && !marks.contains(&"trial_trust"));
    done(&content, &mut world, &id, "trial_parade");
    done(&content, &mut world, &id, "trial_met");
    // The save remembers the parts, and the loaded campaign goes on in the same way.
    let text = crate::persistence::encode(&world, &content).unwrap();
    let mut loaded = crate::persistence::decode(&text, &content).unwrap();
    assert_eq!(loaded, world);
    assert_eq!(
        loaded.focus_plan(&id).unwrap().focuses.len(),
        world.focus_plan(&id).unwrap().focuses.len()
    );
    for w in [&mut loaded, &mut world] {
        w.advance(&content, DaySpan::new(30)).unwrap();
    }
    assert_eq!(loaded, world);
    // Back again: nothing is lost and nothing is there twice.
    world
        .focus_exchange(&content, &id, trial_brief("trial_votes"))
        .unwrap();
    world.validate(&content).unwrap();
    let ids: Vec<&str> = world
        .focus_plan(&id)
        .unwrap()
        .focuses
        .iter()
        .map(|f| f.id)
        .collect();
    assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), ids.len());
    assert!(ids.contains(&"trial_parade") && ids.contains(&"trial_met"));
}

#[test]
fn a_damaged_brief_is_refused() {
    let (content, mut world, id) = trial("trial_votes");
    let mut wrong = trial_brief("trial_votes");
    assert!(
        world
            .focus_exchange(
                &content,
                &id,
                FocusBrief::new(vec!["no_such_part".into()], [].into())
            )
            .is_err()
    );
    wrong = FocusBrief::new(
        wrong.modules().map(|m| m.key.to_string()).collect(),
        (FOCUS_WORDS.iter())
            .map(|(k, _)| (k.to_string(), "nowhere".to_string()))
            .collect(),
    );
    assert!(world.focus_exchange(&content, &id, wrong).is_err());
}

/// The bare graph of a plan: what hangs from what, what excludes what and in which part it
/// stands, without a single name. Plans with the same graph get the same text.
fn skeleton(plan: &FocusPlan) -> Vec<String> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let hash = |x: &(String, [String; 4])| {
        let mut h = DefaultHasher::new();
        x.hash(&mut h);
        h.finish().to_string()
    };
    let mut marks: Vec<String> = plan
        .focuses
        .iter()
        .map(|f| format!("{:?}{}{}", f.limb, f.is_mission(), f.within > 0))
        .collect();
    for _ in 0..6 {
        let mark = |id: &str| {
            let i = plan.focuses.iter().position(|f| f.id == id).unwrap();
            marks[i].clone()
        };
        let sorted = |ids: &[&'static str]| {
            let mut list: Vec<String> = ids.iter().map(|id| mark(id)).collect();
            list.sort();
            list.join(",")
        };
        let next: Vec<String> = plan
            .focuses
            .iter()
            .map(|f| {
                let all = [f.all, f.any, f.lost, plan.rivals(f.id)].map(&sorted);
                hash(&(mark(f.id), all))
            })
            .collect();
        marks = next;
    }
    marks.sort();
    marks
}

/// One vocabulary for all countries: a kind of condition or reward that only one of them
/// could ever use would be a rule for that country in disguise.
/// After its first summer a campaign is rarely calmer than this. A lower limit would be met on
/// the first day and hardly ever again.
#[test]
fn a_calm_world_is_one_that_campaigns_reach() {
    for (id, plan) in own_plans().chain(part_plans()) {
        for (focus, c) in conditions(plan) {
            if let FocusCondition::TensionBelow(n) = c {
                assert!(n >= 65, "{}: {focus} waits for tension below {n}", id.0);
            }
        }
    }
}

#[test]
fn every_kind_of_condition_and_reward_serves_several_countries() {
    fn kinds(c: &FocusCondition, out: &mut BTreeSet<String>) {
        out.insert(kind(c));
        if let FocusCondition::Any(list) = c {
            list.iter().for_each(|c| kinds(c, out));
        }
    }
    fn kind(x: &impl std::fmt::Debug) -> String {
        let text = format!("{x:?}");
        let end = text.find(['(', ' ']).unwrap_or(text.len());
        text[..end].to_string()
    }
    let mut users: BTreeMap<String, BTreeSet<CountryId>> = BTreeMap::new();
    let mut countries = BTreeSet::new();
    for (id, plan) in own_plans().chain(part_plans()) {
        let mut used = BTreeSet::new();
        for f in &plan.focuses {
            f.open
                .iter()
                .chain(f.needs)
                .for_each(|c| kinds(c, &mut used));
        }
        for s in plan.tree.all_spirits() {
            if let FocusSpiritEnd::While(c) = &s.end {
                kinds(c, &mut used);
            }
        }
        used.extend(every_reward(plan).iter().map(|(_, r)| kind(r)));
        for k in used {
            users.entry(k).or_default().insert(id.clone());
        }
        countries.insert(id);
    }
    assert_eq!(countries.len(), 175);
    let alone: Vec<_> = users.iter().filter(|(_, l)| l.len() < 2).collect();
    assert!(alone.is_empty(), "written for one country only: {alone:?}");
}

#[test]
fn no_two_plans_have_the_same_skeleton() {
    let mut shapes: BTreeMap<Vec<String>, CountryId> = BTreeMap::new();
    let mut roots: BTreeMap<String, CountryId> = BTreeMap::new();
    for (id, plan) in own_plans() {
        if let Some(other) = shapes.insert(skeleton(plan), id.clone()) {
            panic!("{id:?} and {other:?} have the same skeleton");
        }
        // Where the shared focuses stand differs too, apart from the great powers, whose
        // plans are still to be written anew (#90, #95).
        if !trees::FRAMES.iter().any(|f| f.country == id.0) {
            continue;
        }
        let shared: Vec<_> = (plan.focuses.iter().filter(|f| f.shared))
            .map(|f| (f.id, f.limb, f.all, f.any))
            .collect();
        if let Some(other) = roots.insert(format!("{shared:?}"), id.clone()) {
            panic!("{id:?} and {other:?} arrange the shared focuses alike");
        }
    }
    assert_eq!(roots.len(), trees::FRAMES.len());
}

#[test]
fn a_large_plan_still_knows_what_it_replaced() {
    let content = Content::grand_strategy_world().unwrap();
    for large in trees::LARGE {
        let id = CountryId(large.country.into());
        let mut world = World::new(&content, id.clone(), 2000).unwrap();
        for (old, new) in large.without {
            let plan = focus_plan(&id).unwrap();
            assert!(plan.is_retired(old) && !plan.is_retired(new), "{old}");
            assert!(plan.focuses.iter().any(|f| f.id == *new), "{new}");
            assert!(matches!(
                world.focus_status(&content, &id, old),
                FocusStatus::Closed(_)
            ));
            world.nation_mut(&id).completed.push((*old).into());
        }
        // A campaign that finished them before can still be read.
        world.validate(&content).unwrap();
    }
}

#[test]
fn every_frame_fits_its_tree_and_brings_a_chain_of_missions() {
    let content = Content::grand_strategy_world().unwrap();
    let world = World::new(&content, CountryId("GBR".into()), 2000).unwrap();
    let shared: BTreeSet<_> = trunk::ids().collect();
    for frame in trees::FRAMES {
        let id = CountryId(frame.country.into());
        let plan = focus_plan(&id).unwrap();
        for (old, new) in frame.without {
            assert!(shared.contains(old) && plan.is_retired(old), "{id:?} {old}");
            assert!(
                !plan.is_retired(new) && plan.focus(new).is_some(),
                "{id:?} {new}"
            );
            // A campaign from before may have it finished, and it can no longer be begun.
            assert!(matches!(
                world.focus_status(&content, &id, old),
                FocusStatus::Closed(_)
            ));
        }
        for m in frame.moved {
            assert!(plan.focuses.iter().any(|f| f.id == m.id), "{id:?} {}", m.id);
        }
        let timed: Vec<_> = frame.chain.iter().filter(|f| f.within > 0).collect();
        assert!(
            frame.chain.iter().filter(|f| f.is_mission()).count() >= 2,
            "{id:?}"
        );
        assert!(
            !timed.is_empty(),
            "{id:?} has no mission that can be missed"
        );
        for f in timed {
            let second = frame.chain.iter().any(|o| o.lost == [f.id]);
            assert!(second, "{id:?}: nothing follows when {} is missed", f.id);
        }
        // The chain is about named goods, not about the fourteen groups.
        let goods = frame
            .chain
            .iter()
            .flat_map(|f| f.needs)
            .flat_map(|c| match c {
                FocusCondition::Any(ways) => ways.iter(),
                one => std::slice::from_ref(one).iter(),
            })
            .filter(|c| matches!(c, FocusCondition::Sells(..) | FocusCondition::Makes(..)));
        assert!(goods.count() >= 2, "{id:?}");
        for f in frame.chain.iter().filter(|f| f.is_mission()) {
            let open = f
                .needs
                .iter()
                .all(|c| world.focus_check(&content, &id, c).met);
            assert!(!open, "{id:?}: {} is reached on the first day", f.id);
            println!(
                "{} {}: {} {:?}",
                id.0,
                f.id,
                if open { "MET" } else { "open" },
                f.needs
                    .iter()
                    .map(|c| world.focus_check(&content, &id, c))
                    .map(|c| (c.text, c.progress))
                    .collect::<Vec<_>>()
            );
        }
    }
    // The goods and buildings themselves are named, too.
    for (id, plan) in own_plans().filter(|(id, _)| trees::FRAMES.iter().any(|f| f.country == id.0))
    {
        for f in &plan.focuses {
            assert!(
                !f.rewards().any(|r| matches!(r, FocusReward::Factory(_))),
                "{id:?} {}",
                f.id
            );
        }
    }
}

/// What a large plan promises: six arcs that fork near their root, chains of missions, answers
/// to the campaign, and no column that stands apart from the others.
#[test]
fn large_plans_fork_early_in_every_arc() {
    let large = own_plans().filter(|(_, p)| p.is_large());
    let mut seen = 0;
    for (id, plan) in large {
        seen += 1;
        let columns = plan.columns();
        assert_eq!(columns.len(), 6, "{id:?}");
        let placed: usize = columns.iter().map(|c| c.focuses.len()).sum();
        assert_eq!(
            placed,
            plan.focuses.len(),
            "{id:?}: a focus stands nowhere or twice"
        );
        assert!((120..=150).contains(&placed), "{id:?} has {placed} focuses");
        let missions = plan.focuses.iter().filter(|f| f.is_mission()).count();
        assert!(missions >= 8, "{id:?} has {missions} missions");
        let mut crossings = 0;
        for c in &columns {
            let here = c.focuses.len();
            assert!((18..=32).contains(&here), "{id:?} {}: {here}", c.name);
            let fork = c.focuses.iter().any(|f| {
                let rivals = plan.rivals(f.id);
                plan.depth(f.id) <= 1 && c.focuses.iter().any(|o| rivals.contains(&o.id))
            });
            assert!(fork, "{id:?}: {} has no fork near its root", c.name);
            let inside = |k: &&str| c.focuses.iter().any(|f| f.id == *k);
            let far = c.focuses.iter().flat_map(|f| f.all.iter().chain(f.any));
            crossings += far.filter(|k| !inside(k)).count();
        }
        assert!(crossings >= 4, "{id:?} has {crossings} crossings");
        let answers = conditions(plan)
            .iter()
            .filter(|(_, c)| {
                use FocusCondition as C;
                matches!(
                    c,
                    C::Refused(_)
                        | C::Missed(_)
                        | C::Met(..)
                        | C::UnrestAbove(_)
                        | C::PriceCrash
                        | C::TensionAbove(_)
                )
            })
            .count();
        assert!(answers >= 8, "{id:?} answers the campaign {answers} times");
        // What only one answer to the opening question leads to.
        let follow = |root: &'static str| -> BTreeSet<&'static str> {
            let mut out = BTreeSet::from([root]);
            for _ in 0..12 {
                let more = plan.focuses.iter().filter(|f| {
                    let all = f.all.iter().any(|k| out.contains(k));
                    all || !f.any.is_empty() && f.any.iter().all(|k| out.contains(k))
                });
                let more: Vec<_> = more.map(|f| f.id).collect();
                out.extend(more);
            }
            out
        };
        let fork = |f: &&&NationalFocus| !plan.rivals(f.id).is_empty() && plan.depth(f.id) == 0;
        let first = columns[0].focuses.iter().find(fork).expect("a question");
        for side in [first.id, plan.rivals(first.id)[0]] {
            let only = follow(side).len();
            assert!(only >= 7, "{id:?}: {side} alone leads to {only}");
        }
    }
    assert!(seen >= 1);
}
