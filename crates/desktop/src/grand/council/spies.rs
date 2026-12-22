//! Intelligence: counter-intelligence, networks abroad and operations.
use super::*;

#[derive(Default)]
pub struct Spies {
    target: Option<CountryId>,
}
fn operation_icon(kind: OperationKind) -> &'static str {
    match kind {
        OperationKind::StealTechnology => "cpu",
        OperationKind::InfluencePolitics => "chats",
        OperationKind::Sabotage => "bomb",
        OperationKind::LeakScandal => "newspaper",
        OperationKind::SupportMovement => "fist",
        OperationKind::UncoverNetworks => "fingerprint",
    }
}
impl Spies {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
    ) -> Option<Outcome> {
        let me = &world.player;
        let s = &state.statecraft;
        caption(ui, "Counter-intelligence at home");
        let watch = world.counter_intelligence(me);
        let mut outcome = order_choice(
            ui,
            content,
            world,
            [
                ("None", "eye"),
                ("Light", "ear"),
                ("Alert", "shield"),
                ("Severe", "fingerprint"),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (label, name))| {
                let level = i as i32;
                (
                    craft(StatecraftOrder::SetCounterIntelligence { level }),
                    label,
                    name,
                    level == watch,
                )
            })
            .collect(),
        );
        let mine: Vec<&SpyNetwork> = s.networks.iter().filter(|n| &n.owner == me).collect();
        theme::section(ui, &format!("Networks {}/{MAX_NETWORKS}", mine.len()));
        if mine.is_empty() {
            empty(
                ui,
                "detective",
                "No agents abroad. A network shows you what a rival cabinet really thinks.",
            );
        }
        for n in &mine {
            theme::card(ui, |ui| {
                outcome = network(ui, content, world, s, n).or(outcome.take());
            });
        }
        if mine.len() < MAX_NETWORKS {
            theme::section(ui, "Recruit agents");
            let options: Vec<CountryId> = state
                .nations
                .keys()
                .filter(|c| *c != me && !mine.iter().any(|n| &n.target == *c))
                .cloned()
                .collect();
            flag_picker(ui, content, &options, &mut self.target, |c| {
                let growth: i32 = world.network_growth(me, c).iter().map(|p| p.1).sum();
                vec![format!(
                    "A network here grows about {} a month.",
                    growth.max(1)
                )]
            });
            if let Some(target) = self.target.clone() {
                outcome = prime_order_button(
                    ui,
                    content,
                    world,
                    craft(StatecraftOrder::BuildNetwork {
                        target: target.clone(),
                    }),
                    &format!("Build a network in {}", name_of(content, &target.0)),
                    "detective",
                )
                .or(outcome);
            }
        }
        outcome
    }
}
fn network(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    s: &StatecraftState,
    n: &SpyNetwork,
) -> Option<Outcome> {
    let me = &world.player;
    let name = name_of(content, &n.target.0);
    ui.horizontal(|ui| {
        theme::flag(ui, &n.target.0, 20.0);
        ui.label(RichText::new(&name).font(display(17.0)).color(PARCHMENT));
        if n.strength >= INSIGHT_AT {
            ui.label(icon_text("eye", 16.0, INFO))
                .on_hover_text("You can read this cabinet's private position in a crisis.");
        }
    });
    let growth = world.network_growth(me, &n.target);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0), Sense::hover());
    paint_meter(
        ui.painter(),
        rect,
        n.strength as f32 / 100.0,
        INFO,
        &format!("Strength {}", n.strength),
    );
    let x = rect.left() + rect.width() * INSIGHT_AT as f32 / 100.0;
    ui.painter().vline(
        x,
        rect.y_range().expand(1.0),
        Stroke::new(1.5_f32, BRASS_BRIGHT),
    );
    response.on_hover_ui(|ui| {
        let lines: Vec<_> = growth
            .iter()
            .map(|(l, v)| {
                (
                    l.clone(),
                    theme::signed(i64::from(*v)),
                    sign_color(i64::from(*v)),
                )
            })
            .collect();
        let total: i32 = growth.iter().map(|g| g.1).sum();
        breakdown(
            ui,
            "Growth each month",
            (theme::signed(i64::from(total.max(1))), BRASS_BRIGHT),
            &lines,
        );
        note(
            ui,
            format!("At {INSIGHT_AT} you can read their cabinet's private position."),
        );
    });
    if let Some(o) = s
        .operations
        .iter()
        .find(|o| &o.owner == me && o.target == n.target)
    {
        let total = o.ready.units().saturating_sub(o.started.units()).max(1);
        let left = days_left(world, o.ready);
        theme::meter(
            ui,
            1.0 - left as f32 / total as f32,
            BRASS,
            &format!("{}: {}", o.kind.label(), span(left)),
        )
        .on_hover_text(format!(
            "{}% chance of success, {}% chance of being caught.",
            o.chance, o.exposure
        ));
        return None;
    }
    let mut outcome = None;
    grid(
        ui,
        OperationKind::ALL,
        action_columns(ui),
        |ui, operation| {
            outcome = order_button(
                ui,
                content,
                world,
                craft(StatecraftOrder::RunOperation {
                    target: n.target.clone(),
                    operation: *operation,
                }),
                operation.label(),
                operation_icon(*operation),
            )
            .or(outcome.take());
        },
    );
    confirm_order_button(
        ui,
        content,
        world,
        craft(StatecraftOrder::CloseNetwork {
            target: n.target.clone(),
        }),
        "Close the network",
        "exit",
        "Years of patient work are lost.",
    )
    .or(outcome)
}
