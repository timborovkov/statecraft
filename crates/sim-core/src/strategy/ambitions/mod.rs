//! The long-term aims a player can choose, and how far the country is from them.
//!
//! Three aims fit every country. The others open for any country whose situation calls for
//! them, whichever it is: [`situation`] reads the world and never a name. What such an aim
//! is about (its regions, partners, export or organisation) is written down when it is
//! chosen, together with its targets, so that they do not move while the country works on
//! them. [`goals`] measures progress only by what the simulation already tracks.
use super::*;
mod goals;
mod situation;

simple_enum!(
    /// A freely chosen long-term aim. The general ones come last; the order of the others
    /// is how much the situation behind them weighs, and a country is offered them so.
    Ambition {
        Peace => "An End to the War",
        Embargo => "Outlast the Embargo",
        Reunion => "Across the Divide",
        Union => "Hold the Country Together",
        Poverty => "Out of Poverty",
        OneExport => "More Than One Export",
        Regime => "Keep the System Alive",
        Opening => "Open the System",
        Dispute => "Settle the Old Quarrel",
        OldIndustry => "Bring Back the Old Industries",
        Bridge => "Between Two Capitals",
        Survival => "Small and Independent",
        Membership => "A Seat at the Table",
        CatchUp => "Join the Rich Countries",
        Debt => "Out of Debt",
        Supply => "Feed and Power the Country",
        Regions => "Reach Every Region",
        Ageing => "A Country Growing Old",
        Prosperity => "Golden Age",
        Concert => "Concert of Nations",
        Hegemony => "First Among Powers",
    }
);
impl Ambition {
    /// Open to every country in any situation.
    pub fn general(self) -> bool {
        matches!(self, Self::Prosperity | Self::Concert | Self::Hegemony)
    }
}

/// What a chosen ambition is about in this country. Empty for the general ones.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AmbitionSubject {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub places: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub partners: Vec<CountryId>,
    /// Key of the organisation to join.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub org: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub good: Option<Good>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dispute: Option<FlashpointId>,
    /// Targets worked out from the situation on the day the aim was chosen, in the order
    /// in which its goals use them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<i64>,
}
impl AmbitionSubject {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
    fn mark(&self, i: usize) -> i64 {
        self.marks.get(i).copied().unwrap_or(0)
    }
}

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

/// "A, B and C"; with more than three, "A, B and 4 more". Names such as "The North" keep
/// their capital only at the start of a sentence.
fn listed(names: impl Iterator<Item = String>) -> String {
    let names: Vec<String> = names
        .map(|n| match n.strip_prefix("The ") {
            Some(rest) => format!("the {rest}"),
            None => n,
        })
        .collect();
    let and = if names.iter().any(|n| n.contains(" and ")) {
        " as well as "
    } else {
        " and "
    };
    match &names[..] {
        [] => String::new(),
        [one] => one.clone(),
        [a, b] => format!("{a}{and}{b}"),
        [a, b, c] => format!("{a}, {b}{and}{c}"),
        [a, b, rest @ ..] => format!("{a}, {b} and {} more", rest.len()),
    }
}

impl World {
    /// Everything a country can aim for today: what its situation calls for, then the
    /// general aims.
    pub fn ambition_choices(&self, content: &Content, id: &CountryId) -> Vec<Ambition> {
        (Ambition::ALL.iter().copied())
            .filter(|a| self.ambition_subject(content, id, *a).is_some())
            .collect()
    }
    /// What the player's own ambition is about, or would be about if chosen today.
    fn subject_now(&self, content: &Content, ambition: Ambition) -> Option<AmbitionSubject> {
        let state = self.strategy.as_ref()?;
        if state.ambition == ambition {
            Some(state.ambition_subject.clone())
        } else {
            self.ambition_subject(content, &self.player, ambition)
        }
    }
    /// Goals of the player. Empty for an ambition that does not fit the country.
    pub fn ambition_goals(&self, content: &Content, ambition: Ambition) -> Vec<AmbitionGoal> {
        self.subject_now(content, ambition).map_or(vec![], |s| {
            self.ambition_progress(content, &self.player, ambition, &s)
        })
    }
    /// What the player's ambition means, in one line.
    pub fn ambition_line(&self, content: &Content, ambition: Ambition) -> String {
        self.subject_now(content, ambition)
            .map_or_else(String::new, |s| self.ambition_text(content, ambition, &s))
    }
    /// What a country sets out to do, in one line that names its own places and partners.
    pub fn ambition_text(
        &self,
        content: &Content,
        ambition: Ambition,
        subject: &AmbitionSubject,
    ) -> String {
        let places = listed(
            (subject.places.iter())
                .filter_map(|id| province_profiles().iter().find(|p| &p.id == id))
                .map(|p| p.name.clone()),
        );
        let partners = listed((subject.partners.iter()).map(|c| views::name(content, c)));
        let text = match ambition {
            Ambition::Peace => "End the fighting, bring every region back under one government and keep the peace".into(),
            Ambition::Embargo => format!("Keep the shops full and the country calm while sanctions from {partners} last"),
            Ambition::Reunion => format!("Two governments claim one nation. Turn the border with {partners} from a front line into an open door"),
            Ambition::Union => format!("Many people in {places} want to govern themselves. Give them reasons to stay"),
            Ambition::Poverty => "Most families live on very little. Double what the country produces, and feed everybody on the way".into(),
            Ambition::OneExport => format!("The country lives on {}. Build other industries before the price falls", subject.good.map_or_else(String::new, Good::lower)),
            Ambition::Regime => "Govern without free elections, and keep people, officers and officials behind the system".into(),
            Ambition::Opening => "Lead the country to free elections, without a coup or a collapse on the way".into(),
            Ambition::Dispute => format!("Settle the {} dispute with {partners} before it becomes a war", subject.dispute.map_or("border", FlashpointId::label)),
            Ambition::OldIndustry => format!("Mines and mills have closed. Bring work back to {places}"),
            Ambition::Bridge => format!("Stay close to both {partners}, even when they pull apart"),
            Ambition::Survival => format!("Too small to be feared. Stay free through friends, trade and treaties, first of all with {partners}"),
            Ambition::Membership => format!("Become a full member of the {}, and be ready for it", (subject.org.as_ref()).and_then(|k| self.organisation(k)).map_or("organisation", |o| o.name.as_str())),
            Ambition::CatchUp => "Neither poor nor rich. Build what it takes to live like the richest countries".into(),
            Ambition::Debt => "Free the budget from its creditors, without breaking the people who pay for it".into(),
            Ambition::Supply => "The country cannot feed or power itself. Close the gap at home, and never run short".into(),
            Ambition::Regions => format!("{places} fell behind the rest. Bring roads, work and trust there"),
            Ambition::Ageing => "Fewer workers must pay for more pensions every year. Make the promise last".into(),
            Ambition::Prosperity => "Raise a well-fed, solvent and contented nation".into(),
            Ambition::Concert => "Win allies, treaties and influence abroad".into(),
            Ambition::Hegemony => "Become the leading economic and military power".into(),
        };
        let text = with_articles(&text);
        let first = text.chars().next().map(|c| c.to_uppercase().to_string());
        first.unwrap_or_default() + text.get(1..).unwrap_or_default()
    }
    fn organisation(&self, key: &str) -> Option<&Organisation> {
        let orgs = &self.strategy.as_ref()?.statecraft.orgs;
        orgs.list.iter().find(|o| o.key == key)
    }
}
