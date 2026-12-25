//! Share and house prices on the page of the central bank: how far they have run, why,
//! how likely a crash is, and the rules that hold them back.
use super::*;

const ABOUT: &str = "Prices that rise much faster than incomes can collapse. \
     The central bank warns from 45, and a crash is possible from 60. A crash costs income \
     for two years and reaches trading partners.";

fn heat_color(heat: i32) -> Color32 {
    theme::grade(-heat, -BUBBLE_DANGER, -299)
}
pub(super) fn show(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let me = &world.player;
    let r = world.price_bubbles(me);
    let mut outcome = None;
    theme::section(ui, "Share and house prices");
    note(ui, ABOUT);
    for kind in BubbleKind::ALL {
        let b = r.of(*kind);
        let parts = world.bubble_parts(me, *kind);
        theme::card(ui, |ui| {
            fact(ui, kind.label(), bubble_word(b.heat), heat_color(b.heat));
            theme::meter(
                ui,
                b.heat as f32 / 1000.0,
                heat_color(b.heat),
                &format!("Overheating {} of 100", b.heat / 10),
            );
            let risk = world.bubble_risk(me, *kind);
            if risk > 0 {
                fact(ui, "Risk of a crash each month", &format!("{risk}%"), BAD);
            }
            if let Some(day) = b.burst {
                fact(ui, "Last crash", &short_date(day), PARCHMENT);
            }
            let change: i32 = parts.iter().map(|p| p.1).sum();
            fact(
                ui,
                "Pressure each month",
                &heat_text(change),
                if change > 0 { BAD } else { GOOD },
            );
            reasons(ui, &parts, heat_text, true);
        });
    }
    theme::section(ui, "Supervision of banks");
    let rules = |level, levy| finance(FinanceOrder::Supervise { level, levy });
    outcome = order_choice(
        ui,
        content,
        world,
        [
            (BankSupervision::Light, "Light", "eye"),
            (BankSupervision::Ordinary, "Ordinary", "scales"),
            (BankSupervision::Strict, "Strict", "shield"),
        ]
        .into_iter()
        .map(|(level, label, icon)| (rules(level, r.levy), label, icon, level == r.supervision))
        .collect(),
    )
    .or(outcome);
    order_button(
        ui,
        content,
        world,
        rules(r.supervision, !r.levy),
        if r.levy {
            "End the levy on share and property deals"
        } else {
            "Levy a tax on share and property deals"
        },
        "coins",
    )
    .or(outcome)
}
pub(super) fn alerts(world: &World) -> Vec<Alert> {
    let me = &world.player;
    let r = world.price_bubbles(me);
    BubbleKind::ALL
        .iter()
        .filter(|kind| r.of(**kind).warned)
        .map(|kind| {
            let heat = r.of(*kind).heat;
            let risk = world.bubble_risk(me, *kind);
            Alert {
                icon: "chart",
                color: heat_color(heat),
                title: format!("{}: {}", kind.label(), bubble_word(heat).to_lowercase()),
                text: format!(
                    "Overheating stands at {} of 100. {} Dearer credit, stricter supervision of banks or a levy slows the rise.",
                    heat / 10,
                    if risk > 0 {
                        format!("The risk of a crash is {risk}% each month.")
                    } else {
                        "A crash is possible from 60.".to_owned()
                    }
                ),
                target: AlertTarget::Finance,
            }
        })
        .collect()
}
