//! Buildings: who works where, what it earns, how the work is done, who owns it, and what one
//! more level would bring.
use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Group {
    #[default]
    Industry,
    Land,
    Services,
    State,
}
fn group_of(k: &EcoKind) -> Group {
    match k.category.as_str() {
        "farm" | "mine" | "subsistence" => Group::Land,
        "industry" | "power" => Group::Industry,
        "government" | "military" => Group::State,
        _ => Group::Services,
    }
}
pub struct Buildings {
    group: Group,
    pub(super) kind: Option<usize>,
    /// The province whose building is open.
    pub(super) place: Option<String>,
    levels: i32,
    /// Also list kinds that the country does not have.
    others: bool,
}
impl Default for Buildings {
    fn default() -> Self {
        Self {
            group: Group::Industry,
            kind: None,
            place: None,
            levels: 1,
            others: false,
        }
    }
}
type Answer = (Option<Outcome>, Option<Jump>);

impl Buildings {
    pub(super) fn open(&mut self, kind: usize) {
        self.group = group_of(&eco_table().kinds[kind]);
        self.kind = Some(kind);
        self.place = None;
    }
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        e: &EcoState,
    ) -> Answer {
        if let Some(kind) = self.kind {
            return self.page(ui, content, world, e, kind);
        }
        self.list(ui, world, e);
        (None, None)
    }
    fn list(&mut self, ui: &mut Ui, world: &World, e: &EcoState) {
        tabs(
            ui,
            &mut self.group,
            &[
                (Group::Industry, "Industry and power"),
                (Group::Land, "Farms and mines"),
                (Group::Services, "Services"),
                (Group::State, "State"),
            ],
        );
        let kinds = &eco_table().kinds;
        let mut reports = e.kind_reports(&world.player.0);
        reports.retain(|r| group_of(&kinds[r.kind]) == self.group);
        reports.sort_by_key(|r| (-(r.sales + r.wages), r.kind));
        let state = self.group == Group::State;
        let third = if state { "Pay a year" } else { "Profit a year" };
        columns(
            ui,
            "Building",
            &[
                ("Levels", 58.0),
                ("Staff", 52.0),
                (third, 96.0),
                ("Return", 58.0),
            ],
        );
        for r in &reports {
            let k = &kinds[r.kind];
            let filled = r.staff * 100 / r.posts.max(1);
            let informal = k.category == "subsistence";
            let money = if state { r.wages } else { r.profit };
            let values = [
                (levels(r.size), PARCHMENT, 58.0),
                (
                    if informal {
                        "—".into()
                    } else {
                        format!("{filled}%")
                    },
                    theme::grade(filled as i32, 60, 85),
                    52.0,
                ),
                (
                    if informal {
                        "—".into()
                    } else {
                        dollars(money * ECO_WEEKS)
                    },
                    if state { PARCHMENT } else { sign_color(money) },
                    96.0,
                ),
                (
                    if state || informal {
                        "—".into()
                    } else {
                        yearly(r.yearly_return())
                    },
                    sign_color(r.profit),
                    58.0,
                ),
            ];
            let places = match r.places {
                1 => "1 province".to_string(),
                n => format!("{n} provinces"),
            };
            let line = Entry {
                icon: kind_look(r.kind),
                name: &k.name,
                below: format!("{} people in {places}", count_text(r.staff)),
                below_color: MUTED,
                values: &values,
                marked: false,
            };
            if entry(ui, &line)
                .on_hover_text("Return is a year's profit against what the buildings cost.")
                .clicked()
            {
                self.open(r.kind);
                return;
            }
        }
        let missing: Vec<usize> = (0..kinds.len())
            .filter(|k| group_of(&kinds[*k]) == self.group)
            .filter(|k| !reports.iter().any(|r| r.kind == *k))
            .collect();
        if missing.is_empty() {
            return;
        }
        ui.add_space(6.0);
        let label = if self.others { "Hide" } else { "Show" };
        let label = format!("{label} {} that the country does not have", missing.len());
        if material::text_button(ui, true, &label, 12.5).clicked() {
            self.others = !self.others;
        }
        for kind in missing.into_iter().filter(|_| self.others) {
            let line = Entry {
                icon: kind_look(kind),
                name: &kinds[kind].name,
                below: String::new(),
                below_color: MUTED,
                values: &[],
                marked: false,
            };
            if entry(ui, &line).clicked() {
                self.open(kind);
                return;
            }
        }
    }

    // ---- One kind of building ----------------------------------------------------

    fn page(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        e: &EcoState,
        kind: usize,
    ) -> Answer {
        let me = world.player.0.as_str();
        let k = &eco_table().kinds[kind];
        if back(ui, "All buildings") {
            self.kind = None;
            return (None, None);
        }
        theme::section(ui, &k.name);
        let reports = e.kind_reports(me);
        let report = reports.iter().find(|r| r.kind == kind);
        if let Some(r) = report {
            ui.columns(4, |cells| {
                figure(&mut cells[0], "buildings", theme::ECONOMY, &levels(r.size), "levels")
                    .on_hover_text("A full level has 5,000 posts.");
                figure(
                    &mut cells[1],
                    "users",
                    theme::NATION,
                    &count_text(r.staff),
                    &format!("staff of {}", count_text(r.posts)),
                );
                figure(
                    &mut cells[2],
                    "coins",
                    if k.public() { INFO } else { sign_color(r.profit) },
                    &dollars(if k.public() { r.wages } else { r.profit } * ECO_WEEKS),
                    if k.public() { "pay a year" } else { "profit a year" },
                );
                figure(&mut cells[3], "vault", INFO, &dollars(r.cash), "cash in hand")
                    .on_hover_text("With a full reserve all profit goes to the owners. Without cash, people are dismissed.");
            });
        } else {
            empty(ui, "buildings", "There are none in the country yet.");
        }
        let mut jump = None;
        let mut outcome = None;
        if k.category != "subsistence" {
            jump = recipe(ui, e, me, kind).or(jump);
            outcome = methods(ui, content, world, e, kind).or(outcome);
        }
        if !k.public() && k.category != "subsistence" && report.is_some() {
            let on = e.lands[me].subsidies.contains(&(kind as u8));
            ui.add_space(4.0);
            let label = if on {
                "Stop paying their losses"
            } else {
                "Pay their losses"
            };
            let action = EcoOrder::Subsidise {
                kind: k.id.clone(),
                on: !on,
            };
            outcome =
                order_button(ui, content, world, order(action), label, "hand_coins").or(outcome);
        }
        if let Some(r) = report {
            theme::section(ui, "Where they stand");
            columns(
                ui,
                "Province",
                &[("Levels", 58.0), ("Staff", 52.0), ("Profit a year", 96.0)],
            );
            let mut places: Vec<(&EcoPlace, &EcoBuilding)> = e
                .places_of(me)
                .filter_map(|p| Some((p, p.building(kind)?)))
                .filter(|(_, b)| b.is_informal() || b.size >= 5)
                .collect();
            places.sort_by(|a, b| b.1.size.cmp(&a.1.size).then(a.0.id.cmp(&b.0.id)));
            debug_assert_eq!(places.len(), r.places);
            for (p, b) in places {
                let open = self.place.as_deref() == Some(p.id.as_str());
                outcome = self
                    .standing(ui, content, world, e, (p, b), open)
                    .or(outcome);
            }
        }
        if k.category != "subsistence" {
            outcome = self.new_sites(ui, content, world, e, kind).or(outcome);
        }
        (outcome, jump)
    }
    /// One province's building; the open one shows its books and its orders.
    fn standing(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        e: &EcoState,
        (p, b): (&EcoPlace, &EcoBuilding),
        open: bool,
    ) -> Option<Outcome> {
        let k = b.info();
        let brakes = e.brakes(p, b);
        let informal = k.category == "subsistence";
        let values = [
            (levels(b.size), PARCHMENT, 58.0),
            (
                if informal {
                    count_text(b.staff)
                } else {
                    format!("{}%", b.staff * 100 / b.posts().max(1))
                },
                PARCHMENT,
                52.0,
            ),
            (
                if k.public() || informal {
                    "—".into()
                } else {
                    dollars(b.profit * ECO_WEEKS)
                },
                sign_color(b.profit),
                96.0,
            ),
        ];
        let name = name_of(content, &p.id);
        let line = Entry {
            icon: ("map_pin", MUTED),
            name: &name,
            below: match brakes.first() {
                None => "Working well".into(),
                Some(_) => {
                    let words: Vec<String> = brakes.iter().take(2).map(brake_text).collect();
                    words.join(", ")
                }
            },
            below_color: if brakes.is_empty() { MUTED } else { WARN },
            values: &values,
            marked: open,
        };
        if entry(ui, &line).clicked() {
            self.place = (!open).then(|| p.id.clone());
        }
        if !open || informal {
            return None;
        }
        let mut outcome = None;
        theme::card(ui, |ui| {
            ui.set_width(ui.available_width());
            let two = action_columns(ui);
            ui.columns(two, |cells| {
                let last = cells.len() - 1;
                let ui = &mut cells[0];
                fact(ui, "A labourer earns", &format!("${}.{:02} a week", b.wage / 100, b.wage % 100), PARCHMENT);
                fact(ui, "Wages a year", &dollars(b.wages() * ECO_WEEKS), PARCHMENT);
                fact(ui, "Sales a year", &dollars(b.sales * ECO_WEEKS), PARCHMENT);
                fact(ui, "Cash in hand", &dollars(b.cash), sign_color(b.cash));
                let ui = &mut cells[last];
                fact(ui, "Output per worker", &format!("{}% of the method", b.skill / 100), PARCHMENT)
                    .on_hover_text("People learn over the years, faster with better schooling, and tools improve where hands are short.");
                fact(ui, "Bonus of size", &format!("+{}%", eco_scale(b.size) / 100 - 100), PARCHMENT);
                if !k.public() {
                    let owner = match b.state {
                        0 => "Private".to_string(),
                        1000 => "The state".into(),
                        v => format!("{}% state", v / 10),
                    };
                    fact(ui, "Owner", &owner, PARCHMENT);
                }
                if let Some(q) = open_posts(p, b) {
                    fact(ui, "Open posts", &q, WARN);
                }
            });
            outcome = self.expand(ui, content, world, e, p, b).or(outcome.take());
            if !k.public() {
                let (place, kind) = (p.id.clone(), k.id.clone());
                let (action, label, icon) = if b.state >= 1000 {
                    (
                        EcoOrder::Privatise { place, kind },
                        "Sell to investors",
                        "handshake",
                    )
                } else {
                    (EcoOrder::Nationalise { place, kind }, "Nationalise", "bank")
                };
                outcome =
                    order_button(ui, content, world, order(action), label, icon).or(outcome.take());
            }
            if material::text_button(ui, true, "Show the province", 12.5).clicked() {
                outcome = Some(Outcome::SelectProvince(p.id.clone()));
            }
        });
        outcome
    }
    /// How many levels, what they bring and the order for them.
    fn expand(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        e: &EcoState,
        p: &EcoPlace,
        like: &EcoBuilding,
    ) -> Option<Outcome> {
        let k = like.info();
        let f = e.forecast(p, like);
        let n = i64::from(self.levels);
        caption(ui, "Expand");
        ui.horizontal(|ui| {
            for v in [1, 2, 5, 10] {
                let word = if v == 1 {
                    "1 level".into()
                } else {
                    format!("{v} levels")
                };
                if ui.selectable_label(self.levels == v, word).clicked() {
                    self.levels = v;
                }
            }
        });
        if k.public() {
            fact(
                ui,
                "Costs a year once open",
                &dollars((f.wages + f.inputs) * n * ECO_WEEKS),
                WARN,
            );
        } else {
            fact(
                ui,
                "Sales at today's prices",
                &dollars(f.sales * n * ECO_WEEKS),
                PARCHMENT,
            );
            fact(ui, "Inputs", &dollars(-f.inputs * n * ECO_WEEKS), PARCHMENT);
            fact(
                ui,
                "Wages and upkeep",
                &dollars(-(f.wages + f.upkeep) * n * ECO_WEEKS),
                PARCHMENT,
            );
            fact(
                ui,
                "Profit a year",
                &format!(
                    "{} ({} of the cost)",
                    dollars(f.profit * n * ECO_WEEKS),
                    yearly(f.yearly_return())
                ),
                sign_color(f.profit),
            )
            .on_hover_text(
                "New goods lower the price a little, so large orders earn less than this.",
            );
        }
        let action = EcoOrder::Build {
            place: p.id.clone(),
            kind: k.id.clone(),
            levels: self.levels,
        };
        let label = format!("Build for {}", dollars(f.cost * n));
        prime_order_button(ui, content, world, order(action), &label, "hammer")
    }
    /// Provinces where another level would earn most.
    fn new_sites(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        e: &EcoState,
        kind: usize,
    ) -> Option<Outcome> {
        let me = world.player.0.as_str();
        let k = &eco_table().kinds[kind];
        let queue = &e.lands[me].queue;
        let mut sites: Vec<(&EcoPlace, EcoBuilding, i64)> = e
            .places_of(me)
            .filter(|p| p.room_for(k, queue) >= 100)
            .map(|p| {
                let like = p.building(kind).filter(|b| b.size > 1).cloned();
                let like = like.unwrap_or_else(|| e.new_building(p, kind));
                let back = e.forecast(p, &like).yearly_return();
                (p, like, back)
            })
            .collect();
        theme::section(ui, "Where one more would earn most");
        if sites.is_empty() {
            empty(
                ui,
                "map_pin",
                "No province has land, coast or a deposit left for it.",
            );
            return None;
        }
        sites.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.id.cmp(&b.0.id)));
        let mut outcome = None;
        for (p, like, back) in sites.iter().take(5) {
            let new = p.building(kind).is_none_or(|b| b.size <= 1);
            let label = format!(
                "{}{}",
                name_of(content, &p.id),
                if new { ", the first there" } else { "" }
            );
            let action = EcoOrder::Build {
                place: p.id.clone(),
                kind: k.id.clone(),
                levels: 1,
            };
            let quote = world.strategy_quote(content, &world.player, &order(action.clone()));
            let label = if k.public() {
                label
            } else {
                format!("{label}: {} a year", yearly(*back))
            };
            let _ = like;
            if order_response(ui, &label, "plus", &quote, Tone::Plain).clicked() {
                outcome = Some(Outcome::Order(order(action)));
            }
        }
        outcome
    }
}
fn caption(ui: &mut Ui, text: &str) {
    ui.add_space(3.0);
    ui.label(RichText::new(text).font(bold(13.0)).color(BRASS_BRIGHT));
}
fn open_posts(p: &EcoPlace, b: &EcoBuilding) -> Option<String> {
    let open = b.posts() - b.staff;
    (open * 20 > b.posts()).then(|| {
        let why = if b.profit < 0 {
            "none hired at a loss"
        } else if p.hands < 700 {
            "workers are scarce"
        } else {
            "hiring"
        };
        format!("{}, {why}", count_text(open))
    })
}
/// What one level makes and needs, with prices; a click opens the good.
fn recipe(ui: &mut Ui, e: &EcoState, me: &str, kind: usize) -> Option<Jump> {
    let first = e
        .places_of(me)
        .filter_map(|p| Some((p, p.building(kind)?)))
        .max_by_key(|(_, b)| b.size);
    let (p, b) = match first {
        Some((p, b)) => (p, b.clone()),
        None => {
            let p = e.places_of(me).next()?;
            (p, e.new_building(p, kind))
        }
    };
    let f = e.forecast(p, &b);
    let mut jump = None;
    ui.columns(2, |cells| {
        for (ui, (title, list)) in cells
            .iter_mut()
            .zip([("One level makes a year", &f.makes), ("and needs", &f.uses)])
        {
            caption(ui, title);
            if list.is_empty() {
                note(ui, "Nothing that is sold");
            }
            let mut list = list.clone();
            list.sort_by_key(|(g, v)| (-v, *g));
            for (g, v) in list.iter().take(7) {
                let price = e.price_in(p, *g);
                let look = good_look(*g);
                let response = chip(
                    ui,
                    look.0,
                    &format!("{}: {}", good_name(*g), amount(*g, *v)),
                    look.1,
                );
                if response
                    .on_hover_text(format!(
                        "Price {} of 100. Click for its market.",
                        price_text(price)
                    ))
                    .clicked()
                {
                    jump = Some(Jump::Good(*g));
                }
            }
        }
    });
    jump
}
/// How the work is done, and the choice of the government.
fn methods(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    e: &EcoState,
    kind: usize,
) -> Option<Outcome> {
    let me = world.player.0.as_str();
    let k = &eco_table().kinds[kind];
    let mine: Vec<&EcoBuilding> = e
        .places_of(me)
        .filter_map(|p| p.building(kind))
        .filter(|b| b.staff > 0)
        .collect();
    let all: i64 = mine.iter().map(|b| b.staff).sum();
    if all == 0 {
        return None;
    }
    let mut outcome = None;
    let fixed = mine.iter().any(|b| b.fixed);
    for (group, title) in ["Main method", "Second line", "Automation"]
        .iter()
        .enumerate()
    {
        let list = &k.methods[group];
        if list.len() < 2 {
            continue;
        }
        caption(ui, title);
        for (i, m) in list.iter().enumerate() {
            let staff: i64 = mine
                .iter()
                .filter(|b| usize::from(b.method[group]) == i)
                .map(|b| b.staff)
                .sum();
            let label = match staff * 100 / all {
                0 => m.name.clone(),
                part => format!("{} (used by {part}% of staff)", m.name),
            };
            let action = order(EcoOrder::Method {
                kind: k.id.clone(),
                group: group as u8,
                method: Some(i as u8),
            });
            let icon = if staff * 2 > all { "check" } else { "gear_six" };
            outcome = order_button(ui, content, world, action, &label, icon).or(outcome);
        }
    }
    if fixed {
        let action = order(EcoOrder::Method {
            kind: k.id.clone(),
            group: 0,
            method: None,
        });
        outcome =
            order_button(ui, content, world, action, "Let firms choose again", "swap").or(outcome);
    }
    outcome
}
