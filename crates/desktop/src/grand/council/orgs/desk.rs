//! The drafting table: a new organisation with a name, a charter and founders.
use super::page::article_row;
use super::votes::country_box;
use super::*;

pub(super) struct Desk {
    draft: OrgDraft,
    named: bool,
    guest: Option<String>,
    /// The most willing founders for a draft, kept while the draft stays the same.
    likely: Option<(String, Vec<(i32, String)>)>,
}
impl Default for Desk {
    fn default() -> Self {
        Self {
            draft: OrgDraft {
                name: String::new(),
                purpose: String::new(),
                field: OrgField::Political,
                emblem: OrgEmblem::Bridge,
                scope: OrgScope::World,
                charter: vec![OrgArticle::Consultation],
                rule: OrgRule::Qualified,
                dues: 0,
                founders: vec![],
            },
            named: false,
            guest: None,
            likely: None,
        }
    }
}
fn proposal_name(content: &Content, me: &CountryId, field: OrgField) -> String {
    let noun = match field {
        OrgField::Security => "Security Pact",
        OrgField::Economic => "Trade Partnership",
        OrgField::Political => "Forum",
    };
    format!("{} {noun}", name_of(content, &me.0))
}
impl Desk {
    pub fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
        open: &mut bool,
    ) -> Option<Outcome> {
        let me = &world.player;
        let d = &mut self.draft;
        if material::text_button(ui, true, "All organisations", 13.5).clicked() {
            *open = false;
            return None;
        }
        if !self.named {
            d.name = proposal_name(content, me, d.field);
        }
        ui.horizontal(|ui| {
            emblem(ui, 58.0, d.emblem);
            ui.vertical(|ui| {
                caption(ui, "Name");
                let edit = ui.add(
                    egui::TextEdit::singleline(&mut d.name)
                        .char_limit(48)
                        .font(bold(15.0))
                        .desired_width(ui.available_width() - 14.0),
                );
                self.named |= edit.changed();
            });
        });
        ui.horizontal(|ui| {
            caption(ui, "Purpose");
            ui.add(
                egui::TextEdit::singleline(&mut d.purpose)
                    .char_limit(160)
                    .hint_text("What is it for?")
                    .desired_width(ui.available_width() - 14.0),
            );
        });
        tabs(
            ui,
            &mut d.field,
            &OrgField::ALL
                .iter()
                .map(|f| (*f, f.label()))
                .collect::<Vec<_>>(),
        );
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(3.0, 3.0);
            for e in OrgEmblem::ALL {
                let (rect, response) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
                response.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::WidgetType::RadioButton,
                        true,
                        d.emblem == *e,
                        e.label(),
                    )
                });
                if d.emblem == *e {
                    ui.painter().rect_filled(rect, 1.0, BRASS_DIM);
                } else if response.hovered() {
                    ui.painter().rect_filled(rect, 1.0, RAISED_HOVER);
                }
                paint_emblem(ui.painter(), rect.center(), 12.5, *e);
                if response.on_hover_text(e.label()).clicked() {
                    d.emblem = *e;
                }
            }
        });
        theme::section(ui, "Charter");
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            let mut drop = None;
            for (i, a) in d.charter.iter().enumerate() {
                let width = ui.available_width();
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.scope(|ui| {
                        ui.set_max_width(width - 40.0);
                        article_row(ui, *a, org_color(d.emblem), None, None);
                    });
                    let (rect, response) =
                        ui.allocate_exact_size(Vec2::new(32.0, 38.0), Sense::click());
                    let label = format!("Strike {}", a.label().to_lowercase());
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &label)
                    });
                    let color = if response.hovered() { BAD } else { MUTED };
                    ui.painter().rect_filled(rect, 1.0, ROW);
                    glyph(ui.painter(), rect.center(), "close", 14.0, color);
                    if response.on_hover_text(label).clicked() {
                        drop = Some(i);
                    }
                });
            }
            if let Some(i) = drop {
                d.charter.remove(i);
            }
        });
        if d.charter.len() < ORG_MAX_ARTICLES {
            egui::ComboBox::from_id_salt("desk-article")
                .width(ui.available_width() - 14.0)
                .selected_text("Add an article")
                .show_ui(ui, |ui| {
                    for a in OrgArticle::ALL {
                        if !a.at_founding() || d.charter.contains(a) {
                            continue;
                        }
                        let response = ui.selectable_label(false, a.label()).on_hover_ui(|ui| {
                            ui.set_max_width(280.0);
                            note(ui, a.effect());
                            note(ui, format!("In return: {}", a.duty().to_lowercase()));
                        });
                        if response.clicked() {
                            d.charter.push(*a);
                        }
                    }
                });
        } else {
            note(ui, "The charter is full. More can follow later by vote.");
        }
        caption(ui, "How members decide");
        let rules: Vec<_> = OrgRule::ALL.iter().map(|r| (*r, r.label())).collect();
        tabs(ui, &mut d.rule, &rules);
        note(
            ui,
            format!(
                "{} Changes to the charter need everybody{}.",
                d.rule.text(),
                if d.rule == OrgRule::Leader {
                    ", you alone excepted"
                } else {
                    ""
                }
            ),
        );
        ui.columns(2, |cells| {
            caption(&mut cells[0], "Open to");
            egui::ComboBox::from_id_salt("desk-scope")
                .width(cells[0].available_width() - 14.0)
                .selected_text(d.scope.label())
                .show_ui(&mut cells[0], |ui| {
                    for s in OrgScope::ALL {
                        ui.selectable_value(&mut d.scope, *s, s.label());
                    }
                });
            caption(&mut cells[1], "Contributions");
            egui::ComboBox::from_id_salt("desk-dues")
                .width(cells[1].available_width() - 14.0)
                .selected_text(org_dues_text(d.dues))
                .show_ui(&mut cells[1], |ui| {
                    for level in 0..=3 {
                        ui.selectable_value(&mut d.dues, level, org_dues_text(level));
                    }
                });
        });
        theme::section(ui, "Founders");
        let mut leave = None;
        for (i, code) in d.founders.iter().enumerate() {
            let a = world.org_founder_answer(content, d, me, code);
            let name = name_of(content, code);
            let (rect, response) = row(ui, 28.0, &name, false);
            let p = ui.painter();
            let y = rect.center().y;
            paint_flag(
                ui.ctx(),
                p,
                Rect::from_center_size(Pos2::new(rect.left() + 20.0, y), Vec2::new(24.0, 17.0)),
                code,
            );
            let (word, color) = if a.accepted() {
                ("Would sign", GOOD)
            } else {
                ("Would refuse", BAD)
            };
            let tag = line(
                p,
                Pos2::new(rect.right() - 8.0, y),
                Align2::RIGHT_CENTER,
                &format!("{word} {}", theme::signed(i64::from(a.score()))),
                bold(13.0),
                color,
                130.0,
            );
            line(
                p,
                Pos2::new(rect.left() + 40.0, y),
                Align2::LEFT_CENTER,
                &name,
                body(13.5),
                PARCHMENT,
                tag.left() - rect.left() - 46.0,
            );
            let response = response.on_hover_ui(|ui| {
                acceptance_ui(ui, &a);
                note(ui, "Press to take it off the list.");
            });
            if response.clicked() {
                leave = Some(i);
            }
        }
        if let Some(i) = leave {
            d.founders.remove(i);
        }
        // Countries that fit the draft, the most willing first in the short list.
        let options: Vec<String> = state
            .nations
            .keys()
            .map(|c| c.0.clone())
            .chain(state.minors.keys().filter(|c| !world.is_dual(c)).cloned())
            .filter(|c| *c != me.0 && !d.founders.contains(c))
            .filter(|c| World::org_scope_covers_draft(content, d, c))
            .collect();
        let key = format!(
            "{}{:?}{:?}{:?}{:?}{}",
            world.day.units(),
            d.charter,
            d.field,
            d.scope,
            d.rule,
            d.dues
        );
        if self.likely.as_ref().is_none_or(|l| l.0 != key) {
            let mut list: Vec<(i32, String)> = options
                .iter()
                .map(|c| (world.org_founder_answer(content, d, me, c), c))
                .filter(|(a, _)| a.accepted())
                .map(|(a, c)| (a.score(), c.clone()))
                .collect();
            list.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
            list.truncate(24);
            self.likely = Some((key, list));
        }
        let willing: Vec<&(i32, String)> = (self.likely.iter().flat_map(|l| &l.1))
            .filter(|(_, c)| !d.founders.contains(c))
            .take(12)
            .collect();
        if d.founders.len() < 14 && !willing.is_empty() {
            caption(ui, "Would sign today");
            let mut add = None;
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                for (score, code) in willing {
                    let name = name_of(content, code);
                    let (rect, response) =
                        ui.allocate_exact_size(Vec2::new(33.0, 23.0), Sense::click());
                    paint_flag(ui.ctx(), ui.painter(), rect, code);
                    let tip = format!(
                        "{name}: {}. Press to add.",
                        theme::signed(i64::from(*score))
                    );
                    if response.on_hover_text(tip).clicked() {
                        add = Some(code.clone());
                    }
                }
            });
            d.founders.extend(add);
        }
        if d.founders.len() < 14
            && let Some(code) = country_box(ui, content, &options, &mut self.guest, "desk-founder")
            && theme::primary_button(ui, true, &format!("Ask {}", name_of(content, &code)))
                .clicked()
        {
            d.founders.push(code);
        }
        ui.add_space(6.0);
        let action = order(OrgOrder::Found { draft: d.clone() });
        if let Err(why) = world.strategy_quote(content, me, &action) {
            note(ui, why);
        }
        let pressed =
            prime_order_button(ui, content, world, action, "Sign the charter", "signature");
        if pressed.is_some() {
            *self = Self::default();
            *open = false;
        }
        pressed
    }
}
