//! The energy page: power supply at home, fuel from abroad, sea passages and pipelines.
//! Also colours the Trade routes map mode and raises alerts about all of them.
use super::*;
use crate::map::routes::danger_color;

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Page {
    #[default]
    Power,
    Fuel,
    Seas,
    Pipelines,
}
#[derive(Default)]
pub(crate) struct Energy {
    pub page: Page,
    strait: Option<Strait>,
    line: Option<&'static str>,
    source: Option<PowerSource>,
}
fn order(order: RouteOrder) -> StrategyAction {
    StrategyAction::Route(order)
}
pub(crate) fn source_icon(source: PowerSource) -> &'static str {
    match source {
        PowerSource::Coal => "hard_hat",
        PowerSource::Oil => "drop",
        PowerSource::Gas => "fire",
        PowerSource::Nuclear => "atom",
        PowerSource::Hydro => "waves",
        PowerSource::Renewable => "plant",
    }
}
fn source_color(source: PowerSource) -> Color32 {
    match source {
        PowerSource::Coal => MUTED,
        PowerSource::Oil => theme::SCIENCE,
        PowerSource::Gas => theme::ECONOMY,
        PowerSource::Nuclear => theme::BRASS,
        PowerSource::Hydro => INFO,
        PowerSource::Renewable => theme::POLITICS,
    }
}
fn cargo_icon(cargo: RouteCargo) -> &'static str {
    match cargo {
        RouteCargo::Oil => "drop",
        RouteCargo::Gas => "fire",
        RouteCargo::Bulk => "grains",
        RouteCargo::Goods => "package",
    }
}
fn cargo_color(cargo: RouteCargo) -> Color32 {
    match cargo {
        RouteCargo::Oil => source_color(PowerSource::Oil),
        RouteCargo::Gas => source_color(PowerSource::Gas),
        RouteCargo::Bulk => good_color(Good::Grain),
        RouteCargo::Goods => INFO,
    }
}
/// Thousandths as a whole percent.
fn pct(v: i32) -> String {
    format!("{}%", (v + 5) / 10)
}
fn flow_color(flow: i32) -> Color32 {
    match flow {
        ..=399 => BAD,
        400..=849 => WARN,
        _ => GOOD,
    }
}
fn small(ui: &mut Ui, words: &str) {
    ui.add_space(5.0);
    ui.label(RichText::new(words).font(bold(12.5)).color(MUTED));
}
/// A two-line row: disc, title, detail, and a value at the right.
struct Entry<'a> {
    icon: &'static str,
    color: Color32,
    title: &'a str,
    detail: &'a str,
    value: String,
    tone: Color32,
    /// Filled share of the thin bar below, and its colour.
    bar: Option<(f32, Color32)>,
}
fn entry(ui: &mut Ui, e: &Entry, chosen: bool) -> Response {
    let (rect, response) = row(ui, 42.0, e.title, chosen);
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let p = ui.painter();
    let disc = rect.left_center() + Vec2::new(21.0, 0.0);
    p.circle_filled(disc, 14.0, e.color.gamma_multiply(0.18));
    glyph(p, disc, e.icon, 16.0, e.color);
    let value = p.layout_no_wrap(e.value.clone(), bold(14.0), e.tone);
    let right = rect.right() - 10.0;
    let edge = right - value.size().x;
    p.galley(
        Pos2::new(edge, rect.top() + 14.0 - value.size().y / 2.0),
        value,
        e.tone,
    );
    let left = rect.left() + 43.0;
    line(
        p,
        Pos2::new(left, rect.top() + 13.0),
        Align2::LEFT_CENTER,
        e.title,
        bold(14.0),
        PARCHMENT,
        edge - left - 8.0,
    );
    let bar = 84.0;
    line(
        p,
        Pos2::new(left, rect.top() + 29.0),
        Align2::LEFT_CENTER,
        e.detail,
        body(12.5),
        MUTED,
        right - left - if e.bar.is_some() { bar + 10.0 } else { 0.0 },
    );
    if let Some((share, color)) = e.bar {
        let well = Rect::from_min_size(
            Pos2::new(right - bar, rect.top() + 26.0),
            Vec2::new(bar, 6.0),
        );
        segments(p, well, &[(share.clamp(0.0, 1.0), color)], 1.0);
    }
    response
}
impl Energy {
    /// Show what a map mark or an alert names: `power`, `route:3` or `pipe:druzhba`.
    pub fn open(&mut self, key: &str) -> bool {
        if key == "power" {
            self.page = Page::Power;
        } else if let Some(s) = key
            .strip_prefix("route:")
            .and_then(|n| Strait::ALL.get(n.parse::<usize>().ok()?))
        {
            self.page = Page::Seas;
            self.strait = Some(*s);
        } else if let Some(l) = key.strip_prefix("pipe:").and_then(pipeline_line) {
            self.page = Page::Pipelines;
            self.line = Some(l.id);
        } else {
            return false;
        }
        true
    }
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        mine: &NationIndustry,
    ) -> Option<Outcome> {
        let routes = &state(world)?.routes;
        let Some(grid) = routes.grids.get(&world.player) else {
            empty(ui, "lightning", "The first reports arrive tomorrow.");
            return None;
        };
        ui.add_space(3.0);
        tabs(
            ui,
            &mut self.page,
            &[
                (Page::Power, "Power supply"),
                (Page::Fuel, "Fuel from abroad"),
                (Page::Seas, "Sea routes"),
                (Page::Pipelines, "Pipelines"),
            ],
        );
        ui.spacing_mut().item_spacing.y = 3.0;
        match self.page {
            Page::Power => self.power(ui, content, world, grid),
            Page::Fuel => self.fuel(ui, content, world, mine),
            Page::Seas => self.seas(ui, content, world),
            Page::Pipelines => self.pipelines(ui, content, world),
        }
    }

    // ---- Power supply -------------------------------------------------------------

    fn power(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        grid: &EnergyGrid,
    ) -> Option<Outcome> {
        let report = world.power_report(&world.player)?;
        let mut outcome = None;
        balance(ui, world, grid, &report);
        ui.add_space(4.0);
        mix(ui, grid, &report);
        let losses: Vec<_> = report.losses.iter().filter(|(_, v)| *v >= 500).collect();
        if !losses.is_empty() {
            small(ui, "Lost output");
            for (why, units) in losses {
                reason(ui, why, &format!("−{}", pct(units / 100)), WARN);
            }
        }
        theme::section(ui, "Priority in a shortage");
        outcome = order_choice(
            ui,
            content,
            world,
            PowerPriority::ALL
                .iter()
                .map(|p| {
                    let icon = match p {
                        PowerPriority::Share => "scales",
                        PowerPriority::Homes => "house",
                        PowerPriority::Industry => "factory",
                    };
                    let on = grid.priority == *p;
                    (
                        order(RouteOrder::Ration { priority: *p }),
                        p.label(),
                        icon,
                        on,
                    )
                })
                .collect(),
        )
        .or(outcome);
        theme::section(ui, "Power stations under way");
        if grid.plants.is_empty() {
            empty(ui, "hard_hat", "No power station is being built.");
        }
        for plant in &grid.plants {
            outcome = building(ui, content, world, plant).or(outcome);
        }
        theme::section(ui, "Build a power station");
        let columns = if ui.available_width() >= 440.0 { 3 } else { 2 };
        let shown = self.source;
        let mut picked = None;
        grid_of(ui, PowerSource::ALL, columns, |ui, source| {
            if station(ui, content, world, *source, shown == Some(*source)).clicked() {
                picked = Some(*source);
            }
        });
        if picked.is_some() {
            self.source = if picked == shown { None } else { picked };
        }
        if let Some(source) = self.source {
            outcome = sites(ui, content, world, source).or(outcome);
        }
        outcome
    }

    // ---- Fuel from abroad -----------------------------------------------------------

    fn fuel(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        mine: &NationIndustry,
    ) -> Option<Outcome> {
        let mut outcome = None;
        for (good, cargo) in [
            (Good::Oil, Some(RouteCargo::Oil)),
            (Good::Gas, Some(RouteCargo::Gas)),
            (Good::Coal, None),
        ] {
            theme::section(ui, good.label());
            balance_strip(ui, mine, good);
            let k = good.index();
            let abroad = mine.imported[k] * 1000 / mine.need[k].max(1);
            if let Some(cargo) = cargo.filter(|_| abroad >= 20) {
                self.ways(ui, content, world, cargo);
            } else if abroad < 20 {
                note(ui, "Imports are negligible.");
            }
            let suppliers = sellers(content, world, good, cargo);
            if abroad >= 20 && !suppliers.is_empty() {
                small(ui, "Suppliers");
                for s in suppliers.iter().take(4) {
                    source_row(ui, content, world, s);
                }
            }
            small(ui, "Reserve");
            outcome = reserve(ui, content, world, mine, good).or(outcome);
        }
        outcome
    }
    /// The ways one fuel takes into the country.
    fn ways(&mut self, ui: &mut Ui, content: &Content, world: &World, cargo: RouteCargo) {
        small(ui, "Import routes");
        let sources = world.energy_sources(content, &world.player, cargo);
        let hues = [
            cargo_color(cargo),
            INFO,
            BRASS,
            good_color(Good::Grain),
            good_color(Good::Chemicals),
        ];
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 13.0), Sense::hover());
        let parts: Vec<_> = sources
            .iter()
            .enumerate()
            .map(|(i, s)| (s.share as f32, hues[i % hues.len()]))
            .collect();
        segments(ui.painter(), rect, &parts, 1000.0);
        for (i, s) in sources.iter().enumerate() {
            let (rect, response) = row(ui, 24.0, &s.label, false);
            let p = ui.painter();
            let y = rect.center().y;
            p.rect_filled(
                Rect::from_center_size(Pos2::new(rect.left() + 12.0, y), Vec2::splat(9.0)),
                0.0,
                hues[i % hues.len()],
            );
            line(
                p,
                Pos2::new(rect.left() + 24.0, y),
                Align2::LEFT_CENTER,
                &s.label,
                body(13.5),
                PARCHMENT,
                rect.width() - 160.0,
            );
            p.text(
                Pos2::new(rect.right() - 92.0, y),
                Align2::RIGHT_CENTER,
                pct(s.share),
                bold(13.5),
                PARCHMENT,
            );
            p.text(
                Pos2::new(rect.right() - 8.0, y),
                Align2::RIGHT_CENTER,
                format!("{} arrives", pct(s.arrives)),
                body(12.5),
                flow_color(s.arrives),
            );
            let strait = Strait::ALL.iter().find(|x| s.label.ends_with(&x.the()));
            let hint = match (s.line, strait) {
                (Some(_), _) => "Click to see the pipeline.",
                (_, Some(_)) => "Click to see the passage.",
                _ => "Open sea. No government can close it.",
            };
            if response.on_hover_text(hint).clicked() {
                if let Some(id) = s.line {
                    self.line = Some(id);
                    self.page = Page::Pipelines;
                } else if let Some(s) = strait {
                    self.strait = Some(*s);
                    self.page = Page::Seas;
                }
            }
        }
        for (why, lost) in world.route_losses(&world.player, cargo) {
            if lost >= 20 {
                reason(ui, &why, &format!("−{} of imports", pct(lost)), BAD);
            }
        }
    }

    // ---- Sea routes -----------------------------------------------------------------

    fn seas(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
        let mut outcome = map_button(ui);
        let me = &world.player;
        let mut views: Vec<StraitView> = Strait::ALL
            .iter()
            .filter_map(|s| world.strait_view(content, me, *s))
            .collect();
        views.sort_by_key(|v| (-v.reliance, v.strait));
        for v in &views {
            let open = self.strait == Some(v.strait);
            let shores: Vec<String> = v
                .strait
                .info()
                .shores
                .iter()
                .map(|c| name_of(content, c))
                .collect();
            let detail = format!("Shores: {}", shores.join(", "));
            let tone = danger_color(v.own_grip.max(v.grip));
            let e = Entry {
                icon: if v.strait.info().canal {
                    "boat"
                } else {
                    "anchor"
                },
                color: tone,
                title: v.strait.label(),
                detail: if v.strait.can_close() {
                    &detail
                } else {
                    "Open ocean"
                },
                value: v.level.label().into(),
                tone,
                bar: Some((v.reliance as f32 / 1000.0, INFO)),
            };
            let response = entry(ui, &e, open).on_hover_text(format!(
                "{} of your foreign trade passes here. Danger {}.",
                pct(v.reliance),
                pct(v.grip)
            ));
            if response.clicked() {
                self.strait = (!open).then_some(v.strait);
            }
            if open {
                outcome = passage(ui, content, world, v).or(outcome);
            }
        }
        note(ui, "The bar shows how much of your trade passes there.");
        outcome
    }

    // ---- Pipelines --------------------------------------------------------------------

    fn pipelines(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
        let mut outcome = map_button(ui);
        let routes = &state(world)?.routes;
        let me = &world.player.0;
        type Lines<'a> = Vec<(&'static PipelineLine, &'a PipelineState)>;
        let (own, other): (Lines, Lines) = routes.lines().partition(|(l, _)| l.touches(me));
        let (plans, own): (Lines, Lines) = own
            .into_iter()
            .partition(|(_, p)| p.stage == PipelineStage::Planned);
        let abroad: Lines = other
            .into_iter()
            .filter(|(_, p)| p.stage != PipelineStage::Planned)
            .collect();
        for (title, none, lines) in [
            (
                "Your pipelines",
                "No large pipeline touches your country.",
                own,
            ),
            (
                "Lines you could build",
                "No planned line would serve your country.",
                plans,
            ),
            ("Elsewhere", "None.", abroad),
        ] {
            theme::section(ui, title);
            if lines.is_empty() {
                empty(ui, "path", none);
            }
            for (l, p) in lines {
                outcome = self.pipeline(ui, content, world, l, p).or(outcome);
            }
        }
        outcome
    }
    fn pipeline(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        l: &'static PipelineLine,
        p: &PipelineState,
    ) -> Option<Outcome> {
        let open = self.line == Some(l.id);
        let ends: Vec<String> =
            l.to.iter()
                .take(3)
                .map(|(c, _)| name_of(content, c))
                .collect();
        let detail = if l.customer(&world.player.0) > 0 {
            let from = name_of(content, l.from);
            let me = name_of(content, &world.player.0);
            match l.to.len() {
                1 => format!("{from} to {me}"),
                n => format!("{from} to {me} and {} more", n - 1),
            }
        } else if ends.is_empty() {
            format!("{} to the sea", name_of(content, l.from))
        } else {
            format!("{} to {}", name_of(content, l.from), ends.join(", "))
        };
        let (value, tone, bar) = match p.stage {
            PipelineStage::Open => (
                pct(p.flow),
                flow_color(p.flow),
                Some((p.flow as f32 / 1000.0, flow_color(p.flow))),
            ),
            PipelineStage::Building => {
                let share = p.done as f32 / l.days.max(1) as f32;
                (
                    format!("{:.0}% built", share * 100.0),
                    INFO,
                    Some((share, INFO)),
                )
            }
            PipelineStage::Planned => (money(l.cost), PARCHMENT, None),
        };
        let e = Entry {
            icon: cargo_icon(l.cargo),
            color: cargo_color(l.cargo),
            title: l.name,
            detail: &detail,
            value,
            tone,
            bar,
        };
        if entry(ui, &e, open).on_hover_text(l.capacity).clicked() {
            self.line = (!open).then_some(l.id);
        }
        if open {
            line_card(ui, content, world, l, p)
        } else {
            None
        }
    }
}
/// Who sells a fuel to the player: pipelines first, then the ships that bring the rest.
fn sellers(
    content: &Content,
    world: &World,
    good: Good,
    cargo: Option<RouteCargo>,
) -> Vec<Supplier> {
    let mut by_ship = world.suppliers(content, &world.player, good);
    let Some(cargo) = cargo else {
        return by_ship;
    };
    let mut out: Vec<Supplier> = vec![];
    for s in world.energy_sources(content, &world.player, cargo) {
        let Some(l) = s.line.and_then(pipeline_line) else {
            continue;
        };
        let origin = Origin::Power(id(l.from));
        match out.iter_mut().find(|o| o.origin == origin) {
            Some(o) => o.share += s.share,
            None => out.push(Supplier {
                origin,
                share: s.share,
            }),
        }
    }
    let sea = 1000 - out.iter().map(|s| s.share).sum::<i32>();
    by_ship.retain(|s| !out.iter().any(|o| o.origin == s.origin));
    let whole = by_ship.iter().map(|s| s.share).sum::<i32>().max(1);
    // Little gas travels by ship, and its sellers change from cargo to cargo.
    if cargo != RouteCargo::Gas || sea >= 500 {
        out.extend(by_ship.into_iter().map(|s| Supplier {
            share: s.share * sea / whole,
            ..s
        }));
    }
    out.sort_by_key(|s| -s.share);
    out
}
fn map_button(ui: &mut Ui) -> Option<Outcome> {
    let quote = Ok(Quote::default());
    ui.add_space(2.0);
    order_response(ui, "Show the routes on the map", "map", &quote, Tone::Plain)
        .clicked()
        .then_some(Outcome::MapMode(Lens::Routes))
}
fn grid_of<T>(ui: &mut Ui, items: &[T], columns: usize, cell: impl FnMut(&mut Ui, &T)) {
    super::super::grid(ui, items, columns, cell);
}
/// One reason and its number.
fn reason(ui: &mut Ui, why: &str, value: &str, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0), Sense::hover());
    let p = ui.painter();
    p.text(
        rect.right_center(),
        Align2::RIGHT_CENTER,
        value,
        bold(13.0),
        color,
    );
    line(
        p,
        rect.left_center(),
        Align2::LEFT_CENTER,
        why,
        body(13.5),
        PARCHMENT,
        rect.width() - 110.0,
    );
}

