//! Standing instructions: small matters that the foreign minister settles for the player.
//!
//! Only papers that would wait in the tray are ever settled this way, so nothing that is
//! worth stopping the clock for passes the player by. The minister follows one rule for
//! each kind of matter, gives every order through the same path as the player, and reports
//! what was done and why. Without instructions nothing is settled.
use super::super::views::name;
use super::*;

simple_enum!(
    /// A kind of small matter the player can leave to the foreign minister.
    Errand {
        Treaties => "Small treaties and pacts",
        Visits => "Visits and embassies",
        Incidents => "Everyday embassy matters",
        Loans => "Small loans",
        Votes => "Routine votes"
    }
);
/// Opinion of a government from which the minister lends to it.
const LEND_AT: i32 = 25;
/// How every report of the minister begins.
pub const MINISTER_REPORTS: &str = "On your standing instructions, the foreign minister ";

impl Errand {
    /// The rule the minister follows, told to the player before the instruction is given.
    pub fn rule(self) -> &'static str {
        match self {
            Self::Treaties => {
                "Signs when the terms are worth it to us, by the same reckoning other governments use. Declines otherwise."
            }
            Self::Visits => {
                "Accepts from governments we are on fair terms with. Declines otherwise."
            }
            Self::Incidents => "Takes the answer that costs nothing and does the least harm.",
            Self::Loans => {
                "Lends to governments we think well of (opinion 25 or more). Declines otherwise."
            }
            Self::Votes => "Votes as our interests in the matter say.",
        }
    }
}
impl StrategyAction {
    /// Whether this is an order the minister can give for the player. Only these stand in
    /// the journal as automatic orders of the player's own government.
    pub(crate) fn settles_an_errand(&self) -> bool {
        matches!(
            self,
            Self::Respond { .. }
                | Self::Finance(FinanceOrder::AnswerLoan { .. })
                | Self::Statecraft(
                    StatecraftOrder::AnswerOffer { .. }
                        | StatecraftOrder::Embassy(EmbassyOrder::Settle { .. })
                        | StatecraftOrder::Organisation(OrgOrder::Vote { .. })
                )
        )
    }
}
/// What to do with one paper, and how the minister reports it.
struct Settled {
    order: StrategyAction,
    report: String,
}
fn settled(order: StrategyAction, report: String) -> Settled {
    Settled { order, report }
}
/// The weightiest reason that points the way the answer went.
fn because(a: &Acceptance) -> String {
    let yes = a.accepted();
    (a.reasons.iter())
        .filter(|(_, v)| (*v > 0) == yes && *v != 0)
        .max_by_key(|(_, v)| v.abs())
        .map_or(String::new(), |(text, v)| {
            format!(
                " What weighed most: “{text}” ({}).",
                super::super::views::signed(i64::from(*v))
            )
        })
}
const fn verdict(yes: bool) -> &'static str {
    if yes { "accepted" } else { "declined" }
}

