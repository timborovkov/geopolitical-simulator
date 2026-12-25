//! Trade as politics: sanctions in force, the sanctions window, deals and reliance.
use super::council::{caption, craft, two_lists};
use super::industry::{good_color, good_icon};
use super::*;

fn deal(order: TradeOrder) -> StrategyAction {
    StrategyAction::Trade(order)
}
fn measure_icon(m: SanctionMeasure) -> &'static str {
    match m {
        SanctionMeasure::Travel => "briefcase",
        SanctionMeasure::Arms => "bomb",
        SanctionMeasure::Technology => "cpu",
        SanctionMeasure::Finance => "vault",
        SanctionMeasure::Energy => "lightning",
        SanctionMeasure::FullTrade => "prohibit",
    }
}
pub(super) fn trade_article_icon(x: &TradeArticle) -> &'static str {
    match x {
        TradeArticle::TariffCut { .. } => "receipt",
        TradeArticle::ImportQuota { .. } => "percent",
        TradeArticle::SupplyContract { .. } => "boat",
        TradeArticle::FreeTrade => "handshake",
        TradeArticle::InvestmentProtection => "shield",
        TradeArticle::MostFavoured => "star",
    }
}
fn share(bps: i32) -> String {
    format!("{}.{:02}%", bps / 100, bps % 100)
}
/// A flag with a title and a quieter second line.
fn head(ui: &mut Ui, code: &str, title: &str, detail: &str) {
    ui.horizontal(|ui| {
        theme::flag(ui, code, 22.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.add(egui::Label::new(RichText::new(title).font(bold(15.0)).color(PARCHMENT)).wrap());
            note(ui, detail);
        });
    });
}
fn measures(ui: &mut Ui, case: &SanctionsCase) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        for m in &case.measures {
            chip(ui, measure_icon(*m), m.label(), WARN).on_hover_text(m.about());
        }
        if case.secondary {
            chip(ui, "users", "Presses others too", WARN)
                .on_hover_text("Countries that help to get round it are punished as well.");
        }
    });
}

// ---- The trade page ---------------------------------------------------------

/// Sanctions, deals, disputes and reliance of the player's government.
pub(super) fn page(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let me = &world.player;
    let s = world.trade_state()?;
    let mut outcome = None;
    for d in s.disputes.iter().filter(|d| &d.against == me) {
        outcome = dispute(ui, content, world, d).or(outcome);
    }
    for p in s.pending.iter().filter(|p| p.binds(me)) {
        outcome = waiting(ui, content, world, p).or(outcome);
    }

    theme::section(ui, "Sanctions against you");
    let mut any = false;
    for c in s.against(me) {
        any = true;
        outcome = suffered(ui, content, world, c).or(outcome);
    }
    if !any {
        note(ui, "No government holds sanctions against you.");
    }
    theme::section(ui, "Your sanctions");
    any = false;
    for c in s.imposed_by(me) {
        any = true;
        outcome = imposed(ui, content, world, c).or(outcome);
    }
    if !any {
        note(
            ui,
            "You hold none. Impose them from another power's diplomacy panel.",
        );
    }

    theme::section(ui, "Trade deals");
    let deals = world.trade_deals(me);
    if deals.is_empty() {
        note(
            ui,
            "None signed. Tariff cuts, contracts and free trade go on the treaty table of another power.",
        );
    }
    for t in deals {
        let other = t.other(me);
        theme::card(ui, |ui| {
            head(
                ui,
                &other.0,
                &format!("With {}", name_of(content, &other.0)),
                &format!("Runs for another {}.", span(days_left(world, t.expires))),
            );
            two_lists(
                ui,
                content,
                ("You receive", t.receives(me)),
                ("You give", t.gives(me)),
            );
            sectors(ui, world, other, t.gives(me), t.receives(me));
            outcome = order_button(
                ui,
                content,
                world,
                craft(StatecraftOrder::RenewTreaty { treaty: t.id }),
                "Renew",
                "check",
            )
            .or(outcome.take());
        });
    }

    theme::section(ui, "Whom you rely on");
    let rows = world.reliance(content, me);
    if rows.is_empty() {
        note(ui, "No single power could cut you off from anything vital.");
    }
    for d in rows.iter().take(8) {
        if reliance_row(ui, content, d, me) {
            outcome = Some(Outcome::OpenDiplomacy(d.seller.clone()));
        }
    }
    if !rows.is_empty() {
        note(ui, RELIANCE);
    }
    outcome
}
/// What the two figures of a reliance row mean.
const RELIANCE: &str =
    "Share of all that is used, and how long other sellers would need to step in.";
