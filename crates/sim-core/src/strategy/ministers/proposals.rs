//! What ministers bring to the table. Every plan helps one thing and hurts another, and a
//! colleague speaks against it. All plans are authored; the British ones pick up debates of
//! the time without retelling how they ended.
use super::*;
use EffectKind as E;

pub(super) struct Plan {
    pub key: &'static str,
    pub post: Post,
    /// Only for this country; everybody hears the others.
    pub only: Option<&'static str>,
    pub title: &'static str,
    /// What the minister says.
    pub pitch: &'static str,
    /// What the colleague says.
    pub against: &'static str,
    /// Kind, amount and, for lasting effects, days.
    pub effects: &'static [(EffectKind, i32, u32)],
}
const fn plan(
    key: &'static str,
    post: Post,
    only: Option<&'static str>,
    title: &'static str,
    pitch: &'static str,
    against: &'static str,
    effects: &'static [(EffectKind, i32, u32)],
) -> Plan {
    Plan {
        key,
        post,
        only,
        title,
        pitch,
        against,
        effects,
    }
}
const UK: Option<&str> = Some("GBR");
pub(super) const PLANS: &[Plan] = &[
    plan(
        "gold",
        Post::Treasury,
        UK,
        "Sell part of the gold",
        "Half our reserves lie in a vault and earn nothing. Let me sell some and put the money to work.",
        "Announce a sale and the price falls before we have sold an ounce. We will look like fools.",
        &[(E::Cash, 12, 0), (E::Prestige, -4, 0)],
    ),
    plan(
        "fees",
        Post::Education,
        UK,
        "Let universities charge more",
        "Our universities are falling behind the American ones. Let students pay a part of the cost later.",
        "We promised that study would not depend on money. Every family with a teenager will remember.",
        &[(E::Research, 5, 720), (E::PublicMood, -3, 540)],
    ),
    plan(
        "cards",
        Post::Home,
        UK,
        "Identity cards for everyone",
        "Half of Europe has them. Fraud and smuggling become much harder.",
        "It costs a fortune and turns every policeman into a clerk who asks for papers.",
        &[
            (E::InfluenceGain, 6, 720),
            (E::Cash, -5, 0),
            (E::PublicMood, -1, 360),
        ],
    ),
    plan(
        "carriers",
        Post::Defence,
        UK,
        "Order two large aircraft carriers",
        "Without carriers we ask others for permission. Sign now and the yards on the Clyde have work for years.",
        "Two ships will eat the budget of the whole army, and we have no aircraft to put on them.",
        &[(E::Prestige, 5, 0), (E::Navy, 8, 0), (E::Cash, -20, 0)],
    ),
    plan(
        "cars",
        Post::Industry,
        UK,
        "Save the car plant in the Midlands",
        "The owners want to walk away. A state loan keeps thousands at work until we find a buyer.",
        "We tried this in the seventies. The money goes and then the plant goes as well.",
        &[
            (E::PublicMood, 2, 360),
            (E::Cash, -8, 0),
            (E::Production, -1, 360),
        ],
    ),
    plan(
        "waiting",
        Post::Health,
        UK,
        "Pay private clinics to cut the waiting lists",
        "People wait a year for a new hip. The clinics have empty beds. Why should patients care who owns them?",
        "Do this once and the health service will never be ours again.",
        &[
            (E::PublicMood, 3, 360),
            (E::Cash, -8, 0),
            (E::EliteSupport, -4, 0),
        ],
    ),
    plan(
        "debt",
        Post::Foreign,
        UK,
        "Forgive the debts of the poorest countries",
        "They will never pay us back. If we go first, others have to follow, and we lead for once.",
        "Then every debtor will come knocking, and it is our taxpayers who are generous.",
        &[(E::Prestige, 6, 0), (E::Cash, -9, 0)],
    ),
    plan(
        "levy",
        Post::Treasury,
        None,
        "A levy on large fortunes",
        "The money is there, and nobody who works for a wage will miss it.",
        "It will not be there for long. Fortunes travel faster than tax officials.",
        &[
            (E::Income, 12, 720),
            (E::EliteSupport, -7, 0),
            (E::Production, -1, 720),
        ],
    ),
    plan(
        "savings",
        Post::Treasury,
        None,
        "Cut every ministry by the same share",
        "Nobody can say it is unfair, and the markets will notice.",
        "Fair to whom? You cut the fat of one house and the bone of another.",
        &[(E::Income, 15, 540), (E::PublicMood, -3, 540)],
    ),
    plan(
        "summit",
        Post::Foreign,
        None,
        "Host a great conference",
        "Give me a week, a palace and good cooks, and half the world will sit at our table.",
        "And the other half will watch us spend a hospital on flowers.",
        &[
            (E::Influence, 25, 0),
            (E::Cash, -6, 0),
            (E::Approval, -2, 0),
        ],
    ),
    plan(
        "voice",
        Post::Foreign,
        None,
        "A radio station for the world",
        "People abroad hear about us from our rivals. Let them hear us.",
        "Nobody ever trusted a station that a ministry pays for.",
        &[(E::InfluenceGain, 7, 720), (E::Cash, -7, 0)],
    ),
    plan(
        "streets",
        Post::Home,
        None,
        "More police on the streets",
        "People want to see a uniform when they walk home at night.",
        "They also want a government that trusts them. This looks like fear.",
        &[(E::PublicMood, 2, 540), (E::Income, -8, 540)],
    ),
    plan(
        "files",
        Post::Home,
        None,
        "Give the security service a longer lead",
        "They know more than they may tell me. Let them work, and we will sleep better.",
        "One day they will know more about us than about our enemies.",
        &[(E::Covert, 6, 720), (E::PublicMood, -2, 540)],
    ),
    plan(
        "pay",
        Post::Defence,
        None,
        "Better pay for soldiers",
        "The best of them leave after four years. We train people for other employers.",
        "Every other public servant will ask for the same on the next day.",
        &[
            (E::Readiness, 8, 0),
            (E::Combat, 3, 720),
            (E::Income, -9, 720),
        ],
    ),
    plan(
        "depots",
        Post::Defence,
        None,
        "Sell old weapons abroad",
        "The depots are full of things we will never use. Others would pay well for them.",
        "Until somebody photographs them in the wrong hands.",
        &[(E::Cash, 8, 0), (E::Prestige, -5, 0)],
    ),
    plan(
        "champion",
        Post::Industry,
        None,
        "Merge our big firms into one champion",
        "Alone each of them is too small for the world market. Together they can win.",
        "Together they can also name their price, and it is our voters who will pay it.",
        &[(E::Production, 3, 720), (E::PublicMood, -2, 720)],
    ),
    plan(
        "permits",
        Post::Industry,
        None,
        "Shorter permits for new works",
        "It takes three years to approve a factory. Give me one, and they will build here.",
        "The other two years are the ones in which somebody checks the river.",
        &[
            (E::Production, 2, 720),
            (E::Approval, -3, 0),
            (E::EliteSupport, 3, 0),
        ],
    ),
    plan(
        "clinics",
        Post::Health,
        None,
        "A clinic in every district",
        "In half the country the next doctor is an hour away. That is the first thing people tell me.",
        "Buildings are cheap. Doctors who want to live there are not.",
        &[(E::PublicMood, 3, 720), (E::Income, -13, 720)],
    ),
    plan(
        "tobacco",
        Post::Health,
        None,
        "Ban smoking in public places",
        "Nothing else we could do would save as many lives for so little money.",
        "Every bar in the country will put our picture on the dartboard.",
        &[
            (E::Production, 1, 720),
            (E::PublicMood, -2, 360),
            (E::Prestige, 2, 0),
        ],
    ),
    plan(
        "computers",
        Post::Education,
        None,
        "A computer in every classroom",
        "In ten years nobody will find work without them. Let us start with the children.",
        "Half the schools have a leaking roof. The computers will stand under it.",
        &[(E::Research, 4, 720), (E::Cash, -10, 0)],
    ),
    plan(
        "exams",
        Post::Education,
        None,
        "One hard exam for all schools",
        "Parents have a right to know which schools are failing.",
        "They will know, and then they will ask what we did about it.",
        &[(E::Research, 3, 720), (E::PublicMood, -1, 540)],
    ),
];
pub(super) fn plan_by_key(key: &str) -> Option<&'static Plan> {
    PLANS.iter().find(|p| p.key == key)
}
impl Plan {
    /// The whole of it, or the half on which two ministers can agree.
    pub(super) fn effects(&self, half: bool) -> Vec<Effect> {
        let cut = |v: i32| if half { v - v / 2 - v % 2 } else { v };
        (self.effects.iter())
            .map(|(kind, v, days)| Effect {
                kind: *kind,
                amount: cut(*v),
                days: (*days > 0).then_some(*days),
                target: None,
            })
            .filter(|e| e.amount != 0)
            .collect()
    }
}
