//! Bargaining over a treaty. A partner that gains little by the player's draft asks for
//! what it needs most. The player can take that, walk away or hold firm; holding firm
//! brings the old draft, a smaller last demand, or the end of the talks.
use super::super::views::name;
use super::*;

/// A partner this pleased with a draft signs it at once.
pub const EAGER: i32 = 8;
/// Days before a government that left the table listens again.
const OFFENDED: u32 = 60;
/// The most an opening demand may cost the player, in treaty points.
const DEAREST: i32 = 20;
/// Public debt, in basis points of GDP, that leaves a government little room.
const HEAVY_DEBT: i64 = 6000;
const HOLD_INFLUENCE: i32 = 4;
/// What it costs to take a counter-offer, as a new draft would.
const TAKE_INFLUENCE: i32 = 3;

/// Why a government asks for an article, to follow "It says that".
fn need(content: &Content, article: &TreatyArticle) -> String {
    use TreatyArticle as A;
    match article {
        A::TradeAccess => "its exporters need your market",
        A::MilitaryTransit => "its forces need a safe road",
        A::BasingRights => "its fleet and air force need a harbour with friends",
        A::Investment => "its industry is short of capital",
        A::TechnologySharing => "its engineers have to catch up",
        A::ArmsSales => "its forces need better equipment",
        A::EnergySupply => "it cannot count on its present energy suppliers",
        A::DebtRelief => "its debts leave no room for anything else",
        A::JointResearch => "its laboratories cannot pay for this alone",
        A::IntelligenceSharing => "it is afraid of what it does not see coming",
        A::Extradition => "too many wanted people live under your protection",
        A::PoliticalReform => "its public will not accept your present system",
        A::CouncilSupport => "it needs your vote in the council",
        A::Favour => "it wants to be able to call on you one day",
        A::Cash { .. } => "somebody has to pay for all this",
        A::NonInterference { state } | A::SphereRecognition { state } => {
            let place = super::super::views::target_name(content, state);
            return format!("your influence in {place} goes too far");
        }
        A::Trade(_) => "its producers press for better terms",
        A::Nuclear(_) => "it worries about nuclear weapons",
    }
    .into()
}
fn mirrored(d: &TreatyDraft) -> TreatyDraft {
    TreatyDraft {
        give: d.want.clone(),
        want: d.give.clone(),
        ..d.clone()
    }
}
/// What `theirs` asks beyond `yours`; the first is their demand, the second what they
/// no longer promise.
fn changes(yours: &TreatyDraft, theirs: &TreatyDraft) -> (Vec<TreatyArticle>, Vec<TreatyArticle>) {
    let beyond = |a: &[TreatyArticle], b: &[TreatyArticle]| {
        a.iter().filter(|x| !b.contains(x)).cloned().collect()
    };
    (
        beyond(&theirs.want, &yours.give),
        beyond(&yours.want, &theirs.give),
    )
}

