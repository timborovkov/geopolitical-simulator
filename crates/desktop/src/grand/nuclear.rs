//! The nuclear page: triad, policy, launch authority, doctrine, programme, treaties,
//! sanctions, and what is known about everybody else.
mod launch;
mod maps;
mod matters;
#[cfg(test)]
mod tests;
mod treaties;

pub(crate) use launch::{launch_open, launch_popup, standoff};
pub(crate) use maps::{hint, legend, scars, shade};
pub(crate) use matters::{matter_popup, matter_waiting};

use super::council::caption;
use super::*;

fn act(order: NuclearOrder) -> StrategyAction {
    StrategyAction::Nuclear(order)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Triad,
    Policy,
    Authority,
    Doctrine,
    Programme,
    Treaties,
    Sanctions,
    World,
    Danger,
}
const PARTS: [(Part, &str); 8] = [
    (Part::Triad, "Triad"),
    (Part::Policy, "Policy"),
    (Part::Authority, "Launch authority"),
    (Part::Doctrine, "Doctrine"),
    (Part::Programme, "Programme"),
    (Part::Treaties, "Treaties"),
    (Part::Sanctions, "Sanctions"),
    (Part::World, "The world"),
];
fn part_key() -> egui::Id {
    egui::Id::new("nuclear-part")
}
pub(super) fn open_part(ctx: &egui::Context, part: Part) {
    ctx.data_mut(|d| d.insert_temp(part_key(), part));
}
/// Governments this one could threaten or strike today.
fn quarrels(world: &World) -> Vec<CountryId> {
    let me = &world.player;
    world
        .countries
        .keys()
        .filter(|c| *c != me && world.nuclear_quarrel(me, c))
        .cloned()
        .collect()
}

pub(super) fn page(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let me = &world.player;
    let n = world.nuclear_nation(me);
    summary(ui, content, world, n);
    let mut parts = PARTS.to_vec();
    let danger = n.prepared.is_some() || !quarrels(world).is_empty();
    if danger {
        parts.insert(0, (Part::Danger, "Standoff"));
    }
    let saved = ui.data(|d| d.get_temp(part_key()));
    let mut part = saved
        .filter(|p| parts.iter().any(|(q, _)| q == p))
        .unwrap_or(if n.armed() {
            Part::Triad
        } else {
            Part::Programme
        });
    tabs(ui, &mut part, &parts);
    if saved != Some(part) {
        open_part(ui.ctx(), part);
    }
    ui.add_space(4.0);
    match part {
        Part::Triad => triad(ui, content, world, n),
        Part::Policy => policy(ui, content, world, n),
        Part::Authority => authority(ui, content, world, n),
        Part::Doctrine => doctrine(ui, content, world, n),
        Part::Programme => programme(ui, content, world, n),
        Part::Treaties => treaties::page(ui, content, world, n),
        Part::Sanctions => treaties::sanctions(ui, content, world),
        Part::World => others(ui, content, world),
        Part::Danger => launch::danger(ui, content, world, n),
    }
}
fn alert_color(alert: NuclearAlert) -> Color32 {
    match alert {
        NuclearAlert::Calm => GOOD,
        NuclearAlert::Watch => INFO,
        NuclearAlert::High => WARN,
        NuclearAlert::Brink => BAD,
    }
}
fn summary(ui: &mut Ui, content: &Content, world: &World, n: &NuclearNation) {
    let me = &world.player;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        if n.armed() {
            chip(
                ui,
                "radioactive",
                &format!("Arsenal: {}", nuclear_size(n.total()).to_lowercase()),
                WARN,
            )
            .on_hover_text(format!(
                "Strength {} over three legs. A game value, not a count of weapons.",
                n.total()
            ));
            chip(ui, "siren", n.alert.label(), alert_color(n.alert));
        } else {
            chip(ui, "radioactive", "No nuclear weapons", MUTED);
        }
        if n.disarming.is_some() {
            chip(ui, "peace", "Being taken apart", GOOD);
        }
        if let Some(p) = &n.programme {
            chip(
                ui,
                "flask",
                &format!(
                    "Programme: {}",
                    if p.frozen {
                        "paused".to_owned()
                    } else {
                        p.stage.label().to_lowercase()
                    }
                ),
                WARN,
            );
        }
        if let Some((p, v)) = world.nuclear_protector(me) {
            chip(
                ui,
                "shield_star",
                &format!("Protected by {} ({v}% believed)", name_of(content, &p.0)),
                INFO,
            );
        }
        if world.nuclear_outcast(me) {
            chip(ui, "skull", "You used nuclear weapons", BAD)
                .on_hover_text("No government will forget it in your lifetime.");
        }
    });
    if world.nuclear_state().is_some_and(|s| s.winter > 0) {
        note(
            ui,
            "Smoke in the upper air is spoiling harvests all over the world.",
        );
    }
}
/// A value with its name on a meter.
fn gauge(ui: &mut Ui, label: &str, value: i32, good_high: bool, tip: &str) {
    let color = if good_high {
        grade(value, 35, 60)
    } else {
        grade(100 - value, 60, 85)
    };
    theme::meter(
        ui,
        value as f32 / 100.0,
        color,
        &format!("{label}: {value}%"),
    )
    .on_hover_text(tip);
}
fn orders(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    list: &[(NuclearOrder, String, &str)],
) -> Option<Outcome> {
    let mut outcome = None;
    grid(ui, list, action_columns(ui), |ui, (order, label, icon)| {
        outcome =
            order_button(ui, content, world, act(order.clone()), label, icon).or(outcome.take());
    });
    outcome
}
/// One choice out of several, each on its own line with what it means.
fn choices<T: Copy + PartialEq>(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    now: T,
    all: &[T],
    text: impl Fn(T) -> (&'static str, &'static str),
    order: impl Fn(T) -> NuclearOrder,
) -> Option<Outcome> {
    let mut outcome = None;
    for option in all {
        let (label, about) = text(*option);
        theme::card(ui, |ui| {
            ui.set_width(ui.available_width());
            if *option == now {
                ui.horizontal(|ui| {
                    ui.label(icon_text("check", 16.0, GOOD));
                    ui.add(
                        egui::Label::new(RichText::new(label).font(bold(15.0)).color(PARCHMENT))
                            .wrap(),
                    );
                });
            } else {
                outcome = order_button(
                    ui,
                    content,
                    world,
                    act(order(*option)),
                    label,
                    "caret_right",
                )
                .or(outcome.take());
            }
            if !about.is_empty() {
                note(ui, about);
            }
        });
    }
    outcome
}

