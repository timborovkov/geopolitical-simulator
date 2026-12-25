//! Saving without worry: dated autosaves, what a save holds, a question before
//! progress is lost, and what may stop the clock.
use super::*;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Newest autosaves kept for a campaign, and the January ones kept beyond them.
const RECENT: usize = 4;
const YEARLY: usize = 3;

/// What may stop a running clock. Letters and decisions always do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stops {
    News,
    #[default]
    Danger,
    Answers,
    /// Only for callers that count days themselves; never offered to the player.
    #[serde(skip)]
    Never,
}
impl Stops {
    pub const OFFERED: [Self; 3] = [Self::Danger, Self::Answers, Self::News];
    /// Campaigns under the older rules have no letters or crises to stop for.
    pub fn in_force(self, world: &World) -> Self {
        match self {
            Self::Never => self,
            _ if world.strategy.is_none() => Self::News,
            _ => self,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::News => "All important news",
            Self::Danger => "Decisions and danger",
            Self::Answers => "Only when I must answer",
            Self::Never => "Never",
        }
    }
    pub fn about(self) -> &'static str {
        match self {
            Self::News => {
                "Every important report, including laws, achievements and wars between others."
            }
            Self::Danger => {
                "Anything that needs an answer, and grave news about your own country: war, crises, strikes, elections, a fall of the government, unpaid bills."
            }
            Self::Answers => {
                "Letters and decisions that wait for your reply, and attempts to overthrow you."
            }
            Self::Never => "",
        }
    }
}
impl From<bool> for Stops {
    fn from(important: bool) -> Self {
        if important { Self::News } else { Self::Never }
    }
}
/// Compares each day with the one before while the clock runs.
pub struct Watch {
    stops: Stops,
    known: BTreeSet<String>,
    wars: BTreeSet<String>,
    reason: Option<String>,
}
impl Watch {
    pub fn new(stops: Stops, world: &World) -> Self {
        let stops = stops.in_force(world);
        Self {
            stops,
            known: pressing(stops, world),
            wars: wars(world),
            reason: None,
        }
    }
    /// Why the clock stopped, where no card or letter will tell.
    pub fn reason(&self) -> Option<String> {
        self.reason.clone()
    }
    /// True on a day the player asked to be stopped on.
    pub fn halts(&mut self, world: &World) -> bool {
        match self.stops {
            Stops::Never => false,
            Stops::News => world
                .events
                .iter()
                .any(|e| e.day == world.day && e.country == world.player && e.important),
            Stops::Danger | Stops::Answers => {
                let now = pressing(self.stops, world);
                let fresh: Vec<_> = now.difference(&self.known).cloned().collect();
                self.known = now;
                let wars = wars(world);
                let peace = self.wars.difference(&wars).next().is_some();
                self.wars = wars;
                let told = self.stops == Stops::Danger
                    && (peace
                        || world.events.iter().any(|e| {
                            e.day == world.day
                                && e.country == world.player
                                && e.important
                                && crate::notices::grave(&e.text)
                        }));
                self.reason = (!told && fresh.iter().all(|f| f == BILLS) && !fresh.is_empty())
                    .then(|| "The clock has stopped: the state cannot pay its bills.".into());
                told || !fresh.is_empty()
            }
        }
    }
}
const BILLS: &str = "bills";
fn wars(world: &World) -> BTreeSet<String> {
    let Some(state) = &world.strategy else {
        return BTreeSet::new();
    };
    let own = state.wars_of(&world.player);
    own.map(|w| format!("war {}", w.id)).collect()
}
fn pressing(stops: Stops, world: &World) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let Some(state) = &world.strategy else {
        return found;
    };
    if !matches!(stops, Stops::Danger | Stops::Answers) {
        return found;
    }
    found.extend(state.decisions.iter().map(|d| format!("decision {}", d.id)));
    found.extend(state.proposals.iter().map(|p| format!("proposal {}", p.id)));
    let offers = &state.statecraft.offers;
    found.extend(offers.iter().map(|o| format!("offer {}", o.id)));
    if world
        .politics_of(&world.player)
        .is_some_and(|p| p.upheaval.is_some())
    {
        found.insert("upheaval".into());
    }
    if stops == Stops::Danger {
        let me = &world.player;
        found.extend(wars(world));
        let crises = state.statecraft.crises.iter();
        found.extend(
            crises
                .filter(|c| c.side(me).is_some())
                .map(|c| format!("crisis {}", c.id)),
        );
        if world.player_country().arrears.0 > 0 {
            found.insert(BILLS.into());
        }
    }
    found
}

