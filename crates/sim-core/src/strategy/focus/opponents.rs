//! Who minds a national focus whose own text names no loser.
//!
//! Attention and money that go to one plan are missing elsewhere. The group that a plan
//! of this kind passes over, and that counts most in the politics of this country, holds
//! it against the government. Where nobody votes, plans that reorder the state unsettle
//! the circle of the ruler instead. At a fork, those who wanted the other road are always
//! disappointed. The rule looks at the plan and at the country's own
//! politics, so that it holds for every tree, old or new.
use super::*;
use EffectKind as E;
use FocusLimb as L;
use GroupKind as G;

/// The opponent of a focus and the reason, to follow the name of the group.
#[derive(Clone, Debug, PartialEq)]
pub struct FocusOpponent {
    /// The mood or the loyalty that it costs.
    pub price: FocusReward,
    pub why: String,
}
/// Groups that expect something from a plan of each kind.
fn expecting(limb: L) -> &'static [G] {
    match limb {
        L::Economy => &[G::Business, G::Labour, G::Farmers],
        L::Society => &[G::Labour, G::Professionals, G::Faith, G::Civic],
        L::State => &[G::Civic, G::CivilService, G::Security, G::Professionals],
        L::World => &[G::Business, G::Professionals, G::Civic, G::Security],
        L::Arms => &[G::Security, G::Labour, G::Faith],
    }
}
/// Groups that a plan of each kind may pass over, and what they say about it.
fn passed_over(limb: L) -> &'static [(G, &'static str)] {
    match limb {
        L::Economy => &[
            (
                G::Labour,
                "fear for wages while the money goes to investment",
            ),
            (G::Farmers, "see the money go to the towns"),
            (G::Civic, "ask what it does to land, air and water"),
            (G::Faith, "complain that profit comes before duty"),
            (G::Security, "wanted the money for the forces"),
        ],
        L::Society => &[
            (G::Business, "expect to pay for it"),
            (G::Farmers, "say that the countryside comes last again"),
            (G::Security, "wanted the money for the forces"),
            (G::Faith, "dislike a state that decides how people live"),
            (G::CivilService, "have to deliver it without more staff"),
        ],
        L::State => &[
            (G::CivilService, "lose posts and old habits"),
            (G::Security, "lose some of their independence"),
            (G::Faith, "fear for their place in public life"),
            (G::Business, "expect more rules and inspections"),
            (G::Farmers, "expect more rules made in the capital"),
        ],
        L::World => &[
            (G::Labour, "ask why the money does not stay at home"),
            (G::Farmers, "fear foreign goods"),
            (G::Security, "distrust the new partners"),
            (G::Faith, "distrust foreign customs"),
            (G::Civic, "ask with whom the government makes friends"),
        ],
        L::Arms => &[
            (G::Civic, "ask for schools instead of arms"),
            (G::Labour, "ask for wages instead of arms"),
            (G::Professionals, "ask for research and hospitals instead"),
            (G::Farmers, "lose land and young people to the army"),
            (G::Business, "expect to pay for it"),
        ],
    }
}
impl World {
    /// How each group takes the law or the article of a focus, unless it is in force
    /// already and the focus brings something else.
    fn focus_law(&self, id: &CountryId, r: &FocusReward) -> Option<&'static [i32; 8]> {
        let (new, stances) = match r {
            FocusReward::Law(law) => (
                self.polity_of(id).law(law.category()) != *law,
                &law.definition().stances,
            ),
            FocusReward::Article(to) => (
                !self.basic_law(id).is_some_and(|b| b.has(*to)),
                &to.definition().stances,
            ),
            _ => return None,
        };
        new.then_some(stances)
    }
    /// Whether the content itself says who pays. Money and influence are the price of the
    /// thing, not a loser.
    fn focus_names_a_loser(&self, id: &CountryId, plan: &FocusPlan, f: &NationalFocus) -> bool {
        f.rewards().any(|r| match r {
            FocusReward::Gain(E::Cash | E::Income | E::Influence | E::InfluenceGain, _) => false,
            FocusReward::Spirit(key) => (plan.spirit(key)).is_some_and(|s| {
                s.effects
                    .iter()
                    .any(|(k, v)| *v < 0 && !matches!(k, E::Income | E::InfluenceGain))
            }),
            FocusReward::Law(_) | FocusReward::Article(_) => {
                (self.focus_law(id, r)).is_some_and(|s| s.iter().any(|v| *v < 0))
            }
            FocusReward::Rivalry(_) => true,
            r => r.welcome() == Some(false),
        })
    }
}
impl World {
    /// Shares of clout with a leaning of its own for each plan, so that it is not always
    /// the same group that a plan pleases or hurts.
    fn focus_weight(&self, id: &CountryId, f: &NationalFocus, g: GroupKind) -> i32 {
        let h = crate::stable_hash(format!("{}:{}:{g:?}", id.0, f.id).as_bytes());
        self.polity_of(id).clout()[g as usize].min(20) + (h % 30) as i32
    }
    /// Who hoped for this focus most, leaving out groups that were won over otherwise.
    fn focus_backer(
        &self,
        id: &CountryId,
        f: &NationalFocus,
        except: impl Fn(GroupKind) -> bool,
    ) -> Option<GroupKind> {
        let pleased = f.rewards().filter_map(|r| match r {
            FocusReward::Group(k, v) if *v > 0 && !except(*k) => Some((*v, *k)),
            _ => None,
        });
        pleased.max().map(|(_, k)| k).or_else(|| {
            (expecting(f.limb).iter().copied())
                .filter(|g| !except(*g))
                .max_by_key(|g| (self.focus_weight(id, f, *g), *g))
        })
    }
    /// Who minds this focus in this country, beyond what its own effects say. A mission
    /// is paid for in the world, before it is claimed.
    pub fn focus_opponent(&self, id: &CountryId, f: &NationalFocus) -> Option<FocusOpponent> {
        if f.is_mission() {
            return None;
        }
        let plan = self.focus_plan(id)?;
        let v = (3 + f.days as i32 / 50).min(7);
        let pleased = |g: G| {
            f.rewards()
                .any(|r| matches!(r, FocusReward::Group(k, v) if *k == g && *v > 0))
        };
        let mut rivals = (plan.rivals(f.id).iter())
            .filter_map(|r| plan.focus(r))
            .peekable();
        if rivals.peek().is_some() {
            // The end of a road hurts more than a plan that merely comes first.
            let v = (6 + f.days as i32 / 25).min(12);
            return rivals.find_map(|r| {
                // Two roads never have the same supporters: the first by name keeps them.
                let best = |f: &NationalFocus| self.focus_backer(id, f, |_| false);
                let own = if best(f) == best(r) && r.id < f.id {
                    self.focus_backer(id, f, |g| Some(g) == best(r))
                } else {
                    best(f)
                };
                let g = self.focus_backer(id, r, |g| Some(g) == own || pleased(g))?;
                Some(FocusOpponent {
                    price: FocusReward::Group(g, -v),
                    why: format!("wanted {} instead", r.name),
                })
            });
        }
        if self.focus_names_a_loser(id, plan, f) {
            return None;
        }
        if f.limb == L::State && !self.polity_of(id).regime.competitive() {
            return Some(FocusOpponent {
                price: FocusReward::Loyalty(-v),
                why: "fear for their posts".into(),
            });
        }
        let (group, why) = (passed_over(f.limb).iter())
            .filter(|(g, _)| !pleased(*g))
            .max_by_key(|(g, _)| (self.focus_weight(id, f, *g), *g))?;
        Some(FocusOpponent {
            price: FocusReward::Group(*group, -v),
            why: (*why).into(),
        })
    }
    /// Everything a focus does here, with one figure for each group.
    pub fn focus_effects(&self, id: &CountryId, f: &NationalFocus) -> Vec<FocusReward> {
        let mut list: Vec<FocusReward> = vec![];
        let price = self.focus_opponent(id, f).map(|o| o.price);
        for r in f.rewards().copied().chain(price) {
            let same = list.iter_mut().find_map(|x| match (x, r) {
                (FocusReward::Group(k, v), FocusReward::Group(g, more)) if *k == g => {
                    Some((v, more))
                }
                _ => None,
            });
            match same {
                Some((v, more)) => *v += more,
                None => list.push(r),
            }
        }
        list
    }
    /// The sentence about who minds: the opponent, or else those against the new law.
    pub fn focus_minders(&self, id: &CountryId, f: &NationalFocus) -> Option<String> {
        if let Some(o) = self.focus_opponent(id, f) {
            return Some(self.focus_opponent_words(id, &o));
        }
        let clout = self.polity_of(id).clout();
        let (_, _, kind) = (f.rewards())
            .filter_map(|r| self.focus_law(id, r))
            .flat_map(|s| {
                GroupKind::ALL
                    .iter()
                    .map(move |g| (s[*g as usize], clout[*g as usize], *g))
            })
            .filter(|(stance, ..)| *stance < 0)
            .min_by_key(|(stance, clout, g)| (*stance, -clout, *g))?;
        let who = self.group_name(id, kind);
        Some(format!("Who minds: {who}. They are against the law."))
    }
    /// Who minds and why, in a sentence.
    pub fn focus_opponent_words(&self, id: &CountryId, o: &FocusOpponent) -> String {
        let who = match o.price {
            FocusReward::Group(kind, _) => self.group_name(id, kind),
            _ => "People close to the ruler",
        };
        format!("Who minds: {who}. They {}.", o.why)
    }
}

