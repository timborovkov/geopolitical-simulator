//! The service itself: chief, budget, branches, powers and officers.
use super::*;

fn branch_icon(branch: ServiceBranch) -> &'static str {
    match branch {
        ServiceBranch::HumanSources => "users",
        ServiceBranch::Signals => "broadcast",
        ServiceBranch::Analysis => "brain",
        ServiceBranch::CounterIntelligence => "fingerprint",
        ServiceBranch::CovertAction => "detective",
    }
}
impl Office {
    pub(super) fn service(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
    ) -> Option<Outcome> {
        let me = &world.player;
        let s = world.service(me)?;
        let mut outcome = None;
        theme::section(ui, "The service");
        note(
            ui,
            format!(
                "{}. {}",
                world.service_title(content, me),
                world.service_oversight(content, me)
            ),
        );
        theme::card(ui, |ui| {
            ui.horizontal(|ui| {
                let (face, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                super::super::politics::portrait(ui.painter(), face, &s.chief.name, INFO);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.add(
                        egui::Label::new(
                            RichText::new(&s.chief.name)
                                .font(bold(15.0))
                                .color(PARCHMENT),
                        )
                        .wrap(),
                    );
                    note(ui, format!("Chief since {}", short_date(s.chief.since)));
                });
            });
            bullet(
                ui,
                "plus",
                GOOD,
                &format!(
                    "{}: {}",
                    s.chief.quality.label(),
                    s.chief.quality.strength()
                ),
            );
            bullet(ui, "minus", WARN, s.chief.quality.weakness());
            let loyalty = s.chief.loyalty;
            theme::meter(
                ui,
                loyalty as f32 / 100.0,
                if loyalty < 40 { BAD } else { GOOD },
                &format!("Loyalty {loyalty}"),
            )
            .on_hover_text("Below 40 the chief starts to follow plans of his own.");
            let label = if self.candidates {
                "Hide the candidates"
            } else {
                "Choose another chief"
            };
            if order_response(ui, label, "users", &Ok(Quote::default()), Tone::Plain).clicked() {
                self.candidates = !self.candidates;
            }
            if self.candidates {
                for c in world.chief_candidates(me) {
                    ui.add_space(4.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!(
                                "{}, {}",
                                c.name,
                                c.quality.label().to_lowercase()
                            ))
                            .font(bold(14.5))
                            .color(PARCHMENT),
                        )
                        .wrap(),
                    );
                    bullet(ui, "plus", GOOD, c.quality.strength());
                    bullet(ui, "minus", WARN, c.quality.weakness());
                    let pressed = order_button(
                        ui,
                        content,
                        world,
                        intel(IntelligenceOrder::ReplaceChief { quality: c.quality }),
                        "Appoint",
                        "signature",
                    );
                    if pressed.is_some() {
                        self.candidates = false;
                    }
                    outcome = pressed.or(outcome.take());
                }
            }
        });
        theme::section(ui, "Budget");
        outcome = order_choice(
            ui,
            content,
            world,
            BUDGET_LABELS
                .into_iter()
                .zip(["leaf", "coins", "stack", "vault"])
                .enumerate()
                .map(|(i, (label, icon))| {
                    let level = i as i32;
                    (
                        intel(IntelligenceOrder::SetBudget { level }),
                        label,
                        icon,
                        level == s.budget,
                    )
                })
                .collect(),
        )
        .or(outcome);
        theme::section(ui, "Branches");
        for b in ServiceBranch::ALL {
            let level = s.level(*b);
            ui.horizontal(|ui| {
                ui.label(icon_text(branch_icon(*b), 17.0, BRASS));
                let response = theme::meter(
                    ui,
                    level as f32 / 100.0,
                    INFO,
                    &format!("{} {level}", b.label()),
                );
                response.on_hover_ui(|ui| {
                    ui.set_max_width(290.0);
                    note(ui, format!("{}.", b.text()));
                    let parts = world.branch_target(content, me, *b);
                    let total: i32 = parts.iter().map(|p| p.1).sum();
                    reasons(
                        ui,
                        "Training leads to",
                        &total.to_string(),
                        BRASS_BRIGHT,
                        &parts,
                    );
                    note(ui, "The chief and the powers of the service come on top.");
                });
            });
        }
        caption(
            ui,
            &format!("First in line: {}", s.focus.label().to_lowercase()),
        );
        let rest: Vec<ServiceBranch> = ServiceBranch::ALL
            .iter()
            .copied()
            .filter(|b| *b != s.focus)
            .collect();
        grid(ui, &rest, action_columns(ui), |ui, b| {
            outcome = order_button(
                ui,
                content,
                world,
                intel(IntelligenceOrder::SetFocus { branch: *b }),
                &format!("Put first: {}", b.label().to_lowercase()),
                branch_icon(*b),
            )
            .or(outcome.take());
        });
        theme::section(ui, "Powers at home");
        outcome = order_choice(
            ui,
            content,
            world,
            ServicePowers::ALL
                .iter()
                .zip(["scales", "gavel", "eye"])
                .map(|(p, icon)| {
                    (
                        intel(IntelligenceOrder::SetPowers { powers: *p }),
                        p.label(),
                        icon,
                        *p == s.powers,
                    )
                })
                .collect(),
        )
        .or(outcome);
        let elected = world
            .governing_regime(content, me)
            .is_ok_and(Regime::competitive);
        note(ui, format!("{}.", s.powers.text(elected)));
        if s.abuse >= 20 {
            bullet(
                ui,
                "warning",
                if s.abuse >= 50 { BAD } else { WARN },
                &format!(
                    "Abuses on file: {} of 100. {}",
                    s.abuse,
                    if elected {
                        "The files may reach the newspapers one day."
                    } else {
                        "Abuses will eventually lead to public protest."
                    }
                ),
            );
        }
        let mine: Vec<&Officer> = state
            .statecraft
            .espionage
            .officers
            .iter()
            .filter(|o| &o.owner == me)
            .collect();
        theme::section(
            ui,
            &format!("Senior officers {}/{MAX_OFFICERS}", mine.len()),
        );
        for o in &mine {
            let place = if let Some(c) = &o.posting {
                format!(
                    "in {}, as: {}",
                    name_of(content, &c.0),
                    o.cover.label().to_lowercase()
                )
            } else if let Some(c) = &o.held_by {
                format!("in a cell in {}", name_of(content, &c.0))
            } else if let Some(day) = o.rest_until.filter(|d| *d > world.day) {
                format!("resting until {}", short_date(day))
            } else {
                "free for a posting".into()
            };
            bullet(
                ui,
                if o.held_by.is_some() { "lock" } else { "user" },
                if o.held_by.is_some() { BAD } else { BRASS },
                &format!("{}, skill {}, {place}", o.name, o.skill),
            );
            note(
                ui,
                format!(
                    "{}: {}.",
                    o.quality.label(),
                    o.quality.text().to_lowercase()
                ),
            );
        }
        if mine.len() < MAX_OFFICERS {
            outcome = order_button(
                ui,
                content,
                world,
                intel(IntelligenceOrder::HireOfficer),
                "Take on an officer",
                "plus",
            )
            .or(outcome);
        }
        let partners = world.intelligence_partners(me);
        theme::section(ui, "Friends who share");
        if partners.is_empty() {
            empty(
                ui,
                "handshake",
                "No foreign service shares its reports with you. Ask for it in a treaty.",
            );
        } else {
            let names: Vec<String> = partners.iter().map(|c| name_of(content, &c.0)).collect();
            note(
                ui,
                format!("You read part of what they know: {}.", names.join(", ")),
            );
        }
        outcome
    }
}