// ---- Parts of the power page ------------------------------------------------------

/// Supply against demand, and what a gap does to the country.
fn balance(ui: &mut Ui, world: &World, grid: &EnergyGrid, report: &PowerReport) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 78.0), Sense::hover());
    let p = ui.painter();
    material::well(p, rect);
    let share = report.supply() as f32 / report.demand.max(1) as f32;
    let excess = grid.excess();
    let color = match excess {
        ..=14 => GOOD,
        15..=59 => WARN,
        _ => BAD,
    };
    let center = rect.left_center() + Vec2::new(44.0, 0.0);
    ring(p, center, 28.0, 6.0, share, color);
    p.text(
        center,
        Align2::CENTER_CENTER,
        format!("{:.0}%", (share * 100.0).min(199.0)),
        display(17.0),
        PARCHMENT,
    );
    let left = rect.left() + 88.0;
    let width = rect.right() - left - 8.0;
    let head = match excess {
        ..=14 => "Supply meets demand",
        15..=59 => "Power shortage",
        _ => "Blackouts",
    };
    line(
        p,
        Pos2::new(left, rect.top() + 17.0),
        Align2::LEFT_CENTER,
        head,
        display(17.0),
        color,
        width,
    );
    line(
        p,
        Pos2::new(left, rect.top() + 38.0),
        Align2::LEFT_CENTER,
        &format!(
            "Industry runs at {}. Public mood {}.",
            pct(grid.industry_power() as i32),
            theme::signed(i64::from(grid.mood()))
        ),
        body(13.5),
        PARCHMENT,
        width,
    );
    let ahead = match world.power_runs_out(&world.player) {
        Some(1) => "Demand passes supply within a year.".to_string(),
        Some(years) => format!("Demand passes supply in about {years} years."),
        None => "Supply covers demand for at least three years.".into(),
    };
    line(
        p,
        Pos2::new(left, rect.top() + 58.0),
        Align2::LEFT_CENTER,
        &ahead,
        body(13.0),
        MUTED,
        width,
    );
    response.on_hover_ui(|ui| {
        let of = |units: i32| pct(units / 100);
        let mut lines: Vec<_> = PowerSource::ALL
            .iter()
            .filter(|s| report.ready[s.index()] > 0)
            .map(|s| {
                (
                    s.label().to_string(),
                    of(report.ready[s.index()]),
                    PARCHMENT,
                )
            })
            .collect();
        lines.push(("Demand".into(), format!("−{}", of(report.demand)), WARN));
        let gap = report.supply() - report.demand;
        breakdown(
            ui,
            "Power, where 100% is the demand of 2000",
            (
                format!("{}{}", if gap < 0 { "−" } else { "+" }, of(gap.abs())),
                sign_color(i64::from(gap)),
            ),
            &lines,
        );
        note(
            ui,
            "Cuts begin when the shortage exceeds its usual level, and grow over weeks.",
        );
    });
}
/// The electricity mix as one bar and its key.
fn mix(ui: &mut Ui, grid: &EnergyGrid, report: &PowerReport) {
    small(ui, "Generation by source. The line marks demand.");
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0), Sense::hover());
    let total = report.supply().max(report.demand).max(1) as f32;
    let parts: Vec<_> = PowerSource::ALL
        .iter()
        .map(|s| (report.ready[s.index()] as f32, source_color(*s)))
        .collect();
    segments(ui.painter(), rect, &parts, total);
    let x = rect.left() + rect.width() * report.demand as f32 / total;
    ui.painter().vline(
        x.min(rect.right() - 1.0),
        rect.y_range().expand(3.0),
        Stroke::new(2.0_f32, PARCHMENT),
    );
    ui.add_space(2.0);
    let supply = report.supply().max(1);
    let columns = if ui.available_width() >= 440.0 { 3 } else { 2 };
    grid_of(ui, PowerSource::ALL, columns, |ui, s| {
        let i = s.index();
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::hover());
        let p = ui.painter();
        let color = source_color(*s);
        glyph(
            p,
            rect.left_center() + Vec2::new(9.0, 0.0),
            source_icon(*s),
            15.0,
            color,
        );
        line(
            p,
            rect.left_center() + Vec2::new(22.0, 0.0),
            Align2::LEFT_CENTER,
            s.label(),
            body(13.0),
            PARCHMENT,
            rect.width() - 64.0,
        );
        p.text(
            rect.right_center() - Vec2::new(4.0, 0.0),
            Align2::RIGHT_CENTER,
            pct((i64::from(report.ready[i]) * 1000 / i64::from(supply)) as i32),
            bold(13.0),
            if report.ready[i] > 0 {
                PARCHMENT
            } else {
                FAINT
            },
        );
        response.on_hover_ui(|ui| {
            let lines = vec![
                (
                    "Stations could give".to_string(),
                    pct(grid.built[i] / 100),
                    PARCHMENT,
                ),
                (
                    "Held back".into(),
                    format!("−{}", pct((grid.built[i] - report.ready[i]).max(0) / 100)),
                    WARN,
                ),
            ];
            breakdown(ui, s.label(), (pct(report.ready[i] / 100), color), &lines);
            note(ui, s.about());
        });
    });
}
fn building(ui: &mut Ui, content: &Content, world: &World, plant: &EnergyPlant) -> Option<Outcome> {
    let place = world.province_name(content, &plant.province);
    let left = plant.days.saturating_sub(plant.done);
    let detail = format!("In {place}, {} left", span(left));
    let share = plant.done as f32 / plant.days.max(1) as f32;
    let e = Entry {
        icon: source_icon(plant.source),
        color: source_color(plant.source),
        title: plant.source.label(),
        detail: &detail,
        value: format!("+{}", pct(plant.source.size() / 100)),
        tone: GOOD,
        bar: Some((share, INFO)),
    };
    if entry(ui, &e, false)
        .on_hover_text("Click to see the province.")
        .clicked()
    {
        return Some(Outcome::SelectProvince(plant.province.clone()));
    }
    confirm_order_button(
        ui,
        content,
        world,
        order(RouteOrder::ScrapPlant { plant: plant.id }),
        "Stop building it",
        "close",
        "Half of the unspent money is refunded.",
    )
}
/// One kind of station as a tile: price, time and share.
fn station(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    source: PowerSource,
    chosen: bool,
) -> Response {
    let me = &world.player;
    let refusal = world.plant_refusal(me, source).err();
    let (rect, response) = row(ui, 60.0, source.label(), chosen);
    let p = ui.painter();
    let color = if refusal.is_some() {
        FAINT
    } else {
        source_color(source)
    };
    glyph(
        p,
        rect.left_top() + Vec2::new(18.0, 17.0),
        source_icon(source),
        19.0,
        color,
    );
    let left = rect.left() + 34.0;
    let width = rect.right() - left - 6.0;
    line(
        p,
        Pos2::new(left, rect.top() + 14.0),
        Align2::LEFT_CENTER,
        source.label(),
        bold(13.5),
        if refusal.is_some() { MUTED } else { PARCHMENT },
        width,
    );
    line(
        p,
        Pos2::new(left, rect.top() + 31.0),
        Align2::LEFT_CENTER,
        &money(world.plant_cost(content, me, source)),
        body(12.5),
        PARCHMENT,
        width,
    );
    line(
        p,
        Pos2::new(left, rect.top() + 47.0),
        Align2::LEFT_CENTER,
        &format!(
            "{}, +{}",
            span(source.days() as u32),
            pct(source.size() / 100)
        ),
        body(12.0),
        MUTED,
        width,
    );
    response.on_hover_ui(|ui| {
        ui.set_max_width(280.0);
        ui.label(
            RichText::new(source.label())
                .font(display(16.0))
                .color(source_color(source)),
        );
        note(ui, source.about());
        if let Some(why) = &refusal {
            ui.label(RichText::new(why).font(body(13.5)).color(BAD));
        }
    })
}
fn sites(ui: &mut Ui, content: &Content, world: &World, source: PowerSource) -> Option<Outcome> {
    let me = &world.player;
    if let Err(why) = world.plant_refusal(me, source) {
        empty(ui, "lock", &why);
        return None;
    }
    let mut outcome = None;
    let found = world.plant_sites(content, me, source);
    if found.is_empty() {
        empty(ui, "map_pin", "No province is suitable today.");
    }
    small(ui, "Suitable provinces");
    for (province, _) in found.into_iter().take(3) {
        let label = format!("Build in {}", world.province_name(content, &province));
        let action = order(RouteOrder::BuildPlant { source, province });
        outcome = order_button(ui, content, world, action, &label, "hammer").or(outcome);
    }
    outcome
}

