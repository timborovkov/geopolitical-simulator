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
        Demand::CedeProvince { .. } => "map",
        Demand::Tribute => "coins",
        Demand::DemilitarisedZone => "shield",
        Demand::HandsOff { .. } => "prohibit",
        Demand::Prisoners => "users",
        Demand::Recognition => "seal",
        Demand::Spoils { .. } => "handshake",
        Demand::LiftSanctions => "scales",
        Demand::NuclearDisarmament => "radioactive",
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
        return separate(ui, content, world, war).or(outcome);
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
    outcome = ceasefire(ui, content, world, war).or(outcome);
    budget(ui, content, world, war, &draft);
    if ui
        .add(
            egui::Label::new(
                RichText::new("What would they accept?")
                    .font(body(13.5))
                    .color(INFO),
            )
            .sense(Sense::click()),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text("Lay out the best peace they would sign today: gains if you are winning, the smallest price if you are not.")
        .clicked()
    {
        suggest(ui, content, world, war, &mut draft);
    }
    ui.columns(2, |cells| {
        side(
            &mut cells[0],
            content,
            world,
            "We ask",
            war,
            (me, other),
            &mut draft.0,
        );
        side(
            &mut cells[1],
            content,
            world,
            "We give",
            war,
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
    .or_else(|| separate(ui, content, world, war))
}
/// What the war so far is worth, against what is asked for.
fn budget(ui: &mut Ui, content: &Content, world: &World, war: &War, draft: &Draft) {
    let me = &world.player;
    let sum = |taker: &CountryId, list: &[Demand]| -> i32 {
        list.iter()
            .filter(|d| **d != Demand::Prisoners)
            .map(|d| world.term_price(content, war, taker, d))
            .sum()
    };
    let worth = world.peace_budget(content, war, me) + sum(war.opponent(me), &draft.1);
    let asked = sum(me, &draft.0);
    theme::meter(
        ui,
        asked as f32 / worth.max(1) as f32,
        if asked <= worth { GOOD } else { BAD },
        &format!("What the war buys: {asked} of {worth} used"),
    )
    .on_hover_text(
        "Victories, a tired enemy, a long war and anything you give in return raise it.",
    );
}
/// The best peace the enemy would sign now, laid on the table.
fn suggest(ui: &Ui, content: &Content, world: &World, war: &War, draft: &mut Draft) {
    let me = &world.player;
    let asked = world.fitting_demands(content, war, me);
    if !asked.is_empty() {
        *draft = (asked, vec![]);
    } else if let Some(given) = world.lightest_concessions(content, war, me) {
        *draft = (vec![], given);
    }
    ui.ctx().request_repaint();
}
/// Talks that take a single partner out of the war.
fn separate(ui: &mut Ui, content: &Content, world: &World, war: &War) -> Option<Outcome> {
    let me = &world.player;
    let foes = if war.side(me)? {
        &war.defenders
    } else {
        &war.attackers
    };
    let leader = war.opponent(war.leader_of(me));
    let choices: Vec<(CountryId, String)> = if war.leads(me) {
        foes.iter()
            .filter(|f| *f != leader)
            .map(|f| {
                let label = format!("Separate peace: {}", name_of(content, &f.0));
                (f.clone(), label)
            })
            .collect()
    } else {
        vec![(leader.clone(), "Make a separate peace".into())]
    };
    let mut outcome = None;
    for (with, label) in choices {
        let order = TheatreOrder::SeparatePeace { war: war.id, with };
        outcome = order_button(ui, content, world, act(order), &label, "exit").or(outcome);
    }
    outcome
}
/// A halt in the fighting: its date, its violations and what can be done about it.
pub(in super::super) fn ceasefire(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    war: &War,
) -> Option<Outcome> {
    let standing = world.ceasefire(war.id);
    if let Some(c) = standing {
        chip(
            ui,
            "hourglass",
            &format!("Ceasefire until {}", theme::long_date(c.until)),
            GOOD,
        )
        .on_hover_text(format!(
            "The fronts are frozen. After {ARMISTICE_DAYS} days of quiet the war turns into an armistice."
        ));
        let mine = usize::from(war.side(&world.player) != Some(true));
        note(
            ui,
            format!(
                "Violations: ours {}, theirs {}.",
                c.violations[mine],
                c.violations[1 - mine]
            ),
        );
        if let Some((day, text)) = &c.last {
            note(ui, format!("{}: {text}", short_date(*day)));
        }
    }
    if !war.leads(&world.player) {
        return None;
    }
    let mut outcome = order_button(
        ui,
        content,
        world,
        act(TheatreOrder::ProposeCeasefire { war: war.id }),
        if standing.is_some() {
            "Extend the ceasefire"
        } else {
            "Propose a ceasefire"
        },
        "hourglass",
    );
    if standing.is_some() {
        outcome = confirm_order_button(
            ui,
            content,
            world,
            act(TheatreOrder::BreakCeasefire { war: war.id }),
            "Open fire again",
            "fire",
            "You will be the one who broke the ceasefire.",
        )
        .or(outcome);
    }
    outcome
}
pub(in super::super) fn letter_title(content: &Content, offer: &Settlement) -> String {
    let from = name_of(content, &offer.from.0);
    match offer.kind {
        SettlementKind::Peace => format!("{from} sends peace terms"),
        SettlementKind::Separate => format!("{from} offers a separate peace"),
        SettlementKind::Ceasefire => format!("{from} proposes a ceasefire"),
    }
}
fn side(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    title: &str,
    war: &War,
    (taker, giver): (&CountryId, &CountryId),
    chosen: &mut Vec<Demand>,
) {
    ui.label(RichText::new(title).font(display(16.0)).color(BRASS_BRIGHT));
    for (i, demand) in chosen.clone().iter().enumerate() {
        if term(ui, content, world, (war, taker), demand, true).clicked() {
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
    let mut choices = world.possible_peace_demands(content, taker, giver);
    // Land is what a war is about.
    choices.sort_by_key(|d| !matches!(d, Demand::CedeProvince { .. }));
    egui::ScrollArea::vertical()
        .id_salt(key)
        .max_height(190.0)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for demand in choices.iter().filter(|d| !chosen.contains(d)) {
                if term(ui, content, world, (war, taker), demand, false).clicked() {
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
fn term(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    (war, taker): (&War, &CountryId),
    demand: &Demand,
    on: bool,
) -> Response {
    let weight = world.term_price(content, war, taker, demand);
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
        weight,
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
                weight,
                if on {
                    "Press to take it off."
                } else {
                    "Press to add it."
                }
            ),
        );
        for (reason, percent) in world.term_reasons(war, taker, demand) {
            note(
                ui,
                format!("{reason}: {}%", theme::signed(i64::from(percent))),
            );
        }
    })
}
fn received(ui: &mut Ui, content: &Content, world: &World, offer: &Settlement) -> Option<Outcome> {
    let mut outcome = None;
    theme::card(ui, |ui| {
        ui.horizontal(|ui| {
            theme::flag(ui, &offer.from.0, 20.0);
            ui.label(
                RichText::new(letter_title(content, offer))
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
        note(
            ui,
            match offer.kind {
                SettlementKind::Peace => "Peace with no gains on either side.",
                SettlementKind::Separate => {
                    "One government leaves the war. Everybody else fights on."
                }
                SettlementKind::Ceasefire => {
                    "The guns fall silent for a while. Nothing is settled yet."
                }
            },
        );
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
