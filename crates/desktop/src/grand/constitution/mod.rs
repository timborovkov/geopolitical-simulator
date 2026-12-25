//! The constitution page: articles and how to change them, a new political order with its
//! forecast, the monarchy, and what the state can carry out. Also the freedom map mode.
use super::super::lens::Shade;
use super::*;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Leaf {
    #[default]
    Articles,
    NewOrder,
    Crown,
    State,
}
#[derive(Default)]
pub(super) struct Charter {
    leaf: Leaf,
    article: Option<Article>,
    to: Option<Provision>,
    aim: Option<Overhaul>,
}
fn act(order: CharterOrder) -> StrategyAction {
    StrategyAction::Charter(order)
}
fn article_icon(a: Article) -> &'static str {
    match a {
        Article::Form => "crown_simple",
        Article::Answers => "bank",
        Article::HeadChoice => "user",
        Article::HeadPowers => "steering_wheel",
        Article::TermLength => "hourglass",
        Article::TermLimit => "calendar",
        Article::Houses => "users_three",
        Article::Review => "gavel",
        Article::Territory => "map_trifold",
        Article::Religion => "church",
        Article::Speech => "newspaper",
        Article::Assembly => "megaphone",
        Article::Belief => "heart",
        Article::Equality => "scales",
        Article::Property => "house",
        Article::Trial => "briefcase",
        Article::Privacy => "eye_slash",
        Article::Death => "skull",
        Article::Emergency => "siren",
        Article::Citizenship => "users",
        Article::Secession => "git_fork",
        Article::Amending => "pen_nib",
    }
}
fn aim_icon(a: Overhaul) -> &'static str {
    match a {
        Overhaul::Parliament => "users_three",
        Overhaul::Presidency => "star",
        Overhaul::SharedRule => "arrows_left_right",
        Overhaul::CrownRestored => "crown_simple",
        Overhaul::CrownAbolished => "door_open",
        Overhaul::CrownRule => "crown",
        Overhaul::ClergyRule => "church",
        Overhaul::PartyRule => "flag",
        Overhaul::StrongRule => "fist",
        Overhaul::ArmyRule => "medal",
        Overhaul::Federation => "tree_structure",
        Overhaul::Centralisation => "arrows_merge",
        Overhaul::FirmHand => "storefront",
    }
}
fn chance_color(v: i32) -> Color32 {
    grade(v, 35, 60)
}
fn total_of(list: &Reasons) -> i32 {
    list.iter().map(|(_, v)| v).sum()
}
/// Signed lines under a title, with their sum.
fn reasons_tip(ui: &mut Ui, title: &str, list: &Reasons, unit: &str) {
    let total = total_of(list);
    breakdown(
        ui,
        title,
        (format!("{total}{unit}"), sign_color(i64::from(total))),
        &list
            .iter()
            .map(|(l, v)| {
                (
                    l.clone(),
                    theme::signed(i64::from(*v)),
                    sign_color(i64::from(*v)),
                )
            })
            .collect::<Vec<_>>(),
    );
}
/// One group and how it sees a change, in hundredths of a point, reason by reason.
struct Voice {
    group: GroupKind,
    strength: i32,
    view: i32,
    reasons: Reasons,
}
/// Supporters from the left, opponents from the right; width is strength.
fn voices_bar(ui: &mut Ui, world: &World, voices: &[Voice]) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
    let p = ui.painter();
    material::well(p, rect);
    let (mut left, mut right) = (rect.left() + 2.0, rect.right() - 2.0);
    let room = rect.width() - 4.0;
    let mut spans = vec![];
    for v in voices {
        let width = room * v.strength as f32 / 100.0;
        if v.view.abs() < 50 || width < 1.0 {
            continue;
        }
        let color = if v.view > 0 { GOOD } else { BAD };
        let color = if v.view.abs() >= 150 {
            color
        } else {
            color.lerp_to_gamma(INK, 0.42)
        };
        let x = if v.view > 0 { left } else { right - width };
        let part = Rect::from_min_size(
            Pos2::new(x, rect.top() + 2.0),
            Vec2::new((width - 1.5).max(1.0), rect.height() - 4.0),
        );
        p.rect_filled(part, 1.0, color);
        if width > 20.0 {
            glyph(p, part.center(), group_icon(v.group), 13.0, INK);
        }
        spans.push((part, v));
        if v.view > 0 {
            left += width;
        } else {
            right -= width;
        }
    }
    let at = response.hover_pos();
    let over = at.and_then(|at| spans.iter().find(|(r, _)| r.x_range().contains(at.x)));
    match over {
        Some((_, v)) => {
            response.on_hover_ui_at_pointer(|ui| {
                let name = world.group_name(&world.player, v.group);
                let points: Reasons = v.reasons.clone();
                reasons_tip(ui, name, &points, "");
                note(
                    ui,
                    format!(
                        "{}% of political strength. 100 points are one step of support.",
                        v.strength
                    ),
                );
            });
        }
        None => {
            response.on_hover_ui_at_pointer(|ui| {
                ui.set_max_width(280.0);
                note(
                    ui,
                    "Supporters stand on the left and opponents on the right. The gap in the middle has no firm view.",
                );
            });
        }
    }
}
fn stat(ui: &mut Ui, label: &str, value: i32, text: &str, tip: impl FnOnce(&mut Ui)) {
    measure(ui, label, value, text, grade(value, 35, 60), tip);
}
fn measure(
    ui: &mut Ui,
    label: &str,
    value: i32,
    text: &str,
    color: Color32,
    tip: impl FnOnce(&mut Ui),
) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
    let p = ui.painter();
    let track = Rect::from_min_max(
        Pos2::new(rect.right() - rect.width() * 0.46, rect.center().y - 4.0),
        Pos2::new(rect.right() - 46.0, rect.center().y + 4.0),
    );
    line(
        p,
        rect.left_center(),
        Align2::LEFT_CENTER,
        label,
        body(14.0),
        PARCHMENT,
        track.left() - rect.left() - 8.0,
    );
    bar(p, track, value as f32 / 100.0, color);
    p.text(
        rect.right_center(),
        Align2::RIGHT_CENTER,
        text,
        bold(14.0),
        PARCHMENT,
    );
    response.on_hover_ui(tip);
}
impl Charter {
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
    ) -> Option<Outcome> {
        let me = &world.player;
        let Some(b) = world.basic_law(me) else {
            empty(ui, "scroll", "No constitution is on record.");
            return None;
        };
        let mut leaves = vec![(Leaf::Articles, "Articles"), (Leaf::NewOrder, "New order")];
        if b.crown.is_some() {
            leaves.push((Leaf::Crown, "The crown"));
        } else if self.leaf == Leaf::Crown {
            self.leaf = Leaf::Articles;
        }
        leaves.push((Leaf::State, "The state"));
        tabs(ui, &mut self.leaf, &leaves);
        ui.add_space(4.0);
        let mut outcome = self.under_way(ui, content, world, b);
        outcome = interim(ui, content, world, b).or(outcome);
        match self.leaf {
            Leaf::Articles => self.articles(ui, content, world, b),
            Leaf::NewOrder => self.new_order(ui, content, world, b),
            Leaf::Crown => crown_page(ui, content, world, b),
            Leaf::State => state_page(ui, content, world, b),
        }
        .or(outcome)
    }
    /// The change of an article that is being decided now.
    fn under_way(
        &self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        b: &BasicLaw,
    ) -> Option<Outcome> {
        let me = &world.player;
        let a = b.amendment.as_ref()?;
        let (stage, reasons) = world.amendment_now(me)?;
        let mut outcome = None;
        theme::section(ui, "Change under way");
        theme::card(ui, |ui| {
            ui.label(
                RichText::new(format!(
                    "{}: {}",
                    a.to.article().label(),
                    a.to.label().to_lowercase()
                ))
                .font(bold(15.0))
                .color(PARCHMENT),
            );
            note(
                ui,
                format!(
                    "{}. {}, decided in {}.",
                    a.route.label(),
                    stage.body,
                    span(days_left(world, a.next))
                ),
            );
            if stage.need > 0 {
                forecast(ui, &stage.body, &reasons, stage.need);
            }
            for t in &a.tallies {
                let passed = t.yes >= t.need * 10;
                chip(
                    ui,
                    if passed { "check" } else { "close" },
                    &format!("{}: {}.{}% of {}%", t.body, t.yes / 10, t.yes % 10, t.need),
                    if passed { GOOD } else { BAD },
                );
            }
            let orders = [
                (CharterOrder::Canvass, "Campaign for it", "megaphone"),
                (CharterOrder::WithdrawAmendment, "Withdraw it", "close"),
            ];
            grid(ui, &orders, action_columns(ui), |ui, (o, label, icon)| {
                outcome = order_button(ui, content, world, act(o.clone()), label, icon)
                    .or(outcome.take());
            });
        });
        outcome
    }
    fn articles(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        b: &BasicLaw,
    ) -> Option<Outcome> {
        let mut outcome = None;
        for breach in &b.breaches {
            chip(
                ui,
                "warning",
                &format!(
                    "{} breaks the article on {}",
                    breach.law.label(),
                    breach.article.label().to_lowercase()
                ),
                BAD,
            )
            .on_hover_text("Civic movements, professionals and officials hold this against the government. Change the law or the article.");
        }
        let blocks: [(&str, &[Article]); 3] = [
            (
                "The state",
                &[
                    Article::Form,
                    Article::Answers,
                    Article::HeadChoice,
                    Article::HeadPowers,
                    Article::TermLength,
                    Article::TermLimit,
                    Article::Houses,
                    Article::Review,
                    Article::Territory,
                    Article::Religion,
                ],
            ),
            (
                "Rights",
                &[
                    Article::Speech,
                    Article::Assembly,
                    Article::Belief,
                    Article::Equality,
                    Article::Property,
                    Article::Trial,
                    Article::Privacy,
                    Article::Death,
                ],
            ),
            (
                "Rules",
                &[
                    Article::Emergency,
                    Article::Citizenship,
                    Article::Secession,
                    Article::Amending,
                ],
            ),
        ];
        for (title, list) in blocks {
            theme::section(ui, title);
            for a in list {
                let open = self.article == Some(*a);
                let now = b.provision(*a);
                let (rect, response) = row(ui, 28.0, a.label(), open);
                let p = ui.painter();
                let y = rect.center().y;
                let half = rect.left() + rect.width() * 0.44;
                glyph(
                    p,
                    Pos2::new(rect.left() + 16.0, y),
                    article_icon(*a),
                    15.0,
                    BRASS,
                );
                line(
                    p,
                    Pos2::new(rect.left() + 32.0, y),
                    Align2::LEFT_CENTER,
                    a.label(),
                    body(14.0),
                    MUTED,
                    half - rect.left() - 38.0,
                );
                let locked = b.entrenched.contains(a);
                line(
                    p,
                    Pos2::new(half, y),
                    Align2::LEFT_CENTER,
                    now.label(),
                    bold(14.0),
                    PARCHMENT,
                    rect.right() - half - if locked { 28.0 } else { 8.0 },
                );
                if locked {
                    glyph(p, Pos2::new(rect.right() - 14.0, y), "lock", 13.0, MUTED);
                }
                if response
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_ui(|ui| article_tip(ui, now, locked))
                    .clicked()
                {
                    self.article = (!open).then_some(*a);
                    self.to = None;
                }
                if open {
                    outcome = self.values(ui, content, world, b, *a).or(outcome);
                }
            }
        }
        history(ui, b);
        outcome
    }
    /// Every value of one article, and the way to it.
    fn values(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        b: &BasicLaw,
        article: Article,
    ) -> Option<Outcome> {
        let me = &world.player;
        let mut outcome = None;
        theme::card(ui, |ui| {
            note(ui, article.text());
            for v in article.values() {
                if b.has(v) {
                    chip(ui, "check", v.label(), GOOD).on_hover_text(v.definition().text);
                    continue;
                }
                let open = self.to == Some(v);
                if material::text_button(ui, true, v.label(), 14.0)
                    .on_hover_ui(|ui| article_tip(ui, v, false))
                    .clicked()
                {
                    self.to = (!open).then_some(v);
                }
                if !open {
                    continue;
                }
                note(ui, v.definition().text);
                let voices: Vec<Voice> = GroupKind::ALL
                    .iter()
                    .map(|k| {
                        let reasons = world.provision_view(me, *k, v);
                        Voice {
                            group: *k,
                            strength: world.group_strength(me, *k),
                            view: total_of(&reasons),
                            reasons,
                        }
                    })
                    .collect();
                voices_bar(ui, world, &voices);
                for route in AmendRoute::ALL {
                    if world.amendment_bar(me, v, *route).is_ok() {
                        let look = world.amendment_outlook(me, v, *route);
                        for (stage, reasons) in look.stages.iter().filter(|(s, _)| s.need > 0) {
                            forecast(ui, &stage.body, reasons, stage.need);
                        }
                    }
                    let action = act(CharterOrder::Amend {
                        to: v,
                        route: *route,
                    });
                    outcome = if *route == AmendRoute::Breach {
                        confirm_order_button(
                            ui,
                            content,
                            world,
                            action,
                            route.label(),
                            "warning",
                            "This breaks the constitution. If officials refuse, the government is likely to fall.",
                        )
                    } else {
                        order_button(ui, content, world, action, route.label(), "pen_nib")
                    }
                    .or(outcome.take());
                }
            }
        });
        outcome
    }
    fn new_order(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        b: &BasicLaw,
    ) -> Option<Outcome> {
        let me = &world.player;
        let mut outcome = None;
        if let Some(plan) = &b.overhaul {
            theme::section(ui, plan.aim.label());
            theme::card(ui, |ui| {
                note(ui, plan.aim.text());
                let pace = world.overhaul_pace(me, plan.aim);
                theme::meter(
                    ui,
                    plan.groundwork as f32 / 1000.0,
                    BRASS,
                    &format!("Groundwork {}%", plan.groundwork / 10),
                )
                .on_hover_ui(|ui| {
                    reasons_tip(ui, "Each month, in tenths of a percent", &pace, "");
                    note(
                        ui,
                        format!(
                            "A vote needs {}%. Force needs {}%.",
                            LAWFUL_GROUNDWORK / 10,
                            FORCE_GROUNDWORK / 10
                        ),
                    );
                });
                if let Some(l) = plan.launched {
                    note(
                        ui,
                        format!(
                            "{}. Decided in {}.",
                            l.road.label(),
                            span(days_left(world, l.decided))
                        ),
                    );
                }
                self.outlook(ui, content, world, plan.aim);
                let steps: Vec<_> = OverhaulStep::ALL
                    .iter()
                    .map(|s| (CharterOrder::TakeStep { step: *s }, s.label(), "plus"))
                    .collect();
                grid(ui, &steps, action_columns(ui), |ui, (o, label, icon)| {
                    outcome = order_button(ui, content, world, act(o.clone()), label, icon)
                        .or(outcome.take());
                });
                let lawful = CharterOrder::Launch {
                    road: OverhaulRoad::Lawful,
                };
                let force = CharterOrder::Launch {
                    road: OverhaulRoad::Force,
                };
                outcome =
                    order_button(ui, content, world, act(lawful), "Put it to a vote", "check")
                        .or(outcome.take());
                outcome = confirm_order_button(
                    ui,
                    content,
                    world,
                    act(force),
                    "Impose it by force",
                    "fist",
                    "People may be killed. Failure ends the government, and success leaves years of resistance and isolation.",
                )
                .or(outcome.take());
                outcome = order_button(
                    ui,
                    content,
                    world,
                    act(CharterOrder::DropPlans),
                    "Drop the plans",
                    "close",
                )
                .or(outcome.take());
            });
            return outcome;
        }
        note(
            ui,
            "A new political order takes years of preparation and meets resistance from the start. Open one to see who would support it and what other countries would do.",
        );
        for aim in Overhaul::ALL {
            let bar = world.overhaul_bar(me, *aim);
            if bar.is_err() {
                continue;
            }
            let open = self.aim == Some(*aim);
            let (rect, response) = row(ui, 32.0, aim.label(), open);
            let p = ui.painter();
            let y = rect.center().y;
            glyph(
                p,
                Pos2::new(rect.left() + 16.0, y),
                aim_icon(*aim),
                16.0,
                BRASS,
            );
            let backing = world.overhaul_backing(me, *aim);
            let word = match backing {
                ..=-120 => "Strong resistance",
                -119..=-30 => "Resistance",
                -29..=29 => "Divided",
                30..=119 => "Support",
                _ => "Strong support",
            };
            line(
                p,
                Pos2::new(rect.left() + 32.0, y),
                Align2::LEFT_CENTER,
                aim.label(),
                bold(14.0),
                PARCHMENT,
                rect.width() - 170.0,
            );
            p.text(
                Pos2::new(rect.right() - 10.0, y),
                Align2::RIGHT_CENTER,
                word,
                body(13.5),
                if backing.abs() < 30 {
                    MUTED
                } else {
                    sign_color(i64::from(backing))
                },
            );
            if response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(aim.text())
                .clicked()
            {
                self.aim = (!open).then_some(*aim);
            }
            if open {
                theme::card(ui, |ui| {
                    note(ui, aim.text());
                    self.outlook(ui, content, world, *aim);
                    outcome = order_button(
                        ui,
                        content,
                        world,
                        act(CharterOrder::Prepare { aim: *aim }),
                        "Begin to prepare it",
                        "strategy",
                    )
                    .or(outcome.take());
                });
            }
        }
        outcome
    }
    fn outlook(&self, ui: &mut Ui, content: &Content, world: &World, aim: Overhaul) {
        let me = &world.player;
        let look = world.overhaul_outlook(content, me, aim);
        let voices: Vec<Voice> = look
            .groups
            .iter()
            .map(|(k, view)| Voice {
                group: *k,
                strength: world.group_strength(me, *k),
                view: *view,
                reasons: world.overhaul_parts(me, *k, aim),
            })
            .collect();
        voices_bar(ui, world, &voices);
        let closed = |r: &Regime| !r.competitive();
        if world.politics_of(me).is_some_and(|p| closed(&p.regime))
            && aim.goal().regime.is_some_and(|r| !closed(&r))
        {
            let (granted, first) = world.freedoms_granted(me);
            chip(
                ui,
                "scroll",
                &format!("Freedoms granted: {granted} of 12, at the start {first}"),
                if granted > first { GOOD } else { MUTED },
            )
            .on_hover_ui(|ui| {
                ui.set_max_width(340.0);
                note(ui, "Each freedom granted since the start makes every group less afraid of a new system.");
                note(ui, "Articles: speech, assembly, belief, equality, fair trial and privacy, once they are no longer denied.");
                note(ui, "Laws: press, ballot, courts, police, free unions and elected local councils.");
            });
        }
        for (road, list) in [
            (OverhaulRoad::Lawful, &look.lawful),
            (OverhaulRoad::Force, &look.force),
        ] {
            let odds = world.overhaul_chance(me, aim, road);
            let (rect, response) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
            let p = ui.painter();
            line(
                p,
                rect.left_center(),
                Align2::LEFT_CENTER,
                road.label(),
                body(14.0),
                PARCHMENT,
                rect.width() - 100.0,
            );
            p.text(
                rect.right_center(),
                Align2::RIGHT_CENTER,
                format!("{odds}% today"),
                bold(14.0),
                chance_color(odds),
            );
            response.on_hover_ui(|ui| {
                reasons_tip(ui, road.label(), list, "%");
                note(ui, "The chance always stays between 1% and 95%.");
            });
        }
        let mean = |sign: i32| {
            look.abroad
                .iter()
                .filter(|(_, v)| v.signum() == sign)
                .count()
        };
        let (warm, cold) = (mean(1), mean(-1));
        if warm + cold > 0 {
            chip(
                ui,
                "globe",
                &format!("Abroad: {warm} warmer, {cold} colder"),
                if warm >= cold { GOOD } else { BAD },
            )
            .on_hover_ui(|ui| {
                ui.set_max_width(320.0);
                let mut list = look.abroad.clone();
                list.sort_by_key(|(c, v)| (*v, c.clone()));
                for (c, v) in list.iter().take(14) {
                    let name = content.country(c).map_or(c.0.as_str(), |d| d.name.as_str());
                    ui.label(
                        RichText::new(format!("{name} {}", theme::signed(i64::from(*v))))
                            .font(body(13.5))
                            .color(sign_color(i64::from(*v))),
                    );
                }
            });
        }
        for w in &look.warnings {
            note(ui, format!("{w}."));
        }
    }
}
fn article_tip(ui: &mut Ui, v: Provision, locked: bool) {
    ui.set_max_width(320.0);
    ui.label(
        RichText::new(v.label())
            .font(display(16.0))
            .color(BRASS_BRIGHT),
    );
    note(ui, v.definition().text);
    let barred: Vec<&str> = STATUTES
        .iter()
        .filter(|d| v.forbids(d.law))
        .map(|d| d.law.label())
        .collect();
    if !barred.is_empty() {
        ui.label(
            RichText::new(format!("Forbids: {}", barred.join(", ")))
                .font(body(13.5))
                .color(WARN),
        );
    }
    if locked {
        note(
            ui,
            "Protected by the constitution. Only a constituent assembly can change it.",
        );
    }
}
/// A vote as it would go today, against the share it needs.
fn forecast(ui: &mut Ui, title: &str, reasons: &Reasons, need: i32) {
    let yes = total_of(reasons).clamp(1, 99);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
    let p = ui.painter();
    let track = Rect::from_min_max(
        Pos2::new(rect.right() - rect.width() * 0.42, rect.center().y - 4.0),
        Pos2::new(rect.right() - 96.0, rect.center().y + 4.0),
    );
    line(
        p,
        rect.left_center(),
        Align2::LEFT_CENTER,
        title,
        body(14.0),
        PARCHMENT,
        track.left() - rect.left() - 8.0,
    );
    let color = if yes >= need { GOOD } else { BAD };
    if track.width() > 20.0 {
        bar(p, track, yes as f32 / 100.0, color);
        p.vline(
            track.left() + track.width() * need as f32 / 100.0,
            (track.top() - 3.0)..=(track.bottom() + 3.0),
            Stroke::new(2.0_f32, PARCHMENT),
        );
    }
    p.text(
        rect.right_center(),
        Align2::RIGHT_CENTER,
        format!("{yes}% of {need}%"),
        bold(13.5),
        color,
    );
    response.on_hover_ui(|ui| reasons_tip(ui, title, reasons, "%"));
}
fn history(ui: &mut Ui, b: &BasicLaw) {
    if b.annals.is_empty() {
        return;
    }
    theme::section(ui, "History of the constitution");
    for r in b.annals.iter().rev().take(10) {
        note(ui, format!("{}  {}", short_date(r.day), r.text));
    }
}
/// A country whose people expect a parliament and have none.
fn interim(ui: &mut Ui, content: &Content, world: &World, b: &BasicLaw) -> Option<Outcome> {
    let i = b.interim?;
    let me = &world.player;
    let mut outcome = None;
    theme::section(ui, "No elected parliament");
    theme::card(ui, |ui| {
        match i.promised {
            Some(d) => note(ui, format!("Elections are promised for {}.", short_date(d))),
            None => note(
                ui,
                "No date for elections has been set. Demands grow at home and abroad.",
            ),
        }
        theme::meter(
            ui,
            i.pressure as f32 / 100.0,
            grade(100 - i.pressure, 35, 60),
            &format!("Pressure {}%", i.pressure),
        )
        .on_hover_ui(|ui| {
            reasons_tip(ui, "Pressure each month", &world.interim_reasons(me), "");
            note(ui, "At 100% demonstrations break out across the country.");
        });
        let orders: Vec<_> = InterimAnswer::ALL
            .iter()
            .map(|a| (CharterOrder::Interim { answer: *a }, a.label(), "calendar"))
            .collect();
        grid(ui, &orders, action_columns(ui), |ui, (o, label, icon)| {
            outcome =
                order_button(ui, content, world, act(o.clone()), label, icon).or(outcome.take());
        });
    });
    outcome
}
fn crown_page(ui: &mut Ui, content: &Content, world: &World, b: &BasicLaw) -> Option<Outcome> {
    let me = &world.player;
    let c = b.crown.as_ref()?;
    let mut outcome = None;
    theme::section(ui, &c.house);
    let rules = b.has(Provision::RulingCrown);
    note(
        ui,
        if rules {
            "The monarch governs. The respect they enjoy follows the record of the government."
        } else {
            "The monarch represents the state and does not govern."
        },
    );
    note(ui, &format!("Reigning monarch, born {}.", c.born));
    stat(
        ui,
        "Respect for the monarch",
        c.respect,
        &format!("{}%", c.respect),
        |ui| note(ui, "Respect makes a succession safer."),
    );
    if let Some(d) = c.regency_until {
        chip(
            ui,
            "hourglass",
            &format!("A regent governs until {}", short_date(d)),
            WARN,
        );
    }
    if let Some(d) = c.disputed_until {
        chip(
            ui,
            "warning",
            &format!("Disputed crown, settled by {}", short_date(d)),
            BAD,
        );
    }
    let list = world.succession_reasons(me);
    let safe = total_of(&list).clamp(5, 97);
    stat(
        ui,
        "Chance of an undisputed succession",
        safe,
        &format!("{safe}%"),
        |ui| reasons_tip(ui, "If the crown passed on today", &list, "%"),
    );
    theme::section(ui, "Line of succession");
    if c.heirs.is_empty() {
        empty(ui, "user", "Nobody is in line for the crown.");
    }
    for (n, h) in c.heirs.iter().enumerate() {
        let age = world.heir_age(h);
        let word = if age < REGNAL_AGE { ", a child" } else { "" };
        note(
            ui,
            &format!("{} in line, born {}{word}.", ordinal(n + 1), h.born),
        );
        stat(
            ui,
            "Acceptance of the claim",
            h.claim,
            &format!("{}%", h.claim),
            |ui| {
                note(
                    ui,
                    "How widely this claim to the crown is accepted. A weak claim can be disputed.",
                )
            },
        );
        if rules && n > 0 {
            let order = CharterOrder::NameHeir { heir: n as u32 };
            outcome = order_button(
                ui,
                content,
                world,
                act(order),
                "Name as first in line",
                "crown",
            )
            .or(outcome);
        }
    }
    ui.add_space(4.0);
    outcome = confirm_order_button(
        ui,
        content,
        world,
        act(CharterOrder::Abdicate),
        if rules {
            "Abdicate"
        } else {
            "Ask the monarch to abdicate"
        },
        "door_open",
        "The first in line takes the crown at once. A weak claim can be disputed.",
    )
    .or(outcome);
    outcome
}
fn state_page(ui: &mut Ui, content: &Content, world: &World, b: &BasicLaw) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    let grip = world.state_grip(me);
    let v = total_of(&grip).clamp(0, 100);
    theme::section(ui, "What the state can carry out");
    stat(ui, "Orders that are followed", v, &format!("{v}%"), |ui| {
        reasons_tip(ui, "How far orders reach", &grip, "%");
        note(
            ui,
            "Laws and decrees are enforced less fully where this is low.",
        );
    });
    for r in StateReform::ALL {
        let v = b.capacity.part(*r) / 10;
        stat(ui, r.label(), v, &format!("{v}%"), |ui| {
            note(ui, "Reform raises this over years. Disorder wears it down.");
        });
        if b.programme.is_some_and(|x| x.what == *r) {
            let until = b.programme.expect("programme").until;
            chip(
                ui,
                "hammer",
                &format!("Reform runs until {}", short_date(until)),
                GOOD,
            );
        } else if b.programme.is_none() {
            let order = CharterOrder::Reform { what: *r };
            outcome = order_button(ui, content, world, act(order), "Begin a reform", "hammer")
                .or(outcome);
        }
    }
    theme::section(ui, "Political culture");
    note(
        ui,
        "What people are used to. It shapes how every group sees a law or an article, and it changes over a generation.",
    );
    for a in CultureAxis::ALL {
        let v = b.culture.value(*a) / 10;
        // A description of a people, neither good nor bad.
        measure(ui, a.label(), v, &format!("{v}%"), BRASS, |ui| {
            ui.set_max_width(300.0);
            note(ui, a.text());
        });
    }
    let sway = world.sway_reasons(me);
    if !sway.is_empty() {
        theme::section(ui, "Unequal elections");
        let total = total_of(&sway);
        chip(
            ui,
            "percent",
            &format!("+{}.{}% for the party in power", total / 10, total % 10),
            WARN,
        )
        .on_hover_ui(|ui| reasons_tip(ui, "Tenths of a percent of the vote", &sway, ""));
        note(
            ui,
            "Votes are counted as they fall. A failing government can still lose.",
        );
    }
    outcome
}

