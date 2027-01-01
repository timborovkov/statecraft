//! The words of every ambition. They fit any country: a word in braces stands for what the
//! ambition is about there, as [`AmbitionSubject`] has it.
use super::Ambition::{self, *};

const LINES: [(Ambition, &str); 21] = [
    (
        Peace,
        "End the fighting, at home and abroad, and keep the peace",
    ),
    (
        Embargo,
        "Keep the shops full and the country calm while sanctions from {partners} last",
    ),
    (
        Reunion,
        "Two governments claim one nation. Turn the border with {partners} from a front line into an open door",
    ),
    (
        Union,
        "Many people in {places} want to govern themselves. Give them reasons to stay",
    ),
    (
        Poverty,
        "Most families live on very little. Double what the country produces, and feed everybody on the way",
    ),
    (
        OneExport,
        "The country lives on {good}. Build other industries before the price falls",
    ),
    (
        Regime,
        "Govern without free elections, and keep people, officers and officials behind the system",
    ),
    (
        Opening,
        "Lead the country to free elections, without a coup or a collapse on the way",
    ),
    (
        Dispute,
        "The {dispute} dispute with {partners} has gone on for too long. Settle it at the table, not on the battlefield",
    ),
    (
        OldIndustry,
        "Mines and mills have closed. Bring work back to {places}",
    ),
    (
        Survival,
        "Too small to be feared. Stay free through friends, trade and treaties, first of all with {partners}",
    ),
    (
        Bridge,
        "Stay close to both {partners}, even when they pull apart",
    ),
    (
        Membership,
        "Become a full member of the {organisation}, and be ready for it",
    ),
    (
        CatchUp,
        "Neither poor nor rich. Build what it takes to live like the richest countries",
    ),
    (
        Debt,
        "Free the budget from its creditors, without breaking the people who pay for it",
    ),
    (
        Supply,
        "The country cannot feed or power itself. Close the gap at home, and never run short",
    ),
    (
        Regions,
        "{places} fell behind the rest. Bring roads, work and trust there",
    ),
    (
        Ageing,
        "Fewer workers must pay for more pensions every year. Make the promise last",
    ),
    (Prosperity, "Raise a well-fed, solvent and contented nation"),
    (Concert, "Win allies, treaties and influence abroad"),
    (Hegemony, "Become the leading economic and military power"),
];
/// What an ambition means, with gaps for the names of the country that has it.
pub(super) fn line(ambition: Ambition) -> &'static str {
    (LINES.iter())
        .find(|(a, _)| *a == ambition)
        .map_or("", |(_, text)| text)
}
