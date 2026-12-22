mod administrative;
mod advance;
mod analysis;
mod briefing;
mod business_costs;
mod business_statement;
mod cabinet;
mod cash_management;
mod cashflows;
mod charts;
mod chronicle;
mod commitments;
mod constitutions;
mod consumption;
mod demographics;
mod diplomacy;
mod elections;
mod executive_identity;
mod financing;
mod fiscal_plans;
mod funding;
mod geometry;
mod governing_institutions;
mod help;
mod hydrology;
mod income_distribution;
mod income_taxes;
mod industrial_trade;
mod inspector;
mod launch_check;
mod legislation;
mod map;
mod map_gpu;
mod markets;
mod navigation;
mod new_game;
mod party_preferences;
mod private_investment;
mod private_payroll;
mod production;
mod reference_atlas;
mod reserves;
mod screens;
mod settings;
mod social_memberships;
mod sovereignty;
mod subnational;
mod technologies;
#[allow(dead_code)]
mod theme;
mod undertakings;
mod walkthrough;
use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
use sim_core::{persistence, *};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

const MINT: Color32 = theme::BRASS_BRIGHT;
const MUTED: Color32 = theme::MUTED;
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Tab {
    Overview,
    Country,
    Policies,
    Treasury,
    Society,
    Analysis,
    Settings,
    Politics,
    Diplomacy,
    Chronicle,
    Guide,
    Inspector,
}
struct GameApp {
    content: Content,
    world: Option<World>,
    selected: CountryId,
    tab: Tab,
    map: map::WorldMap,
    navigation: navigation::History,
    search: String,
    seed: u64,
    scenario: Scenario,
    policy: PolicyId,
    value: i32,
    status: String,
    speed: u32,
    last_tick: Instant,
    pause_alerts: bool,
    save_path: String,
    money: i64,
    cash_management: cash_management::Panel,
    funding_chart: charts::Chart,
    constitution_panel: constitutions::Panel,
    diplomacy_panel: diplomacy::Panel,
    commitment_panel: commitments::Panel,
    undertaking_panel: undertakings::Panel,
    fiscal_panel: fiscal_plans::Panel,
    legislation_panel: legislation::Panel,
    social_panel: social_memberships::Panel,
    cabinet_panel: cabinet::Panel,
    subnational_panel: subnational::Panel,
    sort_gdp: bool,
    show_ledger: bool,
    recovery: Vec<persistence::RecoveryCandidate>,
    analysis: analysis::Analysis,
    pending: Option<advance::AdvanceJob>,
    target_date: String,
    preferences: settings::Preferences,
    developer_mode: bool,
    inspector: inspector::Inspector,
    event_browser: chronicle::Panel,
    help: help::Help,
    cashflows: cashflows::CashFlows,
    bundled_catalog: bool,
    new_setup: Option<new_game::Setup>,
    briefing: briefing::Briefing,
    walkthrough: walkthrough::Panel,
}
impl GameApp {
    fn new(
        cc: &eframe::CreationContext<'_>,
        content: Content,
        developer_mode: bool,
        bundled_catalog: bool,
    ) -> Self {
        let mut app = Self::from_context(&cc.egui_ctx, content, settings::Preferences::load());
        app.map.install_renderer(cc);
        app.developer_mode = developer_mode;
        app.bundled_catalog = bundled_catalog;
        app
    }
    fn from_context(
        ctx: &egui::Context,
        content: Content,
        preferences: settings::Preferences,
    ) -> Self {
        theme::install(ctx);
        let selected = content.countries[0].id.clone();
        let target_date = date(sim_core::CampaignDay::new(
            ((content.start_day().expect("validated bookmark")).units() + 30).min(MAX_DAY),
        ));
        ctx.set_zoom_factor(preferences.active.ui_scale);
        let save_path = new_game::default_save_path(&content);
        Self {
            content,
            world: None,
            selected,
            tab: Tab::Overview,
            map: map::WorldMap::new(),
            navigation: navigation::History::default(),
            search: String::new(),
            seed: 2000,
            scenario: Scenario::Sandbox,
            policy: "energy".into(),
            value: 1,
            status: "Choose a country and begin your mandate, or load a saved campaign.".into(),
            speed: 0,
            last_tick: Instant::now(),
            pause_alerts: true,
            save_path,
            money: 1000,
            cash_management: cash_management::Panel::default(),
            funding_chart: charts::Chart::default(),
            constitution_panel: constitutions::Panel::default(),
            diplomacy_panel: diplomacy::Panel::default(),
            commitment_panel: commitments::Panel::default(),
            undertaking_panel: undertakings::Panel::default(),
            fiscal_panel: fiscal_plans::Panel::default(),
            legislation_panel: legislation::Panel::default(),
            social_panel: social_memberships::Panel::default(),
            cabinet_panel: cabinet::Panel::default(),
            subnational_panel: subnational::Panel::default(),
            sort_gdp: false,
            show_ledger: false,
            recovery: Vec::new(),
            analysis: analysis::Analysis::default(),
            pending: None,
            target_date,
            preferences,
            developer_mode: false,
            inspector: inspector::Inspector::default(),
            event_browser: chronicle::Panel::default(),
            help: help::Help::default(),
            cashflows: cashflows::CashFlows::default(),
            bundled_catalog: false,
            new_setup: None,
            briefing: briefing::Briefing::default(),
            walkthrough: walkthrough::Panel::default(),
        }
    }
    fn advance(&mut self, elapsed: DaySpan) {
        self.start_advance(elapsed, self.pause_alerts);
    }
    fn next_event(&mut self) {
        self.speed = 0;
        let Some(world) = self.world.as_ref() else {
            return;
        };
        let remaining = MAX_DAY - world.day.units();
        if remaining == 0 {
            self.status =
                "The campaign calendar is at its limit; there is no later event to search for."
                    .into();
            return;
        }
        let already_advancing = self.pending.is_some();
        self.start_advance(DaySpan::new(remaining), true);
        if !already_advancing && let Some(job) = &mut self.pending {
            job.seeking_event = true;
            self.status =
                "Searching for the next important event. You can stop at the next day boundary."
                    .into();
        }
    }
    fn start_advance(&mut self, elapsed: DaySpan, important: bool) {
        let days = elapsed.units();
        if !self.recovery.is_empty() {
            self.speed = 0;
            self.status = "Close save recovery before advancing.".into();
            return;
        }
        if self.pending.is_some() {
            self.status =
                "Already advancing; stop at a day boundary to issue another order.".into();
            return;
        }
        let Some(world) = self.world.as_ref() else {
            return;
        };
        match advance::AdvanceJob::start(world.clone(), self.content.clone(), elapsed, important) {
            Ok(job) => {
                self.pending = Some(job);
                self.status =
                    format!("Advancing up to {days} days. You can stop at the next day boundary.");
            }
            Err(error) => {
                self.status = error;
                self.speed = 0;
            }
        }
    }
    fn pause(&mut self) {
        self.speed = 0;
        if let Some(job) = &self.pending {
            job.stop();
        }
    }
    fn poll_advance(&mut self) {
        let Some(job) = self.pending.as_ref() else {
            return;
        };
        let result = job.poll();
        let start = job.start_day;
        let requested = job.requested.units();
        match result {
            Ok(None) => {}
            Err(error) => {
                self.pending = None;
                self.speed = 0;
                self.status = error;
            }
            Ok(Some(outcome)) => {
                let days = outcome.world.day.units() - start;
                let interrupted = days < requested;
                self.world = Some(outcome.world);
                self.pending = None;
                if interrupted || outcome.stopped_for_event || outcome.error.is_some() {
                    self.speed = 0;
                }
                self.status = outcome.error.unwrap_or_else(|| {
                    format!(
                        "Advanced {days} days to {}{}",
                        date(self.world.as_ref().expect("world").day),
                        if interrupted {
                            " · stopped at an event or requested boundary"
                        } else {
                            ""
                        }
                    )
                });
                let world = self.world.as_ref().expect("world");
                if world.day.units() / 30 != start / 30 {
                    let path = persistence::autosave_path(world);
                    let result = std::fs::create_dir_all("saves")
                        .map_err(|e| e.to_string())
                        .and_then(|()| persistence::save(&path, world, &self.content));
                    if let Err(error) = result {
                        self.speed = 0;
                        self.status = format!("Autosave failed: {error}");
                    }
                }
            }
        }
    }
    fn issue(&mut self, action: Action) {
        if self.pending.is_some() {
            self.status = "Stop advancing before issuing a command.".into();
            return;
        }
        self.speed = 0;
        if let Some(w) = &mut self.world {
            self.status = match w.issue_with_receipt(&self.content, action) {
                Ok(receipt) => match receipt.outcomes.first() {
                    Some(event) => format!(
                        "Command #{} accepted · outcome {event} · inspect Chronicle.",
                        receipt.command
                    ),
                    None => format!(
                        "Command #{} accepted. Inspect the Chronicle and pending commitments.",
                        receipt.command
                    ),
                },
                Err(e) => format!("Rejected: {e}"),
            };
        }
    }
    fn save(&mut self) {
        if self.pending.is_some() {
            self.pause();
            self.status = "Stopping at a day boundary; save once advancement finishes.".into();
            return;
        }
        self.speed = 0;
        if let Some(w) = &self.world {
            let path = PathBuf::from(&self.save_path);
            let result = if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())
            } else {
                Ok(())
            };
            self.status = match result.and_then(|()| persistence::save(&path, w, &self.content)) {
                Ok(()) => format!(
                    "Saved {} in format {}. Previous snapshot retained as .json.bak; converted older originals are archived.",
                    path.display(),
                    persistence::snapshot_schema(w)
                ),
                Err(e) => e,
            };
        }
    }
    fn refresh_policy_selection(&mut self) {
        if self.content.policy(&self.policy).is_none() {
            self.policy = "energy".into();
            self.value = self
                .content
                .policy(&self.policy)
                .expect("validated base policy")
                .min;
        }
    }
    fn load(&mut self) {
        if self.pending.is_some() {
            self.pause();
            self.status = "Stopping at a day boundary; load once advancement finishes.".into();
            return;
        }
        self.speed = 0;
        let path = PathBuf::from(&self.save_path);
        let loaded = if self.bundled_catalog {
            persistence::load_bundled(&path)
        } else {
            persistence::load(&path, &self.content).map(|world| (self.content.clone(), world))
        };
        match loaded {
            Ok((content, w)) => {
                self.content = content;
                self.refresh_policy_selection();
                self.selected = w.player.clone();
                self.target_date = date(sim_core::CampaignDay::new(
                    (w.day.units() + 30).min(MAX_DAY),
                ));
                self.world = Some(w);
                self.navigation = navigation::History::default();
                self.undertaking_panel = undertakings::Panel::default();
                self.fiscal_panel = fiscal_plans::Panel::default();
                self.legislation_panel = legislation::Panel::default();
                self.social_panel = social_memberships::Panel::default();
                self.walkthrough = walkthrough::Panel::default();
                self.diplomacy_panel = diplomacy::Panel::default();
                self.cash_management = cash_management::Panel::default();
                self.event_browser = chronicle::Panel::default();
                self.status = match self.content.rules {
                    2 => "Classic fixed-price campaign loaded. Simulation paused.",
                    3 => "Relative-price campaign loaded. Simulation paused.",
                    4 => "Institutional-financing campaign loaded. Simulation paused.",
                    5 => "Constitutional-transition campaign loaded. Simulation paused.",
                    6 => "Policy-lifecycle campaign loaded. Simulation paused.",
                    7 => "Ministerial-appointment campaign loaded. Simulation paused.",
                    8 => "Electoral-authority campaign loaded. Simulation paused.",
                    9 => "Subnational-mandate campaign loaded. Simulation paused.",
                    _ => "Campaign loaded. Simulation paused.",
                }
                .into();
                self.recovery.clear();
            }
            Err(e) => {
                self.status = e;
                self.inspect_recovery();
            }
        }
    }
    fn inspect_recovery(&mut self) {
        self.pause();
        let path = PathBuf::from(&self.save_path);
        self.recovery = if self.bundled_catalog {
            persistence::recovery_candidates_bundled(&path)
        } else {
            persistence::recovery_candidates(&path, &self.content)
        };
    }
    fn open_new_campaign(&mut self) {
        if !self.recovery.is_empty() {
            self.status = "Close save recovery before starting a new campaign.".into();
            return;
        }
        self.pause();
        match new_game::Setup::new(
            &self.content,
            &self.selected,
            self.seed,
            self.bundled_catalog,
        ) {
            Ok(setup) => self.new_setup = Some(setup),
            Err(error) => self.status = error,
        }
    }
    fn begin_new_campaign(
        &mut self,
        setup: &new_game::Setup,
        save_current: bool,
    ) -> Result<(), String> {
        if self.pending.is_some() {
            return Err("Wait for the current advance to stop at a day boundary.".into());
        }
        let world = setup.prepare()?;
        let archive = if save_current {
            if let Some(current) = &self.world {
                let path = PathBuf::from(&self.save_path);
                if let Some(parent) = path
                    .parent()
                    .filter(|parent| !parent.as_os_str().is_empty())
                {
                    std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
                }
                Some(persistence::save_before_new_campaign(
                    &path,
                    current,
                    &self.content,
                )?)
            } else {
                None
            }
        } else {
            None
        };
        self.seed = world.seed;
        self.scenario = world.scenario;
        self.selected = world.player.clone();
        self.target_date = date(sim_core::CampaignDay::new(
            (world.day.units() + 30).min(MAX_DAY),
        ));
        self.content = setup.content.clone();
        self.world = Some(world);
        self.navigation = navigation::History::default();
        self.save_path = setup.save_path.clone();
        self.tab = Tab::Overview;
        self.speed = 0;
        self.last_tick = Instant::now();
        self.recovery.clear();
        self.search.clear();
        self.policy = "energy".into();
        self.value = 1;
        self.money = (self
            .content
            .country(&self.selected)
            .expect("new country")
            .gdp
            .units()
            / 100)
            .max(1);
        self.show_ledger = false;
        self.map.reset_campaign_view();
        self.map.select_country(&self.selected);
        self.analysis = analysis::Analysis::default();
        self.funding_chart = charts::Chart::default();
        self.constitution_panel = constitutions::Panel::default();
        self.commitment_panel = commitments::Panel::default();
        self.undertaking_panel = undertakings::Panel::default();
        self.fiscal_panel = fiscal_plans::Panel::default();
        self.legislation_panel = legislation::Panel::default();
        self.social_panel = social_memberships::Panel::default();
        self.cabinet_panel = cabinet::Panel::default();
        self.cashflows = cashflows::CashFlows::default();
        self.inspector = inspector::Inspector::default();
        self.help = help::Help::default();
        self.walkthrough = walkthrough::Panel::default();
        self.diplomacy_panel = diplomacy::Panel::default();
        self.cash_management = cash_management::Panel::default();
        self.event_browser = chronicle::Panel::default();
        self.status = archive.map_or_else(
            || "New campaign started, paused.".into(),
            |path| {
                format!(
                    "New campaign started, paused. Previous campaign archived at {}",
                    path.display()
                )
            },
        );
        Ok(())
    }
    fn new_campaign_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut setup) = self.new_setup.take() else {
            return;
        };
        match setup.show(
            ctx,
            self.world.is_some(),
            self.pending.is_none(),
            &self.save_path,
        ) {
            new_game::Choice::Waiting => self.new_setup = Some(setup),
            new_game::Choice::Cancel => {}
            new_game::Choice::Start { save_current } => {
                if let Err(error) = self.begin_new_campaign(&setup, save_current) {
                    setup.error = Some(error);
                    self.new_setup = Some(setup);
                }
            }
        }
    }
    fn inspection(&self) -> navigation::View {
        navigation::View {
            tab: self.tab,
            country: self.selected.clone(),
            policy: self.policy.clone(),
            value: self.value,
            reference: self.help.reference,
            map: self.map.view(),
        }
    }
    fn navigate_history(&mut self, forward: bool) {
        let current = self.inspection();
        if let Some(view) = self.navigation.travel(current, forward) {
            self.tab = view.tab;
            self.selected = view.country;
            self.policy = view.policy;
            self.value = view.value;
            self.help.reference = view.reference;
            self.map.restore_view(view.map);
            if self.tab == Tab::Settings || self.tab == Tab::Inspector {
                self.pause();
            }
        }
    }
    fn playback_label(&self) -> String {
        if let Some(job) = &self.pending {
            if job.is_stopping() {
                "Stopping at next day boundary".into()
            } else if job.seeking_event {
                format!(
                    "Searching for next event · {} days advanced",
                    job.completed.load(std::sync::atomic::Ordering::Relaxed)
                )
            } else {
                format!(
                    "Advancing {} / {} days",
                    job.completed.load(std::sync::atomic::Ordering::Relaxed),
                    job.requested.units()
                )
            }
        } else if self.speed == 0 {
            "Paused".into()
        } else {
            format!("Running · {} days per step", self.speed)
        }
    }
    fn top(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("command_bar").show(ctx, |ui| {
            ui.spacing_mut().button_padding = Vec2::new(7.0, 3.0);
            ui.horizontal_wrapped(|ui| {
                let governing = self.world.as_ref().map_or(&self.selected, |w| &w.player);
                ui.strong(
                    self.content
                        .country(governing)
                        .map_or(governing.0.as_str(), |c| c.name.as_str()),
                );
                if let Some(w) = &self.world {
                    ui.label(format!(
                        "Treasury {}m",
                        w.player_country().accounts.treasury.0
                    ))
                    .on_hover_text("Current government treasury · million game reporting credits");
                    if let Ok(report) = w.public_report(&self.content, &w.player)
                        && let Some(release) = report.latest
                    {
                        ui.label(format!(
                            "Approval {}%   Needs {}%",
                            release.approval, release.needs
                        ))
                        .on_hover_text(format!("Public release {}", date(release.day)));
                    }
                    ui.separator();
                    ui.strong(date(w.day));
                    ui.label(self.playback_label());
                    if ui
                        .button(if self.speed == 0 && self.pending.is_none() {
                            "Play"
                        } else {
                            "Pause"
                        })
                        .clicked()
                    {
                        if self.speed > 0 || self.pending.is_some() {
                            self.pause();
                        } else {
                            self.speed = 1;
                            self.last_tick = Instant::now();
                        }
                    }
                    for days in [1, 7, 30] {
                        if ui
                            .selectable_label(self.speed == days, format!("{days}d"))
                            .on_hover_text("Days per automatic step")
                            .clicked()
                        {
                            self.speed = days;
                        }
                    }
                    persistent_menu(ui, "Advance", |ui| {
                        for (days, label) in [(1, "+1 day"), (30, "+30 days")] {
                            if ui
                                .add_enabled(self.pending.is_none(), egui::Button::new(label))
                                .clicked()
                            {
                                self.speed = 0;
                                self.advance(DaySpan::new(days));
                                ui.close();
                            }
                        }
                        if ui
                            .add_enabled(self.pending.is_none(), egui::Button::new("Next event"))
                            .clicked()
                        {
                            self.next_event();
                            ui.close();
                        }
                        ui.text_edit_singleline(&mut self.target_date);
                        if ui
                            .add_enabled(
                                self.pending.is_none(),
                                egui::Button::new("Advance to date"),
                            )
                            .clicked()
                        {
                            match parse_date(&self.target_date) {
                                Ok(day) => {
                                    let current = self.world.as_ref().unwrap().day;
                                    if day < current {
                                        self.status = "Choose a future date.".into();
                                    } else {
                                        self.speed = 0;
                                        self.advance(DaySpan::new(day.units() - current.units()));
                                    }
                                }
                                Err(e) => self.status = e,
                            }
                        }
                    });
                } else {
                    ui.label(format!("{} · New campaign", self.content.start));
                }
                if self.developer_mode {
                    ui.colored_label(Color32::LIGHT_YELLOW, "Developer mode");
                }
                if self
                    .world
                    .as_ref()
                    .is_some_and(World::is_developer_modified)
                {
                    ui.colored_label(Color32::LIGHT_YELLOW, "DEVELOPER-MODIFIED");
                }
                persistent_menu(ui, "Campaign", |ui| {
                    if ui.button("New campaign").clicked() {
                        self.open_new_campaign();
                        ui.close();
                    }
                    self.campaign_file_controls(ui);
                    if ui.button("Settings [F1]").clicked() {
                        self.pause();
                        self.tab = Tab::Settings;
                        ui.close();
                    }
                    if self.developer_mode && ui.button("Developer inspector").clicked() {
                        self.pause();
                        self.tab = Tab::Inspector;
                        ui.close();
                    }
                });
            });
            ui.horizontal_wrapped(|ui| {
                for (tab, label) in [
                    (Tab::Overview, "World"),
                    (Tab::Country, "Country"),
                    (Tab::Policies, "Policies"),
                    (Tab::Society, "Society"),
                    (Tab::Treasury, "Treasury"),
                    (Tab::Analysis, "Analysis"),
                    (Tab::Politics, "Government"),
                    (Tab::Diplomacy, "Diplomacy"),
                    (Tab::Chronicle, "Chronicle"),
                    (Tab::Guide, "Guide"),
                ] {
                    ui.selectable_value(&mut self.tab, tab, label);
                }
                persistent_menu(ui, "Find country", |ui| {
                    ui.text_edit_singleline(&mut self.search);
                    ui.checkbox(&mut self.sort_gdp, "Sort by opening GDP");
                    let mut countries: Vec<_> = self.content.countries.iter().collect();
                    if self.sort_gdp {
                        countries.sort_by_key(|c| std::cmp::Reverse(c.gdp.units()));
                    }
                    egui::ScrollArea::vertical()
                        .max_height(250.0)
                        .show(ui, |ui| {
                            for c in countries {
                                if format!("{} {}", c.id.0, c.name)
                                    .to_lowercase()
                                    .contains(&self.search.to_lowercase())
                                    && ui
                                        .selectable_label(c.id == self.selected, &c.name)
                                        .clicked()
                                {
                                    self.selected = c.id.clone();
                                    self.map.select_country(&self.selected);
                                    self.map.camera = map::Camera {
                                        longitude: c.longitude as f32,
                                        latitude: c.latitude as f32,
                                        zoom: 6.0,
                                    };
                                    ui.close();
                                }
                            }
                        });
                });
                if ui
                    .add_enabled(
                        self.navigation.can_back()
                            && self.new_setup.is_none()
                            && self.recovery.is_empty(),
                        egui::Button::new("Back"),
                    )
                    .clicked()
                {
                    self.navigate_history(false);
                }
                if ui
                    .add_enabled(
                        self.navigation.can_forward()
                            && self.new_setup.is_none()
                            && self.recovery.is_empty(),
                        egui::Button::new("Forward"),
                    )
                    .clicked()
                {
                    self.navigate_history(true);
                }
            });
        });
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.small(&self.status);
        });
    }
    fn campaign_file_controls(&mut self, ui: &mut egui::Ui) {
        if let Some(world) = &self.world {
            if ui.button("Return to my country").clicked() {
                self.selected = world.player.clone();
                self.map.select_country(&self.selected);
            }
            ui.checkbox(&mut self.pause_alerts, "Pause on important events");
        }
        ui.label("Save file / recovery .bak path");
        ui.add(
            egui::TextEdit::singleline(&mut self.save_path).id(egui::Id::new("campaign_save_path")),
        );
        ui.horizontal(|ui| {
            if ui
                .add_enabled(self.world.is_some(), egui::Button::new("Save"))
                .clicked()
            {
                self.save();
            }
            if ui.button("Load").clicked() {
                self.load();
            }
        });
        if ui.button("Inspect recovery snapshots").clicked() {
            self.inspect_recovery();
        }
        ui.small(format!(
            "{} save · {} load · {} next event · Tab to navigate",
            self.preferences.active.save.name(),
            self.preferences.active.load.name(),
            self.preferences.active.next_event.name()
        ));
    }
    fn developer_inspector(&mut self, ui: &mut egui::Ui) {
        if !self.developer_mode {
            ui.label("Developer inspection is disabled. Launch with --developer to enable it.");
            return;
        }
        if let Some(edit) = self.inspector.show(
            ui,
            &self.content,
            self.world.as_ref(),
            &self.selected,
            self.pending.is_none(),
        ) {
            self.speed = 0;
            if self.pending.is_none()
                && let Some(world) = &mut self.world
            {
                self.status = match world.issue_developer(
                    &self.content,
                    self.selected.clone(),
                    edit,
                ) {
                    Ok(()) => {
                        "Developer edit recorded. Campaign permanently marked developer-modified."
                            .into()
                    }
                    Err(error) => error,
                };
            }
        }
    }
}
impl GameApp {
    fn process_shortcuts(&mut self, ctx: &egui::Context, keyboard_owned_at_start: bool) {
        // Enter can surrender focus before shortcuts run. Include editors that
        // claimed and released input during this frame, as well as prior focus.
        let keyboard_owned = keyboard_owned_at_start
            || ctx.wants_keyboard_input()
            || ctx.output(|output| {
                output
                    .events
                    .iter()
                    .any(|event| event.widget_info().typ == egui::WidgetType::TextEdit)
            });
        if !keyboard_owned && !egui::Popup::is_any_open(ctx) && self.recovery.is_empty() {
            if ctx.input_mut(|input| input.consume_key(egui::Modifiers::ALT, egui::Key::ArrowLeft))
            {
                self.navigate_history(false);
            }
            if ctx.input_mut(|input| input.consume_key(egui::Modifiers::ALT, egui::Key::ArrowRight))
            {
                self.navigate_history(true);
            }
        }
        if settings::shortcut(ctx, self.preferences.active.pause, keyboard_owned)
            && self.world.is_some()
        {
            if self.speed > 0 || self.pending.is_some() {
                self.pause();
            } else {
                self.speed = 1;
            }
            self.last_tick = Instant::now();
        }
        if settings::shortcut(ctx, self.preferences.active.save, keyboard_owned) {
            self.save();
        }
        if settings::shortcut(ctx, self.preferences.active.load, keyboard_owned) {
            self.load();
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F1)) {
            self.pause();
            self.tab = Tab::Settings;
        }
        if settings::shortcut(ctx, self.preferences.active.next_event, keyboard_owned) {
            self.next_event();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.pause();
            if self.recovery.is_empty() {
                self.tab = Tab::Overview;
            } else {
                self.recovery.clear();
            }
        }
    }
    fn render(&mut self, ctx: &egui::Context) {
        let keyboard_owned_at_start = ctx.wants_keyboard_input();
        self.navigation.observe(self.inspection());
        self.poll_advance();
        if self.preferences.active.pause_on_focus_loss
            && !ctx.input(|i| i.focused)
            && (self.speed > 0 || self.pending.is_some())
        {
            self.pause();
            self.status = "Paused because the game window lost focus.".into();
        }
        if self.speed > 0
            && self.pending.is_none()
            && self.last_tick.elapsed() >= Duration::from_millis(350)
        {
            self.advance(DaySpan::new(self.speed));
            self.last_tick = Instant::now();
        }
        self.top(ctx);
        let mut opened_chronicle = false;
        if self.pending.is_none()
            && self.speed == 0
            && let Some(world) = &self.world
            && self.briefing.show(ctx, world)
        {
            self.selected = world.player.clone();
            self.tab = Tab::Chronicle;
            opened_chronicle = true;
        }
        // Navigation is a compact strip; the World viewport has no permanent sidebar.
        if !self.recovery.is_empty() {
            let mut chosen = None;
            let mut close = false;
            egui::Window::new("Save recovery · review before restoring").collapsible(false).show(ctx,|ui|{
                ui.label("Restoration preserves the current file and interrupted writes before replacing the primary. The active campaign changes only after successful recovery.");
                for candidate in &self.recovery {
                    ui.separator();ui.label(format!("{:?}: {}",candidate.kind,candidate.path.display()));
                    if let Some(error)=&candidate.error{ui.colored_label(Color32::LIGHT_YELLOW,error);}else if let Some(day)=candidate.day {ui.label(format!("Valid campaign at {} · snapshot format {} · {} · rules {}",date(day),candidate.schema.unwrap_or_default(),candidate.content_id.as_deref().unwrap_or("unknown pack"),candidate.rules.unwrap_or_default()));if ui.add_enabled(self.pending.is_none(),egui::Button::new(format!("Restore {:?} from {}",candidate.kind,date(day)))).clicked(){chosen=Some(candidate.path.clone());}}
                }
                close=ui.button("Close without changes").clicked();
            });
            if let Some(candidate) = chosen {
                let path = PathBuf::from(&self.save_path);
                let restored = if self.bundled_catalog {
                    persistence::restore_bundled(&path, &candidate)
                } else {
                    persistence::restore(&path, &candidate, &self.content)
                        .map(|world| (self.content.clone(), world))
                };
                match restored {
                    Ok((content, world)) => {
                        self.content = content;
                        self.refresh_policy_selection();
                        self.selected = world.player.clone();
                        self.target_date = date(sim_core::CampaignDay::new(
                            (world.day.units() + 30).min(MAX_DAY),
                        ));
                        self.world = Some(world);
                        self.navigation = navigation::History::default();
                        self.undertaking_panel = undertakings::Panel::default();
                        self.fiscal_panel = fiscal_plans::Panel::default();
                        self.legislation_panel = legislation::Panel::default();
                        self.social_panel = social_memberships::Panel::default();
                        self.walkthrough = walkthrough::Panel::default();
                        self.diplomacy_panel = diplomacy::Panel::default();
                        self.cash_management = cash_management::Panel::default();
                        self.event_browser = chronicle::Panel::default();
                        self.recovery.clear();
                        self.status =
                            "Recovered snapshot. Original files preserved; game paused.".into();
                    }
                    Err(error) => self.status = error,
                }
            } else if close {
                self.recovery.clear();
            }
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.tab == Tab::Overview && self.world.is_some() {
                if self
                    .map
                    .world_screen(ui, &self.content, self.world.as_ref(), &mut self.selected)
                {
                    self.tab = Tab::Country;
                }
                return;
            }
            let mut scroll = egui::ScrollArea::vertical().id_salt((
                "main_scroll",
                self.tab,
                self.selected.0.as_str(),
            ));
            if opened_chronicle {
                scroll = scroll.vertical_scroll_offset(0.0);
            }
            scroll.show(ui, |ui| match self.tab {
                Tab::Overview | Tab::Country => self.overview(ui),
                Tab::Policies => self.policies(ui),
                Tab::Treasury => self.treasury(ui),
                Tab::Society => self.society(ui),
                Tab::Analysis => {
                    self.analysis
                        .show(ui, &self.content, self.world.as_ref(), &mut self.selected)
                }
                Tab::Politics => self.politics(ui),
                Tab::Diplomacy => {
                    if let Some(action) = self.diplomacy_panel.show(
                        ui,
                        &self.content,
                        self.world.as_ref(),
                        &self.selected,
                    ) {
                        self.issue(action);
                    }
                }
                Tab::Chronicle => self.chronicle(ui),
                Tab::Guide => self.guide(ui),
                Tab::Settings => self.preferences.show(ui),
                Tab::Inspector => self.developer_inspector(ui),
            });
        });
        let setup_open = self.new_setup.is_some();
        self.new_campaign_dialog(ctx);
        if !setup_open {
            self.process_shortcuts(ctx, keyboard_owned_at_start);
        }
        self.navigation.observe(self.inspection());
        if self.speed > 0 || self.pending.is_some() {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }
}
impl eframe::App for GameApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.render(ctx);
    }
}
fn persistent_menu(ui: &mut egui::Ui, label: &str, content: impl FnOnce(&mut egui::Ui)) {
    let response = ui.button(label);
    // Opening a menu must not leave its trigger owning Enter while an editor
    // inside the popup claims and confirms input in the same following frame.
    if response.clicked() {
        response.surrender_focus();
    }
    egui::Popup::from_toggle_button_response(&response)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(content);
}
fn main() -> eframe::Result {
    let mut args = std::env::args().skip(1);
    let mut content_path = None;
    let mut developer_mode = false;
    let mut launch_report = None;
    let usage = "Usage: desktop [--content pack.json] [--developer] [--native-launch-check NEW_REPORT.json (requires --developer)]";
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--developer" => developer_mode = true,
            "--native-launch-check" if launch_report.is_none() => {
                launch_report = args.next().map(PathBuf::from);
                if launch_report.is_none() {
                    eprintln!("{usage}");
                    std::process::exit(1);
                }
            }
            "--content" if content_path.is_none() => {
                content_path = args.next();
                if content_path.is_none() {
                    eprintln!("{usage}");
                    std::process::exit(1);
                }
            }
            _ => {
                eprintln!("{usage}");
                std::process::exit(1);
            }
        }
    }
    if let Some(path) = &launch_report
        && (!developer_mode || path.exists())
    {
        eprintln!("Native launch checks require --developer and a new report path. {usage}");
        std::process::exit(1);
    }
    let bundled_catalog = content_path.is_none();
    let content = if let Some(path) = content_path {
        std::fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|s| Content::from_json(&s))
    } else {
        Content::recommended_bundled()
    };
    let content = content.unwrap_or_else(|error| {
        eprintln!("Cannot start: {error}");
        std::process::exit(1)
    });
    let outcome = std::sync::Arc::new(std::sync::Mutex::new(launch_check::Outcome::default()));
    let launch_outcome = outcome.clone();
    let checking_launch = launch_report.is_some();
    eframe::run_native(
        "Statecraft · A New Century",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([1440.0, 940.0])
                .with_min_inner_size([1000.0, 700.0]),
            renderer: eframe::Renderer::Wgpu,
            ..Default::default()
        },
        Box::new(move |cc| {
            if checking_launch {
                // A launch check never reads or writes player preferences or saves.
                let app =
                    GameApp::from_context(&cc.egui_ctx, content, settings::Preferences::default());
                Ok(Box::new(launch_check::LaunchCheck::new(
                    app,
                    cc,
                    launch_outcome,
                )?))
            } else {
                Ok(Box::new(GameApp::new(
                    cc,
                    content,
                    developer_mode,
                    bundled_catalog,
                )))
            }
        }),
    )?;
    if let Some(path) = launch_report {
        let write_report = || -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
            let state = outcome
                .lock()
                .map_err(|_| std::io::Error::other("Launch outcome poisoned"))?;
            if let Some(error) = &state.error {
                return Err(std::io::Error::other(error.clone()).into());
            }
            let report = state.report.as_ref().ok_or_else(|| {
                std::io::Error::other("Native window closed before screenshot readback")
            })?;
            let file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)?;
            serde_json::to_writer_pretty(file, report)?;
            Ok(())
        };
        write_report().map_err(eframe::Error::AppCreation)?;
    }
    Ok(())
}

