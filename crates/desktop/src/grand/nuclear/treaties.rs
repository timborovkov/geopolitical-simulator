//! Treaties, inspections, bargains with others, and sanctions over nuclear matters.
use super::*;

#[derive(Clone, Debug)]
struct Table {
    other: CountryId,
    ask: NuclearAsk,
    lift: bool,
    aid: i32,
    guarantee: bool,
}
fn table_key() -> egui::Id {
    egui::Id::new("nuclear-bargain")
}

pub(super) fn page(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    n: &NuclearNation,
) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    for accord in NuclearAccord::ALL {
        theme::section(ui, accord.label());
        let s = n.standing(*accord);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
            chip(
                ui,
                if s.stage == AccordStage::Member {
                    "check"
                } else {
                    "scroll"
                },
                s.stage.label(),
                match s.stage {
                    AccordStage::Member => GOOD,
                    AccordStage::Signed => INFO,
                    AccordStage::Outside => MUTED,
                },
            );
            if let Some(day) = s.leaving {
                chip(
                    ui,
                    "door_open",
                    &format!("Leaving on {}", short_date(day)),
                    BAD,
                );
            }
        });
        note(ui, accord.about());
        let outside: Vec<String> = world
            .countries
            .keys()
            .filter(|c| *c != me && !world.nuclear_nation(c).member(*accord))
            .map(|c| name_of(content, &c.0))
            .collect();
        if !outside.is_empty() {
            note(ui, format!("Not members: {}.", outside.join(", ")));
        }
        ui.push_id(accord.label(), |ui| {
            if s.leaving.is_some() {
                outcome = order_button(
                    ui,
                    content,
                    world,
                    act(NuclearOrder::StayInAccord { accord: *accord }),
                    "Withdraw the notice",
                    "check",
                )
                .or(outcome.take());
            } else if s.stage != AccordStage::Member {
                outcome = order_button(
                    ui,
                    content,
                    world,
                    act(NuclearOrder::JoinAccord { accord: *accord }),
                    if s.stage == AccordStage::Signed {
                        "Ratify"
                    } else {
                        "Join"
                    },
                    "signature",
                )
                .or(outcome.take());
            }
            if s.stage != AccordStage::Outside && s.leaving.is_none() {
                outcome = confirm_order_button(
                    ui,
                    content,
                    world,
                    act(NuclearOrder::LeaveAccord { accord: *accord }),
                    "Give notice",
                    "door_open",
                    "Others will ask why.",
                )
                .or(outcome.take());
            }
        });
    }
    theme::section(ui, "Inspectors");
    note(
        ui,
        if n.policy.inspectors {
            "Inspectors visit your sites. Their reports protect you from false accusations."
        } else {
            "Inspectors are not admitted."
        },
    );
    outcome = confirm_or(
        ui,
        content,
        world,
        NuclearOrder::SetInspectors {
            admitted: !n.policy.inspectors,
        },
        if n.policy.inspectors {
            "Send them away"
        } else {
            "Admit inspectors"
        },
        "magnifying_glass_plus",
        n.policy
            .inspectors
            .then_some("A refusal is a reason for sanctions."),
    )
    .or(outcome);

    theme::section(ui, "Arms control between two capitals");
    let s = state(world)?;
    let mut any = false;
    for t in s.statecraft.treaties.iter().filter(|t| t.binds(me)) {
        let other = t.other(me);
        for (giver, own) in [(me, true), (other, false)] {
            for x in t.gives(giver) {
                let TreatyArticle::Nuclear(x) = x else {
                    continue;
                };
                any = true;
                let known = world.nuclear_verification(me, other);
                let broken = own && world.nuclear_promise_broken(giver, t, x);
                ui.horizontal(|ui| {
                    theme::flag(ui, &giver.0, 14.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(x.text()).font(body(14.0)).color(if broken {
                                BAD
                            } else {
                                PARCHMENT
                            }),
                        )
                        .wrap(),
                    );
                })
                .response
                .on_hover_text(if own {
                    if broken {
                        "You are breaking this promise.".into()
                    } else {
                        "You keep this promise.".to_owned()
                    }
                } else {
                    format!("Chance to notice a breach in a month: about {known}%.")
                });
            }
        }
    }
    if !any {
        note(
            ui,
            "No nuclear treaty with anyone. Limits, staged cuts, test bans, hotlines and guarantees are all on the treaty table in Diplomacy.",
        );
    }
    if let Some(c) = world.nuclear_state().and_then(|s| s.conference.as_ref()) {
        let names: Vec<String> = c.members.iter().map(|m| name_of(content, &m.0)).collect();
        note(
            ui,
            format!(
                "Disarmament conference: {} cut their arsenals until {}.",
                names.join(", "),
                short_date(c.until)
            ),
        );
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        if chip(ui, "gavel", "Council: conference and appeals", BRASS)
            .on_hover_text("Table a disarmament conference, a test ban appeal or an inspection.")
            .clicked()
        {
            outcome = Some(Outcome::Open(crate::Tab::Council));
        }
    });

    outcome = bargains(ui, content, world, n).or(outcome);

    if n.armed() && n.disarming.is_none() {
        theme::section(ui, "Give the weapons up");
        note(
            ui,
            "Three years of work under inspection. It has been done before.",
        );
        outcome = confirm_order_button(
            ui,
            content,
            world,
            act(NuclearOrder::Renounce),
            "Give up the whole arsenal",
            "peace",
            "Your allies and your officers will ask what protects you now.",
        )
        .or(outcome);
    }
    outcome
}
/// Money, guarantees and lifted sanctions for inspectors, a freeze or the end of it all.
fn bargains(ui: &mut Ui, content: &Content, world: &World, n: &NuclearNation) -> Option<Outcome> {
    let me = &world.player;
    theme::section(ui, "Bargains");
    let selling = n.programme.is_some() || n.armed() && !RECOGNISED_POWERS.contains(&me.0.as_str());
    let others: Vec<CountryId> = world
        .countries
        .keys()
        .filter(|c| {
            *c != me
                && (selling || {
                    let e = world.nuclear_estimate(me, c);
                    e.suspicion >= SUSPECT_AT
                        || e.rank >= NuclearRank::Suspected
                            && !RECOGNISED_POWERS.contains(&c.0.as_str())
                })
        })
        .cloned()
        .collect();
    let Some(first) = others.first() else {
        note(ui, "You know of nobody with a programme to bargain about.");
        return None;
    };
    let mut t = ui
        .data(|d| d.get_temp::<Table>(table_key()))
        .filter(|t| others.contains(&t.other))
        .unwrap_or(Table {
            other: first.clone(),
            ask: NuclearAsk::Freeze,
            lift: false,
            aid: 1,
            guarantee: false,
        });
    note(
        ui,
        if selling {
            "What would you take for your programme or your weapons?"
        } else {
            "What would you give to stop theirs?"
        },
    );
    egui::ComboBox::from_id_salt("nuclear-other")
        .width((ui.available_width() - 12.0).clamp(60.0, 260.0))
        .truncate()
        .selected_text(name_of(content, &t.other.0))
        .show_ui(ui, |ui| {
            for c in &others {
                ui.selectable_value(&mut t.other, c.clone(), name_of(content, &c.0));
            }
        });
    tabs(ui, &mut t.ask, &NuclearAsk::ALL.map(|a| (a, a.label())));
    tabs(
        ui,
        &mut t.aid,
        &[
            (0, "No aid"),
            (1, "Some aid"),
            (2, "Much aid"),
            (3, "All they ask"),
        ],
    );
    let (buyer, seller) = if selling {
        (&t.other, me)
    } else {
        (me, &t.other)
    };
    let case = state(world)?.trade.case(buyer, seller).is_some();
    t.lift &= case;
    ui.horizontal_wrapped(|ui| {
        ui.add_enabled(case, egui::Checkbox::new(&mut t.lift, "Lift the sanctions"));
        ui.checkbox(&mut t.guarantee, "Promise protection");
    });
    ui.data_mut(|d| d.insert_temp(table_key(), t.clone()));
    let bargain = NuclearBargain {
        ask: t.ask,
        lift: t.lift,
        aid: t.aid,
        guarantee: t.guarantee,
    };
    let action = act(if selling {
        NuclearOrder::OfferBargain {
            target: t.other.clone(),
            bargain,
        }
    } else {
        NuclearOrder::Bargain {
            target: t.other.clone(),
            bargain,
        }
    });
    match world.strategy_quote(content, me, &action) {
        Ok(q) => {
            for l in &q.lines {
                note(ui, l);
            }
            if let Some(a) = &q.acceptance {
                acceptance_ui(ui, a);
            }
        }
        Err(e) => note(ui, e),
    }
    let mut outcome = prime_order_button(
        ui,
        content,
        world,
        action,
        if selling {
            "Offer the bargain"
        } else {
            "Propose the bargain"
        },
        "handshake",
    );
    if !selling {
        let other = t.other.clone();
        outcome = orders(
            ui,
            content,
            world,
            &[
                (
                    NuclearOrder::DemandInspectors {
                        target: other.clone(),
                    },
                    "Demand inspectors".into(),
                    "magnifying_glass_plus",
                ),
                (
                    NuclearOrder::Accuse {
                        target: other.clone(),
                    },
                    "Show the proof".into(),
                    "megaphone",
                ),
            ],
        )
        .or(outcome);
        outcome = confirm_order_button(
            ui,
            content,
            world,
            act(NuclearOrder::Raid { target: other }),
            "Bomb the programme",
            "airplane",
            "They may answer with war, and the work may start again deeper down.",
        )
        .or(outcome);
    }
    outcome
}
/// Who is punished for what, by whom, and what ends it.
pub(super) fn sanctions(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let me = &world.player;
    let s = state(world)?;
    let mut outcome = None;
    note(
        ui,
        "A programme, a test, inspectors turned away, a broken treaty, help for others, and use: each is a reason for sanctions. The graver and the better proven, the more governments join.",
    );
    let card = |ui: &mut Ui, c: &SanctionsCase| {
        ui.horizontal(|ui| {
            theme::flag(ui, &c.by.0, 16.0);
            ui.label(icon_text("caret_right", 12.0, MUTED));
            theme::flag(ui, &c.target.0, 16.0);
            ui.add(
                egui::Label::new(
                    RichText::new(c.reason.label())
                        .font(bold(14.0))
                        .color(PARCHMENT),
                )
                .wrap(),
            );
        });
        let met = world.demand_met(content, &c.by, &c.target, &c.demand);
        note(
            ui,
            format!(
                "Demand: {}{}",
                c.demand.text(content),
                if met { ". Met." } else { "." }
            ),
        );
    };
    let about = |c: &&SanctionsCase| {
        NuclearOffenceKind::of(c.reason).is_some()
            || matches!(c.demand, SanctionDemand::HaltProgramme)
    };
    let against: Vec<&SanctionsCase> = s.trade.against(me).filter(about).collect();
    theme::section(ui, "Against you");
    if against.is_empty() {
        note(ui, "None over nuclear matters.");
    }
    for c in against {
        theme::card(ui, |ui| {
            ui.set_width(ui.available_width());
            card(ui, c);
            ui.push_id(&c.by.0, |ui| {
                outcome = order_button(
                    ui,
                    content,
                    world,
                    StrategyAction::Trade(TradeOrder::AnswerSanctions {
                        by: c.by.clone(),
                        answer: SanctionsAnswer::Concede,
                    }),
                    "Do what they ask",
                    "check",
                )
                .or(outcome.take());
            });
        });
    }
    theme::section(ui, "In the world");
    let rest: Vec<&SanctionsCase> = s
        .trade
        .sanctions
        .iter()
        .filter(|c| &c.target != me)
        .filter(about)
        .collect();
    if rest.is_empty() {
        note(ui, "None.");
    }
    for c in rest {
        theme::card(ui, |ui| {
            ui.set_width(ui.available_width());
            card(ui, c);
        });
    }
    theme::section(ui, "Offences on record");
    let mut any = false;
    for c in world.countries.keys() {
        for o in &world.nuclear_nation(c).offences {
            let proof = world.offence_proof(c, o.kind);
            if proof == 0 {
                continue;
            }
            any = true;
            let (rect, response) = row(ui, 26.0, &name_of(content, &c.0), false);
            let p = ui.painter();
            paint_flag(
                ui.ctx(),
                p,
                Rect::from_min_size(rect.min + Vec2::new(8.0, 5.0), Vec2::new(21.0, 16.0)),
                &c.0,
            );
            let strength = match proof {
                7.. => "proven",
                4..=6 => "fair case",
                _ => "thin case",
            };
            let taken = line(
                p,
                Pos2::new(rect.right() - 8.0, rect.center().y),
                Align2::RIGHT_CENTER,
                strength,
                bold(12.5),
                if proof >= 7 { BAD } else { WARN },
                90.0,
            );
            line(
                p,
                Pos2::new(rect.left() + 37.0, rect.center().y),
                Align2::LEFT_CENTER,
                &format!(
                    "{}: {}",
                    name_of(content, &c.0),
                    o.kind.label().to_lowercase()
                ),
                body(13.5),
                PARCHMENT,
                taken.left() - rect.left() - 45.0,
            );
            if response
                .on_hover_text("Open diplomacy to impose sanctions.")
                .clicked()
                && c != me
            {
                outcome = Some(Outcome::OpenDiplomacy(c.clone()));
            }
        }
    }
    if !any {
        note(ui, "Nobody has been shown to break the rules.");
    }
    outcome
}
