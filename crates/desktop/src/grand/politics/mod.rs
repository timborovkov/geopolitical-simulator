//! Politics panel: who holds power, what the law says and what the streets think.
use super::*;
use std::f32::consts::PI;

mod alerts;
mod draw;
#[path = "../elections.rs"]
mod elections;
#[path = "../founding.rs"]
mod founding;
mod lenses;
#[path = "../parties.rs"]
mod parties;
mod pieces;
#[path = "../society.rs"]
mod society;
#[cfg(test)]
mod tests;
pub use alerts::alerts;
pub(super) use draw::portrait;
use draw::*;
pub(super) use lenses::{hint, legend, shade};
use pieces::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum View {
    #[default]
    Government,
    Laws,
    People,
    Elections,
    Party,
    Streets,
}
#[derive(Default)]
pub struct Politics {
    view: View,
    group: Option<GroupKind>,
    category: Option<LawCategory>,
    law: Option<Statute>,
    people: society::People,
    polls: elections::Polls,
    party: parties::MyParty,
}
fn act(order: PoliticsOrder) -> StrategyAction {
    StrategyAction::Politics(order)
}
fn group_icon(kind: GroupKind) -> &'static str {
    match kind {
        GroupKind::Business => "briefcase",
        GroupKind::Labour => "hard_hat",
        GroupKind::Farmers => "tractor",
        GroupKind::Professionals => "student",
        GroupKind::Security => "shield_star",
        GroupKind::CivilService => "bank",
        GroupKind::Faith => "hand_heart",
        GroupKind::Civic => "megaphone",
    }
}
fn category_icon(category: LawCategory) -> &'static str {
    match category {
        LawCategory::Rule => "crown",
        LawCategory::Ballot => "check_circle",
        LawCategory::Speech => "newspaper",
        LawCategory::Policing => "eye",
        LawCategory::Army => "shield_chevron",
        LawCategory::Economy => "storefront",
        LawCategory::Trade => "boat",
        LawCategory::Taxation => "receipt",
        LawCategory::Labour => "hard_hat",
        LawCategory::Welfare => "first_aid",
        LawCategory::Schools => "graduation",
        LawCategory::Migration => "suitcase",
        LawCategory::Environment => "leaf",
    }
}
fn trait_icon(quality: GroupTrait) -> &'static str {
    match quality {
        GroupTrait::Firebrand => "fire",
        GroupTrait::Pragmatist => "handshake",
        GroupTrait::Hardliner => "hand_fist",
        GroupTrait::Loyalist => "heart",
        GroupTrait::Critic => "thumbs_down",
        GroupTrait::Organiser => "users_three",
        GroupTrait::Dealmaker => "hand_coins",
        GroupTrait::Caretaker => "key",
    }
}
/// Red through amber to green.
fn mood_color(mood: i32) -> Color32 {
    let t = mood.clamp(0, 100) as f32 / 100.0;
    if t < 0.5 {
        BAD.lerp_to_gamma(WARN, (t * 2.0).powf(1.4))
    } else {
        WARN.lerp_to_gamma(GOOD, ((t - 0.5) * 2.6).min(1.0))
    }
}
fn stage_color(stage: UnrestStage) -> Color32 {
    match stage {
        UnrestStage::Calm => GOOD,
        UnrestStage::Protests => WARN.lerp_to_gamma(GOOD, 0.35),
        UnrestStage::Strikes => WARN,
        UnrestStage::Crisis => BAD.lerp_to_gamma(WARN, 0.3),
        UnrestStage::Uprising => BAD,
    }
}
fn stage_icon(stage: UnrestStage) -> &'static str {
    match stage {
        UnrestStage::Calm => "dove",
        UnrestStage::Protests => "megaphone",
        UnrestStage::Strikes => "hand_fist",
        UnrestStage::Crisis => "barricade",
        UnrestStage::Uprising => "fire",
    }
}
impl Politics {
    pub fn show(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
        let me = &world.player;
        let Some(p) = world.politics_of(me) else {
            empty(ui, "bank", "This campaign has no domestic politics layer.");
            return None;
        };
        let mut outcome = None;
        tabs(
            ui,
            &mut self.view,
            &[
                (View::Government, "Government"),
                (View::Laws, "Laws"),
                (View::People, "People"),
                (
                    View::Elections,
                    if p.regime.competitive() {
                        "Elections"
                    } else {
                        "Leadership"
                    },
                ),
                (
                    View::Party,
                    if p.regime.competitive() {
                        "My party"
                    } else {
                        circle_name(&p.regime)
                    },
                ),
                (View::Streets, "Streets"),
            ],
        );
        ui.add_space(4.0);
        // The arch belongs to the government page; elsewhere the gauges say enough.
        if self.view == View::Government {
            self.chamber(ui, world, p);
        } else {
            self.gauges(ui, world, p, true);
        }
        ui.add_space(4.0);
        outcome = self.urgent(ui, content, world, p).or(outcome);
        ui.add_space(4.0);
        match self.view {
            View::Government => self.government(ui, content, world, p),
            View::Laws => self.laws(ui, content, world, p),
            View::People => self.people.show(ui, content, world, p),
            View::Elections => self.polls.show(ui, content, world, p),
            View::Party => self.party.show(ui, content, world, p),
            View::Streets => self.streets(ui, content, world, p),
        }
        .or(outcome)
    }

