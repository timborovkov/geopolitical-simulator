//! News that does not stop the clock: a few lines beside the map that fade by themselves.
//! Also decides which news is grave enough for a card of its own.
use super::*;
use crate::guidance::comfort::Stops;
use egui::{Align2, Id, Pos2, Rect, Sense};
use grand::alerts::AlertTarget;
use sim_core::Event;
use theme::{BRASS_BRIGHT, PARCHMENT};

/// Lines on screen at once, and the seconds a line stays.
const LINES: usize = 4;
const SECONDS: f64 = 9.0;
const WIDTH: f32 = 330.0;

/// News about the own government that a player would want to stop for. Wars, crises and
/// letters are recognised from the state of the world instead.
pub fn grave(text: &str) -> bool {
    upheaval(text)
        || text.starts_with(sim_core::NUCLEAR_USE)
        || text.starts_with(sim_core::NUCLEAR_WARNING)
        || [
            "The government falls",
            "The inner circle turns on the leader",
            "The country now lives under ",
            "National crisis. ",
            "Strikes close ports",
            "Officers have begun to meet in private",
            "Default: ",
            "The currency breaks",
            "Ambition fulfilled",
            "The house brings the government down",
            "The court annuls the election",
            "Nobody has a majority.",
            "You now lead ",
        ]
        .iter()
        .any(|start| text.starts_with(start))
        || text.contains(" wins the presidency on a turnout ")
        || text.contains(" comes first with ")
        || text.contains(" turn on the leader. A successor ")
        || text.contains(" Resentment will last for two years. ")
}
/// Somebody is trying to bring the government down today.
fn upheaval(text: &str) -> bool {
    text.starts_with("Tanks leave their barracks")
        || text.starts_with("The square is full and will not empty")
}
/// Wars, crises and peace count when the own country is named in them.
fn between_states(text: &str) -> bool {
    text.contains(" declares war on ")
        || text.starts_with("Crisis: ")
        || text.ends_with("on the brink of war.")
        || text.contains(": white peace between ")
        || text.contains(" defeats ")
}
/// Whether an event of today is shown as a card that waits for the player.
pub fn card(stops: Stops, content: &Content, world: &World, event: &Event) -> bool {
    if !event.important || event.country != world.player {
        return false;
    }
    match stops.in_force(world) {
        Stops::News | Stops::Never => true,
        Stops::Danger => {
            grave(&event.text)
                || between_states(&event.text)
                    && event
                        .text
                        .contains(&grand::name_of(content, &world.player.0))
        }
        Stops::Answers => upheaval(&event.text),
    }
}
/// Whether an event is worth a line beside the map. The rest is only in the chronicle.
fn worth_a_line(stops: Stops, content: &Content, world: &World, event: &Event) -> bool {
    event.country == world.player
        && (event.important || event.text.starts_with("A posting ends: "))
        && !card(stops, content, world, event)
        && !briefing::is_letter(&event.text)
        && !embassy_letter(content, world, event)
}
/// Trouble at an embassy comes as a letter that tells the same words.
fn embassy_letter(content: &Content, world: &World, event: &Event) -> bool {
    let Some(state) = &world.strategy else {
        return false;
    };
    let same = |story: String| with_articles(&story) == with_articles(&event.text);
    (state.statecraft.embassies.troubles.iter())
        .filter(|t| t.since == event.day)
        .any(|t| same(t.story(content, &world.player)))
}
/// The page a line of news belongs to; none leads to the chronicle.
fn leads_to(text: &str) -> Option<AlertTarget> {
    let text = text.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| text.contains(w));
    Some(if has(&["movement of the "]) {
        AlertTarget::Movements
    } else if has(&["a posting ends", "embassy", "envoy"]) {
        AlertTarget::Envoys
    } else if has(&[
        "earthquake",
        "tsunami",
        "storm in ",
        "flood in ",
        "drought around",
        "eruption in",
        "wildfire in",
        "heatwave in",
        "an outbreak of",
        "epidemic",
        "vaccine",
    ]) {
        AlertTarget::Shocks
    } else if has(&["nuclear"]) {
        AlertTarget::Nuclear
    } else if has(&[
        "declares war",
        "defeats",
        "white peace",
        "front",
        "division",
    ]) {
        AlertTarget::Military
    } else if has(&["crisis:", "brink of war", "resolution", "council"]) {
        AlertTarget::Council
    } else if has(&[
        "bond",
        "loan",
        "lender",
        "default",
        "currency",
        "inflation",
        "debt",
    ]) {
        AlertTarget::Finance
    } else if has(&["technology", "research", "programme completed"]) {
        AlertTarget::Research
    } else if has(&[
        "law",
        "bill",
        "party",
        "election",
        "government",
        "minister",
        "seats",
        "strike",
        "protest",
        "congress",
        "movement",
        "court",
        "streets",
        "loyalty",
        "leader",
    ]) {
        AlertTarget::Politics
    } else {
        return None;
    })
}
fn sign(target: Option<&AlertTarget>, text: &str) -> &'static str {
    if text.starts_with("Achievement:") {
        return "trophy";
    }
    match target {
        Some(AlertTarget::Envoys) => "handshake",
        Some(AlertTarget::Shocks) => "siren",
        Some(AlertTarget::Nuclear) => "radioactive",
        Some(AlertTarget::Military) => "sword",
        Some(AlertTarget::Council) => "globe",
        Some(AlertTarget::Finance) => "coins",
        Some(AlertTarget::Research) => "flask",
        Some(AlertTarget::Politics) => "bank",
        _ => "newspaper",
    }
}
struct Line {
    text: String,
    day: CampaignDay,
    target: Option<AlertTarget>,
    /// Screen time the line is gone; counted from when it first appears.
    until: f64,
}
/// What a click on the stack asks for.
pub enum Opened {
    Page(AlertTarget),
    Chronicle,
}
#[derive(Default)]
pub struct Stack {
    lines: Vec<Line>,
    /// Lines pushed out by newer ones before they faded.
    dropped: usize,
    /// The campaign and the last day already read.
    read: Option<(CountryId, u64, u32)>,
}
impl Stack {
    /// Takes in the news of the days that passed since the last look.
    pub fn collect(&mut self, stops: Stops, content: &Content, world: &World, now: f64) {
        let campaign = (world.player.clone(), world.seed);
        let today = world.day.units();
        let since = match &self.read {
            Some((player, seed, day)) if (player, *seed) == (&campaign.0, campaign.1) => *day,
            _ => today,
        };
        self.read = Some((campaign.0, campaign.1, today));
        // Another campaign, or an earlier day of this one, starts with an empty stack.
        if since > today {
            self.lines.clear();
            self.dropped = 0;
            return;
        }
        if since == today {
            return;
        }
        let fresh: Vec<&Event> = world
            .events
            .iter()
            .rev()
            .take_while(|e| e.day.units() > since)
            .filter(|e| worth_a_line(stops, content, world, e))
            .collect();
        for event in fresh.into_iter().rev() {
            let text = screens::kit::event_text(&event.text);
            self.lines.retain(|l| l.text != text);
            let target = leads_to(&event.text);
            self.lines.push(Line {
                text,
                day: event.day,
                target,
                until: now + SECONDS,
            });
        }
        let extra = self.lines.len().saturating_sub(LINES);
        self.lines.drain(..extra);
        self.dropped += extra;
    }
    fn fade(&mut self, now: f64) {
        self.lines.retain(|l| l.until > now);
        if self.lines.is_empty() {
            self.dropped = 0;
        }
    }
    #[cfg(test)]
    pub fn texts(&self) -> Vec<&str> {
        self.lines.iter().map(|l| l.text.as_str()).collect()
    }
    /// Draws the stack upwards from the lower right corner of `area`.
    pub fn show(&mut self, ctx: &egui::Context, area: Rect) -> Option<Opened> {
        let now = ctx.input(|i| i.time);
        self.fade(now);
        if self.lines.is_empty() || area.width() < WIDTH + 20.0 {
            return None;
        }
        let mut opened = None;
        let mut closed = None;
        let mut held = false;
        let mut bottom = area.bottom();
        if self.dropped > 0 {
            let rect = Rect::from_min_max(
                Pos2::new(area.right() - WIDTH, bottom - 24.0),
                Pos2::new(area.right(), bottom),
            );
            shell::ground(ctx, "notice_more", rect, |ui| {
                theme::glass(ui.painter(), rect, 0.0);
                ui.scope_builder(egui::UiBuilder::new().max_rect(rect.shrink(4.0)), |ui| {
                    let label = format!("{} earlier in the chronicle", self.dropped);
                    if ui
                        .link(RichText::new(label).font(theme::body(12.5)))
                        .clicked()
                    {
                        opened = Some(Opened::Chronicle);
                    }
                });
            });
            bottom -= 28.0;
        }
        for (i, line) in self.lines.iter().enumerate().rev() {
            let galley = ctx.fonts_mut(|f| {
                f.layout(
                    line.text.clone(),
                    theme::body(13.5),
                    PARCHMENT,
                    WIDTH - 66.0,
                )
            });
            // Four lines tell what happened; the page and the chronicle tell the rest.
            let height = galley.size().y.min(4.0 * 18.0) + 30.0;
            let rect = Rect::from_min_max(
                Pos2::new(area.right() - WIDTH, bottom - height),
                Pos2::new(area.right(), bottom),
            );
            if rect.top() < area.top() {
                break;
            }
            bottom = rect.top() - 6.0;
            shell::ground(ctx, &format!("notice_{i}"), rect, |ui| {
                theme::glass(ui.painter(), rect, 0.0);
                let body = ui
                    .interact(rect, Id::new(("notice", i)), Sense::click())
                    .on_hover_text(match line.target {
                        Some(_) => "Open the page this belongs to",
                        None => "Open the chronicle",
                    });
                held |= ui.rect_contains_pointer(rect);
                let ink = if body.hovered() {
                    BRASS_BRIGHT
                } else {
                    PARCHMENT
                };
                ui.painter().text(
                    rect.left_top() + Vec2::new(21.0, 22.0),
                    Align2::CENTER_CENTER,
                    theme::icon(sign(line.target.as_ref(), &line.text)),
                    theme::icon_font(20.0),
                    theme::BRASS,
                );
                ui.painter().text(
                    rect.left_top() + Vec2::new(40.0, 7.0),
                    Align2::LEFT_TOP,
                    theme::long_date(line.day),
                    theme::body(11.5),
                    theme::MUTED,
                );
                ui.painter().with_clip_rect(rect.shrink(5.0)).galley(
                    rect.left_top() + Vec2::new(40.0, 22.0),
                    galley,
                    ink,
                );
                let cross = Rect::from_center_size(
                    rect.right_top() + Vec2::new(-14.0, 14.0),
                    Vec2::splat(20.0),
                );
                let close = ui
                    .put(
                        cross,
                        egui::Button::new(theme::icon_text("close", 13.0, theme::MUTED))
                            .frame(false),
                    )
                    .on_hover_text("Close");
                if close.clicked() {
                    closed = Some(i);
                } else if body.clicked() {
                    closed = Some(i);
                    opened = Some(match line.target.clone() {
                        Some(target) => Opened::Page(target),
                        None => Opened::Chronicle,
                    });
                }
            });
        }
        if held {
            // Nothing fades under the pointer.
            for line in &mut self.lines {
                line.until = line.until.max(now + 3.0);
            }
        }
        if let Some(i) = closed {
            self.lines.remove(i);
        }
        ctx.request_repaint_after(Duration::from_millis(400));
        opened
    }
}