/// One file a month: the campaign's fixed name with the date written into it.
pub fn autosave_path(world: &World) -> PathBuf {
    dated(
        &persistence::autosave_path(world),
        &date(world.day),
        world.seed,
    )
}
fn dated(fixed: &Path, day: &str, seed: u64) -> PathBuf {
    let name = fixed.file_name().unwrap_or_default().to_string_lossy();
    let mut parts = name.splitn(3, '-');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(kind), Some(country), Some(rest)) => {
            // Two campaigns with the same country keep their own files.
            let rest = rest.strip_suffix(".json").unwrap_or(rest);
            fixed.with_file_name(format!("{kind}-{country}-{day}-{rest}-{seed:x}.json"))
        }
        _ => fixed.to_owned(),
    }
}
/// Country code and date written into an autosave's name.
fn inscription(name: &str) -> Option<(&str, &str)> {
    let rest = name.strip_prefix("autosave-")?;
    let (country, rest) = rest.split_once('-')?;
    let day = rest.get(..10)?;
    let shaped = day.bytes().enumerate().all(|(i, b)| match i {
        4 | 7 => b == b'-',
        _ => b.is_ascii_digit(),
    });
    shaped.then_some((country, day))
}
/// Removes the oldest autosaves of the campaign `written` belongs to. Files the
/// player named, and those of other campaigns, are never touched.
pub fn prune(written: &Path) {
    let Some(name) = written.file_name().and_then(|n| n.to_str()) else {
        return;
    };
    let Some((country, day)) = inscription(name) else {
        return;
    };
    let head = format!("autosave-{country}-");
    let tail = name[head.len() + day.len()..].to_owned();
    let folder = written.parent().unwrap_or(Path::new("."));
    let mut family: Vec<(std::time::SystemTime, String, PathBuf)> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let day = inscription(&name)?.1.to_owned();
            (name.starts_with(&head) && name.ends_with(&tail)).then_some((
                entry.metadata().ok()?.modified().ok()?,
                day,
                entry.path(),
            ))
        })
        .collect();
    family.sort_by(|a, b| b.cmp(a));
    let mut yearly = 0;
    for (_, day, path) in family.into_iter().skip(RECENT) {
        if day[5..].starts_with("01-") && yearly < YEARLY {
            yearly += 1;
            continue;
        }
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(path.with_extension("json.bak"));
    }
}