// ---- Triad -------------------------------------------------------------------

fn leg_icon(leg: NuclearLeg) -> &'static str {
    match leg {
        NuclearLeg::Land => "rocket",
        NuclearLeg::Sea => "anchor",
        NuclearLeg::Air => "airplane",
    }
}
fn triad(ui: &mut Ui, content: &Content, world: &World, n: &NuclearNation) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    if !n.armed() {
        empty(
            ui,
            "radioactive",
            "You have no nuclear weapons. The programme page shows what it would take to build them, and what it would cost you.",
        );
    } else {
        gauge(
            ui,
            "Second strike",
            world.nuclear_survival(me),
            true,
            "How much of the arsenal would outlive a surprise attack. This, more than size, keeps others from trying.",
        );
        let recall = world.nuclear_recallable(me);
        gauge(
            ui,
            "Can be called back",
            recall,
            true,
            "Share of the arsenal carried by bombers. Missiles do not come home.",
        );
        note(
            ui,
            match world.nuclear_upkeep(me) {
                0 => "The ordinary budget already pays for these forces.".to_owned(),
                more @ 1.. => format!(
                    "On top of what the ordinary budget pays: {} a year.",
                    money(more)
                ),
                less => format!("Saved from the ordinary budget: {} a year.", money(-less)),
            },
        );
        for leg in NuclearLeg::ALL {
            theme::section(ui, leg.label());
            let l = n.leg(*leg);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
                chip(
                    ui,
                    leg_icon(*leg),
                    &format!("Strength {}", l.strength),
                    if l.strength > 0 { BRASS } else { MUTED },
                );
                chip(
                    ui,
                    "swap",
                    if leg.recallable() {
                        "Can be recalled"
                    } else {
                        "Cannot be recalled"
                    },
                    MUTED,
                );
            });
            note(ui, leg.about());
            if l.strength > 0 {
                ui.columns(action_columns(ui) + 1, |cells| {
                    let k = cells.len();
                    gauge(
                        &mut cells[0],
                        "Ready",
                        l.readiness,
                        true,
                        "Follows the alert level and the budget.",
                    );
                    gauge(
                        &mut cells[1 % k],
                        "Survives",
                        world.nuclear_leg_survival(me, *leg),
                        true,
                        "Share that would outlive a surprise attack.",
                    );
                    gauge(
                        &mut cells[2 % k],
                        "Modern",
                        l.quality,
                        true,
                        "Old weapons are less safe and easier to destroy.",
                    );
                });
            }
            let mut list = vec![(
                NuclearOrder::Work {
                    kind: NuclearWorkKind::Build { leg: *leg },
                },
                "Build more".to_owned(),
                "plus",
            )];
            if l.strength > 0 {
                list.push((
                    NuclearOrder::Work {
                        kind: NuclearWorkKind::Modernise { leg: *leg },
                    },
                    "Modernise".into(),
                    "wrench",
                ));
                list.push((
                    NuclearOrder::Retire { leg: *leg },
                    "Retire a fifth".into(),
                    "minus",
                ));
            }
            ui.push_id(leg.label(), |ui| {
                outcome = orders(ui, content, world, &list).or(outcome.take());
            });
        }
        theme::section(ui, "Alert");
        note(ui, "Every government can see how ready your forces are.");
        outcome = order_choice(
            ui,
            content,
            world,
            [
                (NuclearAlert::Calm, "Peacetime", "dove"),
                (NuclearAlert::Watch, "Watch", "eye"),
                (NuclearAlert::High, "High", "siren"),
            ]
            .into_iter()
            .map(|(alert, label, icon)| {
                (
                    act(NuclearOrder::SetAlert { alert }),
                    label,
                    icon,
                    n.alert == alert,
                )
            })
            .collect(),
        )
        .or(outcome);
    }
    theme::section(ui, "Warning and defence");
    if n.armed() {
        gauge(
            ui,
            "Early warning",
            n.warning,
            true,
            "More warning means more time to think, and fewer false alarms.",
        );
    }
    gauge(
        ui,
        "Missile defence",
        n.shield,
        true,
        "Share of an attack that would be stopped. Never more than 40%.",
    );
    outcome = orders(
        ui,
        content,
        world,
        &[
            (
                NuclearOrder::Work {
                    kind: NuclearWorkKind::Warning,
                },
                "Better warning".into(),
                "broadcast",
            ),
            (
                NuclearOrder::Work {
                    kind: NuclearWorkKind::Shield,
                },
                "Missile defence".into(),
                "shield",
            ),
        ],
    )
    .or(outcome);
    works(ui, world, n);
    outcome
}
fn works(ui: &mut Ui, world: &World, n: &NuclearNation) {
    if n.works.is_empty() {
        return;
    }
    theme::section(ui, "Under way");
    for w in &n.works {
        let total = (w.ready.units() - w.started.units()).max(1);
        let left = days_left(world, w.ready);
        theme::meter(
            ui,
            1.0 - left as f32 / total as f32,
            INFO,
            &format!("{}: {} left", w.kind.label(), span(left)),
        );
    }
}

