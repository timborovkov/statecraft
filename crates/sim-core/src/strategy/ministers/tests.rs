use super::*;
use std::collections::BTreeSet;

fn campaign(player: &str) -> (Content, World) {
    let content = Content::grand_strategy_bundled().unwrap();
    let world = World::new(&content, CountryId(player.into()), 9).unwrap();
    (content, world)
}
fn order(post: Post, candidate: usize) -> StrategyAction {
    StrategyAction::Cabinet(CabinetOrder::Appoint { post, candidate })
}
#[test]
fn every_kind_of_government_has_a_full_table() {
    let all = Content::grand_strategy_bundled().unwrap();
    let whole = Content::grand_strategy_world().unwrap();
    let powers = all.countries.iter().map(|c| (&all, c.id.0.as_str()));
    let others = ["PAK", "NGA", "KWT", "POL", "VNM", "BOL", "TUR", "AUS"].map(|c| (&whole, c));
    for (content, player) in powers.chain(others) {
        let w = World::new(content, CountryId(player.into()), 9).unwrap();
        // Every country hears plans made for its situation, whatever the situation is.
        let plans = w.plans_here(content);
        let own = (plans.iter()).filter(|p| p.fits != proposals::Fits::Everybody);
        assert!(own.count() >= 3 && plans.len() >= 8, "{player}");
        let t = w.cabinet_table().unwrap();
        assert_eq!(t.ministers.len(), 7, "{player}");
        let mut names: Vec<_> = t.ministers.iter().map(|m| &m.name).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), 7, "{player}: {names:?}");
        // Nobody should have to tell three Nigels apart.
        let mut first: Vec<_> = names.iter().map(|n| n.split(' ').next()).collect();
        first.dedup();
        assert_eq!(first.len(), 7, "{player}: {names:?}");
        for post in Post::ALL {
            let mut page: Vec<_> = w.candidates(*post).into_iter().map(|c| c.name).collect();
            page.push(w.minister(*post).unwrap().name.clone());
            let mut first: Vec<_> = page.iter().map(|n| n.split(' ').next()).collect();
            first.sort();
            first.dedup();
            assert_eq!(first.len(), 4, "{player}: {page:?}");
        }
        w.validate(content).unwrap();
    }
}
#[test]
fn skill_counts_and_a_dismissal_hurts() {
    let (content, mut w) = campaign("IND");
    let me = w.player.clone();
    let post = Post::Treasury;
    let day = w.day;
    let m = w.table_mut().minister_mut(post);
    (m.skill, m.ambition, m.loyalty) = (90, 90, 30);
    let wing = m.wing;
    let friend = w.table_mut().minister_mut(Post::Health);
    friend.wing = wing;
    let before = friend.loyalty;
    let mood = |w: &World| {
        let p = w.own_party(&w.player).unwrap();
        p.factions.iter().find(|f| f.wing == wing).unwrap().mood
    };
    let was = mood(&w);
    let lines = w.dismissal_lines(post);
    assert!(lines.iter().filter(|l| l.0 < 0).count() >= 3, "{lines:?}");
    let pick = w.candidates(post);
    let i = pick.iter().position(|c| c.wing == wing).unwrap();
    w.nation_mut(&me).influence = 5_000;
    w.apply_strategy(&content, &me, &order(post, i)).unwrap();
    let t = w.cabinet_table().unwrap();
    assert_eq!(t.minister(post).name, pick[i].name);
    assert_eq!(t.minister(Post::Health).loyalty, (before - 10).max(0));
    assert_eq!(t.former[0].fate, Fate::Rebel);
    assert_eq!(t.dismissals, vec![day]);
    assert!(mood(&w) < was);
    let n = &w.st().nations[&me];
    assert_eq!(n.influence, 4_000);
    assert!(
        n.modifiers
            .iter()
            .any(|m| m.source.ends_with("speaks out") && m.amount < 0)
    );
    assert!(
        (n.modifiers.iter()).any(|m| m.source == post.source() && m.kind == EffectKind::Income)
    );
    w.validate(&content).unwrap();
}
#[test]
fn every_card_can_be_answered_every_way() {
    let (content, w) = campaign("RUS");
    let mut events: Vec<String> = (proposals::PLANS.iter())
        .map(|p| format!("cabinet:plan:{}", p.key))
        .collect();
    events.extend(["cabinet:leak", "cabinet:rift:0:3", "cabinet:leaving:2"].map(String::from));
    for event in events {
        let card = w.cabinet_card(&content, &event).unwrap();
        assert!(card.options.len() >= 3, "{event}");
        assert_eq!(
            card.options.iter().filter(|o| o.silent).count(),
            1,
            "{event}"
        );
        for o in &card.options {
            let mut w = w.clone();
            let me = w.player.clone();
            w.nation_mut(&me).influence = 9_000;
            let q = w.cabinet_card_terms(&content, &event, o.index).unwrap();
            assert!(!q.lines.is_empty(), "{event}");
            let felt = |w: &World| {
                let memories = w.polity(&me).memories.clone();
                (w.cabinet_table().unwrap().clone(), memories)
            };
            let before = felt(&w);
            w.resolve_cabinet(&content, &event, o.index, false);
            assert!(felt(&w) != before, "{event} {}", o.label);
            w.validate(&content).unwrap();
            let told = w.events.last().unwrap();
            assert!(!told.text.contains("no answer came"), "{}", told.text);
        }
        // Silence is told as silence, not as a choice of the player.
        let mut w = w.clone();
        w.resolve_cabinet(&content, &event, 0, true);
        let told = format!("{}: no answer came. ", card.title);
        let text = &w.events.last().unwrap().text;
        assert!(text.contains(&told), "{text}");
    }
}
#[test]
fn no_plan_is_simply_good() {
    for p in proposals::PLANS {
        assert!(p.effects.iter().any(|e| e.1 > 0), "{}", p.key);
        assert!(p.effects.iter().any(|e| e.1 < 0), "{}", p.key);
        assert_eq!(
            proposals::PLANS.iter().filter(|q| q.key == p.key).count(),
            1
        );
    }
}
#[test]
fn an_election_and_a_coup_treat_old_ministers_differently() {
    let (content, w) = campaign("BRA");
    let me = w.player.clone();
    let after = |came: Arrival| {
        let mut w = w.clone();
        w.welcome(&content, &me, came, Some("Somebody Else".into()));
        w.cabinet_daily(&content);
        w.cabinets_validate().unwrap();
        w.cabinet_table().unwrap().clone()
    };
    let old: Vec<String> = (w.cabinet_table().unwrap().ministers.iter())
        .map(|m| m.name.clone())
        .collect();
    let voted = after(Arrival::Election);
    assert!(voted.ministers.iter().all(|m| !old.contains(&m.name)));
    assert_eq!(voted.former.len(), 7);
    let harsh = |f: &Former| matches!(f.fate, Fate::Prison | Fate::Exile);
    assert!(!voted.former.iter().any(harsh));
    assert!(after(Arrival::Coup).former.iter().any(harsh));
    // The same side goes on after a death, and some of its people stay.
    for came in [Arrival::Death, Arrival::TermLimit] {
        let next = after(came);
        assert!(next.ministers.iter().any(|m| old.contains(&m.name)));
        assert!(next.former.iter().all(|f| f.fate == Fate::Retired));
    }
}
/// Somebody who has just left does not come back as a stranger of the same name.
#[test]
fn nobody_new_is_called_like_somebody_who_left() {
    for player in ["GBR", "CHN", "SAU", "ZAF"] {
        let (content, mut w) = campaign(player);
        let me = w.player.clone();
        for came in [Arrival::Death, Arrival::Circle, Arrival::Crown] {
            let next = format!("Somebody {}", came.label());
            w.welcome(&content, &me, came, Some(next));
            w.cabinet_daily(&content);
            let t = w.cabinet_table().unwrap();
            assert!(!t.former.is_empty());
            let left = |name: &str| t.former.iter().any(|f| f.name == name);
            assert!(t.ministers.iter().all(|m| !left(&m.name)), "{player}");
            for p in Post::ALL {
                assert!(w.candidates(*p).iter().all(|c| !left(&c.name)), "{player}");
            }
        }
    }
}
#[test]
fn a_neglected_minister_ends_by_walking_out() {
    let (content, mut w) = campaign("CHN");
    // The first situation has been dealt with.
    w.st_mut().decisions.clear();
    let day = CampaignDay::new(42);
    w.day = day;
    w.table_mut().quiet_until = day;
    w.table_mut().minister_mut(Post::Defence).loyalty = 5;
    w.cabinet_trouble(&content);
    let state = w.st();
    let card = state
        .decisions
        .iter()
        .find(|d| is_cabinet_card(&d.event))
        .unwrap();
    assert_eq!(card.event, "cabinet:leaving:3");
    // One matter at a time.
    w.cabinet_trouble(&content);
    let cards = w
        .st()
        .decisions
        .iter()
        .filter(|d| is_cabinet_card(&d.event));
    assert_eq!(cards.count(), 1);
    w.resolve_cabinet(&content, "cabinet:leaving:3", 0, false);
    assert!(w.minister(Post::Defence).unwrap().acting);
}
#[test]
fn nobody_reads_the_same_cabinet_card_twice_in_five_years() {
    let (content, mut w) = campaign("JPN");
    let calm = |w: &mut World| {
        w.st_mut().decisions.clear();
        for m in &mut w.table_mut().ministers {
            (m.loyalty, m.ambition) = (90, 10);
        }
    };
    calm(&mut w);
    w.table_mut().minister_mut(Post::Defence).loyalty = 5;
    w.cabinet_trouble(&content);
    assert_eq!(w.st().decisions[0].event, "cabinet:leaving:3");
    // The next one who has had enough simply goes, and nothing is left to answer.
    calm(&mut w);
    w.table_mut().minister_mut(Post::Defence).loyalty = 5;
    w.cabinet_trouble(&content);
    assert!(w.st().decisions.is_empty());
    assert!(w.minister(Post::Defence).unwrap().acting);
    // Years later the matter is a decision again.
    calm(&mut w);
    let m = w.table_mut().minister_mut(Post::Defence);
    (m.loyalty, m.acting) = (5, false);
    w.day = CampaignDay::new(w.day.units() + 6 * 365);
    w.cabinet_trouble(&content);
    assert_eq!(w.st().decisions[0].event, "cabinet:leaving:3");
}
/// The game is about whichever country somebody picks. None of them may come up short.
#[test]
fn no_playable_country_is_left_without_people() {
    let content = Content::grand_strategy_world().unwrap();
    let start = World::new(&content, CountryId("NER".into()), 9).unwrap();
    let codes: Vec<&CountryId> = content.countries.iter().map(|c| &c.id).collect();
    assert!(codes.len() > 150);
    let check = |id: &CountryId| -> Vec<String> {
        let mut w = start.clone();
        w.player = id.clone();
        w.cabinet_daily(&content);
        let mut missing = vec![];
        let mut need = |ok: bool, what: String| {
            if !ok {
                missing.push(format!("{}: {what}", id.0));
            }
        };
        let plans = w.plans_here(&content);
        let own = (plans.iter())
            .filter(|p| p.fits != proposals::Fits::Everybody)
            .count();
        need(own >= 4, format!("{own} plans of its own"));
        for p in proposals::PLANS {
            let card = w.cabinet_card(&content, &format!("cabinet:plan:{}", p.key));
            let card = card.unwrap();
            let raw = card.text.contains('{') || card.title.contains('{');
            need(!raw, format!("{} has a gap", p.key));
            let tags = card.options.iter().flat_map(|o| &o.tags);
            let nothing = tags.clone().find(|t| t.text.contains("$0"));
            need(nothing.is_none(), format!("{}: {nothing:?}", p.key));
        }
        let names: BTreeSet<String> = (w.cabinet_table().unwrap().ministers.iter())
            .map(|m| m.name.clone())
            .collect();
        need(names.len() == 7, format!("{names:?}"));
        let rivals = w.home_rivals(&content);
        let who: BTreeSet<&str> = rivals.iter().map(|r| r.name.as_str()).collect();
        need(who.len() >= 2, format!("rivals {who:?}"));
        need(
            w.crowned(&content, id) || !w.prospects(&content, id).is_empty(),
            "nobody could follow".into(),
        );
        missing
    };
    let missing: Vec<String> = std::thread::scope(|s| {
        let (check, codes) = (&check, &codes);
        let runs: Vec<_> = (0..4)
            .map(|n| {
                s.spawn(move || {
                    codes
                        .iter()
                        .skip(n)
                        .step_by(4)
                        .flat_map(|id| check(id))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        runs.into_iter().flat_map(|r| r.join().unwrap()).collect()
    });
    assert!(missing.is_empty(), "{missing:#?}");
}
/// Who follows, who sits at the table and who wants the place come from the system of rule.
/// So every country has all of them under every system, also one it never had before.
#[test]
fn every_country_has_its_people_under_every_system() {
    let content = Content::grand_strategy_world().unwrap();
    let start = World::new(&content, CountryId("NER".into()), 9).unwrap();
    let codes: Vec<&CountryId> = content.countries.iter().map(|c| &c.id).collect();
    let check = |id: &CountryId| {
        let mut w = start.clone();
        w.player = id.clone();
        w.cabinet_daily(&content);
        for regime in [
            Regime::Military,
            Regime::Parliamentary,
            Regime::SingleParty,
            Regime::Presidential,
            Regime::Personalist,
            Regime::SemiPresidential,
            Regime::Theocracy,
            Regime::AbsoluteMonarchy,
        ] {
            let at = format!("{} under {}", id.0, regime.label());
            let country = w.countries.get_mut(id).unwrap();
            country.constitution.as_mut().unwrap().regime = regime.clone();
            w.conform_regime(&content, id, regime.clone());
            w.succeed(&content, id, Arrival::Coup).unwrap();
            w.cabinet_daily(&content);
            let table: BTreeSet<String> = (w.cabinet_table().unwrap().ministers.iter())
                .map(|m| m.name.clone())
                .collect();
            assert_eq!(table.len(), 7, "{at}: {table:?}");
            let rivals = w.home_rivals(&content);
            assert!((2..=3).contains(&rivals.len()), "{at}: {rivals:?}");
            let crowned = w.crowned(&content, id);
            assert_eq!(crowned, regime == Regime::AbsoluteMonarchy, "{at}");
            let named = !w.prospects(&content, id).is_empty();
            assert!(named || crowned, "{at}");
            // A year later the leader goes, as this system has it.
            w.day = CampaignDay::new(w.day.units() + 365);
            let order = |exit| StrategyAction::Leader(LeaderOrder::Resign { exit });
            let quote = |w: &World, exit| w.strategy_quote(&content, id, &order(exit));
            if !regime.competitive() {
                assert!(quote(&w, WayOut::Voters).is_err(), "{at}");
            }
            // A house that has only just taken a throne may still lack an heir, and says so.
            if crowned && w.crown(id).unwrap().heirs.is_empty() {
                let why = quote(&w, WayOut::Succession).unwrap_err();
                assert!(why.contains("No heir"), "{at}: {why}");
                continue;
            }
            let q = quote(&w, WayOut::Succession);
            assert!(q.is_ok(), "{at}: {q:?}");
            let old = w.leader_of(id).unwrap().name.clone();
            w.apply_strategy(&content, id, &order(WayOut::Succession))
                .unwrap();
            w.day = CampaignDay::new(w.day.units() + 1);
            w.leaders_daily(&content, id).unwrap();
            assert_ne!(w.leader_of(id).unwrap().name, old, "{at}");
            let fought = w.struggle_of(id).is_some();
            let open = !regime.competitive() && regime != Regime::AbsoluteMonarchy;
            assert!(open || !fought, "{at}");
            w.day = CampaignDay::new(w.day.units() + 200);
            w.leaders_daily(&content, id).unwrap();
            assert!(w.struggle_of(id).is_none(), "{at}");
        }
    };
    std::thread::scope(|s| {
        for n in 0..4 {
            let (check, codes) = (&check, &codes);
            s.spawn(move || codes.iter().skip(n).step_by(4).for_each(|id| check(id)));
        }
    });
}
/// What ministers bring fits how a country is ruled, not what it is called.
#[test]
fn every_system_of_rule_has_plans_of_its_own() {
    use proposals::Fits;
    let content = Content::grand_strategy_world().unwrap();
    let mut w = World::new(&content, CountryId("KWT".into()), 9).unwrap();
    for (regime, fits) in [
        (Regime::SingleParty, Fits::OneParty),
        (Regime::AbsoluteMonarchy, Fits::Crown),
        (Regime::Military, Fits::Officers),
        (Regime::Theocracy, Fits::Clergy),
        (Regime::Personalist, Fits::Strongman),
    ] {
        let me = w.player.clone();
        w.polity_mut(&me).regime = regime;
        assert!(w.plan_fits(&content, fits) && w.plan_fits(&content, Fits::Closed));
        assert_eq!(
            proposals::PLANS.iter().filter(|p| p.fits == fits).count(),
            3
        );
    }
}
/// Every card says why it lies there, from the state of the table.
#[test]
fn every_cabinet_card_says_why_now() {
    let (content, mut w) = campaign("ZAF");
    let plans = proposals::PLANS
        .iter()
        .map(|p| format!("cabinet:plan:{}", p.key));
    let rest = ["cabinet:rift:1:4", "cabinet:leak:4", "cabinet:leaving:3"].map(String::from);
    for event in plans.chain(rest) {
        w.st_mut().decisions.clear();
        w.table_card(&content, event.clone());
        let d = &w.st().decisions[0];
        let why = w.why_decision(&content, d).unwrap();
        // A plan names the situation it belongs to, everything else the numbers behind it.
        let key = event.strip_prefix("cabinet:plan:");
        let plan = key.and_then(|k| proposals::PLANS.iter().find(|p| p.key == k));
        let reason = plan.map_or("of 100", |p| p.fits.reason());
        assert!(why.contains(reason) && why.ends_with('.'), "{event}: {why}");
        assert!(!w.decision_can_wait(d));
    }
}
/// An inquiry looks for whoever talked, and there is nothing to look for once they are gone.
#[test]
fn a_leak_belongs_to_the_minister_who_talked() {
    let (content, mut w) = campaign("ZAF");
    let leak = |w: &mut World| {
        w.st_mut().decisions.clear();
        w.table_card(&content, "cabinet:leak:4".into());
        assert_eq!(w.st().decisions.len(), 1);
    };
    leak(&mut w);
    assert!(w.read_lately("cabinet:leak:2"));
    w.vacate(Post::Defence, Fate::Retired);
    assert_eq!(w.st().decisions.len(), 1);
    w.vacate(Post::Industry, Fate::Retired);
    assert!(w.st().decisions.is_empty());
    // A save from before the name was noted still has its card.
    assert!(w.cabinet_card(&content, "cabinet:leak").is_some());
}
#[test]
fn a_government_taken_over_in_play_has_its_cabinet_at_once() {
    let (content, mut w) = campaign("ZAF");
    w.take_over(&content, &CountryId("CUB".into()));
    assert_eq!(w.cabinet_table().unwrap().ministers.len(), 7);
    w.validate(&content).unwrap();
}
/// Stories come every day and the cabinet once a month, and still both get their turn.
#[test]
fn every_cabinet_is_heard_within_two_years() {
    for player in ["CHN", "IND", "ZAF", "SAU"] {
        let (content, mut w) = campaign(player);
        let (mut cabinet, mut others) = (0, 0);
        for _ in 0..730 {
            w.advance(&content, DaySpan::new(1)).unwrap();
            while let Some(d) = w.st().decisions.first().cloned() {
                if is_cabinet_card(&d.event) {
                    cabinet += 1;
                } else {
                    others += 1;
                }
                // The first answer the treasury can pay for: no card may leave a poor country stuck.
                let answered = (0..8).any(|option| {
                    let action = StrategyAction::ResolveDecision {
                        decision: d.id,
                        option,
                    };
                    w.issue(&content, Action::Strategy { action }).is_ok()
                });
                assert!(answered, "{player}: no way to answer {}", d.event);
            }
        }
        assert!(
            cabinet >= 1 && others >= 2,
            "{player}: {cabinet} and {others}"
        );
    }
}
/// The cabinet shares the four cards of a year with everything else that wants an answer.
#[test]
fn a_full_desk_gets_no_more_cabinet_cards() {
    let (content, mut w) = campaign("GBR");
    w.day = CampaignDay::new(300);
    for _ in 0..4 {
        w.note_card();
    }
    for _ in 0..12 {
        w.cabinet_trouble(&content);
    }
    assert!(!w.st().decisions.iter().any(|d| is_cabinet_card(&d.event)));
    // Who has had enough does not wait for a free place.
    w.table_mut().minister_mut(Post::Defence).loyalty = 5;
    w.cabinet_trouble(&content);
    assert!(w.minister(Post::Defence).unwrap().acting);
    assert!(!w.st().decisions.iter().any(|d| is_cabinet_card(&d.event)));
}
/// Chapters and letters take every place that comes free, but not for more than a year.
#[test]
fn a_cabinet_that_waited_a_year_speaks_on_a_full_desk() {
    let heard = |day: u32| {
        let (content, mut w) = campaign("GBR");
        w.day = CampaignDay::new(day);
        for _ in 0..4 {
            w.note_card();
        }
        w.st_mut().decisions.clear();
        w.day = CampaignDay::new(day + 10);
        for _ in 0..12 {
            w.cabinet_trouble(&content);
        }
        let cards = w.st().decisions.iter();
        cards.filter(|d| is_cabinet_card(&d.event)).count()
    };
    assert_eq!([heard(300), heard(400)], [0, 1]);
}
