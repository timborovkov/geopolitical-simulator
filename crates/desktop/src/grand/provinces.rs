//! The provinces ministry: one province in detail, foreign offers, building sites and
//! the table of your own provinces. Also colours the province map modes.
use super::industry::{good_color, good_icon, ring};
use super::lens::{Lens, QUIET, Shade};
use super::*;
use std::collections::BTreeMap;

#[cfg(test)]
mod tests;

const LIST: [(Sort, &str); 4] = [
    (Sort::Economy, "Economy"),
    (Sort::Roads, "Infrastructure"),
    (Sort::Mood, "Mood"),
    (Sort::Room, "Room"),
];
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Sort {
    #[default]
    Economy,
    Roads,
    Mood,
    Room,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProvinceLeaf {
    #[default]
    Works,
    Movements,
    Uprisings,
    /// Disasters, epidemics and climate.
    Shocks,
}
pub struct Provinces {
    /// Province shown in detail.
    pub selected: Option<String>,
    sort: Sort,
    work: ProvinceWork,
    /// The ministry of works, movements for self-rule, uprisings or disasters.
    pub leaf: ProvinceLeaf,
    /// Which city is marked or being renamed.
    pub naming: cities::Naming,
}
impl Default for Provinces {
    fn default() -> Self {
        Self {
            selected: None,
            sort: Sort::Economy,
            work: ProvinceWork::Rail,
            leaf: ProvinceLeaf::Works,
            naming: cities::Naming::default(),
        }
    }
}
pub(crate) fn work_icon(work: ProvinceWork) -> &'static str {
    match work {
        ProvinceWork::Rail => "train",
        ProvinceWork::Port => "anchor",
        ProvinceWork::Grid => "lightning",
    }
}
fn order(order: ProvinceOrder) -> StrategyAction {
    StrategyAction::Province(order)
}
fn mood_word(mood: i32) -> &'static str {
    match mood {
        ..=19 => "Rebellious",
        20..=34 => "Angry",
        35..=49 => "Restless",
        50..=69 => "Calm",
        _ => "Content",
    }
}
fn roads_word(value: i32) -> &'static str {
    match value {
        ..=19 => "Dirt tracks",
        20..=39 => "Poor",
        40..=59 => "Fair",
        60..=74 => "Good",
        _ => "Excellent",
    }
}
fn signed_lines(lines: &[(String, i32)]) -> Vec<(String, String, Color32)> {
    lines
        .iter()
        .map(|(label, v)| {
            let v = i64::from(*v);
            (label.clone(), theme::signed(v), sign_color(v))
        })
        .collect()
}
impl Provinces {
    pub fn show(&mut self, ui: &mut Ui, content: &Content, world: &World) -> Option<Outcome> {
        let state = state(world)?;
        if movements::asked_for(ui).is_some() {
            self.leaf = ProvinceLeaf::Movements;
        }
        let numbered = |label: &str, count: usize| {
            if count == 0 {
                label.to_string()
            } else {
                format!("{label} ({count})")
            }
        };
        tabs(
            ui,
            &mut self.leaf,
            &[
                (ProvinceLeaf::Works, "Provinces"),
                (
                    ProvinceLeaf::Movements,
                    &numbered("Self-rule", movements::count(world)),
                ),
                (
                    ProvinceLeaf::Uprisings,
                    &numbered("Uprisings", rebellion::count(world)),
                ),
                (ProvinceLeaf::Shocks, "Disasters"),
            ],
        );
        ui.add_space(4.0);
        let other = match self.leaf {
            ProvinceLeaf::Works => None,
            ProvinceLeaf::Movements => Some(movements::page(ui, content, world)),
            ProvinceLeaf::Uprisings => Some(rebellion::page(ui, content, world)),
            ProvinceLeaf::Shocks => Some(shocks::page(ui, content, world)),
        };
        if let Some(outcome) = other {
            if let Some(Outcome::SelectProvince(_)) = outcome {
                self.leaf = ProvinceLeaf::Works;
            }
            return outcome;
        }
        let mut outcome = offers(ui, content, world, state);
        if let Some(id) = self.selected.clone()
            && let (Some(p), Some(profile)) = (state.province(&id), province_profile(&id))
        {
            outcome = self
                .detail(ui, content, world, state, profile, p)
                .or(outcome);
        }
        outcome = sites(ui, content, world, state).or(outcome);
        self.list(ui, content, world, state).or(outcome)
    }
    fn detail(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
        profile: &ProvinceProfile,
        p: &Province,
    ) -> Option<Outcome> {
        let own = p.holder == world.player.0;
        let occupier = world.occupied_provinces().remove(&profile.id);
        plate(ui, content, world, profile, p, occupier.as_ref());
        ui.add_space(3.0);
        let s = &state.provinces;
        figures(
            ui,
            &[
                (
                    "users",
                    format!("{}.{}%", profile.people / 10, profile.people % 10),
                    "of the people".into(),
                    format!(
                        "{} of every 1,000 people in {} live here.",
                        profile.people,
                        name_of(content, &profile.country.0)
                    ),
                ),
                (
                    "coins",
                    format!("{}.{}%", profile.economy / 10, profile.economy % 10),
                    "of the economy".into(),
                    "Share of the national economy at the start of the century.".into(),
                ),
                (
                    "factory",
                    format!("{} / {}", s.planned(&profile.id), s.capacity(&profile.id)),
                    "industry, of room".into(),
                    "Levels standing or being built, and the most this province has room for. Roads, ports and above all the power grid make more room.".into(),
                ),
            ],
        );
        ui.add_space(3.0);
        let half = (ui.available_width() - 6.0) / 2.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.scope(|ui| {
                ui.set_width(half);
                theme::meter(
                    ui,
                    p.infrastructure as f32 / 100.0,
                    theme::ECONOMY,
                    &format!("Infrastructure {}: {}", p.infrastructure, roads_word(p.infrastructure)),
                )
                .on_hover_text("Roads, railways, ports, power and telephones. Every 4 points add 1% to what industry here makes.");
            });
            ui.scope(|ui| {
                ui.set_width(half);
                theme::meter(
                    ui,
                    p.mood as f32 / 100.0,
                    grade(p.mood, 35, 50),
                    &format!("Mood {}: {}", p.mood, mood_word(p.mood)),
                )
                .on_hover_ui(|ui| {
                    let parts = world.province_mood_parts(&profile.id, occupier.is_some());
                    let goal = parts.iter().map(|(_, v)| v).sum::<i32>().clamp(0, 100);
                    breakdown(ui, "Where the mood is heading", (goal.to_string(), grade(goal, 35, 50)), &signed_lines(&parts));
                    note(ui, "Below 40 industry here works less.");
                });
            });
        });
        population::province(ui, world, &profile.id);
        let mut outcome = cities::section(ui, content, world, &profile.id, &mut self.naming);
        theme::section(ui, "Known for");
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
            for g in &profile.specialities {
                chip(ui, good_icon(*g), g.info().industry, good_color(*g)).on_hover_text(format!(
                    "{} does well here: 8% more output, and first choice for new sites.",
                    g.info().industry
                ));
            }
            if profile.port {
                chip(ui, "anchor", "Coast", theme::INFO).on_hover_text("A port can be built here.");
            }
        });
        theme::section(ui, "Industry here");
        industry_grid(ui, state, profile, p);
        if let Some(h) = state.theatre.ground.get(&profile.id) {
            theme::section(ui, "Under occupation");
            theme::meter(
                ui,
                h.resistance as f32 / 100.0,
                grade(100 - h.resistance, 30, 55),
                &format!("Resistance {}%", h.resistance),
            )
            .on_hover_ui(|ui| theatre::resistance_tip(ui, content, world, &profile.id, h));
        }
        shocks::province(ui, world, &profile.id);
        outcome = theatre::objective(ui, content, world, &profile.id).or(outcome);
        outcome = rebellion::province(ui, content, world, &profile.id).or(outcome);
        movements::province(ui, content, world, &profile.id);
        if own {
            theme::section(ui, "Build here");
            outcome = build_here(ui, content, world, profile).or(outcome);
            theme::section(ui, "Roads, ports and power");
            outcome = improve(ui, content, world, state, profile, p).or(outcome);
        } else {
            let holder = name_of(content, &p.holder);
            theme::section(ui, "Build abroad");
            outcome = abroad(ui, content, world, &profile.id, &mut self.work).or(outcome);
            if p.holder != profile.id
                && order_response(
                    ui,
                    &format!("Diplomacy with {holder}"),
                    "handshake",
                    &Ok(Quote::default()),
                    Tone::Plain,
                )
                .clicked()
            {
                outcome = Some(Outcome::OpenDiplomacy(id(&p.holder)));
            }
        }
        if order_response(ui, "Show on map", "map", &Ok(Quote::default()), Tone::Plain).clicked() {
            outcome = Some(Outcome::FocusMap(profile.id.clone()));
        }
        outcome
    }
    fn list(
        &mut self,
        ui: &mut Ui,
        content: &Content,
        world: &World,
        state: &StrategyState,
    ) -> Option<Outcome> {
        theme::section(ui, "Your provinces");
        tabs(ui, &mut self.sort, &LIST);
        let s = &state.provinces;
        let mut rows: Vec<(&str, &Province, Option<&ProvinceProfile>)> = state
            .provinces_of(&world.player.0)
            .map(|(id, p)| (id, p, province_profile(id)))
            .collect();
        rows.sort_by_key(|(id, p, profile)| match self.sort {
            Sort::Economy => -profile.map_or(0, |x| x.economy),
            Sort::Roads => p.infrastructure,
            Sort::Mood => p.mood,
            Sort::Room => -s.room(id),
        });
        let mut outcome = None;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for (id, p, profile) in rows {
                let chosen = self.selected.as_deref() == Some(id);
                let name = world.province_name(content, id);
                if province_row(ui, s, id, &name, p, profile, chosen).clicked() {
                    outcome = Some(if profile.is_some() {
                        Outcome::SelectProvince(id.to_string())
                    } else {
                        Outcome::SelectMinor(id.to_string())
                    });
                }
            }
        });
        outcome
    }
}
fn plate(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    profile: &ProvinceProfile,
    p: &Province,
    occupier: Option<&CountryId>,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 72.0), Sense::hover());
    let painter = ui.painter();
    theme::plate(painter, rect);
    let flag = Rect::from_min_size(rect.min + Vec2::new(12.0, 13.0), Vec2::new(61.0, 46.0));
    paint_flag(ui.ctx(), painter, flag, &p.holder);
    let left = flag.right() + 14.0;
    let room = rect.right() - left - 12.0;
    line(
        painter,
        Pos2::new(left, rect.top() + 39.0),
        Align2::LEFT_BOTTOM,
        &profile.name,
        shrink(painter, &profile.name, 25.0, room),
        PARCHMENT,
        room,
    );
    let country = name_of(content, &p.holder);
    let (text, color) = if let Some(by) = occupier {
        (format!("Occupied by {}", name_of(content, &by.0)), BAD)
    } else if p.holder == profile.id {
        (
            "Broke away and governs itself".to_string(),
            rebellion::REBEL,
        )
    } else if p.holder != profile.country.0 {
        (format!("Ruled by {country} since it changed hands"), WARN)
    } else if p.holder == world.player.0 {
        ("Your province".to_string(), BRASS_BRIGHT)
    } else {
        (format!("Province of {country}"), MUTED)
    };
    line(
        painter,
        Pos2::new(left, rect.top() + 42.0),
        Align2::LEFT_TOP,
        &with_articles(&text),
        bold(13.5),
        color,
        room,
    );
}
/// Three numbers side by side, each with its icon and an explanation.
fn figures(ui: &mut Ui, items: &[(&str, String, String, String)]) {
    ui.columns(items.len(), |cells| {
        for ((name, value, caption, about), ui) in items.iter().zip(cells) {
            let (rect, response) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 44.0), Sense::hover());
            let p = ui.painter();
            material::well(p, rect);
            glyph(
                p,
                rect.left_center() + Vec2::new(16.0, 0.0),
                name,
                18.0,
                theme::ECONOMY,
            );
            let left = rect.left() + 32.0;
            let width = rect.width() - 36.0;
            line(
                p,
                Pos2::new(left, rect.top() + 14.0),
                Align2::LEFT_CENTER,
                value,
                bold(15.5),
                PARCHMENT,
                width,
            );
            line(
                p,
                Pos2::new(left, rect.top() + 32.0),
                Align2::LEFT_CENTER,
                caption,
                body(12.0),
                MUTED,
                width,
            );
            response.on_hover_text(about);
        }
    });
}
fn industry_grid(ui: &mut Ui, state: &StrategyState, profile: &ProvinceProfile, p: &Province) {
    let building = |g: Good| {
        state
            .provinces
            .sites
            .values()
            .filter(|s| s.province == profile.id && s.good == g)
            .count()
    };
    let mut rows: Vec<(Good, i32, usize)> = Good::ALL
        .iter()
        .map(|g| (*g, p.levels[g.index()], building(*g)))
        .filter(|(_, v, b)| *v > 0 || *b > 0)
        .collect();
    rows.sort_by_key(|(g, v, _)| (-v, g.index()));
    if rows.is_empty() {
        empty(ui, "factory", "No large industry yet.");
        return;
    }
    let columns = if ui.available_width() >= 420.0 { 3 } else { 2 };
    ui.spacing_mut().item_spacing.y = 3.0;
    grid(ui, &rows, columns, |ui, (g, level, coming)| {
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 27.0), Sense::hover());
        let paint = ui.painter();
        paint.rect_filled(rect, 0.0, ROW);
        glyph(
            paint,
            rect.left_center() + Vec2::new(14.0, 0.0),
            good_icon(*g),
            16.0,
            good_color(*g),
        );
        let text = if *coming > 0 {
            format!("{level} +{coming}")
        } else {
            level.to_string()
        };
        let drawn = paint.text(
            rect.right_center() - Vec2::new(8.0, 0.0),
            Align2::RIGHT_CENTER,
            text,
            bold(14.0),
            if *coming > 0 { WARN } else { PARCHMENT },
        );
        line(
            paint,
            rect.left_center() + Vec2::new(28.0, 0.0),
            Align2::LEFT_CENTER,
            g.info().industry,
            body(13.0),
            PARCHMENT,
            drawn.left() - rect.left() - 34.0,
        );
        response.on_hover_ui(|ui| {
            let lines = state.provinces.site_reasons(&profile.id, *g);
            let total: i32 = lines.iter().map(|(_, v)| v).sum();
            breakdown(
                ui,
                &format!("{} in {}", g.info().industry, profile.name),
                (theme::signed(total.into()), sign_color(total.into())),
                &signed_lines(&lines),
            );
        });
    });
}
/// The industries that pay best, ranked for this place.
fn build_here(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    profile: &ProvinceProfile,
) -> Option<Outcome> {
    let s = &state(world)?.provinces;
    if s.room(&profile.id) <= 0 {
        empty(
            ui,
            "lock",
            "No room left. Better roads or a stronger grid make more.",
        );
        return None;
    }
    let mut ideas: Vec<(i64, Good, i64)> = world
        .best_investments(content, &world.player)
        .into_iter()
        .filter_map(|(g, i)| {
            let fit: i32 = s.site_reasons(&profile.id, g).iter().map(|(_, v)| v).sum();
            (fit > -20).then_some((i.payback? - i64::from(fit) * 4, g, i.payback?))
        })
        .collect();
    ideas.sort();
    if ideas.is_empty() {
        empty(ui, "hard_hat", "Nothing would pay for itself here today.");
        return None;
    }
    let mut outcome = None;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        for (_, good, payback) in ideas.iter().take(4) {
            let label = format!(
                "{} · {}.{} years",
                good.info().industry,
                payback / 10,
                payback % 10
            );
            let action = order(ProvinceOrder::Build {
                province: profile.id.clone(),
                good: *good,
            });
            outcome = order_button(ui, content, world, action, &label, good_icon(*good))
                .or(outcome.take());
        }
    });
    note(
        ui,
        "Years until the Treasury has its money back, best for this province first.",
    );
    outcome
}
fn improve(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    state: &StrategyState,
    profile: &ProvinceProfile,
    p: &Province,
) -> Option<Outcome> {
    let mut outcome = None;
    if let Some(w) = state
        .provinces
        .projects
        .iter()
        .find(|w| w.province == profile.id)
    {
        outcome = site(ui, content, world, w, false);
    }
    for work in ProvinceWork::ALL {
        if *work == ProvinceWork::Port && !profile.port {
            continue;
        }
        let stage = p.stages[*work as usize];
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
        let paint = ui.painter();
        line(
            paint,
            rect.left_center() + Vec2::new(2.0, 1.0),
            Align2::LEFT_CENTER,
            work.about(),
            body(13.0),
            MUTED,
            rect.width() - 60.0,
        );
        for i in 0..PROVINCE_STAGES {
            let at = Rect::from_center_size(
                rect.right_center()
                    - Vec2::new(9.0 + 16.0 * (PROVINCE_STAGES - 1 - i) as f32, -1.0),
                Vec2::new(13.0, 8.0),
            );
            paint.rect_filled(at, 0.0, if i < stage { BRASS } else { INK });
            paint.rect_stroke(at, 0.0, Stroke::new(1.0_f32, LINE), StrokeKind::Inside);
        }
        response.on_hover_text(format!(
            "{}: {stage} of {PROVINCE_STAGES} stages built.",
            work.label()
        ));
        let action = order(ProvinceOrder::Improve {
            province: profile.id.clone(),
            work: *work,
        });
        outcome =
            order_button(ui, content, world, action, work.label(), work_icon(*work)).or(outcome);
    }
    outcome
}
/// Offer to build in somebody else's land. Used for provinces and smaller states.
pub(super) fn abroad(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    province: &str,
    work: &mut ProvinceWork,
) -> Option<Outcome> {
    let state = state(world)?;
    if let Some(w) = state
        .provinces
        .projects
        .iter()
        .find(|w| w.province == province)
    {
        return site(ui, content, world, w, false);
    }
    let coast = province_has_coast(province);
    if !coast && *work == ProvinceWork::Port {
        *work = ProvinceWork::Rail;
    }
    let options: Vec<(ProvinceWork, &str)> = ProvinceWork::ALL
        .iter()
        .filter(|w| coast || **w != ProvinceWork::Port)
        .map(|w| (*w, w.label()))
        .collect();
    tabs(ui, work, &options);
    let mut outcome = None;
    for terms in ProvinceTerms::ALL {
        let icon = match terms {
            ProvinceTerms::Grant => "heart",
            ProvinceTerms::Loan => "bank",
            ProvinceTerms::Concession => "key",
        };
        let action = order(ProvinceOrder::Offer {
            province: province.into(),
            work: *work,
            terms: *terms,
        });
        note(ui, terms.about());
        outcome = order_button(
            ui,
            content,
            world,
            action,
            &format!("Offer as a {}", terms.label().to_lowercase()),
            icon,
        )
        .or(outcome);
    }
    outcome
}
/// One building site, with whatever went wrong and the ways out.
fn site(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    w: &ProvinceProject,
    named: bool,
) -> Option<Outcome> {
    let mine = w.payer == world.player;
    let mut outcome = None;
    theme::card(ui, |ui| {
        let title = if named {
            format!(
                "{}, {}",
                w.work.label(),
                world.province_name(content, &w.province)
            )
        } else {
            w.work.label().to_string()
        };
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 38.0), Sense::click());
        let p = ui.painter();
        let center = rect.left_center() + Vec2::new(18.0, 0.0);
        let share = w.done as f32 / w.days.max(1) as f32;
        let color = if w.trouble.is_some() {
            WARN
        } else {
            theme::ECONOMY
        };
        ring(p, center, 16.0, 3.0, share, color);
        glyph(p, center, work_icon(w.work), 16.0, color);
        let left = rect.left() + 44.0;
        line(
            p,
            Pos2::new(left, rect.top() + 10.0),
            Align2::LEFT_CENTER,
            &title,
            bold(14.5),
            PARCHMENT,
            rect.right() - left,
        );
        let who = if mine {
            String::new()
        } else {
            format!(", paid by {}", name_of(content, &w.payer.0))
        };
        line(
            p,
            Pos2::new(left, rect.top() + 28.0),
            Align2::LEFT_CENTER,
            &match w.trouble {
                Some(_) => format!("Work has stopped at {}%{who}", w.percent()),
                None => format!(
                    "{}% built, {} left{who}",
                    w.percent(),
                    span(w.days - w.done)
                ),
            },
            body(13.0),
            if w.trouble.is_some() { WARN } else { MUTED },
            rect.right() - left,
        );
        let response = response.on_hover_text(format!(
            "+{} infrastructure when it opens. {} spent.",
            w.gain(),
            money(w.paid)
        ));
        if named && response.clicked() {
            outcome = Some(if province_profile(&w.province).is_some() {
                Outcome::SelectProvince(w.province.clone())
            } else {
                Outcome::SelectMinor(w.province.clone())
            });
        }
        if let Some((kind, since)) = w.trouble {
            ui.label(RichText::new(kind.label()).font(display(16.0)).color(WARN));
            note(ui, kind.text());
            if mine {
                for answer in ProvinceAnswer::ALL {
                    let icon = match answer {
                        ProvinceAnswer::Pay => "coins",
                        ProvinceAnswer::Wait => "clock",
                        ProvinceAnswer::Cut => "minus",
                    };
                    let action = order(ProvinceOrder::Settle {
                        project: w.id,
                        answer: *answer,
                    });
                    outcome = order_button(ui, content, world, action, answer.label(), icon)
                        .or(outcome.take());
                }
                let left = days_left(world, CampaignDay::new(since.units() + SETBACK_DAYS));
                note(
                    ui,
                    format!("Without an answer they take the time, in {}.", span(left)),
                );
            }
        } else if mine && !named {
            outcome = confirm_order_button(
                ui,
                content,
                world,
                order(ProvinceOrder::Abandon { project: w.id }),
                "Abandon the work",
                "close",
                "Leave it half built?",
            )
            .or(outcome.take());
        }
    });
    outcome
}
/// Work under way anywhere that concerns the player.
fn sites(ui: &mut Ui, content: &Content, world: &World, state: &StrategyState) -> Option<Outcome> {
    let me = &world.player;
    let s = &state.provinces;
    let mut outcome = None;
    let running: Vec<&ProvinceProject> = s
        .projects
        .iter()
        .filter(|w| &w.payer == me || state.province_holder(&w.province) == Some(me.0.as_str()))
        .collect();
    if !running.is_empty() {
        theme::section(ui, "Under construction");
        for w in running {
            outcome = site(ui, content, world, w, true).or(outcome);
        }
    }
    let contracts: Vec<&ProvinceLease> = s
        .leases
        .iter()
        .filter(|l| &l.investor == me || l.host == me.0)
        .collect();
    if !contracts.is_empty() {
        theme::section(ui, "Contracts");
        for l in contracts {
            let ours = &l.investor == me;
            let (rect, response) = row(ui, 30.0, l.work.label(), false);
            let p = ui.painter();
            let other = if ours { &l.host } else { &l.investor.0 };
            paint_flag(
                ui.ctx(),
                p,
                Rect::from_center_size(
                    rect.left_center() + Vec2::new(18.0, 0.0),
                    Vec2::new(24.0, 18.0),
                ),
                other,
            );
            let waiting = l.starts > world.day;
            let value = if waiting {
                format!("from {}", short_date(l.starts))
            } else {
                format!(
                    "{} a year",
                    signed_money(if ours { l.yearly } else { -l.yearly })
                )
            };
            let drawn = p.text(
                rect.right_center() - Vec2::new(8.0, 0.0),
                Align2::RIGHT_CENTER,
                value,
                bold(13.0),
                if waiting {
                    MUTED
                } else if ours {
                    GOOD
                } else {
                    BAD
                },
            );
            line(
                p,
                rect.left_center() + Vec2::new(36.0, 0.0),
                Align2::LEFT_CENTER,
                &format!(
                    "{}, {}",
                    l.work.label(),
                    world.province_name(content, &l.province)
                ),
                bold(13.5),
                PARCHMENT,
                drawn.left() - rect.left() - 44.0,
            );
            if response
                .on_hover_text(format!(
                    "{}. {} a year until {}.",
                    l.terms.label(),
                    money(l.yearly),
                    theme::long_date(l.until)
                ))
                .clicked()
            {
                outcome = Some(Outcome::FocusMap(l.province.clone()));
            }
        }
    }
    outcome
}
fn offers(ui: &mut Ui, content: &Content, world: &World, state: &StrategyState) -> Option<Outcome> {
    let mut outcome = None;
    for o in &state.provinces.offers {
        theme::card(ui, |ui| {
            ui.horizontal(|ui| {
                theme::flag(ui, &o.from.0, 22.0);
                ui.label(
                    RichText::new(with_articles(&format!(
                        "{} offers to build in {}",
                        name_of(content, &o.from.0),
                        world.province_name(content, &o.province)
                    )))
                    .font(display(16.0))
                    .color(BRASS_BRIGHT),
                );
            });
            note(
                ui,
                format!(
                    "{}, as a {}. The offer stands for {}.",
                    o.work.label(),
                    o.terms.label().to_lowercase(),
                    span(days_left(world, o.expires))
                ),
            );
            for text in world.province_host_lines(content, o) {
                note(ui, format!("· {text}"));
            }
            ui.columns(2, |cells| {
                for (accept, label, icon, ui) in
                    [(true, "Accept", "check"), (false, "Decline", "close")]
                        .into_iter()
                        .zip(cells)
                        .map(|((a, l, i), ui)| (a, l, i, ui))
                {
                    let action = order(ProvinceOrder::Answer {
                        offer: o.id,
                        accept,
                    });
                    outcome =
                        order_button(ui, content, world, action, label, icon).or(outcome.take());
                }
            });
        });
    }
    outcome
}
fn province_row(
    ui: &mut Ui,
    s: &ProvinceState,
    id: &str,
    name: &str,
    p: &Province,
    profile: Option<&ProvinceProfile>,
    chosen: bool,
) -> Response {
    let (rect, response) = row(ui, 34.0, name, chosen);
    let paint = ui.painter();
    let y = rect.center().y;
    let right = rect.right() - 8.0;
    let trouble = s.projects.iter().find(|w| w.province == id);
    line(
        paint,
        Pos2::new(rect.left() + 9.0, rect.top() + 11.0),
        Align2::LEFT_CENTER,
        name,
        bold(14.0),
        PARCHMENT,
        rect.width() - 190.0,
    );
    let under = match (trouble, profile) {
        (Some(w), _) if w.trouble.is_some() => (format!("{} has stopped", w.work.label()), WARN),
        (Some(w), _) => (
            format!("{} {}%", w.work.label(), w.percent()),
            theme::ECONOMY,
        ),
        (None, Some(x)) => (
            format!("{}.{}% of the economy", x.economy / 10, x.economy % 10),
            MUTED,
        ),
        (None, None) => ("Held territory".into(), MUTED),
    };
    line(
        paint,
        Pos2::new(rect.left() + 9.0, rect.top() + 25.0),
        Align2::LEFT_CENTER,
        &under.0,
        body(12.0),
        under.1,
        rect.width() - 190.0,
    );
    for (slot, name, value, color) in [
        (
            2.0,
            "path",
            p.infrastructure.to_string(),
            grade(p.infrastructure, 35, 55),
        ),
        (1.0, "smiley", p.mood.to_string(), grade(p.mood, 35, 50)),
        (0.0, "factory", p.industry().to_string(), PARCHMENT),
    ] {
        let x = right - slot * 58.0;
        paint.text(
            Pos2::new(x, y),
            Align2::RIGHT_CENTER,
            value,
            bold(14.0),
            color,
        );
        glyph(paint, Pos2::new(x - 31.0, y), name, 14.0, FAINT);
    }
    response.on_hover_text(format!(
        "{name}. Infrastructure {}, mood {}, industry {} with room for {} more.",
        p.infrastructure,
        p.mood,
        p.industry(),
        s.room(id).max(0)
    ))
}

