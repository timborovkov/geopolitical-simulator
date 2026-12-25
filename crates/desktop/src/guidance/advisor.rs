//! "What now?": the few most useful next steps, with reasons, from the real state.
use super::*;
use std::hash::{DefaultHasher, Hash, Hasher};
use theme::{BAD, GOOD, WARN};

#[derive(Clone, Debug, PartialEq)]
pub struct Advice {
    pub icon: &'static str,
    pub color: Color32,
    pub title: String,
    pub why: String,
    pub go: Go,
    /// Higher comes first. Below [`OPTIONAL`] it is a chance, not a duty.
    weight: i32,
}
const OPTIONAL: i32 = 50;
/// Chances fill the list up to three; duties up to five.
const DUTIES: usize = 5;
const CHANCES: usize = 3;

/// "3 months", "20 days".
fn time(days: u32) -> String {
    match days {
        1 => "1 day".into(),
        0..60 => format!("{days} days"),
        _ => format!("{} months", days / 30),
    }
}
fn has_work(world: &World, policy: &str) -> bool {
    let projects = &world.player_country().projects;
    projects.iter().any(|p| p.policy.as_str() == policy)
}
pub fn advice(content: &Content, world: &World) -> Vec<Advice> {
    let mut found: Vec<Advice> = vec![];
    let Some(state) = &world.strategy else {
        return found;
    };
    let me = &world.player;
    let c = world.player_country();
    let Some(nation) = state.nations.get(me) else {
        return found;
    };
    let mut add = |weight, icon, color, title: String, why: String, go| {
        found.push(Advice {
            icon,
            color,
            title,
            why,
            go,
            weight,
        });
    };
    let started = !explain::first_month(content, world) || c.report.food_coverage > 0;

    // A war comes before everything else.
    let at_war = state.wars_of(me).next().is_some();
    for war in state.wars_of(me) {
        let foe = if war.side(me) == Some(true) {
            &war.defender
        } else {
            &war.attacker
        };
        add(
            110,
            "sword",
            BAD,
            sim_core::with_articles(&format!(
                "Lead the war against {}",
                grand::name_of(content, &foe.0)
            )),
            sim_core::with_articles(&format!(
                "{} Look at the fronts and at the chances of peace.",
                world.war_standing(content, war, me)
            )),
            Go::Alert(AlertTarget::Military),
        );
    }
    let uprising = foremost(world);
    if let Some(r) = uprising {
        add(
            105,
            "fire",
            BAD,
            "Face the rebels".into(),
            sim_core::with_articles(&world.rising_briefing(content, r)),
            Go::Alert(AlertTarget::Uprisings),
        );
    }

    let waiting = state.decisions.len() + state.proposals.len() + state.statecraft.offers.len();
    if waiting > 0 {
        add(
            95,
            "envelope",
            BRASS_BRIGHT,
            if waiting == 1 {
                "Answer the letter on your desk".into()
            } else {
                format!("Answer {waiting} letters on your desk")
            },
            "Offers lapse if you leave them, and people remember.".into(),
            Go::Alert(AlertTarget::Decisions),
        );
    }

    // Money.
    let cash = c.available_cash().0;
    let flow = world.average_daily_balance(content);
    if c.arrears.0 > 0 {
        add(
            100,
            "coins",
            BAD,
            "Pay the unpaid bills".into(),
            format!(
                "The state owes {}. It costs you 20 points of approval until it is paid.",
                theme::money(c.arrears.0)
            ),
            Go::Open(Tab::Treasury),
        );
    } else if flow < 0 && !explain::first_month(content, world) && cash / -flow < 240 {
        let days = (cash / -flow).max(0) as u32;
        add(
            if days < 90 { 92 } else { 70 },
            "coins",
            if days < 90 { BAD } else { WARN },
            "Balance the budget".into(),
            format!(
                "You lose {} a day. Free cash lasts about {}.",
                theme::money(-flow),
                time(days)
            ),
            Go::Open(Tab::Treasury),
        );
    }

    // Food and energy: what is delivered, or on the first day what is made at home.
    for (policy, icon, name, met, own) in [
        (
            "agriculture",
            "grains",
            "food",
            c.report.food_coverage,
            c.food_capacity,
        ),
        (
            "energy",
            "lightning",
            "energy",
            c.report.energy_coverage,
            c.energy_capacity,
        ),
    ] {
        let short = if started { met < 92 } else { own < 85 };
        if !short || content.policy(&policy.into()).is_none() {
            continue;
        }
        let why = if started {
            format!("Only {met}% of needs are met, and approval suffers.")
        } else {
            format!("Only {own}% is made at home. Imports cannot fill a large gap.")
        };
        if has_work(world, policy) {
            continue;
        }
        add(
            if started && met < 80 { 90 } else { 78 },
            icon,
            if started && met < 80 { BAD } else { WARN },
            format!("Start an {name} programme").replace("an food", "a food"),
            why,
            Go::Programme(policy),
        );
    }

    // Holding on to power.
    if let Some(polity) = world.politics_of(me) {
        if polity.stage > sim_core::UnrestStage::Calm {
            add(
                88,
                "fire",
                if polity.stage > sim_core::UnrestStage::Protests {
                    BAD
                } else {
                    WARN
                },
                "Calm the streets".into(),
                format!(
                    "{} have begun. See what the crowds want before it spreads.",
                    match polity.stage {
                        sim_core::UnrestStage::Protests => "Protests",
                        sim_core::UnrestStage::Strikes => "Strikes",
                        _ => "Riots",
                    }
                ),
                Go::Alert(AlertTarget::Politics),
            );
        }
        if polity.regime.competitive() {
            let next = suggest::next_vote(polity);
            if let Some(day) = next
                && c.approval < 50
                && (1..240).contains(&day.units().saturating_sub(world.day.units()))
            {
                add(
                    80,
                    "check",
                    WARN,
                    "Prepare for the election".into(),
                    format!(
                        "The vote is in {} and only {}% approve of you.",
                        time(day.units() - world.day.units()),
                        c.approval
                    ),
                    Go::Open(Tab::Factions),
                );
            }
        } else if polity.loyalty < 45 {
            add(
                85,
                "key",
                if polity.loyalty < 35 { BAD } else { WARN },
                "Win back your inner circle".into(),
                format!(
                    "Loyalty is {} of 100. Below 35, officers begin to plot.",
                    polity.loyalty
                ),
                Go::Open(Tab::Factions),
            );
        }
    }
    if started
        && let Some(outlook) = world.approval_outlook(content, me)
        && outlook.heading < 48
        && let Some((part, policy, _)) = explain::weakest(&outlook)
        && !has_work(world, policy)
        && content.policy(&policy.into()).is_some()
        && !matches!(policy, "agriculture" | "energy")
    {
        add(
            72,
            "smiley",
            WARN,
            "Raise public approval".into(),
            format!(
                "It is heading for {}%. The weakest point: {}.",
                outlook.heading,
                part.to_lowercase()
            ),
            Go::Programme(policy),
        );
    }

    // Standing work of a government.
    if nation.agenda.is_none()
        && let Some(focus) = suggest::focus(content, world)
    {
        add(
            76,
            "target",
            BRASS_BRIGHT,
            format!("Begin a focus: {}", focus.name),
            format!(
                "Nothing in your national plan is under way. This takes {}.",
                time(focus.days)
            ),
            Go::Focus(focus.id),
        );
    }
    let idle = world.envoy_slots(content, me) - nation.envoys.len() as i32;
    if idle > 0 {
        let posting = suggest::posting(content, world);
        let (title, why, go) = match posting {
            Some((code, months)) => (
                sim_core::with_articles(&format!(
                    "Send an envoy to {}",
                    grand::name_of(content, &code)
                )),
                format!(
                    "It could follow your lead in about {}. {}",
                    time(months.max(1) * 30).replace("30 days", "a month"),
                    if idle == 1 {
                        "One envoy is free.".into()
                    } else {
                        format!("{idle} envoys are free.")
                    }
                ),
                Go::Posting(code),
            ),
            None => (
                "Post your free envoys".into(),
                "An envoy without a post brings no influence.".into(),
                Go::Alert(AlertTarget::Envoys),
            ),
        };
        add(74, "briefcase", BRASS_BRIGHT, title, why, go);
    }
    let industry = world.national_industry(me);
    if let Some(mine) = industry
        && (mine.research.active.len() as i32) < mine.research.teams
        && let Some(tech) = suggest::study(content, world)
    {
        add(
            73,
            "flask",
            BRASS_BRIGHT,
            format!("Research {}", tech.name),
            "A research team has nothing to do. This is the quickest project open to it.".into(),
            Go::Open(Tab::Research),
        );
    }

    // Trouble the other panels already warn of, unless it is covered above.
    for alert in grand::alerts::alerts(content, world) {
        let covered = matches!(
            alert.target,
            AlertTarget::Decisions
                | AlertTarget::Policies
                | AlertTarget::Agendas
                | AlertTarget::Envoys
                | AlertTarget::Research
        ) || (alert.target == AlertTarget::Treasury && c.arrears.0 > 0)
            || (alert.target == AlertTarget::Military && at_war)
            || (alert.target == AlertTarget::Uprisings && uprising.is_some());
        if !covered && matches!(alert.color, BAD | WARN) {
            add(
                if alert.color == BAD { 86 } else { 60 },
                alert.icon,
                alert.color,
                alert.title,
                alert.text,
                Go::Alert(alert.target),
            );
        }
    }

    // Chances, when nothing presses.
    if nation.influence > 6_000
        && let Some((law, odds)) = suggest::law(content, world)
        && odds >= 40
    {
        add(
            40,
            "gavel",
            GOOD,
            format!("Pass a law: {}", law.label()),
            format!("It has a {odds}% chance to become law."),
            Go::Law(law),
        );
    }
    if industry.is_some_and(|m| m.works.is_empty())
        && let Some((good, plan)) = suggest::factory(content, world)
        && plan.cost * 4 < cash
    {
        add(
            38,
            "hammer",
            GOOD,
            format!("Build for {}", good.label().to_lowercase()),
            format!(
                "It costs {} and earns the state about {} a year.",
                theme::money(plan.cost),
                theme::money(plan.gain)
            ),
            Go::Open(Tab::Industry),
        );
    }
    if let Some((other, worth)) = suggest::partner(content, world, sim_core::Pact::Trade) {
        add(
            36,
            "handshake",
            GOOD,
            format!(
                "Sign a trade agreement with {}",
                grand::name_of(content, &other.0)
            ),
            format!(
                "They would accept today. Worth about {} a year to you.",
                theme::money(worth)
            ),
            Go::Country(other),
        );
    }

    found.sort_by_key(|a| std::cmp::Reverse(a.weight));
    let duties = found.iter().filter(|a| a.weight >= OPTIONAL).count();
    found.truncate(duties.clamp(CHANCES, DUTIES));
    found
}