// ---- Policy ------------------------------------------------------------------

fn policy(ui: &mut Ui, content: &Content, world: &World, n: &NuclearNation) -> Option<Outcome> {
    let me = &world.player;
    let s = state(world)?;
    let mut outcome = None;
    let (mood, gain) = world.nuclear_politics(content, me);
    if mood != 0 || gain != 0 {
        ui.horizontal_wrapped(|ui| {
            chip(
                ui,
                "users",
                &format!("At home: {} approval", theme::signed(i64::from(mood))),
                sign_color(i64::from(mood)),
            )
            .on_hover_text("What your nuclear policy does to approval for as long as it stands.");
            if gain != 0 {
                chip(
                    ui,
                    INFLUENCE_ICON,
                    &format!("{} influence a day", centi(gain)),
                    INFLUENCE_COLOR,
                );
            }
        });
    }
    theme::section(ui, "What the weapons are for");
    let texts = |p: NuclearPurpose| {
        (
            p.label(),
            match p {
                NuclearPurpose::Survival => "Only for the worst day.",
                NuclearPurpose::Allies => "A promise to those who have none.",
                NuclearPurpose::Standing => "A seat at every table.",
                NuclearPurpose::Abolition => "A world without them, your own included.",
            },
        )
    };
    outcome = choices(
        ui,
        content,
        world,
        n.policy.purpose,
        NuclearPurpose::ALL,
        texts,
        |purpose| NuclearOrder::SetPurpose { purpose },
    )
    .or(outcome);
    theme::section(ui, "Budget");
    outcome = order_choice(
        ui,
        content,
        world,
        [
            (NuclearBudget::Lean, "Lean", "minus"),
            (NuclearBudget::Steady, "Steady", "coins"),
            (NuclearBudget::Generous, "Generous", "plus"),
        ]
        .into_iter()
        .map(|(budget, l, i)| {
            (
                act(NuclearOrder::SetBudget { budget }),
                l,
                i,
                n.policy.budget == budget,
            )
        })
        .collect(),
    )
    .or(outcome);
    theme::section(ui, "Secrecy");
    note(ui, "How much others may know about what you have.");
    outcome = order_choice(
        ui,
        content,
        world,
        [
            (NuclearOpenness::Secret, "Secret", "eye_slash"),
            (NuclearOpenness::Guarded, "Guarded", "lock"),
            (NuclearOpenness::Open, "Open", "eye"),
        ]
        .into_iter()
        .map(|(openness, l, i)| {
            (
                act(NuclearOrder::SetOpenness { openness }),
                l,
                i,
                n.policy.openness == openness,
            )
        })
        .collect(),
    )
    .or(outcome);
    theme::section(ui, "Exports of nuclear goods");
    note(
        ui,
        "Strict controls make sure that nobody builds a weapon with your help.",
    );
    outcome = order_choice(
        ui,
        content,
        world,
        [
            (NuclearExports::Loose, "Loose", "door_open"),
            (NuclearExports::Ordinary, "Ordinary", "receipt"),
            (NuclearExports::Strict, "Strict", "lock"),
        ]
        .into_iter()
        .map(|(exports, l, i)| {
            (
                act(NuclearOrder::SetExports { exports }),
                l,
                i,
                n.policy.exports == exports,
            )
        })
        .collect(),
    )
    .or(outcome);

    if n.armed() {
        theme::section(ui, "Under your protection");
        note(
            ui,
            "A promise that others believe keeps allies safe, and keeps them from building weapons of their own.",
        );
        for ally in s.partners(me, Pact::Alliance) {
            let covered = n.policy.umbrella.contains(&ally);
            if world.nuclear_power(content, &ally) && !covered {
                continue;
            }
            theme::card(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    theme::flag(ui, &ally.0, 18.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(name_of(content, &ally.0))
                                .font(bold(15.0))
                                .color(PARCHMENT),
                        )
                        .wrap(),
                    );
                });
                let faith = world.umbrella_credibility(me, &ally);
                let v = faith.score().clamp(0, 100);
                theme::meter(
                    ui,
                    v as f32 / 100.0,
                    grade(v, 35, 60),
                    &format!("Would be believed: {v}%"),
                )
                .on_hover_ui(|ui| acceptance_ui(ui, &faith));
                let stationed = n.policy.hosts.contains(&ally.0);
                let list = [
                    (
                        NuclearOrder::Protect {
                            ally: ally.clone(),
                            covered: !covered,
                        },
                        if covered {
                            "Withdraw the promise".to_owned()
                        } else {
                            "Promise protection".into()
                        },
                        "shield_star",
                    ),
                    (
                        NuclearOrder::Host {
                            place: ally.0.clone(),
                            stationed: !stationed,
                        },
                        if stationed {
                            "Bring weapons home".to_owned()
                        } else {
                            "Station weapons there".into()
                        },
                        "radioactive",
                    ),
                ];
                ui.push_id(&ally.0, |ui| {
                    outcome = orders(ui, content, world, &list).or(outcome.take());
                });
            });
        }
        let others: Vec<&String> = n
            .policy
            .hosts
            .iter()
            .filter(|h| !s.has_pact(me, &id(h), Pact::Alliance))
            .collect();
        if !others.is_empty() {
            caption(ui, "Weapons in smaller states");
            for h in others {
                ui.push_id(h, |ui| {
                    outcome = order_button(
                        ui,
                        content,
                        world,
                        act(NuclearOrder::Host {
                            place: h.clone(),
                            stationed: false,
                        }),
                        &format!("Bring them home from {}", name_of(content, h)),
                        "radioactive",
                    )
                    .or(outcome.take());
                });
            }
        }
    }
    for (owner, x) in world.nuclear_state().into_iter().flat_map(|s| &s.nations) {
        if owner != me && x.policy.hosts.contains(&me.0) {
            theme::section(ui, "Foreign weapons on your soil");
            note(
                ui,
                format!("{} keeps nuclear weapons here.", name_of(content, &owner.0)),
            );
            outcome = confirm_order_button(
                ui,
                content,
                world,
                act(NuclearOrder::ExpelWeapons {
                    owner: owner.clone(),
                }),
                "Send them home",
                "door_open",
                "Their promise to protect you will be believed less.",
            )
            .or(outcome);
        }
    }
    outcome
}

