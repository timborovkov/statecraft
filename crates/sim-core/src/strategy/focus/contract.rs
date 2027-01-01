//! What parties that govern together have agreed on.
//!
//! In every country where an elected government rests on two or more parties, the partners write
//! up to four focuses into a contract. These are cheaper, and finishing them builds trust. Work
//! that nobody agreed on uses trust up, and partners who trust nobody any more stop it. A
//! government of other parties writes a contract of its own. Nothing here knows a country or a
//! party by name. The figures are game design.
use super::*;
use crate::PartyId;

/// Points in a contract, and the days in which partners write it.
pub const CONTRACT_POINTS: usize = 4;
const TALKS: u32 = 120;
/// Influence that an agreed focus saves, and the least that any focus costs.
const AGREED: i32 = 10;
const LEAST: i32 = 5;
const OPENING: i32 = 50;
const KEPT: i32 = 15;
/// Trust that great and smaller work costs which is not in the contract.
const GREAT: i32 = 8;
const SMALL: i32 = 3;
/// Trust from which a government works well, and below which it works badly or not at all.
const WELL: i32 = 65;
const BADLY: i32 = 35;
const STUCK: i32 = 10;
const SOURCE: &str = "Coalition partners";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Contract {
    /// The parties that signed, in alphabetical order.
    pub partners: Vec<PartyId>,
    pub signed: CampaignDay,
    pub points: Vec<String>,
    pub trust: i32,
}
impl Contract {
    pub fn talks_end(&self) -> CampaignDay {
        CampaignDay::new(self.signed.units() + TALKS)
    }
}
impl World {
    /// The parties of an elected government, if there is more than one.
    fn partners(&self, id: &CountryId) -> Option<Vec<PartyId>> {
        self.politics_of(id).filter(|p| p.regime.competitive())?;
        let c = self.countries.get(id)?;
        let all: BTreeSet<_> = c.coalition.iter().chain([&c.ruling_party]).collect();
        (all.len() > 1).then(|| all.into_iter().cloned().collect())
    }
    pub fn contract(&self, id: &CountryId) -> Option<&Contract> {
        self.partners(id)?;
        self.focus_record(id)?.contract.as_ref()
    }
    fn agreed(&self, id: &CountryId, focus: &str) -> bool {
        self.contract(id)
            .is_some_and(|c| c.points.iter().any(|p| p == focus))
    }
    /// Influence after what partners agreed on.
    pub(super) fn contract_price(&self, id: &CountryId, f: &NationalFocus, influence: i32) -> i32 {
        if self.agreed(id, f.id) {
            influence.min((influence - AGREED).max(LEAST))
        } else {
            influence
        }
    }
    fn trust_cost(&self, id: &CountryId, f: &NationalFocus) -> i32 {
        match self.contract(id) {
            Some(_) if self.agreed(id, f.id) => 0,
            Some(_) if f.is_great() => GREAT,
            Some(_) => SMALL,
            None => 0,
        }
    }
    /// What the partners say to a focus, for the price and the order.
    pub fn contract_lines(&self, id: &CountryId, f: &NationalFocus) -> Vec<String> {
        let Some(c) = self.contract(id) else {
            return vec![];
        };
        if self.agreed(id, f.id) {
            return vec![format!(
                "In the coalition contract: −{AGREED} influence, and +{KEPT} trust when it is done"
            )];
        }
        vec![format!(
            "Not in the coalition contract: −{} trust between the partners, {} today",
            self.trust_cost(id, f),
            c.trust
        )]
    }
    /// Why the partners stop a focus, if they do.
    pub(super) fn contract_stops(&self, id: &CountryId, f: &NationalFocus) -> Option<String> {
        let c = self.contract(id)?;
        let stopped = !self.agreed(id, f.id) && f.is_great() && c.trust < STUCK;
        stopped.then(|| {
            format!("The coalition partners agree to nothing large outside the contract until trust reaches {STUCK}. It is {} now.", c.trust)
        })
    }
    pub(super) fn contract_begun(&mut self, id: &CountryId, f: &NationalFocus) {
        let cost = self.trust_cost(id, f);
        self.trust_moves(id, -cost);
    }
    pub(super) fn contract_done(&mut self, id: &CountryId, focus: &str) {
        if self.agreed(id, focus) {
            self.trust_moves(id, KEPT);
        }
    }
    /// True if there are partners whose trust can change.
    pub(super) fn trust_moves(&mut self, id: &CountryId, by: i32) -> bool {
        if self.contract(id).is_none() {
            return false;
        }
        if let Some(c) = &mut self.focus_record_mut(id).contract {
            c.trust = (c.trust + by).clamp(0, 100);
        }
        self.trust_felt(id);
        true
    }
    fn trust_effects(&self, id: &CountryId) -> (i32, i32) {
        match self.contract(id).map(|c| c.trust) {
            Some(t) if t >= WELL => (2, 0),
            Some(t) if t < STUCK => (-4, -1),
            Some(t) if t < BADLY => (-2, 0),
            _ => (0, 0),
        }
    }
    fn trust_felt(&mut self, id: &CountryId) {
        let (influence, mood) = self.trust_effects(id);
        let n = self.nation_mut(id);
        n.set_modifier(SOURCE, EffectKind::InfluenceGain, influence);
        n.set_modifier(SOURCE, EffectKind::PublicMood, mood);
    }
    /// What trust of this height means from month to month.
    pub fn trust_text(&self, content: &Content, id: &CountryId) -> String {
        let (influence, mood) = self.trust_effects(id);
        let all = [
            (EffectKind::InfluenceGain, influence),
            (EffectKind::PublicMood, mood),
        ];
        let all = all.map(|(kind, amount)| {
            (amount != 0).then(|| {
                let effect = Effect {
                    kind,
                    amount,
                    days: None,
                    target: None,
                };
                self.effect_text(content, id, &effect)
            })
        });
        let all: Vec<_> = all.into_iter().flatten().collect();
        if all.is_empty() {
            "The partners work together as usual".into()
        } else {
            all.join(", ")
        }
    }
    pub(super) fn contract_terms(
        &self,
        content: &Content,
        id: &CountryId,
        focus: &str,
        set: bool,
    ) -> Result<Quote, String> {
        let c = (self.contract(id))
            .ok_or("Only an elected government of two or more parties has a coalition contract.")?;
        if self.day >= c.talks_end() {
            return Err(
                "The coalition contract is signed. Another government can write a new one.".into(),
            );
        }
        let plan = self
            .focus_plan(id)
            .ok_or("This government has no national plan.")?;
        let f = plan.focus(focus).ok_or("Unknown focus.")?;
        let inside = self.agreed(id, focus);
        if !set {
            // What was begun at the partners' price keeps its place.
            return match self.focus_status(content, id, focus) {
                _ if !inside => Err("It is not in the contract.".into()),
                FocusStatus::Done(_) | FocusStatus::Running(..) | FocusStatus::Paused(..) => {
                    Err("It was begun under the contract and stays in it.".into())
                }
                _ => Ok(Quote::default()),
            };
        }
        if inside {
            return Err("It is in the contract already.".into());
        }
        if f.is_mission() {
            return Err("Missions are not agreed on. They are reached or missed.".into());
        }
        match self.focus_status(content, id, focus) {
            FocusStatus::Done(_) => return Err("Already completed.".into()),
            FocusStatus::Running(..) => return Err("Already under way.".into()),
            FocusStatus::Closed(why) => return Err(why),
            _ => {}
        }
        if c.points.len() >= CONTRACT_POINTS {
            return Err(format!(
                "The contract has {CONTRACT_POINTS} points already."
            ));
        }
        if let Some(r) = plan.rivals(focus).iter().find(|r| self.agreed(id, r)) {
            return Err(format!(
                "It contradicts {}.",
                self.focus_title(content, id, r)
            ));
        }
        let mut q = Quote::default();
        q.lines.push(format!(
            "−{AGREED} influence when it begins, +{KEPT} trust when it is done. Point {} of {CONTRACT_POINTS}",
            c.points.len() + 1
        ));
        Ok(q)
    }
    /// The government writes a focus in or strikes it out, and the country hears of it.
    pub(super) fn contract_agree(
        &mut self,
        content: &Content,
        id: &CountryId,
        focus: &str,
        set: bool,
    ) {
        self.contract_apply(id, focus, set);
        let title = self.focus_title(content, id, focus);
        let done = if set { "Written into" } else { "Struck out of" };
        self.event(
            id,
            false,
            format!("{done} the coalition contract: {title}."),
        );
    }
    fn contract_apply(&mut self, id: &CountryId, focus: &str, set: bool) {
        if let Some(c) = &mut self.focus_record_mut(id).contract {
            c.points.retain(|p| p != focus);
            if set {
                c.points.push(focus.into());
            }
        }
    }
    /// A government of other parties begins talks of its own; trust heals slowly.
    pub(super) fn contract_daily(&mut self, id: &CountryId) {
        let partners = self.partners(id);
        let old = self.focus_record(id).and_then(|r| r.contract.as_ref());
        if old.map(|c| &c.partners) != partners.as_ref() {
            let signed = self.day;
            let end = CampaignDay::new(signed.units() + TALKS);
            let new = partners.map(|partners| Contract {
                partners,
                signed,
                points: vec![],
                trust: OPENING,
            });
            let told = id == &self.player && signed.units() > 0 && new.is_some();
            self.focus_record_mut(id).contract = new;
            self.trust_felt(id);
            if told {
                let text = format!(
                    "New coalition partners: up to {CONTRACT_POINTS} focuses can be written into their contract until {}.",
                    crate::date(end)
                );
                self.event(id, false, text);
            }
        } else if self.day.units() % 30 == 2 && self.contract(id).is_some_and(|c| c.trust < OPENING)
        {
            self.trust_moves(id, 1);
        }
    }
    /// Computer governments agree on what they would like best and can begin soon.
    pub(super) fn contract_ai(&mut self, content: &Content, id: &CountryId) {
        let open = |w: &Self| {
            w.contract(id)
                .is_some_and(|c| c.points.len() < CONTRACT_POINTS && w.day < c.talks_end())
        };
        let Some(plan) = self.focus_plan(id).filter(|_| open(self)) else {
            return;
        };
        let mut all: Vec<_> = (plan.focuses.iter())
            .filter(|f| self.contract_terms(content, id, f.id, true).is_ok())
            .map(|f| {
                let soon = self.focus_status(content, id, f.id) == FocusStatus::Open;
                let like = self.focus_taste(content, id, f) + self.focus_whim(id, f.id);
                let wait = if soon {
                    0
                } else {
                    25 + plan.depth(f.id) as i32 * 6
                };
                (wait - like, f.id)
            })
            .collect();
        all.sort();
        for (_, focus) in all {
            if !open(self) {
                break;
            }
            if self.contract_terms(content, id, focus, true).is_ok() {
                self.contract_apply(id, focus, true);
            }
        }
    }
    pub(super) fn contract_sound(&self, id: &CountryId, c: &Contract) -> bool {
        let sorted = c.partners.windows(2).all(|w| w[0] < w[1]) && c.partners.len() > 1;
        let plan = self.focus_plan(id);
        let once = c.points.iter().collect::<BTreeSet<_>>().len() == c.points.len();
        sorted
            && once
            && c.signed <= self.day
            && c.points.len() <= CONTRACT_POINTS
            && (0..=100).contains(&c.trust)
            // A plan of parts may have given up a point since.
            && (plan.is_some() || c.points.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Content;

    fn start(player: &str) -> (Content, World) {
        let content = Content::grand_strategy_world().unwrap();
        let world = World::new(&content, CountryId(player.into()), 2000).unwrap();
        (content, world)
    }
    #[test]
    fn every_government_of_several_parties_writes_a_contract() {
        let (content, mut world) = start("NLD");
        let ids: Vec<_> = world.countries.keys().cloned().collect();
        // On the first day already, before anything has happened.
        assert_eq!(world.day.units(), 0);
        let mut with = vec![];
        for id in &ids {
            let several = world.partners(id).is_some();
            assert_eq!(world.contract(id).is_some(), several, "{}", id.0);
            world.contract_ai(&content, id);
            let Some(c) = world.contract(id).cloned() else {
                let f = &world.focus_plan(id).unwrap().focuses[0];
                assert!(world.contract_lines(id, f).is_empty());
                continue;
            };
            with.push(id.0.clone());
            assert_eq!(c.points.len(), CONTRACT_POINTS, "{}", id.0);
            let plan = world.focus_plan(id).unwrap();
            for p in &c.points {
                let f = plan.focus(p).unwrap();
                let (agreed, _) = world.focus_price(id, f);
                world.contract_apply(id, p, false);
                let (usual, _) = world.focus_price(id, f);
                world.contract_apply(id, p, true);
                assert!(
                    agreed < usual && agreed > 0,
                    "{}: {p} {agreed} {usual}",
                    id.0
                );
            }
        }
        println!("{} coalitions: {}", with.len(), with.join(" "));
        assert!(with.len() >= 20 && with.len() < ids.len());
        world.validate(&content).unwrap();
    }
    #[test]
    fn a_player_writes_the_contract_by_order() {
        let (content, mut world) = start("DEU");
        let me = world.player.clone();
        let open =
            |f: &&NationalFocus| world.focus_status(&content, &me, f.id) == FocusStatus::Open;
        let plan = world.focus_plan(&me).unwrap();
        let focus = plan.focuses.iter().find(open).unwrap().id.to_string();
        for set in [true, false, true] {
            let order = crate::strategy::FocusOrder::Agree {
                focus: focus.clone(),
                set,
            };
            let action = crate::strategy::StrategyAction::Focus(order);
            world
                .issue(&content, crate::Action::Strategy { action })
                .unwrap();
            assert_eq!(world.agreed(&me, &focus), set);
        }
        // Begun at the partners' price, it cannot make room for another one.
        let begin = crate::strategy::FocusOrder::Start {
            focus: focus.clone(),
        };
        let action = crate::strategy::StrategyAction::Focus(begin);
        world
            .issue(&content, crate::Action::Strategy { action })
            .unwrap();
        assert!(world.contract_terms(&content, &me, &focus, false).is_err());
    }
    #[test]
    fn trust_is_used_up_and_earned_and_ends_with_the_government() {
        let (content, mut world) = start("NLD");
        let me = world.player.clone();
        world.focus_daily(&content, std::slice::from_ref(&me));
        world.contract_ai(&content, &me);
        let plan = world.focus_plan(&me).unwrap();
        let point = world.contract(&me).unwrap().points[0].clone();
        let other = plan
            .focuses
            .iter()
            .find(|f| f.is_great() && !f.is_mission() && !world.agreed(&me, f.id));
        let other = *other.unwrap();
        let trust = |w: &World| w.contract(&me).unwrap().trust;
        world.contract_begun(&me, &other);
        assert_eq!(trust(&world), OPENING - GREAT);
        world.contract_begun(&me, plan.focus(&point).unwrap());
        assert_eq!(trust(&world), OPENING - GREAT);
        world.contract_done(&me, &point);
        assert_eq!(trust(&world), OPENING - GREAT + KEPT);
        assert!(world.contract_stops(&me, &other).is_none());
        world.trust_moves(&me, -100);
        assert!(world.contract_stops(&me, &other).is_some());
        assert!(
            world
                .contract_stops(&me, plan.focus(&point).unwrap())
                .is_none()
        );
        world.validate(&content).unwrap();
        // One party alone needs no contract.
        let lead = world.countries[&me].ruling_party.clone();
        world.countries.get_mut(&me).unwrap().coalition = vec![lead];
        world.focus_daily(&content, std::slice::from_ref(&me));
        assert!(world.contract(&me).is_none());
        assert_eq!(world.focus_record(&me).unwrap().contract, None);
        world.validate(&content).unwrap();
    }
}
