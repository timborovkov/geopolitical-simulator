//! The economy inside other pages: a province's buildings, what to build there, warnings and
//! the list of works under way.
use super::*;

fn jump_id() -> egui::Id {
    egui::Id::new("economy-jump")
}
/// The page that another ministry asked for, once.
pub(super) fn asked(ui: &Ui) -> Option<Jump> {
    ui.data_mut(|d| {
        let jump = d.get_temp(jump_id());
        d.remove::<Jump>(jump_id());
        jump
    })
}
/// Open the page of one kind of building.
fn visit(ui: &Ui, kind: usize) -> Outcome {
    ui.data_mut(|d| d.insert_temp(jump_id(), Jump::Kind(kind)));
    Outcome::Open(crate::Tab::Industry)
}
/// What stands in a province. The player's own buildings lead to their pages.
pub(in crate::grand) fn standing(ui: &mut Ui, world: &World, place: &str) -> Option<Outcome> {
    let e = &state(world)?.economy;
    let p = e.place(place)?;
    let own = p.land == world.player.0;
    let mut list: Vec<&EcoBuilding> = p
        .buildings
        .iter()
        .filter(|b| b.size >= 5 && b.info().category != "subsistence")
        .collect();
    list.sort_by_key(|b| (-b.staff, b.kind));
    if list.is_empty() {
        empty(
            ui,
            "factory",
            "People here live off small plots and odd jobs.",
        );
        return None;
    }
    let queue = e.lands.get(&p.land).map_or(&[][..], |l| &l.queue);
    let mut outcome = None;
    let columns = if ui.available_width() >= 420.0 { 3 } else { 2 };
    ui.spacing_mut().item_spacing.y = 3.0;
    grid(ui, &list, columns, |ui, b| {
        let k = b.info();
        let look = kind_look(usize::from(b.kind));
        let coming: i64 = queue
            .iter()
            .filter(|q| q.place == p.id && q.kind == b.kind && !q.renews)
            .map(|q| q.size)
            .sum();
        let (rect, response) = row(ui, 27.0, &k.name, false);
        let paint = ui.painter();
        glyph(
            paint,
            rect.left_center() + Vec2::new(14.0, 0.0),
            look.0,
            16.0,
            look.1,
        );
        let (text, color) = if coming > 0 {
            (format!("{} +{}", levels(b.size), levels(coming)), WARN)
        } else {
            (levels(b.size), PARCHMENT)
        };
        let drawn = line(
            paint,
            rect.right_center() - Vec2::new(8.0, 0.0),
            Align2::RIGHT_CENTER,
            &text,
            bold(14.0),
            color,
            90.0,
        );
        line(
            paint,
            rect.left_center() + Vec2::new(28.0, 0.0),
            Align2::LEFT_CENTER,
            &k.name,
            body(13.0),
            PARCHMENT,
            drawn.left() - rect.left() - 34.0,
        );
        let response = response.on_hover_ui(|ui| {
            ui.label(
                RichText::new(&k.name)
                    .font(display(16.0))
                    .color(BRASS_BRIGHT),
            );
            ui.label(format!(
                "{} people, {}% of posts",
                count_text(b.staff),
                b.staff * 100 / b.posts().max(1)
            ));
            if !k.public() {
                ui.label(format!("Profit {} a year", dollars(b.profit * ECO_WEEKS)));
            }
            for brake in e.brakes(p, b) {
                ui.label(RichText::new(brake_text(&brake)).color(WARN));
            }
        });
        if own && response.clicked() {
            outcome = Some(visit(ui, usize::from(b.kind)));
        }
    });
    outcome
}
/// The buildings that would earn most in a province of the player.
pub(in crate::grand) fn build_here(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    place: &str,
) -> Option<Outcome> {
    let e = &state(world)?.economy;
    let sites = e.best_sites(&world.player.0, Some(place));
    if sites.is_empty() {
        empty(ui, "hard_hat", "No business would earn money here today.");
        return None;
    }
    let mut outcome = None;
    for s in sites.iter().take(4) {
        let label = format!(
            "{}: {} a year",
            eco_table().kinds[s.kind].name,
            yearly(s.forecast.yearly_return())
        );
        outcome = order_button(
            ui,
            content,
            world,
            order(s.order()),
            &label,
            kind_look(s.kind).0,
        )
        .or(outcome);
    }
    note(
        ui,
        "Profit of one level against its cost. The Treasury pays for the building, its owners take the profit and hire people.",
    );
    outcome
}
/// Trouble that deserves a warning: what is missing, what loses money, what waits.
pub(in crate::grand) fn alerts(world: &World) -> Vec<(&'static str, Color32, String, String)> {
    let mut found = vec![];
    let Some(e) = state(world).map(|s| &s.economy) else {
        return found;
    };
    let me = world.player.0.as_str();
    let Some(l) = e.lands.get(me) else {
        return found;
    };
    let output = l.flows.gdp.max(1);
    // A dear good only matters where much of it is needed.
    let dearest = (0..ECO_GOODS)
        .map(|g| (e.mean_price(me, g), g))
        .filter(|(price, _)| *price >= 14_000)
        .map(|(price, g)| (e.good_report(me, g).used(), price, g))
        .filter(|(used, ..)| used * 500 > output)
        .max();
    if let Some((_, price, g)) = dearest {
        found.push((
            good_look(g).0,
            BAD,
            format!("{} is scarce", good_name(g)),
            format!(
                "It costs {}% of its usual price. Build more of it, or make it easier to import.",
                price_text(price)
            ),
        ));
    }
    let staff: i64 = l.staff_at_work(e);
    let losing = e
        .kind_reports(me)
        .into_iter()
        .filter(|r| {
            let k = &eco_table().kinds[r.kind];
            !k.public()
                && k.category != "subsistence"
                && r.staff * 100 > staff
                && r.profit < 0
                && r.cash < r.wages * 2
        })
        .max_by_key(|r| r.staff);
    if let Some(r) = losing {
        found.push((
            kind_look(r.kind).0,
            WARN,
            format!("{} lose money", eco_table().kinds[r.kind].name),
            format!(
                "Their cash is nearly gone and {} jobs are at stake.",
                count_text(r.staff)
            ),
        ));
    }
    found
}
/// The player's own building sites: name, province, thousandths done and weeks left.
pub(crate) struct Work {
    pub icon: &'static str,
    pub title: String,
    pub place: String,
    pub done: f32,
    pub days: Option<u32>,
}
pub(crate) fn ordered(world: &World) -> Vec<Work> {
    let Some(l) = state(world).and_then(|s| s.economy.lands.get(&world.player.0)) else {
        return vec![];
    };
    l.queue
        .iter()
        .filter(|q| q.ordered)
        .map(|q| Work {
            icon: kind_look(usize::from(q.kind)).0,
            title: eco_table().kinds[usize::from(q.kind)].name.clone(),
            place: q.place.clone(),
            done: q.done as f32 / q.points.max(1) as f32,
            days: days_to_go(q),
        })
        .collect()
}
/// Days until a site is ready at the pace of today.
pub(super) fn days_to_go(q: &EcoProject) -> Option<u32> {
    let pace = q.weekly();
    (pace > 0).then(|| (((q.points - q.done + pace - 1) / pace) * 7).clamp(7, 36_500) as u32)
}
/// People at work in the businesses and offices of a province, and thousandths of the
/// business of its country that is done there.
pub(in crate::grand) fn weight(world: &World, place: &str) -> (i64, i64) {
    let Some(e) = state(world).map(|s| &s.economy) else {
        return (0, 0);
    };
    let Some(p) = e.place(place) else {
        return (0, 0);
    };
    let sales = |p: &EcoPlace| p.buildings.iter().map(|b| b.sales).sum::<i64>();
    let staff = p.buildings.iter().filter(|b| !b.is_informal());
    let all: i64 = e.places_of(&p.land).map(sales).sum();
    (
        staff.map(|b| b.staff).sum(),
        eco_part(sales(p), 1000, all.max(1)),
    )
}