// ---- One passage -------------------------------------------------------------------

fn passage(ui: &mut Ui, content: &Content, world: &World, v: &StraitView) -> Option<Outcome> {
    let me = &world.player;
    let s = world.strait(v.strait)?;
    let mut outcome = None;
    theme::card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        note(ui, v.strait.info().law);
        small(ui, "Your trade through it");
        ui.columns(2, |cells| {
            for (ui, (title, shares)) in cells
                .iter_mut()
                .zip([("Imports", &v.imports), ("Exports", &v.exports)])
            {
                for cargo in RouteCargo::ALL {
                    let share = shares[cargo.index()];
                    let (rect, _) = ui
                        .allocate_exact_size(Vec2::new(ui.available_width(), 18.0), Sense::hover());
                    let p = ui.painter();
                    let icon = rect.left_center() + Vec2::new(8.0, 0.0);
                    glyph(p, icon, cargo_icon(*cargo), 13.0, cargo_color(*cargo));
                    line(
                        p,
                        rect.left_center() + Vec2::new(19.0, 0.0),
                        Align2::LEFT_CENTER,
                        &format!("{title}: {}", cargo.label().to_lowercase()),
                        body(12.5),
                        PARCHMENT,
                        rect.width() - 56.0,
                    );
                    p.text(
                        rect.right_center(),
                        Align2::RIGHT_CENTER,
                        pct(share),
                        bold(12.5),
                        if share >= 200 { WARN } else { PARCHMENT },
                    );
                }
            }
        });
        small(ui, "Danger");
        theme::meter(
            ui,
            v.grip as f32 / 1000.0,
            danger_color(v.grip),
            &if v.own_grip == v.grip {
                format!("{} of 100", (v.grip + 5) / 10)
            } else {
                format!(
                    "{} of 100, {} for your ships",
                    (v.grip + 5) / 10,
                    (v.own_grip + 5) / 10
                )
            },
        );
        for (why, n) in &v.causes {
            reason(ui, why, &theme::signed(i64::from((n + 5) / 10)), WARN);
        }
        if v.target > v.grip + 20 {
            note(
                ui,
                format!("Heading for {} within weeks.", (v.target + 5) / 10),
            );
        } else if v.target + 20 < v.grip {
            note(ui, format!("Easing towards {}.", (v.target + 5) / 10));
        }
        small(ui, "Alternative route");
        note(ui, v.strait.info().detour);
        let victims = world.strait_victims(me, v.strait);
        if !victims.is_empty() {
            small(ui, "Dependent countries");
            ui.horizontal_wrapped(|ui| {
                for (id, share) in victims.iter().take(6) {
                    chip(
                        ui,
                        "flag",
                        &format!("{} {}", name_of(content, &id.0), pct(*share)),
                        INFO,
                    );
                }
            });
        }
        ui.add_space(4.0);
        let strait = v.strait;
        let mut press = |ui: &mut Ui, o: RouteOrder, label: &str, icon: &str| {
            if let Some(o) = order_button(ui, content, world, order(o), label, icon) {
                outcome = Some(o);
            }
        };
        let escorting = s.escorts.contains(me);
        press(
            ui,
            RouteOrder::Escort {
                strait,
                on: !escorting,
            },
            if escorting {
                "Withdraw the escorts"
            } else {
                "Escort your ships"
            },
            "shield",
        );
        let sweeping = s.sweepers.contains(me);
        if s.mines > 0 || sweeping {
            press(
                ui,
                RouteOrder::Sweep {
                    strait,
                    on: !sweeping,
                },
                if sweeping {
                    "Withdraw the minesweepers"
                } else {
                    "Sweep the mines"
                },
                "bomb",
            );
        }
        let held = s.closure.as_ref().is_some_and(|c| &c.by != me)
            || s.bars.iter().any(|b| &b.against == me);
        if held {
            press(
                ui,
                RouteOrder::Bargain { strait },
                "Pay for a year of passage",
                "handshake",
            );
        }
        if !v.keepers.contains(me) || !strait.can_close() {
            return;
        }
        small(ui, "Shore controls");
        if s.closure.as_ref().is_some_and(|c| &c.by == me) {
            press(ui, RouteOrder::Reopen { strait }, "Open it again", "check");
        }
        for measure in StraitMeasure::ALL {
            let icon = match measure {
                StraitMeasure::Search => "binoculars",
                StraitMeasure::Close => "prohibit",
                StraitMeasure::Mine => "bomb",
            };
            let action = order(RouteOrder::Obstruct {
                strait,
                measure: *measure,
            });
            let warning = "Every country that uses this passage will lower its opinion of you.";
            if let Some(o) =
                confirm_order_button(ui, content, world, action, measure.label(), icon, warning)
            {
                outcome = Some(o);
            }
        }
        // Those one might want to refuse: the least liked of all who sail here.
        let mut targets = victims.clone();
        if let Some(state) = state(world) {
            targets.sort_by_key(|(t, _)| state.opinion(me, t));
        }
        for (target, _) in targets.iter().take(3) {
            let on = !s.bars.iter().any(|b| &b.by == me && &b.against == target);
            let them = name_of(content, &target.0);
            let label = if on {
                format!("Refuse ships of {them}")
            } else {
                format!("Let ships of {them} pass")
            };
            let action = order(RouteOrder::Bar {
                strait,
                target: target.clone(),
                on,
            });
            let icon = if on { "lock" } else { "key" };
            if let Some(o) = order_button(ui, content, world, action, &label, icon) {
                outcome = Some(o);
            }
        }
    });
    outcome
}