impl World {
    /// Whether the minister settles this kind of small matter.
    pub fn delegated(&self, errand: Errand) -> bool {
        self.sc().standing.contains(&errand)
    }
    /// The kind of small matter an offer belongs to, if it can wait at all.
    pub fn offer_errand(&self, content: &Content, o: &StatecraftOffer) -> Option<Errand> {
        match o.kind {
            _ if !self.offer_can_wait(content, o) => None,
            StatecraftOfferKind::Treaty(_) => Some(Errand::Treaties),
            StatecraftOfferKind::Embassy(_) => Some(Errand::Visits),
            _ => None,
        }
    }
    pub(super) fn instruct(&mut self, id: &CountryId, errand: Errand, on: bool) {
        let list = &mut self.sc_mut().standing;
        if on {
            list.insert(errand);
        } else {
            list.remove(&errand);
        }
        let text = if on {
            format!(
                "The foreign minister now settles: {}.",
                errand.label().to_lowercase()
            )
        } else {
            format!("You decide again on: {}.", errand.label().to_lowercase())
        };
        self.event(id, false, text);
    }
    /// The minister works through the tray. A paper whose answer is not possible today
    /// stays there for the player.
    pub(super) fn settle_errands(&mut self, content: &Content) {
        if self.sc().standing.is_empty() {
            return;
        }
        let me = self.player.clone();
        for work in self.errands(content) {
            if self.ai_order(content, &me, work.order) {
                self.event(&me, false, format!("{MINISTER_REPORTS}{}", work.report));
            }
        }
    }
    fn errands(&self, content: &Content) -> Vec<Settled> {
        let me = &self.player;
        let craft = StrategyAction::Statecraft;
        let mut out = vec![];
        if self.delegated(Errand::Treaties) {
            let light = self.st().proposals.iter();
            for p in light.filter(|p| self.proposal_can_wait(content, p)) {
                let ProposalKind::Pact(pact) = p.kind else {
                    continue;
                };
                let view = self.pact_acceptance(content, &p.from, me, pact);
                let accept = view.accepted();
                out.push(settled(
                    StrategyAction::Respond {
                        proposal: p.id,
                        accept,
                    },
                    format!(
                        "{} the {} offered by {}.{}",
                        verdict(accept),
                        pact.label().to_lowercase(),
                        name(content, &p.from),
                        because(&view)
                    ),
                ));
            }
        }
        for o in &self.sc().offers {
            let errand = self.offer_errand(content, o);
            if !errand.is_some_and(|e| self.delegated(e)) {
                continue;
            }
            let them = name(content, &o.from);
            let (accept, what, why) = match &o.kind {
                StatecraftOfferKind::Treaty(draft) => {
                    let view = self.treaty_acceptance(content, &o.from, me, draft);
                    (view.accepted(), "a treaty", because(&view))
                }
                StatecraftOfferKind::Embassy(EmbassyOffer::Visit) => {
                    let view = self.visit_answer(content, &o.from, me);
                    (view.accepted(), "a state visit", because(&view))
                }
                StatecraftOfferKind::Embassy(EmbassyOffer::Raise(level)) => {
                    let view = self.raise_answer(content, &o.from, me, *level);
                    (view.accepted(), "closer relations", because(&view))
                }
                _ => continue,
            };
            out.push(settled(
                craft(StatecraftOrder::AnswerOffer {
                    offer: o.id,
                    accept,
                }),
                format!("{} {what} proposed by {them}.{why}", verdict(accept)),
            ));
        }
        if self.delegated(Errand::Incidents) {
            for t in (self.em().troubles.iter()).filter(|t| self.trouble_can_wait(content, t)) {
                let option = self.quiet_answer(t);
                let Some(answer) = t.answers(me).get(option) else {
                    continue;
                };
                out.push(settled(
                    craft(StatecraftOrder::Embassy(EmbassyOrder::Settle {
                        trouble: t.id,
                        option,
                    })),
                    format!(
                        "chose “{}” in the matter {}with {}.",
                        answer.label,
                        t.about().map_or(String::new(), |a| format!("of {a} ")),
                        name(content, t.other(me))
                    ),
                ));
            }
        }
        if self.delegated(Errand::Loans) {
            let asked = self.st().finance.requests.iter();
            for r in asked.filter(|r| self.loan_can_wait(content, r)) {
                let opinion = self.st().opinion(me, &r.from);
                let accept = opinion >= LEND_AT;
                out.push(settled(
                    StrategyAction::Finance(FinanceOrder::AnswerLoan {
                        request: r.id,
                        accept,
                    }),
                    format!(
                        "{} a request for a loan from {}. Relations stand at {}.",
                        verdict(accept),
                        name(content, &r.from),
                        super::super::views::signed(i64::from(opinion))
                    ),
                ));
            }
        }
        if self.delegated(Errand::Votes) {
            for (o, m) in self.org_player_votes() {
                if m.ballot.is_some() || !o.close() || !self.vote_can_wait(content, o, m) {
                    continue;
                }
                let view = self.org_stance(content, o, m, &me.0);
                let ballot = Self::org_ballot_at(view.score());
                out.push(settled(
                    craft(StatecraftOrder::Organisation(OrgOrder::Vote {
                        org: o.id,
                        motion: m.id,
                        ballot,
                    })),
                    format!(
                        "voted “{}” in the {}: {}.",
                        ballot.label(),
                        o.short,
                        m.kind.title(content)
                    ),
                ));
            }
        }
        out
    }
    /// The free answer that is expected to do the least harm. The last answer of every
    /// incident is free, and is what happens when nobody replies.
    fn quiet_answer(&self, t: &Trouble) -> usize {
        let me = &self.player;
        let worth = |o: &Outcome| {
            o.opinion + o.trust + o.network + 2 * o.prestige + 3 * o.approval - 5 * o.staff
        };
        let answers = t.answers(me);
        (0..answers.len())
            .filter(|i| answers[*i].influence <= 0 && answers[*i].cash <= 0)
            .max_by_key(|i| {
                let a = &answers[*i];
                let risk = a.gamble.map_or(0, |(_, good, bad)| {
                    let odds = self.trouble_odds(t, me, *i).unwrap_or(0);
                    worth(&good) * odds + worth(&bad) * (100 - odds)
                });
                (worth(&a.sure) * 100 + risk, std::cmp::Reverse(*i))
            })
            .unwrap_or(answers.len().saturating_sub(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// None of these gives no ground, so a matter left to the minister never comes back as
    /// a quarrel. Whoever changes a price or an answer sees here what the minister makes of it.
    #[test]
    fn the_minister_settles_every_small_matter_without_a_quarrel() {
        use TroubleKind as K;
        let content = Content::grand_strategy_bundled().unwrap();
        let world = World::new(&content, CountryId("BRA".into()), 1).unwrap();
        let (me, them) = (world.player.clone(), CountryId("PER".into()));
        let wanted = [
            (K::Accident, true, "Waive immunity and let the court decide"),
            (K::Accident, false, "Let the diplomat go"),
            (K::Crowd, true, "Close the shutters and wait"),
            (K::Crowd, false, "Wait until the crowd leaves"),
            (K::Microphones, true, "Remove them and say nothing"),
            (
                K::Microphones,
                false,
                "Apologise and blame a junior officer",
            ),
        ];
        let mut small = 0;
        for kind in K::ALL {
            for abroad in [true, false] {
                let (owner, host) = if abroad { (&me, &them) } else { (&them, &me) };
                let trouble = Trouble {
                    id: 1,
                    kind: *kind,
                    tale: None,
                    owner: owner.clone(),
                    host: host.clone(),
                    since: world.day,
                    expires: world.day,
                    matter: None,
                    cause: None,
                };
                if !world.trouble_can_wait(&content, &trouble) {
                    continue;
                }
                small += 1;
                let answer = trouble.answers(&me)[world.quiet_answer(&trouble)];
                let known = (wanted.iter()).find(|(k, a, _)| k == kind && *a == abroad);
                let (.., label) = known.expect("a new small matter");
                assert_eq!(answer.label, *label);
                assert!(answer.influence == 0 && answer.cash == 0, "{label}");
            }
        }
        assert_eq!(small, wanted.len());
    }
}