/// Industries that gain and lose at home.
fn sectors(
    ui: &mut Ui,
    world: &World,
    other: &CountryId,
    gives: &[TreatyArticle],
    gets: &[TreatyArticle],
) {
    let rows = world.deal_sectors(&world.player, other, gives, gets);
    if rows.is_empty() {
        return;
    }
    caption(ui, "Winners and losers at home");
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        for (good, v) in rows.iter().take(5) {
            chip(
                ui,
                good_icon(*good),
                &format!("{} {}", good.label(), signed_money(*v)),
                sign_color(*v),
            )
            .on_hover_text("Change in yearly sales of this industry.");
        }
    });
}
fn suffered(ui: &mut Ui, content: &Content, world: &World, c: &SanctionsCase) -> Option<Outcome> {
    let mut outcome = None;
    let view = world.sanctions_view(content, c);
    let them = name_of(content, &c.by.0);
    theme::card(ui, |ui| {
        // The stage speaks of whoever suffers, which here is the player.
        let stage = world
            .sanctions_stage(content, c)
            .replace("they are", "you are")
            .replace("they have", "you have");
        head(ui, &c.by.0, &format!("{them}: sanctions on you"), &stage);
        measures(ui, c);
        note(ui, format!("They want: {}.", c.demand.text(content)));
        note(
            ui,
            if view.target_loss == 0 {
                "Costs you nothing today.".into()
            } else {
                format!("Costs you {} a year today.", money(view.target_loss))
            },
        );
        let answers = [
            (SanctionsAnswer::Concede, "check"),
            (SanctionsAnswer::Retaliate, "prohibit"),
            (SanctionsAnswer::Substitute, "factory"),
            (SanctionsAnswer::WaitOut, "hourglass"),
        ];
        let columns = action_columns(ui);
        grid(ui, &answers, columns, |ui, (answer, icon)| {
            let action = deal(TradeOrder::AnswerSanctions {
                by: c.by.clone(),
                answer: *answer,
            });
            let label = match answer {
                SanctionsAnswer::Substitute => "Make it at home",
                other => other.label(),
            };
            let pressed = if *answer == SanctionsAnswer::Concede {
                confirm_order_button(
                    ui,
                    content,
                    world,
                    action,
                    label,
                    icon,
                    "Everyone will see that pressure works on you.",
                )
            } else {
                order_button(ui, content, world, action, label, icon)
            };
            outcome = pressed.or(outcome.take());
        });
    });
    outcome
}
fn imposed(ui: &mut Ui, content: &Content, world: &World, c: &SanctionsCase) -> Option<Outcome> {
    let mut outcome = None;
    theme::card(ui, |ui| {
        let them = name_of(content, &c.target.0);
        head(ui, &c.target.0, &them, &world.sanctions_stage(content, c));
        in_force(ui, content, world, c);
        ui.columns(2, |cells| {
            if order_response(
                &mut cells[0],
                "Open diplomacy",
                "handshake",
                &Ok(Quote::default()),
                Tone::Plain,
            )
            .clicked()
            {
                outcome = Some(Outcome::OpenDiplomacy(c.target.clone()));
            }
            outcome = lift_button(&mut cells[1], content, world, &c.target).or(outcome.take());
        });
    });
    outcome
}
fn lift_button(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    target: &CountryId,
) -> Option<Outcome> {
    order_button(
        ui,
        content,
        world,
        deal(TradeOrder::LiftSanctions {
            target: target.clone(),
        }),
        "Lift sanctions",
        "check",
    )
}
/// What one of the player's packages does today.
fn in_force(ui: &mut Ui, content: &Content, world: &World, c: &SanctionsCase) {
    let view = world.sanctions_view(content, c);
    measures(ui, c);
    note(ui, format!("Demand: {}.", c.demand.text(content)));
    theme::meter(
        ui,
        view.strength as f32 / 100.0,
        if view.strength >= 40 { GOOD } else { WARN },
        &format!("{}% of full effect", view.strength),
    )
    .on_hover_ui(|ui| {
        ui.set_max_width(270.0);
        note(ui, format!("In place: {}%.", c.bite / 10));
        note(
            ui,
            format!("They have learned to avoid {}%.", c.adapted / 10),
        );
        note(ui, format!("{}% gets round it.", view.leak));
        note(ui, format!("Impatience at home: {} of 100.", c.fatigue));
    });
    if view.target_loss == 0 && view.own_loss == 0 {
        note(ui, "Neither side feels a cost yet.");
    } else {
        note(
            ui,
            format!(
                "Costs them {} a year and you {}.",
                theme::dollars(view.target_loss),
                theme::dollars(view.own_loss)
            ),
        );
    }
    if !view.routes.is_empty() {
        let names: Vec<String> = view
            .routes
            .iter()
            .take(2)
            .map(|r| name_of(content, &r.0))
            .collect();
        note(ui, format!("Goods slip through {}.", names.join(" and ")));
    }
    if view.met {
        ui.label(
            RichText::new("They now do what you asked.")
                .font(bold(14.0))
                .color(GOOD),
        );
    }
}
fn dispute(ui: &mut Ui, content: &Content, world: &World, d: &TradeDispute) -> Option<Outcome> {
    let mut outcome = None;
    theme::card(ui, |ui| {
        head(
            ui,
            &d.by.0,
            &format!("Trade dispute with {}", name_of(content, &d.by.0)),
            &format!(
                "Over {}. Settle within {} or the treaty falls.",
                d.breach.text(),
                span(days_left(world, d.due))
            ),
        );
        ui.columns(2, |cells| {
            for (ui, (settlement, icon)) in cells.iter_mut().zip([
                (DisputeSettlement::Comply, "check"),
                (DisputeSettlement::Compensate, "coins"),
            ]) {
                outcome = order_button(
                    ui,
                    content,
                    world,
                    deal(TradeOrder::SettleDispute {
                        dispute: d.id,
                        settlement,
                    }),
                    settlement.label(),
                    icon,
                )
                .or(outcome.take());
            }
        });
    });
    outcome
}
/// A signed deal that a parliament still has to pass.
fn waiting(ui: &mut Ui, content: &Content, world: &World, p: &PendingDeal) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    let other = p.other(me);
    let (gives, gets) = p.sides(me);
    theme::card(ui, |ui| {
        head(
            ui,
            &other.0,
            &format!("Trade deal with {}", name_of(content, &other.0)),
            &format!("The vote is in {}.", span(days_left(world, p.vote_on))),
        );
        two_lists(ui, content, ("You receive", gets), ("You give", gives));
        sectors(ui, world, other, gives, gets);
        for v in &p.voters {
            let (gives, gets) = p.sides(v);
            let odds = world.approval_odds(content, v, p.other(v), gives, gets, p.rounds(v));
            let chance = World::approval_chance(&odds);
            let label = if v == me {
                format!("Your legislature: {chance}% likely")
            } else {
                format!("{}: {chance}% likely", name_of(content, &v.0))
            };
            theme::meter(
                ui,
                chance as f32 / 100.0,
                if chance >= 50 { GOOD } else { WARN },
                &label,
            )
            .on_hover_ui(|ui| acceptance_ui(ui, &odds));
        }
        ui.columns(2, |cells| {
            outcome = order_button(
                &mut cells[0],
                content,
                world,
                deal(TradeOrder::BackDeal { deal: p.id }),
                "Win votes",
                "megaphone",
            )
            .or(outcome.take());
            outcome = confirm_order_button(
                &mut cells[1],
                content,
                world,
                deal(TradeOrder::WithdrawDeal { deal: p.id }),
                "Drop the deal",
                "close",
                "They will remember that you walked away.",
            )
            .or(outcome.take());
        });
    });
    outcome
}
/// "Oil from Saudi Arabia, 34% of all you use". True when clicked.
fn reliance_row(ui: &mut Ui, content: &Content, d: &Dependence, me: &CountryId) -> bool {
    let theirs = &d.buyer != me;
    let other = if theirs { &d.buyer } else { &d.seller };
    let title = if theirs {
        format!("{} to {}", d.good.label(), name_of(content, &other.0))
    } else {
        format!("{} from {}", d.good.label(), name_of(content, &other.0))
    };
    let title = sim_core::with_articles(&title);
    let (rect, response) = row(ui, 34.0, &title, false);
    let p = ui.painter();
    let mid = rect.center().y;
    glyph(
        p,
        Pos2::new(rect.left() + 18.0, mid),
        good_icon(d.good),
        16.0,
        good_color(d.good),
    );
    let weight = d.of_need / 10;
    let color = if theirs {
        GOOD
    } else if weight >= 20 {
        BAD
    } else if weight >= 8 {
        WARN
    } else {
        MUTED
    };
    let value = p.text(
        Pos2::new(rect.right() - 8.0, mid),
        Align2::RIGHT_CENTER,
        format!("{weight}%, {} months", d.months),
        bold(13.0),
        color,
    );
    line(
        p,
        Pos2::new(rect.left() + 36.0, mid),
        Align2::LEFT_CENTER,
        &title,
        body(14.0),
        PARCHMENT,
        value.left() - rect.left() - 44.0,
    );
    response
        .on_hover_ui(|ui| {
            ui.set_max_width(280.0);
            let who = name_of(content, &d.buyer.0);
            note(
                ui,
                format!(
                    "{}% of all the {} used in {who}, and {}% of what it imports.",
                    weight,
                    d.good.lower(),
                    d.of_imports / 10
                ),
            );
            note(
                ui,
                format!(
                    "Other sellers would need about {} months to step in.",
                    d.months
                ),
            );
        })
        .clicked()
}

