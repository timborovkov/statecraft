//! What domestic politics puts on the alert bar.
use super::super::alerts::{Alert, AlertTarget};
use super::*;

/// What the politics of the day demand of the player.
pub fn alerts(content: &Content, world: &World) -> Vec<Alert> {
    let me = &world.player;
    let mut found = vec![];
    let Some(p) = world.politics_of(me) else {
        return found;
    };
    let mut add = |icon, color, title: String, text: String| {
        found.push(Alert {
            icon,
            color,
            title,
            text,
            target: AlertTarget::Politics,
        });
    };
    if let Some(s) = world.struggle_of(me) {
        add(
            "swap",
            WARN,
            "Struggle for power".into(),
            format!(
                "{} want the leadership. It is decided in {}.",
                s.claimants.len(),
                span(days_left(world, s.until))
            ),
        );
    }
    if let Some(m) = world
        .cabinet_table()
        .and_then(|t| t.ministers.iter().find(|m| m.acting))
    {
        add(
            "user",
            WARN,
            format!("No minister: {}", m.post.label()),
            "A deputy holds the desk. Choose somebody on the Government page.".into(),
        );
    }
    if let Some(l) = world.leader_of(me).filter(|l| l.illness.is_some()) {
        let text = if p.regime.competitive() {
            "If the worst happens, the party chooses who goes on."
        } else if p.succession >= SETTLED {
            "The succession is settled. If the worst happens, the heir takes over."
        } else {
            "No heir is agreed. If the worst happens, the ruling circle will fight over it."
        };
        add(
            "first_aid",
            WARN,
            format!("{} is seriously ill", l.name),
            text.into(),
        );
    }
    if let Some(u) = &p.upheaval {
        add(
            "fire",
            BAD,
            u.kind.label().into(),
            format!(
                "{} left, {}% chance to survive. Choose how to answer.",
                span(days_left(world, u.deadline)),
                world.upheaval_odds(me)
            ),
        );
    } else if let Some((kind, days)) = world.breaking_point(me) {
        let title = match kind {
            UpheavalKind::Coup => "Officers are plotting",
            UpheavalKind::Revolution => "National crisis",
        };
        let text = if days == 0 {
            "Someone could move against the government any week.".into()
        } else {
            format!("{} left to turn this round.", span(days))
        };
        add("siren", BAD, title.into(), text);
    } else if p.stage >= UnrestStage::Strikes {
        add(
            "hand_fist",
            WARN,
            "Strikes".into(),
            "Work stoppages cost income every month they last.".into(),
        );
    }
    let still = world.standstill(me);
    if still > 0 {
        add(
            "hourglass",
            if still > 6 { BAD } else { WARN },
            "Nothing gets done".into(),
            format!(
                "No focus and no decision for months. It costs {} approval and the patience of \
                 your supporters. Begin a focus or act.",
                world.standstill_mood(me)
            ),
        );
    }
    if let Some(m) = p
        .movements
        .iter()
        .filter(|m| m.radicalism >= 45 && m.next_answer <= world.day)
        .max_by_key(|m| m.support * m.radicalism)
    {
        add(
            "megaphone",
            WARN,
            "A movement is turning radical".into(),
            format!("{}: {}% support.", movement_title(m), m.support),
        );
    }
    if let Some(b) = world.basic_law(me) {
        if let Some(i) = b.interim {
            add(
                "scroll",
                if i.pressure >= 60 { BAD } else { WARN },
                "No elected parliament".into(),
                match i.promised {
                    Some(d) => format!("Elections are promised for {}.", short_date(d)),
                    None => format!("Pressure for a date has reached {}%.", i.pressure),
                },
            );
        }
        if let Some((plan, l)) = (b.overhaul.as_ref()).and_then(|o| Some((o, o.launched?))) {
            add(
                "strategy",
                BAD,
                plan.aim.label().into(),
                format!(
                    "{}% chance today, decided in {}.",
                    world.overhaul_chance(me, plan.aim, l.road),
                    span(days_left(world, l.decided))
                ),
            );
        }
        if let Some(breach) = b.breaches.first() {
            add(
                "warning",
                WARN,
                "A law breaks the constitution".into(),
                format!(
                    "{} contradicts the article on {}.",
                    breach.law.label(),
                    breach.article.label().to_lowercase()
                ),
            );
        }
    }
    if let Some(c) = &p.challenge {
        add(
            "scales",
            WARN,
            c.kind.label().into(),
            format!(
                "{}: {}% to survive, {} left.",
                c.law.label(),
                world.challenge_odds(me),
                span(days_left(world, c.deadline))
            ),
        );
    }
    if let Some(s) = &p.side_bill {
        let left = span(days_left(world, s.next));
        add(
            "users_three",
            WARN,
            if s.passed {
                "A bill waits on your desk"
            } else {
                "A bill from outside"
            }
            .into(),
            format!("{}. {left} left to answer.", s.law.label()),
        );
    }
    if let Some((r, day)) = p
        .rollouts
        .values()
        .filter_map(|r| Some((r, r.until?)))
        .filter(|(_, day)| days_left(world, *day) <= LAW_RENEWAL_DAYS)
        .min_by_key(|(_, day)| *day)
    {
        add(
            "hourglass",
            WARN,
            "A law is running out".into(),
            format!(
                "{} lapses in {} unless you renew it.",
                r.law.label(),
                span(days_left(world, day))
            ),
        );
    }
    found.extend(promises::alerts(content, world));
    let mut add = |icon, color, title: String, text: String| {
        found.push(Alert {
            icon,
            color,
            title,
            text,
            target: AlertTarget::Politics,
        });
    };
    for (icon, title, text) in society::society_alerts(content, world, p) {
        add(icon, WARN, title, text);
    }
    for (icon, color, title, text) in elections::notices(world, p) {
        add(icon, color, title, text);
    }
    if p.legitimacy < 35 {
        add(
            "scales",
            WARN,
            "Weak legitimacy".into(),
            "Few accept this government. Widen it or win a public argument.".into(),
        );
    }
    found
}
