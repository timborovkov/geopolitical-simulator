use crate::{screens::kit::*, theme};
use eframe::egui::{self, Ui};
use sim_core::*;
use std::collections::BTreeMap;
#[derive(Default)]
pub struct Panel {
    settings: BTreeMap<RegionId, (i32, u32, i32)>,
    territorial_target: Option<TerritorialForm>,
    contested_territorial: bool,
    requisitions: BTreeMap<RegionId, i64>,
}
pub fn tier(tier: &RegionalTier) -> &'static str {
    match tier {
        RegionalTier::Region => "Regional",
        RegionalTier::Municipality => "Municipal",
        RegionalTier::AutonomousJurisdiction => "Autonomous jurisdiction",
    }
}
fn region_name(name: &str) -> String {
    let mut words = name.split(' ');
    if words.next() != Some("Authored") {
        return name.to_owned();
    }
    institution_name(&words.skip(1).collect::<Vec<_>>().join(" "))
        .replace(" budget authority", " government")
}
impl Panel {
    pub fn show(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Action> {
        let rules = content.subnational.as_ref()?;
        let charter = rules.charter(&world.player)?;
        let c = world.player_country();
        let state = c.subnational.as_ref()?;
        let mut action = None;
        ui.lead(
            match world
                .territorial_form_at(content, &world.player, world.day)
                .ok()?
            {
                TerritorialForm::Federation => "Federal territorial charter",
                TerritorialForm::DecentralizedUnitary => "Decentralized unitary charter",
                TerritorialForm::DelegatedUnitary => {
                    "Unitary charter with delegated administration"
                }
            },
        );
        entry(
            ui,
            "Held by local government",
            exact(c.regional_protected_cash().0),
            theme::INFO,
        );
        entry(
            ui,
            "Free for national decisions",
            exact(c.available_cash().0),
            theme::GOOD,
        );
        ui.fine("Local governments keep their share of tax, and you cannot spend it. They buy local services with it. You can offer grants for more. These are budget areas invented for the scenario, not real regional borders.");
        if let Some(command) = self.show_territorial(ui, content, world) {
            action = Some(command);
        }
        for original in &charter.regions {
            let mandate = world
                .regional_mandate_at(content, &world.player, &original.id, world.day)
                .ok()?;
            let local = state
                .regions
                .iter()
                .find(|r| r.id == mandate.id)
                .expect("region");
            let settings = self.settings.entry(mandate.id.clone()).or_insert((
                2,
                30,
                (local.service_level + 1).min(8),
            ));
            Drawer::new(format!("{} · {}",region_name(&mandate.name),if mandate.autonomous_services {"Autonomous services"} else {"Delegated services"})).id_salt(&mandate.id.0).icon("house").aside(theme::money(local.cash.0),theme::MUTED).show(ui,|ui| {
                entry(ui,"Share of the population",format!("{:.0}%",mandate.population_share_bps.units_i64() as f64/100.0),theme::PARCHMENT);
                entry(ui,"Share of income tax",format!("{:.0}%",mandate.tax_entitlement_bps.units_i64() as f64/100.0),theme::PARCHMENT);
                entry(ui,"Service level",local.service_level.to_string(),theme::PARCHMENT).on_hover_text("Yearly spending in points of GDP, scaled to its population.");
                entry(ui,"Cash in hand",exact(local.cash.0),theme::PARCHMENT).on_hover_text(format!("Received {} in tax and spent {} so far.",exact(local.tax_received.0),exact(local.base_spent.0)));
                if let Some(last)=&local.last {entry(ui,"Last day: tax received",exact(last.tax_receipts.0),theme::GOOD);entry(ui,"Last day: services bought",exact(last.paid_base.0+last.paid_supplement.0),if last.paid_base.0<last.requested_base.0 {theme::BAD} else {theme::PARCHMENT}).on_hover_text(format!("Wanted {}, paid {}, plus {} from grants.",exact(last.requested_base.0),exact(last.paid_base.0),exact(last.paid_supplement.0)));}
                for order in state.orders.iter().filter(|o|o.region==mandate.id && matches!(o.status,RegionalOrderStatus::Pending|RegionalOrderStatus::Implementing)) {
                    ui.line(format!("Order #{} · {:?} · decided {} · fee {}m · held {}m · grant left {}m",order.id.0,order.status,theme::long_date(order.decision_day),order.paid_administration.0,order.escrow.0,order.remaining.0));
                    if order.status==RegionalOrderStatus::Pending && ui.button(format!("Withdraw order #{}",order.id.0)).clicked() {action=Some(Action::CancelRegionalOrder {order:order.id});}
                    if order.status==RegionalOrderStatus::Implementing {ui.line(format!("Grant running: {}m a day until {}. You cannot take it back.",order.daily_supplement.0,theme::long_date(order.end_day.expect("term"))));}
                }
                ui.lead("Offer a grant");
                ui.horizontal_wrapped(|ui| {ui.label("Extra service levels");ui.add(egui::DragValue::new(&mut settings.0).range(1..=3));ui.label("for days");ui.add(egui::DragValue::new(&mut settings.1).range(30..=180));});
                let kind=RegionalOrderKind::Grant {boost:settings.0,days: sim_core::DaySpan::new(settings.1)};
                match world.preview_regional_order(content,&world.player,&mandate.id,&kind) {
                    Ok(preview)=>{
                        entry(ui,"Fee, paid now",exact(preview.fee.0),theme::WARN);
                        entry(ui,"Grant, held until they answer",exact(preview.principal.0),theme::PARCHMENT);
                        entry(ui,"They answer on",theme::long_date(preview.decision_day),theme::PARCHMENT);
                        entry(ui,"They would spend",format!("{} a day until {}",exact(preview.daily_supplement.0),theme::long_date(preview.end_day.expect("term"))),theme::PARCHMENT);
                        ui.fine("If they refuse, you get the grant back but not the fee. Once accepted, a grant outlasts your government.");
                        if ui.button("Offer grant").clicked() {action=Some(Action::RegionalOrder {region:mandate.id.clone(),kind});}
                    }
                    Err(reason)=>{ui.line(format!("Cannot offer: {reason}"));}
                }
                if let Some(rule) = content.territorial.as_ref().and_then(|r|r.requisition.as_ref()) {
                    Drawer::new("Seize local funds").icon("fist").id_salt(("requisition",&mandate.id.0)).show(ui,|ui| {
                        callout(ui,theme::WARN,"This breaks their charter. Grants stay protected.");
                        requirement(ui,"Backing of the elite",c.elite_support,rule.elite_threshold);
                        requirement(ui,"Backing of the council",c.council_support,rule.council_threshold);
                        price(ui,&[("Public approval",rule.approval_cost),("Support in the legislature",rule.legislative_cost),("Backing of the elite",rule.elite_cost),("Backing of the council",rule.council_cost)]);
                        entry(ui,"Before you can do it again",format!("{} days",rule.cooldown_days.units()),theme::PARCHMENT);
                        let amount=self.requisitions.entry(mandate.id.clone()).or_insert(1);
                        ui.horizontal(|ui|{ui.label("Amount");ui.add(egui::DragValue::new(amount).range(1..=local.cash.0.max(1)).suffix("M"));});
                        match world.preview_regional_requisition(content,&world.player,&mandate.id,Money(*amount)) {
                            Ok(p)=>{entry(ui,"You gain",exact(p.amount.0),theme::GOOD);entry(ui,"Fee",exact(p.fee.0),theme::WARN);if ui.button("Seize the funds").clicked(){action=Some(Action::RequisitionRegionalFunds{region:mandate.id.clone(),amount:p.amount});}}
                            Err(reason)=>{ui.line(format!("Cannot requisition: {reason}"));}
                        }
                    });
                }
                if mandate.autonomous_services {ui.line("It sets its own service level. You can offer grants, not orders.");}
                else {
                    ui.lead("Order a service level");
                    ui.horizontal_wrapped(|ui| {ui.label("New level");ui.add(egui::DragValue::new(&mut settings.2).range(0..=8));});
                    let kind=RegionalOrderKind::Directive {level:settings.2};
                    match world.preview_regional_order(content,&world.player,&mandate.id,&kind) {
                        Ok(preview)=>{entry(ui,"Fee",exact(preview.fee.0),theme::WARN);entry(ui,"Decision",theme::long_date(preview.decision_day),theme::PARCHMENT);if ui.button("Order this level").on_hover_text("They can only buy what their own cash covers.").clicked() {action=Some(Action::RegionalOrder {region:mandate.id.clone(),kind});}}
                        Err(reason)=>{ui.line(format!("Cannot order: {reason}"));}
                    }
                }
            });
        }
        Drawer::new("Past regional orders").icon("clock").show(ui,|ui| {
            if state.orders.is_empty() {ui.line("None yet.");}
            for order in state.orders.iter().rev() {ui.line(format!("#{} · {} · {:?} · {:?} · review {} · administration {}m · grant principal/spent/remaining {}/{}/{}m · escrow {}m",order.id.0,order.region.0,order.kind,order.status,theme::long_date(order.decision_day),order.paid_administration.0,order.principal.0,order.spent.0,order.remaining.0,order.escrow.0));}
        });
        action
    }
    fn show_territorial(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
    ) -> Option<Action> {
        let rules = content.territorial.as_ref()?;
        let state = world.player_country().territorial.as_ref()?;
        let mut action = None;
        Drawer::new("Change how power is shared").icon("scales").show(ui,|ui| {
            ui.line("Move between central control and federation. Taking away local rights also needs approval from public-service households, and compensation.");
            let target=self.territorial_target.get_or_insert(TerritorialForm::Federation);
            egui::ComboBox::from_id_salt("territorial-target").selected_text(target.label()).show_ui(ui,|ui| {
                for template in &rules.templates {ui.selectable_value(target,template.form.clone(),format!("{} · {}% collected tax",template.form.label(),template.tax_pool_bps.units_i64()/100));}
            });
            ui.checkbox(&mut self.contested_territorial,"Force it through");
            let route=rules.route(self.contested_territorial);
            if let Ok(route)=route {let c=world.player_country();
                ui.lead("You need");
                if !self.contested_territorial && world.governing_rules(content,&world.player).is_ok_and(|g|g.route==DecisionRoute::Legislature) {
                    requirement(ui,"Support in the legislature",c.legislative_support,route.legislative_threshold);
                } else {
                    requirement(ui,"Backing of the elite",c.elite_support,route.elite_threshold);
                }
                requirement(ui,"Backing of the council",c.council_support,route.council_threshold);
                requirement(ui,"Public approval",c.approval,route.approval_threshold);
                ui.lead("It costs");
                entry(ui,"Time to decide",format!("{} days",route.days),theme::PARCHMENT);
                price(ui,&[("Public approval",route.approval_cost),("Support in the legislature",route.legislative_cost),("Backing of the elite",route.elite_cost),("Backing of the council",route.council_cost)]);
}
            match world.preview_territorial_reform(content,&world.player,target,self.contested_territorial) {
                Ok(p)=>{entry(ui,"Pay now",exact(p.upfront.0),theme::WARN);entry(ui,"Hold in reserve",exact(p.reserved.0),theme::PARCHMENT).on_hover_text(format!("Administration {} in all, compensation {} to {} local governments.",exact(p.admin_cost.0),exact(p.compensations.iter().map(|r|r.amount.0).sum::<i64>()),p.compensations.len()));if theme::primary_button(ui,true,"Propose reform").on_hover_text(format!("Decided on {}",theme::long_date(p.decision_day))).clicked(){action=Some(Action::ReformTerritory{target:target.clone(),contested:self.contested_territorial});}}
                Err(reason)=>{ui.line(format!("Cannot reform: {reason}"));}
            }
            for record in state.reforms.iter().rev(){ui.line(format!("#{} · {} to {} · {:?} · decided {} · paid {}m · held {}m",record.id.0,record.from.label(),record.target.label(),record.status,theme::long_date(record.decision_day),record.paid_admin.0,record.reserved.0));if record.status==TerritorialReformStatus::Pending&&ui.button(format!("Withdraw reform #{}",record.id.0)).clicked(){action=Some(Action::WithdrawTerritorialReform{request:record.id});}}
            for claim in state.requisitions.iter().rev(){ui.line(format!("{} · seizure #{} · {} · {}m taken · fee {}m",theme::long_date(claim.day),claim.id.0,claim.region.0,claim.amount.0,claim.fee.0));}
        });
        action
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn territorial_preview_shows_costs_and_waits_for_explicit_submission_at_two_scales() {
        for scale in [1.0, 1.4] {
            let mut content = Content::from_json(include_str!(
                "../../../data/synthetic-territorial-test.json"
            ))
            .unwrap();
            let route = &mut content.territorial.as_mut().unwrap().lawful;
            route.elite_threshold = 50;
            route.council_threshold = 40;
            let world = World::new(&content, CountryId("COR".into()), 17).unwrap();
            let hash = world.hash();
            let mut panel = Panel::default();
            let ctx = crate::screens::kit::themed_context();
            ctx.set_zoom_factor(scale);
            ctx.style_mut(|s| s.animation_time = 0.0);
            let input = egui::RawInput {
                focused: true,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1440.0 / scale, 940.0 / scale),
                )),
                ..Default::default()
            };
            let mut action = None;
            let draw = |panel: &mut Panel, action: &mut Option<Action>, input: egui::RawInput| {
                ctx.run(input, |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        *action = panel.show_territorial(ui, &content, &world);
                    });
                })
            };
            let position = |o: &egui::FullOutput, label: &str| {
                o.shapes
                    .iter()
                    .find_map(|s| match &s.shape {
                        egui::Shape::Text(t) if t.galley.text() == label => {
                            let p = t.pos + t.galley.size() / 2.0;
                            assert!(s.clip_rect.contains(p));
                            Some(p)
                        }
                        _ => None,
                    })
                    .unwrap_or_else(|| panic!("Missing {label}"))
            };
            let output = draw(&mut panel, &mut action, input.clone());
            let header = position(&output, "Change how power is shared");
            for pressed in [true, false] {
                let mut click = input.clone();
                click.events = vec![
                    egui::Event::PointerMoved(header),
                    egui::Event::PointerButton {
                        pos: header,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ];
                draw(&mut panel, &mut action, click);
            }
            let output = draw(&mut panel, &mut action, input.clone());
            assert!(action.is_none());
            assert_eq!(world.hash(), hash);
            assert!(
                output
                    .shapes
                    .iter()
                    .any(|s| matches!(&s.shape,egui::Shape::Text(t) if t.galley.text() == "400M"))
            );
            let button = position(&output, "Propose reform");
            for pressed in [true, false] {
                let mut click = input.clone();
                click.events = vec![
                    egui::Event::PointerMoved(button),
                    egui::Event::PointerButton {
                        pos: button,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ];
                draw(&mut panel, &mut action, click);
            }
            assert_eq!(
                action,
                Some(Action::ReformTerritory {
                    target: TerritorialForm::Federation,
                    contested: false
                })
            );
            assert_eq!(world.hash(), hash);
        }
    }
    #[test]
    fn a_local_grant_preview_requires_an_explicit_order_and_shows_its_separate_fee_and_escrow() {
        for scale in [1.0, 1.4] {
            let content = Content::from_json(include_str!(
                "../../../data/synthetic-subnational-test.json"
            ))
            .unwrap();
            let mut world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
            let original = world.hash();
            let mut panel = Panel::default();
            let ctx = crate::screens::kit::themed_context();
            ctx.set_zoom_factor(scale);
            ctx.style_mut(|style| style.animation_time = 0.0);
            let input = egui::RawInput {
                focused: true,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1440.0 / scale, 940.0 / scale),
                )),
                ..Default::default()
            };
            let mut action = None;
            let draw = |panel: &mut Panel,
                        action: &mut Option<Action>,
                        world: &World,
                        input: egui::RawInput| {
                ctx.run(input, |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        *action = panel.show(ui, &content, world);
                    });
                })
            };
            let position = |output: &egui::FullOutput, label: &str| {
                output
                    .shapes
                    .iter()
                    .find_map(|shape| match &shape.shape {
                        egui::Shape::Text(text) if text.galley.text() == label => {
                            let point = text.pos + text.galley.size() / 2.0;
                            assert!(shape.clip_rect.contains(point));
                            Some(point)
                        }
                        _ => None,
                    })
                    .unwrap_or_else(|| {
                        panic!(
                            "Missing {label}: {:?}",
                            output
                                .shapes
                                .iter()
                                .filter_map(|shape| match &shape.shape {
                                    egui::Shape::Text(text) => Some(text.galley.text()),
                                    _ => None,
                                })
                                .collect::<Vec<_>>()
                        )
                    })
            };
            let output = draw(&mut panel, &mut action, &world, input.clone());
            let header = position(
                &output,
                "Fictional AUR provincial authority · Autonomous services",
            );
            for pressed in [true, false] {
                let mut click = input.clone();
                click.events = vec![
                    egui::Event::PointerMoved(header),
                    egui::Event::PointerButton {
                        pos: header,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ];
                draw(&mut panel, &mut action, &world, click);
            }
            let output = draw(&mut panel, &mut action, &world, input.clone());
            assert!(action.is_none());
            assert_eq!(world.hash(), original);
            assert!(output.shapes.iter().any(|shape|matches!(&shape.shape,egui::Shape::Text(text) if text.galley.text() == "90M")));
            let button = position(&output, "Offer grant");
            for pressed in [true, false] {
                let mut click = input.clone();
                click.events = vec![
                    egui::Event::PointerMoved(button),
                    egui::Event::PointerButton {
                        pos: button,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ];
                draw(&mut panel, &mut action, &world, click);
            }
            assert_eq!(world.hash(), original);
            assert_eq!(
                action,
                Some(Action::RegionalOrder {
                    region: RegionId("region:AUR:province".into()),
                    kind: RegionalOrderKind::Grant {
                        boost: 2,
                        days: sim_core::DaySpan::new(30)
                    }
                })
            );
            world.issue(&content, action.take().unwrap()).unwrap();
            world.advance(&content, sim_core::DaySpan::new(14)).unwrap();
            let expected = world.hash();
            let output = draw(&mut panel, &mut action, &world, input);
            assert!(action.is_none());
            assert_eq!(world.hash(), expected);
            assert!(output.shapes.iter().any(|shape|matches!(&shape.shape,egui::Shape::Text(text) if text.galley.text().contains("Grant running: 3M a day"))));
            assert!(!output.shapes.iter().any(|shape|matches!(&shape.shape,egui::Shape::Text(text) if text.galley.text().starts_with("Withdraw order #"))));
        }
    }
}
