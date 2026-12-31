//! What ministers bring to the table. Every plan helps one thing and hurts another, and a
//! colleague speaks against it. All plans are authored. Some fit only a rich country, a poor
//! one, a closed system or a sea power; which countries those are is never written down here.
use super::*;
use EffectKind as E;

/// In which situation a minister would bring a plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fits {
    Everybody,
    /// At least [`COMFORT`] dollars a head.
    Rich,
    Modest,
    /// Rich, and voters decide who governs.
    RichVoters,
    /// Nobody can be voted out.
    Closed,
    /// One of the first dozen powers, with a coast.
    SeaPower,
}
impl Fits {
    /// What in the state of the country brings such a plan to the table.
    pub fn reason(self) -> &'static str {
        match self {
            Self::Everybody => "Such a plan could come up in any government.",
            Self::Rich => "Your country is rich enough for it.",
            Self::Modest => "Your country is not rich, and that is where such plans come from.",
            Self::RichVoters => "Your country is rich, and voters expect something for it.",
            Self::Closed => "Nobody can be voted out, so it could be done.",
            Self::SeaPower => "Your country is among the first powers and has a coast.",
        }
    }
}
/// Yearly output a head, in dollars, from which a country counts as rich.
const COMFORT: i64 = 9_000;

pub(super) struct Plan {
    pub key: &'static str,
    pub post: Post,
    pub fits: Fits,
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
    fits: Fits,
    title: &'static str,
    pitch: &'static str,
    against: &'static str,
    effects: &'static [(EffectKind, i32, u32)],
) -> Plan {
    Plan {
        key,
        post,
        fits,
        title,
        pitch,
        against,
        effects,
    }
}
pub(super) const PLANS: &[Plan] = &[
    plan(
        "gold",
        Post::Treasury,
        Fits::Rich,
        "Sell part of the gold",
        "Half our reserves lie in a vault and earn nothing. Let me sell some and put the money to work.",
        "Announce a sale and the price falls before we have sold an ounce. We will look like fools.",
        &[(E::Cash, 12, 0), (E::Prestige, -4, 0)],
    ),
    plan(
        "fees",
        Post::Education,
        Fits::Rich,
        "Let universities charge more",
        "Our universities are falling behind the best abroad. Let students pay a part of the cost later.",
        "We promised that study would not depend on money. Every family with a teenager will remember.",
        &[(E::Research, 5, 720), (E::PublicMood, -3, 540)],
    ),
    plan(
        "cards",
        Post::Home,
        Fits::RichVoters,
        "Identity cards for everyone",
        "Other countries live with them well enough. Fraud and smuggling become much harder.",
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
        Fits::SeaPower,
        "Order two large aircraft carriers",
        "Without carriers we ask others for permission. Sign now and our yards have work for years.",
        "Two ships will eat the budget of the whole army, and somebody has to pay for the aircraft as well.",
        &[(E::Prestige, 5, 0), (E::Navy, 8, 0), (E::Cash, -20, 0)],
    ),
    plan(
        "cars",
        Post::Industry,
        Fits::Rich,
        "Save the last big car plant",
        "The owners want to walk away. A state loan keeps thousands at work until we find a buyer.",
        "Others have tried this. The money goes and then the plant goes as well.",
        &[
            (E::PublicMood, 2, 360),
            (E::Cash, -8, 0),
            (E::Production, -1, 360),
        ],
    ),
    plan(
        "waiting",
        Post::Health,
        Fits::RichVoters,
        "Pay private clinics to cut the waiting lists",
        "People wait a year for a new hip. The clinics have empty beds. Why should patients care who owns them?",
        "Do this once and the health service will never be the same again.",
        &[
            (E::PublicMood, 3, 360),
            (E::Cash, -8, 0),
            (E::EliteSupport, -4, 0),
        ],
    ),
    plan(
        "debt",
        Post::Foreign,
        Fits::Rich,
        "Forgive the debts of the poorest countries",
        "They will never pay us back. If we go first, others have to follow, and we lead for once.",
        "Then every debtor will come knocking, and it is our taxpayers who are generous.",
        &[(E::Prestige, 6, 0), (E::Cash, -9, 0)],
    ),
    plan(
        "levy",
        Post::Treasury,
        Fits::Everybody,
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
        Fits::Everybody,
        "Cut every ministry by the same share",
        "Nobody can say it is unfair, and the markets will notice.",
        "Fair to whom? You cut the fat of one house and the bone of another.",
        &[(E::Income, 15, 540), (E::PublicMood, -3, 540)],
    ),
    plan(
        "summit",
        Post::Foreign,
        Fits::Everybody,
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
        Fits::Everybody,
        "A radio station for the world",
        "People abroad hear about us from our rivals. Let them hear us.",
        "Nobody ever trusted a station that a ministry pays for.",
        &[(E::InfluenceGain, 7, 720), (E::Cash, -7, 0)],
    ),
    plan(
        "streets",
        Post::Home,
        Fits::Everybody,
        "More police on the streets",
        "People want to see a uniform when they walk home at night.",
        "They also want a government that trusts them. This looks like fear.",
        &[(E::PublicMood, 2, 540), (E::Income, -8, 540)],
    ),
    plan(
        "files",
        Post::Home,
        Fits::Everybody,
        "Give the security service a longer lead",
        "They know more than they may tell me. Let them work, and we will sleep better.",
        "One day they will know more about us than about our enemies.",
        &[(E::Covert, 6, 720), (E::PublicMood, -2, 540)],
    ),
    plan(
        "pay",
        Post::Defence,
        Fits::Everybody,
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
        Fits::Everybody,
        "Sell old weapons abroad",
        "The depots are full of things we will never use. Others would pay well for them.",
        "Until somebody photographs them in the wrong hands.",
        &[(E::Cash, 8, 0), (E::Prestige, -5, 0)],
    ),
    plan(
        "champion",
        Post::Industry,
        Fits::Everybody,
        "Merge our big firms into one champion",
        "Alone each of them is too small for the world market. Together they can win.",
        "Together they can also name their price, and it is our voters who will pay it.",
        &[(E::Production, 3, 720), (E::PublicMood, -2, 720)],
    ),
    plan(
        "permits",
        Post::Industry,
        Fits::Everybody,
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
        Fits::Everybody,
        "A clinic in every district",
        "In half the country the next doctor is an hour away. That is the first thing people tell me.",
        "Buildings are cheap. Doctors who want to live there are not.",
        &[(E::PublicMood, 3, 720), (E::Income, -13, 720)],
    ),
    plan(
        "tobacco",
        Post::Health,
        Fits::Everybody,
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
        Fits::Everybody,
        "A computer in every classroom",
        "In ten years nobody will find work without them. Let us start with the children.",
        "Half the schools have a leaking roof. The computers will stand under it.",
        &[(E::Research, 4, 720), (E::Cash, -10, 0)],
    ),
    plan(
        "exams",
        Post::Education,
        Fits::Everybody,
        "One hard exam for all schools",
        "Parents have a right to know which schools are failing.",
        "They will know, and then they will ask what we did about it.",
        &[(E::Research, 3, 720), (E::PublicMood, -1, 540)],
    ),
    plan(
        "water",
        Post::Health,
        Fits::Modest,
        "Clean water for the villages",
        "A pump costs less than a hospital bed, and it empties a good many of them.",
        "And who repairs the pump next year? The last ones are rusting where we put them.",
        &[(E::PublicMood, 3, 720), (E::Cash, -9, 0)],
    ),
    plan(
        "donors",
        Post::Treasury,
        Fits::Modest,
        "Take the money and the conditions",
        "The lenders will pay tomorrow if we let them read our books. I would let them.",
        "They will not only read. They will tell us which school to close.",
        &[
            (E::Cash, 14, 0),
            (E::Prestige, -4, 0),
            (E::PublicMood, -1, 540),
        ],
    ),
    plan(
        "fertiliser",
        Post::Industry,
        Fits::Modest,
        "Cheap fertiliser for every farm",
        "Most of our people live off the land. One good harvest does more for them than ten speeches.",
        "Half of it will be sold across the border before the rain comes.",
        &[
            (E::PublicMood, 2, 720),
            (E::Production, 1, 720),
            (E::Income, -11, 720),
        ],
    ),
    plan(
        "return",
        Post::Education,
        Fits::Modest,
        "Bring our graduates home",
        "We pay for their studies, and then other countries get the doctors. Offer them a house and a proper wage.",
        "Those who never left will ask what they did wrong.",
        &[
            (E::Research, 4, 720),
            (E::Income, -6, 720),
            (E::PublicMood, -1, 360),
        ],
    ),
    plan(
        "schoolbook",
        Post::Education,
        Fits::Closed,
        "A new schoolbook about the leadership",
        "Children should learn early whom they have to thank.",
        "They learn it by heart and forget how to ask a question. We need engineers.",
        &[(E::EliteSupport, 5, 0), (E::Research, -2, 720)],
    ),
    plan(
        "guard",
        Post::Defence,
        Fits::Closed,
        "A guard that answers only to you",
        "The army is loyal, I am sure. I would still sleep better with a brigade that is loyal to you alone.",
        "The generals can count. They will ask what this brigade is for.",
        &[
            (E::EliteSupport, 6, 0),
            (E::Readiness, -6, 0),
            (E::Cash, -6, 0),
        ],
    ),
    plan(
        "imports",
        Post::Treasury,
        Fits::Closed,
        "Let loyal families run the imports",
        "They will earn well, and they will never forget who allowed it.",
        "Nor will the people who pay double for sugar.",
        &[
            (E::EliteSupport, 7, 0),
            (E::Income, -8, 720),
            (E::PublicMood, -1, 720),
        ],
    ),
    plan(
        "informers",
        Post::Home,
        Fits::Closed,
        "Reward those who report their neighbours",
        "We cannot have a man on every staircase. But there is always somebody who listens.",
        "Then nobody will tell us the truth any more, and we will be the last to know.",
        &[(E::Covert, 6, 720), (E::PublicMood, -3, 540)],
    ),
    plan(
        "amnesty",
        Post::Foreign,
        Fits::Closed,
        "Free a few well-known prisoners",
        "They are ill, they are famous and they cost us every loan we ask for. Let them go.",
        "The first thing they will do is give an interview.",
        &[
            (E::Prestige, 5, 0),
            (E::EliteSupport, -5, 0),
            (E::Influence, 12, 0),
        ],
    ),
];
pub(super) fn plan_by_key(key: &str) -> Option<&'static Plan> {
    PLANS.iter().find(|p| p.key == key)
}
/// Everyday plans that the ministers of one campaign know.
const EVERYDAY: usize = 5;
impl World {
    /// What the ministers of this country could bring in this campaign: two thirds of what
    /// fits its situation and a few everyday plans, so that no two countries hear the same.
    pub(super) fn plans_here(&self, content: &Content) -> Vec<&'static Plan> {
        let fits = PLANS.iter().filter(|p| self.plan_fits(content, p.fits));
        let (mut every, mut own): (Vec<_>, Vec<_>) = fits.partition(|p| p.fits == Fits::Everybody);
        for list in [&mut every, &mut own] {
            list.sort_by_key(|p| self.person_draw(&self.player, "plans", p.key, 10_000));
        }
        own.truncate((own.len() * 2).div_ceil(3));
        every.truncate(EVERYDAY);
        own.extend(every);
        own
    }
    pub(super) fn plan_fits(&self, content: &Content, fits: Fits) -> bool {
        let me = &self.player;
        let elected = || self.polity(me).regime.competitive();
        let rich = || self.income_a_head(content, me) >= COMFORT;
        match fits {
            Fits::Everybody => true,
            Fits::Rich => rich(),
            Fits::Modest => !rich(),
            Fits::RichVoters => rich() && elected(),
            Fits::Closed => !elected(),
            Fits::SeaPower => {
                let coast = (self.st().provinces_of(&me.0)).any(|(id, _)| province_has_coast(id));
                let ranking = self.power_ranking(content);
                coast && ranking.iter().take(12).any(|s| &s.country == me)
            }
        }
    }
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
