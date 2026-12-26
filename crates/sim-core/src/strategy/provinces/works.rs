//! Roads, ports and power lines: they cost first, disturb while they are built, and
//! pay back slowly as goods, trade and power flow more freely and the mood improves.
use super::*;
use crate::strategy::economy_nature::{GRID_POWER, PORT_TRADE};
use crate::strategy::views::target_name;

/// Stages of each kind of work a province can take.
pub const PROVINCE_STAGES: i32 = 3;
/// Projects one government can run at once, whoever pays.
pub const PROVINCE_WORKS: usize = 3;
/// Days before an unanswered setback settles itself by waiting.
pub const SETBACK_DAYS: u32 = 60;
const SETBACK_CHANCE: i32 = 35;

simple_enum!(
    /// What can be built in a province.
    ProvinceWork {
        Rail => "Roads and railways",
        Port => "Port",
        Grid => "Power grid",
    }
);
impl ProvinceWork {
    /// Points of infrastructure one stage adds.
    pub fn gain(self) -> i32 {
        match self {
            Self::Rail => 7,
            Self::Port => 4,
            Self::Grid => 4,
        }
    }
    /// Percent more business whose goods the ways of the province can carry. AUTHORED.
    pub fn carries(self) -> i32 {
        match self {
            Self::Rail => 12,
            Self::Port => 5,
            Self::Grid => 0,
        }
    }
    fn days(self) -> i64 {
        match self {
            Self::Rail => 900,
            Self::Port => 720,
            Self::Grid => 540,
        }
    }
    pub fn about(self) -> &'static str {
        match self {
            Self::Rail => "Main roads and railways: the best all-round help for a province",
            Self::Port => "Deeper berths and cranes: more trade for the whole country",
            Self::Grid => "Power stations and lines: more electricity for homes and industry",
        }
    }
}
simple_enum!(
    /// What can go wrong on a large building site.
    ProvinceTrouble {
        Ground => "Bad ground",
        Court => "Residents go to court",
        Strike => "Builders walk out",
        Budget => "Costs run over",
    }
);
impl ProvinceTrouble {
    pub fn text(self) -> &'static str {
        match self {
            Self::Ground => "Surveyors missed water and loose rock under the route.",
            Self::Court => "Families along the route want a longer way round, or more money.",
            Self::Strike => "Crews want better pay before they pick up their tools again.",
            Self::Budget => "Steel and concrete cost more than the contract allowed for.",
        }
    }
}
simple_enum!(ProvinceAnswer {
    Pay => "Pay to fix it",
    Wait => "Take the time",
    Cut => "Build it smaller",
});
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProvinceProject {
    pub id: u64,
    pub province: String,
    pub work: ProvinceWork,
    /// Who ruled the province when work began.
    pub host: String,
    pub payer: CountryId,
    /// Present when a foreign government builds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terms: Option<ProvinceTerms>,
    pub done: u32,
    pub days: u32,
    pub paid: i64,
    /// Work stops until somebody answers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trouble: Option<(ProvinceTrouble, CampaignDay)>,
    /// The one roll of the dice each site gets has been made.
    #[serde(default)]
    pub tested: bool,
    /// Half the benefit, after a cheaper redesign.
    #[serde(default)]
    pub smaller: bool,
}
impl ProvinceProject {
    pub fn percent(&self) -> i32 {
        (self.done * 100 / self.days.max(1)) as i32
    }
    pub fn gain(&self) -> i32 {
        if self.smaller {
            self.work.gain() / 2
        } else {
            self.work.gain()
        }
    }
}
impl World {
    pub fn province_projects<'a>(
        &'a self,
        holder: &'a str,
    ) -> impl Iterator<Item = &'a ProvinceProject> + 'a {
        self.st()
            .provinces
            .projects
            .iter()
            .filter(move |w| self.st().province_holder(&w.province) == Some(holder))
    }
    /// Price of the next stage, in millions.
    pub fn province_work_cost(&self, content: &Content, id: &str, work: ProvinceWork) -> i64 {
        let Some(p) = self.st().province(id) else {
            return 0;
        };
        let share = match work {
            ProvinceWork::Rail => 100,
            ProvinceWork::Port => 75,
            ProvinceWork::Grid => 85,
        };
        let base = match province_profile(id) {
            Some(profile) => self.bps(content, &profile.country, 60 + profile.economy) / 10,
            // Smaller states: a port in a large one costs what a small power spends.
            None => {
                let weight = content
                    .strategy
                    .as_ref()
                    .and_then(|s| s.minor(id))
                    .map_or(1, |m| i64::from(m.weight));
                250 * weight
            }
        };
        let stage = i64::from(p.stages[work as usize]);
        (base * share / 100 * (2 + stage) / 2).max(1)
    }
    pub(super) fn province_work_days(
        &self,
        content: &Content,
        id: &str,
        work: ProvinceWork,
    ) -> u32 {
        let host = CountryId(self.st().province_holder(id).unwrap_or(id).into());
        let speed = if self.st().nations.contains_key(&host) {
            i64::from(self.build_speed(content, &host))
        } else {
            0
        };
        (work.days() * 100 / (100 + speed).max(50)).max(360) as u32
    }
    /// Reasons a stage cannot be started here at all, whoever pays.
    pub(super) fn province_work_refusal(
        &self,
        content: &Content,
        id: &str,
        work: ProvinceWork,
    ) -> Result<(), String> {
        let state = self.st();
        let p = state.province(id).ok_or("Unknown province.")?;
        let place = self.province_name(content, id);
        if work == ProvinceWork::Port && !province_has_coast(id) {
            return Err(format!("{place} has no coast for a port."));
        }
        if p.stages[work as usize] >= PROVINCE_STAGES {
            return Err(format!("{place} already has the best there is."));
        }
        if state.provinces.projects.iter().any(|w| w.province == id) {
            return Err(format!(
                "One project at a time: {place} is already building."
            ));
        }
        if self.province_projects(&p.holder).count() >= PROVINCE_WORKS {
            return Err(format!(
                "{} already has {PROVINCE_WORKS} such projects under way.",
                target_name(content, &p.holder)
            ));
        }
        if self.occupied_provinces().contains_key(id) {
            return Err(format!("{place} is under enemy occupation."));
        }
        if self.rebel_provinces().contains_key(id) {
            return Err(format!("{place} is in rebel hands."));
        }
        Ok(())
    }
    pub(super) fn province_work_lines(
        &self,
        content: &Content,
        id: &str,
        work: ProvinceWork,
    ) -> Vec<String> {
        let mut out = vec![format!(
            "+{} infrastructure in {}",
            work.gain(),
            self.province_name(content, id)
        )];
        if work.carries() > 0 {
            out.push(format!(
                "Roads and railways carry {}% more goods to the market",
                work.carries()
            ));
        }
        match work {
            ProvinceWork::Rail => {}
            ProvinceWork::Port => out.push(format!(
                "+{PORT_TRADE}% to what the country's trade centres handle"
            )),
            ProvinceWork::Grid => {
                out.push(format!("+{GRID_POWER}% power stations in the province"));
            }
        }
        out.push("Businesses here make 2% less while the work goes on".into());
        if province_profile(id).is_none() {
            out.push("+4 stability when it opens".into());
        }
        out
    }
    pub(super) fn step_province_projects(&mut self, content: &Content) {
        if self.st().provinces.projects.is_empty() {
            return;
        }
        let day = self.day;
        let mut projects = std::mem::take(&mut self.st_mut().provinces.projects);
        let mut finished = vec![];
        let mut stuck = vec![];
        for w in &mut projects {
            if let Some((_, since)) = w.trouble {
                if day.units() >= since.units() + SETBACK_DAYS {
                    w.trouble = None;
                    w.days += 120;
                }
                continue;
            }
            w.done += 1;
            if !w.tested && w.percent() >= 40 {
                w.tested = true;
                if self.roll(&format!("province:{}", w.id), 100) < SETBACK_CHANCE {
                    let kind = ProvinceTrouble::ALL
                        [self.roll(&format!("province:kind:{}", w.id), 4) as usize];
                    w.trouble = Some((kind, day));
                    stuck.push(w.clone());
                }
            }
            if w.done >= w.days {
                finished.push(w.clone());
            }
        }
        projects.retain(|w| w.done < w.days);
        self.st_mut().provinces.projects = projects;
        for w in stuck {
            let (kind, _) = w.trouble.expect("trouble");
            if w.payer == self.player {
                let place = self.province_name(content, &w.province);
                let player = self.player.clone();
                self.event(
                    &player,
                    true,
                    format!(
                        "{} in {place}: {}. {} Choose how to go on.",
                        w.work.label(),
                        kind.label().to_lowercase(),
                        kind.text()
                    ),
                );
            }
        }
        for w in finished {
            self.finish_province_work(content, &w);
        }
    }
    fn finish_province_work(&mut self, content: &Content, w: &ProvinceProject) {
        self.open_ways(&w.province, w.work, w.smaller);
        let state = self.st_mut();
        let p = state
            .provinces
            .provinces
            .get_mut(&w.province)
            .expect("province");
        p.infrastructure = (p.infrastructure + w.gain()).min(100);
        let stage = &mut p.stages[w.work as usize];
        *stage = (*stage + 1).min(PROVINCE_STAGES);
        p.mood = (p.mood + 3).min(100);
        let holder = CountryId(p.holder.clone());
        if let Some(m) = state.minors.get_mut(&w.province) {
            m.stability = (m.stability + 4).min(95);
        }
        let place = self.province_name(content, &w.province);
        let text = format!(
            "{} opened in {place}: +{} infrastructure.",
            w.work.label(),
            w.gain()
        );
        self.event(&w.payer.clone(), false, text.clone());
        if holder != w.payer && self.st().nations.contains_key(&holder) {
            self.event(&holder, false, text);
        }
    }
}