// ---- One pipeline --------------------------------------------------------------------

fn line_card(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    l: &'static PipelineLine,
    p: &PipelineState,
) -> Option<Outcome> {
    let me = &world.player;
    let mut outcome = None;
    theme::card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        // The countries along the line, in the order the fuel passes them.
        ui.horizontal_wrapped(|ui| {
            let last = l.through.len();
            for (i, code) in std::iter::once(&l.from).chain(l.through).enumerate() {
                let valve = p.valves.get(*code);
                let color = match valve {
                    Some(PipelineValve::Shut) => BAD,
                    Some(_) => WARN,
                    None => GOOD,
                };
                let icon = if i == 0 { cargo_icon(l.cargo) } else { "path" };
                let role = if i == 0 {
                    "Supplier"
                } else {
                    "Transit country"
                };
                chip(ui, icon, &name_of(content, code), color).on_hover_text(match valve {
                    Some(PipelineValve::Shut) => format!("{role}. The valve is shut."),
                    Some(_) => format!("{role}. The valve is half open."),
                    None => format!("{role}. The valve is open."),
                });
                if i < last {
                    ui.label(icon_text("arrow_right", 13.0, MUTED));
                }
            }
        });
        reason(ui, "Carries", l.capacity, PARCHMENT);
        if l.sends > 0 {
            reason(
                ui,
                &format!(
                    "Share of the supplier's {} exports",
                    l.cargo.label().to_lowercase()
                ),
                &pct(l.sends),
                PARCHMENT,
            );
        }
        if l.fee > 0 {
            reason(ui, "Transit fees a year", &money(l.fee), PARCHMENT);
        }
        if !l.to.is_empty() {
            small(ui, "Customers, by share of their imports");
            for (code, share) in l.to {
                let tone = if *code == me.0 {
                    BRASS_BRIGHT
                } else {
                    PARCHMENT
                };
                reason(ui, &name_of(content, code), &pct(*share), tone);
            }
        }
        if p.stage == PipelineStage::Open {
            let causes = world.pipeline_causes(content, l.id);
            if !causes.is_empty() {
                small(ui, "Reasons for reduced flow");
            }
            for (why, v) in causes {
                reason(
                    ui,
                    &why,
                    &format!("{}%", theme::signed(i64::from(v / 10))),
                    BAD,
                );
            }
            if p.adapted >= 50 {
                note(
                    ui,
                    format!(
                        "Customers have found other sources for {} of what is missing.",
                        pct(p.adapted)
                    ),
                );
            }
        }
        ui.add_space(4.0);
        let line = || l.id.to_string();
        match p.stage {
            PipelineStage::Planned => {
                let action = order(RouteOrder::LayPipeline { line: line() });
                let o =
                    prime_order_button(ui, content, world, action, "Propose this line", "hammer");
                outcome = o;
            }
            PipelineStage::Building => {
                if p.builder.as_ref() == Some(me) {
                    outcome = confirm_order_button(
                        ui,
                        content,
                        world,
                        order(RouteOrder::DropPipeline { line: line() }),
                        "Abandon project",
                        "close",
                        "Partner governments will lower their opinion of you.",
                    );
                }
            }
            PipelineStage::Open => {
                if p.dispute.is_some_and(|d| d > world.day) && l.touches(&me.0) {
                    let action = order(RouteOrder::SettleFees { line: line() });
                    outcome =
                        order_button(ui, content, world, action, "Settle the fees", "handshake");
                }
                if p.damage >= 50 && l.touches(&me.0) {
                    let action = order(RouteOrder::Repair { line: line() });
                    outcome =
                        order_button(ui, content, world, action, "Send repair crews", "wrench")
                            .or(outcome.take());
                }
                let mine = world.valve_codes(me, l);
                if !mine.is_empty() {
                    small(ui, "Your valve");
                    let now = mine
                        .iter()
                        .filter_map(|c| p.valves.get(*c))
                        .min_by_key(|v| v.lets())
                        .copied()
                        .unwrap_or(PipelineValve::Open);
                    let options = PipelineValve::ALL
                        .iter()
                        .map(|v| {
                            let icon = match v {
                                PipelineValve::Open => "check",
                                PipelineValve::Half => "minus",
                                PipelineValve::Shut => "prohibit",
                            };
                            let action = order(RouteOrder::Valve {
                                line: line(),
                                setting: *v,
                            });
                            (action, v.label(), icon, *v == now)
                        })
                        .collect();
                    outcome = order_choice(ui, content, world, options).or(outcome.take());
                }
            }
        }
    });
    outcome
}

