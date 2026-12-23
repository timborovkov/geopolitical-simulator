//! Coverage by country, networks, officers on the spot and operations.
use super::*;

pub(super) fn operation_icon(kind: OperationKind) -> &'static str {
    match kind {
        OperationKind::StealTechnology => "cpu",
        OperationKind::InfluencePolitics => "chats",
        OperationKind::Sabotage => "bomb",
        OperationKind::LeakScandal => "newspaper",
        OperationKind::SupportMovement => "fist",
        OperationKind::UncoverNetworks => "fingerprint",
        OperationKind::TapCommunications => "ear",
        OperationKind::RecruitInsider => "key",
        OperationKind::Disinformation => "envelope",
        OperationKind::ForgeEvidence => "signature",
        OperationKind::ExtractDefector => "exit",
        OperationKind::ArmRebels => "crosshair",
        OperationKind::SupportCoup => "crown",
        OperationKind::DoubleAgent => "swap",
    }
}
impl Office {
    pub(super) fn abroad(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
    ) -> Option<Outcome> {
        let me = &world.player;
        let mine: Vec<&SpyNetwork> = state
            .statecraft
            .networks
            .iter()
            .filter(|n| &n.owner == me)
            .collect();
        if self.target.is_none() {
            self.target = mine.first().map(|n| n.target.clone());
        }
        let mut outcome = None;
        if let Some(target) = self
            .target
            .clone()
            .filter(|t| state.nations.contains_key(t))
        {
            theme::card(ui, |ui| {
                outcome = self.country(ui, content, world, state, &target);
            });
        }
        theme::section(ui, &format!("Networks {}/{MAX_NETWORKS}", mine.len()));
        note(
            ui,
            if mine.len() < MAX_NETWORKS {
                "The bars show how much you see of each country. Recruit agents where you want to see more."
            } else {
                "All your people are busy. Close a network to open another."
            },
        );
        let mut others: Vec<(i32, &CountryId)> = state
            .nations
            .keys()
            .filter(|c| *c != me)
            .map(|c| (world.coverage(me, c), c))
            .collect();
        others.sort_by_key(|(v, c)| {
            (
                world.network(me, c).is_none(),
                std::cmp::Reverse(*v),
                name_of(content, &c.0),
            )
        });
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            for (coverage, code) in others {
                let name = name_of(content, &code.0);
                let marked = self.target.as_ref() == Some(code);
                let (rect, response) = row(ui, 34.0, &format!("Coverage of {name}"), marked);
                let response = response.on_hover_text(format!(
                    "You see {coverage}% of what goes on there. A figure beside the bar marks your own network."
                ));
                let p = ui.painter();
                let y = rect.center().y;
                paint_flag(
                    ui.ctx(),
                    p,
                    Rect::from_center_size(Pos2::new(rect.left() + 26.0, y), Vec2::new(30.0, 22.5)),
                    &code.0,
                );
                let width = (rect.width() * 0.34).clamp(70.0, 170.0);
                let bar = Rect::from_x_y_ranges(
                    rect.right() - width - 10.0..=rect.right() - 10.0,
                    y - 9.0..=y + 9.0,
                );
                theme::paint_meter(
                    p,
                    bar,
                    coverage as f32 / 100.0,
                    coverage_color(coverage),
                    &format!("{coverage}%"),
                );
                let mut left = bar.left() - 14.0;
                if world.network(me, code).is_some() {
                    glyph(p, Pos2::new(left, y), "detective", 15.0, INFO);
                    left -= 18.0;
                }
                line(
                    p,
                    Pos2::new(rect.left() + 50.0, y),
                    Align2::LEFT_CENTER,
                    &name,
                    bold(14.0),
                    PARCHMENT,
                    left - rect.left() - 54.0,
                );
                if response.clicked() {
                    self.target = Some(code.clone());
                    self.operation = None;
                }
            }
        });
        outcome
    }
    fn country(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
        target: &CountryId,
    ) -> Option<Outcome> {
        let me = &world.player;
        heading(ui, content, target);
        let coverage = world.coverage(me, target);
        reasons(
            ui,
            "What you see of this country",
            &format!("{coverage}%"),
            coverage_color(coverage),
            &world.coverage_parts(me, target),
        );
        reports::figures(ui, world, target);
        let mut outcome = None;
        let Some(n) = world.network(me, target) else {
            ui.add_space(4.0);
            let growth: i32 = world.network_growth(me, target).iter().map(|p| p.1).sum();
            note(
                ui,
                format!(
                    "No network here. One would grow about {} a month.",
                    growth.max(1)
                ),
            );
            return prime_order_button(
                ui,
                content,
                world,
                craft(StatecraftOrder::BuildNetwork {
                    target: target.clone(),
                }),
                "Recruit agents",
                "detective",
            );
        };
        ui.add_space(4.0);
        let response = theme::meter(
            ui,
            n.strength as f32 / 100.0,
            INFO,
            &format!("Strength {}", n.strength),
        );
        let growth = world.network_growth(me, target);
        response.on_hover_ui(|ui| {
            ui.set_max_width(290.0);
            let total: i32 = growth.iter().map(|g| g.1).sum();
            reasons(
                ui,
                "Growth each month",
                &theme::signed(i64::from(total.max(1))),
                BRASS_BRIGHT,
                &growth,
            );
            note(
                ui,
                format!(
                    "Large networks grow slower. At {INSIGHT_AT} you can read their cabinet's private position."
                ),
            );
        });
        outcome = self.resident(ui, content, world, state, target).or(outcome);
        let busy = state
            .statecraft
            .operations
            .iter()
            .find(|o| &o.owner == me && &o.target == target);
        if let Some(o) = busy {
            let total = o.ready.units().saturating_sub(o.started.units()).max(1);
            let left = days_left(world, o.ready);
            caption(ui, &format!("Operation: {}", o.kind.label()));
            theme::meter(
                ui,
                1.0 - left as f32 / total as f32,
                BRASS,
                &format!("{}: {} left", o.stage(world.day).label(), span(left)),
            );
            note(
                ui,
                format!(
                    "{}% chance of success, {}% chance of being caught.",
                    o.chance, o.exposure
                ),
            );
            outcome = confirm_order_button(
                ui,
                content,
                world,
                intel(IntelligenceOrder::Abort {
                    target: target.clone(),
                }),
                "Call it off",
                "close",
                "What it cost is lost.",
            )
            .or(outcome);
        } else {
            outcome = self.operations(ui, content, world, target).or(outcome);
        }
        confirm_order_button(
            ui,
            content,
            world,
            craft(StatecraftOrder::CloseNetwork {
                target: target.clone(),
            }),
            "Close the network",
            "exit",
            "Years of patient work are lost.",
        )
        .or(outcome)
    }
    fn resident(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
        target: &CountryId,
    ) -> Option<Outcome> {
        let me = &world.player;
        let e = &state.statecraft.espionage;
        if let Some(o) = e.resident(me, target) {
            bullet(
                ui,
                "user",
                BRASS,
                &format!(
                    "{}, skill {}, as: {}",
                    o.name,
                    o.skill,
                    o.cover.label().to_lowercase()
                ),
            );
            return order_button(
                ui,
                content,
                world,
                intel(IntelligenceOrder::RecallOfficer { officer: o.id }),
                "Bring the officer home",
                "house",
            );
        }
        let free: Vec<&Officer> = e
            .officers
            .iter()
            .filter(|o| &o.owner == me && o.free(world.day))
            .collect();
        let Some(first) = free.first() else {
            note(ui, "No officer runs this network. Nobody is free to go.");
            return None;
        };
        caption(ui, "Send an officer");
        let mut chosen = self
            .officer
            .filter(|id| free.iter().any(|o| o.id == *id))
            .unwrap_or(first.id);
        let names: Vec<(u64, String)> = free
            .iter()
            .map(|o| (o.id, format!("{} ({})", o.name, o.skill)))
            .collect();
        let options: Vec<(u64, &str)> = names.iter().map(|(i, n)| (*i, n.as_str())).collect();
        tabs(ui, &mut chosen, &options);
        self.officer = Some(chosen);
        let mut cover = self.cover.unwrap_or(Cover::Diplomat);
        let covers: Vec<(Cover, &str)> = Cover::ALL.iter().map(|c| (*c, c.label())).collect();
        tabs(ui, &mut cover, &covers);
        self.cover = Some(cover);
        note(ui, format!("{}.", cover.text()));
        order_button(
            ui,
            content,
            world,
            intel(IntelligenceOrder::PostOfficer {
                officer: chosen,
                target: target.clone(),
                cover,
            }),
            "Send this officer",
            "airplane",
        )
    }
    /// Choose the work first, then see the odds with their reasons, then give the order.
    fn operations(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        target: &CountryId,
    ) -> Option<Outcome> {
        let me = &world.player;
        caption(ui, "Plan an operation");
        let mut approach = self.approach.unwrap_or(SpyApproach::Steady);
        let plan = |operation, approach| {
            intel(IntelligenceOrder::Plan {
                target: target.clone(),
                operation,
                approach,
            })
        };
        grid(ui, OperationKind::ALL, action_columns(ui), |ui, kind| {
            let quote = world.strategy_quote(content, me, &plan(*kind, approach));
            let tone = if self.operation == Some(*kind) {
                Tone::Prime
            } else {
                Tone::Plain
            };
            if order_response(ui, kind.label(), operation_icon(*kind), &quote, tone).clicked() {
                self.operation = (self.operation != Some(*kind)).then_some(*kind);
            }
        });
        let kind = self.operation?;
        note(ui, format!("{}.", kind.text()));
        let ways: Vec<(SpyApproach, &str)> =
            SpyApproach::ALL.iter().map(|a| (*a, a.label())).collect();
        tabs(ui, &mut approach, &ways);
        self.approach = Some(approach);
        note(ui, format!("{}.", approach.text()));
        let mut odds = world.operation_reasons(me, target, kind);
        let (good, bad) = approach.change();
        for (list, v) in [(&mut odds.success, good), (&mut odds.exposure, bad)] {
            if v != 0 {
                list.push(("How it is prepared".into(), v));
            }
        }
        reasons(
            ui,
            "Chance of success",
            &format!("{}%", odds.chance()),
            GOOD,
            &odds.success,
        );
        reasons(
            ui,
            "Chance of being caught",
            &format!("{}%", odds.caught()),
            BAD,
            &odds.exposure,
        );
        note(
            ui,
            format!(
                "Even if nobody is caught, there is a {}% chance that they suspect you: −5 opinion and trust.",
                world.suspicion_chance(odds.caught(), target)
            ),
        );
        let pressed = prime_order_button(
            ui,
            content,
            world,
            plan(kind, approach),
            "Give the order",
            operation_icon(kind),
        );
        if pressed.is_some() {
            self.operation = None;
        }
        pressed
    }
}