/// The strongest armed uprising against the player's government.
fn foremost(world: &World) -> Option<&sim_core::RebelRising> {
    let rebels = &world.strategy.as_ref()?.rebels;
    (rebels.risings.iter())
        .filter(|r| r.country == world.player.0 && r.armed())
        .max_by_key(|r| (r.strength, std::cmp::Reverse(r.id)))
}
/// Wars and civil wars the player's country is in, for the opening letter.
pub fn fighting(content: &Content, world: &World) -> Option<String> {
    let state = world.strategy.as_ref()?;
    let me = &world.player;
    let mut lines: Vec<String> = (state.wars_of(me))
        .filter_map(|w| world.war_briefing(content, w, me))
        .collect();
    lines.extend(foremost(world).map(|r| world.rising_briefing(content, r)));
    (!lines.is_empty()).then(|| lines.join(" "))
}

#[derive(Default)]
pub struct Advisor {
    key: u64,
    items: Vec<Advice>,
    height: f32,
}
impl Advisor {
    /// Worked out anew after every order, and every fifth day while time runs.
    fn items(&mut self, content: &Content, world: &World, running: bool) -> &[Advice] {
        let mut state = DefaultHasher::new();
        let day = world.day.units();
        (
            world.seed,
            &world.player.0,
            world.journal.len(),
            if running { day / 5 * 5 } else { day },
        )
            .hash(&mut state);
        let key = state.finish();
        if self.key != key {
            self.key = key;
            self.items = advice(content, world);
        }
        &self.items
    }
}