// ---- The sanctions window ----------------------------------------------------

/// A package being written against one government.
#[derive(Default)]
pub struct Window {
    target: Option<CountryId>,
    pub(super) open: bool,
    plan: Option<SanctionsPlan>,
}
impl Window {
    /// The pressure section's sanctions part: what is in force, and the window.
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        other: &CountryId,
    ) -> Option<Outcome> {
        let me = &world.player;
        let s = world.trade_state()?;
        if self.target.as_ref() != Some(other) {
            *self = Self {
                target: Some(other.clone()),
                ..Default::default()
            };
        }
        let mut outcome = None;
        if let Some(c) = s.case(other, me) {
            outcome = suffered(ui, content, world, c).or(outcome);
        }
        let mine = s.case(me, other);
        if let Some(c) = mine {
            theme::card(ui, |ui| {
                head(
                    ui,
                    &me.0,
                    "Your sanctions",
                    &world.sanctions_stage(content, c),
                );
                in_force(ui, content, world, c);
                outcome = lift_button(ui, content, world, other).or(outcome.take());
            });
        }
        let label = match (self.open, mine.is_some()) {
            (true, _) => "Close the sanctions window",
            (false, true) => "Change your sanctions",
            (false, false) => "Impose sanctions",
        };
        let ready = Ok(Quote::default());
        if order_response(ui, label, "prohibit", &ready, Tone::Plain).clicked() {
            self.open = !self.open;
        }
        if self.open {
            outcome = self.window(ui, content, world, other, mine).or(outcome);
        }
        outcome
    }
    fn window(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        other: &CountryId,
        standing: Option<&SanctionsCase>,
    ) -> Option<Outcome> {
        let me = &world.player;
        let plan = self.plan.get_or_insert_with(|| match standing {
            Some(c) => plan_of(c),
            None => opening_plan(content, world, other),
        });
        let mut outcome = None;
        theme::card(ui, |ui| {
            caption(ui, "Measures");
            for m in SanctionMeasure::ALL {
                let mut on = plan.measures.contains(m);
                if ui
                    .checkbox(&mut on, m.label())
                    .on_hover_text(m.about())
                    .changed()
                {
                    plan.measures.retain(|x| x != m);
                    if on {
                        plan.measures.push(*m);
                        plan.measures.sort();
                    }
                }
            }
            ui.checkbox(&mut plan.exempt, "Let food and medicine through")
                .on_hover_text("Without this, people go hungry and the world blames you.");
            ui.checkbox(&mut plan.secondary, "Press others not to help them")
                .on_hover_text("Less slips through, but their trading partners resent it.");

            caption(ui, "Reason and demand");
            let old = plan.reason;
            let proof = |r| world.sanction_evidence(content, me, other, r);
            let strength = |v: i32| match v {
                7.. => "strong case",
                4..=6 => "fair case",
                _ => "thin case",
            };
            picker(
                ui,
                "sanction-reason",
                &format!("{}: {}", plan.reason.label(), strength(proof(plan.reason))),
                |ui| {
                    for r in SanctionReason::ALL {
                        let label = format!("{}: {}", r.label(), strength(proof(*r)));
                        ui.selectable_value(&mut plan.reason, *r, label);
                    }
                },
            );
            let demands = world.sanction_demands(content, me, other, plan.reason);
            if standing.is_none()
                && (old != plan.reason || !demands.contains(&plan.demand))
                && let Some(first) = demands.first()
            {
                plan.demand = first.clone();
            }
            picker(ui, "sanction-demand", &plan.demand.text(content), |ui| {
                for d in &demands {
                    ui.selectable_value(&mut plan.demand, d.clone(), d.text(content));
                }
            });

            price(ui, content, world, other, plan);
            if standing.is_none() {
                partners(ui, content, world, other, plan);
            }
            let action = deal(TradeOrder::Sanction {
                target: other.clone(),
                plan: plan.clone(),
            });
            match world.strategy_quote(content, me, &action) {
                Ok(q) => {
                    for text in q
                        .lines
                        .iter()
                        .filter(|l| !l.contains("lose") && !l.contains("would"))
                    {
                        note(ui, text);
                    }
                }
                Err(reason) => note(ui, reason),
            }
            let label = if standing.is_some() {
                "Change the package"
            } else {
                "Announce the sanctions"
            };
            outcome = confirm_order_button(
                ui,
                content,
                world,
                action,
                label,
                "prohibit",
                "Trade lost this way is slow to come back.",
            );
        });
        if standing.is_some() {
            outcome = ask_others(ui, content, world, other).or(outcome);
        }
        if outcome.is_some() {
            self.plan = None;
            self.open = false;
        }
        outcome
    }
}
/// A light package with the best reason there is.
fn opening_plan(content: &Content, world: &World, other: &CountryId) -> SanctionsPlan {
    let me = &world.player;
    let (reason, _) = world.best_sanction_reason(content, me, other);
    SanctionsPlan {
        measures: vec![SanctionMeasure::Travel, SanctionMeasure::Arms],
        reason,
        demand: world
            .sanction_demands(content, me, other, reason)
            .into_iter()
            .next()
            .unwrap_or(SanctionDemand::Contain),
        with: vec![],
        exempt: true,
        secondary: false,
    }
}
fn picker(ui: &mut Ui, id: &str, chosen: &str, list: impl FnOnce(&mut Ui)) {
    egui::ComboBox::from_id_salt(id)
        .width((ui.available_width() - 12.0).max(60.0))
        .truncate()
        .selected_text(chosen)
        .show_ui(ui, list);
}
/// Full yearly price to both sides as two bars on one scale.
fn price(ui: &mut Ui, content: &Content, world: &World, other: &CountryId, plan: &SanctionsPlan) {
    let me = &world.player;
    let p = world.sanctions_price(content, me, other, &plan.measures, plan.exempt);
    caption(ui, "Price at full strength, a year");
    let top = p.target_bps.max(p.own_bps).max(10) as f32;
    for (who, amount, bps, color) in [
        (name_of(content, &other.0), p.target, p.target_bps, GOOD),
        ("You".to_owned(), p.own, p.own_bps, BAD),
    ] {
        theme::meter(
            ui,
            bps as f32 / top,
            color,
            &if amount == 0 {
                format!("{who}: next to nothing")
            } else {
                format!(
                    "{who}: {} ({} of the economy)",
                    theme::dollars(amount),
                    share(bps)
                )
            },
        );
    }
    if !p.goods.is_empty() {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
            for (good, v) in p.goods.iter().take(4) {
                chip(
                    ui,
                    good_icon(*good),
                    &format!("{} {}", good.label(), money(*v)),
                    good_color(*good),
                )
                .on_hover_text("Trade between you that would stop.");
            }
        });
    }
}
/// Who could be asked to act together, with their answer today.
fn partners(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    other: &CountryId,
    plan: &mut SanctionsPlan,
) {
    let list = world.sanction_partners(content, &world.player, other, plan);
    plan.with.retain(|c| list.iter().any(|(o, _)| o == c));
    if list.is_empty() {
        return;
    }
    caption(ui, "Ask others to join");
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        for (c, a) in list.iter().take(8) {
            let asked = plan.with.contains(c);
            let color = if a.accepted() {
                GOOD
            } else if a.score() >= -10 {
                WARN
            } else {
                MUTED
            };
            if chip(
                ui,
                if asked { "check" } else { "flag" },
                &name_of(content, &c.0),
                if asked { BRASS_BRIGHT } else { color },
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_ui(|ui| acceptance_ui(ui, a))
            .clicked()
            {
                if asked {
                    plan.with.retain(|x| x != c);
                } else {
                    plan.with.push(c.clone());
                }
            }
        }
    });
    let yes = list.iter().filter(|(_, a)| a.accepted()).count();
    note(
        ui,
        match yes {
            0 => "Nobody would join today. Point at a name to see why.".to_owned(),
            1 => "One government would join today.".to_owned(),
            n => format!("{n} governments would join today."),
        },
    );
}
/// Asking governments one at a time once the package is in force.
fn ask_others(ui: &mut Ui, content: &Content, world: &World, other: &CountryId) -> Option<Outcome> {
    let me = &world.player;
    let plan = plan_of(world.trade_state()?.case(me, other)?);
    let list = world.sanction_partners(content, me, other, &plan);
    let mut outcome = None;
    caption(ui, "Ask others to join");
    let top: Vec<CountryId> = list.into_iter().take(4).map(|(c, _)| c).collect();
    let columns = action_columns(ui);
    grid(ui, &top, columns, |ui, c| {
        outcome = order_button(
            ui,
            content,
            world,
            deal(TradeOrder::AskToJoin {
                target: other.clone(),
                partner: c.clone(),
                favour: false,
            }),
            &format!("Ask {}", name_of(content, &c.0)),
            "envelope",
        )
        .or(outcome.take());
    });
    outcome
}
/// Who could hurt whom between the player and one other power.
pub(super) fn between(ui: &mut Ui, content: &Content, world: &World, other: &CountryId) {
    let rows = world.dependencies(content, &world.player, other);
    if rows.is_empty() {
        return;
    }
    theme::section(ui, "Who needs whom");
    for d in rows.iter().take(5) {
        reliance_row(ui, content, d, &world.player);
    }
    note(ui, RELIANCE);
}
/// Closing the oil or gas tap together with other producers.
pub(super) fn fuel_tap(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    other: &CountryId,
) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    for good in [Good::Oil, Good::Gas] {
        let sells = world
            .national_industry(me)
            .is_some_and(|n| n.exported[good.index()] > 0);
        if !sells {
            continue;
        }
        let with: Vec<CountryId> = world
            .coalition_partners(content, me, other, good)
            .into_iter()
            .filter(|(_, a)| a.accepted())
            .take(4)
            .map(|(c, _)| c)
            .collect();
        if with.is_empty() {
            continue;
        }
        let names: Vec<String> = with.iter().map(|c| name_of(content, &c.0)).collect();
        outcome = confirm_order_button(
            ui,
            content,
            world,
            deal(TradeOrder::EnergyCoalition {
                target: other.clone(),
                good,
                with,
            }),
            &format!("Cut off their {} together", good.lower()),
            good_icon(good),
            "Customers are hard to win back.",
        )
        .or(outcome);
        note(ui, format!("{} would join.", names.join(", ")));
    }
    outcome
}