    // ---- The chamber -----------------------------------------------------------

    fn chamber(&mut self, ui: &mut Ui, world: &World, p: &Polity) {
        let me = &world.player;
        let width = ui.available_width();
        let radius = (width * 0.36).clamp(110.0, 190.0);
        let height = radius + 58.0;
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Interest groups")
        });
        let center = Pos2::new(rect.center().x, rect.top() + radius + 14.0);
        let clout = p.clout();
        let mut order: Vec<GroupKind> = p.coalition.clone();
        order.extend(GroupKind::ALL.iter().filter(|k| !p.governs(**k)));
        let pointer = response.hover_pos().and_then(|at| {
            let d = at - center;
            let r = d.length();
            (r > radius * 0.52 && r < radius + 10.0 && d.y <= 2.0).then(|| (d.y).atan2(-d.x).abs())
        });
        let mut hovered = None;
        let mut angle = 0.0;
        let mut spans = vec![];
        for k in &order {
            let next = angle + PI * clout[*k as usize] as f32 / 100.0;
            if pointer.is_some_and(|a| a >= angle && a < next) {
                hovered = Some(*k);
            }
            spans.push((*k, angle, next));
            angle = next;
        }
        if ui.is_rect_visible(rect) {
            let painter = ui.painter();
            let held: f32 = p.coalition.iter().map(|k| clout[*k as usize]).sum::<i32>() as f32;
            arc(
                painter,
                center,
                radius + 7.0,
                0.012,
                PI * held / 100.0 - 0.012,
                Stroke::new(4.0_f32, BRASS_BRIGHT),
            );
            for (k, from, to) in &spans {
                let g = p.group(*k);
                let inside = p.governs(*k);
                let lift = if hovered == Some(*k) || self.group == Some(*k) {
                    4.0
                } else {
                    0.0
                };
                let color = mood_color(g.mood);
                let gap = 0.010_f32.min((to - from) * 0.2);
                wedge(
                    painter,
                    center,
                    (radius * 0.55, radius + lift),
                    from + gap,
                    to - gap,
                    if inside { color } else { RAISED_HOVER },
                );
                // Groups outside government show their mood on the rim only.
                if !inside {
                    wedge(
                        painter,
                        center,
                        (radius * 0.92 + lift, radius + lift),
                        from + gap,
                        to - gap,
                        color,
                    );
                }
                let ink = if inside { INK } else { PARCHMENT };
                let middle = (from + to) / 2.0;
                let out = Vec2::new(-middle.cos(), -middle.sin());
                if to - from > 0.14 {
                    glyph(
                        painter,
                        center + out * radius * 0.81,
                        group_icon(*k),
                        (radius * 0.13).min((to - from) * radius * 0.5),
                        ink,
                    );
                }
                if to - from > 0.24 {
                    painter.text(
                        center + out * radius * 0.66,
                        Align2::CENTER_CENTER,
                        clout[*k as usize],
                        bold(13.0),
                        ink,
                    );
                }
            }
            // Majority mark at the crown of the arch.
            painter.vline(
                center.x,
                (center.y - radius * 0.55)..=(center.y - radius * 0.49),
                Stroke::new(2.0_f32, MUTED),
            );
            let color = grade(p.legitimacy, 35, 55);
            painter.text(
                center - Vec2::new(0.0, radius * 0.22),
                Align2::CENTER_CENTER,
                p.legitimacy,
                display(radius * 0.27),
                color,
            );
            line(
                painter,
                center - Vec2::new(0.0, radius * 0.03),
                Align2::CENTER_CENTER,
                "Legitimacy",
                bold(13.0),
                MUTED,
                radius * 0.9,
            );
            line(
                painter,
                Pos2::new(center.x, center.y + 17.0),
                Align2::CENTER_CENTER,
                &format!("The government holds {held:.0}% of clout"),
                bold(14.0),
                PARCHMENT,
                width - 8.0,
            );
        }
        let over_middle = response
            .hover_pos()
            .is_some_and(|at| (at - center).length() < radius * 0.5);
        if let Some(k) = hovered {
            if response.clicked() {
                self.view = View::Government;
                self.group = (self.group != Some(k)).then_some(k);
            }
            response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_ui_at_pointer(|ui| group_tip(ui, world, p, k));
        } else if over_middle {
            response.on_hover_ui_at_pointer(|ui| {
                why(ui, "Legitimacy", p.legitimacy, &world.legitimacy_reasons(me), true);
                note(
                    ui,
                    "Speeds up laws, calms the streets and earns influence. Below 40 the government starts to lose its backers.",
                );
            });
        }
        self.gauges(ui, world, p, false);
    }
    /// The figures that decide how the government stands, with legitimacy first
    /// where the arch does not show it.
    fn gauges(&mut self, ui: &mut Ui, world: &World, p: &Polity, whole: bool) {
        let me = &world.player;
        let elected = p.regime.competitive();
        if whole
            && gauge(
                ui,
                "bank",
                "Legitimacy",
                p.legitimacy,
                grade(p.legitimacy, 35, 55),
            )
            .on_hover_ui(|ui| {
                why(
                    ui,
                    "Legitimacy",
                    p.legitimacy,
                    &world.legitimacy_reasons(me),
                    true,
                );
            })
            .clicked()
        {
            self.view = View::Government;
        }
        ui.columns(if elected { 2 } else { 3 }, |cells| {
            let (color, unrest) = (stage_color(p.stage), world.unrest_reasons(me));
            let roomy = cells[0].available_width() > 170.0;
            let label = if roomy { p.stage.label() } else { "Unrest" };
            if gauge(&mut cells[0], stage_icon(p.stage), label, p.unrest, color)
                .on_hover_ui(|ui| {
                    why(ui, "Unrest", p.unrest, &unrest, false);
                    stage_note(ui, world, p.stage);
                })
                .clicked()
            {
                self.view = View::Streets;
            }
            if elected {
                let c = world.player_country();
                gauge(
                    &mut cells[1],
                    "gavel",
                    "Chamber",
                    c.legislative_support,
                    grade(c.legislative_support, 45, 55),
                )
                .on_hover_ui(|ui| {
                    ui.set_max_width(280.0);
                    ui.label(RichText::new("Legislative support").font(display(16.0)).color(BRASS_BRIGHT));
                    note(ui, "Backing for budgets and programmes. It follows seats, approval and legitimacy.");
                    if let Some(day) = c.next_election {
                        note(ui, format!("Next election: {}.", theme::long_date(day)));
                    }
                });
            } else {
                gauge(
                    &mut cells[1],
                    "handshake",
                    "Loyalty",
                    p.loyalty,
                    grade(p.loyalty, 35, 50),
                )
                .on_hover_ui(|ui| {
                    why(ui, "Loyalty of the inner circle", p.loyalty, &world.loyalty_reasons(me), true);
                    note(ui, "Below 35, unhappy officers begin to plot.");
                });
                gauge(
                    &mut cells[2],
                    "crown_simple",
                    "Succession",
                    p.succession,
                    grade(p.succession, 40, 60),
                )
                .on_hover_ui(|ui| {
                    ui.set_max_width(280.0);
                    ui.label(RichText::new("Succession").font(display(16.0)).color(BRASS_BRIGHT));
                    note(ui, "How settled it is who comes next. At 60 or more a change at the top passes quietly; below that it costs legitimacy and loyalty. It fades by 1 every two months.");
                });
            }
        });
    }

    // ---- What needs an answer ----------------------------------------------------

    fn urgent(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        p: &Polity,
    ) -> Option<Outcome> {
        let me = &world.player;
        let mut outcome = None;
        if let Some(u) = &p.upheaval {
            let odds = world.upheaval_odds(me);
            banner(ui, "fire", BAD, u.kind.label(), |ui| {
                note(
                    ui,
                    format!(
                        "At the front: {}. It comes to a head in {}.",
                        world.group_name(me, u.leader),
                        span(days_left(world, u.deadline))
                    ),
                );
                theme::meter(
                    ui,
                    odds as f32 / 100.0,
                    grade(odds, 40, 60),
                    &format!("{odds}% chance to survive"),
                )
                .on_hover_ui(|ui| {
                    why(
                        ui,
                        "Chance to survive",
                        odds,
                        &world.upheaval_reasons(me),
                        true,
                    )
                });
                let columns = action_columns(ui);
                grid(
                    ui,
                    &[UpheavalAnswer::Negotiate, UpheavalAnswer::Resist],
                    columns,
                    |ui, a| {
                        let icon = if *a == UpheavalAnswer::Negotiate {
                            "chats"
                        } else {
                            "castle_turret"
                        };
                        let order = act(PoliticsOrder::AnswerUpheaval { answer: *a });
                        outcome = order_button(ui, content, world, order, a.label(), icon)
                            .or(outcome.take());
                    },
                );
                outcome = confirm_order_button(
                    ui,
                    content,
                    world,
                    act(PoliticsOrder::AnswerUpheaval {
                        answer: UpheavalAnswer::Yield,
                    }),
                    UpheavalAnswer::Yield.label(),
                    "door_open",
                    "Your government ends here. The campaign goes on.",
                )
                .or(outcome.take());
            });
        } else if let Some(t) = &p.transition {
            banner(ui, "scroll", INFO, "Provisional government", |ui| {
                note(
                    ui,
                    format!(
                        "The constitution is changing to {}.",
                        t.target.label().to_lowercase()
                    ),
                );
                if let Some(pending) = world
                    .player_country()
                    .constitution
                    .as_ref()
                    .and_then(|c| c.pending.as_ref())
                {
                    theme::meter(
                        ui,
                        1.0 - days_left(world, pending.decision_day) as f32
                            / (pending.decision_day.units() - pending.proposed_day.units()).max(1)
                                as f32,
                        INFO,
                        &format!(
                            "In force in {}",
                            span(days_left(world, pending.decision_day))
                        ),
                    );
                }
            });
        } else if let Some((kind, days)) = world.breaking_point(me) {
            let (title, text) = match kind {
                UpheavalKind::Coup => (
                    "Officers are plotting",
                    "Raise the mood of the security services to 36, or tighten your hold on the state.",
                ),
                UpheavalKind::Revolution => (
                    "The crisis cannot last",
                    "Bring unrest below 56: answer a movement, change ministers or widen the government.",
                ),
            };
            banner(ui, "siren", BAD, title, |ui| {
                note(ui, text);
                note(
                    ui,
                    if days == 0 {
                        "They could move any week.".to_string()
                    } else {
                        format!("Nobody is ready to move for another {}.", span(days))
                    },
                );
                let quote = Ok(Quote::default());
                if order_response(ui, "See the options", "arrow_right", &quote, Tone::Plain)
                    .clicked()
                {
                    self.view = if kind == UpheavalKind::Coup {
                        self.group = Some(GroupKind::Security);
                        View::Government
                    } else {
                        View::Streets
                    };
                }
            });
        }
        outcome = society::demand_banner(ui, content, world, p).or(outcome);
        if let Some(b) = &p.bill {
            if self.view != View::Laws {
                let odds = world.bill_odds(me).unwrap_or_default();
                let phases = world.bill_phases(me, b);
                let (rect, response) = row(ui, 40.0, "Bill under way", true);
                let painter = ui.painter();
                glyph(
                    painter,
                    rect.left_center() + Vec2::new(22.0, 0.0),
                    category_icon(b.law.category()),
                    18.0,
                    BRASS_BRIGHT,
                );
                let right = painter.text(
                    rect.right_center() - Vec2::new(10.0, 0.0),
                    Align2::RIGHT_CENTER,
                    format!("{}% · {}d", odds.advance, days_left(world, b.next_review)),
                    bold(14.0),
                    grade(odds.advance, 35, 55),
                );
                let room = right.left() - rect.left() - 50.0;
                line(
                    painter,
                    Pos2::new(rect.left() + 42.0, rect.center().y - 8.0),
                    Align2::LEFT_CENTER,
                    b.law.label(),
                    bold(14.0),
                    PARCHMENT,
                    room,
                );
                line(
                    painter,
                    Pos2::new(rect.left() + 42.0, rect.center().y + 9.0),
                    Align2::LEFT_CENTER,
                    phases[usize::from(b.phase)],
                    body(12.5),
                    MUTED,
                    room,
                );
                if response.on_hover_text("Open the bill.").clicked() {
                    self.view = View::Laws;
                }
            }
        } else if p.transition.is_none() && p.upheaval.is_none() && self.view == View::Government {
            let (rect, response) = row(ui, 34.0, "Propose a law", false);
            glyph(
                ui.painter(),
                rect.left_center() + Vec2::new(22.0, 0.0),
                "gavel",
                17.0,
                BRASS,
            );
            line(
                ui.painter(),
                rect.left_center() + Vec2::new(42.0, 0.0),
                Align2::LEFT_CENTER,
                "No bill under way. Pick your next law.",
                bold(13.5),
                PARCHMENT,
                rect.width() - 50.0,
            );
            if response.clicked() {
                self.view = View::Laws;
            }
        }
        outcome
    }

    // ---- Government ----------------------------------------------------------------

    fn government(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        p: &Polity,
    ) -> Option<Outcome> {
        let mut outcome = None;
        let clout = p.clout();
        for (title, inside) in [("In government", true), ("Outside", false)] {
            theme::section(ui, title);
            let mut groups: Vec<_> = p
                .groups
                .iter()
                .filter(|g| p.governs(g.kind) == inside)
                .collect();
            groups.sort_by_key(|g| std::cmp::Reverse(clout[g.kind as usize]));
            for g in groups {
                let chosen = self.group == Some(g.kind);
                let response = group_row(ui, world, g, clout[g.kind as usize], chosen);
                if response
                    .on_hover_ui(|ui| group_tip(ui, world, p, g.kind))
                    .clicked()
                {
                    self.group = (!chosen).then_some(g.kind);
                }
                if chosen {
                    outcome = group_actions(ui, content, world, p, g.kind).or(outcome);
                }
            }
        }
        theme::section(ui, "Tools of government");
        let elected = p.regime.competitive();
        let mut tools = vec![
            (
                PoliticsOrder::Broadcast,
                if elected {
                    "Public campaign"
                } else {
                    "Propaganda drive"
                },
                "television",
            ),
            (PoliticsOrder::SackMinisters, "Sack ministers", "door_open"),
        ];
        if elected {
            tools.push((
                PoliticsOrder::Inquiry,
                "Open an inquiry",
                "magnifying_glass_plus",
            ));
        } else {
            tools.push((
                PoliticsOrder::Succession,
                "Settle the succession",
                "crown_simple",
            ));
        }
        tools.push(if p.emergency() {
            (
                PoliticsOrder::Emergency { declare: false },
                "Lift the emergency",
                "dove",
            )
        } else {
            (
                PoliticsOrder::Emergency { declare: true },
                "State of emergency",
                "siren",
            )
        });
        let columns = action_columns(ui);
        grid(ui, &tools, columns, |ui, (order, label, icon)| {
            outcome = order_button(ui, content, world, act(order.clone()), label, icon)
                .or(outcome.take());
        });
        outcome
    }

    // ---- Laws ------------------------------------------------------------------------

    fn laws(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        p: &Polity,
    ) -> Option<Outcome> {
        let me = &world.player;
        let mut outcome = None;
        if let Some(b) = &p.bill {
            outcome = bill_card(ui, content, world, b);
        }
        theme::section(ui, "The statute book");
        let columns = ((ui.available_width() / 176.0) as usize).clamp(2, 4);
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(5.0);
            grid(ui, LawCategory::ALL, columns, |ui, category| {
                let law = p.law(*category);
                let chosen = self.category == Some(*category);
                let wanted = p
                    .movements
                    .iter()
                    .any(|m| !m.defending && m.law.category() == *category);
                let (rect, response) = row(ui, 44.0, category.label(), chosen);
                let painter = ui.painter();
                let ink = if chosen { BRASS_BRIGHT } else { BRASS };
                glyph(
                    painter,
                    rect.left_center() + Vec2::new(19.0, 0.0),
                    category_icon(*category),
                    17.0,
                    ink,
                );
                let room = rect.width() - 42.0;
                line(
                    painter,
                    Pos2::new(rect.left() + 36.0, rect.top() + 14.0),
                    Align2::LEFT_CENTER,
                    category.label(),
                    body(12.0),
                    MUTED,
                    room,
                );
                line(
                    painter,
                    Pos2::new(rect.left() + 36.0, rect.top() + 30.0),
                    Align2::LEFT_CENTER,
                    law.label(),
                    bold(13.0),
                    PARCHMENT,
                    room,
                );
                if wanted {
                    painter.circle_filled(rect.right_top() + Vec2::new(-9.0, 9.0), 4.0, WARN);
                }
                if response
                    .on_hover_ui(|ui| {
                        ui.set_max_width(300.0);
                        ui.label(
                            RichText::new(law.label())
                                .font(display(16.0))
                                .color(BRASS_BRIGHT),
                        );
                        note(ui, law.definition().text);
                        if wanted {
                            ui.colored_label(WARN, "A movement wants this changed.");
                        }
                        if let Some(day) = p.phasing.get(category) {
                            note(
                                ui,
                                format!("Phased in: full benefits from {}.", short_date(*day)),
                            );
                        }
                    })
                    .clicked()
                {
                    self.category = (!chosen).then_some(*category);
                    self.law = None;
                }
            });
        });
        if let Some(category) = self.category {
            theme::section(ui, category.label());
            note(ui, category.text());
            for d in category.laws() {
                let current = p.law(category) == d.law;
                let chosen = self.law == Some(d.law);
                if law_row(ui, content, world, d, current, chosen) && !current {
                    self.law = (!chosen).then_some(d.law);
                }
                if chosen && !current {
                    outcome = law_card(ui, content, world, me, d).or(outcome);
                }
            }
        } else {
            note(ui, "Choose a field to compare its laws.");
        }
        outcome
    }

    // ---- Streets ---------------------------------------------------------------------

    fn streets(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        p: &Polity,
    ) -> Option<Outcome> {
        let me = &world.player;
        let mut outcome = None;
        ladder(ui, world, p);
        theme::section(ui, "Movements");
        if p.movements.is_empty() {
            empty(
                ui,
                "megaphone",
                "Nobody is organising against the law today.",
            );
        }
        for m in &p.movements {
            outcome = movement_card(ui, content, world, m).or(outcome);
            ui.add_space(2.0);
        }
        theme::section(ui, "Calm the country");
        let elected = p.regime.competitive();
        let mut tools = vec![(PoliticsOrder::SackMinisters, "Sack ministers", "door_open")];
        if elected {
            tools.push((
                PoliticsOrder::Inquiry,
                "Open an inquiry",
                "magnifying_glass_plus",
            ));
        } else {
            tools.push((PoliticsOrder::Broadcast, "Propaganda drive", "television"));
        }
        tools.push(if p.emergency() {
            (
                PoliticsOrder::Emergency { declare: false },
                "Lift the emergency",
                "dove",
            )
        } else {
            (
                PoliticsOrder::Emergency { declare: true },
                "State of emergency",
                "siren",
            )
        });
        let columns = action_columns(ui);
        grid(ui, &tools, columns, |ui, (order, label, icon)| {
            outcome = order_button(ui, content, world, act(order.clone()), label, icon)
                .or(outcome.take());
        });
        if p.unrest_history.len() > 1 {
            theme::section(ui, "The last years");
            history(ui, p);
        }
        if !p.records.is_empty() {
            theme::section(ui, "Recent politics");
            for r in p.records.iter().rev().take(8) {
                ui.horizontal(|ui| {
                    // One column of dates, so the news starts on one line.
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(74.0, 18.0), Sense::hover());
                    ui.painter().text(
                        rect.left_center(),
                        Align2::LEFT_CENTER,
                        short_date(r.day),
                        bold(12.5),
                        FAINT,
                    );
                    ui.add(
                        egui::Label::new(RichText::new(&r.text).font(body(13.5)).color(PARCHMENT))
                            .wrap(),
                    );
                });
            }
        }
        let _ = me;
        outcome
    }
}