// ---- Authority and doctrine ---------------------------------------------------

fn authority(ui: &mut Ui, content: &Content, world: &World, n: &NuclearNation) -> Option<Outcome> {
    let me = &world.player;
    if !n.armed() {
        empty(
            ui,
            "key",
            "There is nothing to launch, so nobody holds the key.",
        );
        return None;
    }
    let mut outcome = None;
    note(ui, "Who may order a launch, and who can stop it.");
    let risk = world.nuclear_accident_risk(me);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        chip(
            ui,
            "hourglass",
            &format!("{} from order to launch", span(n.authority.days())),
            INFO,
        );
        chip(
            ui,
            "hand_fist",
            &format!("{}% base risk of refusal", n.authority.refusal()),
            MUTED,
        )
        .on_hover_text(
            "Promises of no first use, a hopeless cause and a weak hold on the state all raise it.",
        );
        chip(
            ui,
            "crown",
            &format!(
                "{}% chance of silence if the capital is hit",
                n.authority.fragility()
            ),
            WARN,
        );
        chip(
            ui,
            "warning",
            &format!("Risk of a serious false alarm: {risk}% a year"),
            if risk > 10 { BAD } else { MUTED },
        );
    });
    theme::section(ui, "Who holds the key");
    let regime = world.governing_regime(content, me).ok();
    let fitting: Vec<LaunchAuthority> = LaunchAuthority::ALL
        .iter()
        .copied()
        .filter(|a| *a == n.authority || regime.is_none_or(|r| authority_fits(*a, r)))
        .collect();
    outcome = choices(
        ui,
        content,
        world,
        n.authority,
        &fitting,
        |a| (a.label(), a.about()),
        |authority| NuclearOrder::SetAuthority { authority },
    )
    .or(outcome);
    theme::section(ui, "If the capital falls silent");
    note(
        ui,
        if n.delegated {
            "Commanders may answer an attack on their own. Nobody can disarm you by striking the leadership, and nobody can be sure of a calm commander."
        } else {
            "Without word from the capital, nothing is fired."
        },
    );
    confirm_or(
        ui,
        content,
        world,
        NuclearOrder::Delegate { on: !n.delegated },
        if n.delegated {
            "Take the authority back"
        } else {
            "Let commanders answer"
        },
        "key",
        (!n.delegated).then_some("More people will be able to start a nuclear war."),
    )
    .or(outcome)
}
fn confirm_or(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    order: NuclearOrder,
    label: &str,
    icon: &str,
    warning: Option<&str>,
) -> Option<Outcome> {
    match warning {
        Some(w) => confirm_order_button(ui, content, world, act(order), label, icon, w),
        None => order_button(ui, content, world, act(order), label, icon),
    }
}
fn doctrine(ui: &mut Ui, content: &Content, world: &World, n: &NuclearNation) -> Option<Outcome> {
    if !n.armed() {
        empty(
            ui,
            "scroll",
            "A country without weapons needs no doctrine for them.",
        );
        return None;
    }
    let mut outcome = None;
    ui.columns(action_columns(ui), |cells| {
        let k = cells.len();
        for (i, (title, d)) in [
            ("What you say", n.declared),
            ("What officers are told", n.doctrine),
        ]
        .into_iter()
        .enumerate()
        {
            let ui = &mut cells[i % k];
            caption(ui, title);
            ui.add(
                egui::Label::new(RichText::new(d.label()).font(bold(16.0)).color(PARCHMENT)).wrap(),
            );
        }
    });
    if n.declared != n.doctrine {
        chip(ui, "eye_slash", "Word and order differ", WARN).on_hover_text(
            "Spies and open archives bring such things out. It costs trust everywhere.",
        );
    }
    theme::section(ui, "Declare and mean it");
    let same = if n.declared == n.doctrine {
        Some(n.declared)
    } else {
        None
    };
    for d in NuclearDoctrine::ALL {
        theme::card(ui, |ui| {
            ui.set_width(ui.available_width());
            if same == Some(*d) {
                ui.horizontal(|ui| {
                    ui.label(icon_text("check", 16.0, GOOD));
                    ui.label(RichText::new(d.label()).font(bold(15.0)).color(PARCHMENT));
                });
            } else {
                outcome = order_button(
                    ui,
                    content,
                    world,
                    act(NuclearOrder::SetDoctrine {
                        declared: *d,
                        real: *d,
                    }),
                    d.label(),
                    "scroll",
                )
                .or(outcome.take());
            }
            note(ui, d.about());
            if *d != n.doctrine {
                ui.push_id(("secret", d.label()), |ui| {
                    outcome = order_button(
                        ui,
                        content,
                        world,
                        act(NuclearOrder::SetDoctrine {
                            declared: n.declared,
                            real: *d,
                        }),
                        "Order it in secret",
                        "eye_slash",
                    )
                    .or(outcome.take());
                });
            }
        });
    }
    theme::section(ui, "How much is enough");
    choices(
        ui,
        content,
        world,
        n.aim,
        NuclearAim::ALL,
        |a| (a.label(), a.about()),
        |aim| NuclearOrder::SetAim { aim },
    )
    .or(outcome)
}