impl GameApp {
    /// News that passes by while the clock runs.
    pub(crate) fn passing_news(&mut self, ctx: &egui::Context) {
        let Some(world) = &self.world else {
            return;
        };
        if world.strategy.is_none() {
            return;
        }
        let now = ctx.input(|i| i.time);
        let saved = &self.guidance.saved;
        let (stops, quiet) = (saved.stops, saved.quiet);
        self.shell.notices.collect(stops, &self.content, world, now);
        if quiet || self.new_setup.is_some() || self.shell.browse_saves {
            return;
        }
        let mut area = self.map_window(ctx).shrink(10.0);
        if let Some((desk, _)) = self.desk_rect(ctx) {
            area.max.x = desk.left() - 10.0;
        }
        // Above the short report of the last order, below the row of alerts.
        area.max.y -= 62.0;
        area.min.y += 160.0;
        match self.shell.notices.show(ctx, area) {
            Some(Opened::Page(target)) => self.open_alert(ctx, target),
            Some(Opened::Chronicle) => {
                self.tab = Tab::Chronicle;
                self.shell.reset_scroll = true;
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(world: &World, text: &str) -> Event {
        let mut event = world.events.last().unwrap().clone();
        event.text = text.into();
        event.day = world.day;
        event.country = world.player.clone();
        event.important = true;
        event
    }
    #[test]
    fn cards_are_for_what_concerns_the_own_country_and_the_rest_passes_by() {
        let content = Content::grand_strategy_bundled().unwrap();
        let mut world = World::new(&content, CountryId("POL".into()), 3).unwrap();
        world.advance(&content, DaySpan::new(1)).unwrap();
        let card = |stops, text| super::card(stops, &content, &world, &told(&world, text));
        let own = "Germany declares war on Poland. War goal: humiliation. No reason is given.";
        let far = "India declares war on Pakistan. War goal: humiliation. No reason is given.";
        for (text, danger) in [
            (own, true),
            (far, false),
            ("Tanks leave their barracks.", true),
            ("Achievement: Open doors.", false),
            (
                "A law passes against the government's wishes: Land reform.",
                false,
            ),
        ] {
            assert!(card(Stops::News, text), "{text}");
            assert_eq!(card(Stops::Danger, text), danger, "{text}");
        }
        assert!(!card(Stops::Answers, own));
        assert!(card(Stops::Answers, "Tanks leave their barracks."));

        // News of passing days joins the stack once, merged and in short supply.
        let mut stack = Stack::default();
        stack.collect(Stops::Danger, &content, &world, 0.0);
        assert!(stack.texts().is_empty(), "nothing old is told again");
        world.day = CampaignDay::new(world.day.units() + 1);
        for text in [far, far, "Decision needed: A letter.", own] {
            let event = told(&world, text);
            world.events.push(event);
        }
        stack.collect(Stops::Danger, &content, &world, 0.0);
        assert_eq!(stack.texts().len(), 1);
        assert!(stack.texts()[0].contains("Pakistan"));
        stack.collect(Stops::Danger, &content, &world, 1.0);
        assert_eq!(stack.texts().len(), 1);
        world.day = CampaignDay::new(world.day.units() + 1);
        for i in 0..9 {
            let event = told(&world, &format!("Bridge number {i} opens."));
            world.events.push(event);
        }
        stack.collect(Stops::Danger, &content, &world, 2.0);
        assert_eq!((stack.texts().len(), stack.dropped), (LINES, 6));
        stack.fade(2.0 + SECONDS + 0.1);
        assert!(stack.texts().is_empty());
    }
    #[test]
    fn every_line_leads_somewhere_sensible() {
        for (text, page) in [
            ("A posting ends: Kenya.", Some(AlertTarget::Envoys)),
            ("Loan from another state", Some(AlertTarget::Finance)),
            (
                "The movement of the Welsh demands a parliament for its provinces.",
                Some(AlertTarget::Movements),
            ),
            (
                "Protests spread through the cities.",
                Some(AlertTarget::Politics),
            ),
            ("The national team wins.", None),
        ] {
            assert_eq!(leads_to(text), page, "{text}");
        }
    }
}
