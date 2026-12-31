//! Whether a vote is still open, and what a government can do when it is not.
//!
//! The player is only stopped for a vote that can still turn: by the delegation's own
//! ballot, or by winning over a few other members first. A settled vote waits in the
//! tray, where a public stand still earns friends and costs some.
use super::*;

/// Governments the player could win over before a vote; more would be a campaign.
pub const ORG_BARGAIN: usize = 3;
/// Opinion at which the player may well want to stop what helps a government.
const AT_ODDS: i32 = -10;
const STAND_COST: i32 = 8;
const STAND_FRIEND: i32 = 3;
const STAND_FOE: i32 = -2;
const STAND_FOR: i32 = 5;
const STAND_AGAINST: i32 = -7;

/// What the player can still change about a motion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VoteOutlook {
    /// The delegation's own ballot decides.
    Decides,
    /// It passes unless the delegation alone vetoes it.
    Veto,
    /// It falls the other way if these governments are won over as well.
    Open { support: bool, voters: Vec<String> },
    /// Nothing within reach changes it.
    Settled { passes: bool },
}
impl VoteOutlook {
    pub fn settled(&self) -> bool {
        matches!(self, Self::Settled { .. })
    }
}
impl World {
    pub(super) fn ballot_for(support: bool) -> Ballot {
        if support { Ballot::Yes } else { Ballot::No }
    }
    pub fn org_outlook(&self, content: &Content, o: &Organisation, m: &OrgMotion) -> VoteOutlook {
        let with = |ballot| {
            let mut trial = m.clone();
            trial.ballot = Some(ballot);
            self.org_tally(content, o, &trial)
        };
        let calm = with(Ballot::Abstain);
        let passes = calm.passes;
        if passes
            && calm.rule == OrgRule::Unanimity
            && with(Ballot::Yes).passes
            && !with(Ballot::No).passes
        {
            return VoteOutlook::Veto;
        }
        if with(Ballot::Yes).passes != passes || with(Ballot::No).passes != passes {
            return VoteOutlook::Decides;
        }
        // Which members one conversation would move, the weightiest first.
        let support = !passes;
        let push = if support { ORG_LOBBY } else { -ORG_LOBBY };
        let mut voters: Vec<&OrgSeat> = calm
            .seats
            .iter()
            .filter(|s| s.code != self.player.0)
            .filter(|s| {
                let spoken = |(a, v): &(CountryId, String)| a == &self.player && v == &s.code;
                !m.lobbied.iter().any(spoken)
            })
            .filter(|s| Self::org_ballot_at(s.reasons.score() + push) != s.ballot)
            .collect();
        voters.sort_by_key(|s| {
            // A veto has to go before anybody's yes helps.
            let veto = calm.rule == OrgRule::Unanimity && s.ballot == Ballot::No;
            (
                !(support && veto),
                std::cmp::Reverse(s.weight),
                s.code.clone(),
            )
        });
        let mut trial = m.clone();
        trial.ballot = Some(if support { Ballot::Yes } else { Ballot::No });
        let mut won = vec![];
        for s in voters.into_iter().take(ORG_BARGAIN) {
            nudge(
                trial.pressure.entry(s.code.clone()).or_insert(0),
                push,
                -48,
                48,
            );
            won.push(s.code.clone());
            if self.org_tally(content, o, &trial).passes != passes {
                return VoteOutlook::Open {
                    support,
                    voters: won,
                };
            }
        }
        VoteOutlook::Settled { passes }
    }
    /// Whether a vote may wait in the tray: nothing can turn it, or it passes without the
    /// player and punishes nobody and favours nobody the player is at odds with.
    pub fn vote_can_wait(&self, content: &Content, o: &Organisation, m: &OrgMotion) -> bool {
        use OrgMotionKind as K;
        let routine = || {
            let harsh = matches!(
                m.kind,
                K::Suspend { .. } | K::Expel { .. } | K::Sanction { .. }
            );
            let me = &self.player;
            let odds = m.kind.subject().is_some_and(|code| {
                code == me.0 || self.st().opinion(me, &CountryId(code.into())) <= AT_ODDS
            });
            !harsh && !odds
        };
        match self.org_outlook(content, o, m) {
            VoteOutlook::Settled { .. } => true,
            VoteOutlook::Veto | VoteOutlook::Open { support: false, .. } => routine(),
            VoteOutlook::Decides | VoteOutlook::Open { support: true, .. } => false,
        }
    }
    /// Who brought a motion, about whom, and since when the matter has been open.
    pub fn why_vote(&self, content: &Content, o: &Organisation, m: &OrgMotion) -> String {
        let who = m.sponsor.as_ref().map_or_else(
            || format!("The office of the {}", o.name),
            |s| {
                if s == &self.player.0 {
                    "Your government".into()
                } else {
                    target_name(content, s)
                }
            },
        );
        let mut text = format!("{who} put this to the vote.");
        if let Some(code) = m.kind.subject() {
            let them = target_name(content, code);
            if let Some(c) = o.candidate(code) {
                text.push_str(&format!(
                    " {them} has been an applicant since {}.",
                    spelled(c.since)
                ));
            }
            if matches!(
                m.kind,
                OrgMotionKind::Suspend { .. }
                    | OrgMotionKind::Expel { .. }
                    | OrgMotionKind::Sanction { .. }
            ) && let Some(cause) = self.grievance_between(content, m.sponsor.as_deref(), code)
            {
                text.push_str(&format!(" {cause}"));
            }
            if code != self.player.0 {
                text.push_str(&format!(
                    " {}",
                    self.standing(content, &CountryId(code.into()))
                ));
            }
        } else {
            text.push_str(&format!(
                " The {} has {} members, and the rule is {}.",
                o.short,
                o.members.len(),
                o.rule_for(&m.kind).label().to_lowercase()
            ));
        }
        with_articles(&text)
    }
    /// The worst thing two governments remember of each other.
    fn grievance_between(&self, content: &Content, a: Option<&str>, b: &str) -> Option<String> {
        let a = a?;
        let i = (self.sc().incidents.iter())
            .filter(|i| i.left < 0)
            .filter(|i| i.actor.0 == a && i.target.0 == b || i.actor.0 == b && i.target.0 == a)
            .min_by_key(|i| i.left)?;
        Some(format!(
            "{} remembers {}: “{}”.",
            target_name(content, a),
            spelled(i.day),
            i.text
        ))
    }
    /// Why the country itself has to decide about an organisation.
    pub fn why_home(&self, content: &Content, h: &OrgHomeVote) -> String {
        let Some(o) = self.sc().orgs.get(h.org) else {
            return String::new();
        };
        let text = match &h.matter {
            OrgHomeMatter::Join => format!(
                "The members of the {} have agreed to take your country in.{}",
                o.name,
                o.candidate(&h.who.0).map_or_else(String::new, |c| {
                    format!(" You have been an applicant since {}.", spelled(c.since))
                })
            ),
            OrgHomeMatter::Leave => format!("Your government gave notice to the {}.", o.name),
            OrgHomeMatter::Treaty { .. } => format!(
                "All {} members of the {} have to ratify the new treaty before it can take effect.",
                o.members.len(),
                o.name
            ),
        };
        let _ = content;
        with_articles(&text)
    }
    /// Members on one side of a motion that take note of a public stand, heaviest first.
    fn org_listeners(
        &self,
        content: &Content,
        o: &Organisation,
        m: &OrgMotion,
        ballot: Ballot,
    ) -> Vec<CountryId> {
        self.org_tally(content, o, m)
            .seats
            .iter()
            .filter(|s| s.ballot == ballot && s.code != self.player.0)
            .map(|s| CountryId(s.code.clone()))
            .filter(|c| self.countries.contains_key(c))
            .take(3)
            .collect()
    }
    pub(super) fn org_stand_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        (org, motion): (u64, u64),
        support: bool,
        q: &mut Quote,
    ) -> Result<(), String> {
        let o = self.org_full_seat(actor, org)?;
        let m = o.motion(motion).ok_or("That vote is over.")?;
        if actor != &self.player {
            return Err("Other governments vote on the day.".into());
        }
        if m.stand.is_some() {
            return Err("You have already taken a stand on this.".into());
        }
        if m.sponsor.as_ref() == Some(&actor.0) {
            return Err("Everybody knows where you stand on your own motion.".into());
        }
        if m.kind.subject() == Some(&actor.0) {
            return Err("Nobody votes on its own case.".into());
        }
        q.influence = STAND_COST;
        q.lines = vec![format!(
            "Your delegation votes {}",
            if support { "for it" } else { "against it" }
        )];
        let (with, against) = if support {
            (Ballot::Yes, Ballot::No)
        } else {
            (Ballot::No, Ballot::Yes)
        };
        for (side, v) in [(with, STAND_FRIEND), (against, STAND_FOE)] {
            let names: Vec<String> = self
                .org_listeners(content, o, m, side)
                .iter()
                .map(|c| name(content, c))
                .collect();
            if !names.is_empty() {
                q.lines.push(format!(
                    "{} opinion with {}",
                    crate::strategy::views::signed(i64::from(v)),
                    names.join(", ")
                ));
            }
        }
        if let Some(s) = m.kind.subject() {
            let v = if support == friendly(&m.kind) {
                STAND_FOR
            } else {
                STAND_AGAINST
            };
            if self.countries.contains_key(&CountryId(s.into())) {
                q.lines.push(format!(
                    "{} opinion with {}",
                    crate::strategy::views::signed(i64::from(v)),
                    target_name(content, s)
                ));
            }
        }
        Ok(())
    }
    pub(super) fn org_take_stand(
        &mut self,
        content: &Content,
        id: &CountryId,
        (org, motion): (u64, u64),
        support: bool,
    ) {
        let Some((o, m)) = self
            .sc()
            .orgs
            .get(org)
            .and_then(|o| Some((o.clone(), o.motion(motion)?.clone())))
        else {
            return;
        };
        let (with, against) = if support {
            (Ballot::Yes, Ballot::No)
        } else {
            (Ballot::No, Ballot::Yes)
        };
        let friends = self.org_listeners(content, &o, &m, with);
        let foes = self.org_listeners(content, &o, &m, against);
        for (list, text, v) in [
            (friends, "Stood with them in a vote", STAND_FRIEND),
            (foes, "Stood against them in a vote", STAND_FOE),
        ] {
            for c in list {
                self.incident(id, &c, text, v);
            }
        }
        let subject = m.kind.subject().map(|s| CountryId(s.into()));
        if let Some(s) = subject.filter(|s| self.countries.contains_key(s) && s != id) {
            if support == friendly(&m.kind) {
                self.incident(id, &s, "Spoke up for them", STAND_FOR);
            } else {
                self.incident(id, &s, "Spoke up against them", STAND_AGAINST);
            }
        }
        if let Some(m) = self
            .sc_mut()
            .orgs
            .get_mut(org)
            .and_then(|o| o.motions.iter_mut().find(|m| m.id == motion))
        {
            m.stand = Some(support);
            m.ballot = Some(Self::ballot_for(support));
        }
        let news = format!(
            "{} speaks {} in the {}: {}.",
            name(content, id),
            if support {
                "for a motion"
            } else {
                "against a motion"
            },
            o.name,
            m.kind.title(content)
        );
        self.world_news(&[id], &news);
    }
}
/// Whether a yes does the country in question a service.
fn friendly(kind: &OrgMotionKind) -> bool {
    !matches!(
        kind,
        OrgMotionKind::Suspend { .. }
            | OrgMotionKind::Expel { .. }
            | OrgMotionKind::Sanction { .. }
    )
}