// ---- Alerts ------------------------------------------------------------------

pub(super) fn alerts(content: &Content, world: &World) -> Vec<alerts::Alert> {
    let me = &world.player;
    let Some(s) = world.trade_state() else {
        return vec![];
    };
    let mut out = vec![];
    let mut add = |icon, color, title: String, text: String, target| {
        out.push(alerts::Alert {
            icon,
            color,
            title,
            text,
            target,
        });
    };
    for d in s.disputes.iter().filter(|d| &d.against == me) {
        add(
            "gavel",
            WARN,
            "Trade dispute".into(),
            format!(
                "{} complains about {}. Settle within {} or the treaty falls.",
                name_of(content, &d.by.0),
                d.breach.text(),
                span(days_left(world, d.due))
            ),
            alerts::AlertTarget::Industry,
        );
    }
    for c in s.against(me).filter(|c| c.answer.is_none()) {
        add(
            "prohibit",
            WARN,
            format!("Sanctions by {}", name_of(content, &c.by.0)),
            format!(
                "They want: {}. Decide how to answer.",
                c.demand.text(content)
            ),
            alerts::AlertTarget::Diplomacy(c.by.clone()),
        );
    }
    for c in s.imposed_by(me) {
        if world.demand_met(content, me, &c.target, &c.demand) {
            let them = name_of(content, &c.target.0);
            add(
                "check",
                GOOD,
                "Sanctions have done their work".into(),
                format!("{them} does what you asked. You can lift them."),
                alerts::AlertTarget::Diplomacy(c.target.clone()),
            );
        }
    }
    for p in s.pending.iter().filter(|p| p.voters.contains(me)) {
        let (gives, gets) = p.sides(me);
        let odds = world.approval_odds(content, me, p.other(me), gives, gets, p.rounds(me));
        let chance = World::approval_chance(&odds);
        if chance < 60 {
            add(
                "scales",
                WARN,
                "Trade deal in doubt".into(),
                format!("The legislature passes it with {chance}% likelihood. Win votes for it."),
                alerts::AlertTarget::Industry,
            );
        }
    }
    out
}

#[cfg(test)]
mod tests;