#[cfg(test)]
mod interface_tests {
    use super::*;
    #[test]
    fn treasury_prioritizes_usable_cash_and_borrowing_without_exposing_foreign_accounts() {
        for content in [
            Content::recommended_bundled().unwrap(),
            Content::private_payroll_bundled().unwrap(),
        ] {
            let mut world = World::new_scenario(
                &content,
                CountryId("CHN".into()),
                17,
                Scenario::FiscalSupplyCrisis,
            )
            .unwrap();
            world.advance(&content, DaySpan::new(1)).unwrap();
            world
                .issue(
                    &content,
                    Action::Enact {
                        policy: "energy".into(),
                        value: 1,
                    },
                )
                .unwrap();
            let before = persistence::encode(&world, &content).unwrap();
            let available = world.player_country().available_cash().0;
            assert!(available < world.player_country().accounts.treasury.0);
            for scale in [1.0, 1.4] {
                let ctx = egui::Context::default();
                let mut app =
                    GameApp::from_context(&ctx, content.clone(), settings::Preferences::default());
                app.selected = world.player.clone();
                app.world = Some(world.clone());
                ctx.set_zoom_factor(scale);
                let mut draw = |treasury: bool| {
                    let mut labels = Vec::new();
                    for _ in 0..3 {
                        let output = ctx.run(
                            egui::RawInput {
                                screen_rect: Some(egui::Rect::from_min_size(
                                    egui::Pos2::ZERO,
                                    egui::vec2(1280.0 / scale, 800.0 / scale),
                                )),
                                ..Default::default()
                            },
                            |ctx| {
                                egui::CentralPanel::default().show(ctx, |ui| {
                                    egui::ScrollArea::vertical().show(ui, |ui| {
                                        if treasury {
                                            app.treasury(ui);
                                        } else {
                                            app.policies(ui);
                                        }
                                    });
                                });
                            },
                        );
                        labels = output
                            .shapes
                            .iter()
                            .filter_map(|shape| match &shape.shape {
                                egui::Shape::Text(text) if text.pos.y < 800.0 / scale => {
                                    Some(text.galley.text().to_string())
                                }
                                _ => None,
                            })
                            .collect();
                    }
                    labels.join("\n")
                };
                let treasury = draw(true);
                assert!(
                    treasury.contains("Available national cash"),
                    "{scale}: {treasury}"
                );
                assert!(
                    treasury.contains(&theme::money(available)),
                    "{scale}: {treasury}"
                );
                assert!(
                    treasury.contains("Borrowing authority & debt"),
                    "{scale}: {treasury}"
                );
                assert!(!treasury.contains("Business production costs & earnings"));
                drop(draw);
                app.policy = "agriculture".into();
                app.value = 1;
                // Tall enough to paint the whole page without scrolling.
                let page = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1280.0 / scale, 4000.0),
                    )),
                    ..Default::default()
                };
                let output = ctx.run(page, |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| app.policies(ui));
                });
                let policy = output
                    .shapes
                    .iter()
                    .filter_map(|shape| match &shape.shape {
                        egui::Shape::Text(text) => Some(text.galley.text()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                assert!(policy.contains("Total commitment cost\n"), "{policy}");
                assert!(policy.contains(&format!(
                    "Available national cash\n{}",
                    theme::money(available)
                )));
                app.selected = CountryId("USA".into());
                let output = ctx.run(egui::RawInput::default(), |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| app.treasury(ui));
                });
                let foreign = output
                    .shapes
                    .iter()
                    .filter_map(|shape| match &shape.shape {
                        egui::Shape::Text(text) => Some(text.galley.text()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                assert!(!foreign.contains("Available national cash"));
                assert!(!foreign.contains("Borrowing authority & debt"));
                assert_eq!(
                    persistence::encode(app.world.as_ref().unwrap(), &content).unwrap(),
                    before
                );
            }
        }
    }
    #[test]
    fn first_launch_start_is_visible_and_starts_the_combined_default_at_two_scales() {
        for scale in [1., 1.4] {
            let content = Content::recommended_bundled().unwrap();
            let ctx = egui::Context::default();
            let mut app =
                GameApp::from_context(&ctx, content.clone(), settings::Preferences::default());
            app.seed = 17;
            ctx.set_zoom_factor(scale);
            let mut frame = |events| {
                ctx.run(
                    egui::RawInput {
                        focused: true,
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1280. / scale, 800. / scale),
                        )),
                        events,
                        ..Default::default()
                    },
                    |ctx| app.render(ctx),
                )
            };
            frame(vec![]);
            frame(vec![]);
            let output = frame(vec![]);
            for label in [
                "Population",
                "Opening GDP",
                "Energy / food",
                "Collection capacity",
            ] {
                assert!(
                    output.shapes.iter().any(|shape| match &shape.shape {
                        egui::Shape::Text(text) if text.galley.text() == label => shape
                            .clip_rect
                            .contains_rect(egui::Rect::from_min_size(text.pos, text.galley.size())),
                        _ => false,
                    }),
                    "Opening statistic must be visible at scale {scale}: {label}"
                );
            }
            let point = output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text)
                        if text.galley.text() == "Begin as United Kingdom >" =>
                    {
                        let rect = egui::Rect::from_min_size(text.pos, text.galley.size());
                        shape.clip_rect.contains_rect(rect).then_some(rect.center())
                    }
                    _ => None,
                })
                .expect("The complete start action must be visible without scrolling");
            for pressed in [true, false] {
                frame(vec![
                    egui::Event::PointerMoved(point),
                    egui::Event::PointerButton {
                        pos: point,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ]);
            }
            let world = app
                .world
                .as_ref()
                .expect("Visible start button starts the country");
            world.validate(&content).unwrap();
            assert_eq!(world.player, CountryId("GBR".into()));
            assert_eq!(world.day.units(), 0);
            assert!(world.journal.is_empty());
            assert!(
                world
                    .player_country()
                    .statistical_archive
                    .as_ref()
                    .unwrap()
                    .years
                    .is_empty()
            );
            assert!(!content.bookmark_offices(&world.player).is_empty());
            assert_eq!(persistence::snapshot_schema(world), 39);
            assert_eq!(world.hash(), 0xb1a34e0e7596b9a9);
            assert!(world.demographics.is_some());
            assert!(world.production.is_some());
            assert_eq!(app.save_path, "saves/campaign-v39.json");
            assert_eq!(app.speed, 0);
            assert!(app.pending.is_none());
        }
    }

    fn editor_shortcut_frame(
        ctx: &egui::Context,
        app: &mut GameApp,
        scale: f32,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        ctx.run(
            egui::RawInput {
                focused: true,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1440. / scale, 940. / scale),
                )),
                events,
                ..Default::default()
            },
            |ctx| app.render(ctx),
        )
    }
    fn editor_shortcut_point(output: &egui::FullOutput, label: &str) -> egui::Pos2 {
        output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == label => {
                    let point = text.pos + text.galley.size() / 2.;
                    shape.clip_rect.contains(point).then_some(point)
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("Visible editor text missing: {label}"))
    }
    /// Scrolls the open screen until `label` is in view, then returns its centre.
    fn scroll_to(ctx: &egui::Context, app: &mut GameApp, scale: f32, label: &str) -> egui::Pos2 {
        for _ in 0..40 {
            let output = editor_shortcut_frame(ctx, app, scale, vec![]);
            if let Some(point) = output.shapes.iter().find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text().starts_with(label) => {
                    let rect = egui::Rect::from_min_size(text.pos, text.galley.size());
                    shape.clip_rect.contains_rect(rect).then_some(rect.center())
                }
                _ => None,
            }) {
                return point;
            }
            editor_shortcut_frame(
                ctx,
                app,
                scale,
                vec![
                    egui::Event::PointerMoved(egui::pos2(400. / scale, 450. / scale)),
                    egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(0., -120.),
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
            for _ in 0..12 {
                editor_shortcut_frame(ctx, app, scale, vec![]);
            }
        }
        panic!("{label} cannot be reached by scrolling");
    }
    fn editor_shortcut_focus(ctx: &egui::Context, app: &mut GameApp, scale: f32, label: &str) {
        let mut output = editor_shortcut_frame(ctx, app, scale, vec![]);
        if !output
            .shapes
            .iter()
            .any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text()==label))
        {
            egui::Popup::close_all(ctx);
            let menu = if label == app.target_date {
                "Advance"
            } else {
                "Campaign"
            };
            editor_shortcut_focus(ctx, app, scale, menu);
            output = editor_shortcut_frame(ctx, app, scale, vec![]);
        }
        let point = editor_shortcut_point(&output, label);
        for pressed in [true, false] {
            editor_shortcut_frame(
                ctx,
                app,
                scale,
                vec![
                    egui::Event::PointerMoved(point),
                    egui::Event::PointerButton {
                        pos: point,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
        }
        if !matches!(label, "Campaign" | "Advance") {
            assert!(ctx.wants_keyboard_input());
        }
    }
    fn editor_shortcut_keys(key: egui::Key, text: Option<&str>, enter: bool) -> Vec<egui::Event> {
        let key_event = |key, pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let mut events = vec![key_event(key, true)];
        if let Some(text) = text {
            events.push(egui::Event::Text(text.into()));
        }
        events.push(key_event(key, false));
        if enter {
            events.push(key_event(egui::Key::Enter, true));
            events.push(key_event(egui::Key::Enter, false));
        }
        events
    }
    #[test]
    fn ending_or_newly_claiming_an_editor_cannot_seek_pause_or_navigate_at_two_scales() {
        let content =
            Content::from_json(include_str!("../../../data/synthetic-test.json")).unwrap();
        let mut world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
        world.advance(&content, DaySpan::new(61)).unwrap();
        let before = persistence::encode(&world, &content).unwrap();
        for scale in [1., 1.4] {
            let ctx = egui::Context::default();
            let mut app =
                GameApp::from_context(&ctx, content.clone(), settings::Preferences::default());
            ctx.set_zoom_factor(scale);
            app.world = Some(world.clone());
            app.selected = world.player.clone();
            app.save_path = "n".into();
            app.target_date = "date".into();
            editor_shortcut_frame(&ctx, &mut app, scale, vec![]);
            editor_shortcut_frame(&ctx, &mut app, scale, vec![]);
            app.tab = Tab::Society;
            editor_shortcut_focus(&ctx, &mut app, scale, "Campaign");
            let output = editor_shortcut_frame(&ctx, &mut app, scale, vec![]);
            assert!(!ctx.wants_keyboard_input());
            let point = editor_shortcut_point(&output, "n");
            // Separate the menu-opening click from the edit click: otherwise
            // egui counts a double-click, selects the word, and replaces "n".
            for _ in 0..40 {
                editor_shortcut_frame(
                    &ctx,
                    &mut app,
                    scale,
                    vec![egui::Event::PointerMoved(point)],
                );
            }
            let mut events = vec![egui::Event::PointerMoved(point)];
            for pressed in [true, false] {
                events.push(egui::Event::PointerButton {
                    pos: point,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            events.extend(editor_shortcut_keys(egui::Key::N, Some("n"), true));
            editor_shortcut_frame(&ctx, &mut app, scale, events);
            assert_eq!(app.save_path, "nn");
            assert!(
                !ctx.wants_keyboard_input(),
                "Enter may finish the edit without releasing its keys to the game"
            );
            assert!(
                app.pending.is_none(),
                "Click/type/Enter in one frame must not start event advancement"
            );
            assert_eq!(app.speed, 0);
            let path = app.save_path.clone();
            editor_shortcut_focus(&ctx, &mut app, scale, &path);
            editor_shortcut_frame(
                &ctx,
                &mut app,
                scale,
                editor_shortcut_keys(egui::Key::N, None, true),
            );
            assert!(
                app.pending.is_none(),
                "An editor focused at frame start still owns its confirmation frame"
            );
            editor_shortcut_focus(&ctx, &mut app, scale, "date");
            editor_shortcut_frame(
                &ctx,
                &mut app,
                scale,
                editor_shortcut_keys(egui::Key::Space, Some(" "), true),
            );
            assert_eq!(
                app.speed, 0,
                "Space in an ending editor must not start automatic time"
            );
            let target = app.target_date.clone();
            editor_shortcut_focus(&ctx, &mut app, scale, &target);
            let mut events = vec![egui::Event::Key {
                key: egui::Key::ArrowLeft,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::ALT,
            }];
            events.extend(editor_shortcut_keys(egui::Key::Enter, None, false));
            editor_shortcut_frame(&ctx, &mut app, scale, events);
            assert!(app.tab == Tab::Society, "Editing must not also invoke Back");
            // Ordinary shortcuts work after leaving the menu, even with the OS's text event.
            egui::Popup::close_all(&ctx);
            app.last_tick = Instant::now();
            editor_shortcut_frame(
                &ctx,
                &mut app,
                scale,
                editor_shortcut_keys(egui::Key::Space, Some(" "), false),
            );
            assert_eq!(app.speed, 1);
            app.last_tick = Instant::now();
            editor_shortcut_frame(
                &ctx,
                &mut app,
                scale,
                editor_shortcut_keys(egui::Key::Space, Some(" "), false),
            );
            assert_eq!(app.speed, 0);
            assert_eq!(
                persistence::encode(app.world.as_ref().unwrap(), &content).unwrap(),
                before
            );
        }
    }
    #[test]
    fn rebound_letters_do_not_save_or_load_from_editors_but_function_keys_still_work_at_two_scales()
    {
        let content =
            Content::from_json(include_str!("../../../data/synthetic-test.json")).unwrap();
        let mut world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
        world.advance(&content, DaySpan::new(61)).unwrap();
        let other = World::new(&content, world.player.clone(), 18).unwrap();
        let before = persistence::encode(&world, &content).unwrap();
        let dir =
            std::env::temp_dir().join(format!("geosim-editor-shortcuts-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let other_path = dir.join("other.json");
        std::fs::write(&other_path, persistence::encode(&other, &content).unwrap()).unwrap();
        for scale in [1., 1.4] {
            let ctx = egui::Context::default();
            let mut app =
                GameApp::from_context(&ctx, content.clone(), settings::Preferences::default());
            ctx.set_zoom_factor(scale);
            app.world = Some(world.clone());
            app.selected = world.player.clone();
            app.tab = Tab::Society;
            app.target_date = "date".into();
            app.preferences.active.save = egui::Key::S;
            app.preferences.active.load = egui::Key::L;
            let path = dir.join(format!("ignored-{scale}.json"));
            app.save_path = path.to_string_lossy().into_owned();
            editor_shortcut_frame(&ctx, &mut app, scale, vec![]);
            editor_shortcut_frame(&ctx, &mut app, scale, vec![]);
            editor_shortcut_focus(&ctx, &mut app, scale, "date");
            editor_shortcut_frame(
                &ctx,
                &mut app,
                scale,
                editor_shortcut_keys(egui::Key::S, Some("s"), true),
            );
            assert!(
                !path.exists(),
                "A rebound letter inside text must not write a snapshot"
            );
            app.save_path = other_path.to_string_lossy().into_owned();
            app.target_date = "date".into();
            editor_shortcut_focus(&ctx, &mut app, scale, "date");
            editor_shortcut_frame(
                &ctx,
                &mut app,
                scale,
                editor_shortcut_keys(egui::Key::L, Some("l"), true),
            );
            assert_eq!(
                persistence::encode(app.world.as_ref().unwrap(), &content).unwrap(),
                before,
                "A rebound letter inside text must not replace the active campaign"
            );
            app.preferences.active.save = egui::Key::F5;
            app.preferences.active.load = egui::Key::F9;
            let explicit = dir.join(format!("explicit-{scale}.json"));
            app.save_path = explicit.to_string_lossy().into_owned();
            app.target_date = "date".into();
            editor_shortcut_focus(&ctx, &mut app, scale, "date");
            editor_shortcut_frame(
                &ctx,
                &mut app,
                scale,
                editor_shortcut_keys(egui::Key::F5, None, false),
            );
            assert_eq!(
                persistence::load(&explicit, &content).unwrap(),
                world,
                "Explicit function-key save stays available during editing"
            );
            assert!(ctx.wants_keyboard_input());
            app.save_path = other_path.to_string_lossy().into_owned();
            editor_shortcut_frame(
                &ctx,
                &mut app,
                scale,
                editor_shortcut_keys(egui::Key::F9, None, false),
            );
            assert_eq!(
                app.world.as_ref(),
                Some(&other),
                "Explicit function-key load stays available during editing"
            );
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn chronicle_links_open_exact_pending_and_historical_programmes_at_both_scales_without_orders()
    {
        fn labels(output: &egui::FullOutput) -> String {
            output
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Text(t) => Some(t.galley.text()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join("\n")
        }
        fn click(ctx: &egui::Context, app: &mut GameApp, input: &egui::RawInput, label: &str) {
            let output = ctx.run(input.clone(), |ctx| app.render(ctx));
            let pos = output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t) if t.galley.text() == label => {
                        let center = t.pos + t.galley.size() / 2.0;
                        s.clip_rect.contains(center).then_some(center)
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Missing visible {label}: {}", labels(&output)));
            let mut pointer = input.clone();
            pointer.events = vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ];
            let _ = ctx.run(pointer, |ctx| app.render(ctx));
        }
        let content = Content::from_json(include_str!(
            "../../../data/synthetic-project-events-test.json"
        ))
        .unwrap();
        let mut pending = World::new(&content, CountryId("AUR".into()), 17).unwrap();
        pending
            .issue(
                &content,
                Action::Enact {
                    policy: "income_tax".into(),
                    value: 30,
                },
            )
            .unwrap();
        let request = pending.player_country().projects[0].id;
        let mut withdrawn = pending.clone();
        withdrawn
            .issue(&content, Action::CancelCommitment { request })
            .unwrap();
        let mut reviewed = pending.clone();
        let due = reviewed.player_country().project(&request).unwrap().due_day;
        reviewed
            .advance(&content, sim_core::DaySpan::new((due).units()))
            .unwrap();
        let review = reviewed
            .player_country()
            .commitment(&request)
            .unwrap()
            .review_due
            .unwrap();
        reviewed
            .advance(
                &content,
                sim_core::DaySpan::new((review).units() - reviewed.day.units()),
            )
            .unwrap();
        for (world, expected) in [
            (pending, "Awaiting consent"),
            (withdrawn, "Withdrawn"),
            (reviewed, "Observed review"),
        ] {
            for scale in [1.0, 1.4] {
                let ctx = egui::Context::default();
                let mut app =
                    GameApp::from_context(&ctx, content.clone(), settings::Preferences::default());
                ctx.set_zoom_factor(scale);
                app.world = Some(world.clone());
                app.selected = world.player.clone();
                app.tab = Tab::Chronicle;
                let input = egui::RawInput {
                    focused: true,
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440.0 / scale, 1000.0 / scale),
                    )),
                    ..Default::default()
                };
                let before = app.world.clone();
                click(&ctx, &mut app, &input, "Dismiss brief");
                click(
                    &ctx,
                    &mut app,
                    &input,
                    &format!("Inspect programme #{request}"),
                );
                assert!(app.tab == Tab::Policies);
                for _ in 0..3 {
                    let _ = ctx.run(input.clone(), |ctx| app.render(ctx));
                }
                let output = ctx.run(input.clone(), |ctx| app.render(ctx));
                let text = labels(&output);
                assert!(
                    text.contains(&format!("Inspecting programme #{request}")),
                    "{scale}: {text}"
                );
                assert!(text.contains(expected), "{scale}: {text}");
                click(&ctx, &mut app, &input, "Show all programmes");
                let output = ctx.run(input.clone(), |ctx| app.render(ctx));
                assert!(!labels(&output).contains("Inspecting programme"));
                // A prior user collapse must not hide the next event's history.
                click(&ctx, &mut app, &input, "Programme history · 1 record");
                app.tab = Tab::Chronicle;
                click(
                    &ctx,
                    &mut app,
                    &input,
                    &format!("Inspect programme #{request}"),
                );
                for _ in 0..3 {
                    let _ = ctx.run(input.clone(), |ctx| app.render(ctx));
                }
                let reopened = ctx.run(input.clone(), |ctx| app.render(ctx));
                assert!(
                    labels(&reopened).contains(expected),
                    "reopened {scale}: {}",
                    labels(&reopened)
                );
                app.selected = CountryId("BOR".into());
                app.tab = Tab::Chronicle;
                let output = ctx.run(input.clone(), |ctx| app.render(ctx));
                assert!(!labels(&output).contains("Inspect programme #"));
                assert_eq!(app.world, before);
            }
        }
    }
    #[test]
    fn event_briefs_are_owner_only_dismissible_and_open_the_owned_chronicle_without_commands() {
        for scale in [1.0, 1.4] {
            let content =
                Content::from_json(include_str!("../../../data/synthetic-election-test.json"))
                    .unwrap();
            let mut world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
            world.events.push(Event {
                context: None,
                id: None,
                day: sim_core::CampaignDay::new(0),
                country: world.player.clone(),
                important: true,
                text: "OWN IMPORTANT DECISION".into(),
            });
            world.events.push(Event {
                context: None,
                id: None,
                day: sim_core::CampaignDay::new(0),
                country: CountryId("BOR".into()),
                important: true,
                text: "PRIVATE FOREIGN DECISION".into(),
            });
            let ctx = egui::Context::default();
            let mut app = GameApp::from_context(&ctx, content, settings::Preferences::default());
            ctx.set_zoom_factor(scale);
            app.selected = CountryId("BOR".into());
            app.tab = Tab::Politics;
            app.world = Some(world);
            let input = egui::RawInput {
                focused: true,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1000.0 / scale, 700.0 / scale),
                )),
                ..Default::default()
            };
            let text = |output: &egui::FullOutput| {
                output
                    .shapes
                    .iter()
                    .filter_map(|shape| match &shape.shape {
                        egui::Shape::Text(t) => Some(t.galley.text()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            let click = |app: &mut GameApp, output: &egui::FullOutput, label: &str| {
                let position = output
                    .shapes
                    .iter()
                    .find_map(|shape| match &shape.shape {
                        egui::Shape::Text(t) if t.galley.text() == label => {
                            let center = t.pos + t.galley.size() / 2.0;
                            assert!(shape.clip_rect.contains(center));
                            Some(center)
                        }
                        _ => None,
                    })
                    .unwrap();
                for pressed in [true, false] {
                    let mut frame = input.clone();
                    frame.events = vec![
                        egui::Event::PointerMoved(position),
                        egui::Event::PointerButton {
                            pos: position,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ];
                    let _ = ctx.run(frame, |ctx| app.render(ctx));
                }
            };
            let original = app.world.as_ref().unwrap().hash();
            let output = ctx.run(input.clone(), |ctx| app.render(ctx));
            assert!(
                text(&output).contains("OWN IMPORTANT DECISION"),
                "{}",
                text(&output)
            );
            assert!(!text(&output).contains("PRIVATE FOREIGN DECISION"));
            click(&mut app, &output, "Dismiss brief");
            let output = ctx.run(input.clone(), |ctx| app.render(ctx));
            assert!(!text(&output).contains("OWN IMPORTANT DECISION"));
            assert_eq!(app.world.as_ref().unwrap().hash(), original);
            // A foreign notice cannot reopen an acknowledged owner brief.
            app.world.as_mut().unwrap().events.push(Event {
                context: None,
                id: None,
                day: sim_core::CampaignDay::new(0),
                country: CountryId("BOR".into()),
                important: true,
                text: "ANOTHER PRIVATE FOREIGN DECISION".into(),
            });
            let output = ctx.run(input.clone(), |ctx| app.render(ctx));
            assert!(!text(&output).contains("OWN IMPORTANT DECISION"));
            app.world.as_mut().unwrap().events.push(Event {
                context: None,
                id: None,
                day: sim_core::CampaignDay::new(0),
                country: CountryId("AUR".into()),
                important: true,
                text: "NEW OWN IMPORTANT DECISION".into(),
            });
            let expected = app.world.as_ref().unwrap().hash();
            let output = ctx.run(input.clone(), |ctx| app.render(ctx));
            assert!(text(&output).contains("NEW OWN IMPORTANT DECISION"));
            click(&mut app, &output, "Open chronicle");
            assert_eq!(app.selected.0, "AUR");
            assert!(app.tab == Tab::Chronicle);
            let output = ctx.run(input, |ctx| app.render(ctx));
            assert!(text(&output).contains("Chronicle & decisions"));
            assert!(text(&output).contains("NEW OWN IMPORTANT DECISION"));
            assert!(!text(&output).contains("PRIVATE FOREIGN DECISION"));
            assert_eq!(app.world.as_ref().unwrap().hash(), expected);
        }
    }
    #[test]
    fn blocked_policy_planning_prefills_treasury_and_returns_to_the_same_funded_comparison() {
        fn labels(output: &egui::FullOutput) -> String {
            output
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Text(t) => Some(t.galley.text()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join("\n")
        }
        fn paint(
            ctx: &egui::Context,
            app: &mut GameApp,
            input: &egui::RawInput,
        ) -> egui::FullOutput {
            ctx.run(input.clone(), |ctx| app.render(ctx))
        }
        fn click(ctx: &egui::Context, app: &mut GameApp, input: &egui::RawInput, label: &str) {
            let output = paint(ctx, app, input);
            let position = output
                .shapes
                .iter()
                .find_map(|s| match &s.shape {
                    egui::Shape::Text(t)
                        if t.galley.text() == label
                            && s.clip_rect.contains(t.pos + t.galley.size() / 2.0) =>
                    {
                        Some(t.pos + t.galley.size() / 2.0)
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("visible button {label} missing: {}", labels(&output)));
            let mut pressed = input.clone();
            pressed.events = vec![
                egui::Event::PointerMoved(position),
                egui::Event::PointerButton {
                    pos: position,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
                egui::Event::PointerButton {
                    pos: position,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ];
            let _ = ctx.run(pressed, |ctx| app.render(ctx));
        }
        for scale in [1.0, 1.4] {
            let content = Content::from_json(include_str!(
                "../../../data/synthetic-cash-management-test.json"
            ))
            .unwrap();
            let mut world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
            world
                .issue(
                    &content,
                    Action::Repay {
                        amount: world.player_country().available_cash(),
                    },
                )
                .unwrap();
            let ctx = egui::Context::default();
            let mut app = GameApp::from_context(&ctx, content, settings::Preferences::default());
            ctx.set_zoom_factor(scale);
            app.world = Some(world);
            app.tab = Tab::Policies;
            app.policy = "income_tax".into();
            app.value = 30;
            let input = egui::RawInput {
                focused: true,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1440.0 / scale, 940.0 / scale),
                )),
                ..Default::default()
            };
            let before = app.world.clone();
            click(
                &ctx,
                &mut app,
                &input,
                "Plan cash retention for this decision",
            );
            assert!(app.tab == Tab::Treasury);
            assert_eq!(app.world, before);
            // Allow the requested scroll into the retention workspace to settle.
            for _ in 0..32 {
                let _ = paint(&ctx, &mut app, &input);
            }
            let output = paint(&ctx, &mut app, &input);
            let text = labels(&output);
            assert!(text.contains("to 30%"));
            assert!(text.contains("Cost\n20M"));
            assert!(text.contains("Filled from future income\n20M"));
            app.selected = CountryId("BOR".into());
            let output = paint(&ctx, &mut app, &input);
            assert!(!labels(&output).contains("Planned decision"));
            assert!(!labels(&output).contains("Plan cash retention"));
            app.selected = CountryId("AUR".into());
            click(&ctx, &mut app, &input, "Set cash aside");
            assert_eq!(
                app.world
                    .as_ref()
                    .unwrap()
                    .player_country()
                    .cash_management
                    .as_ref()
                    .unwrap()
                    .active()
                    .unwrap()
                    .target,
                Money(20)
            );
            let content = app.content.clone();
            app.world
                .as_mut()
                .unwrap()
                .advance(&content, sim_core::DaySpan::new(2))
                .unwrap();
            for _ in 0..4 {
                let _ = paint(&ctx, &mut app, &input);
            }
            scroll_to(&ctx, &mut app, scale, "Release 20M");
            click(&ctx, &mut app, &input, "Release 20M");
            let funded = app.world.clone();
            app.policy = "services".into();
            app.value = 12;
            click(&ctx, &mut app, &input, "Back to the decision");
            assert!(app.tab == Tab::Policies);
            assert_eq!((app.policy.as_str(), app.value), ("income_tax", 30));
            assert_eq!(app.world, funded);
            click(&ctx, &mut app, &input, "Propose and reserve funds");
            let w = app.world.as_ref().unwrap();
            assert_eq!(w.player_country().projects[0].policy, "income_tax");
            assert_eq!(w.player_country().projects[0].value, 30);
            assert_eq!(w.player_country().committed_cash, Money(18));
            assert_eq!(persistence::replay(w, &app.content).unwrap(), *w);
        }
    }

    #[test]
    fn policy_cards_open_and_close_with_one_click_without_issuing_an_order() {
        for scale in [1.0, 1.4] {
            let content = Content::recommended_bundled().unwrap();
            let world = World::new(&content, CountryId("FRA".into()), 17).unwrap();
            let before = world.hash();
            let ctx = egui::Context::default();
            let mut app = GameApp::from_context(&ctx, content, settings::Preferences::default());
            ctx.set_zoom_factor(scale);
            app.selected = world.player.clone();
            app.world = Some(world);
            app.tab = Tab::Policies;
            app.policy = "energy".into();
            for open in [true, false] {
                let point = scroll_to(&ctx, &mut app, scale, "Public services");
                for pressed in [true, false] {
                    editor_shortcut_frame(
                        &ctx,
                        &mut app,
                        scale,
                        vec![
                            egui::Event::PointerMoved(point),
                            egui::Event::PointerButton {
                                pos: point,
                                button: egui::PointerButton::Primary,
                                pressed,
                                modifiers: egui::Modifiers::NONE,
                            },
                        ],
                    );
                }
                for _ in 0..32 {
                    editor_shortcut_frame(&ctx, &mut app, scale, vec![]);
                }
                assert_eq!(app.policy.as_str(), "services");
                let output = editor_shortcut_frame(&ctx, &mut app, scale, vec![]);
                let detail = output.shapes.iter().any(|shape| {
                    matches!(&shape.shape, egui::Shape::Text(text) if text.galley.text() == "New level")
                });
                assert_eq!(detail, open, "scale {scale}");
            }
            assert_eq!(app.world.as_ref().unwrap().hash(), before);
        }
    }

    #[test]
    fn blocked_borrowing_links_to_a_support_preview_without_issuing_an_order_or_leaking_foreign_cash()
     {
        for scale in [1.0, 1.4] {
            let content =
                Content::from_json(include_str!("../../../data/synthetic-finance-test.json"))
                    .unwrap();
            let mut world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
            world
                .issue(
                    &content,
                    Action::EmergencyBorrow {
                        amount: Money(1000),
                    },
                )
                .unwrap();
            let expected = world.hash();
            let ctx = egui::Context::default();
            let mut app = GameApp::from_context(&ctx, content, settings::Preferences::default());
            ctx.set_zoom_factor(scale);
            app.world = Some(world);
            app.tab = Tab::Treasury;
            let input = egui::RawInput {
                focused: true,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1440.0 / scale, 940.0 / scale),
                )),
                ..Default::default()
            };
            let output = ctx.run(input.clone(), |ctx| app.render(ctx));
            let position = output
                .shapes
                .iter()
                .find_map(|shape| {
                    if let egui::Shape::Text(text) = &shape.shape
                        && text.galley.text() == "Review governing-support agreement"
                    {
                        let center = text.pos + text.galley.size() / 2.0;
                        assert!(shape.clip_rect.contains(center));
                        Some(center)
                    } else {
                        None
                    }
                })
                .unwrap();
            let mut click = input.clone();
            click.events = vec![
                egui::Event::PointerMoved(position),
                egui::Event::PointerButton {
                    pos: position,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
                egui::Event::PointerButton {
                    pos: position,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ];
            let _ = ctx.run(click, |ctx| app.render(ctx));
            assert!(app.tab == Tab::Policies);
            assert_eq!(app.policy, "coalition");
            assert_eq!(app.world.as_ref().unwrap().hash(), expected);
            scroll_to(
                &ctx,
                &mut app,
                scale,
                "Authority: Direct governing negotiation",
            );
            app.selected = CountryId("BOR".into());
            app.tab = Tab::Treasury;
            let output = ctx.run(input, |ctx| app.render(ctx));
            let text = output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) => Some(text.galley.text()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join("\n");
            assert!(!text.contains("Funding forecast"));
            assert!(!text.contains("Uncommitted cash"));
            assert!(!text.contains("Review governing-support agreement"));
            assert_eq!(app.world.as_ref().unwrap().hash(), expected);
        }
    }
    #[test]
    fn next_event_shortcut_searches_until_the_actual_event_in_a_leap_year() {
        let mut content =
            Content::from_json(include_str!("../../../data/synthetic-test.json")).unwrap();
        for country in &mut content.countries {
            country.tax = sim_core::Percent::new(30);
            country.services = sim_core::Percent::new(6);
            country.welfare = sim_core::Percent::new(4);
        }
        let world = World::new(&content, CountryId("AUR".into()), 0).unwrap();
        let ctx = egui::Context::default();
        let mut app =
            GameApp::from_context(&ctx, content.clone(), settings::Preferences::default());
        app.world = Some(world);
        app.speed = 30;
        let input = egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::N,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            app.process_shortcuts(ctx, ctx.wants_keyboard_input())
        });
        assert_eq!(app.speed, 0);
        assert!(app.playback_label().starts_with("Searching for next event"));
        let job = app
            .pending
            .take()
            .expect("Next-event shortcut starts a worker");
        assert!(job.seeking_event);
        assert_eq!(
            job.requested,
            DaySpan::new(MAX_DAY),
            "Search must not end at a fixed 365-day horizon"
        );
        let deadline = Instant::now() + Duration::from_secs(10);
        let outcome = loop {
            if let Some(outcome) = job.poll().unwrap() {
                break outcome;
            }
            assert!(
                Instant::now() < deadline,
                "Next-event worker did not finish"
            );
            std::thread::sleep(Duration::from_millis(1));
        };
        assert!(outcome.error.is_none());
        assert!(outcome.stopped_for_event);
        assert_eq!(outcome.world.day.units(), 366);
        assert_eq!(
            outcome.world,
            persistence::replay(&outcome.world, &content).unwrap()
        );
        app.world.as_mut().unwrap().day = CampaignDay::new(MAX_DAY);
        app.next_event();
        assert!(app.pending.is_none());
        assert_eq!(app.playback_label(), "Paused");
        assert!(app.status.contains("calendar is at its limit"));
    }

    #[test]
    fn saving_before_a_new_campaign_archives_exact_active_state_outside_backup_rotation() {
        let classic = Content::classic_bundled().unwrap();
        let mut old = World::new(&classic, CountryId("GBR".into()), 17).unwrap();
        old.issue(
            &classic,
            Action::Enact {
                policy: "energy".into(),
                value: 1,
            },
        )
        .unwrap();
        old.advance(&classic, sim_core::DaySpan::new(31)).unwrap();
        let expected_old = old.hash();
        let dir = std::env::temp_dir().join(format!("geosim-new-campaign-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let active_path = dir.join("current.json");
        let ctx = egui::Context::default();
        let mut app = GameApp::from_context(&ctx, classic, settings::Preferences::default());
        app.world = Some(old);
        app.save_path = active_path.display().to_string();
        app.bundled_catalog = true;
        let mut setup = new_game::Setup::new(&app.content, &app.selected, 42, true).unwrap();
        setup.player = CountryId("CHN".into());
        setup.scenario = Scenario::FiscalSupplyCrisis;
        setup.save_path = dir.join("new.json").display().to_string();
        let expected_new = setup.prepare().unwrap().hash();
        app.begin_new_campaign(&setup, true).unwrap();
        assert_eq!(app.world.as_ref().unwrap().hash(), expected_new);
        assert_eq!(
            app.content.rules,
            Content::recommended_bundled().unwrap().rules
        );
        assert_eq!(app.selected.0, "CHN");
        assert_eq!(app.speed, 0);
        let archive = dir.join("current.json.before-new-campaign-1");
        let archived_bytes = std::fs::read(&archive).unwrap();
        assert_eq!(
            persistence::load_bundled(&archive).unwrap().1.hash(),
            expected_old
        );
        assert_eq!(
            persistence::load_bundled(&active_path).unwrap().1.hash(),
            expected_old
        );
        for _ in 0..2 {
            app.world
                .as_mut()
                .unwrap()
                .advance(&app.content, sim_core::DaySpan::new(1))
                .unwrap();
            persistence::save(&active_path, app.world.as_ref().unwrap(), &app.content).unwrap();
        }
        assert_eq!(std::fs::read(&archive).unwrap(), archived_bytes);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn failed_save_and_invalid_new_setup_leave_the_active_campaign_unchanged() {
        let content = Content::bundled().unwrap();
        let mut world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        world.advance(&content, sim_core::DaySpan::new(10)).unwrap();
        let expected = world.hash();
        let dir = std::env::temp_dir().join(format!(
            "geosim-new-campaign-failure-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("current.json");
        persistence::save(&path, &world, &content).unwrap();
        let original = std::fs::read(&path).unwrap();
        std::fs::write(path.with_extension("json.tmp"), "interrupted").unwrap();
        let ctx = egui::Context::default();
        let mut app =
            GameApp::from_context(&ctx, content.clone(), settings::Preferences::default());
        app.world = Some(world);
        app.save_path = path.display().to_string();
        let mut setup = new_game::Setup::new(&content, &CountryId("CHN".into()), 42, true).unwrap();
        setup.save_path = dir.join("new.json").display().to_string();
        assert!(app.begin_new_campaign(&setup, true).is_err());
        assert_eq!(app.world.as_ref().unwrap().hash(), expected);
        assert_eq!(std::fs::read(&path).unwrap(), original);
        setup.seed = "invalid seed".into();
        assert!(app.begin_new_campaign(&setup, false).is_err());
        assert_eq!(app.world.as_ref().unwrap().hash(), expected);
        assert_eq!(app.content.hash(), content.hash());
        assert_eq!(std::fs::read(&path).unwrap(), original);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn campaign_file_controls_stay_visible_and_work_at_compact_and_large_interface_scales() {
        let directory = std::env::temp_dir().join(format!(
            "geosim-visible-file-controls-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&directory).unwrap();
        for (width, height) in [(1280.0, 800.0), (1440.0, 940.0)] {
            for scale in [1.0, 1.4] {
                let content = Content::bundled().unwrap();
                let world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
                let expected = world.clone();
                let ctx = egui::Context::default();
                let mut app =
                    GameApp::from_context(&ctx, content, settings::Preferences::default());
                ctx.set_zoom_factor(scale);
                app.world = Some(world);
                app.tab = Tab::Chronicle;
                app.save_path = directory
                    .join(format!("campaign-{width}-{scale}.json"))
                    .display()
                    .to_string();
                let input = egui::RawInput {
                    focused: true,
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(width / scale, height / scale),
                    )),
                    ..Default::default()
                };
                let paint = |app: &mut GameApp| ctx.run(input.clone(), |ctx| app.render(ctx));
                let _ = paint(&mut app);
                editor_shortcut_focus(&ctx, &mut app, scale, "Campaign");
                let output = paint(&mut app);
                for label in [
                    "Save",
                    "Load",
                    "Inspect recovery snapshots",
                    "Return to my country",
                    "Save file / recovery .bak path",
                ] {
                    let shape = output.shapes.iter().find(|shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.text() == label)).unwrap_or_else(|| panic!("Missing {label} at {width} and scale {scale}"));
                    if let egui::Shape::Text(text) = &shape.shape {
                        assert!(
                            shape
                                .clip_rect
                                .contains_rect(text.galley.rect.translate(text.pos.to_vec2())),
                            "{label} is clipped at {width} and scale {scale}"
                        );
                    }
                }
                let click = |app: &mut GameApp, output: &egui::FullOutput, label: &str| {
                    let position = output
                        .shapes
                        .iter()
                        .find_map(|shape| match &shape.shape {
                            egui::Shape::Text(text) if text.galley.text() == label => {
                                Some(text.pos + egui::vec2(4.0, 4.0))
                            }
                            _ => None,
                        })
                        .unwrap();
                    let mut hover = input.clone();
                    hover.events = vec![egui::Event::PointerMoved(position)];
                    let _ = ctx.run(hover, |ctx| app.render(ctx));
                    for pressed in [true, false] {
                        let mut clicked = input.clone();
                        clicked.events = vec![egui::Event::PointerButton {
                            pos: position,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        }];
                        let _ = ctx.run(clicked, |ctx| app.render(ctx));
                    }
                };
                click(&mut app, &output, "Save");
                assert_eq!(
                    persistence::load_bundled(std::path::Path::new(&app.save_path))
                        .unwrap_or_else(|reason| panic!("{reason}; UI status: {}", app.status))
                        .1,
                    expected
                );
                app.selected = CountryId("USA".into());
                egui::Popup::close_all(&ctx);
                editor_shortcut_focus(&ctx, &mut app, scale, "Campaign");
                let output = paint(&mut app);
                click(&mut app, &output, "Load");
                assert_eq!(app.selected, expected.player);
                assert_eq!(app.world.as_ref(), Some(&expected));
            }
        }
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn new_campaign_modal_blocks_time_shortcuts_and_escape_cancels_without_losing_context() {
        for scale in [1.0, 1.4] {
            let content = Content::bundled().unwrap();
            let world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
            let expected = world.hash();
            let ctx = egui::Context::default();
            let mut app = GameApp::from_context(&ctx, content, settings::Preferences::default());
            ctx.set_zoom_factor(scale);
            app.world = Some(world);
            app.tab = Tab::Treasury;
            let mut earlier = app.inspection();
            earlier.tab = Tab::Overview;
            app.navigation.observe(earlier);
            app.navigation.observe(app.inspection());
            assert!(app.navigation.can_back());
            app.open_new_campaign();
            let input = egui::RawInput {
                focused: true,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1280.0 / scale, 800.0 / scale),
                )),
                ..Default::default()
            };
            // The first frame only measures the dialog.
            let _ = ctx.run(input.clone(), |ctx| app.render(ctx));
            let output = ctx.run(input.clone(), |ctx| app.render(ctx));
            for label in ["Save and start", "Start without saving", "Cancel"] {
                let shape = output.shapes.iter().find(|shape| matches!(&shape.shape, egui::Shape::Text(text) if text.galley.text() == label)).unwrap_or_else(|| panic!("modal action {label} is painted: {:?}", output.shapes.iter().filter_map(|s| match &s.shape { egui::Shape::Text(t) => Some(t.galley.text().to_string()), _ => None }).collect::<Vec<_>>()));
                if let egui::Shape::Text(text) = &shape.shape {
                    assert!(
                        shape
                            .clip_rect
                            .contains_rect(text.galley.rect.translate(text.pos.to_vec2())),
                        "{label} is clipped at scale {scale}"
                    );
                }
            }
            let key = |key| egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            };
            let _ = ctx.run(
                egui::RawInput {
                    events: vec![key(egui::Key::N)],
                    ..input.clone()
                },
                |ctx| app.render(ctx),
            );
            assert!(app.new_setup.is_some());
            assert!(app.pending.is_none());
            assert_eq!(app.speed, 0);
            let _ = ctx.run(
                egui::RawInput {
                    events: vec![egui::Event::Key {
                        key: egui::Key::ArrowLeft,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: egui::Modifiers::ALT,
                    }],
                    ..input.clone()
                },
                |ctx| app.render(ctx),
            );
            assert!(
                app.tab == Tab::Treasury && app.new_setup.is_some() && app.navigation.can_back()
            );
            let _ = ctx.run(
                egui::RawInput {
                    events: vec![key(egui::Key::Escape)],
                    ..input
                },
                |ctx| app.render(ctx),
            );
            assert!(app.new_setup.is_none());
            assert!(app.tab == Tab::Treasury);
            assert_eq!(app.world.as_ref().unwrap().hash(), expected);
        }
    }
    #[test]
    fn bundled_loading_keeps_classic_rules_and_explicit_pack_selection_stays_pinned() {
        let current = Content::bundled().unwrap();
        let classic = Content::classic_bundled().unwrap();
        let mut old_world = World::new(&classic, CountryId("GBR".into()), 17).unwrap();
        old_world
            .advance(&classic, sim_core::DaySpan::new(31))
            .unwrap();
        let mut header: serde_json::Value =
            serde_json::from_slice(&persistence::encode(&old_world, &classic).unwrap()).unwrap();
        header["schema"] = 2.into();
        let original = serde_json::to_vec_pretty(&header).unwrap();
        let dir = std::env::temp_dir().join(format!("geosim-ui-classic-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("classic.json");
        std::fs::write(&path, &original).unwrap();
        let ctx = egui::Context::default();
        let new_world = World::new(&current, CountryId("GBR".into()), 17).unwrap();
        let expected = new_world.hash();
        let mut app =
            GameApp::from_context(&ctx, current.clone(), settings::Preferences::default());
        app.world = Some(new_world);
        app.save_path = path.display().to_string();
        assert!(!app.bundled_catalog);
        app.load();
        assert_eq!(app.content.hash(), current.hash());
        assert_eq!(app.world.as_ref().unwrap().hash(), expected);
        assert_eq!(std::fs::read(&path).unwrap(), original);
        app.bundled_catalog = true;
        app.load();
        assert_eq!(app.content.hash(), classic.hash());
        assert_eq!(app.world.as_ref().unwrap().hash(), old_world.hash());
        assert_eq!(app.world.as_ref().unwrap().rules, 2);
        assert!(app.status.contains("Classic fixed-price"));
        assert_eq!(std::fs::read(&path).unwrap(), original);
        app.save();
        assert_eq!(
            std::fs::read(dir.join("classic.json.format-v2-1")).unwrap(),
            original
        );
        assert_eq!(
            persistence::load_bundled(&path).unwrap().1.hash(),
            old_world.hash()
        );
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn focus_loss_and_escape_pause_while_preserving_country_and_map_context() {
        let content =
            Content::from_json(include_str!("../../../data/synthetic-test.json")).unwrap();
        let world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
        let ctx = egui::Context::default();
        let mut app = GameApp::from_context(&ctx, content, settings::Preferences::default());
        app.world = Some(world);
        app.selected = CountryId("BOR".into());
        app.map.camera.zoom = 3.0;
        app.map.camera.longitude = 40.0;
        app.tab = Tab::Policies;
        app.speed = 7;
        let _ = ctx.run(
            egui::RawInput {
                focused: false,
                ..Default::default()
            },
            |ctx| app.render(ctx),
        );
        assert_eq!(app.speed, 0);
        assert_eq!(app.playback_label(), "Paused");
        app.start_advance(DaySpan::ZERO, false);
        let _ = ctx.run(
            egui::RawInput {
                focused: true,
                events: vec![egui::Event::Key {
                    key: egui::Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }],
                ..Default::default()
            },
            |ctx| app.process_shortcuts(ctx, ctx.wants_keyboard_input()),
        );
        assert!(app.pending.as_ref().unwrap().is_stopping());
        assert_eq!(app.playback_label(), "Stopping at next day boundary");
        assert!(app.tab == Tab::Overview);
        assert_eq!(app.selected.0, "BOR");
        assert_eq!(app.map.camera.zoom, 3.0);
        assert_eq!(app.map.camera.longitude, 40.0);
    }
    #[test]
    fn inspector_requires_explicit_host_capability_even_for_a_modified_save() {
        let content = Content::bundled().unwrap();
        let mut world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        world
            .issue_developer(
                &content,
                CountryId("CHN".into()),
                DeveloperEdit {
                    field: DeveloperField::Tax,
                    value: 35,
                },
            )
            .unwrap();
        let expected = world.hash();
        let ctx = egui::Context::default();
        let mut app = GameApp::from_context(&ctx, content, settings::Preferences::default());
        assert!(!app.developer_mode);
        app.world = Some(world);
        app.selected = CountryId("CHN".into());
        app.tab = Tab::Inspector;
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1440.0, 940.0),
                )),
                ..Default::default()
            },
            |ctx| app.render(ctx),
        );
        let text = output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Text(text) => Some(text.galley.text()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("Developer inspection is disabled"));
        assert!(text.contains("DEVELOPER-MODIFIED"));
        assert!(!text.contains("live world truth"));
        assert!(!text.contains("Apply developer edit"));
        assert_eq!(app.world.unwrap().hash(), expected);
    }
    #[test]
    fn page_scroll_positions_are_independent_and_return_to_the_same_context() {
        let content = Content::from_json(include_str!(
            "../../../data/synthetic-income-bands-test.json"
        ))
        .unwrap();
        let world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
        let hash = world.hash();
        let ctx = egui::Context::default();
        let mut app = GameApp::from_context(&ctx, content, settings::Preferences::default());
        app.selected = world.player.clone();
        app.world = Some(world);
        app.tab = Tab::Treasury;
        let render = |app: &mut GameApp, time: f64, events: Vec<egui::Event>| {
            ctx.run(
                egui::RawInput {
                    focused: true,
                    time: Some(time),
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440.0, 940.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| app.render(ctx),
            )
        };
        let visible = |output: &egui::FullOutput, label: &str| {
            output.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()==label && s.clip_rect.contains(t.pos+t.galley.size()/2.0)))
        };
        render(&mut app, 0.0, vec![]);
        let initial = render(&mut app, 0.1, vec![]);
        assert!(visible(&initial, "Treasury & accounts"));
        render(
            &mut app,
            0.2,
            vec![
                egui::Event::PointerMoved(egui::pos2(1100.0, 450.0)),
                egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, -600.0),
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        render(&mut app, 0.4, vec![]);
        let scrolled = render(&mut app, 1.0, vec![]);
        assert!(!visible(&scrolled, "Treasury & accounts"));
        app.tab = Tab::Policies;
        let policy = render(&mut app, 2.0, vec![]);
        assert!(
            visible(&policy, "Policies & implementation"),
            "Treasury scrolling must not hide the new policy page's controls"
        );
        app.tab = Tab::Treasury;
        let returned = render(&mut app, 3.0, vec![]);
        assert!(
            !visible(&returned, "Treasury & accounts"),
            "Returning must preserve Treasury's own scroll position"
        );
        let foreign = CountryId("BOR".into());
        let heading = format!(
            "{} · published country report",
            app.content.country(&foreign).unwrap().name
        );
        app.selected = foreign;
        let country = render(&mut app, 4.0, vec![]);
        assert!(
            visible(&country, &heading),
            "A different country must open at its own report context"
        );
        app.selected = CountryId("AUR".into());
        let returned = render(&mut app, 5.0, vec![]);
        assert!(
            !visible(&returned, "Treasury & accounts"),
            "Returning from another country must preserve the original report position"
        );
        assert_eq!(app.world.unwrap().hash(), hash);
    }
    #[test]
    fn normal_foreign_institutions_do_not_expose_live_executive_profiles() {
        let content = Content::executive_identities_bundled().unwrap();
        let world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        for scale in [1.0, 1.4] {
            let ctx = egui::Context::default();
            ctx.set_zoom_factor(scale);
            let mut app =
                GameApp::from_context(&ctx, content.clone(), settings::Preferences::default());
            app.world = Some(world.clone());
            app.tab = Tab::Politics;
            assert!(!app.developer_mode);
            for (country, own) in [("GBR", true), ("CHN", false)] {
                app.selected = CountryId(country.into());
                let output = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1440.0 / scale, 940.0 / scale),
                        )),
                        ..Default::default()
                    },
                    |ctx| app.render(ctx),
                );
                let labels = output
                    .shapes
                    .iter()
                    .filter_map(|shape| match &shape.shape {
                        egui::Shape::Text(text) => Some(text.galley.text()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                assert_eq!(labels.contains("Executive authority"), own, "{labels}");
                assert_eq!(labels.contains("Past governments"), own, "{labels}");
                assert_eq!(app.world.as_ref().unwrap(), &world);
            }
        }
    }

    #[test]
    fn modeled_institution_views_are_owner_only_at_two_scales() {
        let content = Content::governing_institutions_bundled().unwrap();
        let world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        for scale in [1.0, 1.4] {
            let ctx = egui::Context::default();
            ctx.set_zoom_factor(scale);
            let mut app =
                GameApp::from_context(&ctx, content.clone(), settings::Preferences::default());
            app.world = Some(world.clone());
            app.tab = Tab::Politics;
            assert!(!app.developer_mode);
            for (country, own) in [("GBR", true), ("CHN", false)] {
                app.selected = CountryId(country.into());
                let output = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1440.0 / scale, 940.0 / scale),
                        )),
                        ..Default::default()
                    },
                    |ctx| app.render(ctx),
                );
                let labels = output
                    .shapes
                    .iter()
                    .filter_map(|shape| match &shape.shape {
                        egui::Shape::Text(text) => Some(text.galley.text()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                assert_eq!(labels.contains("Governing institutions"), own, "{labels}");
                assert_eq!(labels.contains("National legislature"), own, "{labels}");
                assert_eq!(app.world.as_ref().unwrap(), &world);
            }
        }
    }

    #[test]
    fn every_screen_renders_at_compact_and_scaled_sizes_without_mutating_campaign() {
        for (content, own, foreign) in [
            (Content::bundled().unwrap(), "GBR", "CHN"),
            (
                Content::from_json(include_str!("../../../data/synthetic-dated-test.json"))
                    .unwrap(),
                "AUR",
                "BOR",
            ),
            (
                Content::from_json(include_str!("../../../data/synthetic-market-test.json"))
                    .unwrap(),
                "AUR",
                "BOR",
            ),
            (
                Content::from_json(include_str!(
                    "../../../data/synthetic-constitution-test.json"
                ))
                .unwrap(),
                "AUR",
                "BOR",
            ),
            (
                Content::from_json(include_str!(
                    "../../../data/synthetic-undertakings-test.json"
                ))
                .unwrap(),
                "AUR",
                "BOR",
            ),
            (
                Content::from_json(include_str!(
                    "../../../data/synthetic-fiscal-plans-test.json"
                ))
                .unwrap(),
                "AUR",
                "BOR",
            ),
            (
                Content::from_json(include_str!(
                    "../../../data/synthetic-income-bands-test.json"
                ))
                .unwrap(),
                "AUR",
                "BOR",
            ),
        ] {
            let mut world = World::new(&content, CountryId(own.into()), 17).unwrap();
            world
                .advance(&content, sim_core::DaySpan::new(360))
                .unwrap();
            let expected = world.hash();
            for scale in [1.0, 1.4] {
                let ctx = egui::Context::default();
                let mut app =
                    GameApp::from_context(&ctx, content.clone(), settings::Preferences::default());
                app.developer_mode = true;
                ctx.set_zoom_factor(scale);
                for selected in [None, Some(own), Some(foreign)] {
                    app.world = selected.map(|_| world.clone());
                    app.selected = CountryId(selected.unwrap_or(own).into());
                    for tab in [
                        Tab::Overview,
                        Tab::Country,
                        Tab::Policies,
                        Tab::Society,
                        Tab::Treasury,
                        Tab::Analysis,
                        Tab::Politics,
                        Tab::Chronicle,
                        Tab::Guide,
                        Tab::Guide,
                        Tab::Settings,
                        Tab::Inspector,
                    ] {
                        app.tab = tab;
                        if tab == Tab::Guide {
                            app.help.reference = !app.help.reference;
                        }
                        let input = egui::RawInput {
                            screen_rect: Some(egui::Rect::from_min_size(
                                egui::Pos2::ZERO,
                                egui::vec2(1280.0 / scale, 800.0 / scale),
                            )),
                            focused: true,
                            ..Default::default()
                        };
                        let output = ctx.run(input, |ctx| app.render(ctx));
                        assert!(!output.shapes.is_empty());
                        assert!(
                            output
                                .shapes
                                .iter()
                                .all(|shape| shape.clip_rect.is_finite())
                        );
                        if let Some(w) = &app.world {
                            assert_eq!(w.hash(), expected);
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn load_shortcut_uses_text_edited_in_the_same_frame() {
        let content = Content::bundled().unwrap();
        let world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        let dir = std::env::temp_dir().join(format!(
            "geosim-ui-key-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("wanted.json");
        let mut wanted = world.clone();
        wanted.advance(&content, sim_core::DaySpan::new(2)).unwrap();
        persistence::save(&path, &wanted, &content).unwrap();
        let ctx = egui::Context::default();
        let mut app = GameApp::from_context(&ctx, content, settings::Preferences::default());
        app.world = Some(world);
        app.save_path = dir.join("old.json").display().to_string();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1440.0, 940.0));
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(screen),
                focused: true,
                ..Default::default()
            },
            |ctx| app.render(ctx),
        );
        editor_shortcut_focus(&ctx, &mut app, 1.0, "Campaign");
        ctx.memory_mut(|memory| memory.request_focus(egui::Id::new("campaign_save_path")));
        let control = egui::Modifiers {
            ctrl: true,
            command: true,
            ..Default::default()
        };
        let input = egui::RawInput {
            screen_rect: Some(screen),
            focused: true,
            events: vec![
                egui::Event::Key {
                    key: egui::Key::A,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: control,
                },
                egui::Event::Text(path.display().to_string()),
                egui::Event::Key {
                    key: egui::Key::F9,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| app.render(ctx));
        assert_eq!(app.save_path, path.display().to_string());
        assert_eq!(app.world.as_ref().unwrap().hash(), wanted.hash());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn reference_records_search_confirmation_clear_and_back_preserve_world_and_input_at_two_scales()
    {
        let content = Content::bookmark_identities_bundled().unwrap();
        let mut world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        world.advance(&content, DaySpan::new(61)).unwrap();
        let before = persistence::encode(&world, &content).unwrap();
        for scale in [1.0, 1.4] {
            let ctx = egui::Context::default();
            let mut app =
                GameApp::from_context(&ctx, content.clone(), settings::Preferences::default());
            ctx.set_zoom_factor(scale);
            app.world = Some(world.clone());
            app.selected = world.player.clone();
            app.tab = Tab::Guide;
            app.help.reference = true;
            app.map.camera = map::Camera {
                longitude: 11.6,
                latitude: 48.2,
                zoom: 8.,
            };
            let camera = app.map.camera;
            let render = |app: &mut GameApp, events: Vec<egui::Event>| {
                ctx.run(
                    egui::RawInput {
                        focused: true,
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1440. / scale, 940. / scale),
                        )),
                        events,
                        ..Default::default()
                    },
                    |ctx| app.render(ctx),
                )
            };
            let text = |output: &egui::FullOutput| {
                output
                    .shapes
                    .iter()
                    .filter_map(|shape| match &shape.shape {
                        egui::Shape::Text(text) => Some(text.galley.text()),
                        _ => None,
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            let click = |app: &mut GameApp, label: &str| {
                let output = render(app, vec![]);
                let point = output
                    .shapes
                    .iter()
                    .find_map(|shape| match &shape.shape {
                        egui::Shape::Text(text) if text.galley.text() == label => {
                            let point = text.pos + text.galley.size() / 2.;
                            shape.clip_rect.contains(point).then_some(point)
                        }
                        _ => None,
                    })
                    .unwrap_or_else(|| {
                        panic!("Visible {label} missing at {scale}: {}", text(&output))
                    });
                for pressed in [true, false] {
                    render(
                        app,
                        vec![
                            egui::Event::PointerMoved(point),
                            egui::Event::PointerButton {
                                pos: point,
                                button: egui::PointerButton::Primary,
                                pressed,
                                modifiers: egui::Modifiers::NONE,
                            },
                        ],
                    );
                }
            };
            render(&mut app, vec![]);
            render(&mut app, vec![]);
            click(
                &mut app,
                "Search rules, names, parties or stable references",
            );
            let key = |key, pressed| egui::Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            };
            let confirm = |value: &str| {
                vec![
                    key(egui::Key::N, true),
                    egui::Event::Text(value.into()),
                    key(egui::Key::N, false),
                    key(egui::Key::Enter, true),
                    key(egui::Key::Enter, false),
                ]
            };
            let output = render(&mut app, confirm("Francois Hollande"));
            assert!(
                app.pending.is_none(),
                "Reference input must not start time advancement"
            );
            assert_eq!(app.speed, 0);
            assert!(ctx.wants_keyboard_input());
            assert!(text(&output).contains("François Hollande"));
            assert!(text(&output).contains("3 matching entries"));
            click(&mut app, "Open relevant screen");
            assert_eq!(app.selected.0, "FRA");
            assert!(app.tab == Tab::Politics);
            click(&mut app, "Back");
            assert_eq!(app.selected.0, "GBR");
            assert!(app.tab == Tab::Guide && app.help.reference);
            let output = render(&mut app, vec![]);
            assert!(text(&output).contains("3 matching entries"));
            assert_eq!(app.map.camera, camera);
            click(&mut app, "Clear search");
            assert!(ctx.wants_keyboard_input());
            render(&mut app, confirm("N"));
            assert!(app.pending.is_none());
            assert_eq!(app.speed, 0);
            assert_eq!(app.selected, world.player);
            assert_eq!(
                persistence::encode(app.world.as_ref().unwrap(), &content).unwrap(),
                before
            );
        }
    }
    #[test]
    fn household_overflow_scrollbar_reaches_last_columns_and_returns_without_orders_at_two_scales()
    {
        let mut content =
            Content::from_json(include_str!("../../../data/synthetic-test.json")).unwrap();
        content.countries[0].population = Population(1_000_003);
        let mut world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
        world.advance(&content, DaySpan::new(61)).unwrap();
        let before = persistence::encode(&world, &content).unwrap();
        for scale in [1.0, 1.4] {
            let ctx = egui::Context::default();
            let mut app =
                GameApp::from_context(&ctx, content.clone(), settings::Preferences::default());
            ctx.set_zoom_factor(scale);
            app.world = Some(world.clone());
            app.selected = world.player.clone();
            app.tab = Tab::Society;
            let render = |app: &mut GameApp, time, events: Vec<egui::Event>| {
                ctx.run(
                    egui::RawInput {
                        focused: true,
                        time: Some(time),
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1440. / scale, 940. / scale),
                        )),
                        events,
                        ..Default::default()
                    },
                    |ctx| app.render(ctx),
                )
            };
            let visible = |output: &egui::FullOutput, label: &str| {
                output.shapes.iter().any(|shape|matches!(&shape.shape,egui::Shape::Text(text) if text.galley.text()==label&&shape.clip_rect.contains_rect(text.galley.rect.translate(text.pos.to_vec2()))))
            };
            let drawer = scroll_to(&ctx, &mut app, scale, "Household accounts");
            for pressed in [true, false] {
                editor_shortcut_frame(
                    &ctx,
                    &mut app,
                    scale,
                    vec![
                        egui::Event::PointerMoved(drawer),
                        egui::Event::PointerButton {
                            pos: drawer,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                );
            }
            for _ in 0..30 {
                editor_shortcut_frame(&ctx, &mut app, scale, vec![]);
            }
            scroll_to(&ctx, &mut app, scale, "Asset-owning households");
            scroll_to(&ctx, &mut app, scale, "Income/basket compares");
            let start = ctx.input(|i| i.time);
            let initial = render(&mut app, start + 0.5, vec![]);
            assert!(visible(&initial, "Population"));
            // A panel wide enough for the whole table needs no scrollbar.
            if scale == 1.4 {
                assert!(!visible(&initial, "Arrears m"));
            }
            if !visible(&initial, "Arrears m") {
                let last_row = initial
                    .shapes
                    .iter()
                    .rev()
                    .find_map(|shape| match &shape.shape {
                        egui::Shape::Text(text)
                            if text.galley.text() == "Asset-owning households" =>
                        {
                            Some(text.pos.y + text.galley.size().y)
                        }
                        _ => None,
                    })
                    .unwrap();
                let notes = initial
                    .shapes
                    .iter()
                    .find_map(|shape| match &shape.shape {
                        egui::Shape::Text(text)
                            if text.galley.text().starts_with("Income/basket compares") =>
                        {
                            Some(text.pos.y)
                        }
                        _ => None,
                    })
                    .unwrap();
                let track = initial
                    .shapes
                    .iter()
                    .filter_map(|shape| match &shape.shape {
                        egui::Shape::Rect(rect)
                            if rect.rect.top() >= last_row
                                && rect.rect.bottom() <= notes
                                && rect.rect.height() >= 6.
                                && rect.rect.height() <= 18.
                                && rect.rect.width() > 200. =>
                        {
                            Some(rect.rect)
                        }
                        _ => None,
                    })
                    .max_by(|a, b| a.width().total_cmp(&b.width()))
                    .expect("Overflow has a visible mouse scrollbar even without hover");
                let drag = |app: &mut GameApp, start, end, time| {
                    render(
                        app,
                        time,
                        vec![
                            egui::Event::PointerMoved(start),
                            egui::Event::PointerButton {
                                pos: start,
                                button: egui::PointerButton::Primary,
                                pressed: true,
                                modifiers: egui::Modifiers::NONE,
                            },
                        ],
                    );
                    render(app, time + 0.1, vec![egui::Event::PointerMoved(end)]);
                    render(
                        app,
                        time + 0.2,
                        vec![egui::Event::PointerButton {
                            pos: end,
                            button: egui::PointerButton::Primary,
                            pressed: false,
                            modifiers: egui::Modifiers::NONE,
                        }],
                    );
                };
                let left = egui::pos2(track.left() + 12., track.center().y);
                let right = egui::pos2(track.right() - 12., track.center().y);
                drag(&mut app, left, right, start + 0.6);
                let end = render(&mut app, start + 1.0, vec![]);
                for label in ["Food %", "Approval %", "Arrears m"] {
                    assert!(visible(&end, label), "{label} stays reachable at {scale}");
                }
                drag(&mut app, right, left, start + 1.1);
            }
            let returned = render(&mut app, start + 1.5, vec![]);
            assert!(visible(&returned, "Population"));
            assert_eq!(app.selected, world.player);
            assert!(app.pending.is_none());
            assert_eq!(app.speed, 0);
            assert_eq!(
                persistence::encode(app.world.as_ref().unwrap(), &content).unwrap(),
                before
            );
        }
    }
    #[test]
    fn inspection_history_buttons_keys_branches_and_load_preserve_campaign_at_two_scales() {
        let content = Content::bundled().unwrap();
        let world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        let before = persistence::encode(&world, &content).unwrap();
        let dir = std::env::temp_dir().join(format!("geosim-navigation-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("unchanged.json");
        std::fs::write(&path, &before).unwrap();
        for scale in [1.0, 1.4] {
            let ctx = egui::Context::default();
            let mut app =
                GameApp::from_context(&ctx, content.clone(), settings::Preferences::default());
            ctx.set_zoom_factor(scale);
            app.world = Some(world.clone());
            app.selected = world.player.clone();
            app.map.camera = map::Camera {
                longitude: 20.,
                latitude: 10.,
                zoom: 2.0,
            };
            let first_map = app.map.view();
            let render = |app: &mut GameApp, events: Vec<egui::Event>| {
                ctx.run(
                    egui::RawInput {
                        focused: true,
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1440. / scale, 940. / scale),
                        )),
                        events,
                        ..Default::default()
                    },
                    |ctx| app.render(ctx),
                )
            };
            let click = |app: &mut GameApp, label: &str| {
                let output = render(app, vec![]);
                let point = output
                    .shapes
                    .iter()
                    .find_map(|shape| match &shape.shape {
                        egui::Shape::Text(text) if text.galley.text() == label => {
                            let point = text.pos + text.galley.size() / 2.;
                            shape.clip_rect.contains(point).then_some(point)
                        }
                        _ => None,
                    })
                    .unwrap_or_else(|| panic!("visible {label} missing at {scale}"));
                for pressed in [true, false] {
                    render(
                        app,
                        vec![
                            egui::Event::PointerMoved(point),
                            egui::Event::PointerButton {
                                pos: point,
                                button: egui::PointerButton::Primary,
                                pressed,
                                modifiers: egui::Modifiers::NONE,
                            },
                        ],
                    );
                }
            };
            render(&mut app, vec![]);
            render(&mut app, vec![]);
            assert!(!app.navigation.can_back());
            click(&mut app, "Find division");
            let key = |key, modifiers| egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            };
            render(
                &mut app,
                vec![
                    egui::Event::Text("Bavaria".into()),
                    key(egui::Key::Enter, egui::Modifiers::NONE),
                ],
            );
            render(&mut app, vec![]);
            assert_eq!(app.selected.0, "DEU");
            let division_map = app.map.view();
            click(&mut app, "Policies");
            click(&mut app, "Campaign");
            let save_path = app.save_path.clone();
            click(&mut app, &save_path);
            render(
                &mut app,
                vec![key(egui::Key::ArrowLeft, egui::Modifiers::ALT)],
            );
            assert!(
                app.tab == Tab::Policies,
                "History shortcuts must leave focused text editors alone"
            );
            assert_eq!(app.selected.0, "DEU");
            egui::Popup::close_all(&ctx);
            click(&mut app, "Campaign");
            click(&mut app, "Return to my country");
            assert_eq!(app.selected.0, "GBR");
            egui::Popup::close_all(&ctx);
            click(&mut app, "Back");
            assert_eq!(app.selected.0, "DEU");
            assert!(app.tab == Tab::Policies);
            click(&mut app, "Back");
            assert_eq!(app.selected.0, "DEU");
            assert!(app.tab == Tab::Overview);
            assert!(app.map.view() == division_map);
            click(&mut app, "Back");
            assert_eq!(app.selected.0, "GBR");
            assert!(app.map.view() == first_map);
            click(&mut app, "Forward");
            assert_eq!(app.selected.0, "DEU");
            assert!(app.map.view() == division_map);
            render(
                &mut app,
                vec![key(egui::Key::ArrowLeft, egui::Modifiers::ALT)],
            );
            assert_eq!(app.selected.0, "GBR");
            assert!(app.navigation.can_forward());
            click(&mut app, "Treasury");
            assert!(!app.navigation.can_forward());
            assert_eq!(
                persistence::encode(app.world.as_ref().unwrap(), &content).unwrap(),
                before
            );
            // Successful campaign replacement cannot expose a prior campaign's inspection route.
            app.save_path = path.to_string_lossy().into_owned();
            app.load();
            render(&mut app, vec![]);
            assert!(!app.navigation.can_back() && !app.navigation.can_forward());
            assert_eq!(
                persistence::encode(app.world.as_ref().unwrap(), &content).unwrap(),
                before
            );
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn division_reference_confirmation_keeps_time_shortcuts_in_the_editor_at_two_scales() {
        let content = Content::bundled().unwrap();
        let world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        let before = persistence::encode(&world, &content).unwrap();
        for scale in [1.0, 1.4] {
            let ctx = egui::Context::default();
            ctx.set_zoom_factor(scale);
            let mut app =
                GameApp::from_context(&ctx, content.clone(), settings::Preferences::default());
            app.selected = world.player.clone();
            app.world = Some(world.clone());
            let render = |app: &mut GameApp, time: f64, events: Vec<egui::Event>| {
                ctx.run(
                    egui::RawInput {
                        focused: true,
                        time: Some(time),
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1440.0 / scale, 940.0 / scale),
                        )),
                        events,
                        ..Default::default()
                    },
                    |ctx| app.render(ctx),
                )
            };
            let output = render(&mut app, 0.0, vec![]);
            let point = output
                .shapes
                .iter()
                .find_map(|shape| {
                    if let egui::Shape::Text(text) = &shape.shape {
                        (text.galley.text() == "Find division")
                            .then_some(text.pos + text.galley.size() / 2.0)
                    } else {
                        None
                    }
                })
                .unwrap();
            for (time, pressed) in [(0.1, true), (0.2, false)] {
                render(
                    &mut app,
                    time,
                    vec![
                        egui::Event::PointerMoved(point),
                        egui::Event::PointerButton {
                            pos: point,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                );
            }
            assert!(ctx.wants_keyboard_input());
            let key = |key, pressed| egui::Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            };
            render(
                &mut app,
                0.3,
                vec![
                    key(egui::Key::N, true),
                    egui::Event::Text("Bavaria".into()),
                    key(egui::Key::N, false),
                    key(egui::Key::Enter, true),
                    key(egui::Key::Enter, false),
                ],
            );
            assert!(
                app.pending.is_none(),
                "Reference confirmation must not advance the campaign"
            );
            assert_eq!(app.speed, 0);
            assert_eq!(app.selected, CountryId("DEU".into()));
            assert_eq!(app.world.as_ref().unwrap().player, world.player);
            assert_eq!(
                persistence::encode(app.world.as_ref().unwrap(), &content).unwrap(),
                before
            );
        }
    }
    #[test]
    fn physical_reference_confirmation_and_clear_cannot_trigger_campaign_shortcuts() {
        let content = Content::bundled().unwrap();
        let world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        let before = world.hash();
        let ctx = egui::Context::default();
        let mut app = GameApp::from_context(&ctx, content, settings::Preferences::default());
        app.selected = world.player.clone();
        app.world = Some(world);
        let render = |app: &mut GameApp, time: f64, events: Vec<egui::Event>| {
            ctx.run(
                egui::RawInput {
                    focused: true,
                    time: Some(time),
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1440.0, 940.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| app.render(ctx),
            )
        };
        let output = render(&mut app, 0.0, vec![]);
        let p = output
            .shapes
            .iter()
            .find_map(|s| {
                if let egui::Shape::Text(t) = &s.shape {
                    (t.galley.text() == "Find lake / river")
                        .then_some(t.pos + t.galley.size() / 2.0)
                } else {
                    None
                }
            })
            .unwrap();
        for (time, pressed) in [(0.1, true), (0.2, false)] {
            render(
                &mut app,
                time,
                vec![
                    egui::Event::PointerMoved(p),
                    egui::Event::PointerButton {
                        pos: p,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
        }
        assert!(ctx.wants_keyboard_input());
        let key = |key, pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        render(
            &mut app,
            0.3,
            vec![
                key(egui::Key::N, true),
                egui::Event::Text("amazon".into()),
                key(egui::Key::N, false),
                key(egui::Key::Enter, true),
                key(egui::Key::Enter, false),
            ],
        );
        assert!(
            app.pending.is_none(),
            "confirming a text lookup must not request the next campaign event"
        );
        assert_eq!(app.speed, 0);
        assert_eq!(app.selected, CountryId("GBR".into()));
        assert_eq!(app.world.as_ref().unwrap().hash(), before);
        // Clearing/filtering is an editor action, not an instruction to dismiss the popup.
        let focused = app.map.camera;
        let output = render(&mut app, 0.4, vec![]);
        let point = |output: &egui::FullOutput, label: &str| {
            output
                .shapes
                .iter()
                .find_map(|s| {
                    if let egui::Shape::Text(t) = &s.shape {
                        (t.galley.text() == label).then_some(t.pos + t.galley.size() / 2.0)
                    } else {
                        None
                    }
                })
                .unwrap_or_else(|| panic!("missing {label}"))
        };
        let p = point(&output, "Find lake / river");
        for (time, pressed) in [(0.5, true), (0.6, false)] {
            render(
                &mut app,
                time,
                vec![
                    egui::Event::PointerMoved(p),
                    egui::Event::PointerButton {
                        pos: p,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
        }
        let output = render(&mut app, 0.7, vec![egui::Event::Text("river peace".into())]);
        let p = point(&output, "Clear");
        for (time, pressed) in [(0.8, true), (0.9, false)] {
            render(
                &mut app,
                time,
                vec![
                    egui::Event::PointerMoved(p),
                    egui::Event::PointerButton {
                        pos: p,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ],
            );
        }
        render(&mut app, 1.0, vec![]);
        let output = render(&mut app, 1.1, vec![]);
        point(&output, "Matches: 39");
        assert!(ctx.wants_keyboard_input());
        let output = render(
            &mut app,
            1.2,
            vec![
                key(egui::Key::N, true),
                key(egui::Key::Space, true),
                egui::Event::Text("not a listed feature".into()),
                key(egui::Key::N, false),
                key(egui::Key::Space, false),
                key(egui::Key::Enter, true),
                key(egui::Key::Enter, false),
            ],
        );
        point(&output, "No matching physical reference features.");
        assert!(app.pending.is_none());
        assert_eq!(app.speed, 0);
        assert_eq!(app.world.as_ref().unwrap().hash(), before);
        assert_eq!(app.map.camera, focused);
        assert_eq!(app.selected, CountryId("GBR".into()));
        let target = crate::hydrology::Hydrology::bundled()
            .matches("amazon")
            .remove(0);
        assert_eq!(app.map.camera.longitude, target.bounds.center().x);
        assert_eq!(app.map.camera.latitude, target.bounds.center().y);
    }
    #[test]
    fn social_checkbox_space_toggles_membership_without_starting_time() {
        fn click(ctx: &egui::Context, app: &mut GameApp, scale: f32, label: &str) {
            let pos = scroll_to(ctx, app, scale, label);
            for pressed in [true, false] {
                let _ = editor_shortcut_frame(
                    ctx,
                    app,
                    scale,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ],
                );
            }
        }
        let content = Content::from_json(include_str!(
            "../../../data/synthetic-overlapping-memberships-test.json"
        ))
        .unwrap();
        let world = World::new(&content, CountryId("AUR".into()), 17).unwrap();
        for scale in [1., 1.4] {
            let ctx = egui::Context::default();
            let mut app =
                GameApp::from_context(&ctx, content.clone(), settings::Preferences::default());
            ctx.set_zoom_factor(scale);
            app.world = Some(world.clone());
            app.selected = world.player.clone();
            app.tab = Tab::Society;
            for _ in 0..4 {
                let _ = editor_shortcut_frame(&ctx, &mut app, scale, vec![]);
            }
            click(&ctx, &mut app, scale, "Social groups & overlap");
            for _ in 0..4 {
                let _ = editor_shortcut_frame(&ctx, &mut app, scale, vec![]);
            }
            click(&ctx, &mut app, scale, "Employed residents");
            assert!(ctx.wants_keyboard_input());
            editor_shortcut_frame(
                &ctx,
                &mut app,
                scale,
                editor_shortcut_keys(egui::Key::Space, None, true),
            );
            scroll_to(
                &ctx,
                &mut app,
                scale,
                "Select at least one group to inspect overlap",
            );
            assert_eq!(app.speed, 0);
            assert!(app.pending.is_none());
            assert_eq!(app.world.as_ref().unwrap(), &world);
        }
    }
    #[test]
    fn statutory_policy_link_focuses_permission_and_back_preserves_the_draft_without_orders() {
        fn labels(output: &egui::FullOutput) -> String {
            output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) => Some(text.galley.text()),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join("\n")
        }
        fn click(ctx: &egui::Context, app: &mut GameApp, input: &egui::RawInput, label: &str) {
            for _ in 0..20 {
                let output = ctx.run(input.clone(), |ctx| app.render(ctx));
                if let Some(pos) = output.shapes.iter().find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.text() == label => {
                        let center = text.pos + text.galley.size() / 2.;
                        shape.clip_rect.contains(center).then_some(center)
                    }
                    _ => None,
                }) {
                    for pressed in [true, false] {
                        let mut next = input.clone();
                        next.events = vec![
                            egui::Event::PointerMoved(pos),
                            egui::Event::PointerButton {
                                pos,
                                button: egui::PointerButton::Primary,
                                pressed,
                                modifiers: Default::default(),
                            },
                        ];
                        let _ = ctx.run(next, |ctx| app.render(ctx));
                    }
                    return;
                }
                let mut next = input.clone();
                next.events = vec![
                    egui::Event::PointerMoved(egui::pos2(800., 400.)),
                    egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(0., -160.),
                        modifiers: Default::default(),
                    },
                ];
                let _ = ctx.run(next, |ctx| app.render(ctx));
                for _ in 0..4 {
                    let _ = ctx.run(input.clone(), |ctx| app.render(ctx));
                }
            }
            panic!("Missing visible {label}");
        }
        let content = Content::bundled().unwrap();
        let world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        for scale in [1., 1.4] {
            let ctx = egui::Context::default();
            let mut app =
                GameApp::from_context(&ctx, content.clone(), settings::Preferences::default());
            ctx.set_zoom_factor(scale);
            app.world = Some(world.clone());
            app.selected = world.player.clone();
            app.tab = Tab::Policies;
            app.policy = "services".into();
            app.value = 14;
            let input = egui::RawInput {
                focused: true,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1440. / scale, 1000. / scale),
                )),
                ..Default::default()
            };
            for _ in 0..4 {
                let _ = ctx.run(input.clone(), |ctx| app.render(ctx));
            }
            click(&ctx, &mut app, &input, "Open the law");
            assert!(app.tab == Tab::Politics);
            let mut output = ctx.run(input.clone(), |ctx| app.render(ctx));
            for _ in 0..4 {
                output = ctx.run(input.clone(), |ctx| app.render(ctx));
            }
            assert!(labels(&output).contains("High-service appropriation authority"));
            assert!(
                output.shapes.iter().any(|shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.text() == "Propose bill" =>
                        shape.clip_rect.contains(text.pos + text.galley.size() / 2.),
                    _ => false,
                }),
                "Focused law controls must be visible at scale {scale}"
            );
            click(&ctx, &mut app, &input, "Back");
            assert!(app.tab == Tab::Policies);
            assert_eq!((app.policy.as_str(), app.value), ("services", 14));
            assert_eq!(app.world.as_ref().unwrap(), &world);
            app.selected = CountryId("USA".into());
            for tab in [Tab::Policies, Tab::Politics, Tab::Treasury] {
                app.tab = tab;
                let output = ctx.run(input.clone(), |ctx| app.render(ctx));
                assert!(!labels(&output).contains("This needs a law first"));
                assert!(!labels(&output).contains("Open the law"));
            }
            app.tab = Tab::Policies;
            app.inspect_required_law(LawId("high_service_authority".into()));
            assert!(app.tab == Tab::Policies);
            assert_eq!(app.world.as_ref().unwrap(), &world);
        }
    }
}

#[cfg(test)]
mod industry_loading_tests {
    use super::*;

    fn frame(
        ctx: &egui::Context,
        app: &mut GameApp,
        scale: f32,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        ctx.run(
            egui::RawInput {
                focused: true,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1440. / scale, 940. / scale),
                )),
                events,
                ..Default::default()
            },
            |ctx| app.render(ctx),
        )
    }

    #[test]
    fn earlier_pack_load_replaces_unavailable_industry_selection_and_preserves_valid_drafts() {
        let industry = Content::industry_bundled().unwrap();
        for scale in [1., 1.4] {
            for older in [
                Content::production_bundled().unwrap(),
                Content::classic_bundled().unwrap(),
            ] {
                for (selection, value, expected) in [
                    ("industry_construction", 1, "energy"),
                    ("services", 10, "services"),
                ] {
                    let dir = std::env::temp_dir().join(format!(
                        "geosim-ui-industry-load-{}-{}-{}-{}",
                        std::process::id(),
                        scale,
                        older.rules,
                        selection
                    ));
                    std::fs::create_dir_all(&dir).unwrap();
                    let path = dir.join("campaign.json");
                    let old_world = World::new(&older, CountryId("GBR".into()), 17).unwrap();
                    persistence::save(&path, &old_world, &older).unwrap();
                    let original = std::fs::read(&path).unwrap();
                    let ctx = egui::Context::default();
                    let mut app = GameApp::from_context(
                        &ctx,
                        industry.clone(),
                        settings::Preferences::default(),
                    );
                    ctx.set_zoom_factor(scale);
                    app.bundled_catalog = true;
                    app.world = Some(World::new(&industry, CountryId("GBR".into()), 17).unwrap());
                    app.policy = selection.into();
                    app.value = value;
                    app.tab = Tab::Policies;
                    app.save_path = path.display().to_string();
                    app.load();
                    frame(&ctx, &mut app, scale, vec![]);
                    assert_eq!(app.content.hash(), older.hash());
                    assert_eq!(app.policy.as_str(), expected);
                    assert_eq!(app.value, value);
                    assert_eq!(app.world.as_ref().unwrap(), &old_world);
                    assert_eq!(std::fs::read(&path).unwrap(), original);
                    std::fs::remove_dir_all(dir).unwrap();
                }
            }
        }
    }

    #[test]
    fn earlier_backup_restore_replaces_industry_selection_before_render_and_preserves_originals() {
        let industry = Content::industry_bundled().unwrap();
        let older = Content::production_bundled().unwrap();
        for scale in [1., 1.4] {
            let dir = std::env::temp_dir().join(format!(
                "geosim-ui-industry-recovery-{}-{}",
                std::process::id(),
                scale
            ));
            std::fs::create_dir_all(&dir).unwrap();
            let primary = dir.join("campaign.json");
            let backup = primary.with_extension("json.bak");
            let old_world = World::new(&older, CountryId("GBR".into()), 17).unwrap();
            persistence::save(&backup, &old_world, &older).unwrap();
            let original_backup = std::fs::read(&backup).unwrap();
            let damaged = b"controlled damaged primary";
            std::fs::write(&primary, damaged).unwrap();
            let ctx = egui::Context::default();
            let mut app =
                GameApp::from_context(&ctx, industry.clone(), settings::Preferences::default());
            ctx.set_zoom_factor(scale);
            app.bundled_catalog = true;
            app.world = Some(World::new(&industry, CountryId("GBR".into()), 17).unwrap());
            app.policy = "industry_services".into();
            app.value = 1;
            app.tab = Tab::Policies;
            app.save_path = primary.display().to_string();
            app.inspect_recovery();
            frame(&ctx, &mut app, scale, vec![]);
            let output = frame(&ctx, &mut app, scale, vec![]);
            let point = output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Text(text)
                        if text.galley.text().starts_with("Restore Backup from ") =>
                    {
                        let rect = egui::Rect::from_min_size(text.pos, text.galley.size());
                        shape.clip_rect.contains_rect(rect).then_some(rect.center())
                    }
                    _ => None,
                })
                .expect("Reviewed older backup must offer a visible restore action");
            for pressed in [true, false] {
                frame(
                    &ctx,
                    &mut app,
                    scale,
                    vec![
                        egui::Event::PointerMoved(point),
                        egui::Event::PointerButton {
                            pos: point,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                );
            }
            assert_eq!(app.content.hash(), older.hash());
            assert_eq!(app.policy.as_str(), "energy");
            assert_eq!(app.value, 1);
            assert_eq!(app.world.as_ref().unwrap(), &old_world);
            assert!(app.recovery.is_empty());
            assert!(app.status.contains("Recovered snapshot"));
            assert_eq!(std::fs::read(&primary).unwrap(), original_backup);
            assert_eq!(std::fs::read(&backup).unwrap(), original_backup);
            assert!(std::fs::read_dir(&dir).unwrap().any(|entry| {
                std::fs::read(entry.unwrap().path()).is_ok_and(|bytes| bytes == damaged)
            }));
            std::fs::remove_dir_all(dir).unwrap();
        }
    }
}
