//! What the answers to an occasional event of the pack say: what the government does, and
//! whom it concerns. The pack fixes the consequences and keeps the words of its release.
#[cfg(test)]
use super::World;
use super::{EventOption, StrategyEvent};

/// Longest name of an answer and longest explanation, in bytes.
#[cfg(test)]
const ANSWER_LENGTH: (usize, usize) = (30, 100);

/// Name and explanation of each answer, in the order of the pack.
type Answers = &'static [(&'static str, &'static str)];
static ANSWERS: &[(&str, Answers)] = &[
    (
        "millennium_summit",
        &[
            (
                "Commit to development aid",
                "Announce goals for schools and clinics abroad. Voters ask about the schools at home.",
            ),
            (
                "Hold private meetings",
                "Use the summit to prepare agreements. Aid groups had hoped for a promise on poverty.",
            ),
            (
                "Send the deputy instead",
                "Stay at home and work on domestic matters. Other governments notice your absence.",
            ),
        ],
    ),
    (
        "euro_cash",
        &[
            (
                "Support the new currency",
                "Welcome it in Berlin and Paris and help shops change, though some voters mistrust it.",
            ),
            (
                "Exchange reserves early",
                "The treasury buys before the change and earns on the rate. The banks lose the business.",
            ),
            (
                "Warn against the currency",
                "Tell voters that the common currency will fail. Germany takes offence.",
            ),
        ],
    ),
    (
        "athens",
        &[
            (
                "Pay for a larger team",
                "Pay trainers and travel for more athletes. Local sports clubs get less.",
            ),
            (
                "Send a team and spectators",
                "Attend the ceremony without more money for sport. The team wins fewer medals.",
            ),
        ],
    ),
    (
        "strike_wave",
        &[
            (
                "Accept the pay demands",
                "The treasury pays higher wages, and the strikers return to work.",
            ),
            (
                "Refuse the demands",
                "The strike goes on for weeks. The public suffers, and senior officials approve.",
            ),
            (
                "Appoint a pay commission",
                "Work resumes while an independent chair negotiates. Employers fear the result.",
            ),
        ],
    ),
    (
        "scandal",
        &[
            (
                "Dismiss the minister",
                "Remove the minister and pass the documents to the courts. The minister's allies object.",
            ),
            (
                "Deny the accusations",
                "Defend the minister in public. Your allies are relieved, and voters do not believe it.",
            ),
            (
                "Release foreign secrets",
                "Publish confidential letters from other governments to draw attention away from the case.",
            ),
        ],
    ),
    (
        "defector",
        &[
            (
                "Grant asylum",
                "Give him protection and question him. His own government protests.",
            ),
            (
                "Return him for payment",
                "Hand him back to his government in return for money. Your reputation suffers.",
            ),
            (
                "Turn him away quietly",
                "Note what he has already said and send him away. The secret service had plans for him.",
            ),
        ],
    ),
    (
        "bumper_harvest",
        &[
            (
                "Buy grain for the reserve",
                "Store part of the harvest for a bad year. Bread stays dear, and unions complain.",
            ),
            (
                "Export the surplus",
                "Sell the grain abroad for the treasury. Bread at home becomes no cheaper.",
            ),
            (
                "Pay for harvest festivals",
                "Give everybody a day off, with fairs. Employers pay the wages for it.",
            ),
        ],
    ),
    (
        "blackout",
        &[
            (
                "Repair the grid at once",
                "Pay for new lines and transformers, so that the supply becomes more reliable.",
            ),
            (
                "Ration power for industry",
                "Homes and hospitals come first. Factories lose working hours for four months.",
            ),
            (
                "Hold the utility responsible",
                "Order an inquiry into the electricity company. The grid itself is not repaired.",
            ),
        ],
    ),
    (
        "laureate",
        &[
            (
                "Fund a research institute",
                "Build laboratories for her field. New firms bring in revenue for three years.",
            ),
            (
                "Give a state reception",
                "Honour her before foreign guests. Her colleagues had asked for money for research.",
            ),
        ],
    ),
    (
        "border_incident",
        &[
            (
                "Call the other government",
                "Agree on a joint inquiry and withdraw both patrols. The army feels let down.",
            ),
            (
                "Send troops to the border",
                "More units move to the border and train there. The neighbour sees it as a threat.",
            ),
            (
                "Demand a public apology",
                "Voters approve of the firm tone. The other government refuses, and relations suffer.",
            ),
        ],
    ),
    (
        "refugees",
        &[
            (
                "Open reception centres",
                "Pay for shelter, food and doctors inside the country. Some voters object to the cost.",
            ),
            (
                "Pay for camps abroad",
                "Give money to relief agencies that look after the refugees on the other side of the border.",
            ),
            (
                "Close the crossing",
                "Border guards turn people back. Many voters agree, and foreign governments criticise it.",
            ),
        ],
    ),
    (
        "arms_fair",
        &[
            (
                "Buy aircraft at the fair",
                "Order the aircraft on display for the air force.",
            ),
            (
                "Offer our own weapons",
                "National manufacturers win foreign orders. Neighbouring countries are concerned.",
            ),
            (
                "Refuse permission",
                "The fair moves to another country. Peace groups approve, and the generals do not.",
            ),
        ],
    ),
    (
        "think_tank",
        &[
            (
                "Reform the ministry",
                "Reorganise the departments as the report proposes. Envoys work better for three years.",
            ),
            (
                "Promote the author",
                "Give the author a senior post, over the heads of officials who waited for it.",
            ),
            (
                "Keep the report secret",
                "Senior diplomats are spared a public debate. Scholars protest against the secrecy.",
            ),
        ],
    ),
    (
        "concert",
        &[
            (
                "Attend the event",
                "Many citizens like to see you there. Unions ask who paid for the seats.",
            ),
            (
                "Pay for a foreign broadcast",
                "Pay for a live transmission abroad. Local theatres had hoped for the money.",
            ),
            (
                "Send a minister instead",
                "You use the evening for political talks, and people notice the empty seat.",
            ),
        ],
    ),
    (
        "general_speaks",
        &[
            (
                "Dismiss the general",
                "The government keeps its authority over the army. Officers resent it, and training suffers.",
            ),
            (
                "Pay for new ships",
                "The treasury orders ships for the navy, and the officers are satisfied.",
            ),
            (
                "Take no action",
                "Say that the general spoke for himself. Senior officers feel ignored.",
            ),
        ],
    ),
    (
        "bridge",
        &[
            (
                "Open the bridge in person",
                "Celebrate with the engineers. Nobody asks any more why the bills were so high.",
            ),
            (
                "Audit the contract",
                "Inspectors examine the costs and correct the rules for contracts. Contractors complain.",
            ),
            (
                "Order three more bridges",
                "The treasury pays for three further crossings, which increase trade for five years.",
            ),
        ],
    ),
    (
        "oil_shock",
        &[
            (
                "Release the fuel reserve",
                "Sell stored fuel to filling stations. The reserve has to be filled again later.",
            ),
            (
                "Subsidise fuel prices",
                "The treasury pays part of the price for drivers and hauliers.",
            ),
            (
                "Leave prices unchanged",
                "Drivers pay the full price. The treasury earns more from fuel tax for a year.",
            ),
        ],
    ),
    (
        "royal_visit",
        &[
            (
                "Hold a full state ceremony",
                "Pay for parades and a banquet. Guests are impressed, and unions count the cost.",
            ),
            (
                "Hold a working visit",
                "Use the time for negotiations between ministers. The guests find the welcome cool.",
            ),
            (
                "Postpone the visit",
                "Save the cost of the visit. The guest's government is disappointed.",
            ),
        ],
    ),
    (
        "hackers",
        &[
            (
                "Recruit the intruders",
                "Offer them posts in place of a trial. Officers dislike their new colleagues.",
            ),
            (
                "Rebuild the network",
                "Pay for new computers and training, so that ministries work more reliably.",
            ),
            (
                "Attack foreign networks",
                "Blame a foreign service and break into its computers in return.",
            ),
        ],
    ),
    (
        "youth_wave",
        &[
            (
                "Meet the protesters",
                "Go to the square and promise a law. The police and your officials call it weakness.",
            ),
            (
                "Clear the square",
                "The police remove the tents by force. Officials approve, and voters and foreigners do not.",
            ),
            (
                "Wait without a decision",
                "Leave the protesters in the square and give no answer. Your supporters are disappointed.",
            ),
        ],
    ),
    (
        "surplus",
        &[
            (
                "Refund it to taxpayers",
                "Send every household an equal payment.",
            ),
            (
                "Invest it in public works",
                "It brings in revenue for five years. Taxpayers had hoped for a refund.",
            ),
            (
                "Keep it for the cabinet",
                "Ministers use the money to win support for their plans. Newspapers criticise it.",
            ),
        ],
    ),
    (
        "whales",
        &[
            (
                "Cancel the exercise",
                "The fleet returns to port, and the crews lose weeks of training.",
            ),
            (
                "Continue at a distance",
                "The ships move away and finish their training. Animal welfare groups protest.",
            ),
        ],
    ),
    (
        "rival_poaches",
        &[
            (
                "Offer larger loans",
                "Match the offers with public money and keep the influence that you have.",
            ),
            (
                "Send your own envoys",
                "Remind the partners of earlier help. Our companies lose the contracts all the same.",
            ),
            (
                "Make no offer",
                "Save the money. Some governments conclude that your support is limited.",
            ),
        ],
    ),
    (
        "space",
        &[
            (
                "Accept the place",
                "Pay for training and the flight. Schools and television follow the journey.",
            ),
            (
                "Decline the offer",
                "Save the money and talk about other agreements. Scientists regret the lost chance.",
            ),
        ],
    ),
];

