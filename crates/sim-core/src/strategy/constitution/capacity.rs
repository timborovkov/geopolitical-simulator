//! What the state can really do, reforms that build it up, and governments without the
//! elected assembly their country expects.
use super::*;

simple_enum!(
    /// A programme that builds up one part of the state.
    StateReform {
        Reach => "Offices in every region",
        Officials => "Training and pay of officials",
        Courts => "Courts and judges",
        Honesty => "Campaign against bribery",
    }
);
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StateProgramme {
    pub what: StateReform,
    pub until: CampaignDay,
}
/// A country governed without an elected assembly although people expect one.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Interim {
    pub since: CampaignDay,
    /// From 0 to 100; at 100 the streets answer.
    pub pressure: i32,
    /// Day of the elections the government has promised.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub promised: Option<CampaignDay>,
    pub delays: u8,
}
simple_enum!(
    /// What a government without an assembly can do about it.
    InterimAnswer {
        Promise => "Set a date for elections",
        Early => "Hold elections soon",
        Council => "Appoint a council",
        Delay => "Postpone the elections",
    }
);
pub const REFORM_DAYS: u32 = 1095;
const VOTE_SOON: u32 = 180;
const VOTE_LATER: u32 = 720;

impl StateCapacity {
    pub fn part(&self, what: StateReform) -> i32 {
        match what {
            StateReform::Reach => self.reach,
            StateReform::Officials => self.officials,
            StateReform::Courts => self.courts,
            StateReform::Honesty => self.honesty,
        }
    }
    fn part_mut(&mut self, what: StateReform) -> &mut i32 {
        match what {
            StateReform::Reach => &mut self.reach,
            StateReform::Officials => &mut self.officials,
            StateReform::Courts => &mut self.courts,
            StateReform::Honesty => &mut self.honesty,
        }
    }
}
impl World {
    /// How much of an order arrives where it should, in percent.
    pub fn state_grip(&self, id: &CountryId) -> Reasons {
        let Some(b) = self.basic_law(id) else {
            return vec![];
        };
        let p = self.polity(id);
        let c = &b.capacity;
        let (held, all) = self.regional_balance(id);
        let mut out: Reasons = vec![
            ("Offices in every region".into(), c.reach / 25),
            ("Trained and paid officials".into(), c.officials / 30),
            ("Little bribery".into(), c.honesty / 40),
            (
                "Loyalty of officials".into(),
                (p.group(GroupKind::CivilService).mood - 50) / 5,
            ),
            (
                "Loyalty of officers".into(),
                (p.group(GroupKind::Security).mood - 50) / 8,
            ),
            ("Disorder".into(), -(p.unrest - 40).max(0) / 4),
        ];
        if all > 0 && !b.has(Provision::UnitaryState) {
            out.push(("Regions governed by others".into(), -(all - held) * 6 / all));
        }
        out.retain(|(_, v)| *v != 0);
        out
    }
    /// What this adds to the enforcement of every law.
    pub(in crate::strategy) fn grip_bonus(&self, id: &CountryId) -> i32 {
        let grip: i32 = self.state_grip(id).iter().map(|(_, v)| v).sum();
        ((grip - 60) / 2).clamp(-20, 8)
    }
    pub(in crate::strategy) fn capacity_monthly(&mut self, id: &CountryId) {
        let day = self.day;
        let p = self.polity(id);
        let unrest = p.unrest;
        let courts = match p.law(LawCategory::Courts) {
            Statute::LoyalCourts => -1,
            Statute::IndependentCourts | Statute::ConstitutionalCourt => 1,
            _ => 0,
        };
        let honesty = match p.law(LawCategory::Integrity) {
            Statute::QuietFavours => -1,
            Statute::WatchdogAgency | Statute::DisciplineInspectors => 1,
            _ => 0,
        };
        let quarter = (day.units() / 30).is_multiple_of(3);
        let b = self.charter_mut(id);
        let c = &mut b.capacity;
        if quarter {
            // Laws alone move institutions only so far.
            let step = |v: &mut i32, by: i32| {
                if by > 0 && *v < 750 || by < 0 && *v > 150 {
                    *v += by;
                }
            };
            step(&mut c.courts, courts);
            step(&mut c.honesty, honesty);
        }
        if unrest >= 60 {
            c.reach = (c.reach - 2).max(50);
            c.officials = (c.officials - 1).max(50);
        }
        if let Some(r) = b.programme {
            let v = c.part_mut(r.what);
            // The last steps are the hardest.
            *v = (*v + ((1000 - *v) / 180).max(1)).min(1000);
            if r.until <= day {
                b.programme = None;
                let text = format!(
                    "A programme of state reform ends: {}.",
                    r.what.label().to_lowercase()
                );
                self.record_politics(id, false, text);
            }
        }
    }
    fn missing_assembly(&self, id: &CountryId) -> bool {
        let p = self.polity(id);
        p.transition.is_none()
            && (p.regime.competitive() || p.regime == Regime::Military)
            && !p.chambers.iter().any(|c| c.kind == ChamberKind::Lower)
    }
    /// What makes a missing parliament harder to bear, in points a month.
    pub fn interim_reasons(&self, id: &CountryId) -> Reasons {
        let b = self.charter(id);
        let p = self.polity(id);
        let mut out: Reasons = vec![
            (
                "People expect to vote".into(),
                b.culture.value(CultureAxis::Elections) / 150,
            ),
            (
                "Civic movements".into(),
                self.group_strength(id, GroupKind::Civic) / 6,
            ),
            (
                "Dissatisfaction".into(),
                (50 - self.countries[id].approval) / 8,
            ),
            (
                "A lawful government".into(),
                -(p.legitimacy - 35).max(0) / 8,
            ),
        ];
        if let Some(i) = &b.interim {
            if i.promised.is_some() {
                out.push(("A date has been set".into(), -4));
            }
            out.push(("Broken promises".into(), 2 * i32::from(i.delays)));
        }
        if p.chambers
            .iter()
            .any(|c| c.kind == ChamberKind::Consultative)
        {
            out.push(("An appointed council".into(), -2));
        }
        out.retain(|(_, v)| *v != 0);
        out
    }
    pub(in crate::strategy) fn interim_monthly(&mut self, id: &CountryId) {
        let day = self.day;
        if !self.missing_assembly(id) {
            self.charter_mut(id).interim = None;
            return;
        }
        if self.charter(id).interim.is_none() {
            self.charter_mut(id).interim = Some(Interim {
                since: day,
                pressure: 20,
                promised: None,
                delays: 0,
            });
            let text = "The country is governed without an elected parliament. Groups at home and governments abroad ask for a date.";
            self.record_politics(id, true, text.into());
        }
        let step: i32 = self.interim_reasons(id).iter().map(|(_, v)| v).sum();
        let i = self.charter_mut(id).interim.as_mut().expect("interim");
        i.pressure = (i.pressure + step.clamp(-3, 10)).clamp(0, 100);
        if i.pressure >= 100 {
            i.pressure = 55;
            let why = "No elected parliament";
            self.group_remember(id, MemoryTopic::Unrest, 18, 365, why);
            self.group_remember(id, MemoryTopic::Legitimacy, -10, 540, why);
            self.group_remember(id, MemoryTopic::Group(GroupKind::Civic), -12, 540, why);
            let text = "Demonstrations in several cities demand elections.";
            self.record_politics(id, true, text.into());
        }
    }
    pub(in crate::strategy) fn interim_daily(&mut self, content: &Content, id: &CountryId) {
        let due = self
            .charter(id)
            .interim
            .and_then(|i| i.promised)
            .is_some_and(|d| d <= self.day);
        if !due {
            return;
        }
        self.charter_mut(id).interim = None;
        if !self.missing_assembly(id) {
            return;
        }
        self.group_remember(
            id,
            MemoryTopic::Legitimacy,
            8,
            720,
            "Elections were held as promised",
        );
        self.record_politics(id, true, "Voters elect a parliament.".into());
        let since = self.day;
        // An elected system asks its voters again; a junta hands over to one.
        let target = match &self.charter(id).origin {
            r if r.competitive() => r.clone(),
            _ => Regime::Presidential,
        };
        if self.polity(id).regime.competitive() {
            if let Some(d) = content.country(id) {
                let houses = self.provision(id, Article::Houses);
                self.polity_mut(id).rebuild_houses(d, houses);
            }
            self.share_seats(id);
            self.call_early_election(id);
        } else {
            self.polity_mut(id).transition = Some(Transition {
                target,
                cause: TransitionCause::Settlement,
                leader: GroupKind::Civic,
                since,
            });
        }
    }
    pub(in crate::strategy) fn interim_quote(
        &self,
        id: &CountryId,
        answer: InterimAnswer,
    ) -> Result<Quote, String> {
        let mut q = Quote::default();
        let i = self
            .charter(id)
            .interim
            .ok_or("The country has an elected parliament or expects none.")?;
        let military = self.polity(id).regime == Regime::Military;
        match answer {
            InterimAnswer::Promise | InterimAnswer::Early => {
                if i.promised.is_some() {
                    return Err("A date has already been set.".into());
                }
                q.influence = 20;
                q.days = Some(if answer == InterimAnswer::Early {
                    VOTE_SOON
                } else {
                    VOTE_LATER
                });
                q.lines
                    .push("Pressure falls by 4 points a month until the day".into());
                if military {
                    q.lines
                        .push("The army hands power to an elected president".into());
                    q.lines
                        .push("Officers expect guarantees and lose their hold on the state".into());
                }
                if answer == InterimAnswer::Early {
                    q.lines
                        .push("Voter lists are poor: less trust in the first parliament".into());
                }
            }
            InterimAnswer::Council => {
                if !self.polity(id).chambers.is_empty() {
                    return Err("An appointed council already sits.".into());
                }
                q.influence = 30;
                q.lines.push("Pressure falls by 2 points a month".into());
                q.lines
                    .push("The council advises and passes no laws".into());
            }
            InterimAnswer::Delay => {
                if i.promised.is_none() {
                    return Err("No date has been set.".into());
                }
                q.influence = 10;
                q.lines.push("The elections move back by two years".into());
                q.lines
                    .push("−9 legitimacy for 2 years, and elected governments turn away".into());
            }
        }
        Ok(q)
    }
    pub(in crate::strategy) fn answer_interim(&mut self, id: &CountryId, answer: InterimAnswer) {
        let day = self.day.units();
        let set = |w: &mut Self, days: u32| {
            let i = w.charter_mut(id).interim.as_mut().expect("interim");
            i.promised = Some(CampaignDay::new(day + days));
        };
        let text = match answer {
            InterimAnswer::Promise => {
                set(self, VOTE_LATER);
                "The government sets a date for elections in two years."
            }
            InterimAnswer::Early => {
                set(self, VOTE_SOON);
                self.group_remember(id, MemoryTopic::Legitimacy, -4, 720, "Hurried elections");
                "The government calls elections within six months."
            }
            InterimAnswer::Council => {
                self.polity_mut(id).appoint_council(others(id));
                "The government appoints a council of notables."
            }
            InterimAnswer::Delay => {
                set(self, VOTE_LATER);
                let i = self.charter_mut(id).interim.as_mut().expect("interim");
                i.delays = i.delays.saturating_add(1).min(5);
                i.pressure = (i.pressure + 15).min(100);
                self.group_remember(id, MemoryTopic::Legitimacy, -9, 730, "Elections postponed");
                self.world_opinion(id, -3);
                "The government postpones the elections."
            }
        };
        self.record_politics(id, true, text.into());
    }
}
