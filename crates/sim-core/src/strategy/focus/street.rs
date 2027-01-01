//! The street: reforms that take something from people build up pressure, until a crowd gathers.
//!
//! It works in every country where people may gather, by elections or by free unions. How much a
//! reform heats the street follows from whom it costs something and how much weight they have in
//! that country. When the pressure is high enough, the crowd turns against the latest reform. The
//! government can talk, wait or force it through, and each has a price. Nothing here knows a
//! country by name. The figures are game design.
use super::*;

/// Pressure at which a crowd gathers, and below which it goes home.
///
/// In campaigns of fifteen years a reform that costs people something comes every half year or
/// so. Higher limits than these were never reached in any of 174 countries.
pub const STREET_FILLS: i32 = 40;
const GOES_HOME: i32 = 20;
/// Weight of a group, in percent of all, for which one point of mood is one point of pressure.
const USUAL_WEIGHT: i32 = 12;
/// People blame more than they thank.
const BLAME: i32 = 3;
const COOLS: i32 = 1;
/// A crowd that is left alone: pressure a month, by whether the government is well liked.
const TIRES: i32 = 7;
const SWELLS: i32 = 3;
const LIKED: i32 = 45;
/// Days after which even an angry crowd gives up.
const LONGEST: u32 = 300;
const TALK_INFLUENCE: i32 = 25;
const TALK_INCOME: i32 = 3;
const FORCE_LEGITIMACY: i32 = 5;
const SOURCE: &str = "Crowds in the street";
const PROMISE: &str = "Promises to the street";

