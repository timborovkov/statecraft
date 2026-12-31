//! A small set of parts that uses every new means once. Only the tests see it.
use super::trees::short::*;
use super::*;

pub(super) static MODULES: &[FocusModule] = &[MINES, VOTES, ARMY];
pub(super) static CROSSINGS: &[FocusCrossing] = &[FocusCrossing {
    of: ["trial_mines", "trial_army"],
    focuses: &[focus(
        "trial_met",
        ARM,
        "Guards at the Pits",
        "shield",
        60,
        "Soldiers watch the {ore_name}.",
    )
    .all(&["trial_pit", "trial_parade"])
    .gives(&[R::Gain(E::Readiness, 4), R::Unrest(3)])],
}];
const MINES: FocusModule = FocusModule {
    key: "trial_mines",
    slot: FocusSlot::Living,
    name: "Mines",
    focuses: &[
        focus(
            "trial_pit",
            ECO,
            "Pits of {poorest}",
            "hard_hat",
            60,
            "{poorest} has {ore_name}, and {near_name} wants it.",
        )
        .gives(&[
            R::Site("@mine", P::Usual, 20),
            R::Toward("@near", 4),
            R::Letter("trial_letter", 40),
        ]),
        focus(
            "trial_way",
            ECO,
            "New Machines",
            "gear",
            60,
            "Machines take over from hands.",
        )
        .all(&["trial_pit"])
        .needs(&[C::Runs("@mine", 1)])
        .gives(&[R::Method("@mine", "Mechanised mining"), R::Unrest(3)]),
        focus(
            "trial_licence",
            ECO,
            "Export Licence",
            "scales",
            60,
            "Raw {ore_name} leaves only with a licence.",
        )
        .all(&["trial_pit"])
        .needs(&[C::Sells("@ore", 1)])
        .gives(&[
            R::Duty("@ore", 0, 10),
            R::Reserve("@ore", 30),
            R::Reserve("grain", 60),
        ]),
        focus(
            "trial_investors",
            ECO,
            "Shares for Sale",
            "briefcase",
            60,
            "Owners abroad bring money and take profits.",
        )
        .any(&["trial_way", "trial_licence"])
        .open(&[C::Any(&[C::Makes("grain", 1), C::Buys("grain", 1)])])
        .gives(&[R::Investors("@mine", 40), R::Group(G::Labour, -3)]),
        mission(
            "trial_first",
            ECO,
            "A Record Year",
            "flag_banner",
            "One good year would settle the doubts.",
        )
        .all(&["trial_pit"])
        .needs(&[C::Makes("@ore", 100), C::Sells("@ore", 100)])
        .within(300)
        .gives(&[R::Gain(E::Prestige, 2)]),
        focus(
            "trial_second",
            ECO,
            "After the Bad Year",
            "gear",
            60,
            "The record never came. The pits need another plan.",
        )
        .lost(&["trial_first"])
        .gives(&[R::Gain(E::Income, 3), R::Gain(E::Approval, -1)]),
        mission(
            "trial_third",
            ECO,
            "Free of One Seller",
            "flag_banner",
            "Nobody else should decide about our {crop_name}.",
        )
        .any(&["trial_first", "trial_second"])
        .needs(&[
            C::ReliesBelow(Good::Grain, 101),
            C::Any(&[C::Relies(Good::Oil, 0)]),
        ])
        .within(700)
        .gives(&[R::Gain(E::Prestige, 2)]),
    ],
    spirits: &[],
    letters: &[letter(
        "trial_letter",
        "Dust over {poorest}",
        "The village below the pit asks for a doctor.",
        &[
            ("Send one", &[R::Gain(E::Cash, -5)]),
            ("Wait", &[R::Group(G::Labour, -4)]),
        ],
    )],
};
const VOTES: FocusModule = FocusModule {
    key: "trial_votes",
    slot: FocusSlot::Government,
    name: "Elections",
    focuses: &[
        focus(
            "trial_ballot",
            STA,
            "Clean Lists",
            "scroll",
            60,
            "Every voter of {capital} finds a name on the list.",
        )
        .gives(&[R::Legitimacy(4), R::Party(-5)]),
        focus(
            "trial_count",
            STA,
            "An Honest Count",
            "scroll",
            60,
            "Observers sit at every table.",
        )
        .all(&["trial_ballot"])
        .gives(&[R::Spirit("trial_trust"), R::Party(-5)]),
    ],
    spirits: &[spirit(
        "trial_trust",
        "Trust in the Count",
        "scroll",
        "People believe the result.",
        &[(E::InfluenceGain, 10)],
        End::Rule,
    )],
    letters: &[],
};
const ARMY: FocusModule = FocusModule {
    key: "trial_army",
    slot: FocusSlot::Government,
    name: "Soldiers in power",
    focuses: &[focus(
        "trial_parade",
        STA,
        "Parade in {capital}",
        "flag_banner",
        60,
        "The new rulers show their strength.",
    )
    .gives(&[R::Loyalty(5), R::Unrest(4)])],
    spirits: &[spirit(
        "trial_curfew",
        "Curfew",
        "moon",
        "The streets of {capital} are empty at night.",
        &[(E::Production, -2)],
        End::Years(3),
    )
    .opening()],
    letters: &[],
};