// ---- Alerts -------------------------------------------------------------------------

pub(crate) fn alerts(content: &Content, world: &World) -> Vec<alerts::Alert> {
    world
        .route_alerts(content, &world.player)
        .into_iter()
        .take(3)
        .map(|a| alerts::Alert {
            icon: match a.kind {
                RouteAlertKind::Passage => "anchor",
                RouteAlertKind::Pipeline => "path",
                RouteAlertKind::Power => "lightning",
            },
            color: if a.grave { BAD } else { WARN },
            title: a.title,
            text: a.text,
            target: alerts::AlertTarget::Route(match (a.strait, a.line) {
                (Some(s), _) => format!("route:{}", s.index()),
                (_, Some(l)) => format!("pipe:{l}"),
                _ => "power".into(),
            }),
        })
        .collect()
}

// ---- Map mode -------------------------------------------------------------------------

/// Country fills of the map mode: theme colours, darkened so that lanes stand out.
fn holder() -> Color32 {
    dim(theme::BRASS, 0.2)
}
fn transit() -> Color32 {
    dim(theme::ECONOMY, 0.35)
}
fn heavy() -> Color32 {
    dim(BAD, 0.4)
}
fn some() -> Color32 {
    dim(WARN, 0.55)
}
fn free() -> Color32 {
    dim(INFO, 0.4)
}
fn dim(color: Color32, by: f32) -> Color32 {
    color.lerp_to_gamma(theme::INK, by)
}
/// The passage a power leans on most.
fn heaviest(world: &World, code: &str) -> Option<(i32, Strait)> {
    let ledger = state(world)?.routes.ledgers.get(&id(code))?;
    Strait::ALL
        .iter()
        .filter(|s| s.can_close())
        .map(|s| (ledger.reliance(*s), *s))
        .max_by_key(|(v, s)| (*v, std::cmp::Reverse(*s)))
}
fn holds(code: &str) -> Option<Strait> {
    if code == "GRL" {
        return None; // Its keeper's straits are far away.
    }
    Strait::ALL
        .iter()
        .find(|s| s.can_close() && s.info().shores.contains(&code))
        .copied()
}
fn crossed<'a>(
    world: &'a World,
    code: &'a str,
) -> impl Iterator<Item = &'static PipelineLine> + 'a {
    state(world)
        .into_iter()
        .flat_map(|s| s.routes.lines())
        .filter(move |(l, p)| p.stage == PipelineStage::Open && l.crosses(code))
        .map(|(l, _)| l)
}
pub(crate) fn shade(world: &World, code: &str) -> Option<Shade> {
    let stripe = holds(code).map(|_| holder());
    let fill = match heaviest(world, code) {
        Some((v, _)) => match v {
            400.. => heavy(),
            200..=399 => some(),
            _ => free(),
        },
        None if stripe.is_some() => return Some(Shade::plain(holder())),
        None if crossed(world, code).next().is_some() => transit(),
        None => return None,
    };
    Some(Shade { fill, stripe })
}
pub(crate) fn legend() -> Vec<(Color32, String)> {
    vec![
        (heavy(), "Depends heavily on one passage".into()),
        (some(), "Depends on a passage".into()),
        (free(), "Little dependence".into()),
        (holder(), "Controls a passage".into()),
        (transit(), "Pipeline transit".into()),
    ]
}
pub(crate) fn hint(content: &Content, world: &World, code: &str) -> Option<String> {
    let mut words = vec![];
    if let Some((v, s)) = heaviest(world, code).filter(|(v, _)| *v >= 50) {
        words.push(format!("{} of its trade passes {}", pct(v), s.the()));
    }
    if let Some(s) = holds(code) {
        words.push(format!("On the shore of {}", s.the()));
    }
    let lines: Vec<&str> = crossed(world, code).map(|l| l.name).take(3).collect();
    if !lines.is_empty() {
        words.push(format!("Crossed by {}", lines.join(", ")));
    }
    if let Some((other, v)) = state(world)?
        .nations
        .keys()
        .filter(|o| o.0 != code)
        .map(|o| (o, world.energy_leverage(o, &id(code))))
        .max_by_key(|(_, v)| *v)
        .filter(|(_, v)| *v >= 150)
    {
        words.push(format!(
            "{} could cut {} of its oil or gas from abroad",
            name_of(content, &other.0),
            pct(v)
        ));
    }
    (!words.is_empty()).then(|| words.join(". "))
}