// ---- Map mode --------------------------------------------------------------

fn freedom_color(v: i32) -> Color32 {
    let (low, mid, high) = (
        Color32::from_rgb(150, 52, 62),
        Color32::from_rgb(206, 164, 78),
        Color32::from_rgb(70, 150, 120),
    );
    if v < 50 {
        low.lerp_to_gamma(mid, v.max(0) as f32 / 50.0)
    } else {
        mid.lerp_to_gamma(high, (v - 50).min(50) as f32 / 50.0)
    }
}
pub(in crate::grand) fn freedom_shade(world: &World, code: &str) -> Option<Shade> {
    let b = world.basic_law(&id(code))?;
    Some(Shade {
        fill: freedom_color(b.freedom()),
        stripe: (!b.breaches.is_empty()).then_some(INK),
    })
}
pub(in crate::grand) fn freedom_legend() -> Vec<(Color32, String)> {
    vec![
        (
            freedom_color(90),
            "Free elections and protected rights".into(),
        ),
        (freedom_color(55), "Elections, with limited rights".into()),
        (freedom_color(20), "No free elections, some rights".into()),
        (freedom_color(0), "No free elections, few rights".into()),
        (Color32::from_gray(120), "Smaller state, no record".into()),
    ]
}
pub(in crate::grand) fn freedom_hint(world: &World, code: &str) -> Option<String> {
    let b = world.basic_law(&id(code))?;
    Some(format!(
        "{} · freedom {} of 100",
        b.provision(Article::Form).label(),
        b.freedom()
    ))
}
