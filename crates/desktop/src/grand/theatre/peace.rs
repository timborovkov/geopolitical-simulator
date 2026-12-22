//! The peace table: pick terms for each side and see how the enemy judges them.
use super::*;

type Draft = (Vec<Demand>, Vec<Demand>);

fn demand_icon(demand: &Demand) -> &'static str {
    match demand {
        Demand::Goal(WarGoal::Humiliate) => "star",
        Demand::Goal(WarGoal::Reparations) => "coins",
        Demand::Goal(WarGoal::Disarm) => "prohibit",
        Demand::Goal(WarGoal::Client) => "crown",
        Demand::Withdraw { .. } => "exit",
        Demand::Realign => "swap",
        Demand::ReleaseClient { .. } => "key",
        Demand::RecogniseOccupation { .. } => "seal",
        Demand::Cede { .. } => "flag",
    }
}
/// Offers received, and the table on which the player lays out terms.
pub(in super::super) fn table(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    war: &War,
) -> Option<Outcome> {
    let state = state(world)?;
    let mut outcome = None;
    for offer in state.theatre.offers.iter().filter(|o| o.war == war.id) {
        outcome = received(ui, content, world, offer).or(outcome);
    }
    if !war.leads(&world.player) {
        note(ui, "The leading powers will negotiate for you.");
        return outcome;
    }
    let me = &world.player;
    let other = if &war.attacker == me {
        &war.defender
    } else {
        &war.attacker
    };
    let key = egui::Id::new(("peace-draft", war.id));
    let mut draft: Draft = ui.data(|d| d.get_temp(key)).unwrap_or_default();
    // Terms that events have made impossible leave the table by themselves.
    draft
        .0
        .retain(|d| world.possible_peace_demands(content, me, other).contains(d));
    draft
        .1
        .retain(|d| world.possible_peace_demands(content, other, me).contains(d));
    let before = draft.clone();
    ui.columns(2, |cells| {
        side(
            &mut cells[0],
            content,
            world,
            "We ask",
            (me, other),
            &mut draft.0,
        );
        side(
            &mut cells[1],
            content,
            world,
            "We give",
            (other, me),
            &mut draft.1,
        );
    });
    if draft != before {
        ui.data_mut(|d| d.insert_temp(key, draft.clone()));
    }
    let answer = world.settlement_acceptance(content, war, me, &draft.0, &draft.1);
    let score = answer.score();
    let color = if answer.accepted() { GOOD } else { BAD };
    let them = name_of(content, &other.0);
    theme::meter(
        ui,
        (score + 100) as f32 / 200.0,
        color,
        &if answer.accepted() {
            format!("{them} would sign ({})", theme::signed(i64::from(score)))
        } else {
            format!("{them} would refuse ({})", theme::signed(i64::from(score)))
        },
    )
    .on_hover_ui(|ui| acceptance_ui(ui, &answer));
    prime_order_button(
        ui,
        content,
        world,
        act(TheatreOrder::OfferSettlement {
            war: war.id,
            demands: draft.0,
            concessions: draft.1,
        }),
        "Send these terms",
        "signature",
    )
    .or(outcome)
}
fn side(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    title: &str,
    (taker, giver): (&CountryId, &CountryId),
    chosen: &mut Vec<Demand>,
) {
    ui.label(RichText::new(title).font(display(16.0)).color(BRASS_BRIGHT));
    for (i, demand) in chosen.clone().iter().enumerate() {
        if term(ui, content, world, demand, true).clicked() {
            chosen.remove(i);
            return;
        }
    }
    if chosen.is_empty() {
        note(ui, "Nothing yet.");
    }
    let key = egui::Id::new(("peace-more", title));
    let mut open = ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(true);
    let label = if open { "Hide choices" } else { "Add a term" };
    if ui
        .add(
            egui::Label::new(RichText::new(label).font(body(13.0)).color(INFO))
                .sense(Sense::click()),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        open = !open;
        ui.data_mut(|d| d.insert_temp(key, open));
    }
    if !open || chosen.len() >= MAX_TERMS {
        return;
    }
    let choices = world.possible_peace_demands(content, taker, giver);
    egui::ScrollArea::vertical()
        .id_salt(key)
        .max_height(190.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for demand in choices.iter().filter(|d| !chosen.contains(d)) {
                if term(ui, content, world, demand, false).clicked() {
                    // Only one war goal fits in a treaty.
                    if matches!(demand, Demand::Goal(_)) {
                        chosen.retain(|d| !matches!(d, Demand::Goal(_)));
                    }
                    chosen.push(demand.clone());
                    break;
                }
            }
        });
}
fn term(ui: &mut Ui, content: &Content, world: &World, demand: &Demand, on: bool) -> Response {
    let name = world.demand_name(content, demand);
    let (rect, response) = row(ui, 28.0, &name, on);
    let p = ui.painter();
    let y = rect.center().y;
    let color = if on { BRASS_BRIGHT } else { MUTED };
    glyph(
        p,
        Pos2::new(rect.left() + 15.0, y),
        demand_icon(demand),
        15.0,
        color,
    );
    let price = p.text(
        Pos2::new(rect.right() - 8.0, y),
        Align2::RIGHT_CENTER,
        world.demand_price(content, demand),
        bold(13.0),
        color,
    );
    line(
        p,
        Pos2::new(rect.left() + 28.0, y),
        Align2::LEFT_CENTER,
        &name,
        body(13.5),
        PARCHMENT,
        price.left() - rect.left() - 34.0,
    );
    response.on_hover_ui(|ui| {
        ui.set_max_width(280.0);
        ui.label(RichText::new(&name).font(display(16.0)).color(BRASS_BRIGHT));
        note(ui, world.demand_text(content, demand));
        note(
            ui,
            format!(
                "Weighs {} on the scales. {}",
                world.demand_price(content, demand),
                if on {
                    "Press to take it off."
                } else {
                    "Press to add it."
                }
            ),
        );
    })
}
fn received(ui: &mut Ui, content: &Content, world: &World, offer: &Settlement) -> Option<Outcome> {
    let mut outcome = None;
    theme::card(ui, |ui| {
        ui.horizontal(|ui| {
            theme::flag(ui, &offer.from.0, 20.0);
            ui.label(
                RichText::new(format!("{} offers", name_of(content, &offer.from.0)))
                    .font(display(17.0))
                    .color(PARCHMENT),
            );
        });
        note(
            ui,
            format!("{} left to answer.", span(days_left(world, offer.expires))),
        );
        outcome = settlement_terms(ui, content, world, offer);
    });
    ui.add_space(4.0);
    outcome
}
/// Peace terms on the table and the two answers to them.
pub(in crate::grand) fn settlement_terms(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    offer: &Settlement,
) -> Option<Outcome> {
    let mut outcome = None;
    for (list, label, color) in [
        (&offer.concessions, "You gain", GOOD),
        (&offer.demands, "You give up", BAD),
    ] {
        if list.is_empty() {
            continue;
        }
        ui.label(RichText::new(label).font(bold(13.5)).color(color));
        for demand in list {
            ui.horizontal(|ui| {
                ui.label(icon_text(demand_icon(demand), 18.0, color));
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(
                        RichText::new(world.demand_name(content, demand))
                            .font(bold(15.0))
                            .color(PARCHMENT),
                    );
                    let text = world.demand_text(content, demand);
                    let mut letters = text.chars();
                    let first = letters.next().map(|c| c.to_uppercase().to_string());
                    note(ui, first.unwrap_or_default() + letters.as_str());
                });
            });
        }
    }
    if offer.demands.is_empty() && offer.concessions.is_empty() {
        note(ui, "Peace with no gains on either side.");
    }
    ui.columns(2, |cells| {
        let answer = |accept| {
            act(TheatreOrder::AnswerSettlement {
                offer: offer.id,
                accept,
            })
        };
        outcome = prime_order_button(
            &mut cells[0],
            content,
            world,
            answer(true),
            "Sign",
            "signature",
        );
        outcome = order_button(
            &mut cells[1],
            content,
            world,
            answer(false),
            "Refuse",
            "close",
        )
        .or(outcome.take());
    });
    outcome
}
