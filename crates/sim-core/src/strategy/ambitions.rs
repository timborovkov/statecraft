//! The long-term aims a player can choose, and how far the country is from them.
//!
//! Three aims fit every country. A country can add its own, which name a real problem of
//! its position in 2000 and are measured only by what the simulation already tracks.
//! Every target here is an AUTHORED GAME VALUE.
use super::*;

simple_enum!(
    /// A freely chosen long-term aim.
    Ambition {
        Prosperity => "Golden Age",
        Concert => "Concert of Nations",
        Hegemony => "First Among Powers",
        BritishUnion => "Hold the Kingdom Together",
        BritishTowns => "Bring Back the Old Towns",
        BritishBridge => "Between Two Shores",
    }
);

/// How far one goal of an ambition is met today.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AmbitionGoal {
    pub label: String,
    pub current: i64,
    pub target: i64,
    pub met: bool,
    /// Where the player can work on it, shown while the goal is not met; empty where the
    /// label says enough.
    pub hint: &'static str,
}
fn at_least(label: impl Into<String>, current: i64, target: i64) -> AmbitionGoal {
    AmbitionGoal {
        label: label.into(),
        current,
        target,
        met: current >= target,
        hint: "",
    }
}
fn at_most(label: impl Into<String>, current: i64, target: i64) -> AmbitionGoal {
    AmbitionGoal {
        met: current <= target,
        ..at_least(label, current, target)
    }
}
impl AmbitionGoal {
    fn hint(mut self, hint: &'static str) -> Self {
        self.hint = hint;
        self
    }
}

const PRESTIGE: &str = "Some national focuses and answers to events raise it.";
const SPHERE: &str =
    "Post envoys to smaller states on the Influence page until they follow your lead.";

/// The regions of Britain that lost their mines, mills and yards.
pub const OLD_TOWNS: [&str; 5] = [
    "GBR.north_east",
    "GBR.north_west",
    "GBR.wales",
    "GBR.west_midlands",
    "GBR.yorkshire",
];

impl Ambition {
    /// The country an ambition is written for; none for those that fit everywhere.
    pub fn country(self) -> Option<&'static str> {
        match self {
            Self::Prosperity | Self::Concert | Self::Hegemony => None,
            Self::BritishUnion | Self::BritishTowns | Self::BritishBridge => Some("GBR"),
        }
    }
    pub fn fits(self, country: &CountryId) -> bool {
        self.country().is_none_or(|own| own == country.0)
    }
    /// Everything this country can aim for, its own ambitions first.
    pub fn choices(country: &CountryId) -> Vec<Self> {
        let mut out: Vec<_> = (Self::ALL.iter().copied())
            .filter(|a| a.fits(country))
            .collect();
        out.sort_by_key(|a| a.country().is_none());
        out
    }
    /// What the player sets out to do, in one line.
    pub fn text(self) -> &'static str {
        match self {
            Self::Prosperity => "Raise a well-fed, solvent and contented nation",
            Self::Concert => "Win allies, treaties and influence abroad",
            Self::Hegemony => "Become the leading economic and military power",
            Self::BritishUnion => {
                "Belfast, Edinburgh and Cardiff have new assemblies. Make them reasons to stay, not steps to the door"
            }
            Self::BritishTowns => {
                "The mines and mills have closed. Bring industry back to the North, the Midlands and Wales"
            }
            Self::BritishBridge => {
                "Stay close to Washington, Paris and Berlin at once, even when they pull apart"
            }
        }
    }
}

