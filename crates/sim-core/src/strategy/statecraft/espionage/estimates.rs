//! What a government knows of the others: coverage, estimates with a margin, reports.
//!
//! The player reads estimates and reports. Governments the player does not control
//! file nothing, but whether to fight they too decide on what their services believe:
//! see [`World::judged_strength`].
use super::*;

simple_enum!(
    /// A figure a service tries to establish.
    Subject {
        Army => "Army",
        Navy => "Navy",
        Air => "Air force",
        Readiness => "Readiness",
        Treasury => "Cash in the treasury",
    }
);
/// Figures as the service believes them, on the day it last had a proper look.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Dossier {
    pub day: CampaignDay,
    /// 0 through 100, on that day.
    pub confidence: i32,
    /// In `Subject::ALL` order; cash in millions.
    pub figures: [i64; 5],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Estimate {
    pub low: i64,
    pub high: i64,
    /// After allowing for age.
    pub confidence: i32,
    pub day: CampaignDay,
}
impl Estimate {
    pub fn exact(&self) -> bool {
        self.low == self.high
    }
    pub fn middle(&self) -> i64 {
        i64::midpoint(self.low, self.high)
    }
}
/// Fighting strength as one government believes it to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Strength {
    pub low: i32,
    pub high: i32,
    /// The figure plans are made with. It may be wrong, and the truth may lie outside
    /// the range.
    pub believed: i32,
    pub confidence: i32,
}
impl Strength {
    fn known(value: i32) -> Self {
        Self {
            low: value,
            high: value,
            believed: value,
            confidence: 100,
        }
    }
    /// "41", or "35 to 52" where the service is not sure.
    pub fn text(&self) -> String {
        if self.low == self.high {
            self.low.to_string()
        } else {
            format!("{} to {}", self.low, self.high)
        }
    }
}
/// How often a service forms a new view of an army it cannot see.
const REVIEW_DAYS: u32 = 180;
/// Contact at the front teaches more than any agent.
const CONTACT: i32 = 30;
/// Allies talk before they march, but promise more than they send.
const ALLIED_WORD: i32 = 85;
/// A confidence in words.
pub fn confidence_word(confidence: i32) -> &'static str {
    match confidence {
        ..25 => "a guess",
        25..45 => "thin",
        45..65 => "fair",
        65..85 => "good",
        _ => "near certain",
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ReportKind {
    /// What their cabinet means to do about you.
    Intends(Intention),
    Plot,
    Unrest,
    SplitCabinet,
    Mobilising,
    EmptyTreasury,
    /// They run agents in your country.
    SpiesHere,
}
impl ReportKind {
    pub fn title(&self) -> &'static str {
        match self {
            Self::Intends(Intention::Demand(_)) => "A demand in the making",
            Self::Intends(Intention::WouldSign(_)) => "An open door",
            Self::Intends(_) => "The mood of their cabinet",
            Self::Plot => "Whispers in the barracks",
            Self::Unrest => "Trouble in the streets",
            Self::SplitCabinet => "A split at the top",
            Self::Mobilising => "Leave cancelled",
            Self::EmptyTreasury => "An empty treasury",
            Self::SpiesHere => "Their agents here",
        }
    }
    /// Worth waking somebody for.
    pub fn urgent(&self) -> bool {
        matches!(
            self,
            Self::Intends(Intention::Demand(_) | Intention::Resolve { firm: true })
                | Self::Plot
                | Self::Mobilising
        )
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct IntelReport {
    pub day: CampaignDay,
    pub about: CountryId,
    pub kind: ReportKind,
    pub confidence: i32,
}
pub const MAX_REPORTS: usize = 14;
/// The same story about the same country is not told again before this.
const REPEAT_DAYS: u32 = 240;
/// Below this coverage nobody writes reports.
pub const REPORT_COVERAGE: i32 = 30;

/// Margin of error in percent.
fn margin(confidence: i32) -> i64 {
    i64::from((100 - confidence) * 45 / 100)
}
impl World {
    /// What `reader` believes a side can bring to bear, given what it really can.
    /// The error stays the same for half a year, so nobody can wait for a lucky guess
    /// of the day, and it shrinks with the coverage of the other country.
    pub fn judged_strength(
        &self,
        reader: &CountryId,
        leader: &CountryId,
        helpers: &[CountryId],
        truth: i32,
        in_contact: bool,
    ) -> Strength {
        let confidence = if leader != reader && !helpers.contains(reader) {
            (self.coverage(reader, leader) + if in_contact { CONTACT } else { 0 }).min(95)
        } else if helpers.is_empty() {
            return Strength::known(truth);
        } else {
            ALLIED_WORD
        };
        let wide = margin(confidence);
        let period = self.day.units() / REVIEW_DAYS;
        let dice = |what: &str, n: i64| {
            let key = format!("{}:{period}:{}:{}:{what}", self.seed, reader.0, leader.0);
            let h = crate::stable_hash(key.as_bytes());
            let mixed = (h ^ (h >> 29)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            i64::try_from((mixed >> 33) % n.unsigned_abs().max(1)).unwrap_or(0)
        };
        let mut off = dice("strength", 2 * wide + 1) - wide;
        off = if dice("strength:wrong", 100) < 10 {
            off * 3 / 2
        } else {
            off * 4 / 5
        };
        if self.has_asset(AssetKind::Deception, leader, reader) {
            off -= 25;
        }
        let part = |percent: i64| {
            i32::try_from(i64::from(truth) * percent.max(5) / 100)
                .unwrap_or(truth)
                .max(1)
        };
        let believed = part(100 + off);
        let around = |percent: i64| {
            i32::try_from(i64::from(believed) * percent / 100)
                .unwrap_or(believed)
                .max(1)
        };
        Strength {
            low: around(100 - wide),
            high: around(100 + wide).max(believed + 1),
            believed,
            confidence,
        }
    }
    /// Governments whose services share what they know with this one.
    pub fn intelligence_partners(&self, id: &CountryId) -> Vec<CountryId> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        let s = &state.statecraft;
        let mut list: Vec<CountryId> = s
            .treaties
            .iter()
            .filter(|t| t.binds(id) && t.receives(id).contains(&TreatyArticle::IntelligenceSharing))
            .map(|t| t.other(id).clone())
            .collect();
        list.extend(
            state
                .nations
                .keys()
                .filter(|m| *m != id && s.orgs.both(&id.0, &m.0, OrgArticle::SharedIntelligence))
                .cloned(),
        );
        list.sort();
        list.dedup();
        list
    }
    fn own_coverage(&self, owner: &CountryId, target: &CountryId) -> Vec<(String, i32)> {
        use ServiceBranch as B;
        let state = self.st();
        let mut parts = vec![
            ("Newspapers, trade figures, yearbooks".to_owned(), 14),
            (
                "Your network there".into(),
                self.network(owner, target)
                    .map_or(0, |n| n.strength * 2 / 5),
            ),
            (
                "Your signals branch".into(),
                self.branch_level(owner, B::Signals) / 7,
            ),
            (
                "Your analysts".into(),
                (self.branch_level(owner, B::Analysis) - 25) / 7,
            ),
            (
                "Your embassy".into(),
                match self.ties(owner, target) {
                    Ties::Severed => -4,
                    Ties::Interests => 0,
                    Ties::Charge => 3,
                    Ties::Embassy => 6,
                    Ties::Mission => 10,
                },
            ),
        ];
        if self.has_asset(AssetKind::Tap, owner, target) {
            parts.push(("A listening post on their lines".into(), 15));
        }
        if self.has_asset(AssetKind::Insider, owner, target) {
            parts.push(("Somebody inside".into(), 18));
        }
        if state.has_pact(owner, target, Pact::Alliance) {
            parts.push(("Allies show each other their books".into(), 22));
        }
        if let Some(o) = self.esp().resident(owner, target) {
            let v = 6 * i32::from(o.cover == Cover::Academic)
                + 5 * i32::from(o.quality == OfficerTrait::Linguist);
            parts.push((format!("What {} hears", o.name), v));
        }
        parts.push((
            "Their counter-intelligence".into(),
            -3 * self.counter_intelligence(target)
                - (self.branch_level(target, B::CounterIntelligence) - 45) / 8,
        ));
        parts
    }
    /// How well one government sees into another, with reasons. 5 through 95.
    pub fn coverage_parts(&self, owner: &CountryId, target: &CountryId) -> Vec<(String, i32)> {
        if self.strategy.is_none() || owner == target {
            return vec![];
        }
        let mut parts = self.own_coverage(owner, target);
        let shared = self
            .intelligence_partners(owner)
            .iter()
            .filter(|p| *p != target)
            .map(|p| {
                let own: i32 = self.own_coverage(p, target).iter().map(|x| x.1).sum();
                own.clamp(0, 95) / 5
            })
            .max()
            .unwrap_or(0);
        parts.push(("What partners pass on".into(), shared));
        parts.retain(|p| p.1 != 0);
        parts
    }
    pub fn coverage(&self, owner: &CountryId, target: &CountryId) -> i32 {
        if owner == target {
            return 100;
        }
        let sum: i32 = self.coverage_parts(owner, target).iter().map(|p| p.1).sum();
        sum.clamp(5, 95)
    }
    fn true_figures(&self, id: &CountryId) -> [i64; 5] {
        let n = self.nation(id);
        [
            i64::from(n.army),
            i64::from(n.navy),
            i64::from(n.air),
            i64::from(n.readiness),
            self.countries[id].available_cash().0.max(0),
        ]
    }
    /// The truth, blurred by what the service cannot see. Deterministic for a given
    /// day and campaign.
    fn draw_dossier(&self, target: &CountryId, bonus: i32) -> Dossier {
        let me = &self.player;
        let confidence = (self.coverage(me, target) + bonus).clamp(5, 95);
        let truth = self.true_figures(target);
        let wide = margin(confidence);
        let deceived = self.has_asset(AssetKind::Deception, target, me);
        let figures = std::array::from_fn(|i| {
            let key = format!("dossier:{}:{i}", target.0);
            let mut off = i64::from(self.roll(&key, (2 * wide + 1) as i32)) - wide;
            // Now and then the truth lies outside the margin.
            off = if self.roll(&format!("{key}:wrong"), 100) < 10 {
                off * 3 / 2
            } else {
                off * 4 / 5
            };
            if deceived {
                off -= 25;
            }
            (truth[i] * (100 + off) / 100).max(0)
        });
        Dossier {
            day: self.day,
            confidence,
            figures,
        }
    }
    pub(super) fn file_dossier(&mut self, _content: &Content, target: &CountryId, bonus: i32) {
        let d = self.draw_dossier(target, bonus);
        self.esp_mut().dossiers.insert(target.clone(), d);
    }
    /// What the player's service believes about a figure of another power.
    pub fn estimate(&self, target: &CountryId, subject: Subject) -> Option<Estimate> {
        let state = self.strategy.as_ref()?;
        if !state.nations.contains_key(target) {
            return None;
        }
        let i = subject as usize;
        if target == &self.player {
            let v = self.true_figures(target)[i];
            return Some(Estimate {
                low: v,
                high: v,
                confidence: 100,
                day: self.day,
            });
        }
        let filed = state.statecraft.espionage.dossiers.get(target);
        let d = filed
            .cloned()
            .unwrap_or_else(|| self.draw_dossier(target, 0));
        let months = self.day.units().saturating_sub(d.day.units()) as i32 / 30;
        let confidence = (d.confidence - 2 * months).max(5);
        let (value, wide) = (d.figures[i], margin(confidence));
        let (mut low, mut high) = (value * (100 - wide) / 100, value * (100 + wide) / 100);
        if subject == Subject::Treasury {
            // Nobody guesses a treasury to the last million.
            let step = [1, 10, 100, 1000, 10_000]
                .into_iter()
                .rfind(|s| s * 20 <= high)
                .unwrap_or(1);
            (low, high) = (low / step * step, (high + step - 1) / step * step);
        } else {
            high = high.max(low + i64::from(confidence < 90));
        }
        if subject == Subject::Readiness {
            (low, high) = (low.min(100), high.min(100));
        }
        Some(Estimate {
            low,
            high,
            confidence,
            day: d.day,
        })
    }
    /// Everything true about another power that would be worth a report.
    fn findings(&self, content: &Content, about: &CountryId) -> Vec<ReportKind> {
        let me = &self.player;
        let mut found = vec![];
        if let Some(i) = self.cabinet_intention(content, about) {
            found.push(ReportKind::Intends(i));
        }
        let n = self.nation(about);
        if n.mobilisation != Mobilisation::Peacetime {
            found.push(ReportKind::Mobilising);
        }
        if let Some(p) = self.politics_of(about) {
            if p.plot_since.is_some() {
                found.push(ReportKind::Plot);
            }
            if p.stage >= UnrestStage::Strikes {
                found.push(ReportKind::Unrest);
            }
            let circle = if p.regime.competitive() {
                self.countries[about].elite_support
            } else {
                p.loyalty
            };
            if circle < 36 {
                found.push(ReportKind::SplitCabinet);
            }
        }
        if self.countries[about].available_cash().0 < self.bps(content, about, 100) {
            found.push(ReportKind::EmptyTreasury);
        }
        if self.network(about, me).is_some_and(|n| n.strength >= 25) {
            found.push(ReportKind::SpiesHere);
        }
        found
    }
    /// New estimates and reports for the player, once a month.
    pub(super) fn gather_intelligence(&mut self, content: &Content) {
        let me = self.player.clone();
        let day = self.day;
        for about in self.others(&me) {
            let coverage = self.coverage(&me, &about);
            if !self.esp().dossiers.contains_key(&about)
                || self.roll(&format!("look:{}", about.0), 100) < 25 + coverage * 3 / 4
            {
                self.file_dossier(content, &about, 0);
            }
            if coverage < REPORT_COVERAGE
                || self.roll(&format!("write:{}", about.0), 100) >= coverage / 2
            {
                continue;
            }
            let recent: Vec<ReportKind> = self
                .esp()
                .reports
                .iter()
                .filter(|r| r.about == about && r.day.units() + REPEAT_DAYS > day.units())
                .map(|r| r.kind.clone())
                .collect();
            let truth = self.findings(content, &about);
            let analysis = self.branch_level(&me, ServiceBranch::Analysis);
            let deceived = self.has_asset(AssetKind::Deception, &about, &me);
            let mistaken = self.roll(&format!("mistake:{}", about.0), 100)
                < (100 - coverage) / 8 + (55 - analysis).max(0) / 5 + if deceived { 25 } else { 0 };
            let list = if mistaken {
                [
                    ReportKind::Mobilising,
                    ReportKind::SplitCabinet,
                    ReportKind::EmptyTreasury,
                    ReportKind::Intends(Intention::Hostile),
                    ReportKind::SpiesHere,
                ]
                .into_iter()
                .filter(|k| !truth.contains(k))
                .collect()
            } else {
                truth
            };
            let fresh: Vec<ReportKind> = list.into_iter().filter(|k| !recent.contains(k)).collect();
            if fresh.is_empty() {
                continue;
            }
            let pick = if mistaken {
                self.roll(&format!("which:{}", about.0), fresh.len() as i32) as usize
            } else {
                0
            };
            self.file_report(content, &about, fresh[pick].clone(), coverage);
        }
    }
    fn file_report(
        &mut self,
        content: &Content,
        about: &CountryId,
        kind: ReportKind,
        confidence: i32,
    ) {
        let me = self.player.clone();
        let day = self.day;
        let report = IntelReport {
            day,
            about: about.clone(),
            kind,
            confidence,
        };
        let rested = self
            .esp()
            .last_warning
            .is_none_or(|d| d.units() + 45 <= day.units());
        if report.kind.urgent() && rested {
            self.esp_mut().last_warning = Some(day);
            let text = self.report_text(content, &report);
            self.event(
                &me,
                false,
                format!("Intelligence ({}): {text}", confidence_word(confidence)),
            );
        }
        let list = &mut self.esp_mut().reports;
        list.push(report);
        if list.len() > MAX_REPORTS {
            list.remove(0);
        }
    }
    pub fn report_text(&self, content: &Content, r: &IntelReport) -> String {
        let who = name(content, &r.about);
        let text = match &r.kind {
            ReportKind::Intends(i) => return self.intention_text(content, &r.about, i),
            ReportKind::Plot => format!(
                "Officers in {who} meet in private and take precautions. Someone may be planning to take power."
            ),
            ReportKind::Unrest => {
                format!("The government of {who} is losing the streets faster than it admits.")
            }
            ReportKind::SplitCabinet => {
                format!("The people around the leadership of {who} no longer trust one another.")
            }
            ReportKind::Mobilising => {
                format!("{who} has called back soldiers on leave and is filling its fuel depots.")
            }
            ReportKind::EmptyTreasury => {
                format!("The finance ministry of {who} is paying its bills late.")
            }
            ReportKind::SpiesHere => {
                format!("{who} runs a working network in your country.")
            }
        };
        crate::strategy::with_articles(&text)
    }
}