// ---- Where to build, for the industry panel ---------------------------------------

/// Where planners would put the next level of an industry.
pub(super) fn first_site(content: &Content, world: &World, good: Good) -> Option<String> {
    let choices = world.province_choices(&world.player, good);
    Some(world.province_name(content, &choices.first()?.province))
}
/// Where a project of the construction queue is being built.
pub(super) fn works_site(content: &Content, world: &World, works: u64) -> Option<String> {
    let site = state(world)?.provinces.sites.get(&works)?;
    Some(world.province_name(content, &site.province))
}
/// The best sites for one industry, each a one-click order.
pub(super) fn site_choice(
    ui: &mut Ui,
    content: &Content,
    world: &World,
    good: Good,
) -> Option<Outcome> {
    let mut outcome = None;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        for c in world.province_choices(&world.player, good).iter().take(4) {
            let action = order(ProvinceOrder::Build {
                province: c.province.clone(),
                good,
            });
            let label = world.province_name(content, &c.province);
            outcome =
                order_button(ui, content, world, action, &label, "map_pin").or(outcome.take());
        }
    });
    outcome
}

// ---- Alerts ------------------------------------------------------------------

pub(super) fn alerts(content: &Content, world: &World) -> Vec<alerts::Alert> {
    let Some(state) = state(world) else {
        return vec![];
    };
    let mut out = vec![];
    for w in &state.provinces.projects {
        if let Some((kind, _)) = w.trouble.filter(|_| w.payer == world.player) {
            out.push(alerts::Alert {
                icon: "barricade",
                color: WARN,
                title: "Building work has stopped".into(),
                text: format!(
                    "{} in {}: {}. Choose how to go on.",
                    w.work.label(),
                    world.province_name(content, &w.province),
                    kind.label().to_lowercase()
                ),
                target: alerts::AlertTarget::Province(Some(w.province.clone())),
            });
        }
    }
    if let Some(o) = state.provinces.offers.first() {
        out.push(alerts::Alert {
            icon: "envelope",
            color: BRASS_BRIGHT,
            title: "A foreign offer to build".into(),
            text: format!(
                "{} would build in {}. {} left to answer.",
                name_of(content, &o.from.0),
                world.province_name(content, &o.province),
                span(days_left(world, o.expires))
            ),
            target: alerts::AlertTarget::Province(None),
        });
    }
    out
}

