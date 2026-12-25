//! The military tab: wars as face-offs, forces, formations, stores and campaigns.
use super::theatre::{OURS, THEIRS};
use super::*;

/// Page shown inside the military tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Overview,
    Formations,
    Stores,
    Campaigns,
    Peace,
    Nuclear,
}
fn page_key() -> egui::Id {
    egui::Id::new("military-page")
}
/// Open the tab on a given page the next time it is drawn.
pub fn open_page(ctx: &egui::Context, page: Page) {
    ctx.data_mut(|d| d.insert_temp(page_key(), page));
}
pub fn show(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let (Some(state), Some(_)) = (state(world), rules(content)) else {
        empty(ui, "shield", "This campaign has no grand-strategy layer.");
        return None;
    };
    let me = &world.player;
    let led: Vec<&War> = state.wars_of(me).collect();
    let mut pages = vec![
        (Page::Overview, "Overview"),
        (Page::Formations, "Formations"),
        (Page::Stores, "Stores and doctrine"),
        (Page::Campaigns, "Campaigns"),
        (Page::Nuclear, "Nuclear"),
    ];
    if !led.is_empty() {
        pages.insert(1, (Page::Peace, "Peace table"));
    }
    let saved = ui.data(|d| d.get_temp(page_key()));
    let mut page = saved
        .filter(|p| pages.iter().any(|(q, _)| q == p))
        .unwrap_or(Page::Overview);
    tabs(ui, &mut page, &pages);
    if saved != Some(page) {
        ui.data_mut(|d| d.insert_temp(page_key(), page));
    }
    ui.add_space(4.0);
    match page {
        Page::Overview => overview(ui, content, world),
        Page::Formations => theatre::formations(ui, content, world),
        Page::Stores => theatre::stores(ui, content, world),
        Page::Campaigns => theatre::campaigns(ui, content, world),
        Page::Nuclear => nuclear::page(ui, content, world),
        Page::Peace => {
            let mut outcome = None;
            for war in led {
                theme::section(ui, &war_name(content, war));
                tug_of_war(ui, content, war, me);
                ui.push_id(war.id, |ui| {
                    outcome = theatre::table(ui, content, world, war).or(outcome.take());
                });
            }
            outcome
        }
    }
}
fn overview(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let (Some(state), Some(rules)) = (state(world), rules(content)) else {
        empty(ui, "shield", "This campaign has no grand-strategy layer.");
        return None;
    };
    let me = &world.player;
    let nation = state.nations.get(me)?;
    let mut outcome = None;
    let wars: Vec<_> = state.wars_of(me).collect();
    if !wars.is_empty() {
        theme::section(ui, "Wars");
        for war in &wars {
            outcome = war_card(ui, content, world, war).or(outcome);
            ui.add_space(4.0);
        }
    }
    theme::section(ui, "Forces");
    outcome = forces(ui, content, world, nation).or(outcome);
    if !nation.recruits.is_empty() {
        ui.add_space(2.0);
        for recruit in &nation.recruits {
            let total = recruit
                .ready
                .units()
                .saturating_sub(recruit.started.units())
                .max(1);
            let left = days_left(world, recruit.ready);
            theme::meter(
                ui,
                1.0 - left as f32 / total as f32,
                INFO,
                &format!(
                    "{} +{}: {} left",
                    recruit.branch.label(),
                    recruit.points,
                    span(left)
                ),
            )
            .on_hover_text(format!(
                "Enters service on {}.",
                theme::long_date(recruit.ready)
            ));
        }
    }
    note(
        ui,
        format!(
            "Training queue: {} of {MAX_RECRUITS}.",
            nation.recruits.len()
        ),
    );
    if let Some(day) = nation.disarmed_until.filter(|d| *d > world.day) {
        chip(
            ui,
            "prohibit",
            &format!("Disarmed by treaty until {}", short_date(day)),
            BAD,
        );
    }

    theme::section(ui, "Condition");
    ui.columns(2, |cells| {
        labelled_meter(
            &mut cells[0],
            "Readiness",
            nation.readiness,
            grade(nation.readiness, 35, 60),
            "How much of your strength can fight today.",
        );
        labelled_meter(
            &mut cells[1],
            "War exhaustion",
            nation.exhaustion,
            grade(100 - nation.exhaustion, 40, 70),
            "Public patience spent on fighting. High exhaustion pushes governments to peace.",
        );
    });

    theme::section(ui, "Mobilisation");
    outcome = order_choice(
        ui,
        content,
        world,
        [
            (Mobilisation::Peacetime, "Peacetime", "house"),
            (Mobilisation::Heightened, "Heightened", "bell"),
            (Mobilisation::Mobilised, "Mobilised", "flag"),
        ]
        .into_iter()
        .map(|(level, label, name)| {
            (
                StrategyAction::Mobilise { level },
                label,
                name,
                nation.mobilisation == level,
            )
        })
        .collect(),
    )
    .or(outcome);

    theme::section(ui, "Stance");
    outcome = order_choice(
        ui,
        content,
        world,
        [
            (Stance::Defensive, "Hold the line", "shield"),
            (Stance::Balanced, "Balanced", "scales"),
            (Stance::Offensive, "All-out attack", "sword"),
        ]
        .into_iter()
        .map(|(stance, label, name)| {
            (
                StrategyAction::SetStance { stance },
                label,
                name,
                nation.stance == stance,
            )
        })
        .collect(),
    )
    .or(outcome);

    theme::section(ui, "Neighbours and rivals");
    outcome = neighbours(ui, content, world, state, rules).or(outcome);

    if wars.is_empty() {
        theme::section(ui, "Wars");
        empty(ui, "dove", "Your country is at peace.");
    }
    if !state.concluded.is_empty() {
        theme::section(ui, "Concluded wars");
        for war in state.concluded.iter().rev().take(6) {
            concluded(ui, content, world, war);
        }
    }
    outcome
}
fn labelled_meter(ui: &mut Ui, label: &str, value: i32, color: Color32, tip: &str) {
    ui.label(RichText::new(label).font(bold(13.5)).color(MUTED));
    theme::meter(ui, value as f32 / 100.0, color, &format!("{value}%")).on_hover_text(tip);
}
fn forces(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    nation: &sim_core::Nation,
) -> Option<Outcome> {
    let mut outcome = None;
    let queue = |branch: Branch| {
        nation
            .recruits
            .iter()
            .filter(|r| r.branch == branch)
            .map(|r| r.points)
            .sum::<i32>()
    };
    let named = |branch: Branch| match queue(branch) {
        0 => branch.label().to_owned(),
        coming => format!("{} +{coming}", branch.label()),
    };
    let tip = |branch: Branch| match branch {
        Branch::Army => "Ground strength. Decides wars across a land border.",
        Branch::Navy => "Sea strength. Carries wars to distant shores.",
        Branch::Air => "Air strength. Helps everywhere.",
    };
    // Narrow docks trade the three cards for rows that keep every cost visible.
    if ui.available_width() < 500.0 {
        for branch in Branch::ALL {
            ui.columns(2, |cells| {
                let (rect, response) = cells[0].allocate_exact_size(
                    Vec2::new(cells[0].available_width(), 34.0),
                    Sense::hover(),
                );
                let p = cells[0].painter();
                p.rect_filled(rect, 1.0, ROW);
                let y = rect.center().y;
                glyph(
                    p,
                    Pos2::new(rect.left() + 20.0, y),
                    branch_icon(*branch),
                    20.0,
                    BRASS,
                );
                let force = p.text(
                    Pos2::new(rect.right() - 10.0, y),
                    Align2::RIGHT_CENTER,
                    nation.force(*branch),
                    display(21.0),
                    PARCHMENT,
                );
                line(
                    p,
                    Pos2::new(rect.left() + 40.0, y),
                    Align2::LEFT_CENTER,
                    &named(*branch),
                    bold(14.0),
                    if queue(*branch) > 0 { INFO } else { MUTED },
                    force.left() - rect.left() - 48.0,
                );
                response.on_hover_text(tip(*branch));
                outcome = order_button(
                    &mut cells[1],
                    content,
                    world,
                    StrategyAction::Recruit { branch: *branch },
                    "Train",
                    "plus",
                )
                .or(outcome.take());
            });
        }
        return outcome;
    }
    ui.columns(3, |cells| {
        for (branch, ui) in Branch::ALL.iter().zip(cells) {
            let (rect, response) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 48.0), Sense::hover());
            let p = ui.painter();
            theme::tile(p, rect, 0.0);
            let mut sign = rect.shrink(1.0);
            sign.set_width(42.0);
            crate::material::well(p, sign);
            glyph(p, sign.center(), branch_icon(*branch), 21.0, BRASS);
            let left = sign.right() + 10.0;
            p.text(
                Pos2::new(left, rect.top() + 16.0),
                Align2::LEFT_CENTER,
                nation.force(*branch),
                bold(20.0),
                PARCHMENT,
            );
            line(
                p,
                Pos2::new(left, rect.bottom() - 13.0),
                Align2::LEFT_CENTER,
                &named(*branch),
                body(12.5),
                if queue(*branch) > 0 { INFO } else { MUTED },
                rect.right() - left - 6.0,
            );
            response.on_hover_text(tip(*branch));
            outcome = order_button(
                ui,
                content,
                world,
                StrategyAction::Recruit { branch: *branch },
                "Train",
                "plus",
            )
            .or(outcome.take());
        }
    });
    outcome
}
/// Flags of both coalitions over a war-score bar seen from `viewer`'s side.
pub(crate) fn tug_of_war(ui: &mut Ui, content: &Content, war: &War, viewer: &CountryId) {
    let mirrored = war.side(viewer) == Some(false);
    let (left_side, right_side, score) = if mirrored {
        (&war.defenders, &war.attackers, -war.score)
    } else {
        (&war.attackers, &war.defenders, war.score)
    };
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 56.0), Sense::hover());
    let p = ui.painter();
    for (members, right) in [(left_side, false), (right_side, true)] {
        let mut x = if right { rect.right() } else { rect.left() };
        for (i, code) in members.iter().take(5).enumerate() {
            let height = if i == 0 { 26.0 } else { 18.0 };
            let size = Vec2::new(height * 4.0 / 3.0, height);
            let center = Pos2::new(
                if right {
                    x - size.x / 2.0
                } else {
                    x + size.x / 2.0
                },
                rect.top() + 15.0,
            );
            paint_flag(ui.ctx(), p, Rect::from_center_size(center, size), &code.0);
            x += if right { -size.x - 6.0 } else { size.x + 6.0 };
        }
    }
    p.text(
        Pos2::new(rect.center().x, rect.top() + 15.0),
        Align2::CENTER_CENTER,
        theme::signed(i64::from(score)),
        display(24.0),
        sign_color(i64::from(score)),
    );
    let bar = Rect::from_min_max(
        Pos2::new(rect.left(), rect.bottom() - 21.0),
        rect.right_bottom() - Vec2::new(0.0, 3.0),
    );
    p.rect_filled(bar, 1.0, INK);
    let inner = bar.shrink(1.0);
    let front = inner.left() + inner.width() * (0.5 + score as f32 / 200.0).clamp(0.0, 1.0);
    gradient(
        p,
        Rect::from_x_y_ranges(inner.left()..=front, inner.y_range()),
        OURS,
        OURS.lerp_to_gamma(INK, 0.5),
    );
    gradient(
        p,
        Rect::from_x_y_ranges(front..=inner.right(), inner.y_range()),
        THEIRS,
        THEIRS.lerp_to_gamma(INK, 0.5),
    );
    for i in 1..4 {
        let x = bar.left() + bar.width() * i as f32 / 4.0;
        p.vline(
            x,
            bar.y_range(),
            Stroke::new(1.0_f32, Color32::from_black_alpha(110)),
        );
    }
    p.rect_stroke(bar, 1.0, Stroke::new(1.0_f32, LINE), StrokeKind::Inside);
    p.vline(
        front,
        bar.y_range().expand(3.0),
        Stroke::new(3.0_f32, BRASS_BRIGHT),
    );
    let names = |list: &[CountryId]| {
        list.iter()
            .map(|c| name_of(content, &c.0))
            .collect::<Vec<_>>()
            .join(", ")
    };
    response.on_hover_text(format!(
        "{}\nagainst\n{}\n\nWar score runs from −100 to +100.",
        names(left_side),
        names(right_side)
    ));
}
pub(crate) fn thousands(value: i64) -> String {
    match value {
        0..=999 => value.to_string(),
        1000..=99_999 => format!("{:.1}k", value as f64 / 1000.0),
        _ => format!("{}k", value / 1000),
    }
}
fn war_card(ui: &mut Ui, content: &Content, world: &World, war: &War) -> Option<Outcome> {
    let me = &world.player;
    let attacking = war.side(me) == Some(true);
    let mut outcome = None;
    theme::card(ui, |ui| {
        ui.add(
            egui::Label::new(
                RichText::new(war_name(content, war))
                    .font(display(20.0))
                    .color(PARCHMENT),
            )
            .truncate(),
        );
        note(
            ui,
            format!(
                "{} · Day {}{} · {}",
                if attacking {
                    "You attack"
                } else {
                    "You defend"
                },
                world.war_days(war),
                (world.war_before_2000(&war.attacker, &war.defender))
                    .filter(|_| war.started.units() == 0)
                    .map_or_else(String::new, |d| format!(" · Since {d}")),
                match (attacking, war.leads(me)) {
                    (true, true) => format!("Goal: {}", world.war_aim(war, true)),
                    (true, false) => format!("Allied goal: {}", world.war_aim(war, true)),
                    (false, _) => {
                        let (theirs, own) = (world.war_aim(war, true), world.war_aim(war, false));
                        if theirs == own {
                            format!("Enemy goal: {theirs}")
                        } else {
                            format!("Enemy goal: {theirs} · Your goal: {own}")
                        }
                    }
                }
            ),
        );
        tug_of_war(ui, content, war, me);
        let (ours, theirs) = if attacking {
            (war.attacker_losses, war.defender_losses)
        } else {
            (war.defender_losses, war.attacker_losses)
        };
        let uncounted = (world.old_war(&war.attacker, &war.defender))
            .is_some_and(|o| o.war == war.id && o.uncounted);
        let lost = if uncounted { "lost since 2000" } else { "lost" };
        ui.horizontal(|ui| {
            ui.label(icon_text("skull", 14.0, OURS));
            ui.label(
                RichText::new(format!("{} {lost}", thousands(ours)))
                    .font(body(13.5))
                    .color(MUTED),
            );
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                ui.label(icon_text("skull", 14.0, THEIRS));
                ui.label(
                    RichText::new(format!("{} {lost}", thousands(theirs)))
                        .font(body(13.5))
                        .color(MUTED),
                );
            });
        });
        if uncounted {
            ui.label(
                RichText::new("The dead before 2000 are unknown: no reliable count exists.")
                    .font(body(12.5))
                    .color(MUTED),
            );
        }
        outcome = theatre::ceasefire(ui, content, world, war);
        outcome = theatre::ladder(ui, content, world, war).or(outcome.take());
        if war.leads(&world.player) {
            let foe = if war.attacker == world.player {
                &war.defender
            } else {
                &war.attacker
            };
            outcome = nuclear::standoff(ui, content, world, foe).or(outcome.take());
        }
        outcome = theatre::war_fronts(ui, content, world, war).or(outcome.take());
        outcome = theatre::held(ui, content, world, war).or(outcome.take());
        outcome = blockade(ui, content, world, war).or(outcome.take());
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for battle in war.battles.iter().rev().take(3) {
                battle_row(ui, battle, attacking);
            }
        });
        ui.add_space(4.0);
        if war.offensives.contains(me) {
            chip(ui, "sword", "Offensive ordered for this week", BRASS_BRIGHT);
        } else if world.ceasefire(war.id).is_none() {
            outcome = prime_order_button(
                ui,
                content,
                world,
                StrategyAction::LaunchOffensive { war: war.id },
                "Launch offensive",
                "sword",
            )
            .or(outcome.take());
        }
        let columns = action_columns(ui);
        let terms = [
            (PeaceTerms::Enforce, "Enforce our terms", "trophy"),
            (PeaceTerms::White, "Offer white peace", "dove"),
            (PeaceTerms::Concede, "Concede defeat", "flag"),
        ];
        grid(ui, &terms, columns, |ui, (terms, label, icon)| {
            let action = StrategyAction::SeekPeace {
                war: war.id,
                terms: *terms,
            };
            let pressed = if *terms == PeaceTerms::Concede {
                confirm_order_button(
                    ui,
                    content,
                    world,
                    action,
                    label,
                    icon,
                    "The enemy will get what they fought for.",
                )
            } else {
                order_button(ui, content, world, action, label, icon)
            };
            outcome = pressed.or(outcome.take());
        });
        if war.leads(me)
            && ui
                .add(
                    egui::Label::new(
                        RichText::new("Lay out terms at the peace table")
                            .font(body(13.5))
                            .color(INFO),
                    )
                    .sense(Sense::click()),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text("Ask for more than the war goal, or trade one thing for another.")
                .clicked()
        {
            open_page(ui.ctx(), Page::Peace);
        }
    });
    outcome
}
fn blockade(ui: &mut Ui, content: &Content, world: &World, war: &War) -> Option<Outcome> {
    let me = &world.player;
    let room = state(world)?.theatre.rooms.get(&war.id)?;
    if !war.leads(me) {
        return None;
    }
    let side = usize::from(war.side(me) != Some(true));
    let imposed = room.blockade[side];
    order_button(
        ui,
        content,
        world,
        StrategyAction::Theatre(TheatreOrder::Blockade {
            war: war.id,
            impose: !imposed,
        }),
        if imposed {
            "Lift the blockade"
        } else {
            "Blockade their ports"
        },
        "anchor",
    )
}
fn battle_row(ui: &mut Ui, battle: &Battle, attacking: bool) {
    let change = if attacking {
        battle.change
    } else {
        -battle.change
    };
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 1.0, ROW);
    let y = rect.center().y;
    glyph(
        p,
        Pos2::new(rect.left() + 13.0, y),
        if change > 0 {
            "caret_up"
        } else if change < 0 {
            "caret_down"
        } else {
            "minus"
        },
        13.0,
        sign_color(i64::from(change)),
    );
    let value = p.text(
        Pos2::new(rect.right() - 8.0, y),
        Align2::RIGHT_CENTER,
        theme::signed(i64::from(change)),
        bold(14.0),
        sign_color(i64::from(change)),
    );
    let date = p.text(
        Pos2::new(value.right() - 34.0, y),
        Align2::RIGHT_CENTER,
        short_date(battle.day),
        body(12.5),
        FAINT,
    );
    line(
        p,
        Pos2::new(rect.left() + 26.0, y),
        Align2::LEFT_CENTER,
        &battle.name,
        body(14.0),
        PARCHMENT,
        date.left() - rect.left() - 34.0,
    );
    let (ours, theirs) = if attacking {
        (battle.attacker_losses, battle.defender_losses)
    } else {
        (battle.defender_losses, battle.attacker_losses)
    };
    response.on_hover_text(format!(
        "{}\nOur losses {} · Theirs {}",
        battle.name,
        thousands(ours),
        thousands(theirs)
    ));
}
/// Army, navy and air force of a power as the player's service believes them.
fn believed(world: &World, id: &CountryId) -> Option<[sim_core::Estimate; 3]> {
    Some([
        world.estimate(id, sim_core::Subject::Army)?,
        world.estimate(id, sim_core::Subject::Navy)?,
        world.estimate(id, sim_core::Subject::Air)?,
    ])
}
/// One figure when it is known, the range when it is a guess.
fn spread(low: i64, high: i64) -> String {
    if low == high {
        low.to_string()
    } else {
        format!("{low} to {high}")
    }
}
fn neighbours(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    state: &StrategyState,
    rules: &StrategyDefinition,
) -> Option<Outcome> {
    let me = &world.player;
    let mut near: Vec<CountryId> = rules
        .nation(me)
        .map(|n| n.neighbours.clone())
        .unwrap_or_default();
    // Rivals matter as much as borders; islands have only the former.
    let mut rivals: Vec<_> = state
        .nations
        .keys()
        .filter(|c| *c != me && !near.contains(c))
        .filter(|c| state.at_war(me, c) || state.opinion(me, c) <= -20)
        .cloned()
        .collect();
    rivals.sort_by_key(|c| (state.opinion(me, c), c.clone()));
    near.extend(rivals.into_iter().take(4));
    if near.is_empty() {
        empty(
            ui,
            "map",
            "No major power shares your border, and none is openly hostile.",
        );
        return None;
    }
    let mut outcome = None;
    let everyone: Vec<_> = std::iter::once(me).chain(&near).collect();
    let top = everyone
        .iter()
        .filter_map(|c| Some(believed(world, c)?.iter().map(|e| e.middle()).sum::<i64>()))
        .max()
        .unwrap_or(1)
        .max(1);
    let colors = [
        Color32::from_rgb(150, 164, 112),
        Color32::from_rgb(92, 154, 214),
        Color32::from_rgb(178, 190, 204),
    ];
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        for (branch, color) in Branch::ALL.iter().zip(colors) {
            ui.label(icon_text(branch_icon(*branch), 14.0, color));
            ui.label(RichText::new(branch.label()).font(body(12.5)).color(MUTED));
            ui.add_space(6.0);
        }
    });
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for code in everyone {
            let Some(seen) = believed(world, code) else {
                continue;
            };
            let own = code == me;
            let name = name_of(content, &code.0);
            let (rect, response) = row(ui, 27.0, &name, own);
            let p = ui.painter();
            let y = rect.center().y;
            paint_flag(
                ui.ctx(),
                p,
                Rect::from_center_size(Pos2::new(rect.left() + 24.0, y), Vec2::new(24.0, 18.0)),
                &code.0,
            );
            let name_width = (rect.width() * 0.25).clamp(84.0, 132.0);
            line(
                p,
                Pos2::new(rect.left() + 44.0, y),
                Align2::LEFT_CENTER,
                &name,
                bold(14.0),
                if own { BRASS_BRIGHT } else { PARCHMENT },
                name_width,
            );
            let parts: Vec<_> = seen
                .iter()
                .zip(colors)
                .map(|(e, c)| (e.middle() as f32, c))
                .collect();
            segments(
                p,
                Rect::from_x_y_ranges(
                    rect.left() + 50.0 + name_width..=rect.right() - 84.0,
                    y - 6.0..=y + 6.0,
                ),
                &parts,
                top as f32,
            );
            p.text(
                Pos2::new(rect.right() - 8.0, y),
                Align2::RIGHT_CENTER,
                spread(
                    seen.iter().map(|e| e.low).sum(),
                    seen.iter().map(|e| e.high).sum(),
                ),
                bold(14.0),
                PARCHMENT,
            );
            let [army, navy, air] = seen.map(|e| spread(e.low, e.high));
            let response = response.on_hover_text(format!(
                "{name}\nArmy {army} · Navy {navy} · Air {air}{}",
                if own {
                    ""
                } else {
                    "\nWhat your service believes."
                }
            ));
            if response.clicked() && !own {
                outcome = Some(Outcome::OpenDiplomacy(code.clone()));
            }
        }
    });
    outcome
}
fn concluded(ui: &mut Ui, content: &Content, world: &World, war: &ConcludedWar) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 42.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 1.0, ROW);
    let y = rect.center().y;
    for (x, code) in [(20.0, &war.attacker), (50.0, &war.defender)] {
        paint_flag(
            ui.ctx(),
            p,
            Rect::from_center_size(Pos2::new(rect.left() + x, y), Vec2::new(24.0, 18.0)),
            &code.0,
        );
    }
    let room = rect.width() - 80.0;
    line(
        p,
        Pos2::new(rect.left() + 70.0, rect.top() + 5.0),
        Align2::LEFT_TOP,
        &war.outcome,
        bold(14.0),
        PARCHMENT,
        room,
    );
    line(
        p,
        Pos2::new(rect.left() + 70.0, rect.bottom() - 5.0),
        Align2::LEFT_BOTTOM,
        &format!(
            "{} and {} · {} to {}",
            name_of(content, &war.attacker.0),
            name_of(content, &war.defender.0),
            (world.war_before_2000(&war.attacker, &war.defender))
                .filter(|_| war.started.units() == 0)
                .unwrap_or_else(|| short_date(war.started)),
            short_date(war.ended)
        ),
        body(12.5),
        MUTED,
        room,
    );
}
