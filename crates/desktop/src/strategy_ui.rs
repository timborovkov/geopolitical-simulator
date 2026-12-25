//! Joins the map, the grand-strategy panels and the campaign shell.
use super::*;
use grand::decisions::Answer;

impl GameApp {
    /// The world map fills everything behind the interface.
    pub(crate) fn world_map(&mut self, ctx: &egui::Context) {
        if self.world.is_some() {
            self.map.advance_benchmark(ctx);
        }
        self.map
            .set_covered(self.map_window(ctx).left() - ctx.available_rect().left());
        self.map.mark_province(
            (self.tab == Tab::Provinces)
                .then(|| self.shell.provinces.selected.clone())
                .flatten(),
        );
        if let Some(code) = self.shell.focus.take() {
            self.map.focus_code(&code);
        }
        self.map.set_comfort(self.preferences.active.map);
        if self.world.is_some() && self.new_setup.is_none() {
            self.map.shortcuts(ctx, &self.preferences.active.keys());
        }
        let click = egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::INK))
            .show(ctx, |ui| {
                self.map
                    .canvas(ui, &self.content, self.world.as_ref(), &mut self.selected)
            })
            .inner;
        // Older rule sets keep the plain inspector instead of strategy panels.
        if self.world.is_none() || self.content.strategy.is_none() {
            return;
        }
        match click {
            map::MapClick::Major(id) => {
                self.selected = id;
                self.tab = Tab::Diplomacy;
            }
            map::MapClick::Minor(code) => {
                self.shell.minor = Some(code);
                self.tab = Tab::Influence;
            }
            map::MapClick::Province(id) => {
                self.shell.provinces.selected = Some(id);
                self.shell.provinces.naming.chosen = None;
                self.shell.provinces.leaf = grand::provinces::ProvinceLeaf::Works;
                self.shell.reset_scroll = true;
                self.tab = Tab::Provinces;
            }
            map::MapClick::Town { province, city } => {
                self.shell.provinces.selected = Some(province);
                self.shell.provinces.naming.chosen = Some(city);
                self.shell.provinces.leaf = grand::provinces::ProvinceLeaf::Works;
                self.shell.reset_scroll = true;
                self.tab = Tab::Provinces;
            }
            map::MapClick::Mark { code, tab } => {
                let id = CountryId(code);
                if self.shell.industry.open_route(&id.0) {
                    self.shell.reset_scroll = true;
                } else if sim_core::province_profile(&id.0).is_some() {
                    self.shell.provinces.selected = Some(id.0);
                    self.shell.reset_scroll = true;
                } else if self.content.country(&id).is_some() {
                    self.selected = id;
                } else {
                    self.shell.minor = Some(id.0);
                }
                self.tab = tab;
            }
            map::MapClick::None
            | map::MapClick::Reference(_)
            | map::MapClick::City(_)
            | map::MapClick::Ocean => {}
        }
    }
    pub(crate) fn map_modes(&mut self, ui: &mut egui::Ui) {
        self.map.mode_bar(ui, &self.content);
    }
    pub(crate) fn map_tools(&mut self, ui: &mut egui::Ui) {
        self.map
            .tools(ui, &self.content, self.world.as_ref(), &mut self.selected);
    }
    /// Key for the current map mode, in the lower left corner of the map.
    fn map_legend(&self, ctx: &egui::Context, area: egui::Rect) {
        if area.width() < 480.0 {
            return;
        }
        egui::Area::new(egui::Id::new("map_legend"))
            .order(egui::Order::Background)
            .interactable(false)
            .fixed_pos(area.left_bottom() + Vec2::new(10.0, -10.0))
            .pivot(egui::Align2::LEFT_BOTTOM)
            .show(ctx, |ui| {
                self.map.legend(ui, &self.content, self.world.as_ref());
            });
    }
    pub(crate) fn map_inspection(&mut self, ctx: &egui::Context) {
        if self.world.is_none() || self.tab != Tab::Overview {
            return;
        }
        let bounds = self.map_window(ctx);
        if self.map.inspection_window(
            ctx,
            &self.content,
            self.world.as_ref(),
            &mut self.selected,
            bounds,
        ) {
            self.tab = Tab::Country;
        }
    }
    pub(crate) fn strategy_panel(&mut self, ui: &mut egui::Ui) {
        let Some(world) = &self.world else {
            return;
        };
        let content = &self.content;
        let outcome = match self.tab {
            Tab::Standing => self.shell.nation.show(ui, content, world),
            Tab::Agendas => self.shell.agendas.show(ui, content, world),
            Tab::Diplomacy => self
                .shell
                .diplomacy
                .show(ui, content, world, &self.selected),
            Tab::Influence => {
                self.shell
                    .regional
                    .show(ui, content, world, self.shell.minor.as_deref())
            }
            Tab::Military => grand::military::show(ui, content, world),
            Tab::Factions => self.shell.politics.show(ui, content, world),
            Tab::Finance => self.shell.finance.show(ui, content, world),
            Tab::Industry => self.shell.industry.show(ui, content, world),
            Tab::Population => self.shell.population.show(ui, content, world),
            Tab::Provinces => self.shell.provinces.show(ui, content, world),
            Tab::Research => self.shell.research.show(ui, content, world),
            Tab::Council => self.shell.council.show(ui, content, world),
            _ => None,
        };
        if let Some(outcome) = outcome {
            self.carry_out(outcome);
        }
    }
    pub(crate) fn carry_out(&mut self, outcome: grand::Outcome) {
        match outcome {
            grand::Outcome::Order(action) if self.pending.is_some() => {
                self.shell.queued = Some(action);
            }
            grand::Outcome::Order(action) => {
                // Strategic orders do not stop the clock or cancel its restart.
                let (speed, interrupted) = (self.speed, self.shell.interrupted);
                // The tree covers the guide, who has the next step ready.
                if guidance::Task::of(&action) == Some(guidance::Task::Focus)
                    && self.guidance.saved.running
                {
                    self.shell.agendas.close();
                }
                self.issue(Action::Strategy { action });
                self.speed = speed;
                self.shell.interrupted = interrupted;
            }
            grand::Outcome::Select(id) => self.selected = id,
            grand::Outcome::SelectMinor(code) => {
                // An empty code returns to the envoy board.
                self.shell.minor = (!code.is_empty()).then_some(code);
                self.tab = Tab::Influence;
            }
            grand::Outcome::SelectProvince(id) => {
                self.shell.focus = Some(id.clone());
                self.shell.provinces.selected = Some(id);
                self.shell.provinces.leaf = grand::provinces::ProvinceLeaf::Works;
                self.shell.reset_scroll = true;
                self.tab = Tab::Provinces;
            }
            grand::Outcome::FocusMap(code) => self.shell.focus = Some(code),
            grand::Outcome::Open(tab) => self.tab = tab,
            grand::Outcome::MapMode(lens) => self.map.show_lens(lens),
            grand::Outcome::OpenIntelligence(target) => {
                self.shell.council.open_intelligence(target);
                self.tab = Tab::Council;
            }
            grand::Outcome::OpenDiplomacy(id) => {
                self.selected = id;
                self.tab = Tab::Diplomacy;
            }
        }
    }
    /// Alerts, outliner and decision popups over the map.
    pub(crate) fn strategy_windows(&mut self, ctx: &egui::Context) {
        let Some(world) = &self.world else {
            return;
        };
        if world.strategy.is_none() {
            return;
        }
        let area = self.map_window(ctx);
        self.map_legend(ctx, area);
        let mut outcome = None;
        let mut target = None;
        if let Some(mut rect) = self.outliner_rect(ctx) {
            // Hug last frame's content so a quiet month does not hide the map.
            rect.set_height((self.shell.outliner_height + shell::OUTLINER_TRIM).min(rect.height()));
            let mut height = self.shell.outliner_height;
            shell::ground(ctx, "outliner", rect, |ui| {
                theme::glass(ui.painter(), rect, 0.0);
                let head = egui::Rect::from_min_size(
                    rect.min + Vec2::splat(1.0),
                    Vec2::new(rect.width() - 2.0, 28.0),
                );
                shell::panel_header(ui, head, "list", theme::NATION);
                ui.painter().text(
                    head.left_center() + Vec2::new(10.0, -1.5),
                    egui::Align2::LEFT_CENTER,
                    "Outliner",
                    theme::display(16.0),
                    theme::BRASS_BRIGHT,
                );
                ui.scope_builder(
                    egui::UiBuilder::new().max_rect(egui::Rect::from_min_max(
                        rect.min + Vec2::new(6.0, 33.0),
                        rect.max - Vec2::new(4.0, 6.0),
                    )),
                    |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("outliner_scroll")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                outcome = grand::alerts::outliner(ui, &self.content, world);
                                height = ui.min_rect().height();
                            });
                    },
                );
            });
            if (height - self.shell.outliner_height).abs() > 1.0 {
                self.shell.outliner_height = height;
                ctx.request_repaint();
            }
        }
        let alerts = grand::alerts::alerts(&self.content, world);
        let marks = alerts
            .iter()
            .filter(|a| matches!(a.color, theme::BAD | theme::WARN))
            .rev()
            .filter_map(|a| Some((alert_tab(&a.target)?, a.color)))
            .collect();
        if !alerts.is_empty() && area.width() > 200.0 {
            let pitch = grand::alerts::PENNANT.x + 5.0;
            let origin = shell::alerts_origin(ctx, area);
            let columns = (((area.right() - origin.x - 320.0) / pitch) as usize).clamp(3, 14);
            // The last place names what did not fit and opens the rest.
            let shown = if alerts.len() > columns {
                columns - 1
            } else {
                alerts.len()
            };
            let places = alerts.len().min(columns);
            let rect = egui::Rect::from_min_size(
                origin,
                Vec2::new(places as f32 * pitch, grand::alerts::PENNANT.y),
            );
            shell::ground(ctx, "alerts", rect, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    for alert in alerts.iter().take(shown) {
                        if grand::alerts::alert_button(ui, alert).clicked() {
                            target = Some(alert.target.clone());
                        }
                    }
                    if let Some(chosen) = grand::alerts::more_button(ui, &alerts[shown..]) {
                        target = Some(chosen);
                    }
                });
            });
            guidance::mark_at(ctx, rect, || guidance::Spot::Alerts);
        }
        self.shell.marks = marks;
        // Popups wait for the current day to settle so their orders are accepted.
        if self.pending.is_none() && self.new_setup.is_none() && !self.shell.browse_saves {
            if grand::decisions::blocking(ctx, &self.content, world) {
                self.speed = 0;
            }
            let choice = if grand::nuclear::matter_waiting(ctx, world) {
                grand::nuclear::matter_popup(ctx, &self.content, world)
            } else if grand::nuclear::launch_open(ctx, world) {
                grand::nuclear::launch_popup(ctx, &self.content, world)
            } else if grand::unions::matter_waiting(ctx, world) {
                grand::unions::matter_popup(ctx, &self.content, world)
            } else if grand::decisions::deciding(ctx, &self.content, world) {
                grand::decisions::popup(ctx, &self.content, world)
            } else {
                grand::decisions::proposal_popup(ctx, &self.content, world)
                    .or_else(|| grand::decisions::letter_popup(ctx, &self.content, world))
            };
            outcome = choice.or(outcome);
        }
        if let Some(outcome) = outcome {
            self.carry_out(outcome);
        }
        if let Some(target) = target {
            self.open_alert(ctx, target);
        }
    }
    /// Wars, peace, ambitions and achievements get a full card, one at a time.
    /// Returns true while such a card covers the screen.
    pub(crate) fn headline(&mut self, ctx: &egui::Context) -> bool {
        let Some(world) = &self.world else {
            return false;
        };
        if world.strategy.is_none() || grand::decisions::blocking(ctx, &self.content, world) {
            return false;
        }
        // The opening card names the ambition and the first things to do.
        let opening = (world.day.units(), "opening".to_owned());
        if world.day.units() == 0 && !self.shell.announced.contains(&opening) {
            let country = grand::name_of(&self.content, &world.player.0);
            let ambition = world.strategy.as_ref().map_or("", |s| s.ambition.label());
            let trouble = guidance::advisor::fighting(&self.content, world);
            let trouble = trouble.map_or_else(String::new, |t| format!("\n\n{t}"));
            let text = sim_core::with_articles(&format!(
                "The century is hours old and {country} is yours to lead. Your ambition: {ambition}.{trouble}\n\nNew to the job? Let us show you around, one short step at a time. If you know your way, choose a first national focus and send your envoys abroad: \"What now?\" beside the map lists the best first moves."
            ));
            let answer = grand::decisions::announcement(
                ctx,
                "Your mandate begins",
                &theme::long_date(world.day),
                &text,
                ("flag", &world.player.0),
                Some("Show me around"),
            );
            if answer != Answer::Open {
                self.shell.announced.insert(opening);
            }
            if answer == Answer::Followed {
                self.tour_start(true);
            }
            return true;
        }
        let stops = self.guidance.saved.stops;
        let headline = world
            .events
            .iter()
            .rev()
            .take_while(|event| event.day == world.day)
            .filter(|event| notices::card(stops, &self.content, world, event))
            .find_map(|event| {
                let (title, icon) = headline_kind(&event.text)?;
                let key = (event.day.units(), event.text.clone());
                (!self.shell.announced.contains(&key)).then_some((title, icon, key))
            });
        let Some((title, icon, key)) = headline else {
            return false;
        };
        let text = key
            .1
            .split_once(": ")
            .map_or(key.1.as_str(), |(kind, rest)| {
                if matches!(kind, "Achievement" | "Ambition fulfilled") {
                    rest
                } else {
                    key.1.as_str()
                }
            });
        // Show the other belligerent's flag where one is named first.
        let code = self
            .content
            .countries
            .iter()
            .filter(|c| c.id != world.player)
            .filter_map(|c| key.1.find(&c.name).map(|at| (at, c.id.0.clone())))
            .min()
            .map_or_else(|| world.player.0.clone(), |(_, code)| code);
        let mine = world.strategy.as_ref().is_some_and(|s| {
            let mut crises = s.statecraft.crises.iter();
            crises.any(|c| c.side(&world.player).is_some())
        });
        let home = upheaval_note(title);
        let link = home
            .map(|(_, label)| label)
            .or_else(|| (matches!(icon, "warning" | "fire") && mine).then_some("Go to the crisis"));
        let caption = if home.is_some() {
            "At home"
        } else {
            "World news"
        };
        let told = home.map_or_else(|| text.to_owned(), |(note, _)| format!("{text}\n\n{note}"));
        let art = (icon, code.as_str());
        let answer = grand::decisions::announcement(ctx, title, caption, &told, art, link);
        if answer != Answer::Open {
            self.shell.announced.insert(key);
        }
        if answer == Answer::Followed {
            self.tab = if icon == "coins" {
                Tab::Finance
            } else if home.is_some() {
                Tab::Factions
            } else {
                Tab::Council
            };
        }
        true
    }
    pub(crate) fn open_alert(&mut self, ctx: &egui::Context, target: grand::alerts::AlertTarget) {
        use grand::alerts::AlertTarget;
        if let Some(world) = &self.world {
            self.selected = world.player.clone();
        }
        match target {
            AlertTarget::Nation => self.tab = Tab::Standing,
            AlertTarget::Agendas => self.tab = Tab::Agendas,
            AlertTarget::Decisions => grand::decisions::reopen(ctx),
            AlertTarget::Envoys => {
                self.shell.minor = None;
                self.tab = Tab::Influence;
            }
            AlertTarget::Military => self.tab = Tab::Military,
            AlertTarget::Nuclear => {
                grand::military::open_page(ctx, grand::military::Page::Nuclear);
                self.tab = Tab::Military;
            }
            AlertTarget::Treasury => self.tab = Tab::Treasury,
            AlertTarget::Finance => self.tab = Tab::Finance,
            AlertTarget::Policies => self.tab = Tab::Policies,
            AlertTarget::Industry => self.tab = Tab::Industry,
            AlertTarget::Route(key) => {
                self.shell.industry.open_route(&key);
                self.shell.reset_scroll = true;
                self.tab = Tab::Industry;
            }
            AlertTarget::Province(id) => {
                self.shell.provinces.selected = id;
                self.shell.provinces.leaf = grand::provinces::ProvinceLeaf::Works;
                self.tab = Tab::Provinces;
            }
            AlertTarget::Uprisings => {
                self.shell.provinces.leaf = grand::provinces::ProvinceLeaf::Uprisings;
                self.tab = Tab::Provinces;
            }
            AlertTarget::Shocks => {
                self.shell.provinces.leaf = grand::provinces::ProvinceLeaf::Shocks;
                self.shell.reset_scroll = true;
                self.tab = Tab::Provinces;
            }
            AlertTarget::Movements => {
                self.shell.provinces.leaf = grand::provinces::ProvinceLeaf::Movements;
                self.tab = Tab::Provinces;
            }
            AlertTarget::Research => self.tab = Tab::Research,
            AlertTarget::Politics => self.tab = Tab::Factions,
            AlertTarget::Diplomacy(id) => {
                self.selected = id;
                self.tab = Tab::Diplomacy;
            }
            AlertTarget::Statehood => {
                let page = if self
                    .world
                    .as_ref()
                    .is_some_and(|w| w.federation_of(&w.player).is_some())
                {
                    grand::unions::Page::Union
                } else {
                    grand::unions::Page::Powers
                };
                grand::unions::open_page(ctx, page);
                self.tab = Tab::Diplomacy;
            }
            AlertTarget::Council => self.tab = Tab::Council,
            AlertTarget::Organisation(org, votes) => {
                self.shell.council.open_organisation(org, votes);
                self.tab = Tab::Council;
            }
            AlertTarget::Intelligence(target) => {
                self.shell.council.open_intelligence(target);
                self.tab = Tab::Council;
            }
            AlertTarget::Minor(code) => {
                self.tab = Tab::Influence;
                self.shell.focus = Some(code.clone());
                self.shell.minor = Some(code);
            }
        }
    }
    pub(crate) fn refresh_ranking(&mut self) {
        let Some(world) = &self.world else {
            return;
        };
        let key = (world.seed, world.player.clone(), world.day.units() / 15);
        if self.shell.ranking_key.as_ref() != Some(&key) {
            self.shell.ranking = world
                .power_ranking(&self.content)
                .into_iter()
                .map(|score| score.country)
                .collect();
            self.shell.ranking_key = Some(key);
        }
    }
}