// ---- Map modes ---------------------------------------------------------------

fn ramp(stops: &[Color32], t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0) * (stops.len() - 1) as f32;
    let i = (t as usize).min(stops.len() - 2);
    stops[i].lerp_to_gamma(stops[i + 1], t - i as f32)
}
fn roads_color(value: i32) -> Color32 {
    const STOPS: [Color32; 4] = [
        Color32::from_rgb(120, 48, 44),
        Color32::from_rgb(196, 138, 62),
        Color32::from_rgb(150, 168, 92),
        Color32::from_rgb(58, 150, 134),
    ];
    ramp(&STOPS, (value - 10) as f32 / 75.0)
}
fn mood_color(value: i32) -> Color32 {
    const STOPS: [Color32; 3] = [
        Color32::from_rgb(178, 44, 40),
        Color32::from_rgb(200, 158, 76),
        Color32::from_rgb(78, 146, 96),
    ];
    ramp(&STOPS, (value - 15) as f32 / 60.0)
}
fn works_color(levels: i32) -> Color32 {
    const STOPS: [Color32; 4] = [
        Color32::from_rgb(50, 60, 86),
        Color32::from_rgb(112, 78, 104),
        Color32::from_rgb(208, 104, 70),
        Color32::from_rgb(252, 206, 112),
    ];
    ramp(&STOPS, (levels as f32 / 24.0).sqrt())
}
impl Lens {
    /// Modes that colour every province by itself.
    pub fn provincial(self) -> bool {
        matches!(
            self,
            Self::Roads
                | Self::Factories
                | Self::Mood
                | Self::Uprisings
                | Self::Movements
                | Self::Hazards
                | Self::Outbreak
        )
    }
}
fn tone(lens: Lens, value: i32) -> Color32 {
    match lens {
        Lens::Roads => roads_color(value),
        Lens::Mood => mood_color(value),
        _ => works_color(value),
    }
}
fn measure(lens: Lens, p: &Province) -> i32 {
    match lens {
        Lens::Roads => p.infrastructure,
        Lens::Mood => p.mood,
        _ => p.industry(),
    }
}
/// A power as a whole: its provinces weighted by their people.
fn average(state: &StrategyState, lens: Lens, code: &str) -> Option<i32> {
    let (mut sum, mut people) = (0, 0);
    for (key, p) in state.provinces_of(code) {
        if let Some(profile) = province_profile(key) {
            sum += measure(lens, p) * profile.people;
            people += profile.people;
        }
    }
    (people > 0).then(|| sum / people)
}
/// Colours of the provinces of the powers in one mode.
pub fn fills(lens: Lens, world: &World) -> BTreeMap<&'static str, Color32> {
    if lens == Lens::Uprisings {
        return rebellion::fills(world);
    }
    if matches!(lens, Lens::Hazards | Lens::Outbreak) {
        return shocks::fills(lens, world);
    }
    if lens == Lens::Movements {
        return movements::fills(world);
    }
    let Some(state) = state(world) else {
        return BTreeMap::new();
    };
    province_profiles()
        .iter()
        .filter_map(|profile| {
            let p = state.province(&profile.id)?;
            Some((profile.id.as_str(), tone(lens, measure(lens, p))))
        })
        .collect()
}
/// Smaller states are one province; powers are painted province by province on top.
pub(super) fn shade(lens: Lens, world: &World, code: &str) -> Option<Shade> {
    let state = state(world)?;
    if state.nations.contains_key(&id(code)) {
        return average(state, lens, code).map(|v| Shade::plain(tone(lens, v)));
    }
    let p = state.province(code)?;
    Some(Shade::plain(match lens {
        Lens::Roads => roads_color(p.infrastructure),
        Lens::Mood => mood_color(p.mood),
        _ => QUIET,
    }))
}
pub(super) fn legend(lens: Lens) -> Vec<(Color32, String)> {
    match lens {
        Lens::Roads => [85, 65, 45, 25, 10]
            .map(|v| (roads_color(v), format!("{} ({v})", roads_word(v))))
            .to_vec(),
        Lens::Mood => [75, 55, 40, 25, 15]
            .map(|v| (mood_color(v), format!("{} ({v})", mood_word(v))))
            .to_vec(),
        _ => {
            let mut out = [24, 14, 7, 3, 0]
                .map(|v| (works_color(v), format!("{v} levels")))
                .to_vec();
            out.push((QUIET, "Smaller states: not counted".into()));
            out
        }
    }
}
pub(super) fn hint(lens: Lens, world: &World, code: &str) -> Option<String> {
    let state = state(world)?;
    let own = state.nations.contains_key(&id(code));
    let value = if own {
        average(state, lens, code)?
    } else {
        measure(lens, state.province(code)?)
    };
    let word = if own { " on average" } else { "" };
    Some(match lens {
        Lens::Roads => format!("Infrastructure {value}{word}: {}", roads_word(value)),
        Lens::Mood => format!("Mood {value}{word}: {}", mood_word(value)),
        _ if own => format!("{value} levels in a typical province"),
        _ => return None,
    })
}
/// The lines a map tooltip adds for a province: icon, words, colour.
pub fn map_notes(
    content: &Content,
    world: &World,
    id: &str,
) -> Vec<(&'static str, String, Color32)> {
    let Some(state) = state(world) else {
        return vec![];
    };
    let (Some(p), Some(profile)) = (state.province(id), province_profile(id)) else {
        return vec![];
    };
    let s = &state.provinces;
    let mut out = vec![
        (
            "path",
            format!(
                "Infrastructure {}: {}",
                p.infrastructure,
                roads_word(p.infrastructure)
            ),
            PARCHMENT,
        ),
        (
            "factory",
            format!(
                "Industry {}, room for {} more",
                p.industry(),
                s.room(id).max(0)
            ),
            PARCHMENT,
        ),
        (
            "smiley",
            format!("Mood {}: {}", p.mood, mood_word(p.mood)),
            grade(p.mood, 35, 50),
        ),
    ];
    let known: Vec<_> = profile.specialities.iter().map(|g| g.lower()).collect();
    out.push(("star", format!("Known for {}", known.join(", ")), MUTED));
    if let Some(w) = s.projects.iter().find(|w| w.province == id) {
        out.push((
            work_icon(w.work),
            format!("{}: {}% built", w.work.label(), w.percent()),
            theme::ECONOMY,
        ));
    }
    for (front, axis) in &state.theatre.axes {
        for side in [0, 1] {
            if axis.target[side].as_deref() == Some(id)
                && axis.ground[side] > 0
                && let Some(f) = state.theatre.front(*front)
            {
                out.push((
                    "caret_double_right",
                    format!(
                        "{}% taken by {}",
                        axis.ground[side] / 10,
                        name_of(content, &f.sides[side].0)
                    ),
                    BAD,
                ));
            }
        }
    }
    if let Some(h) = state.theatre.ground.get(id) {
        out.push((
            "fist",
            format!("Resistance {}%", h.resistance),
            grade(100 - h.resistance, 30, 55),
        ));
    }
    out.extend(rebellion::map_notes(content, world, id));
    out.extend(shocks::map_notes(world, id));
    out.extend(movements::map_notes(world, id));
    if p.holder != profile.country.0 && p.holder != id {
        out.push((
            "flag",
            format!("Ruled by {}", name_of(content, &p.holder)),
            WARN,
        ));
    }
    out
}
