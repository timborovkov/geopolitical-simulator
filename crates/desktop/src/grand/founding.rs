//! A party of your own, partners for the next vote, and parties the law forbids.
//! Part of the My party view.
use super::elections::{buttons, odds_tip, order, party_color};
use super::*;

/// The colours a founder can pick, in the order of `PARTY_COLORS`.
pub(super) const SWATCHES: [Color32; 8] = [
    Color32::from_rgb(196, 62, 58),
    Color32::from_rgb(222, 132, 62),
    Color32::from_rgb(226, 190, 78),
    Color32::from_rgb(104, 164, 88),
    Color32::from_rgb(74, 168, 160),
    Color32::from_rgb(78, 128, 214),
    Color32::from_rgb(146, 108, 196),
    Color32::from_rgb(206, 112, 152),
];

#[derive(Default)]
pub(super) struct Founder {
    pub(super) open: bool,
    with: Option<Wing>,
    course: Option<PartyCourse>,
    name: u8,
    color: u8,
    /// Party picked from the list, for a joint list, a merger or the police.
    pub(super) partner: Option<PartyId>,
}
fn course_text(course: PartyCourse) -> &'static str {
    match course {
        PartyCourse::Left => "Speaks for workers and farmers. Left on the economy.",
        PartyCourse::Centre => "Speaks for professionals and business. Moderate and liberal.",
        PartyCourse::Right => "Speaks for the faithful and the uniformed. Traditional.",
        PartyCourse::Green => "Speaks for civic movements. Green and very liberal.",
        PartyCourse::Protest => "Speaks for voters who reject the established parties.",
    }
}
impl Founder {
    pub(super) fn form(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        p: &Polity,
        x: &Party,
    ) -> Option<Outcome> {
        let me = &world.player;
        let elected = p.regime.competitive();
        if let Some(plan) = &p.elections.founding {
            theme::section(ui, "A party of your own");
            note(
                ui,
                format!(
                    "The founding congress meets in {}. The wings decide that day.",
                    span(days_left(world, plan.day))
                ),
            );
            return None;
        }
        if p.regime == Regime::AbsoluteMonarchy {
            return None;
        }
        theme::section(ui, "A party of your own");
        let label = if elected {
            "Found a new party"
        } else {
            "License a loyal party"
        };
        let (rect, response) = row(ui, 34.0, label, self.open);
        glyph(
            ui.painter(),
            rect.left_center() + Vec2::new(19.0, 0.0),
            "signature",
            16.0,
            BRASS_BRIGHT,
        );
        line(
            ui.painter(),
            rect.left_center() + Vec2::new(36.0, 0.0),
            Align2::LEFT_CENTER,
            label,
            bold(13.5),
            PARCHMENT,
            rect.width() - 46.0,
        );
        if response.clicked() {
            self.open = !self.open;
        }
        if !self.open {
            return None;
        }
        let course = *self.course.get_or_insert(PartyCourse::Centre);
        let mut outcome = None;
        theme::card(ui, |ui| {
            if elected {
                note(ui, "Who goes with you?");
                let mut options = vec![(None, "The government")];
                options.extend(
                    Wing::ALL
                        .iter()
                        .map(|w| (Some(*w), wing_name(&p.regime, *w))),
                );
                tabs(ui, &mut self.with, &options);
            } else {
                self.with = None;
                note(
                    ui,
                    "It may sit in the assembly but may not oppose the leadership.",
                );
            }
            ui.add_space(4.0);
            note(ui, "What does it stand for?");
            let mut pick = course;
            let options: Vec<_> = PartyCourse::ALL.iter().map(|c| (*c, c.label())).collect();
            tabs(ui, &mut pick, &options);
            self.course = Some(pick);
            note(ui, course_text(pick));
            ui.add_space(4.0);
            note(ui, "What is it called?");
            let names = world.founding_names(me, pick);
            if !names.iter().any(|(i, _)| *i == self.name) {
                self.name = names.first().map_or(0, |(i, _)| *i);
            }
            tabs(ui, &mut self.name, &names);
            ui.add_space(4.0);
            let taken = |c: usize| p.parties.iter().any(|x| x.color == Some(c as u8));
            if taken(usize::from(self.color)) {
                self.color = (0..SWATCHES.len()).find(|c| !taken(*c)).unwrap_or(0) as u8;
            }
            note(
                ui,
                format!("Colour: {}", PARTY_COLORS[usize::from(self.color)]),
            );
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(6.0);
                for (i, color) in SWATCHES.iter().enumerate().filter(|(i, _)| !taken(*i)) {
                    let (rect, response) =
                        ui.allocate_exact_size(Vec2::splat(26.0), Sense::click());
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, PARTY_COLORS[i])
                    });
                    ui.painter().circle_filled(rect.center(), 10.0, *color);
                    if usize::from(self.color) == i {
                        ui.painter().circle_stroke(
                            rect.center(),
                            12.0,
                            Stroke::new(2.0_f32, PARCHMENT),
                        );
                    }
                    if response.on_hover_text(PARTY_COLORS[i]).clicked() {
                        self.color = i as u8;
                    }
                }
            });
            if elected {
                ui.add_space(4.0);
                for wing in Wing::ALL {
                    let odds = world.founding_odds(me, self.with, pick, *wing);
                    theme::meter(
                        ui,
                        odds as f32 / 100.0,
                        grade(odds, 35, 60),
                        &format!("{}: {odds}% follow", wing_name(&p.regime, *wing)),
                    )
                    .on_hover_ui(|ui| {
                        odds_tip(
                            ui,
                            "They follow you",
                            odds,
                            &world.founding_reasons(me, self.with, pick, *wing),
                        );
                    });
                }
                let share = world.founding_share(me, self.with, pick);
                note(
                    ui,
                    format!(
                        "About {share}% of {} would come along. The rest goes into opposition. You stay in office, for now.",
                        x.name
                    ),
                );
            }
            let name = names
                .iter()
                .find(|(i, _)| *i == self.name)
                .map_or("a party", |(_, n)| *n);
            outcome = confirm_order_button(
                ui,
                content,
                world,
                order(PartyOrder::Found {
                    with: self.with,
                    course: pick,
                    name: self.name,
                    color: self.color,
                }),
                &format!("Found {name}"),
                "signature",
                if elected {
                    "There is no way back into the old party, and no second try for five years."
                } else {
                    "Even a loyal party can encourage demands for more freedom."
                },
            );
        });
        outcome
    }
    /// What can be done with the party picked from the list.
    pub(super) fn dealings(
        &self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        own: &Party,
        x: &Party,
    ) -> Option<Outcome> {
        let me = &world.player;
        let party = x.id.clone();
        let mut outcome = None;
        theme::card(ui, |ui| {
            if x.standing == PartyStanding::Underground {
                note(ui, "Its members meet and publish in secret.");
                let list = [
                    (
                        PartyOrder::License {
                            party: party.clone(),
                        },
                        "Give it a licence",
                        "door_open",
                    ),
                    (PartyOrder::Raid { party }, "Send the police", "shield_star"),
                ];
                outcome = buttons(ui, content, world, &list);
                return;
            }
            if x.standing == PartyStanding::Loyal {
                note(ui, "It exists only with the government's permission.");
                return;
            }
            note(
                ui,
                format!("Common ground with you: {} of 100.", own.closeness(x)),
            );
            if let Some(l) = world.joint_list(me, &x.id) {
                let other = world.party_name(content, me, l.other(&x.id));
                note(
                    ui,
                    format!("Stands on one list with {other} at the next election."),
                );
            }
            for (odds, what, title, reasons) in [
                (
                    world.list_odds(me, &own.id, &x.id),
                    "a joint list",
                    "They agree to a list",
                    world.list_reasons(me, &own.id, &x.id),
                ),
                (
                    world.merge_odds(me, &own.id, &x.id),
                    "a merger",
                    "They agree to merge",
                    world.merge_reasons(me, &own.id, &x.id),
                ),
            ] {
                theme::meter(
                    ui,
                    odds as f32 / 100.0,
                    grade(odds, 35, 60),
                    &format!("{odds}% chance they accept {what}"),
                )
                .on_hover_ui(|ui| odds_tip(ui, title, odds, &reasons));
            }
            let list = PartyOrder::JointList {
                party: party.clone(),
            };
            outcome = order_button(
                ui,
                content,
                world,
                order(list),
                "Offer a joint list",
                "handshake",
            );
            outcome = confirm_order_button(
                ui,
                content,
                world,
                order(PartyOrder::Merge { party }),
                "Offer a merger",
                "users_three",
                "You gain their voters and seats, and also their internal disputes.",
            )
            .or(outcome.take());
        });
        outcome
    }
}
/// Who runs the regions, as chips.
pub(super) fn governments(ui: &mut Ui, content: &Content, world: &World, p: &Polity) {
    let me = &world.player;
    let held = &p.elections.regions_held;
    if held.is_empty() {
        return;
    }
    let (ours, all) = world.regional_balance(me);
    let next = p
        .elections
        .next(ElectedOffice::Regional)
        .map_or_else(String::new, |d| {
            format!(" They vote next on {}.", theme::long_date(d))
        });
    note(
        ui,
        format!("Regional governments: {ours} of {all} are led by your coalition.{next}"),
    );
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(4.0);
        for (area, party) in world.vote_regions(me).iter().zip(held) {
            chip(ui, "map_pin", area.name, party_color(p, party)).on_hover_text(format!(
                "Run by {}. Regional governments lend a party their local machinery.",
                world.party_name(content, me, party)
            ));
        }
    });
}