simple_enum!(
    /// What a government does about a crowd. Without an answer it waits.
    StreetAnswer {
        Talk => "Talk and give something back",
        Force => "Force it through",
    }
);
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Crowd {
    /// The reform it turned against.
    pub focus: String,
    pub since: CampaignDay,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Street {
    pub pressure: i32,
    pub crowd: Option<Crowd>,
    /// How often reforms were forced through. The next time costs more.
    pub forced: i32,
    /// How often something was given back.
    pub talked: i32,
}
/// Groups of people who go out into the street. Security and officials have other ways.
const fn gathers(kind: GroupKind) -> bool {
    !matches!(
        kind,
        GroupKind::Business | GroupKind::Security | GroupKind::CivilService
    )
}
impl World {
    fn may_gather(&self, id: &CountryId) -> bool {
        self.politics_of(id).is_some_and(|p| {
            p.regime.competitive()
                || matches!(
                    p.law(LawCategory::Labour),
                    Statute::FreeUnions | Statute::BoardSeats
                )
        })
    }
    pub fn street(&self, id: &CountryId) -> Option<&Street> {
        self.focus_record(id)?
            .street
            .as_ref()
            .filter(|_| self.may_gather(id))
    }
    /// How much a focus heats the street, or cools it, by what it takes from whom.
    pub fn street_heat(&self, id: &CountryId, f: &NationalFocus) -> i32 {
        if !self.may_gather(id) {
            return 0;
        }
        use FocusReward as R;
        let Some(p) = self.politics_of(id) else {
            return 0;
        };
        let clout = p.clout();
        let mut heat = 0;
        for r in f.rewards() {
            heat += match r {
                R::Group(k, v) if gathers(*k) => {
                    let all = -v * clout[*k as usize];
                    (if *v > 0 { all } else { all * BLAME }) / USUAL_WEIGHT
                }
                R::Gain(EffectKind::PublicMood, v) => -v * if *v > 0 { 2 } else { 6 * BLAME },
                R::Gain(EffectKind::Approval, v) if *v < 0 => -v * BLAME,
                _ => 0,
            };
        }
        heat.clamp(-15, 30)
    }
    /// What the street says to a focus, for the order and the tooltip.
    pub fn street_line(&self, id: &CountryId, f: &NationalFocus) -> Option<String> {
        let heat = self.street_heat(id, f);
        (heat > 2).then(|| {
            let now = self.street(id).map_or(0, |s| s.pressure);
            format!("+{heat} pressure in the street when it is done, {now} today. A crowd gathers at {STREET_FILLS}")
        })
    }
    pub(super) fn street_text(&self, id: &CountryId, v: i32) -> String {
        if self.may_gather(id) {
            let rest = if v < 0 {
                ". What is left of it calms unrest"
            } else {
                ""
            };
            format!("{v:+} pressure in the street{rest}").replace('-', "−")
        } else {
            format!("{:+} unrest for a year", v / 3).replace('-', "−")
        }
    }
    /// True if people may gather in the country, so that the street can be moved.
    pub(super) fn street_moves(&mut self, id: &CountryId, by: i32, focus: Option<&str>) -> bool {
        if !self.may_gather(id) {
            return false;
        }
        let day = self.day;
        let mut s = self.street(id).cloned().unwrap_or_default();
        s.pressure = (s.pressure + by).clamp(0, 100);
        let mut told = None;
        if s.pressure >= STREET_FILLS && s.crowd.is_none() {
            // Without a reform of its own, the anger turns against the latest one.
            let latest = self.nation(id).completed.last().map(String::as_str);
            if let Some(focus) = focus.or(latest).filter(|_| by > 0) {
                told = Some(focus.to_owned());
                s.crowd = Some(Crowd {
                    focus: focus.into(),
                    since: day,
                });
            }
        } else if s.pressure < GOES_HOME {
            s.crowd = None;
        }
        self.street_set(id, s);
        if let Some(name) = told
            .and_then(|f| self.focus_plan(id)?.focus(&f).map(|f| f.name))
            .filter(|_| id == &self.player)
        {
            self.event(
                id,
                false,
                format!("Crowds fill the streets against “{name}”. The government can talk, wait or force it through."),
            );
        }
        true
    }
    fn street_set(&mut self, id: &CountryId, s: Street) {
        let out = s.crowd.is_some();
        let plain = Street::default();
        self.focus_record_mut(id).street = (s != plain).then_some(s);
        let n = self.nation_mut(id);
        n.set_modifier(SOURCE, EffectKind::Production, if out { -2 } else { 0 });
        n.set_modifier(SOURCE, EffectKind::PublicMood, if out { -1 } else { 0 });
    }
    pub(super) fn street_done(&mut self, id: &CountryId, focus: &str) {
        let heat = (self.focus_plan(id))
            .and_then(|p| p.focus(focus))
            .map_or(0, |f| self.street_heat(id, f));
        if heat != 0 {
            self.street_moves(id, heat, Some(focus));
        }
    }
    pub(super) fn street_month(&mut self, id: &CountryId) {
        let Some(s) = self.focus_record(id).and_then(|r| r.street.clone()) else {
            return;
        };
        if !self.may_gather(id) {
            // Nobody may gather any more: what was promised is forgotten too.
            self.nation_mut(id)
                .set_modifier(PROMISE, EffectKind::Income, 0);
            self.street_set(id, Street::default());
            return;
        }
        let by = match &s.crowd {
            None => -COOLS,
            Some(c) if self.day.units() - c.since.units() > LONGEST => -100,
            Some(_) if self.countries[id].approval >= LIKED => -TIRES,
            Some(_) => SWELLS,
        };
        self.street_moves(id, by, None);
    }
    /// What an answer costs and brings: influence, income, legitimacy and unrest.
    pub fn street_terms(
        &self,
        content: &Content,
        id: &CountryId,
        answer: StreetAnswer,
    ) -> Result<Quote, String> {
        let s = self
            .street(id)
            .filter(|s| s.crowd.is_some())
            .ok_or("Nobody is in the street.")?;
        let mut q = Quote::default();
        match answer {
            StreetAnswer::Talk => {
                q.influence = TALK_INFLUENCE;
                let effect = Effect {
                    kind: EffectKind::Income,
                    amount: -TALK_INCOME,
                    days: None,
                    target: None,
                };
                q.lines.push(format!(
                    "The crowd goes home. {} for good",
                    self.effect_text(content, id, &effect)
                ));
            }
            StreetAnswer::Force => {
                let legitimacy = FORCE_LEGITIMACY + s.forced * 2;
                q.lines.push(format!(
                    "The crowd goes home. −{legitimacy} legitimacy for two years, +{} unrest for a year, and half of the pressure stays",
                    legitimacy + 1
                ));
            }
        }
        Ok(q)
    }
    pub(super) fn street_apply(&mut self, id: &CountryId, answer: StreetAnswer) {
        let Some(mut s) = self.street(id).cloned() else {
            return;
        };
        let about = (s.crowd.take())
            .and_then(|c| self.focus_plan(id)?.focus(&c.focus).map(|f| f.name))
            .unwrap_or("the reform");
        let said = match answer {
            StreetAnswer::Talk => "The government gives something back, and the crowd goes home",
            StreetAnswer::Force => {
                "The government does not give way, and the police clear the squares"
            }
        };
        self.event(id, false, format!("{said}. It was about “{about}”."));
        match answer {
            StreetAnswer::Talk => {
                s.pressure = 0;
                s.talked += 1;
                let given = -TALK_INCOME * s.talked;
                self.nation_mut(id)
                    .set_modifier(PROMISE, EffectKind::Income, given);
            }
            StreetAnswer::Force => {
                let legitimacy = FORCE_LEGITIMACY + s.forced * 2;
                s.pressure /= 2;
                s.forced += 1;
                self.group_remember(id, MemoryTopic::Legitimacy, -legitimacy, 730, SOURCE);
                self.group_remember(id, MemoryTopic::Unrest, legitimacy + 1, 365, SOURCE);
            }
        }
        self.street_set(id, s);
    }
    /// Computer governments talk when they are weak, and use force where the police is used to it.
    pub(super) fn street_ai(&mut self, content: &Content, id: &CountryId) {
        let Some(c) = self.street(id).and_then(|s| s.crowd.as_ref()) else {
            return;
        };
        if self.day.units() - c.since.units() < 30 {
            return;
        }
        let hard = self.politics_of(id).is_some_and(|p| {
            !p.regime.competitive() || p.law(LawCategory::Policing) == Statute::Gendarmerie
        });
        let answer = if hard {
            StreetAnswer::Force
        } else if self.countries[id].approval < LIKED {
            StreetAnswer::Talk
        } else {
            return;
        };
        let order = StrategyAction::Focus(FocusOrder::Street { answer });
        self.ai_order(content, id, order);
    }
    pub(super) fn street_sound(&self, s: &Street) -> bool {
        (0..=100).contains(&s.pressure)
            && s.forced >= 0
            && s.talked >= 0
            && s.crowd.iter().all(|c| c.since <= self.day)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Content;

    fn start() -> (Content, World) {
        let content = Content::grand_strategy_world().unwrap();
        let world = World::new(&content, CountryId("URY".into()), 2000).unwrap();
        (content, world)
    }
    /// A focus of the country that heats its street.
    fn hot(world: &World, id: &CountryId) -> Option<&'static str> {
        let plan = world.focus_plan(id)?;
        (plan.focuses.iter())
            .max_by_key(|f| (world.street_heat(id, f), f.id))
            .filter(|f| world.street_heat(id, f) > 2)
            .map(|f| f.id)
    }
    #[test]
    fn reforms_heat_the_street_wherever_people_may_gather() {
        let (_, world) = start();
        let (mut open, mut shut, mut heated) = (0, 0, 0);
        for id in world.countries.keys() {
            if world.may_gather(id) {
                open += 1;
                heated += usize::from(hot(&world, id).is_some());
            } else {
                shut += 1;
                assert!(hot(&world, id).is_none(), "{}", id.0);
            }
        }
        println!("{open} may gather, {shut} may not, {heated} have a reform that heats the street");
        assert!(open > 40 && shut > 20 && heated * 10 >= open * 9);
    }
    /// A rule whose limit is never reached is one that nobody sees.
    #[test]
    fn a_few_hard_reforms_in_two_years_fill_the_street() {
        let (_, world) = start();
        let (mut open, mut fills) = (0, 0);
        for id in world.countries.keys().filter(|id| world.may_gather(id)) {
            let plan = world.focus_plan(id).unwrap();
            let mut heat: Vec<_> = (plan.focuses.iter())
                .map(|f| world.street_heat(id, f))
                .collect();
            heat.sort_by_key(|h| -h);
            open += 1;
            let sum = heat.iter().take(5).sum::<i32>() - 24 * COOLS;
            fills += usize::from(sum >= STREET_FILLS);
        }
        println!("the street can fill in {fills} of {open} countries");
        assert!(fills * 10 >= open * 9, "{fills} of {open}");
    }
    #[test]
    fn a_crowd_gathers_and_every_answer_has_a_price() {
        let (content, start) = start();
        let id = start.player.clone();
        let focus = hot(&start, &id).unwrap();
        let crowd = |w: &mut World| {
            assert!(w.street_moves(&id, STREET_FILLS, Some(focus)));
            assert_eq!(w.street(&id).unwrap().crowd.as_ref().unwrap().focus, focus);
        };
        let source = |w: &World, s: &str, k: EffectKind| {
            (w.nation(&id).modifiers.iter())
                .find(|m| m.source == s && m.kind == k)
                .map_or(0, |m| m.amount)
        };
        // Nobody in the street: there is nothing to answer.
        assert!(
            start
                .street_terms(&content, &id, StreetAnswer::Talk)
                .is_err()
        );

        let mut talk = start.clone();
        crowd(&mut talk);
        assert_eq!(source(&talk, SOURCE, EffectKind::Production), -2);
        let order = |answer| crate::Action::Strategy {
            action: StrategyAction::Focus(FocusOrder::Street { answer }),
        };
        talk.nation_mut(&id).influence = 100 * 100;
        let before = talk.nation(&id).influence;
        talk.issue(&content, order(StreetAnswer::Talk)).unwrap();
        assert!(talk.street(&id).unwrap().crowd.is_none());
        assert_eq!(source(&talk, SOURCE, EffectKind::Production), 0);
        assert_eq!(source(&talk, PROMISE, EffectKind::Income), -TALK_INCOME);
        assert!(talk.nation(&id).influence < before);

        let mut force = start.clone();
        crowd(&mut force);
        force.issue(&content, order(StreetAnswer::Force)).unwrap();
        let s = force.street(&id).unwrap();
        assert!(s.crowd.is_none() && s.pressure == STREET_FILLS / 2 && s.forced == 1);

        // Pressure that comes from elsewhere turns against the latest reform.
        let mut other = start.clone();
        other.nation_mut(&id).completed.push(focus.into());
        other.street_moves(&id, STREET_FILLS, None);
        assert_eq!(
            other.street(&id).unwrap().crowd.as_ref().unwrap().focus,
            focus
        );

        // Left alone, it ends one day.
        let mut wait = start.clone();
        crowd(&mut wait);
        for _ in 0..12 {
            wait.day = CampaignDay::new(wait.day.units() + 30);
            wait.street_month(&id);
        }
        assert!(wait.street(&id).is_none_or(|s| s.crowd.is_none()));
        for w in [talk, force, other, wait] {
            w.focus_validate(&content).unwrap();
        }
    }
}
