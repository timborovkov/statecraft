//! What ministers bring to the table. Every plan helps one thing and hurts another, and a
//! colleague speaks against it. All plans are authored. Some fit only a rich country, a poor
//! one, a monarchy, a junta, a state without a coast or one with a dangerous neighbour. Which
//! countries those are follows from the campaign and is never written down here. `{capital}`,
//! `{friend}` and `{foe}` stand for the capital and for the best and the worst neighbour.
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
    /// Not rich, and voters decide who governs.
    ModestVoters,
    /// Under [`HARDSHIP`] dollars a head.
    Poor,
    /// The same, where people pay for what the state does not give.
    PoorMarket,
    /// The state plans what is made and sold.
    Planned,
    /// Nobody can be voted out.
    Closed,
    OneParty,
    Crown,
    Officers,
    Clergy,
    Strongman,
    /// Fewer than [`FEW`] people.
    Small,
    /// No coast of its own.
    Inland,
    /// Energy sold abroad carries the economy.
    Energy,
    /// A neighbour on very bad terms.
    Threatened,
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
            Self::ModestVoters => {
                "Your country is not rich, and voters want to see that something is done."
            }
            Self::Poor => "Your country is among the poorest.",
            Self::PoorMarket => {
                "Your country is among the poorest, and people pay for what the state does not give."
            }
            Self::Planned => "Your state plans what is made and sold.",
            Self::OneParty => "One party rules, and the plan goes through its ranks.",
            Self::Crown => "The crown rules, and the plan goes through the court.",
            Self::Officers => "Officers rule, and they expect such plans.",
            Self::Clergy => "The clergy rules, and it expects such plans.",
            Self::Strongman => "One person rules, and ministers bring what might please.",
            Self::Small => "Your country has fewer than two million people.",
            Self::Inland => "Your country has no coast and depends on a neighbour.",
            Self::Energy => "Energy sold abroad carries your economy.",
            Self::Threatened => "You are on very bad terms with a neighbour.",
            Self::Closed => "Nobody can be voted out, so it could be done.",
            Self::SeaPower => "Your country is among the first powers and has a coast.",
        }
    }
}
/// Yearly output a head, in dollars, from which a country counts as rich.
const COMFORT: i64 = 9_000;
const HARDSHIP: i64 = 1_200;
const FEW: u64 = 2_000_000;
/// Relations at which a neighbour is a danger.
const DANGER: i32 = -40;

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
        &[
            (E::EliteSupport, 5, 0),
            (E::Research, -2, 720),
            (E::PublicMood, -1, 540),
        ],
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
    plan(
        "villages",
        Post::Home,
        Fits::OneParty,
        "Let villages elect their own heads",
        "The party keeps the provinces. Below that, let people throw out a thief by themselves.",
        "Today the village, tomorrow the district. Nobody stops at the first step.",
        &[(E::PublicMood, 4, 540), (E::EliteSupport, -6, 0)],
    ),
    plan(
        "statutes",
        Post::Treasury,
        Fits::OneParty,
        "Let party members own companies",
        "They do it anyway, in the names of their cousins. If we allow it, we can at least tax it.",
        "And what do we tell the old members, who gave everything up for the party?",
        &[(E::Income, 8, 720), (E::EliteSupport, -6, 0)],
    ),
    plan(
        "works",
        Post::Industry,
        Fits::OneParty,
        "Close the state works that lose money",
        "A third of them make things that nobody has ordered since I was young.",
        "Whole towns hang on those gates. You will not be there when they read the notice.",
        &[(E::Production, 3, 720), (E::PublicMood, -4, 540)],
    ),
    plan(
        "allowances",
        Post::Treasury,
        Fits::Crown,
        "Smaller allowances for the royal family",
        "There are more of them every year, and each has a palace to keep cool or warm.",
        "They sit in the family council. They will ask who else could wear the crown.",
        &[(E::Income, 7, 720), (E::EliteSupport, -8, 0)],
    ),
    plan(
        "council",
        Post::Home,
        Fits::Crown,
        "A council that may ask questions",
        "It decides nothing. But people who are heard shout less.",
        "Give them a hall and they will want a vote. I have read some history.",
        &[(E::PublicMood, 4, 540), (E::EliteSupport, -5, 0)],
    ),
    plan(
        "tour",
        Post::Foreign,
        Fits::Crown,
        "A royal journey around the world",
        "A crown opens doors that stay shut for my diplomats. Four months, two ships, many gifts.",
        "Four months without anybody here who may sign a paper.",
        &[
            (E::Prestige, 6, 0),
            (E::Cash, -7, 0),
            (E::InfluenceGain, -3, 120),
        ],
    ),
    plan(
        "date",
        Post::Home,
        Fits::Officers,
        "Name a date for elections",
        "It does not have to be soon. It only has to be a date, and half the world will talk to us again.",
        "The officers did not take this risk to be thanked and sent home.",
        &[
            (E::Prestige, 6, 0),
            (E::PublicMood, 3, 540),
            (E::EliteSupport, -9, 0),
        ],
    ),
    plan(
        "majors",
        Post::Defence,
        Fits::Officers,
        "Promote a hundred young officers",
        "The majors did the work while the generals waited to see who would win. They have not forgotten.",
        "Then a hundred colonels will wonder why they were passed over.",
        &[(E::Readiness, 5, 0), (E::EliteSupport, -6, 0)],
    ),
    plan(
        "ports",
        Post::Industry,
        Fits::Officers,
        "Let the army run the ports",
        "Nothing disappears from a quay with a sentry on it.",
        "Nothing moves on it either. Ask the traders.",
        &[
            (E::Income, 8, 720),
            (E::Production, -2, 540),
            (E::PublicMood, -2, 360),
        ],
    ),
    plan(
        "scripture",
        Post::Education,
        Fits::Clergy,
        "More scripture, fewer foreign books",
        "A pupil who knows the law of God needs no lecture on obedience.",
        "And who will repair the power stations in twenty years?",
        &[
            (E::EliteSupport, 7, 0),
            (E::Research, -6, 720),
            (E::PublicMood, -1, 540),
        ],
    ),
    plan(
        "debate",
        Post::Foreign,
        Fits::Clergy,
        "Send scholars to debate abroad",
        "They think we are afraid of questions. Let them meet the best of us.",
        "Some of the best will not come back.",
        &[(E::Prestige, 5, 0), (E::EliteSupport, -5, 0)],
    ),
    plan(
        "dishes",
        Post::Home,
        Fits::Clergy,
        "Look away from the satellite dishes",
        "There is one on every roof. I can send the police up there, or I can have something useful for them to do.",
        "The seminaries will call it surrender, and they will say it on Friday.",
        &[(E::PublicMood, 4, 540), (E::EliteSupport, -7, 0)],
    ),
    plan(
        "square",
        Post::Industry,
        Fits::Strongman,
        "A great square in {capital}",
        "Every visitor should see at once who built this country. The stone could come from our own quarries.",
        "People will count the lamps and think of their own dark street.",
        &[
            (E::Prestige, 6, 0),
            (E::Cash, -10, 0),
            (E::PublicMood, -1, 360),
        ],
    ),
    plan(
        "family",
        Post::Treasury,
        Fits::Strongman,
        "Tax the friends of the family",
        "I say this once and to you alone: the richest twenty people in the country pay nothing.",
        "They are the twenty people who would hide you if it came to that.",
        &[(E::Income, 10, 720), (E::EliteSupport, -9, 0)],
    ),
    plan(
        "governors",
        Post::Home,
        Fits::Strongman,
        "Move the governors every two years",
        "Nobody should stay long enough to grow roots. Roots become followers.",
        "Then nobody will know their province, and everybody will steal faster.",
        &[(E::InfluenceGain, 7, 720), (E::Income, -4, 720)],
    ),
    plan(
        "pupils",
        Post::Education,
        Fits::PoorMarket,
        "School without fees",
        "The fee is a week's food. Families choose which child may go, and it is seldom the girl.",
        "The benches will be full and the teachers will be the same three as before.",
        &[
            (E::PublicMood, 4, 720),
            (E::Research, 3, 720),
            (E::Cash, -12, 0),
        ],
    ),
    plan(
        "leases",
        Post::Industry,
        Fits::Poor,
        "Lease land to foreign farms",
        "They bring pumps and tractors, and they pay for thirty years in advance.",
        "People already live on that land. They have no paper, but they have graves there.",
        &[(E::Cash, 14, 0), (E::PublicMood, -4, 540)],
    ),
    plan(
        "nets",
        Post::Health,
        Fits::Poor,
        "Nets and vaccines before the new hospital",
        "For the price of one building in {capital} we could reach every child in the country.",
        "The doctors in {capital} were promised that building. They are the ones who write about us.",
        &[(E::PublicMood, 4, 720), (E::EliteSupport, -6, 0)],
    ),
    plan(
        "stalls",
        Post::Treasury,
        Fits::ModestVoters,
        "Tax the market stalls",
        "Half the economy never sees a receipt. One small coin a day from each of them, and we can pay our clerks.",
        "Half the economy also votes.",
        &[(E::Income, 9, 720), (E::PublicMood, -4, 540)],
    ),
    plan(
        "generals",
        Post::Defence,
        Fits::ModestVoters,
        "Send half the generals home",
        "We have more generals than battalions. Each has a car, a driver and an opinion.",
        "Opinions travel. I would rather have them at a desk than in a café together.",
        &[(E::Income, 7, 720), (E::EliteSupport, -8, 0)],
    ),
    plan(
        "booths",
        Post::Home,
        Fits::ModestVoters,
        "A list of voters without the dead",
        "My own grandfather voted twice last time, and he has been dead for ten years. Let us count properly.",
        "Some of our friends owe their seats to those grandfathers.",
        &[
            (E::Prestige, 4, 0),
            (E::PublicMood, 2, 540),
            (E::EliteSupport, -6, 0),
        ],
    ),
    plan(
        "flags",
        Post::Treasury,
        Fits::Small,
        "Register ships that will never come here",
        "They need a flag, we need the fees. Nobody has to build a harbour for it.",
        "One of them will sink somewhere, and then our flag is on every screen.",
        &[(E::Income, 9, 720), (E::Prestige, -5, 0)],
    ),
    plan(
        "embassies",
        Post::Foreign,
        Fits::Small,
        "Share embassies with our friends",
        "We pay for houses in cities where we have nothing to say. One roof and three flags would do.",
        "Then others hear everything we say there, before we have said it.",
        &[
            (E::Cash, 6, 0),
            (E::Income, 3, 720),
            (E::InfluenceGain, -4, 720),
            (E::Prestige, -2, 0),
        ],
    ),
    plan(
        "strangers",
        Post::Education,
        Fits::Small,
        "A university for foreign students",
        "We cannot sell much, but we can teach. They pay, and later they are ministers at home.",
        "Our own children will not find a room in {capital} any more.",
        &[
            (E::Research, 4, 720),
            (E::Income, 4, 720),
            (E::PublicMood, -3, 540),
        ],
    ),
    plan(
        "corridor",
        Post::Foreign,
        Fits::Inland,
        "Pay for a road through {friend}",
        "Everything we sell goes through somebody else's harbour. If we pay for the road, they can hardly close it.",
        "We will have built a fine road in another country, and they will still hold the key.",
        &[(E::Production, 3, 720), (E::Cash, -10, 0)],
    ),
    plan(
        "freight",
        Post::Industry,
        Fits::Inland,
        "An airport for freight",
        "What is light and expensive can fly over every border. Let us make such things.",
        "A kilo by air costs what a tonne costs by sea.",
        &[(E::Income, 7, 720), (E::Cash, -9, 0)],
    ),
    plan(
        "fund",
        Post::Treasury,
        Fits::Energy,
        "Put the energy money out of our own reach",
        "The wells will be empty one day. Let us save a part, and make it hard for ourselves to touch it.",
        "Try to explain a full vault to people with an empty kitchen.",
        &[
            (E::Income, 7, 1080),
            (E::Cash, -8, 0),
            (E::PublicMood, -2, 360),
        ],
    ),
    plan(
        "refinery",
        Post::Industry,
        Fits::Energy,
        "Refine it at home",
        "We sell it cheap and buy it back expensive. The profit is made between the two.",
        "A refinery is ten years of work, and the price may be gone in two.",
        &[(E::Production, 4, 720), (E::Cash, -14, 0)],
    ),
    plan(
        "advance",
        Post::Foreign,
        Fits::Energy,
        "Sell the next years in advance",
        "There are buyers who would pay today for what we pump in five years.",
        "Then the next government works for nothing. We might be the next government.",
        &[
            (E::Cash, 18, 0),
            (E::Income, -8, 1080),
            (E::Prestige, -2, 0),
        ],
    ),
    plan(
        "border",
        Post::Defence,
        Fits::Threatened,
        "Mines along the border with {foe}",
        "A field that nobody can cross guards itself, also at night and also when we have no money.",
        "Children cross fields. The mines will still be there when we have made peace with {foe}.",
        &[(E::Combat, 4, 720), (E::Prestige, -5, 0)],
    ),
    plan(
        "line",
        Post::Foreign,
        Fits::Threatened,
        "A quiet line to {foe}",
        "Two telephones that nobody else knows about. The worst wars begin because nobody could ring.",
        "If it comes out that we talk to {foe}, I would not want to be the one who explains it.",
        &[(E::Influence, 14, 0), (E::EliteSupport, -6, 0)],
    ),
    plan(
        "shelters",
        Post::Home,
        Fits::Threatened,
        "Let every school practise for an attack",
        "If {foe} ever comes, five calm minutes will save thousands.",
        "We will have taught a whole generation to be afraid of {foe}, and of us.",
        &[(E::Readiness, 6, 0), (E::PublicMood, -3, 540)],
    ),
    plan(
        "gardens",
        Post::Industry,
        Fits::Planned,
        "Let people sell what they grow",
        "They grow it anyway, behind the house. On a market we would at least see it on the table.",
        "First cabbages, then shoes. In the end somebody asks what the plan is for.",
        &[(E::PublicMood, 4, 540), (E::EliteSupport, -7, 0)],
    ),
    plan(
        "norms",
        Post::Treasury,
        Fits::Planned,
        "Pay by what is made, not by the plan",
        "Every works reports that it did more than it should. The shops are empty all the same.",
        "If the true numbers come out, somebody will have to answer for the old ones.",
        &[(E::Production, 3, 720), (E::EliteSupport, -7, 0)],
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
        let fits = (PLANS.iter())
            .filter(|p| self.plan_fits(content, p.fits) && self.plan_matters(content, p));
        let (mut every, mut own): (Vec<_>, Vec<_>) = fits.partition(|p| p.fits == Fits::Everybody);
        for list in [&mut every, &mut own] {
            list.sort_by_key(|p| self.person_draw(&self.player, "plans", p.key, 10_000));
        }
        own.truncate((own.len() * 2).div_ceil(3));
        every.truncate(EVERYDAY);
        own.extend(every);
        own
    }
    /// Whether the plan gives and takes something here. In a tiny economy a share of it can be
    /// too small a sum for the books, and then nobody would have to weigh anything.
    pub(super) fn plan_matters(&self, content: &Content, p: &Plan) -> bool {
        let whole = self.plan_tags(content, p, false);
        whole.iter().any(|t| t.tone > 0)
            && whole.iter().any(|t| t.tone < 0)
            && (self.plan_tags(content, p, true).iter()).any(|t| t.tone < 0)
    }
    pub(super) fn plan_fits(&self, content: &Content, fits: Fits) -> bool {
        let me = &self.player;
        let elected = || self.polity(me).regime.competitive();
        let regime = |r: Regime| self.polity(me).regime == r;
        let planned = || self.polity(me).law(LawCategory::Economy) == Statute::CommandEconomy;
        let rich = || self.income_a_head(content, me) >= COMFORT;
        let coast = || (self.st().provinces_of(&me.0)).any(|(id, _)| province_has_coast(id));
        match fits {
            Fits::Everybody => true,
            Fits::Rich => rich(),
            Fits::Modest => !rich(),
            Fits::RichVoters => rich() && elected(),
            Fits::ModestVoters => !rich() && elected(),
            Fits::Poor => self.income_a_head(content, me) < HARDSHIP,
            Fits::PoorMarket => self.plan_fits(content, Fits::Poor) && !planned(),
            Fits::Planned => planned(),
            Fits::Closed => !elected(),
            Fits::OneParty => regime(Regime::SingleParty),
            Fits::Crown => regime(Regime::AbsoluteMonarchy),
            Fits::Officers => regime(Regime::Military),
            Fits::Clergy => regime(Regime::Theocracy),
            Fits::Strongman => regime(Regime::Personalist),
            Fits::Small => self.countries[me].population.0 < FEW,
            Fits::Inland => !coast() && self.next_door(content).is_some(),
            Fits::Energy => self.energy_exports(me).saturating_mul(12) > self.gdp(content, me),
            Fits::Threatened => (self.next_door(content)).is_some_and(|(_, _, bad)| bad <= DANGER),
            Fits::SeaPower => {
                let ranking = self.power_ranking(content);
                coast() && ranking.iter().take(12).any(|s| &s.country == me)
            }
        }
    }
    /// The neighbours on the best and the worst terms, and how bad the worst are.
    fn next_door(&self, content: &Content) -> Option<(CountryId, CountryId, i32)> {
        let me = &self.player;
        let near = &content.strategy.as_ref()?.nation(me)?.neighbours;
        let terms = |id: &CountryId| self.st().relation(me, id).map_or(0, |r| r.opinion);
        let near = || near.iter().filter(|id| self.countries.contains_key(id));
        let best = near().max_by_key(|id| (terms(id), std::cmp::Reverse(*id)))?;
        let worst = near().min_by_key(|id| (terms(id), *id))?;
        Some((best.clone(), worst.clone(), terms(worst)))
    }
    /// A plan in the words of this country.
    pub(super) fn plan_text(&self, content: &Content, text: &str) -> String {
        if !text.contains('{') {
            return text.into();
        }
        let capital = content.country(&self.player).map(|c| c.capital.as_str());
        let text = text.replace("{capital}", capital.unwrap_or("the capital"));
        let Some((friend, foe, _)) = self.next_door(content) else {
            return text
                .replace("{friend}", "next door")
                .replace("{foe}", "next door");
        };
        let named = |id| views::name(content, id);
        views::with_articles(
            &text
                .replace("{friend}", &named(&friend))
                .replace("{foe}", &named(&foe)),
        )
    }
}
impl Plan {
    /// The whole of it, or the half on which two ministers can agree.
    pub(super) fn effects(&self, half: bool) -> Vec<Effect> {
        // A compromise never takes the price off the table: losses are rounded up.
        let cut = |v: i32| if half { v.div_euclid(2) } else { v };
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
