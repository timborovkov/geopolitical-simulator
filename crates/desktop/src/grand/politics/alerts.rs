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
