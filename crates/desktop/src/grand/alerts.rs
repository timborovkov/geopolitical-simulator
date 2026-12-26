//! Alerts for the pennants hanging from the top bar, and the right-hand outliner.
use super::power::{HOLD_DAYS, rank_of};
use super::*;

/// Where an alert takes the player.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AlertTarget {
    Nation,
    Agendas,
    /// Reopen shelved decisions and proposals with [`decisions::reopen`].
    Decisions,
    Envoys,
    Military,
    Treasury,
    Finance,
    Policies,
    Industry,
    /// The energy page, at one passage, pipeline or the power supply.
    Route(String),
    Research,
    Politics,
    Diplomacy(CountryId),
    Council,
    /// One organisation; true opens its votes.
    Organisation(u64, bool),
    Intelligence(Option<CountryId>),
    Minor(String),
    Nuclear,
    /// The provinces, or one of them.
    Province(Option<String>),
    /// The page of uprisings.
    Uprisings,
    /// The page of disasters, epidemics and climate.
    Shocks,
    /// The page of movements for self-rule.
    Movements,
    /// The pages on unions and statehood.
    Statehood,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alert {
    pub icon: &'static str,
    pub color: Color32,
    pub title: String,
    pub text: String,
    pub target: AlertTarget,
}
/// Everything that deserves attention today, most urgent first.
pub fn alerts(content: &Content, world: &World) -> Vec<Alert> {
    let mut found: Vec<Alert> = vec![];
    let Some(state) = state(world) else {
        return found;
    };
    let me = &world.player;
    let Some(nation) = state.nations.get(me) else {
        return found;
    };
    found.extend(casus::alerts(content, world));
    found.extend(theatre::alerts(content, world));
    found.extend(provinces::alerts(content, world));
    found.extend(rebellion::alerts(content, world));
    found.extend(shocks::alerts(content, world));
    found.extend(movements::alerts(world));
    found.extend(energy::alerts(content, world));
    let c = world.player_country();
    let mut add = |icon, color, title: String, text: String, target| {
        found.push(Alert {
            icon,
            color,
            title,
            text,
            target,
        });
    };
    for war in state.wars_of(me) {
        let score = war.score_for(me);
        if score <= -40 {
            add(
                "sword",
                BAD,
                "We are losing a war".into(),
                format!(
                    "The {} stands at {}. Change stance, or look for a way out.",
                    war_name(content, war),
                    theme::signed(i64::from(score))
                ),
                AlertTarget::Military,
            );
        }
    }
    if !state.decisions.is_empty() {
        let first = state
            .decisions
            .iter()
            .min_by_key(|d| d.expires)
            .expect("a pending decision");
        let title = (world.decision_card(content, first))
            .map_or_else(|| "A decision".to_string(), |card| card.title);
        add(
            "scroll",
            BRASS_BRIGHT,
            "Decision pending".into(),
            format!(
                "{title}: {} left to answer.",
                span(days_left(world, first.expires))
            ),
            AlertTarget::Decisions,
        );
    }
    if let Some(first) = state.proposals.iter().min_by_key(|p| p.expires) {
        add(
            "envelope",
            BRASS_BRIGHT,
            "Offer awaiting an answer".into(),
            format!(
                "{} expects a reply within {}.",
                name_of(content, &first.from.0),
                span(days_left(world, first.expires))
            ),
            AlertTarget::Decisions,
        );
    }
    if c.arrears.0 > 0 {
        add(
            "coins",
            BAD,
            "Bills unpaid".into(),
            match world
                .strategy
                .as_ref()
                .map(|s| s.economy.lands.get(&world.player.0))
            {
                Some(Some(l)) if l.pays < 1000 => format!(
                    "The state owes {} and pays only {}% of its wages, benefits and orders.",
                    money(c.arrears.0),
                    l.pays / 10
                ),
                _ => format!(
                    "The state owes {}. Raise cash before services suffer.",
                    money(c.arrears.0)
                ),
            },
            AlertTarget::Treasury,
        );
    }
    let own = state.economy.books.contains_key(&me.0);
    if let Some(l) = state.economy.lands.get(&me.0).filter(|_| own) {
        // Nobody spends the player's money, so a hoard has to be pointed out.
        let months = l.treasury / (l.flows.outlays * 13 / 3).max(1);
        if months >= 9 && l.flows.revenue() > l.flows.outlays {
            add(
                "coins",
                BRASS_BRIGHT,
                "Money lies idle".into(),
                format!(
                    "The Treasury holds {months} months of spending and still grows. More building, better services, repaid debt or lower taxes would put it to use."
                ),
                AlertTarget::Treasury,
            );
        }
    }
    for a in politics::alerts(content, world) {
        add(a.icon, a.color, a.title, a.text, a.target);
    }
    let settled = c.report.energy_coverage > 0 || c.report.food_coverage > 0;
    for (value, icon, title, thing) in [
        (c.report.food_coverage, "grains", "Food shortage", "food"),
        (
            c.report.energy_coverage,
            "lightning",
            "Energy shortage",
            "energy",
        ),
    ] {
        if settled && value < 90 {
            add(
                icon,
                if value < 70 { BAD } else { WARN },
                title.into(),
                format!("Only {value}% of {thing} needs are met. Approval will follow."),
                AlertTarget::Policies,
            );
        }
    }
    let mut at_war = false;
    for war in state.wars_of(me) {
        at_war = true;
        let friends = if war.side(me) == Some(true) {
            &war.attackers
        } else {
            &war.defenders
        };
        for ally in state.partners(me, Pact::Alliance) {
            if !friends.contains(&ally) && war.leads(me) {
                add(
                    "shield",
                    INFO,
                    format!("{} is standing aside", name_of(content, &ally.0)),
                    format!("Your ally has not joined the {}.", war_name(content, war)),
                    AlertTarget::Diplomacy(ally.clone()),
                );
            }
        }
    }
    for ally in state.partners(me, Pact::Alliance) {
        if let Some(war) = state.wars_of(&ally).find(|w| w.side(me).is_none()) {
            add(
                "shield",
                WARN,
                format!("{} is at war", name_of(content, &ally.0)),
                format!("The {} may bring a call to arms.", war_name(content, war)),
                AlertTarget::Diplomacy(ally.clone()),
            );
        }
    }
    if at_war && nation.readiness < 45 {
        add(
            "shield",
            BAD,
            "Forces not ready".into(),
            format!(
                "Readiness is {}% in wartime. Mobilise to restore it.",
                nation.readiness
            ),
            AlertTarget::Military,
        );
    }
    if at_war && nation.exhaustion >= 60 {
        add(
            "sad",
            WARN,
            "The country is weary".into(),
            format!(
                "War exhaustion has reached {}%. Seek terms while you can.",
                nation.exhaustion
            ),
            AlertTarget::Military,
        );
    }
    for code in state.sphere_members(me) {
        let share = state.minors[code].influence.get(me).copied().unwrap_or(0);
        let trend = world.minor_trend(content, code, me);
        if share < SPHERE_LOSS + 8 && trend <= 0 {
            add(
                "globe",
                WARN,
                format!("{} is drifting away", name_of(content, code)),
                format!("Your share is {share}%. Below {SPHERE_LOSS}% it leaves your sphere."),
                AlertTarget::Minor(code.clone()),
            );
        }
    }
    for (letter, pending) in world.focus_desk(me) {
        let until = CampaignDay::new(pending.arrives.units() + FOCUS_LETTER_DAYS);
        add(
            "envelope",
            WARN,
            letter.title.into(),
            format!(
                "A letter wants an answer within {}.",
                span(days_left(world, until))
            ),
            AlertTarget::Agendas,
        );
    }
    if let Some(plan) = focus_plan(me) {
        let open = |mission: bool| {
            plan.focuses.iter().find(|f| {
                f.is_mission() == mission
                    && world.focus_status(content, me, f.id) == FocusStatus::Open
            })
        };
        if let Some(f) = open(true) {
            add(
                "flag_banner",
                GOOD,
                "A mission can be claimed".into(),
                format!("{}: the world is as your plan wanted it.", f.name),
                AlertTarget::Agendas,
            );
        }
        if nation.agenda.is_none() && open(false).is_some() {
            add(
                "hexagon",
                BRASS_BRIGHT,
                "No national focus chosen".into(),
                "Your government is drifting. Pick a focus from the tree.".into(),
                AlertTarget::Agendas,
            );
        }
    }
    let idle = world.envoy_slots(content, me) - nation.envoys.len() as i32;
    if idle > 0 {
        add(
            "briefcase",
            BRASS_BRIGHT,
            if idle == 1 {
                "An envoy is idle".into()
            } else {
                format!("{idle} envoys are idle")
            },
            "Post them to regional states to build influence, or to a power to warm relations."
                .into(),
            AlertTarget::Envoys,
        );
    }
    if state.ambition_won.is_none() {
        let goals = world.ambition_goals(content, state.ambition);
        let met = goals.iter().filter(|g| g.met).count();
        if !goals.is_empty() && met == goals.len() {
            add(
                "trophy",
                GOOD,
                format!("{} within reach", state.ambition.label()),
                format!(
                    "Every goal is met. Keep it up for {:.1} more years.",
                    HOLD_DAYS.saturating_sub(state.ambition_days) as f32 / 365.0
                ),
                AlertTarget::Nation,
            );
        } else if goals.len() > 1 && met + 1 == goals.len() {
            let last = goals.iter().find(|g| !g.met).expect("one goal left");
            add(
                "trophy",
                BRASS_BRIGHT,
                "One goal from your ambition".into(),
                format!("Still to do: {}.", last.label),
                AlertTarget::Nation,
            );
        }
    }
    if c.approval < 30 {
        add(
            "sad",
            BAD,
            "Public support is collapsing".into(),
            format!("Approval is {}%.", c.approval),
            AlertTarget::Policies,
        );
    }
    for (rows, target) in [
        (economy::alerts(world), AlertTarget::Industry),
        (research::alerts(content, world), AlertTarget::Research),
    ] {
        for (icon, color, title, text) in rows {
            add(icon, color, title, text, target.clone());
        }
    }
    found.extend(council::alerts(content, world));
    found.extend(embassies::alerts(content, world));
    found.extend(super::trade::alerts(content, world));
    found.extend(finance::alerts(content, world));
    found.extend(nuclear::alerts(content, world));
    found.extend(intelligence::alerts(content, world));
    found.extend(unions::alerts(content, world));
    let urgency = |a: &Alert| match a.color {
        BAD => 0,
        WARN => 1,
        _ => 2,
    };
    found.sort_by_key(urgency);
    found
}
/// Size of one alert pennant.
pub const PENNANT: Vec2 = Vec2::new(34.0, 41.0);
/// The hanging cloth of a pennant. Returns the place for its sign.
fn pennant(ui: &Ui, rect: Rect, response: &Response, color: Color32) -> Pos2 {
    let p = ui.painter();
    let hot = response.hovered() || response.has_focus();
    // It drops a little when the pointer is on it.
    let drop = ui
        .ctx()
        .animate_bool_with_time(response.id.with("drop"), hot, 0.10)
        * 3.0;
    let low = rect.bottom() - 4.0 + drop;
    let shape = [
        rect.left_top(),
        rect.right_top(),
        Pos2::new(rect.right(), low - 9.0),
        Pos2::new(rect.center().x, low),
        Pos2::new(rect.left(), low - 9.0),
    ];
    p.add(egui::Shape::convex_polygon(
        shape.iter().map(|p| *p + Vec2::new(1.0, 3.0)).collect(),
        Color32::from_black_alpha(110),
        Stroke::NONE,
    ));
    let tint = if hot { 0.42 } else { 0.27 };
    material::shaped(
        p,
        &shape,
        material::PLATE.0.lerp_to_gamma(color, tint),
        material::BODY.1.lerp_to_gamma(color, tint * 0.6),
        color.gamma_multiply(if hot { 1.0 } else { 0.75 }),
    );
    rect.center_top() + Vec2::new(0.0, 16.0 + drop)
}
/// A pennant with the number of alerts that had no room. It opens a list of them.
pub fn more_button(ui: &mut Ui, rest: &[Alert]) -> Option<AlertTarget> {
    let worst = rest.first()?;
    let (rect, response) = ui.allocate_exact_size(PENNANT, Sense::click());
    let label = match rest.len() {
        1 => "1 more alert".to_owned(),
        n => format!("{n} more alerts"),
    };
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &label));
    let at = pennant(ui, rect, &response, worst.color);
    ui.painter().text(
        at,
        Align2::CENTER_CENTER,
        format!("+{}", rest.len()),
        bold(14.0),
        Color32::WHITE,
    );
    let response = response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(format!("{label}. Click to list them."));
    let mut chosen = None;
    egui::Popup::menu(&response)
        .gap(6.0)
        .frame(theme::window_frame().inner_margin(8))
        .show(|ui| {
            ui.set_width(270.0);
            egui::ScrollArea::vertical()
                .max_height(340.0)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    for alert in rest {
                        let (rect, response) = row(ui, 32.0, &alert.title, false);
                        let p = ui.painter();
                        glyph(
                            p,
                            rect.left_center() + Vec2::new(17.0, 0.0),
                            alert.icon,
                            16.0,
                            alert.color,
                        );
                        line(
                            p,
                            rect.left_center() + Vec2::new(33.0, 0.0),
                            Align2::LEFT_CENTER,
                            &alert.title,
                            bold(13.0),
                            PARCHMENT,
                            rect.width() - 40.0,
                        );
                        if response
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(theme::told(&alert.text))
                            .clicked()
                        {
                            chosen = Some(alert.target.clone());
                            ui.close();
                        }
                    }
                });
        });
    chosen
}
/// One alert as a pennant hanging from the bar, with its explanation on hover.
pub fn alert_button(ui: &mut Ui, alert: &Alert) -> Response {
    let (rect, response) = ui.allocate_exact_size(PENNANT, Sense::click());
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &alert.title));
    let at = pennant(ui, rect, &response, alert.color);
    let p = ui.painter();
    glyph(
        p,
        at + Vec2::new(0.0, 1.0),
        alert.icon,
        17.0,
        Color32::from_black_alpha(190),
    );
    glyph(
        p,
        at,
        alert.icon,
        17.0,
        alert.color.lerp_to_gamma(Color32::WHITE, 0.45),
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_ui(|ui| {
            ui.set_max_width(270.0);
            ui.label(
                RichText::new(&alert.title)
                    .font(display(17.0))
                    .color(alert.color),
            );
            ui.add(egui::Label::new(theme::told(&alert.text)).wrap());
        })
}
struct Entry<'a> {
    icon: &'a str,
    flag: Option<&'a str>,
    title: String,
    detail: String,
    color: Color32,
    progress: Option<f32>,
}
/// Whether the group being listed is unfolded; set by its heading.
fn unfolded(ui: &Ui) -> bool {
    ui.data(|d| d.get_temp(egui::Id::new("outliner-unfolded")))
        .unwrap_or(true)
}
fn entry(ui: &mut Ui, item: &Entry) -> Response {
    if !unfolded(ui) {
        let nowhere = ui.id().with(("folded", &item.title));
        return ui.interact(Rect::NOTHING, nowhere, Sense::hover());
    }
    let height = if item.progress.is_some() { 27.0 } else { 25.0 };
    let (rect, response) = row(ui, height, &item.title, false);
    let p = ui.painter();
    if let Some(share) = item.progress {
        let mut wash_rect = rect.shrink(1.0);
        wash_rect.set_width(wash_rect.width() * share.clamp(0.0, 1.0));
        p.rect_filled(wash_rect, 0.0, item.color.gamma_multiply(0.11));
    }
    let y = rect.center().y - if item.progress.is_some() { 2.0 } else { 0.0 };
    let icon_at = Pos2::new(rect.left() + 17.0, y);
    if let Some(code) = item.flag {
        paint_flag(
            ui.ctx(),
            p,
            Rect::from_center_size(icon_at, Vec2::new(20.0, 15.0)),
            code,
        );
    } else {
        glyph(p, icon_at, item.icon, 15.0, BRASS);
    }
    let value = p.text(
        Pos2::new(rect.right() - 8.0, y),
        Align2::RIGHT_CENTER,
        &item.detail,
        bold(13.0),
        item.color,
    );
    line(
        p,
        Pos2::new(rect.left() + 34.0, y),
        Align2::LEFT_CENTER,
        &item.title,
        body(13.5),
        PARCHMENT,
        value.left() - rect.left() - 42.0,
    );
    if let Some(share) = item.progress {
        let track = Rect::from_min_max(
            Pos2::new(rect.left(), rect.bottom() - 3.0),
            rect.right_bottom(),
        );
        p.rect_filled(track, 0.0, INK);
        let mut fill = track;
        fill.set_width(track.width() * share.clamp(0.0, 1.0));
        p.rect_filled(fill, 0.0, item.color);
    }
    response
}
/// Plate over a group of rows. Click it to fold the group away.
fn heading(ui: &mut Ui, label: &str) {
    ui.add_space(3.0);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 21.0), Sense::click());
    let key = egui::Id::new(("outliner-folded", label));
    let mut folded: bool = ui.data(|d| d.get_temp(key)).unwrap_or(false);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::CollapsingHeader, true, !folded, label)
    });
    if response.clicked() {
        folded = !folded;
        ui.data_mut(|d| d.insert_temp(key, folded));
    }
    ui.data_mut(|d| d.insert_temp(egui::Id::new("outliner-unfolded"), !folded));
    let p = ui.painter();
    material::header(p, rect, response.hovered() || response.has_focus());
    glyph(
        p,
        rect.left_center() + Vec2::new(11.0, 0.0),
        if folded { "caret_right" } else { "caret_down" },
        10.0,
        BRASS,
    );
    p.text(
        rect.left_center() + Vec2::new(21.0, -0.5),
        Align2::LEFT_CENTER,
        label,
        display(14.0),
        BRASS_BRIGHT,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand);
}
fn progress(world: &World, started: CampaignDay, ready: CampaignDay) -> f32 {
    let total = ready.units().saturating_sub(started.units()).max(1);
    1.0 - days_left(world, ready) as f32 / total as f32
}
/// Compact right-hand list of everything under way.
/// Rows without a destination of their own select the player's country.
pub fn outliner(ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
    let state = state(world)?;
    let me = &world.player;
    let nation = state.nations.get(me)?;
    let home = || Outcome::Select(me.clone());
    let mut outcome = None;
    ui.data_mut(|d| d.insert_temp(egui::Id::new("outliner-unfolded"), true));
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        let mut show = |ui: &mut Ui, item: Entry, target: Outcome| {
            if entry(ui, &item).clicked() {
                outcome = Some(target);
            }
        };
        if let Some((rank, score)) = rank_of(&world.power_ranking(content), me) {
            show(
                ui,
                Entry {
                    icon: "trophy",
                    flag: Some(&me.0),
                    title: format!("{} power", ordinal(rank)),
                    detail: score.total().to_string(),
                    color: BRASS_BRIGHT,
                    progress: None,
                },
                home(),
            );
        }
        if let Some(run) = &nation.agenda {
            heading(ui, "National focus");
            let (title, icon) = agendas::focus_label(content, me, &run.id);
            show(
                ui,
                Entry {
                    icon,
                    flag: None,
                    title,
                    detail: format!("{}d", days_left(world, run.ready)),
                    color: INFO,
                    progress: Some(progress(world, run.started, run.ready)),
                },
                home(),
            );
        }
        let wars: Vec<_> = state.wars_of(me).collect();
        if !wars.is_empty() {
            heading(ui, "Wars");
        }
        for war in wars {
            let foe = if war.side(me) == Some(true) {
                &war.defender
            } else {
                &war.attacker
            };
            let score = war.score_for(me);
            show(
                ui,
                Entry {
                    icon: "sword",
                    flag: Some(&foe.0),
                    title: format!("Against {}", name_of(content, &foe.0)),
                    detail: theme::signed(i64::from(score)),
                    color: sign_color(i64::from(score)),
                    progress: Some(0.5 + score as f32 / 200.0),
                },
                Outcome::OpenDiplomacy(foe.clone()),
            );
        }
        let crises: Vec<_> = state
            .statecraft
            .crises
            .iter()
            .filter_map(|c| Some((c, c.side(me)?)))
            .collect();
        if !crises.is_empty() {
            heading(ui, "Crises");
        }
        for (crisis, claimant) in crises {
            let foe = crisis.leader(!claimant);
            show(
                ui,
                Entry {
                    icon: "warning",
                    flag: Some(&foe.0),
                    title: format!("Against {}", name_of(content, &foe.0)),
                    detail: format!("{}d", days_left(world, crisis.phase_ends)),
                    color: BAD,
                    progress: Some(crisis.escalation as f32 / 100.0),
                },
                Outcome::Open(crate::Tab::Council),
            );
        }
        if let Some(bill) = state
            .politics
            .countries
            .get(me)
            .and_then(|p| p.bill.as_ref())
        {
            heading(ui, "Bill");
            show(
                ui,
                Entry {
                    icon: "gavel",
                    flag: None,
                    title: bill.law.label().into(),
                    detail: format!("{}d", days_left(world, bill.next_review)),
                    color: BRASS_BRIGHT,
                    progress: Some(f32::from(bill.phase) / world.bill_route(me, bill).len() as f32),
                },
                Outcome::Open(crate::Tab::Factions),
            );
        }
        if let Some(mine) = state.industry.nations.get(me) {
            let (rate, _) = world.research_rate(content, me);
            let active = &mine.research.active;
            if !active.is_empty() {
                heading(ui, "Research");
            }
            for run in active {
                let Some(t) = sim_core::tech(&run.tech) else {
                    continue;
                };
                let need = world.research_cost(me, t).0;
                let left = research::days_to_go(rate, active.len(), run.done, need);
                show(
                    ui,
                    Entry {
                        icon: t.icon,
                        flag: None,
                        title: t.name.into(),
                        detail: format!("{left}d"),
                        color: research::branch_color(t.branch),
                        progress: Some(run.done as f32 / need.max(1) as f32),
                    },
                    Outcome::Open(crate::Tab::Research),
                );
            }
            let sites = economy::ordered(world);
            if !sites.is_empty() {
                heading(ui, "Construction");
            }
            for site in sites.into_iter().take(5) {
                show(
                    ui,
                    Entry {
                        icon: site.icon,
                        flag: None,
                        title: site.title,
                        detail: site.days.map_or("—".into(), |d| format!("{d}d")),
                        color: GOOD,
                        progress: Some(site.done),
                    },
                    Outcome::Open(crate::Tab::Industry),
                );
            }
        }
        if !nation.recruits.is_empty() {
            heading(ui, "Training");
        }
        for recruit in &nation.recruits {
            show(
                ui,
                Entry {
                    icon: branch_icon(recruit.branch),
                    flag: None,
                    title: format!("{} +{}", recruit.branch.label(), recruit.points),
                    detail: format!("{}d", days_left(world, recruit.ready)),
                    color: INFO,
                    progress: Some(progress(world, recruit.started, recruit.ready)),
                },
                home(),
            );
        }
        let operations: Vec<_> = state
            .interventions
            .iter()
            .filter(|i| &i.actor == me)
            .collect();
        if !operations.is_empty() {
            heading(ui, "Interventions");
        }
        for run in operations {
            show(
                ui,
                Entry {
                    icon: "fist",
                    flag: Some(&run.target),
                    title: format!("{} ({}%)", name_of(content, &run.target), run.chance),
                    detail: format!("{}d", days_left(world, run.ready)),
                    color: WARN,
                    progress: Some(progress(world, run.started, run.ready)),
                },
                Outcome::SelectMinor(run.target.clone()),
            );
        }
        if !nation.envoys.is_empty() {
            heading(ui, "Envoys");
        }
        for envoy in &nation.envoys {
            let (detail, color, target) = match state.minors.get(&envoy.target) {
                Some(minor) => (
                    format!("{}%", minor.influence.get(me).copied().unwrap_or(0)),
                    PARCHMENT,
                    Outcome::SelectMinor(envoy.target.clone()),
                ),
                None => {
                    let other = id(&envoy.target);
                    let opinion = state.opinion(me, &other);
                    (
                        theme::signed(i64::from(opinion)),
                        opinion_color(opinion),
                        Outcome::OpenDiplomacy(other),
                    )
                }
            };
            show(
                ui,
                Entry {
                    icon: "briefcase",
                    flag: Some(&envoy.target),
                    title: name_of(content, &envoy.target),
                    detail,
                    color,
                    progress: None,
                },
                target,
            );
        }
        let projects = &world.player_country().projects;
        if !projects.is_empty() {
            heading(ui, "Programmes");
        }
        for project in projects.iter().take(6) {
            show(
                ui,
                Entry {
                    icon: "factory",
                    flag: None,
                    title: content
                        .policy(&project.policy)
                        .map_or_else(|| "Programme".into(), |p| p.name.clone()),
                    detail: format!("{}d", days_left(world, project.due_day)),
                    color: INFO,
                    progress: Some(progress(world, project.start_day, project.due_day)),
                },
                home(),
            );
        }
        if projects.len() > 6 && unfolded(ui) {
            note(ui, format!("and {} more", projects.len() - 6));
        }
    });
    outcome
}
