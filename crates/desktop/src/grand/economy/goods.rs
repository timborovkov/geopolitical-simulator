//! The market: every good with its price, orders, makers, buyers and trade.
use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Group {
    #[default]
    Staple,
    Industrial,
    Luxury,
    Military,
    Local,
}
impl Group {
    const ALL: [(Self, &'static str); 5] = [
        (Self::Staple, "Staples"),
        (Self::Industrial, "Industrial"),
        (Self::Luxury, "Luxuries"),
        (Self::Military, "Military"),
        (Self::Local, "Services"),
    ];
    fn of(g: &EcoGoodInfo) -> Self {
        match g.group.as_str() {
            "staple" => Self::Staple,
            "industrial" => Self::Industrial,
            "luxury" => Self::Luxury,
            "military" => Self::Military,
            _ => Self::Local,
        }
    }
}
#[derive(Default)]
pub struct Goods {
    group: Group,
    pub(super) good: Option<usize>,
    /// Duties on the form, in percent: on imports and on exports.
    duty: Option<[i32; 2]>,
}
impl Goods {
    pub(super) fn open(&mut self, good: usize) {
        if let Some(g) = eco_table().goods.get(good) {
            self.group = Group::of(g);
            maps::choose(good);
        }
        self.good = Some(good);
        self.duty = None;
    }
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        e: &EcoState,
    ) -> (Option<Outcome>, Option<Jump>) {
        if let Some(good) = self.good {
            return self.page(ui, content, world, e, good);
        }
        self.list(ui, world, e);
        (None, None)
    }
    fn list(&mut self, ui: &mut Ui, world: &World, e: &EcoState) {
        let me = world.player.0.as_str();
        let market = &e.lands[me].market;
        if market != me {
            let members = e.lands.values().filter(|l| l.market == *market).count();
            note(
                ui,
                format!(
                    "One market with {} other countries: goods that travel have one price.",
                    members - 1
                ),
            );
        }
        tabs(ui, &mut self.group, &Group::ALL);
        columns(
            ui,
            "Good",
            &[
                ("Price", 56.0),
                ("Made", 86.0),
                ("Used", 86.0),
                ("Trade", 86.0),
            ],
        );
        let goods = &eco_table().goods;
        let mut list: Vec<(usize, EcoGoodReport)> = (0..goods.len())
            .filter(|g| Group::of(&goods[*g]) == self.group)
            .map(|g| (g, e.good_report(me, g)))
            .collect();
        list.sort_by_key(|(g, r)| (-r.used().max(r.made()), *g));
        for (g, r) in list {
            let trade = r.exports - r.imports - r.near;
            let year = |v: i64| dollars(v * ECO_WEEKS);
            let values = [
                (price_text(r.price), price_color(r.price), 56.0),
                (year(r.made()), PARCHMENT, 86.0),
                (year(r.used()), PARCHMENT, 86.0),
                (
                    if r.abroad.is_some() {
                        year(trade)
                    } else {
                        "—".into()
                    },
                    sign_color(trade),
                    86.0,
                ),
            ];
            let (below, below_color) = match pressure(&r) {
                (_, MUTED) => (main_buyers(&r), MUTED),
                words => words,
            };
            let line = Entry {
                icon: good_look(g),
                name: &goods[g].name,
                below,
                below_color,
                values: &values,
                marked: false,
            };
            if entry(ui, &line)
                .on_hover_text("Price: 100 is the usual price of 2000. Made, used and trade are a year's value at usual prices. Trade is what goes abroad less what comes in, also inside a customs union.")
                .clicked()
            {
                self.open(g);
                return;
            }
        }
        let points = e.good_report(me, ECO_POINTS);
        let line = Entry {
            icon: good_look(ECO_POINTS),
            name: "Building work",
            below: pressure(&points).0,
            below_color: pressure(&points).1,
            values: &[
                (price_text(points.price), price_color(points.price), 56.0),
                (dollars(points.made() * ECO_WEEKS), PARCHMENT, 86.0),
                (dollars(points.used() * ECO_WEEKS), PARCHMENT, 86.0),
                ("—".into(), MUTED, 86.0),
            ],
            marked: false,
        };
        if self.group == Group::Local && entry(ui, &line).clicked() {
            self.open(ECO_POINTS);
        }
    }

    // ---- One good ------------------------------------------------------------------

