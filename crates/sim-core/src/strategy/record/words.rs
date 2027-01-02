//! What people say about a change, one row for each figure. No row knows a country.
use super::*;

pub(super) struct Words {
    /// Headlines: the figure got better, or worse.
    pub up: &'static str,
    pub down: &'static str,
    /// The same inside a sentence of a newspaper.
    pub good: &'static str,
    pub bad: &'static str,
    /// How a state newspaper turns the loss into a virtue.
    pub spin: &'static str,
    /// What people say about the loss when nobody listens.
    pub private: &'static str,
    /// What the other side says about the loss.
    pub rival: &'static str,
}
pub(super) fn words(m: RuleMeasure) -> Words {
    match m {
        RuleMeasure::Output => Words {
            up: "The country is richer",
            down: "The country is poorer",
            good: "people produce and earn more than before",
            bad: "people produce and earn less than before",
            spin: "The people carry the burden of the nation with pride.",
            private: "The money runs out before the month does.",
            rival: "Look into your purse, and then tell me whether these were good years.",
        },
        RuleMeasure::Jobless => Words {
            up: "More people have work",
            down: "More people are out of work",
            good: "more people have work",
            bad: "more people look for work and find none",
            spin: "Every pair of hands will be needed for the tasks ahead.",
            private: "Everybody knows somebody who has lost a job.",
            rival: "Let the ministers explain their success to those who queue for work.",
        },
        RuleMeasure::Living => Words {
            up: "Life has become easier",
            down: "Life has become harder",
            good: "families live better",
            bad: "families live worse",
            spin: "Modest living is a sign of strength.",
            private: "We eat what there is, and we do not ask why.",
            rival: "People have given up more than this government will ever admit.",
        },
        RuleMeasure::Prices => Words {
            up: "Prices are calmer",
            down: "Prices have lost their hold",
            good: "prices are calmer than before",
            bad: "prices are no longer steady",
            spin: "Speculators abroad are to blame for the prices.",
            private: "Nobody knows what anything will cost next month.",
            rival: "A government that cannot keep money steady cannot keep its word.",
        },
        RuleMeasure::Debt => Words {
            up: "The state owes less",
            down: "The state is deeper in debt",
            good: "the state carries a lighter debt",
            bad: "the state carries a heavier debt",
            spin: "Great plans deserve generous means.",
            private: "They say our grandchildren will still be paying.",
            rival: "They spent the money, and our children will get the bill.",
        },
        RuleMeasure::Approval => Words {
            up: "The government has won people over",
            down: "The government has lost its supporters",
            good: "the government has won supporters",
            bad: "the government has lost supporters",
            spin: "The leadership knows what the people need before they ask.",
            private: "People clap when somebody is watching.",
            rival: "They came with many friends and are left with few.",
        },
        RuleMeasure::Legitimacy => Words {
            up: "The state stands on firmer ground",
            down: "Doubts grow about who should rule",
            good: "more people accept the way the country is ruled",
            bad: "fewer people accept the way the country is ruled",
            spin: "Unity has never been stronger.",
            private: "People ask, quietly, who gave them the right to rule.",
            rival: "Rule without trust is only a habit, and habits can be broken.",
        },
        RuleMeasure::Rank => Words {
            up: "The world listens more closely",
            down: "The world listens less",
            good: "the country counts for more abroad",
            bad: "the country counts for less abroad",
            spin: "Jealous neighbours have failed to shake the nation.",
            private: "Foreign radio hardly mentions us any more.",
            rival: "There was a time when others asked for our opinion.",
        },
        RuleMeasure::Provinces => Words {
            up: "The country has grown",
            down: "The country has become smaller",
            good: "the country holds more land",
            bad: "the country has lost land",
            spin: "What was given up was never needed.",
            private: "On the old maps it is still ours.",
            rival: "They were given a whole country and hand back a smaller one.",
        },
        RuleMeasure::Allies => Words {
            up: "The country has new friends",
            down: "The country stands more alone",
            good: "the country has more allies",
            bad: "the country has fewer allies",
            spin: "A strong nation needs no help.",
            private: "It has become lonely around us.",
            rival: "Count our friends today, and then count those we had.",
        },
    }
}
/// Sentences around the figures, by what a paper may write.
pub(super) struct Openers {
    pub quiet_head: &'static str,
    pub both: &'static str,
    pub only_good: &'static str,
    pub only_bad: &'static str,
    pub neither: &'static str,
}
const FREE: [Openers; 2] = [
    Openers {
        quiet_head: "Much as it was",
        both: "Readers will have to weigh one against the other.",
        only_good: "We looked for the catch and found little.",
        only_bad: "It is hard to name a gain to set against it.",
        neither: "the country looks much as it did. That may be the best or the worst one can say.",
    },
    Openers {
        quiet_head: "A quiet term",
        both: "The two belong in the same sentence, whatever the ministers say.",
        only_good: "The government may take credit for it, though luck had a hand in it.",
        only_bad: "The government calls it a difficult time. It was also their time.",
        neither: "little has changed. Those who hoped for more are as disappointed as those who feared it.",
    },
];
const LICENSED: [Openers; 2] = [
    Openers {
        quiet_head: "Steady hands",
        both: "Some readers write to us about other matters. We thank them for their patience.",
        only_good: "The editors join the good wishes of their readers.",
        only_bad: "much remains to be done, as the government itself has said.",
        neither: "the country is calm, and calm is worth something.",
    },
    Openers {
        quiet_head: "Calm and order",
        both: "Not everything can be printed on one page.",
        only_good: "The ministry asked us to mention it, and for once we do so gladly.",
        only_bad: "the authorities are aware of certain difficulties and are studying them.",
        neither: "the country goes about its work.",
    },
];
const CONTROLLED: [Openers; 2] = [
    Openers {
        quiet_head: "Forward, with a steady hand",
        both: "",
        only_good: "All of this was foreseen in the plan.",
        only_bad: "",
        neither: "the nation stands united behind its leadership.",
    },
    Openers {
        quiet_head: "The right path",
        both: "",
        only_good: "Letters of thanks arrive every day.",
        only_bad: "",
        neither: "the whole nation looks to the future with confidence.",
    },
];
pub(super) fn openers(tone: PressTone, draw: u32) -> &'static Openers {
    let set = match tone {
        PressTone::Free => &FREE,
        PressTone::Licensed => &LICENSED,
        PressTone::Controlled => &CONTROLLED,
    };
    &set[draw as usize % set.len()]
}
