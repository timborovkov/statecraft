//! First situations written for one country, because no other was in the same position.
use super::super::prelude::*;
use super::super::*;
use super::Opening;

pub(super) static OPENINGS: &[Opening] = &[Opening {
    chain: "gbr_winter",
    goals: &["gbr_hospitals"],
    ahead: "The bill for the winter reaches your desk in a few weeks.",
}];

pub(super) static CHAINS: &[Chain] = &[
    // ---- United Kingdom ----------------------------------------------------------
    chain("gbr_winter", "A Winter of Flu", Nation("GBR"), &[], &[
        step("beds", "The Hospitals Are Full", "medic",
            "Flu has spread through every part of the country since early December, and many of the sick are old. Hospitals do few planned operations, to keep beds free for emergencies, and intensive care is under strain. Your government promised to shorten the waiting lists by 100,000 patients. The health secretary asks where the beds should come from.",
            &[
                choose("Pay for more beds and nurses", "Open closed wards at once with money from the reserve. The Treasury and business warn of a habit.")
                    .pay(10, 6).does(&[Now(Approval, 2), Mood(Of::Professionals, 6), Mood(Of::Business, -4)]).mark("gbr_winter_paid").then("bill", 30, 40),
                choose("Rent beds in private hospitals", "Quick and cheaper, but the health unions call it the start of a sale.")
                    .pay(0, 3).does(&[Now(Approval, 1), Mood(Of::Business, 5), Mood(Of::Labour, -7)]).mark("gbr_winter_private").then("bill", 30, 40),
                choose("Put off all planned operations", "It frees beds today and costs nothing. Patients who have waited for months wait longer, and the promise is in danger.")
                    .does(&[Mood(Of::Professionals, 4), Now(Approval, -3), Legit(-2)]).mark("gbr_winter_queue").then("bill", 30, 40),
                choose("Say that the hospitals are coping", "Change nothing and hope that the flu passes soon.")
                    .odds(45, Desk, &[], &[Now(Approval, 2)], &[Now(Approval, -5), Legit(-4), Mood(Of::Professionals, -6)]).mark("gbr_winter_calm").then("bill", 30, 40),
            ]),
        step("bill", "The Bill for the Winter", "coins",
            "The worst of the flu is over, and the hospitals add up what it cost them. Doctors say that next winter will be the same without lasting money. Britain spends a smaller share of its income on health than most of its neighbours. The Treasury asks who should pay for more.",
            &[
                choose("Raise a tax for the hospitals", "Everyone in work pays a little more, and all of it goes to health.")
                    .pay(10, 0).does(&[For(PublicMood, 2, 900), Mood(Of::Professionals, 6), Votes(-6), Mood(Of::Business, -6)]),
                choose("Take it from other ministries", "No new tax, but schools, roads and offices lose what the hospitals gain.")
                    .does(&[For(PublicMood, 1, 720), Now(Administration, -1), Mood(Of::CivilService, -6)]),
                choose("Demand reform before money", "Hospitals that work faster are paid more. It may shorten the queue or start a quarrel with the doctors.")
                    .odds(45, Desk, &[(Did("gbr_winter_private"), 8, "private hospitals already share the work")], &[Now(Administration, 1), Now(Approval, 3)], &[Mood(Of::Professionals, -8), Mood(Of::Labour, -5), Now(Approval, -2)]),
                choose("Keep to the spending plan", "The budget stays sound, and next winter is a risk.")
                    .does(&[Mood(Of::Business, 5), Mood(Of::Professionals, -6), Now(Approval, -2)]),
            ]).echo(&[
                (Did("gbr_winter_paid"), "The extra wards saved lives, and nobody wants to be the one who closes them again."),
                (Did("gbr_winter_private"), "The rented beds were a help. The unions want to know when the contracts end."),
                (Did("gbr_winter_queue"), "The operations put off in January have made the waiting lists longer, and the newspapers count them."),
                (Did("gbr_winter_calm"), "Few have forgotten that you called it coping."),
            ]),
    ]),
];