impl World {
    /// The draft with one more article for them: what they want most and can still get.
    fn greedy_counter(
        &self,
        content: &Content,
        me: &CountryId,
        them: &CountryId,
        draft: &TreatyDraft,
    ) -> Option<TreatyDraft> {
        if draft.give.len() >= MAX_ARTICLES {
            return None;
        }
        (self.treaty_wishes(content, me, them).into_iter())
            // Only a government deep in debt thinks of its debts first.
            .filter(|(x, _)| {
                *x != TreatyArticle::DebtRelief || self.debt_share(content, them) >= HEAVY_DEBT
            })
            // Nobody opens with a demand that no government could meet for a small treaty.
            .filter(|(x, _)| {
                !matches!(
                    x,
                    TreatyArticle::Nuclear(_) | TreatyArticle::PoliticalReform
                ) && self.article_points(content, me, them, x, true) >= -DEAREST
            })
            .filter(|(x, _)| {
                let known = draft.give.iter().chain(&draft.want);
                known.clone().all(|y| y.kind() != x.kind())
            })
            .map(|(x, _)| {
                let mut d = draft.clone();
                d.give.push(x);
                d
            })
            .find(|d| self.they_sign(content, me, them, d))
    }
    fn they_sign(
        &self,
        content: &Content,
        me: &CountryId,
        them: &CountryId,
        d: &TreatyDraft,
    ) -> bool {
        self.treaty_legal(content, me, them, d).is_ok()
            && self.treaty_acceptance(content, me, them, d).accepted()
            && self.treaty_cash(content, me, them, d).0
                <= self.countries[me].available_cash().0.max(0)
    }
    /// Answer the player's draft with one of their own. False when they have nothing to
    /// add, so that the draft is simply signed or refused.
    pub(super) fn bargain_back(
        &mut self,
        content: &Content,
        me: &CountryId,
        them: &CountryId,
        draft: &TreatyDraft,
    ) -> bool {
        let counter = self
            .greedy_counter(content, me, them, draft)
            .or_else(|| self.treaty_counter(content, me, them, draft));
        let Some(counter) = counter else {
            return false;
        };
        self.lay_counter(content, me, them, draft, &counter, 1);
        true
    }
    fn lay_counter(
        &mut self,
        content: &Content,
        me: &CountryId,
        them: &CountryId,
        yours: &TreatyDraft,
        counter: &TreatyDraft,
        round: u8,
    ) {
        let expires = CampaignDay::new(self.day.units() + OFFER_DAYS);
        let state = self.st_mut();
        let id = state.allocate();
        state.statecraft.offers.push(StatecraftOffer {
            id,
            from: them.clone(),
            kind: StatecraftOfferKind::Counter {
                draft: mirrored(counter),
                yours: yours.clone(),
                round,
            },
            expires,
        });
        self.set_cooldown(me, them, 20);
        let text = if round == 1 {
            format!("{} bargains over your treaty draft.", name(content, them))
        } else {
            format!(
                "{} names its last terms for the treaty.",
                name(content, them)
            )
        };
        self.event(me, true, text);
    }
    fn counter_words(
        &self,
        content: &Content,
        them: &CountryId,
        yours: &TreatyDraft,
        theirs: &TreatyDraft,
    ) -> String {
        let them = name(content, them);
        let (asks, withholds) = changes(yours, theirs);
        let list = |list: &[TreatyArticle]| {
            and_list(
                &(list.iter())
                    .map(|x| article_text(content, x).to_lowercase_first())
                    .collect::<Vec<_>>(),
            )
        };
        let mut words = match asks.first() {
            Some(first) => format!(
                "{them} asks for {}. It says that {}.",
                list(&asks),
                need(content, first)
            ),
            None => String::new(),
        };
        if !withholds.is_empty() {
            let also = if words.is_empty() { "" } else { " " };
            words += &format!("{also}It will not promise {}.", list(&withholds));
        }
        if words.is_empty() {
            words = format!("{them} wants the same treaty on other terms.");
        }
        words
    }
    /// What a counter-offer on the desk changes and why they say they need it.
    pub fn counter_reason(&self, content: &Content, offer: &StatecraftOffer) -> Option<String> {
        let StatecraftOfferKind::Counter { draft, yours, .. } = &offer.kind else {
            return None;
        };
        Some(self.counter_words(content, &offer.from, yours, draft))
    }
    fn counter_on_desk(&self, offer: u64) -> Result<(CountryId, TreatyDraft, u8), String> {
        let offer = (self.sc().offers.iter())
            .find(|o| o.id == offer)
            .ok_or("That offer has been withdrawn.")?;
        match &offer.kind {
            StatecraftOfferKind::Counter { yours, round, .. } => {
                Ok((offer.from.clone(), yours.clone(), *round))
            }
            _ => Err("There is no draft of yours to hold on to.".into()),
        }
    }
    /// Percent risk that they leave when the player will not move.
    fn walkout_risk(&self, content: &Content, them: &CountryId, yours: &TreatyDraft) -> i32 {
        let score = self
            .treaty_acceptance(content, &self.player, them, yours)
            .score();
        if score >= 0 {
            (15 - score).clamp(5, 15)
        } else {
            (20 - score).clamp(20, 75)
        }
    }
    pub(super) fn haggle_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        offer: u64,
    ) -> Result<Quote, String> {
        if actor != &self.player {
            return Err("This offer belongs to another government.".into());
        }
        let (them, yours, round) = self.counter_on_desk(offer)?;
        let who = name(content, &them);
        if round > 1 {
            return Err(format!("{who} has named its last terms."));
        }
        self.treaty_legal(content, actor, &them, &yours)?;
        let word = match self.walkout_risk(content, &them, &yours) {
            ..=15 => {
                format!("Your ambassador thinks that {who} will probably give way if you hold firm")
            }
            16..=40 => format!("If you hold firm, {who} may come down or leave the table"),
            _ => format!("Risky: if you hold firm, {who} is likely to leave the table"),
        };
        Ok(Quote {
            influence: HOLD_INFLUENCE,
            lines: vec![
                word,
                format!("If they leave: −4 opinion, and no new talks for {OFFENDED} days"),
            ],
            ..Default::default()
        })
    }
    pub(super) fn counter_influence() -> i32 {
        TAKE_INFLUENCE
    }
    /// Refuse to move, and see what they do.
    pub(super) fn hold_firm(&mut self, content: &Content, me: &CountryId, offer: u64) {
        let Ok((them, yours, _)) = self.counter_on_desk(offer) else {
            return;
        };
        let who = name(content, &them);
        let leaves =
            self.roll(&format!("haggle:{offer}"), 100) < self.walkout_risk(content, &them, &yours);
        self.sc_mut().offers.retain(|o| o.id != offer);
        if !leaves {
            if self.they_sign(content, me, &them, &yours) {
                self.event(me, true, format!("{who} gives way and signs your draft."));
                self.sign_treaty(content, me, &them, &yours);
                self.set_cooldown(me, &them, 45);
                return;
            }
            if let Some(last) = self.treaty_counter(content, me, &them, &yours) {
                self.lay_counter(content, me, &them, &yours, &last, 2);
                return;
            }
        }
        self.st_mut().shift_opinion(me, &them, -4);
        self.set_cooldown(me, &them, OFFENDED);
        self.event(
            me,
            true,
            format!("{who} leaves the table. The treaty is off."),
        );
    }
}