// ---- Programme ----------------------------------------------------------------

fn programme(ui: &mut Ui, content: &Content, world: &World, n: &NuclearNation) -> Option<Outcome> {
    let mut outcome = None;
    let me = &world.player;
    theme::section(ui, "Civil nuclear industry");
    gauge(
        ui,
        "Civil industry",
        n.civil,
        true,
        "Reactors, research and trained people. It gives energy, and a weapons programme can hide behind it.",
    );
    outcome = orders(
        ui,
        content,
        world,
        &[(
            NuclearOrder::Work {
                kind: NuclearWorkKind::Civil,
            },
            "Expand nuclear power".into(),
            "nuclear_plant",
        )],
    )
    .or(outcome);
    if n.armed() {
        theme::section(ui, "Weapons");
        note(
            ui,
            match n.last_test {
                Some(d) => format!("Last test in this campaign: {}.", theme::long_date(d)),
                None if n.tested => "Your weapons have been tested in the past.".into(),
                None => "Your weapons have never been tested.".into(),
            },
        );
        if n.disarming.is_none() {
            outcome = confirm_order_button(
                ui,
                content,
                world,
                act(NuclearOrder::Test),
                "Test a weapon",
                "warning",
                "Nobody has forgotten the last one. Expect protest and sanctions.",
            )
            .or(outcome);
        }
        works(ui, world, n);
        return outcome;
    }
    theme::section(ui, "Weapons programme");
    let Some(p) = &n.programme else {
        note(
            ui,
            "Years of work, a great deal of money, and the anger of most of the world once it is known. Many countries that could have built these weapons decided against it.",
        );
        let order = |open, cover| act(NuclearOrder::StartProgramme { open, cover });
        for (open, cover, label, icon, warning) in [
            (
                false,
                true,
                "Begin behind civil research",
                "eye_slash",
                "If it comes out, the lie will count as much as the work.",
            ),
            (
                false,
                false,
                "Begin in secret",
                "lock",
                "Without a civil cover it is noticed sooner.",
            ),
            (
                true,
                false,
                "Begin openly",
                "megaphone",
                "The world will answer at once.",
            ),
        ] {
            outcome =
                confirm_order_button(ui, content, world, order(open, cover), label, icon, warning)
                    .or(outcome);
        }
        works(ui, world, n);
        return outcome;
    };
    // Four stages as one bar.
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
    let w = rect.width() / ProgrammeStage::ALL.len() as f32;
    for (i, stage) in ProgrammeStage::ALL.iter().enumerate() {
        let cell = Rect::from_min_size(
            rect.min + Vec2::new(i as f32 * w, 0.0),
            Vec2::new(w - 3.0, 20.0),
        );
        let done = *stage < p.stage;
        let painter = ui.painter();
        painter.rect_filled(
            cell,
            1.0,
            if done { WARN.gamma_multiply(0.55) } else { INK },
        );
        if *stage == p.stage {
            let part = (p.progress as f32 / 100.0).clamp(0.04, 1.0);
            painter.rect_filled(
                Rect::from_min_size(cell.min, Vec2::new(cell.width() * part, cell.height())),
                1.0,
                WARN,
            );
        }
        line(
            painter,
            cell.center(),
            Align2::CENTER_CENTER,
            stage.label(),
            bold(12.0),
            PARCHMENT,
            cell.width() - 6.0,
        );
    }
    response.on_hover_text(format!("{}: {}% done.", p.stage.label(), p.progress));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        if p.frozen {
            chip(ui, "pause", "Paused", INFO);
        }
        chip(
            ui,
            if p.open || p.exposed {
                "eye"
            } else {
                "eye_slash"
            },
            if p.open {
                "Announced"
            } else if p.exposed {
                "The world knows"
            } else if p.cover {
                "Behind civil research"
            } else {
                "Secret"
            },
            if p.exposed && !p.open { BAD } else { MUTED },
        );
        if let Some(h) = &p.help {
            chip(
                ui,
                "handshake",
                &format!("Help from {}", name_of(content, &h.0)),
                MUTED,
            );
        }
        chip(
            ui,
            "coins",
            &format!(
                "{} a year",
                money(world.programme_price(content, me, p.effort))
            ),
            MUTED,
        );
    });
    if !p.exposed && !p.open {
        let risk = world
            .countries
            .keys()
            .filter(|c| *c != me)
            .map(|c| world.programme_exposure(c, me))
            .max()
            .unwrap_or(0);
        note(
            ui,
            format!(
                "The most watchful foreign service has a {risk}% chance each month to learn more."
            ),
        );
    }
    if n.civil < CIVIL_NEEDED && p.stage >= ProgrammeStage::Groundwork {
        note(
            ui,
            format!(
                "The work is held up: it needs a civil industry of {CIVIL_NEEDED}, and yours is {}.",
                n.civil
            ),
        );
    }
    outcome = order_choice(
        ui,
        content,
        world,
        [
            (ProgrammeEffort::Slow, "Slow", "minus"),
            (ProgrammeEffort::Steady, "Steady", "play"),
            (ProgrammeEffort::Crash, "At any price", "forward"),
        ]
        .into_iter()
        .map(|(effort, l, i)| {
            (
                act(NuclearOrder::SetEffort { effort }),
                l,
                i,
                p.effort == effort,
            )
        })
        .collect(),
    )
    .or(outcome);
    let mut list = vec![(
        NuclearOrder::PauseProgramme { paused: !p.frozen },
        if p.frozen {
            "Take up the work again".to_owned()
        } else {
            "Pause the work".into()
        },
        if p.frozen { "play" } else { "pause" },
    )];
    if !p.open {
        list.push((
            NuclearOrder::AnnounceProgramme,
            "Announce it".into(),
            "megaphone",
        ));
    }
    outcome = orders(ui, content, world, &list).or(outcome);
    if p.stage == ProgrammeStage::Threshold {
        theme::section(ui, "The last step");
        note(
            ui,
            "You could have weapons within weeks. Some countries stop here for good, and are heard all the same.",
        );
        outcome = confirm_order_button(
            ui,
            content,
            world,
            act(NuclearOrder::CrossThreshold { test: true }),
            "Build them and test one",
            "radioactive",
            "The world will not be the same for your country.",
        )
        .or(outcome);
        outcome = confirm_order_button(
            ui,
            content,
            world,
            act(NuclearOrder::CrossThreshold { test: false }),
            "Build them quietly",
            "eye_slash",
            "A weapon nobody knows of frightens nobody. It may still come out.",
        )
        .or(outcome);
    }
    outcome = confirm_order_button(
        ui,
        content,
        world,
        act(NuclearOrder::EndProgramme),
        "Give the programme up",
        "peace",
        "Years of work will be lost.",
    )
    .or(outcome);
    works(ui, world, n);
    outcome
}

