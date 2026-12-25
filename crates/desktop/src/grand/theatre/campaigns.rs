//! Campaigns against regional states: targets with forecasts, operations, occupations.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Filter {
    Reasons,
    Border,
    Rivals,
    All,
}
const OPEN: &str = "campaign-target";
const SHOWN: usize = 12;

pub(in super::super) fn campaigns(
    ui: &mut Ui,
    content: &Content,
    world: &World,
) -> Option<Outcome> {
    let state = state(world)?;
    let me = &world.player;
    let mut outcome = None;
    for c in state.theatre.campaigns.iter().filter(|c| &c.actor == me) {
        theme::section(ui, "In progress");
        outcome = operation(ui, content, world, c).or(outcome);
    }
    let held: Vec<(&String, &Holding)> = state.theatre.held_by(me).collect();
    if !held.is_empty() {
        theme::section(ui, "Under our rule");
        for (code, holding) in held {
            ui.push_id(code, |ui| {
                outcome = occupation(ui, content, world, code, holding).or(outcome.take());
            });
        }
    }
    theme::section(ui, "Where force could settle it");
    outcome.or(targets(ui, content, world, state))
}
fn targets(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    state: &StrategyState,
) -> Option<Outcome> {
    let me = &world.player;
    let key = egui::Id::new("campaign-filter");
    let mut filter = ui.data(|d| d.get_temp(key)).unwrap_or(Filter::Reasons);
    let before = filter;
    tabs(
        ui,
        &mut filter,
        &[
            (Filter::Reasons, "Best pretext"),
            (Filter::Border, "On our border"),
            (Filter::Rivals, "Held by rivals"),
            (Filter::All, "All"),
        ],
    );
    if filter != before {
        ui.data_mut(|d| d.insert_temp(key, filter));
    }
    let mut list: Vec<(i32, &String)> = state
        .minors
        .iter()
        .filter(|(code, m)| {
            m.sphere.as_ref() != Some(me)
                && world.holder_of(code).is_none()
                && !state.theatre.campaigns.iter().any(|c| &&c.target == code)
                && match filter {
                    Filter::Reasons | Filter::All => true,
                    Filter::Border => by_land(me, code),
                    Filter::Rivals => m.sphere.as_ref().is_some_and(|s| state.opinion(me, s) < 0),
                }
        })
        .map(|(code, _)| (-world.pretext_total(content, me, code), code))
        .collect();
    if filter == Filter::All {
        list.sort_by_key(|(_, code)| name_of(content, code));
    } else {
        list.sort_by_key(|(pretext, code)| (*pretext, !by_land(me, code), *code));
        list.truncate(SHOWN);
    }
    if list.is_empty() {
        empty(ui, "map", "No regional state fits.");
        return None;
    }
    let open: Option<String> = ui.data(|d| d.get_temp(egui::Id::new(OPEN)));
    let mut outcome = None;
    for (pretext, code) in list {
        let chosen = open.as_ref() == Some(code);
        let name = name_of(content, code);
        let (rect, response) = row(ui, 32.0, &name, chosen);
        let p = ui.painter();
        let y = rect.center().y;
        let flag = Rect::from_center_size(Pos2::new(rect.left() + 22.0, y), Vec2::new(24.0, 18.0));
        paint_flag(ui.ctx(), p, flag, code);
        let need = p.text(
            Pos2::new(rect.right() - 10.0, y),
            Align2::RIGHT_CENTER,
            format!("Pretext {}", -pretext),
            bold(13.0),
            if -pretext >= JUSTIFIED_CAMPAIGN {
                GOOD
            } else {
                MUTED
            },
        );
        let patron = state.minors[code]
            .sphere
            .as_ref()
            .map(|s| format!("{name}, sphere of {}", name_of(content, &s.0)));
        line(
            p,
            Pos2::new(rect.left() + 42.0, y),
            Align2::LEFT_CENTER,
            patron.as_deref().unwrap_or(&name),
            bold(14.0),
            PARCHMENT,
            need.left() - rect.left() - 50.0,
        );
        if response.clicked() {
            ui.data_mut(|d| {
                if chosen {
                    d.remove::<String>(egui::Id::new(OPEN));
                } else {
                    d.insert_temp(egui::Id::new(OPEN), code.clone());
                }
            });
            if !chosen {
                outcome = Some(Outcome::FocusMap(code.clone()));
            }
        }
        if chosen {
            outcome = campaign_card(ui, content, world, code).or(outcome);
        }
    }
    outcome
}
/// Forecast and orders for a campaign against one regional state. Usable in any panel.
pub(in super::super) fn campaign_card(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    code: &str,
) -> Option<Outcome> {
    let me = &world.player;
    let forecast = world.campaign_forecast(content, me, code)?;
    let mut outcome = None;
    egui::Frame::new()
        .fill(ROW)
        .stroke(Stroke::new(1.0_f32, LINE))
        .corner_radius(theme::R)
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let (rect, response) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 66.0), Sense::hover());
            let p = ui.painter();
            let color = grade(forecast.odds, 40, 70);
            dial(
                p,
                Pos2::new(rect.left() + 32.0, rect.top() + 34.0),
                27.0,
                forecast.odds,
                color,
            );
            let left = rect.left() + 74.0;
            let room = rect.width() - 78.0;
            line(
                p,
                Pos2::new(left, rect.top() + 14.0),
                Align2::LEFT_CENTER,
                &match forecast.weeks {
                    Some(weeks) => format!("About {weeks} weeks to victory"),
                    None => "We would probably lose".into(),
                },
                display(17.0),
                PARCHMENT,
                room,
            );
            line(
                p,
                Pos2::new(left, rect.top() + 34.0),
                Align2::LEFT_CENTER,
                &format!(
                    "Strength {} against {}",
                    forecast.force, forecast.garrison
                ),
                body(13.5),
                MUTED,
                room,
            );
            line(
                p,
                Pos2::new(left, rect.top() + 52.0),
                Align2::LEFT_CENTER,
                &format!(
                    "Then: {} army strength on garrison, resistance {}%",
                    forecast.garrisons[1], forecast.resistance[1]
                ),
                body(13.5),
                MUTED,
                room,
            );
            response.on_hover_ui(|ui| {
                breakdown(
                    ui,
                    "Chance in a given week",
                    (format!("{}%", forecast.odds), color),
                    &reason_lines(&forecast.reasons, "%"),
                );
                note(
                    ui,
                    format!(
                        "Resistance with a light, standard or heavy garrison: {}, {} or {}%.",
                        forecast.resistance[0], forecast.resistance[1], forecast.resistance[2]
                    ),
                );
            });
            let total: i32 = forecast.pretext.iter().map(|(_, v)| v).sum();
            theme::meter(
                ui,
                total as f32 / JUSTIFIED_CAMPAIGN as f32,
                if forecast.justified { GOOD } else { WARN },
                &format!("Pretext {total} of {JUSTIFIED_CAMPAIGN}"),
            )
            .on_hover_ui(|ui| {
                breakdown(
                    ui,
                    "Reasons to intervene",
                    (total.to_string(), PARCHMENT),
                    &reason_lines(&forecast.pretext, ""),
                );
                note(
                    ui,
                    "Without enough of a reason, the influence price doubles and the world turns on you.",
                );
            });
            let columns = action_columns(ui);
            ui.columns(columns, |cells| {
                outcome = order_button(
                    &mut cells[0],
                    content,
                    world,
                    act(TheatreOrder::BuildCase {
                        target: code.into(),
                    }),
                    "Prepare the case",
                    "scroll",
                );
                outcome = confirm_order_button(
                    &mut cells[columns - 1],
                    content,
                    world,
                    act(TheatreOrder::Invade {
                        target: code.into(),
                    }),
                    "Invade",
                    "sword",
                    &format!("This starts a war in {}.", name_of(content, code)),
                )
                .or(outcome.take());
            });
        });
    outcome
}
fn operation(ui: &mut Ui, content: &Content, world: &World, c: &Campaign) -> Option<Outcome> {
    let mut outcome = None;
    theme::card(ui, |ui| {
        ui.horizontal(|ui| {
            theme::flag(ui, &c.target, 20.0);
            ui.label(
                RichText::new(format!("Campaign in {}", name_of(content, &c.target)))
                    .font(display(18.0))
                    .color(PARCHMENT),
            );
        });
        theme::meter(
            ui,
            (c.progress + 40) as f32 / 140.0,
            grade(c.progress, 0, 30),
            &format!(
                "{}% · {} last week",
                c.progress,
                theme::signed(i64::from(c.last))
            ),
        )
        .on_hover_ui(|ui| {
            breakdown(
                ui,
                "Last week",
                (
                    theme::signed(i64::from(c.last)),
                    sign_color(i64::from(c.last)),
                ),
                &reason_lines(&c.reasons, "%"),
            );
            note(ui, "Victory at 100. At −40 the campaign collapses.");
        });
        note(
            ui,
            format!(
                "Week {} · {} casualties",
                (world.day.units() - c.started.units()) / 7 + 1,
                c.losses
            ),
        );
        let options = CampaignPace::ALL
            .iter()
            .map(|pace| {
                let icon = match pace {
                    CampaignPace::Cautious => "shield",
                    CampaignPace::Steady => "flag",
                    CampaignPace::Storm => "lightning",
                };
                (
                    act(TheatreOrder::SetCampaignPace {
                        campaign: c.id,
                        pace: *pace,
                    }),
                    pace.label(),
                    icon,
                    c.pace == *pace,
                )
            })
            .collect();
        outcome = order_choice(ui, content, world, options);
        outcome = confirm_order_button(
            ui,
            content,
            world,
            act(TheatreOrder::Withdraw { campaign: c.id }),
            "Withdraw",
            "exit",
            "Everything gained there is lost.",
        )
        .or(outcome.take());
    });
    outcome
}
fn occupation(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    code: &str,
    h: &Holding,
) -> Option<Outcome> {
    let mut outcome = None;
    let state = || code.to_string();
    theme::card(ui, |ui| {
        ui.horizontal(|ui| {
            theme::flag(ui, code, 20.0);
            ui.label(
                RichText::new(name_of(content, code))
                    .font(display(18.0))
                    .color(PARCHMENT),
            );
            let (text, color) = if h.annexed {
                ("Annexed", BRASS_BRIGHT)
            } else {
                ("Occupied", WARN)
            };
            chip(ui, "flag", text, color);
        });
        let (target, parts) = world.resistance_target(content, code);
        ui.columns(2, |cells| {
            gauge(
                &mut cells[0],
                "fist",
                "Resistance",
                h.resistance,
                grade(100 - h.resistance, 40, 65),
            )
            .on_hover_ui(|ui| {
                breakdown(
                    ui,
                    "Resistance is heading for",
                    (format!("{target}%"), grade(100 - target, 40, 65)),
                    &reason_lines(&parts, ""),
                );
                note(ui, "It attacks garrisons, and above 80 it may win.");
            });
            if !h.annexed {
                gauge(
                    &mut cells[1],
                    "arrows_merge",
                    "Integration",
                    h.integration,
                    INFO,
                )
                .on_hover_text("At 100 the state can be annexed.");
            }
        });
        let options = Garrison::ALL
            .iter()
            .map(|level| {
                let icon = match level {
                    Garrison::Light => "user",
                    Garrison::Standard => "users",
                    Garrison::Heavy => "castle_turret",
                };
                (
                    act(TheatreOrder::SetGarrison {
                        state: state(),
                        level: *level,
                    }),
                    level.label(),
                    icon,
                    h.garrison == *level,
                )
            })
            .collect();
        outcome = order_choice(ui, content, world, options);
        let release = (
            TheatreOrder::Release { state: state() },
            "Set it free",
            "dove",
        );
        let choices = if h.annexed {
            vec![release]
        } else {
            vec![
                (
                    TheatreOrder::Integrate {
                        state: state(),
                        on: !h.integrating,
                    },
                    if h.integrating {
                        "Pause integration"
                    } else {
                        "Integrate"
                    },
                    "arrows_merge",
                ),
                (
                    TheatreOrder::MakeProtectorate { state: state() },
                    "Protectorate",
                    "shield_star",
                ),
                (TheatreOrder::Annex { state: state() }, "Annex", "seal"),
                release,
            ]
        };
        let columns = action_columns(ui);
        grid(ui, &choices, columns, |ui, (order, label, icon)| {
            let action = act(order.clone());
            let pressed = match order {
                TheatreOrder::Annex { .. } => confirm_order_button(
                    ui,
                    content,
                    world,
                    action,
                    label,
                    icon,
                    "The whole world will object.",
                ),
                TheatreOrder::Release { .. } => confirm_order_button(
                    ui,
                    content,
                    world,
                    action,
                    label,
                    icon,
                    "Your garrison leaves for good.",
                ),
                _ => order_button(ui, content, world, action, label, icon),
            };
            outcome = pressed.or(outcome.take());
        });
    });
    ui.add_space(4.0);
    outcome
}
