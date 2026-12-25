//! Construction: what the state and investors are building, in which order and with what money.
use super::*;

pub(super) fn show(ui: &mut Ui, content: &Content, world: &World, e: &EcoState) -> Option<Outcome> {
    let me = world.player.0.as_str();
    let (l, book) = (&e.lands[me], &e.books[me]);
    let mut outcome = None;
    theme::section(ui, "Money for building");
    ui.columns(2, |cells| {
        let percent = l.works * 100 / book.first_works.max(1);
        let ui = &mut cells[0];
        fact(ui, "The state spends a year", &dollars(l.weekly_budget(false) * ECO_WEEKS), PARCHMENT);
        fact(ui, "Against the year 2000", &format!("{percent}%"), PARCHMENT);
        ui.columns(2, |cells| {
            for (ui, (step, label, icon)) in cells
                .iter_mut()
                .zip([(-10, "Less", "minus"), (10, "More", "plus")])
            {
                let to = (percent as i32 + step).clamp(0, ECO_WORKS_MOST);
                let action = order(EcoOrder::Works { percent: to });
                outcome = order_button(ui, content, world, action, label, icon).or(outcome.take());
            }
        });
        let ui = &mut cells[1];
        fact(ui, "Investors spend a year", &dollars(l.invest * ECO_WEEKS), PARCHMENT);
        fact(ui, "Investors have in hand", &dollars(l.pool), sign_color(l.pool))
            .on_hover_text("Owners put part of their dividends here, homes lend some savings, and money comes from abroad or goes there.");
        let action = order(EcoOrder::Officials { on: !l.officials });
        let (label, icon) = if l.officials {
            ("Build only what you order", "lock")
        } else {
            ("Let officials choose sites too", "bank")
        };
        outcome = order_button(ui, content, world, action, label, icon).or(outcome.take());
    });
    let points = e.good_report(me, ECO_POINTS);
    let cover = points.sells * 100 / points.buys.max(1);
    if cover < 95 {
        note(
            ui,
            format!(
                "Construction sectors do {cover}% of the work that is ordered. More of them, or cheaper steel and cement, would speed it up."
            ),
        );
    }
    for (title, none, pick) in [
        (
            "Your orders",
            "Nothing ordered. Open a building or a province to expand it.",
            (|q| q.ordered) as fn(&EcoProject) -> bool,
        ),
        (
            "Chosen by officials",
            "Officials have no sites open.",
            |q| !q.private && !q.ordered,
        ),
        ("Private investors", "Investors have no sites open.", |q| {
            q.private
        }),
    ] {
        let mut sites: Vec<&EcoProject> = l.queue.iter().filter(|q| pick(q)).collect();
        if title != "Your orders" {
            sites.sort_by_key(|q| (-(q.done * 1000 / q.points.max(1)), q.id));
        }
        theme::section(ui, &format!("{title} ({})", sites.len()));
        if sites.is_empty() {
            empty(ui, "hammer", none);
        }
        for q in sites
            .iter()
            .take(if title == "Your orders" { 40 } else { 8 })
        {
            outcome = site(ui, content, world, e, q).or(outcome);
        }
        if title != "Your orders" && sites.len() > 8 {
            note(ui, format!("and {} more", sites.len() - 8));
        }
    }
    outcome
}
fn site(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    e: &EcoState,
    q: &EcoProject,
) -> Option<Outcome> {
    let kind = usize::from(q.kind);
    let k = &eco_table().kinds[kind];
    let done = q.done * 100 / q.points.max(1);
    let left = sites::days_to_go(q).map_or("waiting for money".into(), |days| {
        format!("about {}", span(days))
    });
    let price = e.mean_price(&world.player.0, ECO_POINTS);
    let what = if q.renews {
        "better tools".to_string()
    } else {
        format!("+{} levels", levels(q.size))
    };
    let values = [
        (dollars(q.points * price / ECO_ONE), PARCHMENT, 92.0),
        (format!("{done}%"), GOOD, 46.0),
    ];
    let name = format!("{}, {}", k.name, name_of(content, &q.place));
    let line = Entry {
        icon: kind_look(kind),
        name: &name,
        below: format!("{what}, {left}"),
        below_color: MUTED,
        values: &values,
        marked: false,
    };
    let response = entry(ui, &line);
    let bar = Rect::from_min_size(
        response.rect.left_bottom() - Vec2::new(0.0, 3.0),
        Vec2::new(response.rect.width() * done as f32 / 100.0, 2.0),
    );
    ui.painter().rect_filled(bar, 0.0, GOOD);
    let mut outcome = response
        .clicked()
        .then(|| Outcome::FocusMap(q.place.clone()));
    if q.ordered {
        ui.columns(2, |cells| {
            let first = order(EcoOrder::First { project: q.id });
            outcome = order_button(
                &mut cells[0],
                content,
                world,
                first,
                "Build this first",
                "caret_double_up",
            )
            .or(outcome.take());
            let stop = order(EcoOrder::Cancel { project: q.id });
            outcome = confirm_order_button(
                &mut cells[1],
                content,
                world,
                stop,
                "Cancel",
                "close",
                "What is built so far is lost.",
            )
            .or(outcome.take());
        });
    }
    outcome
}
