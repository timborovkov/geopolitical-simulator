//! The population ministry: who lives here, how they live, who comes and goes, borders and
//! pensions. Also colours the map modes about people.
use super::lens::{Lens, QUIET, Shade};
use super::*;

pub(super) mod page;
mod pockets;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Page {
    #[default]
    People,
    Classes,
    Moves,
    Borders,
    Pensions,
}
#[derive(Default)]
pub struct Population {
    page: Page,
    /// Another country whose people are compared on the pages about moves and visas.
    other: Option<String>,
    /// The profession whose purchases are shown.
    trade: Option<usize>,
    /// Pension rules being drafted: age, contribution, benefit, saved part.
    draft: Option<[i32; 4]>,
}
fn order(order: PopulationOrder) -> StrategyAction {
    StrategyAction::Population(order)
}
pub(super) fn job_look(job: PopJob) -> (&'static str, Color32) {
    match job {
        PopJob::Farm => ("tractor", Color32::from_rgb(126, 150, 78)),
        PopJob::Industry => ("hard_hat", Color32::from_rgb(196, 126, 62)),
        PopJob::Service => ("storefront", Color32::from_rgb(88, 142, 168)),
        PopJob::Public => ("bank", Color32::from_rgb(128, 122, 178)),
        PopJob::Professional => ("graduation", Color32::from_rgb(94, 164, 146)),
        PopJob::Owner => ("briefcase", Color32::from_rgb(204, 172, 92)),
        PopJob::Bound => ("lock", Color32::from_rgb(132, 58, 54)),
        PopJob::Idle => ("door_open", Color32::from_rgb(120, 116, 110)),
    }
}
/// Colours that stay apart on the map; a people always keeps its own.
fn people_color(people: PeopleId) -> Color32 {
    let n = people.id().bytes().fold(2_166_136_261_u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(16_777_619)
    });
    let hue = (n % 360) as f32 / 360.0;
    let depth = 0.42 + ((n >> 12) % 5) as f32 * 0.06;
    let light = 0.52 + ((n >> 20) % 4) as f32 * 0.07;
    egui::ecolor::Hsva::new(hue, depth, light, 1.0).into()
}
fn living_color(v: i32) -> Color32 {
    const STOPS: [Color32; 4] = [
        Color32::from_rgb(122, 40, 44),
        Color32::from_rgb(184, 112, 58),
        Color32::from_rgb(188, 168, 92),
        Color32::from_rgb(70, 144, 104),
    ];
    let t = ((v - 8) as f32 / 62.0).clamp(0.0, 1.0) * 3.0;
    let i = (t as usize).min(2);
    STOPS[i].lerp_to_gamma(STOPS[i + 1], t - i as f32)
}
fn living_word(v: i32) -> &'static str {
    match v {
        ..=14 => "Destitute",
        15..=27 => "Poor",
        28..=41 => "Getting by",
        42..=55 => "Secure",
        56..=69 => "Comfortable",
        _ => "Wealthy",
    }
}
/// Net migration in people a year per 1,000 inhabitants.
fn moves_color(v: f32) -> Color32 {
    let calm = Color32::from_rgb(96, 100, 104);
    if v < 0.0 {
        calm.lerp_to_gamma(Color32::from_rgb(186, 74, 52), (-v / 8.0).min(1.0))
    } else {
        calm.lerp_to_gamma(Color32::from_rgb(62, 134, 172), (v / 8.0).min(1.0))
    }
}
/// One place on the map: a power as a whole, or one province.
fn place(world: &World, code: &str) -> Option<(PopulationSummary, i64)> {
    let state = state(world)?;
    if state.nations.contains_key(&id(code)) {
        return Some((world.population_of(code), 1));
    }
    world.population_in(code).map(|s| (s, 12))
}
fn net_per_thousand(s: &PopulationSummary, months: i64) -> f32 {
    let f = &s.flows;
    ((f.came + f.arrived - f.left - f.departed) * months * 1000) as f32 / s.people.max(1) as f32
}
pub(super) fn shade(lens: Lens, world: &World, code: &str) -> Option<Shade> {
    let (s, months) = place(world, code)?;
    if s.people == 0 {
        return None;
    }
    Some(match lens {
        Lens::Living => Shade::plain(living_color(s.living)),
        Lens::Peoples => {
            let (first, n) = *s.peoples.first()?;
            // A people without a majority shares the ground with the next one.
            let second = s
                .peoples
                .get(1)
                .filter(|(_, m)| n * 2 < s.people || *m * 4 > s.people);
            Shade {
                fill: people_color(first),
                stripe: second.map(|(p, _)| people_color(*p)),
            }
        }
        _ => Shade::plain(moves_color(net_per_thousand(&s, months))),
    })
}
pub(super) fn legend(lens: Lens, world: &World) -> Vec<(Color32, String)> {
    match lens {
        Lens::Living => [70, 58, 45, 32, 20, 10]
            .map(|v| (living_color(v), format!("{} ({v})", living_word(v))))
            .to_vec(),
        Lens::Peoples => {
            let mut out: Vec<(Color32, String)> = world
                .population_of(&world.player.0)
                .peoples
                .iter()
                .take(5)
                .map(|(p, _)| (people_color(*p), p.name().to_string()))
                .collect();
            out.push((QUIET, "Stripes: no clear majority".into()));
            out
        }
        _ => [8.0, 3.0, 0.0, -3.0, -8.0]
            .map(|v: f32| {
                let text = if v == 0.0 {
                    "In balance".to_string()
                } else {
                    format!(
                        "{}{} per 1,000 a year",
                        if v > 0.0 { "+" } else { "−" },
                        v.abs()
                    )
                };
                (moves_color(v), text)
            })
            .to_vec(),
    }
}
pub(super) fn hint(lens: Lens, world: &World, code: &str) -> Option<String> {
    let (s, months) = place(world, code)?;
    if s.people == 0 {
        return None;
    }
    Some(match lens {
        Lens::Living => format!("Standard of living {}: {}", s.living, living_word(s.living)),
        Lens::Peoples => s
            .peoples
            .iter()
            .take(3)
            .map(|(p, n)| format!("{} {}%", p.name(), n * 100 / s.people))
            .collect::<Vec<_>>()
            .join(", "),
        _ => {
            let v = net_per_thousand(&s, months);
            format!(
                "Net migration {}{:.1} per 1,000 a year",
                if v < 0.0 { "−" } else { "+" },
                v.abs()
            )
        }
    })
}
/// What the province panel says about the people who live there.
pub(super) fn province(ui: &mut Ui, world: &World, province: &str) {
    let Some(s) = world.population_in(province).filter(|s| s.people > 0) else {
        return;
    };
    theme::section(ui, "People");
    page::headline(ui, &s);
    page::jobs_bar(ui, &s);
    ui.add_space(3.0);
    page::shares(ui, &s, 5);
    let appeal = world.province_appeal(province);
    let sum = appeal.sum();
    let response = theme::meter(
        ui,
        (sum + 40) as f32 / 80.0,
        match sum {
            ..-5 => BAD,
            -5..=5 => theme::INFO,
            _ => GOOD,
        },
        &format!(
            "{} to people looking for a new home ({})",
            if sum < -5 {
                "Unattractive"
            } else if sum > 5 {
                "Attractive"
            } else {
                "Ordinary"
            },
            theme::signed(sum.into())
        ),
    );
    response.on_hover_ui(|ui| {
        let lines: Vec<_> = appeal
            .reasons()
            .iter()
            .filter(|(_, v)| *v != 0)
            .map(|(l, v)| {
                (
                    (*l).to_string(),
                    theme::signed((*v).into()),
                    sign_color((*v).into()),
                )
            })
            .collect();
        breakdown(
            ui,
            "Compared with the rest of the country",
            (theme::signed(sum.into()), sign_color(sum.into())),
            &lines,
        );
        note(
            ui,
            "People move to where this is higher, if the law lets them.",
        );
    });
}
impl Population {
    /// Open the page about incomes and needs.
    pub fn show_needs(&mut self) {
        self.page = Page::Classes;
    }
    pub fn show(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
        let code = world.player.0.clone();
        let s = world.population_of(&code);
        if s.people == 0 {
            empty(ui, "users", "This campaign does not follow its people.");
            return None;
        }
        tabs(
            ui,
            &mut self.page,
            &[
                (Page::People, "People"),
                (Page::Classes, "Classes"),
                (Page::Moves, "Migration"),
                (Page::Borders, "Borders"),
                (Page::Pensions, "Pensions"),
            ],
        );
        ui.add_space(4.0);
        match self.page {
            Page::People => page::people(ui, content, world, &s),
            Page::Classes => {
                self.classes(ui, world);
                None
            }
            Page::Moves => self.moves(ui, content, world, &s),
            Page::Borders => self.borders(ui, content, world, &s),
            Page::Pensions => self.pensions(ui, content, world, &s),
        }
    }
}
