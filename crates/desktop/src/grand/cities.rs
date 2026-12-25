//! Named cities in the panels: size then and now, what stands there, what is being
//! built, and the button that gives a city another name.
use super::*;
use sim_core::{CITY_NAME_LENGTH, CityKind, CityView, city_profile};

/// The city being renamed and the name typed so far.
#[derive(Default)]
pub struct Naming {
    open: Option<(String, CityKind)>,
    text: String,
    /// A city clicked on the map, marked in the list.
    pub chosen: Option<CityKind>,
}
impl Naming {
    /// Opens the field for one city with its present name.
    pub fn begin(&mut self, province: &str, city: CityKind, name: &str) {
        self.open = Some((province.into(), city));
        self.text = name.into();
    }
}
pub(crate) fn icon(v: &CityView) -> &'static str {
    if v.capital {
        return "star";
    }
    match v.kind() {
        CityKind::Main | CityKind::Town => "buildings",
        CityKind::Port => "anchor",
        CityKind::Works => "factory",
    }
}
pub(crate) fn people(n: i64) -> String {
    match n {
        0..=9_999 => format!("{}", (n + 50) / 100 * 100),
        10_000..=999_999 => format!("{},000", (n + 500) / 1000),
        _ => format!("{}.{} million", n / 1_000_000, n / 100_000 % 10),
    }
}
fn change(v: &CityView) -> String {
    let percent = (v.people - v.opened()) * 100 / v.opened().max(1);
    let about = if v.profile.estimate { "about " } else { "" };
    let then = format!("{about}{} on 1 January 2000", people(v.opened()));
    if percent == 0 {
        then
    } else {
        format!(
            "{} since then: {then}",
            theme::signed(percent).to_owned() + "%"
        )
    }
}
/// What the map and the panels say about a city: icon, words, colour.
pub(crate) fn facts(v: &CityView) -> Vec<(&'static str, String, Color32)> {
    let role = if v.capital {
        format!("Capital · {}", v.rank.label())
    } else {
        format!("{} · {}", v.kind().label(), v.rank.label())
    };
    let mut out = vec![
        ("map_pin", role, MUTED),
        ("users", format!("{} people", people(v.people)), PARCHMENT),
        ("clock", change(v), MUTED),
    ];
    // Smaller states run their own companies, which nobody counts here.
    if province_profile(v.province).is_some() && !v.industry.is_empty() {
        let all: Vec<_> = v
            .industry
            .iter()
            .map(|(g, n)| format!("{} {n}", g.info().industry))
            .collect();
        out.push(("factory", all.join(", "), PARCHMENT));
    }
    for (what, percent) in &v.building {
        out.push((
            "hammer",
            format!("{what}: {percent}% built"),
            theme::ECONOMY,
        ));
    }
    if v.occupied {
        out.push(("sword", "Under enemy occupation".into(), BAD));
    } else if v.fighting {
        out.push(("sword", "Fighting nearby".into(), BAD));
    }
    if v.ruin > 0 {
        out.push(("warning", format!("{}% in ruins", v.ruin), BAD));
    }
    out
}
fn named(province: &str, city: CityKind, name: Option<String>) -> StrategyAction {
    StrategyAction::Province(ProvinceOrder::NameCity {
        province: province.into(),
        city,
        name,
    })
}
/// The cities of one province.
pub fn section(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    province: &str,
    naming: &mut Naming,
) -> Option<Outcome> {
    let cities = world.city_views(content, province);
    if cities.is_empty() {
        return None;
    }
    theme::section(ui, "Cities");
    let own = cities[0].holder == world.player.0;
    let mut outcome = None;
    for v in &cities {
        let chosen = naming.chosen == Some(v.kind());
        let fill = if chosen { ROW_ALT } else { ROW };
        let response = egui::Frame::new()
            .fill(fill)
            .inner_margin(egui::Margin::symmetric(8, 5))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(theme::icon_text(icon(v), 17.0, theme::BRASS));
                    ui.label(RichText::new(&v.name).font(bold(14.5)).color(if chosen {
                        BRASS_BRIGHT
                    } else {
                        PARCHMENT
                    }));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if own && rename_button(ui, v.occupied) {
                            match naming.open.take() {
                                Some((p, k)) if p == province && k == v.kind() => {}
                                _ => naming.begin(province, v.kind(), &v.name),
                            }
                        }
                        ui.label(
                            RichText::new(people(v.people))
                                .font(bold(13.5))
                                .color(PARCHMENT),
                        );
                    });
                });
                let mut line = format!("{} · {}", v.kind().label(), v.rank.label());
                if v.ruin > 0 {
                    line += &format!(" · {}% in ruins", v.ruin);
                }
                ui.label(RichText::new(line).font(body(12.5)).color(MUTED));
            })
            .response;
        response.on_hover_ui(|ui| {
            for (name, text, color) in facts(v) {
                ui.horizontal(|ui| {
                    ui.label(theme::icon_text(name, 14.0, theme::BRASS));
                    ui.label(RichText::new(text).font(body(13.0)).color(color));
                });
            }
            let pull: Vec<_> = world
                .city_pull(province, v.kind())
                .into_iter()
                .map(|(label, v)| {
                    let text = format!(
                        "{}{}.{}%",
                        if v < 0 { "−" } else { "+" },
                        v.abs() / 10,
                        v.abs() % 10
                    );
                    (label, text, sign_color(v.into()))
                })
                .collect();
            if !pull.is_empty() {
                note(ui, "Movement beyond the growth of the province");
                for (label, text, color) in pull {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(label).font(body(13.0)).color(PARCHMENT));
                        ui.label(RichText::new(text).font(bold(13.0)).color(color));
                    });
                }
            }
        });
        if naming
            .open
            .as_ref()
            .is_some_and(|(p, k)| p == province && *k == v.kind())
        {
            outcome = rename(ui, content, world, v, naming).or(outcome);
        }
        ui.add_space(2.0);
    }
    outcome
}
fn rename_button(ui: &mut Ui, occupied: bool) -> bool {
    let response = crate::material::text_button(ui, !occupied, "Rename", 12.5);
    if occupied {
        response.on_hover_text("The province is under enemy occupation.");
        return false;
    }
    response.clicked()
}
fn rename(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    v: &CityView,
    naming: &mut Naming,
) -> Option<Outcome> {
    let mut outcome = None;
    let edit = ui.add(
        egui::TextEdit::singleline(&mut naming.text)
            .id_salt(("city-name", v.province, v.kind().key()))
            .char_limit(CITY_NAME_LENGTH)
            .desired_width(ui.available_width() - 12.0)
            .hint_text("New name"),
    );
    let action = named(v.province, v.kind(), Some(naming.text.clone()));
    let quote = world.strategy_quote(content, &world.player, &action);
    let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    let done = order_response(ui, "Give this name", "pen_nib", &quote, Tone::Plain).clicked();
    if (done || enter) && quote.is_ok() {
        outcome = Some(Outcome::Order(action));
    }
    let default = city_profile(v.province, v.kind()).map_or("", |c| c.name.as_str());
    if v.name != default {
        let action = named(v.province, v.kind(), None);
        let quote = world.strategy_quote(content, &world.player, &action);
        let label = format!("Back to {default}");
        if order_response(ui, &label, "clock", &quote, Tone::Plain).clicked() {
            outcome = Some(Outcome::Order(action));
        }
    }
    if outcome.is_some() {
        naming.open = None;
    }
    outcome
}
