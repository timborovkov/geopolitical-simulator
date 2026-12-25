//! Relations between the player's government and the other major powers.
use super::power::{PARTS, hero, part_values, rank_of};
use super::*;
mod deal;
use super::council::{craft, demands};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Sort {
    #[default]
    Opinion,
    Power,
    Name,
}
/// The pages of one country, so that no page is a scroll of everything.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Desk {
    #[default]
    Treaties,
    Embassy,
    Intelligence,
    Pressure,
    Profile,
}
pub struct Diplomacy {
    sort: Sort,
    desk: Desk,
    goal: WarGoal,
    deal: deal::Deal,
    embassies: super::embassies::Desk,
    sanctions: super::trade::Window,
    /// Demands stay folded until the player looks for trouble.
    confront: bool,
}
impl Default for Diplomacy {
    fn default() -> Self {
        Self {
            sort: Sort::Opinion,
            desk: Desk::default(),
            goal: WarGoal::Humiliate,
            deal: Default::default(),
            embassies: Default::default(),
            sanctions: Default::default(),
            confront: false,
        }
    }
}
fn neutral(a: &CountryId, b: &CountryId) -> Relation {
    Relation {
        a: a.clone(),
        b: b.clone(),
        opinion: 0,
        pacts: vec![],
        sanctioned_by: None,
        truce_until: None,
        cooldown_until: None,
    }
}
impl Diplomacy {
    #[cfg(test)]
    pub(super) fn at(desk: Desk) -> Self {
        Self {
            desk,
            ..Self::default()
        }
    }
    /// The player's relations table, or the bilateral view of another power.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        selected: &CountryId,
    ) -> Option<Outcome> {
        let Some(state) = state(world) else {
            empty(
                ui,
                "handshake",
                "This campaign has no grand-strategy layer.",
            );
            return None;
        };
        if selected == &world.player || !state.nations.contains_key(selected) {
            self.table(ui, content, world, state)
        } else {
            self.bilateral(ui, content, world, state, selected)
        }
    }
    fn table(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
    ) -> Option<Outcome> {
        let me = &world.player;
        let ranking = world.power_ranking(content);
        let place =
            |id: &CountryId| rank_of(&ranking, id).map_or(usize::MAX, |(position, _)| position);
        if let Some(page) = self.embassies.page(ui, content, world) {
            return page;
        }
        theme::section(ui, "Relations with the powers");
        let count = |pact| state.partners(me, pact).len();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
            for (pact, one, many) in [
                (Pact::Alliance, "ally", "allies"),
                (Pact::Trade, "trade partner", "trade partners"),
                (
                    Pact::Nonaggression,
                    "non-aggression pact",
                    "non-aggression pacts",
                ),
                (Pact::Sanctions, "sanctions regime", "sanctions regimes"),
            ] {
                let n = count(pact);
                if n > 0 {
                    let (name, color) = pact_icon(pact);
                    chip(
                        ui,
                        name,
                        &format!("{n} {}", if n == 1 { one } else { many }),
                        color,
                    );
                }
            }
        });
        tabs(
            ui,
            &mut self.sort,
            &[
                (Sort::Opinion, "By opinion"),
                (Sort::Power, "By power"),
                (Sort::Name, "By name"),
            ],
        );
        let mut others: Vec<_> = state.nations.keys().filter(|c| *c != me).collect();
        match self.sort {
            Sort::Opinion => {
                others.sort_by_key(|c| (std::cmp::Reverse(state.opinion(me, c)), (*c).clone()));
            }
            Sort::Power => others.sort_by_key(|c| (place(c), (*c).clone())),
            Sort::Name => others.sort_by_key(|c| name_of(content, &c.0)),
        }
        let mut outcome = None;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            for other in others {
                let opinion = state.opinion(me, other);
                let name = name_of(content, &other.0);
                let war = state.at_war(me, other);
                let (rect, response) = row(ui, 36.0, &name, false);
                let p = ui.painter();
                let y = rect.center().y;
                if war {
                    p.rect_filled(
                        Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())),
                        0.0,
                        BAD,
                    );
                }
                paint_flag(
                    ui.ctx(),
                    p,
                    Rect::from_center_size(Pos2::new(rect.left() + 28.0, y), Vec2::new(32.0, 24.0)),
                    &other.0,
                );
                let name_width = (rect.width() * 0.26).clamp(92.0, 140.0);
                let left = rect.left() + 54.0;
                line(
                    p,
                    Pos2::new(left, rect.top() + 4.0),
                    Align2::LEFT_TOP,
                    &name,
                    bold(14.5),
                    PARCHMENT,
                    name_width,
                );
                let standing = if war {
                    "At war".to_owned()
                } else {
                    match rank_of(&ranking, other) {
                        Some((position, _)) => {
                            format!("{} power", ordinal(position))
                        }
                        None => opinion_word(opinion).to_owned(),
                    }
                };
                line(
                    p,
                    Pos2::new(left, rect.bottom() - 4.0),
                    Align2::LEFT_BOTTOM,
                    &standing,
                    body(12.0),
                    if war { BAD } else { MUTED },
                    name_width,
                );
                let icons = 88.0;
                let bar = Rect::from_x_y_ranges(
                    left + name_width + 6.0..=rect.right() - icons - 42.0,
                    y - 5.0..=y + 5.0,
                );
                opinion_bar(p, bar, opinion);
                p.text(
                    Pos2::new(bar.right() + 36.0, y),
                    Align2::RIGHT_CENTER,
                    theme::signed(i64::from(opinion)),
                    bold(14.0),
                    opinion_color(opinion),
                );
                let mut x = rect.right() - 13.0;
                let relation = state.relation(me, other);
                for pact in relation.map_or(&[][..], |r| &r.pacts).iter().rev() {
                    let (name, color) = pact_icon(*pact);
                    glyph(p, Pos2::new(x, y), name, 17.0, color);
                    x -= 21.0;
                }
                let response = response.on_hover_ui(|ui| {
                    ui.set_max_width(260.0);
                    ui.label(RichText::new(&name).font(display(16.0)).color(BRASS_BRIGHT));
                    ui.label(
                        RichText::new(format!(
                            "{} ({})",
                            opinion_word(opinion),
                            theme::signed(i64::from(opinion))
                        ))
                        .color(opinion_color(opinion)),
                    );
                    if let Some(relation) = relation {
                        for pact in &relation.pacts {
                            ui.label(pact.label());
                        }
                    }
                    note(ui, "Click to open diplomacy.");
                });
                if response.clicked() {
                    outcome = Some(Outcome::OpenDiplomacy(other.clone()));
                }
            }
        });
        outcome
    }
    fn bilateral(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
        other: &CountryId,
    ) -> Option<Outcome> {
        let me = &world.player;
        let ranking = world.power_ranking(content);
        let relation = state
            .relation(me, other)
            .cloned()
            .unwrap_or_else(|| neutral(me, other));
        let mut outcome = None;
        if material::text_button(ui, true, "< All powers", 13.0).clicked() {
            outcome = Some(Outcome::OpenDiplomacy(me.clone()));
        }
        hero(ui, content, world, other, rank_of(&ranking, other));
        gauge(ui, content, world, other, relation.opinion);
        status_chips(ui, content, world, state, other, &relation);
        deal::relationship(ui, content, world, state, other);

        tabs(
            ui,
            &mut self.desk,
            &[
                (Desk::Treaties, "Agreements"),
                (Desk::Embassy, "Embassy"),
                (Desk::Intelligence, "Intelligence"),
                (Desk::Pressure, "Pressure and war"),
                (Desk::Profile, "Profile"),
            ],
        );
        match self.desk {
            Desk::Treaties => {
                theme::section(ui, "Treaties");
                outcome = deal::treaties(ui, content, world, state, other).or(outcome);
                outcome = self.deal.show(ui, content, world, other).or(outcome);
                outcome = offers(ui, content, world, state, other, &relation).or(outcome);
                super::trade::between(ui, content, world, other);
                outcome = unions::between(ui, world, other).or(outcome);
                return outcome;
            }
            Desk::Embassy => {
                return self
                    .embassies
                    .section(ui, content, world, other)
                    .or(outcome);
            }
            Desk::Intelligence => {
                return super::intelligence::section(ui, content, world, other).or(outcome);
            }
            Desk::Profile => return profile(ui, content, world, state, other).or(outcome),
            Desk::Pressure => {}
        }
        let columns = action_columns(ui);

        theme::section(ui, "Pressure");
        let pressure = [
            (
                StrategyAction::Denounce {
                    target: other.clone(),
                },
                "Denounce",
                "megaphone",
            ),
            (
                StrategyAction::Destabilise {
                    target: other.clone(),
                },
                "Destabilise",
                "detective",
            ),
            if state.statecraft.is_rival(me, other) {
                (
                    craft(StatecraftOrder::EndRivalry {
                        target: other.clone(),
                    }),
                    "End the rivalry",
                    "dove",
                )
            } else {
                (
                    craft(StatecraftOrder::DeclareRivalry {
                        target: other.clone(),
                    }),
                    "Name them your rival",
                    "fire",
                )
            },
        ];
        grid(ui, &pressure, columns, |ui, (action, label, icon)| {
            outcome =
                order_button(ui, content, world, action.clone(), label, icon).or(outcome.take());
        });

        outcome = self.sanctions.show(ui, content, world, other).or(outcome);
        outcome = super::trade::fuel_tap(ui, content, world, other).or(outcome);

        let crisis = state
            .statecraft
            .crises
            .iter()
            .any(|c| c.leads(me).is_some() && c.leads(other).is_some());
        if crisis {
            note(
                ui,
                "You face each other in a crisis. Its moves are in the world council.",
            );
        } else if order_response(
            ui,
            if self.confront {
                "Hide demands"
            } else {
                "Press a demand"
            },
            "warning",
            &Ok(Quote::default()),
            Tone::Plain,
        )
        .clicked()
        {
            self.confront = !self.confront;
        }
        if self.confront && !crisis {
            outcome = demands(ui, content, world, other).or(outcome);
        }

        theme::section(ui, "War");
        casus::standing_alarm(ui, content, world, other);
        outcome = casus::old_peace(ui, content, world, other).or(outcome);
        outcome = self.war(ui, content, world, state, other).or(outcome);
        outcome
    }
    fn war(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
        other: &CountryId,
    ) -> Option<Outcome> {
        let me = &world.player;
        if let Some(war) = state.wars.iter().find(|w| w.opposes(me, other)) {
            note(
                ui,
                format!(
                    "{} since {}. Give orders in the military panel.",
                    war_name(content, war),
                    theme::long_date(war.started)
                ),
            );
            military::tug_of_war(ui, content, war, me);
            return None;
        }
        if let Some(forecast) = world.war_forecast(content, me, other) {
            forecast_ui(ui, content, me, other, &forecast);
            council::hesitant(ui, content, world, me, other);
        }
        tabs(
            ui,
            &mut self.goal,
            &[
                (WarGoal::Humiliate, "Humiliate"),
                (WarGoal::Reparations, "Reparations"),
                (WarGoal::Disarm, "Disarm"),
                (WarGoal::Client, "Client state"),
            ],
        );
        note(ui, goal_text(self.goal));
        casus::grounds(ui, content, world, other, self.goal);
        casus::alarm_forecast(ui, content, world, other, self.goal);
        let struck = casus::strikes(ui, content, world, other);
        confirm_order_button(
            ui,
            content,
            world,
            StrategyAction::DeclareWar {
                target: other.clone(),
                goal: self.goal,
            },
            "Declare war",
            "sword",
            &format!(
                "This starts a war with {}. Their allies may answer the call.",
                name_of(content, &other.0)
            ),
        )
        .or(struck)
    }
}
/// Standing offers beside the treaty table: pacts, aid and the envoy.
fn offers(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    state: &StrategyState,
    other: &CountryId,
    relation: &Relation,
) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    theme::section(ui, "Offers and agreements");
    let columns = action_columns(ui);
    let mut offers: Vec<(StrategyAction, String, &str, bool)> = vec![];
    for pact in [Pact::Trade, Pact::Nonaggression, Pact::Alliance] {
        let held = relation.pacts.contains(&pact);
        let target = other.clone();
        let (action, label) = if held {
            (
                StrategyAction::BreakPact { target, pact },
                match pact {
                    Pact::Alliance => "Break the alliance",
                    Pact::Trade => "End trade agreement",
                    _ => "Leave non-aggression pact",
                },
            )
        } else {
            (
                StrategyAction::ProposePact { target, pact },
                match pact {
                    Pact::Alliance => "Offer an alliance",
                    Pact::Trade => "Offer trade agreement",
                    _ => "Offer non-aggression pact",
                },
            )
        };
        offers.push((action, label.into(), pact_icon(pact).0, held));
    }
    offers.push((
        StrategyAction::SendAid {
            target: other.clone(),
        },
        "Send aid".into(),
        "heart",
        false,
    ));
    let posted = state
        .nations
        .get(me)
        .is_some_and(|n| n.envoys.iter().any(|e| e.target == other.0));
    offers.push(if posted {
        (
            StrategyAction::RecallEnvoy {
                target: other.0.clone(),
            },
            "Recall envoy".into(),
            "briefcase",
            false,
        )
    } else {
        (
            StrategyAction::AssignEnvoy {
                target: other.0.clone(),
            },
            "Post an envoy".into(),
            "briefcase",
            false,
        )
    });
    grid(
        ui,
        &offers,
        columns,
        |ui, (action, label, icon, breaking)| {
            let pressed = if *breaking {
                confirm_order_button(
                    ui,
                    content,
                    world,
                    action.clone(),
                    label,
                    icon,
                    "Other governments will remember this.",
                )
            } else {
                order_button(ui, content, world, action.clone(), label, icon)
            };
            outcome = pressed.or(outcome.take());
        },
    );
    outcome
}
/// What kind of power this is: its aims, its strength and its friends.
fn profile(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    state: &StrategyState,
    other: &CountryId,
) -> Option<Outcome> {
    let me = &world.player;
    let ranking = world.power_ranking(content);
    let mut outcome = None;
    theme::section(ui, "What they want");
    council::interests(ui, content, world, other);
    theme::section(ui, "Balance of power");
    comparison(ui, content, me, other, &ranking, world);
    note(
        ui,
        "Their forces are what your service believes. The rating of each power is public.",
    );
    outcome = super::finance::credit_card(ui, content, world, other).or(outcome);
    theme::section(ui, "Their circle");
    outcome = circle(ui, content, state, other).or(outcome);
    ui.add_space(4.0);
    if order_response(ui, "Show on map", "map", &Ok(Quote::default()), Tone::Plain).clicked() {
        outcome = Some(Outcome::FocusMap(other.0.clone()));
    }
    outcome
}
pub(crate) fn goal_text(goal: WarGoal) -> &'static str {
    match goal {
        WarGoal::Humiliate => "Win the argument in public and take their standing.",
        WarGoal::Reparations => "Make their treasury pay for the war. +4 infamy.",
        WarGoal::Disarm => "Force them to cut their armed forces. +6 infamy.",
        WarGoal::Client => {
            "Bind their government to yours. The hardest goal to enforce, and +14 infamy."
        }
    }
}
/// Both flags with the opinion scale between them.
fn gauge(ui: &mut Ui, content: &Content, world: &World, other: &CountryId, opinion: i32) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 58.0), Sense::hover());
    let p = ui.painter();
    let flag = Vec2::new(40.0, 30.0);
    let y = rect.center().y;
    for (x, code) in [
        (rect.left() + 24.0, &world.player.0),
        (rect.right() - 24.0, &other.0),
    ] {
        paint_flag(
            ui.ctx(),
            p,
            Rect::from_center_size(Pos2::new(x, y), flag),
            code,
        );
    }
    let bar = Rect::from_x_y_ranges(rect.left() + 62.0..=rect.right() - 62.0, y + 5.0..=y + 17.0);
    opinion_bar(p, bar, opinion);
    for (x, anchor, text) in [
        (bar.left(), Align2::LEFT_BOTTOM, "−100"),
        (bar.right(), Align2::RIGHT_BOTTOM, "+100"),
    ] {
        p.text(
            Pos2::new(x, bar.top() - 3.0),
            anchor,
            text,
            body(12.0),
            FAINT,
        );
    }
    p.text(
        Pos2::new(bar.center().x, bar.top() - 2.0),
        Align2::CENTER_BOTTOM,
        format!(
            "{}  {}",
            opinion_word(opinion),
            theme::signed(i64::from(opinion))
        ),
        display(18.0),
        opinion_color(opinion),
    );
    response.on_hover_text(format!(
        "How {} regards your government.",
        name_of(content, &other.0)
    ));
}
fn status_chips(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    state: &StrategyState,
    other: &CountryId,
    relation: &Relation,
) {
    let me = &world.player;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        let mut any = false;
        if state.at_war(me, other) {
            chip(ui, "sword", "At war", BAD);
            any = true;
        }
        for pact in &relation.pacts {
            let (name, color) = pact_icon(*pact);
            let text = match (pact, &relation.sanctioned_by) {
                (Pact::Sanctions, Some(by)) if by == me => "Under your sanctions".to_owned(),
                (Pact::Sanctions, Some(_)) => "Sanctioning you".to_owned(),
                _ => pact.label().to_owned(),
            };
            chip(ui, name, &text, color);
            any = true;
        }
        for (until, name, label, tip) in [
            (
                relation.truce_until,
                "peace",
                "Truce",
                "Neither side may declare war until the truce ends.",
            ),
            (
                relation.cooldown_until,
                "hourglass",
                "Talks paused",
                "Offers, aid and denunciations must wait.",
            ),
        ] {
            if let Some(day) = until.filter(|d| *d > world.day) {
                chip(
                    ui,
                    name,
                    &format!("{label}: {}", span(days_left(world, day))),
                    INFO,
                )
                .on_hover_text(tip);
                any = true;
            }
        }
        if let Some(nation) = state.nations.get(other)
            && let Some(lord) = &nation.overlord
        {
            chip(
                ui,
                "crown",
                &if lord == me {
                    "Your client state".to_owned()
                } else {
                    format!("Client of {}", name_of(content, &lord.0))
                },
                WARN,
            );
            any = true;
        }
        if let Some(rules) = rules(content) {
            if rules.adjacent(me, other) {
                chip(ui, "map", "Land border", MUTED);
                any = true;
            }
            if world.nuclear_estimate(me, other).rank == NuclearRank::Armed {
                chip(ui, "warning", "Nuclear power", WARN);
                any = true;
            }
        }
        if !any {
            note(ui, "No agreements in force.");
        }
    });
}
fn forecast_ui(
    ui: &mut Ui,
    content: &Content,
    me: &CountryId,
    other: &CountryId,
    forecast: &WarForecast,
) {
    let total = (forecast.attacker.believed + forecast.defender.believed).max(1);
    let share = forecast.attacker.believed as f32 / total as f32;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::hover());
    let p = ui.painter();
    let bar = Rect::from_min_max(
        Pos2::new(rect.left(), rect.bottom() - 16.0),
        rect.right_bottom(),
    );
    segments(
        p,
        bar,
        &[
            (share, Color32::from_rgb(92, 154, 214)),
            (1.0 - share, Color32::from_rgb(208, 92, 80)),
        ],
        1.0,
    );
    let side = |lead: &CountryId, allies: &[CountryId], right: bool| {
        let mut x = if right {
            rect.right() - 14.0
        } else {
            rect.left() + 14.0
        };
        for (i, code) in std::iter::once(lead)
            .chain(allies.iter().take(4))
            .enumerate()
        {
            let size = if i == 0 { 24.0 } else { 18.0 };
            paint_flag(
                ui.ctx(),
                p,
                Rect::from_center_size(
                    Pos2::new(x, rect.top() + 11.0),
                    Vec2::new(size, size * 0.75),
                ),
                &code.0,
            );
            x += if right { -25.0 } else { 25.0 };
        }
    };
    side(me, &forecast.attacker_allies, false);
    side(other, &forecast.defender_allies, true);
    p.text(
        Pos2::new(rect.center().x, rect.top() + 11.0),
        Align2::CENTER_CENTER,
        format!(
            "{} vs {}",
            forecast.attacker.text(),
            forecast.defender.text()
        ),
        bold(16.0),
        if share >= 0.55 {
            GOOD
        } else if share >= 0.45 {
            WARN
        } else {
            BAD
        },
    );
    let names = |list: &[CountryId]| {
        list.iter()
            .map(|c| name_of(content, &c.0))
            .collect::<Vec<_>>()
            .join(", ")
    };
    if !forecast.attacker_allies.is_empty() {
        note(
            ui,
            format!("Likely to join you: {}.", names(&forecast.attacker_allies)),
        );
    }
    if !forecast.defender_allies.is_empty() {
        note(
            ui,
            format!("Likely to join them: {}.", names(&forecast.defender_allies)),
        );
    }
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for text in &forecast.notes {
            note(ui, format!("· {text}"));
        }
    });
    ui.add_space(4.0);
}
/// Back-to-back bars for each part of the power score and each service.
pub(crate) fn comparison(
    ui: &mut Ui,
    content: &Content,
    me: &CountryId,
    other: &CountryId,
    ranking: &[PowerScore],
    world: &World,
) {
    // Branches show what the service believes; the text replaces the plain number.
    type Pair<'a> = (&'a str, &'a str, i32, i32, Option<String>, Color32);
    let mut lines: Vec<Pair> = vec![];
    if let (Some((_, mine)), Some((_, theirs))) = (rank_of(ranking, me), rank_of(ranking, other)) {
        for (i, (label, name, color)) in PARTS.into_iter().enumerate() {
            lines.push((
                label,
                name,
                part_values(&mine)[i],
                part_values(&theirs)[i],
                None,
                color,
            ));
        }
    }
    if let Some(mine) = state(world).and_then(|s| s.nations.get(me)) {
        for branch in Branch::ALL {
            let subject = match branch {
                Branch::Army => Subject::Army,
                Branch::Navy => Subject::Navy,
                Branch::Air => Subject::Air,
            };
            let Some(theirs) = world.estimate(other, subject) else {
                continue;
            };
            lines.push((
                branch.label(),
                branch_icon(*branch),
                mine.force(*branch),
                theirs.middle() as i32,
                Some(super::intelligence::range(&theirs, subject)),
                Color32::from_rgb(162, 160, 150),
            ));
        }
    }
    ui.horizontal(|ui| {
        theme::flag(ui, &me.0, 15.0);
        ui.label(RichText::new("You").font(bold(13.5)).color(PARCHMENT));
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            theme::flag(ui, &other.0, 15.0);
            ui.label(
                RichText::new(name_of(content, &other.0))
                    .font(bold(13.5))
                    .color(PARCHMENT),
            );
        });
    });
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for (index, (label, name, mine, theirs, words, color)) in lines.into_iter().enumerate() {
            if index == PARTS.len() {
                ui.add_space(5.0);
            }
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::hover());
            let p = ui.painter();
            let y = rect.center().y;
            let middle = 98.0;
            let side = (rect.width() - middle) / 2.0 - if words.is_some() { 62.0 } else { 38.0 };
            let top = mine.max(theirs).max(1) as f32;
            let tag = line(
                p,
                Pos2::new(rect.center().x + 9.0, y),
                Align2::CENTER_CENTER,
                label,
                body(13.0),
                MUTED,
                middle - 20.0,
            );
            glyph(p, Pos2::new(tag.left() - 11.0, y), name, 13.0, color);
            for (value, right) in [(mine, false), (theirs, true)] {
                let width = (side * value.max(0) as f32 / top).max(1.0);
                let edge = if right {
                    rect.center().x + middle / 2.0
                } else {
                    rect.center().x - middle / 2.0
                };
                let xs = if right {
                    edge..=edge + width
                } else {
                    edge - width..=edge
                };
                let bar = Rect::from_x_y_ranges(xs, y - 5.0..=y + 5.0);
                let ahead = (right && theirs > mine) || (!right && mine > theirs);
                gradient(
                    p,
                    bar,
                    if ahead {
                        color
                    } else {
                        color.gamma_multiply(0.55)
                    },
                    color.lerp_to_gamma(INK, if ahead { 0.4 } else { 0.65 }),
                );
                p.text(
                    Pos2::new(if right { rect.right() } else { rect.left() }, y),
                    if right {
                        Align2::RIGHT_CENTER
                    } else {
                        Align2::LEFT_CENTER
                    },
                    words
                        .clone()
                        .filter(|_| right)
                        .unwrap_or_else(|| value.to_string()),
                    bold(13.5),
                    if ahead { PARCHMENT } else { MUTED },
                );
            }
        }
    });
}
/// Allies, rivals and dependants of another power, as clickable flags.
fn circle(
    ui: &mut Ui,
    content: &Content,
    state: &StrategyState,
    other: &CountryId,
) -> Option<Outcome> {
    let mut outcome = None;
    let rivals: Vec<_> = state
        .nations
        .keys()
        .filter(|c| {
            *c != other
                && (state.at_war(c, other)
                    || state.opinion(c, other) <= -25
                    || state.has_pact(c, other, Pact::Sanctions))
        })
        .cloned()
        .collect();
    for (label, members, blank) in [
        (
            "Allies",
            state.partners(other, Pact::Alliance),
            "No allies among the powers",
        ),
        (
            "Trade",
            state.partners(other, Pact::Trade),
            "No trade agreements",
        ),
        ("Rivals", rivals, "No open rivals"),
        (
            "Clients",
            state.clients(other).cloned().collect(),
            "No client states",
        ),
    ] {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(7.0, 5.0);
            let (rect, _) = ui.allocate_exact_size(Vec2::new(58.0, 22.0), Sense::hover());
            ui.painter().text(
                rect.left_center(),
                Align2::LEFT_CENTER,
                label,
                bold(13.5),
                MUTED,
            );
            if members.is_empty() {
                ui.label(RichText::new(blank).font(body(13.5)).color(FAINT));
            }
            for code in members {
                let opinion = state.opinion(&code, other);
                let response = theme::flag(ui, &code.0, 20.0)
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(format!(
                        "{}: {} ({})",
                        name_of(content, &code.0),
                        opinion_word(opinion),
                        theme::signed(i64::from(opinion))
                    ));
                if response.clicked() {
                    outcome = Some(Outcome::OpenDiplomacy(code));
                }
            }
        });
    }
    let sphere = state.sphere_members(other).count();
    if sphere > 0 {
        note(
            ui,
            format!(
                "{sphere} regional {} in their sphere.",
                if sphere == 1 { "state" } else { "states" }
            ),
        );
    }
    outcome
}
