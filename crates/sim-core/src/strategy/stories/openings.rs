//! First situations: the problem that lies on the desk on 1 January 2000.
//!
//! A first situation is a short story that begins with the campaign itself instead of
//! waiting for a cause, so that the first card a player sees is about the country they
//! chose. It runs on the same cards, orders and effects as every other story. Countries
//! without one open as they always did.
//!
//! **What is sourced and what is fiction.** The situation on the first card is the real
//! position on that day; its sources are listed in `docs/start-of-2000.md`. The answers,
//! their prices and everything on the later cards are invented.
use super::prelude::*;
use super::*;
use crate::World;

/// What the first card of a country needs besides its story.
struct Opening {
    chain: &'static str,
    /// The situation in one or two sentences, for the welcome on the first day.
    lead: &'static str,
    /// The focus that answers the problem in the long run.
    goal: &'static str,
    /// What the player can look forward to once the first card is answered.
    ahead: &'static str,
}
static OPENINGS: &[Opening] = &[Opening {
    chain: "gbr_winter",
    lead: "Flu is filling the hospitals, and the health secretary is waiting for a decision today.",
    goal: "gbr_hospitals",
    ahead: "The bill for the winter reaches your desk in a few weeks.",
}];

pub(super) static CHAINS: &[Chain] = &[
    // ---- United Kingdom ----------------------------------------------------------
    chain("gbr_winter", "A Winter of Flu", Nation("GBR"), &[], &[
        step("beds", "The Hospitals Are Full", "medic",
            "Flu has spread through every part of the country since early December, and many of the sick are old. Hospitals do few planned operations, to keep beds free for emergencies, and intensive care is under strain. Your government promised to shorten the waiting lists by 100,000 patients. The health secretary asks where the beds should come from.",
            &[
                choose("Pay for more beds and nurses", "Open closed wards at once with money from the reserve. The Treasury and business warn of a habit.")
                    .pay(10, 6).does(&[Now(Approval, 2), Mood(Of::Professionals, 6), Mood(Of::Business, -4)]).mark("gbr_winter_paid").then("bill", 30, 40),
                choose("Rent beds in private hospitals", "Quick and cheaper, but the health unions call it the start of a sale.")
                    .pay(0, 3).does(&[Now(Approval, 1), Mood(Of::Business, 5), Mood(Of::Labour, -7)]).mark("gbr_winter_private").then("bill", 30, 40),
                choose("Put off all planned operations", "It frees beds today and costs nothing. Patients who have waited for months wait longer, and the promise is in danger.")
                    .does(&[Mood(Of::Professionals, 4), Now(Approval, -3), Legit(-2)]).mark("gbr_winter_queue").then("bill", 30, 40),
                choose("Say that the hospitals are coping", "Change nothing and hope that the flu passes soon.")
                    .odds(45, Desk, &[], &[Now(Approval, 2)], &[Now(Approval, -5), Legit(-4), Mood(Of::Professionals, -6)]).mark("gbr_winter_calm").then("bill", 30, 40),
            ]),
        step("bill", "The Bill for the Winter", "coins",
            "The worst of the flu is over, and the hospitals add up what it cost them. Doctors say that next winter will be the same without lasting money. Britain spends a smaller share of its income on health than most of its neighbours. The Treasury asks who should pay for more.",
            &[
                choose("Raise a tax for the hospitals", "Everyone in work pays a little more, and all of it goes to health.")
                    .pay(10, 0).does(&[For(PublicMood, 2, 900), Mood(Of::Professionals, 6), Votes(-6), Mood(Of::Business, -6)]),
                choose("Take it from other ministries", "No new tax, but schools, roads and offices lose what the hospitals gain.")
                    .does(&[For(PublicMood, 1, 720), Now(Administration, -1), Mood(Of::CivilService, -6)]),
                choose("Demand reform before money", "Hospitals that work faster are paid more. It may shorten the queue or start a quarrel with the doctors.")
                    .odds(45, Desk, &[(Did("gbr_winter_private"), 8, "private hospitals already share the work")], &[Now(Administration, 1), Now(Approval, 3)], &[Mood(Of::Professionals, -8), Mood(Of::Labour, -5), Now(Approval, -2)]),
                choose("Keep to the spending plan", "The budget stays sound, and next winter is a risk.")
                    .does(&[Mood(Of::Business, 5), Mood(Of::Professionals, -6), Now(Approval, -2)]),
            ]).echo(&[
                (Did("gbr_winter_paid"), "The extra wards saved lives, and nobody wants to be the one who closes them again."),
                (Did("gbr_winter_private"), "The rented beds were a help. The unions want to know when the contracts end."),
                (Did("gbr_winter_queue"), "The operations put off in January have made the waiting lists longer, and the newspapers count them."),
                (Did("gbr_winter_calm"), "Few have forgotten that you called it coping."),
            ]),
    ]),
];