impl World {
    pub fn ambition_goals(&self, content: &Content, ambition: Ambition) -> Vec<AmbitionGoal> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        let id = &self.player;
        let (c, n) = (&self.countries[id], &state.nations[id]);
        let weight = i64::from(self.sphere_weight(content, id));
        let size = self.scale(content, id);
        match ambition {
            Ambition::Prosperity => vec![
                at_least("Public approval", c.approval.into(), 68)
                    .hint("Politics shows which groups are unhappy, and what they want from you."),
                at_least(
                    "Energy and food delivered (%)",
                    c.report.energy_coverage.min(c.report.food_coverage).into(),
                    95,
                )
                .hint("Industry shows which goods run short, and what you can build or buy."),
                at_most(
                    "Public debt, % of GDP (ceiling)",
                    c.debt.0 * 100 / self.gdp(content, id),
                    20,
                )
                .hint(
                    "Public finance shows what you owe and what it costs. A surplus pays it back.",
                ),
                at_most("Unpaid bills, $M (ceiling)", c.arrears.0, 0)
                    .hint("Spend less than you earn, or borrow before the reserve is empty."),
                at_least(
                    "Prestige",
                    n.prestige.into(),
                    content
                        .strategy
                        .as_ref()
                        .and_then(|s| s.nation(id))
                        .map_or(60, |p| i64::from(p.prestige + 10).clamp(40, 90)),
                )
                .hint(PRESTIGE),
                at_least("Finished national focuses", n.completed.len() as i64, 30),
            ],
            Ambition::Concert => vec![
                at_least(
                    "Trade agreements",
                    state.partners(id, Pact::Trade).len() as i64,
                    10,
                )
                .hint("Diplomacy offers one to any government that likes you well enough."),
                at_least(
                    "Alliances",
                    state.partners(id, Pact::Alliance).len() as i64,
                    4,
                )
                .hint("Warm a relationship first. An ally expects help in war."),
                at_least("Sphere weight", weight, (10 + size / 100).clamp(10, 30)).hint(SPHERE),
                at_most("World tension (ceiling)", state.tension.into(), 30).hint(
                    "Wars and crises raise it, anywhere in the world. It falls when they end.",
                ),
            ],
            Ambition::Hegemony => {
                let opening = self.opening_rank(content, id) as i64;
                let rank = 1 + self
                    .power_ranking(content)
                    .iter()
                    .position(|s| &s.country == id)
                    .unwrap_or(0) as i64;
                // The five strongest must come first; a smaller power may settle for a seat
                // among the great ones.
                let target = (opening / 3).max(1);
                let triumphs = state
                    .concluded
                    .iter()
                    .filter(|w| w.winner.as_ref() == Some(id))
                    .count()
                    + state.clients(id).count();
                vec![
                    at_most("Power rank", rank, target)
                        .hint("The bars of the powers below show where others are ahead of you."),
                    at_least(
                        "Sphere weight",
                        weight,
                        if opening <= 1 {
                            80
                        } else {
                            (12 + size / 80).clamp(12, 45)
                        },
                    )
                    .hint(SPHERE),
                    at_least("Prestige", n.prestige.into(), 60).hint(PRESTIGE),
                    at_least(
                        "Wars won or clients held",
                        triumphs as i64,
                        // The strongest power has to prove more than that it is strong.
                        if opening <= 1 { 5 } else { 3 },
                    )
                    .hint("Win a war you lead, or take a smaller state under your protection."),
                ]
            }
            Ambition::BritishUnion => self.union_goals(state, id),
            Ambition::BritishTowns => self.old_town_goals(content, state, id),
            Ambition::BritishBridge => self.bridge_goals(state, id),
        }
    }
    fn union_goals(&self, state: &StrategyState, id: &CountryId) -> Vec<AmbitionGoal> {
        let gone = self.provinces_beyond_control(id);
        let home = || province_profiles().iter().filter(|p| &p.country == id);
        let governed = home()
            .filter(|p| state.province_holder(&p.id) == Some(&id.0) && !gone.contains(&p.id))
            .count();
        let movements = || state.independence.within(id);
        let politics = &state.politics.countries[id];
        vec![
            at_least(
                "Regions still governed from London",
                governed as i64,
                home().count() as i64,
            )
            .hint("A lost vote, a breakaway or a war can take a region out of the Kingdom."),
            at_most(
                "Strongest movement for self-rule, % support (ceiling)",
                movements()
                    .map(|m| self.self_rule_support(m).into())
                    .max()
                    .unwrap_or(0),
                40,
            )
            .hint("Provinces > Self-rule shows why people support each movement, and what you can offer."),
            at_most(
                "Wrongs they remember (ceiling)",
                movements().map(|m| m.memory.into()).max().unwrap_or(0),
                30,
            )
            .hint("Refusals, bans and arrests are remembered for years. Quiet years heal them."),
            at_least(
                "Legitimacy of the government",
                politics.legitimacy.into(),
                65,
            )
            .hint("Politics shows what your legitimacy rests on."),
            at_most("Unrest (ceiling)", politics.unrest.into(), 20)
                .hint("Politics shows what drives people into the streets."),
        ]
    }
    fn old_town_goals(
        &self,
        content: &Content,
        state: &StrategyState,
        id: &CountryId,
    ) -> Vec<AmbitionGoal> {
        let towns = || {
            OLD_TOWNS
                .iter()
                .filter(|p| state.province_holder(p) == Some(&id.0))
                .filter_map(|p| state.province(p))
        };
        let decline = (self.focus_spirits(id).iter()).any(|(s, _)| s.key == "gbr_towns");
        let workers = (state.politics.countries[id].groups.iter())
            .find(|g| g.kind == GroupKind::Labour)
            .map_or(0, |g| g.mood);
        let c = &self.countries[id];
        vec![
            at_least(
                "Industry in the old regions",
                towns().map(|p| i64::from(p.industry())).sum(),
                40,
            )
            .hint("Wales, the North East, the North West, Yorkshire and the West Midlands. New factories go where roads and ports are good."),
            at_least(
                "Weakest roads, ports and grid among them",
                towns().map(|p| p.infrastructure.into()).min().unwrap_or(0),
                80,
            )
            .hint("Select a region on the map and improve its roads, port or power grid."),
            at_most(
                "\"Post-Industrial Decline\" still weighs (ceiling)",
                decline.into(),
                0,
            )
            .hint("Industrial Renewal or the Northern Rail Corridor in the focus tree ends this national spirit."),
            at_least("Mood of the workers", workers.into(), 60)
                .hint("Politics shows what the workers want from you."),
            at_most(
                "Public debt, % of GDP (ceiling)",
                c.debt.0 * 100 / self.gdp(content, id),
                45,
            )
            .hint("Renewal on borrowed money does not last."),
        ]
    }
    fn bridge_goals(&self, state: &StrategyState, id: &CountryId) -> Vec<AmbitionGoal> {
        let of = |code: &str| CountryId(code.into());
        let shores = [of("USA"), of("FRA"), of("DEU")];
        let treaties = |with: &[CountryId]| -> i64 {
            with.iter()
                .map(|c| state.statecraft.treaties_between(id, c).count() as i64)
                .sum()
        };
        let clubs = (state.statecraft.orgs.of(&id.0))
            .filter(|o| ["eu", "nato"].contains(&o.key.as_str()))
            .count();
        vec![
            at_least(
                "Coolest view of you in Washington, Paris and Berlin",
                shores
                    .iter()
                    .map(|c| state.opinion(id, c).into())
                    .min()
                    .unwrap_or(0),
                75,
            )
            .hint("Taking one side costs you with the other. Diplomacy shows what each capital holds against you."),
            at_least(
                "Seats kept in the European Union and NATO",
                clubs as i64,
                2,
            )
            .hint("Leaving either one breaks the bridge."),
            at_least("Treaties with Washington", treaties(&shores[..1]), 2)
                .hint("Bargain over a treaty on the page of the United States."),
            at_least(
                "Treaties with Paris and Berlin",
                treaties(&shores[1..]),
                3,
            )
            .hint("Bargain over a treaty on the page of France or Germany."),
            at_least("Prestige", state.nations[id].prestige.into(), 70)
                .hint("A bridge has to be respected at both ends."),
        ]
    }
}
