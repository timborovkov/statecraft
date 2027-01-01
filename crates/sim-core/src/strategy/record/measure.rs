//! What is measured about a country, and what counts as better or worse.
use super::*;

simple_enum!(
    /// One figure about the country that people feel or foreigners notice.
    RuleMeasure {
        Output => "Output per person",
        Jobless => "People out of work",
        Living => "Standard of living",
        Prices => "Price rises a year",
        Debt => "Public debt, share of output",
        Approval => "Approval",
        Legitimacy => "Legitimacy",
        Rank => "Place among the powers",
        Provinces => "Provinces",
        Allies => "Allies",
    }
);
/// A country on one day of the player's rule.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuleYear {
    pub day: CampaignDay,
    /// A figure that the campaign does not know is left out.
    pub figures: BTreeMap<RuleMeasure, i64>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub at_war: bool,
}
/// One figure at both ends of a term.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RuleChange {
    pub measure: RuleMeasure,
    pub from: i64,
    pub to: i64,
}
/// Points from which a change is worth a word.
const FELT: i64 = 10;
impl RuleChange {
    /// How much better (above zero) or worse a country is off; a hundred is the change of a
    /// generation. Scales are AUTHORED GAME VALUES that make unlike figures comparable.
    pub fn points(&self) -> i64 {
        let (from, to) = (self.from, self.to);
        let share = |by: i64, whole: i64| (to - from) * by / whole.max(1);
        let points = match self.measure {
            RuleMeasure::Output => share(500, from),
            RuleMeasure::Jobless => (from - to) * 2,
            RuleMeasure::Living => (to - from) * 10,
            RuleMeasure::Prices => {
                // Falling prices are trouble as well.
                let off = |v: i64| (v - i64::from(ORDINARY_INFLATION)).abs();
                (off(from) - off(to)) / 5
            }
            RuleMeasure::Debt => (from - to) / 4,
            RuleMeasure::Approval | RuleMeasure::Legitimacy => (to - from) * 4,
            RuleMeasure::Rank => -share(200, from.max(to)),
            RuleMeasure::Provinces => match share(400, from) {
                0 => (to - from) * FELT,
                v => v + (to - from).signum() * FELT,
            },
            RuleMeasure::Allies => (to - from) * 20,
        };
        points.clamp(-200, 200)
    }
    pub fn better(&self) -> bool {
        self.points() >= FELT
    }
    pub fn worse(&self) -> bool {
        self.points() <= -FELT
    }
}
impl RuleMeasure {
    /// The figure as people read it. Sums are in dollars of January 2000.
    pub fn show(self, v: i64) -> String {
        match self {
            Self::Output => format!("${}", thousands(v)),
            Self::Jobless | Self::Debt => percent(v, 10),
            Self::Prices => percent(v / 10, 10),
            Self::Living => format!("{v} of 100"),
            Self::Approval | Self::Legitimacy => format!("{v}%"),
            Self::Rank => ordinal(v),
            Self::Provinces | Self::Allies => v.to_string(),
        }
    }
}
fn percent(v: i64, den: i64) -> String {
    let sign = if v < 0 { "−" } else { "" };
    format!("{sign}{}.{}%", v.abs() / den, v.abs() % den)
}
fn ordinal(v: i64) -> String {
    let end = match (v % 100, v % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{v}{end}")
}
pub(super) fn thousands(v: i64) -> String {
    let digits = v.abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if v < 0 { format!("−{out}") } else { out }
}
impl RuleYear {
    pub fn figure(&self, m: RuleMeasure) -> Option<i64> {
        self.figures.get(&m).copied()
    }
    /// Every figure known at both ends, in the order of [`RuleMeasure::ALL`].
    pub fn changes_to(&self, now: &Self) -> Vec<RuleChange> {
        let all = RuleMeasure::ALL.iter();
        all.filter_map(|m| {
            Some(RuleChange {
                measure: *m,
                from: self.figure(*m)?,
                to: now.figure(*m)?,
            })
        })
        .collect()
    }
}
impl World {
    /// A look at one country today.
    pub fn rule_year(&self, content: &Content, id: &CountryId) -> RuleYear {
        use RuleMeasure as M;
        let state = self.st();
        let c = &self.countries[id];
        let size = self.gdp(content, id);
        let people = self.population_of(&id.0);
        let heads = match people.people {
            0 => c.population.0 as i64,
            n => n,
        };
        let mut figures = BTreeMap::new();
        figures.insert(M::Output, size.saturating_mul(1_000_000) / heads.max(1));
        if people.labour() > 0 {
            figures.insert(M::Jobless, people.idle().into());
            figures.insert(M::Living, people.living.into());
        }
        if let Some(p) = self.public_finance(id) {
            figures.insert(M::Prices, p.inflation.into());
        }
        figures.insert(M::Debt, c.debt.0.saturating_mul(1000) / size);
        figures.insert(M::Approval, c.approval.into());
        if let Some(p) = self.politics_of(id) {
            figures.insert(M::Legitimacy, p.legitimacy.into());
        }
        // The ranking is kept every quarter; working it out again is the dear part.
        if let Some(r) = state.score_history.last()
            && let Some(own) = r.scores.get(id)
        {
            let ahead = r.scores.values().filter(|v| *v > own).count();
            figures.insert(M::Rank, 1 + ahead as i64);
        }
        let land = state.provinces_of(&id.0).count() as i64;
        if land > 0 {
            figures.insert(M::Provinces, land);
        }
        let allies = state.partners(id, Pact::Alliance).len() as i64;
        figures.insert(M::Allies, allies);
        RuleYear {
            day: self.day,
            figures,
            at_war: state.wars_of(id).next().is_some(),
        }
    }
}