fn opening_of(id: &CountryId) -> Option<(&'static Opening, &'static Chain)> {
    OPENINGS.iter().find_map(|o| {
        let chain = CHAINS.iter().find(|c| c.id == o.chain)?;
        matches!(chain.scope, Scope::Nation(n) if n == id.0).then_some((o, chain))
    })
}
/// Whether a story begins with the campaign and never by a roll.
pub(super) fn opens_the_campaign(chain: &str) -> bool {
    CHAINS.iter().any(|c| c.id == chain)
}

/// The first situation of a campaign, for whoever greets the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FirstSituation {
    pub lead: &'static str,
    /// The focus that answers the problem in the long run.
    pub goal: &'static str,
    pub ahead: &'static str,
    /// The card that still waits for an answer.
    pub decision: Option<u64>,
}
impl World {
    /// Lays the first situation on the player's desk before the first day begins.
    pub(crate) fn open_first_situation(&mut self, content: &Content) {
        let player = self.player.clone();
        let Some((_, chain)) = opening_of(&player).filter(|_| self.strategy.is_some()) else {
            return;
        };
        self.begin(&player, chain, 0, None);
        self.open_story(content, chain.id, chain.steps[0].id);
    }
    /// The situation this campaign opened with, if the player's country has one.
    pub fn first_situation(&self) -> Option<FirstSituation> {
        self.strategy.as_ref()?;
        let (opening, chain) = opening_of(&self.player)?;
        let ledger = self.ledger(&self.player)?;
        let told = ledger.ended.contains_key(chain.id);
        if !told && !ledger.runs.iter().any(|r| r.chain == chain.id) {
            return None;
        }
        let first = card_key(chain.id, chain.steps[0].id);
        let waiting = self.st().decisions.iter().find(|d| d.event == first);
        Some(FirstSituation {
            lead: opening.lead,
            goal: opening.goal,
            ahead: opening.ahead,
            decision: waiting.map(|d| d.id),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_opening_has_a_story_a_country_and_a_lead() {
        for o in OPENINGS {
            let chain = CHAINS.iter().find(|c| c.id == o.chain).expect(o.chain);
            assert!(matches!(chain.scope, Scope::Nation(_)));
            assert!(chain.cause.is_empty(), "{}: it cannot wait", chain.id);
            assert!(o.lead.len() < 130 && o.lead.ends_with('.'));
            assert!(o.ahead.len() < 80 && o.ahead.ends_with('.'));
        }
        assert_eq!(OPENINGS.len(), CHAINS.len());
    }
    fn play(code: &str, seed: u64) -> (Content, World) {
        let content = Content::grand_strategy_bundled().unwrap();
        let world = World::new(&content, CountryId(code.into()), seed).unwrap();
        (content, world)
    }
    fn first(w: &World) -> u64 {
        w.first_situation()
            .and_then(|s| s.decision)
            .expect("a card")
    }
    #[test]
    fn every_opening_is_on_the_desk_on_the_first_day_and_only_there() {
        for o in OPENINGS {
            let chain = CHAINS.iter().find(|c| c.id == o.chain).unwrap();
            let Scope::Nation(code) = chain.scope else {
                panic!("{}", o.chain)
            };
            for seed in [0, 7, 2000] {
                let (content, w) = play(code, seed);
                assert_eq!(w.day.units(), 0);
                let d = &w.st().decisions[0];
                assert_eq!((w.st().decisions.len(), d.id), (1, first(&w)));
                let card = w.decision_card(&content, d).unwrap();
                assert_eq!(card.title, chain.steps[0].title);
                assert_eq!(card.options.len(), chain.steps[0].choices.len());
                let goal = w.first_situation().unwrap().goal;
                assert!(
                    !w.focus_path(&content, &w.player, goal).is_empty(),
                    "{goal}"
                );
            }
        }
        // Without an entry a country opens as it always did, and computer governments have none.
        for code in ["FRA", "ZAF", "CHN", "SAU", "PRK"] {
            let (_, w) = play(code, 2000);
            if opening_of(&w.player).is_none() {
                assert!(w.first_situation().is_none(), "{code}");
                assert!(w.st().decisions.is_empty(), "{code}");
            }
            for (id, ledger) in &w.st().stories.nations {
                assert!(
                    id == &w.player || ledger.runs.iter().all(|r| !opens_the_campaign(&r.chain))
                );
            }
        }
    }
    #[test]
    fn each_first_answer_leads_to_the_bill_that_remembers_it() {
        let mut told = std::collections::BTreeSet::new();
        for option in 0..4 {
            let (content, mut w) = play("GBR", 2000);
            let decision = first(&w);
            w.issue(
                &content,
                Action::Strategy {
                    action: StrategyAction::ResolveDecision { decision, option },
                },
            )
            .unwrap();
            let bill = (0..60).find_map(|_| {
                w.advance(&content, DaySpan::new(1)).unwrap();
                let d = w
                    .st()
                    .decisions
                    .iter()
                    .find(|d| d.event.ends_with(":bill"))?;
                Some((w.day.units(), w.decision_card(&content, d)?.text))
            });
            let (day, text) = bill.expect("the bill comes");
            assert!((30..=45).contains(&day), "day {day}");
            told.insert(text);
        }
        assert_eq!(told.len(), 4, "each answer is remembered in its own words");
    }
    #[test]
    fn a_campaign_with_a_first_situation_saves_and_replays() {
        let (content, mut w) = play("GBR", 2000);
        let (_, twin) = play("GBR", 2000);
        assert_eq!(
            w.hash(),
            twin.hash(),
            "the same seed opens the same campaign"
        );
        let answer = StrategyAction::ResolveDecision {
            decision: first(&w),
            option: 1,
        };
        w.issue(&content, Action::Strategy { action: answer })
            .unwrap();
        w.advance(&content, DaySpan::new(50)).unwrap();
        let place = std::env::temp_dir().join(format!("opening-{}.json", std::process::id()));
        crate::persistence::save(&place, &w, &content).unwrap();
        let back = crate::persistence::load(&place, &content).unwrap();
        std::fs::remove_file(&place).unwrap();
        assert_eq!(back.hash(), w.hash());
        let again = crate::persistence::replay(&back, &content).unwrap();
        assert_eq!(again.hash(), w.hash());
    }
    #[test]
    fn the_first_card_takes_no_room_from_the_first_year() {
        let (_, w) = play("GBR", 2000);
        assert!(w.ledger(&w.player).unwrap().shown.is_empty());
    }
    #[test]
    fn a_first_situation_never_begins_by_a_roll() {
        let content = Content::grand_strategy_bundled().unwrap();
        for seed in 0..12 {
            let mut w = World::new(&content, CountryId("GBR".into()), seed).unwrap();
            let me = w.player.clone();
            *w.ledger_mut(&me) = StoryLedger::default();
            for day in (50..6_000).step_by(30) {
                w.day = CampaignDay::new(day);
                w.start_story(&content, &me);
                let l = w.ledger_mut(&me);
                assert!(l.runs.iter().all(|r| !opens_the_campaign(&r.chain)));
                l.runs.clear();
            }
        }
    }
}