#[test]
fn a_plan_hurts_a_group_that_counts_and_not_always_the_same() {
    let content = Content::grand_strategy_world().unwrap();
    let world = World::new(&content, content.countries[0].id.clone(), 1).unwrap();
    for c in &content.countries {
        let Some(plan) = focus_plan(&c.id) else {
            continue;
        };
        let clout = world.polity_of(&c.id).clout();
        let mut hit = BTreeMap::new();
        for f in &plan.focuses {
            // A plan that passes a law says who is against it.
            let law = (f.rewards().filter_map(|r| world.focus_law(&c.id, r)))
                .any(|s| s.iter().any(|v| *v < 0));
            let said = world.focus_minders(&c.id, f).is_some();
            assert!(said || !law || f.is_mission(), "{} {}", c.id.0, f.id);
            // One line for each group, however many reasons it has.
            let kinds: Vec<_> = (world.focus_effects(&c.id, f).iter())
                .filter_map(|r| match r {
                    FocusReward::Group(k, _) => Some(*k),
                    _ => None,
                })
                .collect();
            let once: BTreeSet<_> = kinds.iter().collect();
            assert_eq!(kinds.len(), once.len(), "{} {}", c.id.0, f.id);
        }
        let all: Vec<_> = (plan.focuses.iter())
            .filter_map(|f| world.focus_opponent(&c.id, f))
            .collect();
        for o in &all {
            assert_eq!(o.price.welcome(), Some(false));
            assert!(world.focus_opponent_words(&c.id, o).len() < 160);
            match o.price {
                FocusReward::Group(g, _) => {
                    assert!(
                        clout[g as usize] >= 1,
                        "{}: {g:?} counts for nothing",
                        c.id.0
                    );
                    *hit.entry(g).or_insert(0) += 1;
                }
                FocusReward::Loyalty(_) => {
                    assert!(!world.polity_of(&c.id).regime.competitive());
                }
                other => panic!("{other:?}"),
            }
        }
        let most = hit.values().max().copied().unwrap_or(0);
        assert!(
            all.len() < 8 || most * 10 <= all.len() * 7,
            "{}: one group pays for nearly everything: {hit:?}",
            c.id.0
        );
    }
}