/// The ministry an alert belongs to, for the marks on the rail.
fn alert_tab(target: &grand::alerts::AlertTarget) -> Option<Tab> {
    use grand::alerts::AlertTarget;
    Some(match target {
        AlertTarget::Nation => Tab::Standing,
        AlertTarget::Agendas => Tab::Agendas,
        AlertTarget::Decisions => return None,
        AlertTarget::Envoys | AlertTarget::Minor(_) => Tab::Influence,
        AlertTarget::Military | AlertTarget::Nuclear => Tab::Military,
        AlertTarget::Treasury => Tab::Treasury,
        AlertTarget::Finance => Tab::Finance,
        AlertTarget::Policies => Tab::Policies,
        AlertTarget::Industry | AlertTarget::Route(_) => Tab::Industry,
        AlertTarget::Province(_)
        | AlertTarget::Uprisings
        | AlertTarget::Shocks
        | AlertTarget::Movements => Tab::Provinces,
        AlertTarget::Research => Tab::Research,
        AlertTarget::Politics => Tab::Factions,
        AlertTarget::Diplomacy(_) | AlertTarget::Statehood => Tab::Diplomacy,
        AlertTarget::Council | AlertTarget::Organisation(..) | AlertTarget::Intelligence(_) => {
            Tab::Council
        }
    })
}