/// Country and day of a save, read without restoring the campaign.
fn peek(path: &Path) -> Option<(String, CampaignDay)> {
    #[derive(Deserialize)]
    struct Inside {
        player: CountryId,
        day: CampaignDay,
    }
    #[derive(Deserialize)]
    struct Outside {
        world: Inside,
    }
    // Loading checks the file properly; this only labels it.
    if std::fs::metadata(path).ok()?.len() > 32 * 1024 * 1024 {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let save: Outside = serde_json::from_slice(&bytes).ok()?;
    Some((save.world.player.0, save.world.day))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Question {
    /// Loading a file would replace a campaign with unsaved days.
    Load(PathBuf),
    /// The window is about to close.
    Quit,
}
type Moment = (CountryId, u32, usize);
#[derive(Default)]
pub struct Comfort {
    /// The state that is on disk, as far as this session knows.
    kept: Option<Moment>,
    question: Option<Question>,
    leaving: bool,
    problem: String,
    labels: BTreeMap<(PathBuf, std::time::SystemTime), Option<(String, CampaignDay)>>,
}
fn moment(world: &World) -> Moment {
    (world.player.clone(), world.day.units(), world.journal.len())
}
impl Comfort {
    pub fn keep(&mut self, world: &World) {
        self.kept = Some(moment(world));
    }
    pub fn asking(&self) -> bool {
        self.question.is_some()
    }
    /// Days or orders that no file holds. An untouched opening day is not progress.
    pub fn unsaved(&self, content: &Content, world: &World) -> bool {
        let opening = content.start_day().map_or(0, CampaignDay::units);
        let touched = world.day.units() > opening
            || world.journal.iter().any(|entry| {
                !entry.ai
                    && !matches!(
                        &entry.command.action,
                        Action::Strategy {
                            action: StrategyAction::Configure { .. }
                        }
                    )
            });
        touched && self.kept != Some(moment(world))
    }
    /// "Germany · 1 July 2000" for a save in the list.
    pub fn describe(&mut self, content: &Content, entry: &menu::SaveEntry) -> Option<String> {
        let key = (entry.path.clone(), entry.modified);
        let found = self
            .labels
            .entry(key)
            .or_insert_with(|| peek(&entry.path))
            .clone();
        found.map(|(country, day)| {
            format!(
                "{} · {}",
                grand::name_of(content, &country),
                theme::long_date(day)
            )
        })
    }
}

impl GameApp {
    /// Loads at once when nothing would be lost, and asks first otherwise.
    pub(crate) fn request_load(&mut self, path: PathBuf) {
        if !path.exists() {
            self.pause();
            self.status =
                "There is no saved campaign here yet. Save first, or browse your saves.".into();
            return;
        }
        let risky = self
            .world
            .as_ref()
            .is_some_and(|w| self.guidance.comfort.unsaved(&self.content, w));
        if risky && self.pending.is_none() {
            self.pause();
            self.guidance.comfort.question = Some(Question::Load(path));
        } else {
            self.load_file(path);
        }
    }
    /// Writes a dated autosave now. The save path the player chose stays as it is.
    fn keep_copy(&mut self) -> Result<(), String> {
        self.finish_autosave();
        let Some(world) = &self.world else {
            return Ok(());
        };
        let path = autosave_path(world);
        std::fs::create_dir_all("saves").map_err(|e| e.to_string())?;
        persistence::save(&path, world, &self.content)?;
        prune(&path);
        self.guidance.comfort.keep(world);
        self.shell.saves = None;
        Ok(())
    }
    pub(super) fn comfort_questions(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested())
            && self.guidance.path.is_some()
            && !self.guidance.comfort.leaving
        {
            let risky = self
                .world
                .as_ref()
                .is_some_and(|w| self.guidance.comfort.unsaved(&self.content, w));
            if risky {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.pause();
                self.guidance.comfort.question = Some(Question::Quit);
            }
        }
        let Some(question) = self.guidance.comfort.question.clone() else {
            return;
        };
        let today = self
            .world
            .as_ref()
            .map_or_else(String::new, |w| theme::long_date(w.day));
        let (title, text, first, second) = match question {
            Question::Load(_) => (
                "Load another campaign?",
                format!("Your campaign stands at {today}, and its latest days are not saved."),
                "Save, then load",
                "Load without saving",
            ),
            Question::Quit => (
                "Leave the game?",
                format!("Your campaign stands at {today}, and its latest days are not saved."),
                "Save and quit",
                "Quit without saving",
            ),
        };
        let settled = self.pending.is_none();
        let mut answer = None;
        let modal = egui::Modal::new(Id::new("comfort_question"))
            .frame(theme::window_frame())
            .show(ctx, |ui| {
                ui.set_width(430.0);
                theme::on_material(ui, Vec2::splat(16.0), |ui| {
                    theme::section(ui, title);
                    ui.label(RichText::new(text).font(theme::body(15.0)).color(PARCHMENT));
                    ui.label(
                        RichText::new("A saved copy appears first in the list of campaigns.")
                            .font(theme::body(13.0))
                            .color(theme::MUTED),
                    );
                    if !self.guidance.comfort.problem.is_empty() {
                        ui.colored_label(theme::BAD, &self.guidance.comfort.problem);
                    }
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        if theme::primary_button(ui, settled, first).clicked() {
                            answer = Some(1);
                        }
                        if material::text_button(ui, settled, second, 14.0).clicked() {
                            answer = Some(2);
                        }
                        if material::text_button(ui, true, "Cancel", 14.0).clicked() {
                            answer = Some(0);
                        }
                    });
                });
            });
        if modal.should_close() {
            answer = Some(0);
        }
        let Some(answer) = answer else {
            return;
        };
        self.guidance.comfort.problem.clear();
        if answer == 1
            && let Err(error) = self.keep_copy()
        {
            self.guidance.comfort.problem = format!("The copy could not be saved: {error}");
            return;
        }
        self.guidance.comfort.question = None;
        if answer == 0 {
            return;
        }
        match question {
            Question::Load(path) => self.load_file(path),
            Question::Quit => {
                self.guidance.comfort.leaving = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
    /// What stops the clock, for the campaign menu.
    pub(crate) fn stop_choices(&mut self, ui: &mut egui::Ui) {
        ui.label(
            RichText::new("Stop the clock for")
                .font(theme::bold(12.5))
                .color(theme::MUTED),
        );
        for stops in Stops::OFFERED {
            ui.radio_value(&mut self.guidance.saved.stops, stops, stops.label())
                .on_hover_text(stops.about());
        }
        ui.label(
            RichText::new("Other news")
                .font(theme::bold(12.5))
                .color(theme::MUTED),
        );
        for (quiet, label, about) in [
            (
                false,
                "Passes by beside the map",
                "A few lines that fade after some seconds. Click one to open its page.",
            ),
            (
                true,
                "Only in the chronicle",
                "Nothing appears on the map. The chronicle keeps every report.",
            ),
        ] {
            ui.radio_value(&mut self.guidance.saved.quiet, quiet, label)
                .on_hover_text(about);
        }
    }
}