/// One step: icon, imperative, reason. The whole row is the button.
fn row(ui: &mut egui::Ui, item: &Advice) -> bool {
    let width = ui.available_width();
    let text = width - 42.0;
    let wrap = |ui: &egui::Ui, text: &str, font, color, room| {
        ui.painter().layout(text.to_owned(), font, color, room)
    };
    let title = wrap(ui, &item.title, theme::bold(14.0), PARCHMENT, text);
    let why = wrap(ui, &item.why, theme::body(12.5), theme::MUTED, text);
    let height = title.size().y + why.size().y + 13.0;
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &item.title));
    let p = ui.painter();
    let state = material::State::of(&response, true);
    material::button(p, rect, material::Tone::Plain, state);
    p.rect_filled(
        Rect::from_min_size(rect.min + vec2(1.0, 1.0), vec2(3.0, height - 2.0)),
        0.0,
        item.color,
    );
    p.text(
        pos2(rect.left() + 20.0, rect.center().y),
        egui::Align2::CENTER_CENTER,
        theme::icon(item.icon),
        theme::icon_font(17.0),
        item.color,
    );
    let at = rect.min + vec2(36.0, 5.0);
    let below = at + vec2(0.0, title.size().y + 1.0);
    p.galley(at, title, PARCHMENT);
    p.galley(below, why, theme::MUTED);
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