/// Which events deserve a full card. Text prefixes come from the strategy rules.
/// What a change of power at home means for the player, and what the button is called.
fn upheaval_note(title: &str) -> Option<(&'static str, &'static str)> {
    Some(match title {
        "A coup is under way" | "Revolution" => (
            "You have a few weeks to answer. Politics shows who stands where, what you can still offer and how likely you are to hold on.",
            "Answer in Politics",
        ),
        "The government falls" | "The inner circle turns" => (
            "The campaign goes on, and you keep governing the country: weaker, watched, and with a new deal to make.",
            "See who holds power",
        ),
        "Currency crisis" => (
            "Imports get dearer and prices will rise; exports get cheaper. Raise the bank's rate, rebuild reserves or ask a friend for support.",
            "Open Public finance",
        ),
        "A new order" => (
            "Other rules mean other powers. Look again at your supporters, your laws and the national focus tree.",
            "See who holds power",
        ),
        _ => return None,
    })
}
pub(crate) fn headline_kind(text: &str) -> Option<(&'static str, &'static str)> {
    if text.starts_with(NUCLEAR_USE) {
        Some(("Nuclear weapons have been used", "radioactive"))
    } else if text.starts_with(NUCLEAR_TEST) {
        Some(("A nuclear test", "radioactive"))
    } else if text.starts_with(NUCLEAR_WARNING) {
        Some(("Nuclear warning", "siren"))
    } else if text.contains(" declares war on ") {
        Some(("War is declared", "sword"))
    } else if text.starts_with("Crisis: ") {
        Some(("A crisis breaks out", "warning"))
    } else if text.starts_with("Tanks leave their barracks") {
        Some(("A coup is under way", "fist"))
    } else if text.starts_with("The square is full and will not empty") {
        Some(("Revolution", "megaphone"))
    } else if text.starts_with("The government falls") {
        Some(("The government falls", "megaphone"))
    } else if text.starts_with("The inner circle turns on the leader") {
        Some(("The inner circle turns", "lock"))
    } else if text.starts_with("The country now lives under ") {
        Some(("A new order", "flag"))
    } else if text.ends_with("on the brink of war.") {
        Some(("The brink", "fire"))
    } else if text.starts_with("Default: ") {
        Some(("The state stops paying", "vault"))
    } else if text.starts_with("The currency breaks") {
        Some(("Currency crisis", "coins"))
    } else if text.starts_with("Ambition fulfilled") {
        Some(("A place in history", "trophy"))
    } else if text.starts_with("Achievement:") {
        Some(("Achievement unlocked", "trophy"))
    } else if text.contains(": white peace between ") || text.contains(" defeats ") {
        Some(("The guns fall silent", "dove"))
    } else {
        None
    }
}
