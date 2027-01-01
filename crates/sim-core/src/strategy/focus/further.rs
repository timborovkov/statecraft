//! Missions that a country has fulfilled before they begin. The same mission asks for legitimacy
//! of fifty in a shaken state and in a calm one, and where the calm one is there already, it
//! would be a present. There the first figure that can rise starts from where the country is.
use super::*;

/// The same condition with another figure, and how a text says it. None for what has no figure
/// that a government could push further.
pub(super) fn further(c: &FocusCondition, n: i64) -> Option<(FocusCondition, String)> {
    use FocusCondition as C;
    Some(match *c {
        C::Prestige(_) => (C::Prestige(n), format!("prestige of {n}")),
        C::TradePartners(_) => (C::TradePartners(n), format!("{n} trade agreements")),
        C::Legitimacy(_) => (C::Legitimacy(n), format!("legitimacy of {n}")),
        C::Approval(_) => (C::Approval(n), format!("approval of {n}")),
        C::UnrestBelow(_) => (C::UnrestBelow(n), format!("unrest below {n}")),
        C::Friend(who, _) => (C::Friend(who, n), format!("relations of {n}")),
        _ => return None,
    })
}
/// What a country that stands at `now` can be asked for.
fn beyond(c: &FocusCondition, now: i64) -> Option<i64> {
    use FocusCondition as C;
    let goal = match c {
        C::Prestige(_) => now + 5,
        C::TradePartners(_) => now + 1,
        // Few governments stay well liked; the higher, the harder.
        C::Legitimacy(_) | C::Approval(_) if now < 60 => now + 5,
        C::Legitimacy(_) | C::Approval(_) if now < 85 => now + 2,
        C::Friend(..) if now < 80 => now + 10,
        // A goal below ten would leave no room for a bad month.
        C::UnrestBelow(_) if now >= 12 => now - (now / 6),
        _ => return None,
    };
    Some(goal)
}
/// A mission as this country has it.
pub(super) fn pushed(mut f: NationalFocus, n: i64) -> NationalFocus {
    let mut needs = f.needs.to_vec();
    let first = needs.iter_mut().find_map(|c| {
        let (new, said) = further(c, n)?;
        *c = new;
        Some(said)
    });
    if let Some(said) = first {
        f.needs = Vec::leak(needs);
        f.text = String::leak(format!(
            "{} This much is reached already: here it takes {said}.",
            f.text
        ));
    }
    f
}
impl World {
    /// The figure for a mission whose conditions all hold today.
    pub(super) fn focus_beyond(
        &self,
        content: &Content,
        id: &CountryId,
        needs: &[FocusCondition],
    ) -> Option<i64> {
        let checks: Vec<_> = (needs.iter())
            .map(|c| self.focus_check(content, id, c))
            .collect();
        if needs.is_empty() || checks.iter().any(|c| !c.met) {
            return None;
        }
        // `pushed` changes the first condition that `further` knows, so only that one counts.
        let at = needs.iter().position(|c| further(c, 0).is_some())?;
        beyond(&needs[at], checks[at].progress?.0)
    }
}