// ---- Everyone else -------------------------------------------------------------

fn rank_color(rank: NuclearRank) -> Color32 {
    match rank {
        NuclearRank::Armed => WARN,
        NuclearRank::Unconfirmed | NuclearRank::Proven => BAD,
        NuclearRank::Suspected => Color32::from_rgb(214, 150, 74),
        NuclearRank::Renounced => GOOD,
        NuclearRank::Civil => INFO,
        NuclearRank::None => MUTED,
    }
}
fn others(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    note(
        ui,
        "Estimates, as far as your service and the public record go.",
    );
    let mut list: Vec<NuclearEstimate> = world
        .countries
        .keys()
        .filter(|c| *c != me)
        .map(|c| world.nuclear_estimate(me, c))
        .collect();
    list.sort_by_key(|e| (std::cmp::Reverse((e.rank, e.high)), e.code.clone()));
    for e in &list {
        if e.rank == NuclearRank::None {
            continue;
        }
        let name = name_of(content, &e.code);
        let (rect, response) = row(ui, 40.0, &name, false);
        let p = ui.painter();
        let mark = Rect::from_min_size(rect.min + Vec2::new(8.0, 10.0), Vec2::new(27.0, 20.0));
        paint_flag(ui.ctx(), p, mark, &e.code);
        let right = match e.rank {
            NuclearRank::Armed | NuclearRank::Unconfirmed if e.low == e.high => {
                format!("Strength {}", e.low)
            }
            NuclearRank::Armed | NuclearRank::Unconfirmed => {
                format!("Strength {}–{}", e.low, e.high)
            }
            NuclearRank::Suspected | NuclearRank::Proven => format!("{}% certain", e.suspicion),
            _ => String::new(),
        };
        let mut room = rect.width() - 58.0;
        if !right.is_empty() {
            let taken = line(
                p,
                Pos2::new(rect.right() - 8.0, rect.center().y),
                Align2::RIGHT_CENTER,
                &right,
                bold(13.0),
                PARCHMENT,
                110.0,
            );
            room = taken.left() - rect.left() - 50.0;
        }
        line(
            p,
            rect.min + Vec2::new(43.0, 12.0),
            Align2::LEFT_CENTER,
            &name,
            bold(14.5),
            PARCHMENT,
            room,
        );
        let mut second = e.rank.label().to_owned();
        if let Some(d) = e.declared {
            second = format!("{}, {}", e.size.to_lowercase(), d.label().to_lowercase());
        }
        line(
            p,
            rect.min + Vec2::new(43.0, 28.0),
            Align2::LEFT_CENTER,
            &second,
            body(12.5),
            rank_color(e.rank),
            room,
        );
        let response = response.on_hover_ui(|ui| {
            ui.set_max_width(320.0);
            ui.label(RichText::new(&name).font(display(16.0)).color(BRASS_BRIGHT));
            note(
                ui,
                format!("Confidence of this estimate: {}%.", e.confidence),
            );
            if e.alert > NuclearAlert::Calm {
                note(ui, format!("Forces: {}.", e.alert.label().to_lowercase()));
            }
            if let Some(stage) = e.stage {
                note(
                    ui,
                    format!("Their programme: {}.", stage.label().to_lowercase()),
                );
            }
            note(
                ui,
                if e.inspectors {
                    "Admits inspectors."
                } else {
                    "Admits no inspectors."
                },
            );
            for r in nuclear_record(&e.code) {
                ui.label(
                    RichText::new(format!("January 2000. {}", r.basis.label()))
                        .font(bold(12.5))
                        .color(MUTED),
                );
                note(ui, r.text);
            }
        });
        if response.clicked() {
            outcome = Some(Outcome::OpenDiplomacy(id(&e.code)));
        }
    }
    if let Some(s) = world.nuclear_state() {
        theme::section(ui, "Smaller states");
        for (code, a) in &s.smaller {
            let text = nuclear_record(code)
                .map(|r| r.text)
                .collect::<Vec<_>>()
                .join(" ");
            ui.horizontal(|ui| {
                theme::flag(ui, code, 16.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(format!(
                            "{}: {}",
                            name_of(content, code),
                            if a.declared {
                                nuclear_size(a.strength).to_lowercase()
                            } else {
                                "widely believed to have weapons".into()
                            }
                        ))
                        .font(bold(14.0))
                        .color(PARCHMENT),
                    )
                    .wrap(),
                );
            });
            note(ui, text);
        }
        if !s.strikes.is_empty() {
            theme::section(ui, "What happened");
            for r in s.strikes.iter().rev().take(8) {
                let dead = if r.dead > 0 {
                    format!(" About {} people died.", people(r.dead))
                } else {
                    String::new()
                };
                note(
                    ui,
                    format!(
                        "{}: {} against {}, by {}.{dead}",
                        short_date(r.day),
                        r.strike.label(),
                        name_of(content, &r.target.0),
                        name_of(content, &r.by.0)
                    ),
                );
            }
        }
    }
    outcome
}
/// Rounded, because nobody will ever know exactly.
fn people(n: u64) -> String {
    match n {
        0..=999 => "hundreds of".into(),
        1_000..=999_999 => format!("{} thousand", n / 1000),
        _ => format!("{}.{} million", n / 1_000_000, n / 100_000 % 10),
    }
}
pub(super) fn alerts(content: &Content, world: &World) -> Vec<alerts::Alert> {
    let mut out = vec![];
    let Some(s) = world.nuclear_state() else {
        return out;
    };
    let me = &world.player;
    let n = world.nuclear_nation(me);
    let mut add = |icon, color, title: &str, text: String, target| {
        out.push(alerts::Alert {
            icon,
            color,
            title: title.into(),
            text,
            target,
        });
    };
    for m in &s.matters {
        add(
            "siren",
            BAD,
            matters::title(content, m).as_str(),
            format!("{} left to decide.", span(days_left(world, m.expires))),
            alerts::AlertTarget::Decisions,
        );
    }
    if let Some(p) = &n.prepared {
        add(
            "radioactive",
            BAD,
            "A nuclear launch is prepared",
            format!(
                "Against {}. It lapses in {}.",
                name_of(content, &p.target.0),
                span(days_left(world, p.expires))
            ),
            alerts::AlertTarget::Nuclear,
        );
    }
    for x in s.standoffs.iter().filter(|x| x.binds(me)) {
        add(
            "radioactive",
            BAD,
            "Nuclear standoff",
            format!(
                "With {}: {}.",
                name_of(content, &x.other(me).0),
                x.step.label().to_lowercase()
            ),
            alerts::AlertTarget::Nuclear,
        );
    }
    if n.programme
        .as_ref()
        .is_some_and(|p| p.stage == ProgrammeStage::Threshold && !p.frozen)
    {
        add(
            "flask",
            WARN,
            "One step from nuclear weapons",
            "Your programme waits for a decision that cannot be undone.".into(),
            alerts::AlertTarget::Nuclear,
        );
    }
    out
}