impl GameApp {
    /// Room for the guide's plate: under the pennants, clear of the "Under way" list.
    pub(super) fn guide_slot(&self, ctx: &egui::Context) -> Option<Rect> {
        let area = self.map_window(ctx);
        let top = shell::alerts_origin(ctx, area) + vec2(0.0, grand::alerts::PENNANT.y + 9.0);
        let right = self
            .outliner_rect(ctx)
            .map_or(area.right(), |list| list.left());
        let floor = self
            .desk_rect(ctx)
            .map_or(area.bottom(), |(desk, _)| desk.top());
        let wide = area.right() - top.x > 640.0;
        let width = (right - top.x - 12.0).min(300.0);
        let bottom = if wide { area.bottom() } else { floor } - 10.0;
        (width >= 200.0 && bottom - top.y > 90.0)
            .then(|| Rect::from_min_max(top, pos2(top.x + width, bottom)))
    }
    pub(super) fn advisor_board(&mut self, ctx: &egui::Context) {
        let Some(slot) = self.guide_slot(ctx) else {
            return;
        };
        // Beside an open page there is no room for both: the news comes first.
        if self.shell.news_open && slot.right() > self.map_window(ctx).center().x - 250.0 {
            return;
        }
        let Some(world) = &self.world else {
            return;
        };
        let running = self.speed > 0 || self.pending.is_some();
        let items = self
            .guidance
            .advisor
            .items(&self.content, world, running)
            .to_vec();
        let folded = self.guidance.saved.folded || items.is_empty();
        let height = if folded {
            30.0
        } else {
            self.guidance.advisor.height.clamp(60.0, slot.height())
        };
        let rect = Rect::from_min_size(slot.min, vec2(slot.width(), height));
        let title = if items.is_empty() {
            "All is well".to_owned()
        } else if folded {
            format!("What now? ({})", items.len())
        } else {
            "What now?".into()
        };
        let mut go = None;
        let mut fold = false;
        let used = board(ctx, "advisor", rect, ("lightbulb", &title), |ui| {
            if !items.is_empty() {
                let at = Rect::from_center_size(
                    pos2(rect.right() - 17.0, rect.top() + 14.0),
                    Vec2::splat(24.0),
                );
                let button = ui.interact(at, Id::new("advisor_fold"), egui::Sense::click());
                button.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Fold advice")
                });
                let lit = button.hovered();
                ui.painter().text(
                    at.center(),
                    egui::Align2::CENTER_CENTER,
                    theme::icon(if folded { "caret_down" } else { "caret_up" }),
                    theme::icon_font(14.0),
                    if lit { BRASS_BRIGHT } else { BRASS },
                );
                fold = button
                    .on_hover_text(if folded {
                        "Show the next steps"
                    } else {
                        "Hide the next steps"
                    })
                    .clicked();
            }
            if folded {
                return;
            }
            ui.spacing_mut().item_spacing.y = 5.0;
            for (index, item) in items.iter().enumerate() {
                ui.push_id(index, |ui| {
                    if row(ui, item) {
                        go = Some(item.go.clone());
                    }
                });
                // Leave out what the window is too low to show whole.
                if ui.min_rect().bottom() + 50.0 > slot.bottom() {
                    break;
                }
            }
        });
        if !folded && (used - self.guidance.advisor.height).abs() > 0.5 {
            self.guidance.advisor.height = used;
            ctx.request_repaint();
        }
        if fold {
            self.guidance.saved.folded = !self.guidance.saved.folded;
        }
        if let Some(go) = go {
            self.follow(ctx, go);
        }
    }
}