/// One answer as a card and the news name it.
pub(in crate::strategy) fn answer_words(event: &StrategyEvent, option: usize) -> (&str, &str) {
    let written = (ANSWERS.iter())
        .find(|(id, a)| *id == event.id && a.len() == event.options.len())
        .and_then(|(_, a)| a.get(option));
    match (written, event.options.get(option)) {
        (Some((label, text)), _) => (label, text),
        (None, Some(EventOption { label, text, .. })) => (label, text),
        (None, None) => ("", ""),
    }
}

/// The special quality of the countries of the first pack, whose words are fixed there.
static QUALITIES: &[(&str, &str)] = &[
    (
        "GBR",
        "Britain has embassies in most capitals and close ties with the Commonwealth.",
    ),
    (
        "USA",
        "No other country can send forces, money and diplomats to so many places.",
    ),
    (
        "FRA",
        "French governments decide on foreign policy independently of the large blocs.",
    ),
    (
        "DEU",
        "German companies sell machines and cars in almost every market.",
    ),
    (
        "RUS",
        "A very large territory and a harsh winter make an invasion difficult.",
    ),
    (
        "CHN",
        "The economy grows quickly, and with it the country's weight in the world.",
    ),
    (
        "IND",
        "India works with many powers and has joined none of the military blocs.",
    ),
    (
        "JPN",
        "Advanced factories make military equipment cheaper to produce.",
    ),
    (
        "BRA",
        "The largest country in South America speaks for developing countries.",
    ),
    (
        "ZAF",
        "The peaceful end of apartheid gives the government respect abroad.",
    ),
    (
        "SAU",
        "Saudi Arabia can raise or lower the oil price with its spare production.",
    ),
    (
        "IRN",
        "Iran supports allied movements and parties in several neighbouring countries.",
    ),
    (
        "CUB",
        "Cuban doctors work in many poor countries and win friends for the government.",
    ),
    (
        "PRK",
        "The armed forces receive food, fuel and money before anybody else.",
    ),
    (
        "MMR",
        "The army runs the government and many companies, and pays its soldiers little.",
    ),
];
impl super::super::NationProfile {
    /// What makes this country special, in one sentence.
    pub fn quality(&self) -> &str {
        (QUALITIES.iter())
            .find(|(code, _)| *code == self.country.0)
            .map_or(&self.trait_text, |(_, text)| text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Content, CountryId};

    #[test]
    fn every_answer_of_the_played_pack_is_explained_here() {
        for content in [
            Content::grand_strategy_world(),
            Content::grand_strategy_bundled(),
        ] {
            let content = content.unwrap();
            let rules = content.strategy.as_ref().unwrap();
            for event in &rules.events {
                let (_, own) = (ANSWERS.iter())
                    .find(|(id, _)| *id == event.id)
                    .unwrap_or_else(|| panic!("{} has no answers", event.id));
                assert_eq!(own.len(), event.options.len(), "{}", event.id);
                for (i, (label, text)) in own.iter().enumerate() {
                    assert!((5..=ANSWER_LENGTH.0).contains(&label.len()), "{label}");
                    assert!((30..=ANSWER_LENGTH.1).contains(&text.len()), "{text}");
                    assert!(text.ends_with('.'), "{text}");
                    assert_ne!(*text, event.options[i].text, "{}", event.id);
                    assert_eq!(answer_words(event, i), (*label, *text));
                }
            }
            assert_eq!(ANSWERS.len(), rules.events.len());
            for (code, text) in QUALITIES {
                let nation = rules.nation(&CountryId((*code).into())).unwrap();
                assert_ne!(nation.trait_text, *text);
                assert_eq!(nation.quality(), *text);
                assert!((30..=ANSWER_LENGTH.1).contains(&text.len()), "{text}");
            }
        }
    }

    #[test]
    fn cards_and_news_use_the_same_words() {
        let content = Content::grand_strategy_bundled().unwrap();
        let mut world = World::new(&content, CountryId("FIN".into()), 3).unwrap();
        let rules = content.strategy.as_ref().unwrap();
        for event in &rules.events {
            let d = crate::strategy::PendingDecision {
                id: 1,
                event: event.id.clone(),
                day: world.day,
                expires: world.day,
                cause: None,
            };
            let card = world.decision_card(&content, &d).unwrap();
            for o in &card.options {
                assert_eq!(
                    (o.label.as_str(), o.text.as_str()),
                    answer_words(event, o.index)
                );
            }
        }
        let concert = rules.events.iter().find(|e| e.id == "concert").unwrap();
        world
            .strategy
            .as_mut()
            .unwrap()
            .decisions
            .push(crate::strategy::PendingDecision {
                id: 99,
                event: concert.id.clone(),
                day: world.day,
                expires: world.day,
                cause: None,
            });
        world.expire_offers(&content);
        assert!(
            world
                .events
                .iter()
                .any(|e| e.text.contains("Attend the event"))
        );
    }
}
