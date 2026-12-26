//! What each main number is made of and what would change it, shown on hover.
use super::*;
use sim_core::PowerScore;
use theme::{BAD, GOOD, MUTED, WARN, grade, money};

type Row = (String, String, Color32);

fn points(value: i32) -> Color32 {
    match value {
        ..0 => BAD,
        0 => MUTED,
        _ => GOOD,
    }
}
/// Heading, one sentence, the parts, and ways to change the figure.
pub fn sheet(ui: &mut egui::Ui, title: &str, about: &str, rows: &[Row], change: &[(&str, &str)]) {
    ui.set_max_width(320.0);
    ui.spacing_mut().item_spacing.y = 3.0;
    ui.label(
        RichText::new(title)
            .font(theme::display(17.0))
            .color(BRASS_BRIGHT),
    );
    ui.add(egui::Label::new(RichText::new(about).color(MUTED)).wrap());
    if !rows.is_empty() {
        const GAP: f32 = 22.0;
        let laid: Vec<_> = rows
            .iter()
            .map(|(label, value, color)| {
                let text =
                    |t: &str, font, color| ui.painter().layout_no_wrap(t.to_owned(), font, color);
                let font = egui::TextStyle::Body.resolve(ui.style());
                (
                    text(label, font, PARCHMENT),
                    text(value, theme::bold(14.0), *color),
                )
            })
            .collect();
        // One right edge for all sums, as far out as the widest row needs.
        let width = laid
            .iter()
            .map(|(l, v)| l.size().x + GAP + v.size().x)
            .fold(280.0, f32::max);
        let (line, _) = ui.allocate_exact_size(vec2(width, 3.0), egui::Sense::hover());
        material::rule(ui.painter(), line.x_range(), line.top());
        for (label, value) in laid {
            ui.allocate_ui_with_layout(
                vec2(width, label.size().y.max(value.size().y)),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let gap = width - label.size().x - value.size().x;
                    ui.label(label);
                    ui.add_space(gap);
                    ui.label(value);
                },
            );
        }
    }
    if !change.is_empty() {
        ui.add_space(2.0);
        ui.label(
            RichText::new("What would change it")
                .font(theme::bold(13.0))
                .color(BRASS),
        );
        for (icon, text) in change {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(theme::icon_text(icon, 13.0, BRASS));
                ui.add(egui::Label::new(RichText::new(*text).color(PARCHMENT)).wrap());
            });
        }
    }
}
/// Much of the tax on public wages arrives once a month, so the first weeks look
/// worse than they are.
pub fn first_month(content: &Content, world: &World) -> bool {
    let opening = content.start_day().map_or(0, CampaignDay::units);
    world.day.units() < opening + 30
}
pub fn cash(ui: &mut egui::Ui, content: &Content, world: &World) {
    let c = world.player_country();
    let mut rows: Vec<Row> = vec![];
    for (label, value) in world.daily_balance_parts(content) {
        rows.push((
            label.into(),
            format!("{} a day", screens::kit::signed_money(value)),
            points(value.signum() as i32),
        ));
    }
    let total = world.average_daily_balance(content);
    if !rows.is_empty() {
        rows.push((
            "Balance".into(),
            format!("{} a day", screens::kit::signed_money(total)),
            points(total.signum() as i32),
        ));
    }
    rows.push((
        "Debt".into(),
        format!("{} at 4% a year", money(c.debt.0)),
        PARCHMENT,
    ));
    if c.committed_cash.0 > 0 {
        rows.push((
            "Set aside for programmes".into(),
            money(c.committed_cash.0),
            PARCHMENT,
        ));
    }
    if c.arrears.0 > 0 {
        rows.push(("Unpaid bills".into(), money(c.arrears.0), BAD));
    }
    if !crate::sums::mark().is_empty() {
        let cash = theme::dollars(c.available_cash().0);
        rows.push(("Free cash in US dollars".into(), cash, PARCHMENT));
    }
    let about = if world.average_daily_balance(content) == 0 && rows.len() < 2 {
        "Money you can spend today. Let a day pass, and this will show where it comes from and where it goes."
    } else if first_month(content, world) {
        "Money you can spend today. Part of the tax comes in once a month, so the balance looks worse than it is until 31 January."
    } else {
        "Money you can spend today, with the average day of the last month. One-off costs are left out."
    };
    sheet(
        ui,
        "Free cash",
        about,
        &rows,
        &[
            (
                "arrow_up",
                "Income tax, trade agreements and factories that sell.",
            ),
            (
                "arrow_down",
                "Services, welfare, a large army and interest on debt.",
            ),
        ],
    );
}
pub fn influence(ui: &mut egui::Ui, content: &Content, world: &World) {
    let (rate, parts) = world.influence_rate(content, &world.player);
    let mut rows: Vec<Row> = parts
        .into_iter()
        .map(|(label, value)| {
            (
                label,
                format!("{:+.2}", value as f32 / 100.0),
                points(value),
            )
        })
        .collect();
    rows.push((
        "Each day".into(),
        format!("{:+.2}", rate as f32 / 100.0),
        points(rate),
    ));
    sheet(
        ui,
        "Influence",
        "Your word abroad and at home. You spend it on focuses, laws, envoys, treaties and pressure.",
        &rows,
        &[
            ("arrow_up", "Public approval, prestige and some focuses."),
            (
                "arrow_down",
                "Envoys, alliances and spheres to look after. A store above 100 fades, so use it.",
            ),
        ],
    );
}
pub fn approval(ui: &mut egui::Ui, content: &Content, world: &World) {
    let me = &world.player;
    let elected = world
        .politics_of(me)
        .map_or(world.player_country().next_election.is_some(), |p| {
            p.regime.competitive()
        });
    let about = if elected {
        "Share of the people content with your government. It decides elections and keeps the streets calm."
    } else {
        "Share of the people content with your rule. Nobody votes you out, but anger fills the streets and unsettles your circle."
    };
    let Some(outlook) = world
        .approval_outlook(content, me)
        .filter(|_| world.day.units() > 0)
    else {
        sheet(ui, "Public approval", about, &[], &[]);
        return;
    };
    let mut rows: Vec<Row> = outlook
        .parts
        .iter()
        .map(|(label, value)| ((*label).into(), format!("{value:+}"), points(*value)))
        .collect();
    rows.push((
        "Heading for".into(),
        format!("{}%", outlook.heading),
        grade(outlook.heading, 40, 55),
    ));
    let worst = weakest(&outlook);
    let mut change = vec![];
    if let Some((_, _, cure)) = worst {
        change.push(("arrow_up", cure));
    }
    change.push((
        "clock",
        "It closes about a quarter of the gap at each monthly poll.",
    ));
    sheet(ui, "Public approval", about, &rows, &change);
}
/// How fast prices rise and the strongest reasons.
pub fn prices(ui: &mut egui::Ui, content: &Content, world: &World) {
    let mut parts = world.inflation_parts(content, &world.player);
    parts.retain(|(_, v)| *v != 0);
    parts.sort_by_key(|(_, v)| std::cmp::Reverse(v.abs()));
    parts.truncate(6);
    let rows: Vec<Row> = parts
        .into_iter()
        .map(|(label, v)| {
            let sign = if v < 0 { "−" } else { "+" };
            let v_abs = v.abs();
            (
                label,
                format!("{sign}{}.{}%", v_abs / 100, v_abs % 100 / 10),
                if v > 0 { WARN } else { GOOD },
            )
        })
        .collect();
    sheet(
        ui,
        "Rising prices",
        "How fast prices rise in a year, and what pushes them most. Above 4% people begin to feel it.",
        &rows,
        &[(
            "vault",
            "Public finance, under Prices, has the full list and the tools: the bank's aim, a wage pact, subsidies and price controls.",
        )],
    );
}
/// The part of approval with most to gain: label, policy to open and advice.
pub fn weakest(
    outlook: &sim_core::ApprovalOutlook,
) -> Option<(&'static str, &'static str, &'static str)> {
    // What each part could reasonably be, to compare unlike scales.
    let cures = [
        (
            "Food on the table",
            30,
            "agriculture",
            "A food programme: people are short of food.",
        ),
        (
            "Energy supply",
            5,
            "energy",
            "An energy programme: power is short.",
        ),
        (
            "Public services",
            30,
            "services",
            "Better public services, on the Policies page.",
        ),
        (
            "What wages buy",
            20,
            "welfare",
            "More welfare: too many cannot afford the basics.",
        ),
        (
            "Tax burden",
            -10,
            "income_tax",
            "A lower income tax, if the budget allows it.",
        ),
    ];
    let value = |label: &str| {
        outlook
            .parts
            .iter()
            .find(|(l, _)| *l == label)
            .map_or(0, |(_, v)| *v)
    };
    cures
        .iter()
        .map(|(label, fair, policy, cure)| (fair - value(label), *label, *policy, *cure))
        .filter(|(gap, ..)| *gap > 0)
        .max_by_key(|(gap, ..)| *gap)
        .map(|(_, label, policy, cure)| (label, policy, cure))
}
pub fn needs(ui: &mut egui::Ui, world: &World) {
    let c = world.player_country();
    let r = &c.report;
    let row = |label: &str, met: i32, own: i32| {
        [
            (
                format!("{label} needs met"),
                format!("{met}%"),
                grade(met, 80, 92),
            ),
            (
                format!("{label} made at home"),
                format!("{own}% of need"),
                PARCHMENT,
            ),
        ]
    };
    let mut rows: Vec<Row> = vec![];
    rows.extend(row("Energy", r.energy_coverage, c.energy_capacity));
    rows.extend(row("Food", r.food_coverage, c.food_capacity));
    sheet(
        ui,
        "Needs met",
        "How much of the energy and food your people need reaches them. The bar shows the scarcer one. Imports fill part of a gap, never all of a large one.",
        &rows,
        &[
            (
                "arrow_up",
                "Energy and food programmes on the Policies page, and stocks bought in good time.",
            ),
            ("arrow_down", "Bad harvests, supply shocks and embargoes."),
        ],
    );
}
/// Name, own points and the nearest rival's points for every part of a score.
fn against(own: &PowerScore, other: Option<&PowerScore>) -> Vec<(&'static str, i32, Option<i32>)> {
    let pick = |f: fn(&PowerScore) -> i32| (f(own), other.map(f));
    [
        ("Economy", pick(|s| s.economy)),
        ("Forces", pick(|s| s.military)),
        ("Reach: spheres and pacts", pick(|s| s.reach)),
        ("Prestige", pick(|s| s.prestige)),
        ("Society: approval and needs", pick(|s| s.society)),
        ("Total", pick(PowerScore::total)),
    ]
    .into_iter()
    .map(|(label, (own, other))| (label, own, other))
    .collect()
}
pub fn rank(ui: &mut egui::Ui, content: &Content, world: &World) {
    let ranking = world.power_ranking(content);
    let place = ranking.iter().position(|s| s.country == world.player);
    let Some(place) = place else {
        return;
    };
    let ahead = place.checked_sub(1).map(|i| &ranking[i]);
    let rows: Vec<Row> = against(&ranking[place], ahead)
        .into_iter()
        .map(|(label, own, other)| {
            (
                label.into(),
                other.map_or_else(|| own.to_string(), |o| format!("{own}  ({o})")),
                other.map_or(PARCHMENT, |o| if own < o { WARN } else { GOOD }),
            )
        })
        .collect();
    let about = ahead.map_or_else(
        || "Your place among the powers. Nobody stands above you today.".into(),
        |s| {
            format!(
                "Your place among the powers. In brackets: {}, the next one up. It is a measure, not a race.",
                grand::name_of(content, &s.country.0)
            )
        },
    );
    sheet(
        ui,
        "World ranking",
        &about,
        &rows,
        &[(
            "arrow_up",
            "Growth, spheres of influence, alliances and a content public.",
        )],
    );
}
pub fn forces(ui: &mut egui::Ui, world: &World) {
    let Some(nation) = world
        .strategy
        .as_ref()
        .and_then(|s| s.nations.get(&world.player))
    else {
        return;
    };
    let coming: i32 = nation.recruits.iter().map(|r| r.points).sum();
    let mut rows: Vec<Row> = vec![
        ("Army".into(), nation.army.to_string(), PARCHMENT),
        ("Navy".into(), nation.navy.to_string(), PARCHMENT),
        ("Air force".into(), nation.air.to_string(), PARCHMENT),
        (
            "Readiness".into(),
            format!("{}%", nation.readiness),
            grade(nation.readiness, 35, 60),
        ),
    ];
    if coming > 0 {
        rows.push(("In training".into(), format!("+{coming}"), GOOD));
    }
    if nation.exhaustion > 0 {
        rows.push((
            "War weariness".into(),
            format!("{}%", nation.exhaustion),
            WARN,
        ));
    }
    sheet(
        ui,
        "Forces",
        "Points of army, navy and air force together. Readiness says how much of that strength could fight tomorrow.",
        &rows,
        &[
            ("arrow_up", "Training new units and a higher alert."),
            (
                "coins",
                "Every point above your opening strength costs upkeep.",
            ),
        ],
    );
}
