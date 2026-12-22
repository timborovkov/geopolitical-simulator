//! Blocs: who belongs, what the charter gives, and how well it holds together.
use super::maps::bloc_color;
use super::*;

pub struct Blocs {
    guest: Option<CountryId>,
    name: String,
    principle: BlocPrinciple,
    partner: Option<CountryId>,
}
impl Default for Blocs {
    fn default() -> Self {
        Self {
            guest: None,
            name: String::new(),
            principle: BlocPrinciple::CustomsUnion,
            partner: None,
        }
    }
}
fn kind_icon(kind: BlocKind) -> &'static str {
    match kind {
        BlocKind::Security => "shield",
        BlocKind::Economic => "package",
        BlocKind::Ideological => "flag_banner",
    }
}
impl Blocs {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
    ) -> Option<Outcome> {
        let me = &world.player;
        let s = &state.statecraft;
        let mut outcome = None;
        let mut list: Vec<(usize, &PowerBloc)> = s.blocs.iter().enumerate().collect();
        list.sort_by_key(|(i, b)| (&b.leader != me, !b.members.contains(me), *i));
        for (i, b) in list {
            theme::card(ui, |ui| {
                outcome = self
                    .bloc(ui, content, world, state, b, bloc_color(i))
                    .or(outcome.take());
            });
        }
        let free: Vec<BlocKind> = BlocKind::ALL
            .iter()
            .copied()
            .filter(|k| !s.blocs_of(me).any(|b| b.kind == *k))
            .collect();
        theme::section(ui, "Found a bloc");
        if free.is_empty() {
            note(ui, "You already belong to one bloc of every kind.");
            return outcome;
        }
        let options: Vec<(BlocPrinciple, &str)> = BlocPrinciple::ALL
            .iter()
            .filter(|p| free.contains(&p.kind()))
            .map(|p| (*p, p.label()))
            .collect();
        if !free.contains(&self.principle.kind()) {
            self.principle = options[0].0;
        }
        tabs(ui, &mut self.principle, &options);
        note(ui, self.principle.text(1));
        if self.name.is_empty() {
            self.name = format!(
                "{} {}",
                name_of(content, &me.0),
                match self.principle.kind() {
                    BlocKind::Security => "Security Pact",
                    BlocKind::Economic => "Trade Union",
                    BlocKind::Ideological => "Forum",
                }
            );
        }
        ui.horizontal(|ui| {
            caption(ui, "Name");
            ui.add(
                egui::TextEdit::singleline(&mut self.name)
                    .char_limit(40)
                    .desired_width(ui.available_width() - 14.0),
            );
        });
        let mut partners: Vec<CountryId> =
            state.nations.keys().filter(|c| *c != me).cloned().collect();
        partners.sort_by_key(|c| (std::cmp::Reverse(state.opinion(me, c)), c.clone()));
        caption(ui, "First partner");
        flag_picker(ui, content, &partners, &mut self.partner, |c| {
            vec![format!(
                "Opinion {}",
                theme::signed(i64::from(state.opinion(me, c)))
            )]
        });
        if let Some(partner) = self.partner.clone() {
            let pressed = prime_order_button(
                ui,
                content,
                world,
                craft(StatecraftOrder::FoundBloc {
                    name: self.name.trim().to_owned(),
                    principle: self.principle,
                    partner,
                }),
                "Found the bloc",
                "flag_banner",
            );
            if pressed.is_some() {
                self.name.clear();
                self.partner = None;
            }
            outcome = pressed.or(outcome);
        }
        outcome
    }
    fn bloc(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
        b: &PowerBloc,
        color: Color32,
    ) -> Option<Outcome> {
        let me = &world.player;
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 30.0), Sense::hover());
        let p = ui.painter();
        p.rect_filled(
            Rect::from_min_size(rect.min, Vec2::new(4.0, rect.height())),
            1.0,
            color,
        );
        glyph(
            p,
            Pos2::new(rect.left() + 20.0, rect.center().y),
            kind_icon(b.kind),
            18.0,
            color,
        );
        // Depth of the charter as filled pips.
        for i in 0..3 {
            let c = Pos2::new(rect.right() - 10.0 - 15.0 * (2 - i) as f32, rect.center().y);
            if i < b.level {
                p.circle_filled(c, 5.0, color);
            }
            p.circle_stroke(c, 5.0, Stroke::new(1.2_f32, color));
        }
        line(
            p,
            Pos2::new(rect.left() + 36.0, rect.center().y),
            Align2::LEFT_CENTER,
            &b.name,
            display(17.0),
            PARCHMENT,
            rect.width() - 100.0,
        );
        let mut outcome = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 5.0);
            for m in std::iter::once(&b.leader).chain(b.members.iter().filter(|m| *m != &b.leader))
            {
                let leads = m == &b.leader;
                let response = theme::flag(ui, &m.0, if leads { 24.0 } else { 18.0 })
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(if leads {
                        format!("{} leads this bloc", name_of(content, &m.0))
                    } else {
                        name_of(content, &m.0)
                    });
                if response.clicked() && m != me {
                    outcome = Some(Outcome::OpenDiplomacy(m.clone()));
                }
            }
        });
        for principle in &b.principles {
            note(
                ui,
                format!("{}: {}", principle.label(), principle.text(b.level)),
            );
        }
        let parts = world.bloc_cohesion_parts(content, b);
        let goal = parts.iter().map(|p| p.1).sum::<i32>().clamp(0, 95);
        theme::meter(
            ui,
            b.cohesion as f32 / 100.0,
            theme::grade(b.cohesion, 25, 50),
            &format!("Cohesion {}", b.cohesion),
        )
        .on_hover_ui(|ui| {
            let lines: Vec<_> = parts
                .iter()
                .map(|(l, v)| {
                    (
                        l.clone(),
                        theme::signed(i64::from(*v)),
                        sign_color(i64::from(*v)),
                    )
                })
                .collect();
            breakdown(
                ui,
                "Cohesion settles at",
                (goal.to_string(), BRASS_BRIGHT),
                &lines,
            );
            if b.level < 3 {
                note(
                    ui,
                    format!(
                        "The charter deepens as cohesion holds: {}% of the way to level {}.",
                        b.progress,
                        b.level + 1
                    ),
                );
            }
        });
        let columns = action_columns(ui);
        let mut actions: Vec<(StatecraftOrder, String, &str, bool)> = vec![];
        if !b.members.contains(me) {
            actions.push((
                StatecraftOrder::JoinBloc { bloc: b.id },
                "Apply to join".into(),
                "plus",
                false,
            ));
        } else {
            if &b.leader == me {
                actions.push((
                    StatecraftOrder::HostSummit { bloc: b.id },
                    "Host a summit".into(),
                    "people",
                    false,
                ));
                if b.principles.len() < 2 {
                    for p in BlocPrinciple::ALL
                        .iter()
                        .filter(|p| p.kind() == b.kind && !b.has(**p))
                    {
                        actions.push((
                            StatecraftOrder::AdoptPrinciple {
                                bloc: b.id,
                                principle: *p,
                            },
                            format!("Adopt: {}", p.label().to_lowercase()),
                            "scroll",
                            false,
                        ));
                    }
                }
            }
            actions.push((
                StatecraftOrder::LeaveBloc { bloc: b.id },
                "Leave the bloc".into(),
                "exit",
                true,
            ));
        }
        grid(ui, &actions, columns, |ui, (order, label, icon, danger)| {
            let action = craft(order.clone());
            outcome = if *danger {
                confirm_order_button(
                    ui,
                    content,
                    world,
                    action,
                    label,
                    icon,
                    "Every member will remember it.",
                )
            } else {
                order_button(ui, content, world, action, label, icon)
            }
            .or(outcome.take());
        });
        if &b.leader == me {
            caption(ui, "Members and candidates");
            let others: Vec<CountryId> =
                state.nations.keys().filter(|c| *c != me).cloned().collect();
            flag_picker(ui, content, &others, &mut self.guest, |c| {
                if b.members.contains(c) {
                    vec!["Member".into()]
                } else {
                    vec![format!(
                        "Interest in joining: {}",
                        theme::signed(i64::from(world.bloc_appeal(content, b, c).score()))
                    )]
                }
            });
            if let Some(guest) = self.guest.clone() {
                let name = name_of(content, &guest.0);
                outcome = if b.members.contains(&guest) {
                    confirm_order_button(
                        ui,
                        content,
                        world,
                        craft(StatecraftOrder::ExpelFromBloc {
                            bloc: b.id,
                            target: guest,
                        }),
                        &format!("Expel {name}"),
                        "exit",
                        "They will not forgive this soon.",
                    )
                } else {
                    order_button(
                        ui,
                        content,
                        world,
                        craft(StatecraftOrder::InviteToBloc {
                            bloc: b.id,
                            target: guest,
                        }),
                        &format!("Invite {name}"),
                        "envelope",
                    )
                }
                .or(outcome);
            }
        }
        outcome
    }
}