    fn page(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        e: &EcoState,
        good: usize,
    ) -> (Option<Outcome>, Option<Jump>) {
        let me = world.player.0.as_str();
        let r = e.good_report(me, good);
        let (mut outcome, mut jump) = (None, None);
        ui.horizontal(|ui| {
            if back(ui, "All goods") {
                self.good = None;
            }
            if good < ECO_GOODS
                && material::text_button(ui, true, "Price on the map", 12.5).clicked()
            {
                maps::choose(good);
                outcome = Some(Outcome::MapMode(Lens::Market));
            }
        });
        theme::section(ui, good_name(good));
        ui.columns(4, |cells| {
            figure(
                &mut cells[0],
                "storefront",
                price_color(r.price),
                &price_text(r.price),
                "price, usual 100",
            )
            .on_hover_text(real_price(good, r.price));
            figure(
                &mut cells[1],
                "factory",
                theme::ECONOMY,
                &dollars(r.made() * ECO_WEEKS),
                "made a year",
            )
            .on_hover_text(amount(good, r.made()));
            figure(
                &mut cells[2],
                "users",
                theme::NATION,
                &dollars(r.used() * ECO_WEEKS),
                "used a year",
            )
            .on_hover_text(amount(good, r.used()));
            match r.abroad {
                Some(p) => figure(
                    &mut cells[3],
                    "globe",
                    price_color(p),
                    &price_text(p),
                    "price abroad",
                )
                .on_hover_text("The world price in our money, before freight and duty."),
                None => figure(&mut cells[3], "map_pin", MUTED, "—", "not traded abroad")
                    .on_hover_text("Made and used in the same country."),
            };
        });
        let (words, color) = pressure(&r);
        ui.label(RichText::new(words).font(body(14.0)).color(color));
        let own: Vec<f32> = e.books[me]
            .past
            .iter()
            .filter_map(|p| p.prices.get(good))
            .map(|v| *v as f32 / 100.0)
            .chain([r.price as f32 / 100.0])
            .collect();
        let mut lines = vec![(own, BRASS_BRIGHT)];
        if r.abroad.is_some() {
            let past = e.world_past.iter().filter_map(|p| p.get(good));
            let now = e.world.as_ref().and_then(|w| w.prices.get(good));
            lines.push((past.chain(now).map(|v| *v as f32 / 100.0).collect(), MUTED));
        }
        chart(ui, &lines, Some(100.0), 20.0);
        let mut names = vec![("At home", BRASS_BRIGHT)];
        if r.abroad.is_some() {
            names.push(("World market in dollars", MUTED));
        }
        key(ui, &names);
        ui.columns(2, |cells| {
            let all = r.made() + r.imports + r.near.max(0);
            jump = side(
                &mut cells[0],
                "Where it comes from",
                good,
                &r.makers,
                &[
                    ("Imports", "globe", r.imports),
                    ("From the customs union", "handshake", r.near),
                ],
                all,
            );
            let all = r.used() + r.exports + (-r.near).max(0);
            let [lower, middle, upper] = r.classes;
            let one = [lower, middle, upper].iter().filter(|v| **v > 0).count() < 2;
            let others = [
                ("Homes", "house", if one { r.homes } else { 0 }),
                ("Lower class homes", "house", if one { 0 } else { lower }),
                ("Middle class homes", "house", if one { 0 } else { middle }),
                ("Upper class homes", "house", if one { 0 } else { upper }),
                ("Building sites", "hammer", r.sites),
                ("Exports", "globe", r.exports),
                ("To the customs union", "handshake", -r.near),
            ];
            jump =
                side(&mut cells[1], "Where it goes", good, &r.users, &others, all).or(jump.take());
        });
        if !r.places.is_empty() {
            theme::section(ui, "Provinces that make it");
            for (place, v) in r.places.iter().take(6) {
                let name = name_of(content, place);
                let values = [(amount(good, *v), PARCHMENT, 190.0)];
                let line = Entry {
                    icon: ("map_pin", MUTED),
                    name: &name,
                    below: format!("{}% of the country", v * 100 / r.made().max(1)),
                    below_color: MUTED,
                    values: &values,
                    marked: false,
                };
                if entry(ui, &line).clicked() {
                    outcome = Some(Outcome::FocusMap(place.clone()));
                }
            }
        }
        if r.abroad.is_some() {
            theme::section(ui, "Duties at the border");
            outcome = self.duties(ui, content, world, e, good).or(outcome);
        }
        (outcome, jump)
    }
    fn duties(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        e: &EcoState,
        good: usize,
    ) -> Option<Outcome> {
        let me = world.player.0.as_str();
        let l = &e.lands[me];
        fact(
            ui,
            "Collected on imports now",
            &yearly(l.duty(good)),
            PARCHMENT,
        )
        .on_hover_text("After smuggling and exemptions, and nothing from partners in free trade.");
        let set = e.books[me].border.get(&(good as u8)).copied();
        let form = self.duty.get_or_insert(set.unwrap_or([0, 0]));
        let (least, most) = ECO_BORDER_RANGE;
        for (value, name) in form.iter_mut().zip(["Imports", "Exports"]) {
            ui.horizontal(|ui| {
                let word = match value.signum() {
                    1 => format!("{name}: duty of {value}%"),
                    -1 => format!("{name}: the state pays {}%", -*value),
                    _ => format!("{name}: free"),
                };
                for step in [-5, 5] {
                    let to = (*value + step).clamp(least, most);
                    let sign = if step < 0 { "−5" } else { "+5" };
                    if material::text_button(ui, to != *value, sign, 13.0).clicked() {
                        *value = to;
                    }
                }
                ui.label(RichText::new(word).font(body(14.0)).color(PARCHMENT));
            });
        }
        let action = EcoOrder::Border {
            good: eco_table().goods[good].id.clone(),
            import: form[0],
            export: form[1],
        };
        order_button(
            ui,
            content,
            world,
            order(action),
            "Set these duties",
            "seal",
        )
    }
}
/// How orders and offers stand, and where the price goes.
fn pressure(r: &EcoGoodReport) -> (String, Color32) {
    let gap = (r.buys - r.sells) * 1000 / r.buys.min(r.sells).max(1);
    match gap {
        _ if r.buys == 0 && r.sells == 0 => ("Nobody makes or buys it".into(), MUTED),
        50.. => (
            format!("Short: orders exceed offers by {}%", (gap / 10).min(999)),
            WARN,
        ),
        ..=-50 => (
            format!("Plenty: offers exceed orders by {}%", (-gap / 10).min(999)),
            INFO,
        ),
        _ => ("Orders and offers agree".into(), MUTED),
    }
}
/// Who buys most of it, for goods that are neither short nor plenty.
fn main_buyers(r: &EcoGoodReport) -> String {
    let others = [("homes", r.homes), ("other countries", r.exports)];
    let users = r.users.iter().take(2);
    let mut all: Vec<(String, i64)> = users
        .map(|(k, v)| (eco_table().kinds[*k].name.to_lowercase(), *v))
        .chain(others.map(|(n, v)| (n.to_string(), v)))
        .filter(|b| b.1 > 0)
        .collect();
    all.sort_by_key(|b| -b.1);
    all.truncate(2);
    let names: Vec<String> = all.into_iter().map(|b| b.0).collect();
    match names.is_empty() {
        true => String::new(),
        false => format!("Mostly for {}", names.join(" and ")),
    }
}
/// "$33 a barrel"
fn real_price(good: usize, price: i64) -> String {
    let Some(g) = eco_table().goods.get(good) else {
        return "Against its usual price.".into();
    };
    let now = g.price * price / ECO_ONE;
    format!(
        "${} for one {}; usually ${}",
        grouped(now),
        g.unit,
        grouped(g.price)
    )
}
/// Makers or buyers as bars with their part of the whole; a click opens the building.
fn side(
    ui: &mut Ui,
    title: &str,
    good: usize,
    kinds: &[(usize, i64)],
    others: &[(&str, &str, i64)],
    all: i64,
) -> Option<Jump> {
    let mut jump = None;
    ui.label(RichText::new(title).font(bold(13.0)).color(BRASS_BRIGHT));
    type Line<'a> = (String, (&'a str, Color32), i64, Option<usize>);
    let mut rows: Vec<Line> = kinds
        .iter()
        .map(|(k, v)| {
            (
                eco_table().kinds[*k].name.clone(),
                kind_look(*k),
                *v,
                Some(*k),
            )
        })
        .chain(
            others
                .iter()
                .map(|(n, icon, v)| ((*n).to_string(), (*icon, INFO), *v, None)),
        )
        .filter(|r| r.2 > 0)
        .collect();
    rows.sort_by_key(|r| -r.2);
    if rows.is_empty() {
        note(ui, "Nobody");
    }
    for (name, look, v, kind) in rows.into_iter().take(8) {
        let (rect, response) = row(ui, 24.0, &name, false);
        let p = ui.painter();
        let part = v as f32 / all.max(1) as f32;
        let bar = Rect::from_min_size(
            rect.left_bottom() - Vec2::new(0.0, 3.0),
            Vec2::new(rect.width() * part.min(1.0), 2.0),
        );
        p.rect_filled(bar, 0.0, look.1);
        glyph(
            p,
            rect.left_center() + Vec2::new(12.0, 0.0),
            look.0,
            14.0,
            look.1,
        );
        let drawn = line(
            p,
            rect.right_center() - Vec2::new(5.0, 0.0),
            Align2::RIGHT_CENTER,
            &format!("{:.0}%", part * 100.0),
            bold(13.0),
            PARCHMENT,
            60.0,
        );
        line(
            p,
            rect.left_center() + Vec2::new(24.0, 0.0),
            Align2::LEFT_CENTER,
            &name,
            body(13.5),
            PARCHMENT,
            drawn.left() - rect.left() - 30.0,
        );
        if response
            .on_hover_text(match name.as_str() {
                "Imports" | "Exports" => format!(
                    "{name}: {} a year. Goods of one kind differ, so countries sell and buy them at the same time.",
                    amount(good, v)
                ),
                _ => format!("{name}: {} a year", amount(good, v)),
            })
            .clicked()
            && let Some(kind) = kind
        {
            jump = Some(Jump::Kind(kind));
        }
    }
    jump
}
