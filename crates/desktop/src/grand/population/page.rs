//! The four pages of the population ministry.
use super::*;

fn permille(n: i64, of: i64) -> String {
    let v = n * 1000 / of.max(1);
    format!("{}.{}%", v / 10, v % 10)
}
fn signed_count(n: i64) -> String {
    if n < 0 {
        format!("−{}", count_text(-n))
    } else {
        format!("+{}", count_text(n))
    }
}
/// A sunken field with an icon, a value and what it stands for.
pub(in crate::grand) fn figure(
    ui: &mut Ui,
    icon: &str,
    color: Color32,
    value: &str,
    caption: &str,
) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 42.0), Sense::hover());
    let p = ui.painter();
    material::well(p, rect);
    glyph(
        p,
        rect.left_center() + Vec2::new(16.0, 0.0),
        icon,
        18.0,
        color,
    );
    let (left, width) = (rect.left() + 32.0, rect.width() - 36.0);
    line(
        p,
        Pos2::new(left, rect.top() + 13.0),
        Align2::LEFT_CENTER,
        value,
        shrink(p, value, 18.0, width),
        PARCHMENT,
        width,
    );
    line(
        p,
        Pos2::new(left, rect.top() + 30.0),
        Align2::LEFT_CENTER,
        caption,
        body(12.0),
        MUTED,
        width,
    );
    response
}
/// People, living, towns and work at a glance. `months` scales the flows to a year.
pub(super) fn headline(ui: &mut Ui, s: &PopulationSummary, months: i64) {
    let natural = (s.flows.births - s.flows.deaths) * months;
    ui.columns(4, |cells| {
        figure(
            &mut cells[0],
            "users",
            theme::NATION,
            &count_text(s.people),
            "people",
        )
        .on_hover_text(format!(
            "{} births and {} deaths a year: {}.",
            count_text(s.flows.births * months),
            count_text(s.flows.deaths * months),
            signed_count(natural)
        ));
        figure(
            &mut cells[1],
            "house",
            living_color(s.living),
            &s.living.to_string(),
            &format!("living: {}", living_word(s.living).to_lowercase()),
        )
        .on_hover_ui(|ui| {
            ui.label(format!("People hope for {}.", s.hopes));
            ui.label(format!("{}% radicals, {}% loyalists.", s.radical, s.loyal));
            note(
                ui,
                "Lives below hopes make radicals. Hopes rise quickly and fall slowly.",
            );
        });
        figure(
            &mut cells[2],
            "buildings",
            theme::INFO,
            &permille(s.towns.into(), 1000),
            "live in towns",
        )
        .on_hover_text("Families who leave the land mostly move into town.");
        figure(
            &mut cells[3],
            "door_open",
            if s.idle() > 100 { WARN } else { GOOD },
            &permille(s.idle().into(), 1000),
            "out of work",
        )
        .on_hover_text(format!(
            "{} people work or look for work.",
            count_text(s.labour())
        ));
    });
}
/// Everybody who works, as one bar.
pub(super) fn jobs_bar(ui: &mut Ui, s: &PopulationSummary) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 14.0), Sense::hover());
    let parts: Vec<(f32, Color32)> = PopJob::ALL
        .iter()
        .map(|j| (s.work[*j as usize] as f32, job_look(*j).1))
        .collect();
    segments(ui.painter(), rect, &parts, s.labour() as f32);
    response.on_hover_ui(|ui| {
        let lines: Vec<_> = PopJob::ALL
            .iter()
            .filter(|j| s.work[**j as usize] > 0)
            .map(|j| {
                (
                    j.label().to_string(),
                    permille(s.work[*j as usize], s.labour()),
                    job_look(*j).1,
                )
            })
            .collect();
        breakdown(
            ui,
            "What people do",
            (count_text(s.labour()), PARCHMENT),
            &lines,
        );
    });
}
fn bar_row(ui: &mut Ui, label: &str, n: i64, of: i64, color: Color32, icon: &str) -> Response {
    let (rect, response) = row(ui, 22.0, label, false);
    let p = ui.painter();
    glyph(
        p,
        rect.left_center() + Vec2::new(13.0, 0.0),
        icon,
        14.0,
        color,
    );
    // In half a panel the name matters more than the bar.
    let narrow = rect.width() < 360.0;
    let name = if narrow {
        rect.width() - 134.0
    } else {
        rect.width() * 0.40
    };
    line(
        p,
        rect.left_center() + Vec2::new(26.0, 0.0),
        Align2::LEFT_CENTER,
        label,
        body(13.0),
        PARCHMENT,
        name - 28.0,
    );
    if narrow {
        let under = Rect::from_min_max(
            Pos2::new(rect.left() + 26.0, rect.bottom() - 3.0),
            Pos2::new(rect.right() - 6.0, rect.bottom() - 1.0),
        );
        segments(p, under, &[(n as f32, color)], of.max(1) as f32);
    } else {
        let bar = Rect::from_min_max(
            Pos2::new(rect.left() + name, rect.top() + 6.0),
            Pos2::new(rect.right() - 142.0, rect.bottom() - 6.0),
        );
        segments(p, bar, &[(n as f32, color)], of.max(1) as f32);
    }
    line(
        p,
        Pos2::new(rect.right() - 62.0, rect.center().y),
        Align2::RIGHT_CENTER,
        &count_text(n),
        body(12.5),
        MUTED,
        76.0,
    );
    line(
        p,
        Pos2::new(rect.right() - 6.0, rect.center().y),
        Align2::RIGHT_CENTER,
        &permille(n, of),
        bold(13.0),
        PARCHMENT,
        54.0,
    );
    response
}
/// The largest peoples of a place.
pub(super) fn shares(ui: &mut Ui, s: &PopulationSummary, most: usize) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        for (people, n) in s.peoples.iter().take(most) {
            bar_row(
                ui,
                people.name(),
                *n,
                s.people,
                people_color(*people),
                "users_three",
            );
        }
        let rest: i64 = s.peoples.iter().skip(most).map(|(_, n)| n).sum();
        if rest > 0 {
            bar_row(ui, "Others", rest, s.people, MUTED, "users_three");
        }
    });
}
/// Seventeen five-year groups, the youngest at the bottom.
fn pyramid(ui: &mut Ui, s: &PopulationSummary, retire: i32) {
    let step = 11.0;
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), AGE_BANDS as f32 * step + 12.0),
        Sense::hover(),
    );
    let p = ui.painter();
    material::well(p, rect);
    let most = s.ages.iter().copied().max().unwrap_or(1).max(1) as f32;
    let middle = rect.center().x;
    let half = rect.width() / 2.0 - 58.0;
    for (i, n) in s.ages.iter().enumerate() {
        let y = rect.bottom() - 6.0 - (i as f32 + 1.0) * step;
        let width = half * *n as f32 / most;
        let color = if i < 3 {
            Color32::from_rgb(112, 152, 172)
        } else if (i as i32) * 5 < retire {
            Color32::from_rgb(150, 142, 96)
        } else {
            Color32::from_rgb(156, 102, 88)
        };
        p.rect_filled(
            Rect::from_min_max(
                Pos2::new(middle - width, y + 1.0),
                Pos2::new(middle + width, y + step - 1.0),
            ),
            0.0,
            color,
        );
        let label = if i + 1 == AGE_BANDS {
            "80 and over".to_string()
        } else {
            format!("{} to {}", i * 5, i * 5 + 4)
        };
        if i % 2 == 0 {
            line(
                p,
                Pos2::new(rect.left() + 6.0, y + step / 2.0),
                Align2::LEFT_CENTER,
                &label,
                body(10.5),
                MUTED,
                54.0,
            );
            line(
                p,
                Pos2::new(rect.right() - 6.0, y + step / 2.0),
                Align2::RIGHT_CENTER,
                &permille(*n, s.people),
                body(10.5),
                MUTED,
                50.0,
            );
        }
    }
    response.on_hover_ui(|ui| {
        let sum = |r: std::ops::Range<usize>| s.ages[r].iter().sum::<i64>();
        ui.label(format!(
            "{} are younger than 15, {} are 65 or older.",
            permille(sum(0..3), s.people),
            permille(sum(13..17), s.people)
        ));
        note(
            ui,
            "Blue: children. Yellow: working age. Red: past the retirement age.",
        );
    });
}
/// Births, deaths and moves of the last twelve months, each with its reasons.
fn vitals(ui: &mut Ui, world: &World, s: &PopulationSummary) {
    let f = &s.flows;
    let reasons = world.vital_reasons(&world.player.0);
    let abroad = f.arrived - f.departed;
    let growth = f.births - f.deaths + abroad;
    let rate = |n: i64| {
        let v = n * 10_000 / s.people.max(1);
        format!("{}.{}", v.abs() / 10, v.abs() % 10)
    };
    let explain = |ui: &mut Ui, what: &str, i: usize, n: i64| {
        ui.label(format!("{} per 1,000 people in twelve months.", rate(n)));
        let Some(list) = reasons.as_ref().map(|r| &r[i]) else {
            return;
        };
        let percent = |v: i32| format!("{}%", theme::signed(v.into()));
        let lines: Vec<_> = list
            .iter()
            .filter(|(_, v)| *v != 0)
            .map(|(l, v)| ((*l).to_string(), percent(*v), WARN))
            .collect();
        if lines.is_empty() {
            note(
                ui,
                format!("{what} follow the age of the people, as in 2000."),
            );
        } else {
            let sum = list.iter().map(|(_, v)| *v).sum();
            breakdown(
                ui,
                &format!("{what} at each age, against 2000"),
                (percent(sum), PARCHMENT),
                &lines,
            );
        }
    };
    ui.columns(4, |cells| {
        figure(&mut cells[0], "plus", GOOD, &count_text(f.births), "births")
            .on_hover_ui(|ui| explain(ui, "Births", 0, f.births));
        figure(&mut cells[1], "minus", BAD, &count_text(f.deaths), "deaths")
            .on_hover_ui(|ui| explain(ui, "Deaths", 1, f.deaths));
        figure(
            &mut cells[2],
            "suitcase",
            sign_color(abroad),
            &signed_count(abroad),
            "from abroad",
        )
        .on_hover_text(format!(
            "{} came and {} left. The Migration page shows where from, where to and why.",
            count_text(f.arrived),
            count_text(f.departed)
        ));
        figure(
            &mut cells[3],
            if growth < 0 { "trend_down" } else { "trend_up" },
            sign_color(growth),
            &signed_count(growth),
            "growth",
        )
        .on_hover_text("Births, less deaths, plus people from abroad, in the last twelve months.");
    });
}
pub(super) fn people(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    s: &PopulationSummary,
) -> Option<Outcome> {
    headline(ui, s, 1);
    ui.add_space(4.0);
    vitals(ui, world, s);
    ui.add_space(4.0);
    let retire = world
        .pension_scheme(&world.player.0)
        .map_or(65, |p| p.age / 12);
    let wide = ui.available_width() > 560.0;
    let draw_jobs = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        for j in PopJob::ALL {
            let n = s.work[*j as usize];
            if n > 0 {
                let (icon, color) = job_look(*j);
                bar_row(ui, j.label(), n, s.labour(), color, icon);
            }
        }
    };
    if wide {
        ui.columns(2, |cells| {
            theme::section(&mut cells[0], "Ages");
            pyramid(&mut cells[0], s, retire);
            theme::section(&mut cells[1], "Work");
            draw_jobs(&mut cells[1]);
        });
    } else {
        theme::section(ui, "Ages");
        pyramid(ui, s, retire);
        theme::section(ui, "Work");
        ui.scope(draw_jobs);
    }
    theme::section(ui, "Peoples");
    shares(ui, s, 10);
    note(
        ui,
        "Numbers of peoples and faiths at the start are rounded estimates.",
    );
    theme::section(ui, "Faiths");
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        for (f, n) in s.faiths.iter().take(6) {
            bar_row(ui, f.name(), *n, s.people, theme::POLITICS, "hand_heart");
        }
    });
    theme::section(ui, "Provinces");
    let mut outcome = None;
    let state = state(world)?;
    let mut rows: Vec<(&str, PopulationSummary)> = state
        .provinces_of(&world.player.0)
        .filter_map(|(id, _)| Some((id, world.population_in(id)?)))
        .collect();
    rows.sort_by_key(|(id, s)| (-s.people, *id));
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        for (id, s) in rows {
            let name = world.province_name(content, id);
            let (rect, response) = row(ui, 24.0, &name, false);
            let p = ui.painter();
            line(
                p,
                rect.left_center() + Vec2::new(8.0, 0.0),
                Align2::LEFT_CENTER,
                &name,
                bold(13.0),
                PARCHMENT,
                rect.width() * 0.36,
            );
            let net = net_per_thousand(&s, 12);
            let cells = [
                (count_text(s.people), PARCHMENT),
                (format!("living {}", s.living), living_color(s.living)),
                (format!("towns {}%", s.towns / 10), MUTED),
                (
                    format!("{}{:.1}‰", if net < 0.0 { "−" } else { "+" }, net.abs()),
                    if net < 0.0 { BAD } else { GOOD },
                ),
            ];
            let width = rect.width() * 0.15;
            for (i, (text, color)) in cells.iter().enumerate() {
                line(
                    p,
                    Pos2::new(rect.right() - 6.0 - width * (3 - i) as f32, rect.center().y),
                    Align2::RIGHT_CENTER,
                    text,
                    body(12.5),
                    *color,
                    width - 4.0,
                );
            }
            if response
                .on_hover_text("Last figure: people gained or lost by moving, per 1,000 a year.")
                .clicked()
            {
                outcome = Some(Outcome::SelectProvince(id.to_string()));
            }
        }
    });
    outcome
}
fn reasons_ui(ui: &mut Ui, title: &str, reasons: &MoveReasons) {
    let sum: i32 = reasons.iter().map(|(_, v)| *v).sum();
    let lines: Vec<_> = reasons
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
        title,
        (theme::signed(sum.into()), sign_color(sum.into())),
        &lines,
    );
    note(ui, "Every 10 points double the number who want to go.");
}
impl Population {
    pub(super) fn moves(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        s: &PopulationSummary,
    ) -> Option<Outcome> {
        let f = &s.flows;
        ui.columns(4, |cells| {
            let mut show = |i: usize, icon, color, n: i64, caption, about| {
                figure(&mut cells[i], icon, color, &count_text(n), caption).on_hover_text(about);
            };
            show(
                0,
                "arrow_down",
                GOOD,
                f.arrived,
                "came from abroad",
                "In the last twelve months.",
            );
            show(
                1,
                "arrow_up",
                BAD,
                f.departed,
                "went abroad",
                "In the last twelve months.",
            );
            show(
                2,
                "arrows_left_right",
                theme::INFO,
                f.came,
                "moved inside",
                "From one province to another, in the last twelve months.",
            );
            show(
                3,
                "eye_slash",
                WARN,
                s.papers[PopPapers::Without as usize],
                "without papers",
                "They earn less, pay little tax and cannot complain.",
            );
        });
        let state = state(world)?;
        let code = &world.player.0;
        let book = state.population.countries.get(code)?;
        let mut outcome = None;
        let mut picked = None;
        for (title, list, coming) in [
            ("Where newcomers come from", &book.came_from, true),
            ("Where people go", &book.went_to, false),
        ] {
            theme::section(ui, title);
            let mut rows: Vec<_> = list.iter().collect();
            rows.sort_by_key(|(c, n)| (-**n, *c));
            if rows.is_empty() {
                note(ui, "Nobody yet. The first month is not over.");
            }
            let listed: i64 = rows.iter().map(|(_, n)| **n).sum();
            let most = listed.max(if coming { f.arrived } else { f.departed });
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                for (other, n) in rows.into_iter().take(8) {
                    let response = bar_row(
                        ui,
                        &name_of(content, other),
                        *n,
                        most,
                        if coming { GOOD } else { BAD },
                        "suitcase",
                    );
                    let response = response.on_hover_ui(|ui| {
                        let (a, b) = if coming { (other, code) } else { (code, other) };
                        reasons_ui(
                            ui,
                            &format!(
                                "Why people move from {} to {}",
                                name_of(content, a),
                                name_of(content, b)
                            ),
                            &world.migration_reasons(a, b),
                        );
                    });
                    if response.clicked() {
                        picked = Some(other.clone());
                    }
                }
            });
        }
        if picked.is_some() {
            self.other = picked;
            self.page = Page::Borders;
        }
        let sent = book.remittances(code);
        if sent > 0 {
            note(
                ui,
                format!(
                    "People abroad send home {}.{:02}% of the economy a year.",
                    sent / 100,
                    sent % 100
                ),
            );
        }
        if !state.population.waves.is_empty() {
            theme::section(ui, "On the move together");
            for w in &state.population.waves {
                let holder = state.province_holder(&w.to).unwrap_or(&w.to);
                let text = format!(
                    "{} from {} to {}: {} so far",
                    w.people.name(),
                    name_of(content, &w.from),
                    name_of(content, holder),
                    count_text(w.moved)
                );
                if chip(ui, "waves", &text, WARN)
                    .on_hover_text(format!(
                        "Until {}. Life at home has fallen far short of what it was.",
                        short_date(w.until)
                    ))
                    .clicked()
                {
                    outcome = Some(Outcome::FocusMap(w.to.clone()));
                }
            }
        }
        theme::section(ui, "Within the country");
        let free = world.residence_freedom(code);
        theme::meter(
            ui,
            free as f32 / 1000.0,
            if free < 500 { BAD } else { GOOD },
            &format!("{}% may choose where they live", free / 10),
        )
        .on_hover_text(
            "The law on moving within the country decides. It is changed under Politics.",
        );
        if order_response(
            ui,
            "Show net migration on the map",
            "map",
            &Ok(Quote::default()),
            Tone::Plain,
        )
        .clicked()
        {
            outcome = Some(Outcome::MapMode(Lens::Moves));
        }
        outcome
    }
    pub(super) fn borders(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        s: &PopulationSummary,
    ) -> Option<Outcome> {
        let code = &world.player.0;
        let b = world.border_service(code)?;
        let mut outcome = None;
        theme::section(ui, "What the law says");
        ui.columns(2, |cells| {
            let entry = world.entry_openness(code);
            theme::meter(
                &mut cells[0],
                entry as f32 / 1000.0,
                theme::INFO,
                &format!("{}% of applicants may come", entry / 10),
            )
            .on_hover_text("Follows the migration law. Treaties on free movement come first.");
            let exit = world.exit_freedom(code);
            theme::meter(
                &mut cells[1],
                exit as f32 / 1000.0,
                if exit < 900 { BAD } else { GOOD },
                &format!("{}% may leave", exit / 10),
            )
            .on_hover_text(
                "Closing the way out keeps doctors at home. It also makes radicals, and some leave at night.",
            );
        });
        if order_response(
            ui,
            "Change the laws",
            "scroll",
            &Ok(Quote::default()),
            Tone::Plain,
        )
        .clicked()
        {
            outcome = Some(Outcome::Open(crate::Tab::Factions));
        }
        theme::section(ui, "Border guard");
        let goal = world.guard_target(code, b.level);
        theme::meter(
            ui,
            b.quality as f32 / 100.0,
            theme::MILITARY,
            &format!("{}: stops {}% at the fence, heading for {goal}%", b.level.label(), b.quality),
        )
        .on_hover_text("Money decides what a guard can become; honest government adds a little. Training takes years.");
        let mut buttons = |ui: &mut Ui, items: Vec<(PopulationOrder, &str, &str)>| {
            let columns = action_columns(ui);
            grid(ui, &items, columns, |ui, (o, label, icon)| {
                if let Some(x) = order_button(ui, content, world, order(o.clone()), label, icon) {
                    outcome = Some(x);
                }
            });
        };
        buttons(
            ui,
            GuardLevel::ALL
                .iter()
                .filter(|l| **l != b.level)
                .map(|l| (PopulationOrder::Guard { level: *l }, l.label(), "shield"))
                .collect(),
        );
        theme::section(ui, "People in flight");
        note(ui, format!("Today: {}.", b.refugees.label().to_lowercase()));
        buttons(
            ui,
            RefugeeRule::ALL
                .iter()
                .filter(|r| **r != b.refugees)
                .map(|r| {
                    (
                        PopulationOrder::Refugees { rule: *r },
                        r.label(),
                        "hand_heart",
                    )
                })
                .collect(),
        );
        theme::section(ui, "People without papers");
        note(
            ui,
            format!(
                "{} people, {} of everybody who lives here.",
                count_text(s.papers[PopPapers::Without as usize]),
                permille(s.papers[PopPapers::Without as usize], s.people)
            ),
        );
        buttons(
            ui,
            vec![
                (PopulationOrder::Amnesty, "Give them papers", "file_text"),
                if b.expelling > 0 {
                    (
                        PopulationOrder::Expel { on: false },
                        "Stop the raids",
                        "peace",
                    )
                } else {
                    (PopulationOrder::Expel { on: true }, "Expel them", "siren")
                },
            ],
        );
        theme::section(ui, "Visas by country");
        let state = state(world)?;
        let mut codes: Vec<&String> = state
            .population
            .countries
            .get(code)?
            .came_from
            .keys()
            .chain(b.visas.keys())
            .chain(self.other.as_ref())
            .chain(state.nations.keys().map(|c| &c.0))
            .filter(|c| *c != code)
            .collect();
        codes.sort_by_key(|c| name_of(content, c));
        codes.dedup();
        let mut chosen = self.other.clone();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(4.0);
            for c in codes {
                let on = chosen.as_ref() == Some(c);
                let color = match b.visas.get(c) {
                    Some(VisaRule::Barred) => BAD,
                    Some(VisaRule::Easy) => GOOD,
                    _ if on => BRASS_BRIGHT,
                    _ => MUTED,
                };
                let icon = if on { "check" } else { "flag" };
                if chip(ui, icon, &name_of(content, c), color)
                    .interact(Sense::click())
                    .clicked()
                {
                    chosen = Some(c.clone());
                }
            }
        });
        self.other = chosen;
        if let Some(other) = &self.other {
            let now = b.visas.get(other).copied().unwrap_or(VisaRule::Usual);
            ui.add_space(3.0);
            note(
                ui,
                format!(
                    "Citizens of {}: {}.",
                    name_of(content, other),
                    now.label().to_lowercase()
                ),
            );
            buttons(
                ui,
                VisaRule::ALL
                    .iter()
                    .filter(|r| **r != now)
                    .map(|r| {
                        (
                            PopulationOrder::Visa {
                                country: other.clone(),
                                rule: *r,
                            },
                            r.label(),
                            "envelope",
                        )
                    })
                    .collect(),
            );
            theme::section(ui, "Why they come");
            reasons_ui(
                ui,
                &format!("From {}", name_of(content, other)),
                &world.migration_reasons(other, code),
            );
        }
        outcome
    }
    pub(super) fn pensions(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        s: &PopulationSummary,
    ) -> Option<Outcome> {
        let code = &world.player.0;
        let p = world.pension_scheme(code)?;
        let y = world.pension_year(code);
        let share = |bps: i32| format!("{}.{:02}%", bps / 100, bps.abs() % 100);
        ui.columns(4, |cells| {
            figure(
                &mut cells[0],
                "hourglass",
                theme::POLITICS,
                &count_text(y.pensioners),
                "pensioners",
            )
            .on_hover_text(format!(
                "{} workers pay for every 10 pensioners.",
                y.payers * 10 / y.pensioners.max(1)
            ));
            figure(
                &mut cells[1],
                "receipt",
                WARN,
                &share(y.paid_out),
                "paid out",
            )
            .on_hover_text(
                "Share of the economy. Follows the number of old people and the benefit.",
            );
            figure(
                &mut cells[2],
                "hand_coins",
                GOOD,
                &share(y.paid_in),
                "paid in",
            )
            .on_hover_text("Contributions from wages, as a share of the economy.");
            figure(
                &mut cells[3],
                "vault",
                theme::ECONOMY,
                &share(p.fund),
                "saved",
            )
            .on_hover_text(format!(
                "Savings, as a share of the economy. They pay {} this year.",
                share(y.from_fund)
            ));
        });
        ui.add_space(4.0);
        let lines = vec![
            (
                "Benefits".to_string(),
                format!("−{}", share(y.paid_out)),
                BAD,
            ),
            (
                "Contributions kept by the state".into(),
                format!("+{}", share(y.paid_out - y.from_fund - y.gap)),
                GOOD,
            ),
            (
                "Paid from savings".into(),
                format!("+{}", share(y.from_fund)),
                GOOD,
            ),
            (
                "Already in the budget of 2000".into(),
                format!(
                    "{}{}",
                    if p.first < 0 { "−" } else { "+" },
                    share(p.first.abs())
                ),
                MUTED,
            ),
        ];
        let change = p.first - y.gap;
        breakdown(
            ui,
            "What pensions do to the Treasury, against 2000",
            (
                format!(
                    "{}{}",
                    if change < 0 { "−" } else { "+" },
                    share(change.abs())
                ),
                sign_color(change.into()),
            ),
            &lines,
        );
        if p.anger > 0 {
            theme::meter(
                ui,
                p.anger as f32 / 40.0,
                BAD,
                &format!("Anger over the last reform: {}", p.anger),
            )
            .on_hover_text("Fades by one every two months.");
        }
        theme::section(ui, "The rules");
        note(
            ui,
            format!(
                "{}. Retirement at {} years and {} months, {} of wages paid in, {} of an average wage paid out.",
                p.kind(),
                p.age / 12,
                p.age % 12,
                permille(p.rate.into(), 1000),
                permille(p.benefit.into(), 1000)
            ),
        );
        if p.law == Some(Statute::OldAgeAtHome) {
            note(
                ui,
                "There is no state pension. The law on pensions is changed under Politics.",
            );
            return order_response(
                ui,
                "Change the law",
                "scroll",
                &Ok(Quote::default()),
                Tone::Plain,
            )
            .clicked()
            .then_some(Outcome::Open(crate::Tab::Factions));
        }
        let current = [p.age_goal / 12, p.rate_goal, p.benefit_goal, p.saved];
        let draft = self.draft.get_or_insert(current);
        for (i, (label, range, unit)) in [
            ("Retirement age", 50..=75, 1),
            ("Contribution, % of wages", 0..=350, 10),
            ("Benefit, % of an average wage", 100..=800, 10),
            ("Saved instead of handed on, %", 0..=1000, 10),
        ]
        .into_iter()
        .enumerate()
        {
            ui.horizontal(|ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(label).color(PARCHMENT));
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    let step = if i == 0 { 1.0 } else { 10.0 };
                    ui.add(
                        egui::Slider::new(&mut draft[i], range)
                            .step_by(step)
                            .custom_formatter(move |v, _| format!("{}", v / f64::from(unit)))
                            .show_value(true),
                    );
                });
            });
        }
        let [age, rate, benefit, saved] = *draft;
        ui.add_space(3.0);
        if *draft == current {
            note(
                ui,
                "Move a slider to draft a reform. Its price appears here.",
            );
            return None;
        }
        let gain = world.pension_forecast(code, age, rate, benefit, saved);
        theme::meter(
            ui,
            0.5 + gain as f32 / 600.0,
            if gain < 0 { BAD } else { GOOD },
            &format!(
                "Treasury {}{} of the economy a year",
                if gain < 0 { "−" } else { "+" },
                share(gain.abs())
            ),
        );
        let _ = s;
        let action = order(PopulationOrder::Pension {
            age,
            rate,
            benefit,
            saved,
        });
        if let Ok(q) = world.strategy_quote(content, &world.player, &action) {
            for l in q.lines {
                note(ui, l);
            }
        }
        let outcome = order_button(ui, content, world, action, "Reform pensions", "gavel");
        if outcome.is_some() {
            self.draft = None;
        }
        outcome
    }
}
