//! The service at home: budget, branches, chief, powers and who keeps watch over it.
use super::*;

simple_enum!(
    /// What a service can be good at.
    ServiceBranch {
        HumanSources => "Human sources",
        Signals => "Signals",
        Analysis => "Analysis",
        CounterIntelligence => "Counter-intelligence",
        CovertAction => "Covert action",
    }
);
impl ServiceBranch {
    pub fn text(self) -> &'static str {
        match self {
            Self::HumanSources => {
                "Networks abroad grow faster, and people inside are easier to win"
            }
            Self::Signals => "Listening from a distance: you know more about everybody",
            Self::Analysis => "Fewer false reports, and narrower estimates",
            Self::CounterIntelligence => "Foreign operations here fail and are caught more often",
            Self::CovertAction => "Your own operations succeed more often",
        }
    }
}
simple_enum!(
    /// How far the service may go among the country's own people.
    ServicePowers {
        Narrow => "Narrow",
        Usual => "Usual",
        Wide => "Wide",
    }
);
impl ServicePowers {
    pub fn mood(self) -> i32 {
        match self {
            Self::Narrow => 1,
            Self::Usual => 0,
            Self::Wide => -2,
        }
    }
    /// Points added to counter-intelligence.
    pub fn guard(self) -> i32 {
        match self {
            Self::Narrow => -8,
            Self::Usual => 0,
            Self::Wide => 8,
        }
    }
    /// The same setting as each system of rule would describe it.
    pub fn text(self, elected: bool) -> &'static str {
        match (self, elected) {
            (Self::Narrow, true) => {
                "A judge signs every warrant, and the committee reads every file"
            }
            (Self::Usual, true) => "Warrants and a yearly report to a committee of parliament",
            (Self::Wide, true) => "Letters and telephones without a warrant, told to nobody",
            (Self::Narrow, false) => "The secret police leaves ordinary people alone",
            (Self::Usual, false) => "Informers in ministries, universities and barracks",
            (Self::Wide, false) => {
                "A large network of informers across society and the armed forces"
            }
        }
    }
}
simple_enum!(
    /// What sets one chief apart.
    ChiefTrait {
        OldHand => "Old hand",
        Technician => "Technician",
        Analyst => "Careful reader",
        Hunter => "Spy hunter",
        Schemer => "Schemer",
        Loyalist => "Friend of the leader",
    }
);
impl ChiefTrait {
    pub fn strength(self) -> &'static str {
        match self {
            Self::OldHand => "+10 to human sources",
            Self::Technician => "+10 to signals",
            Self::Analyst => "+10 to analysis",
            Self::Hunter => "+10 to counter-intelligence",
            Self::Schemer => "+10 to covert action",
            Self::Loyalist => "Starts with 85 loyalty and never works against you",
        }
    }
    pub fn weakness(self) -> &'static str {
        match self {
            Self::OldHand => "−5 to signals",
            Self::Technician => "−5 to human sources",
            Self::Analyst => "−5 to covert action",
            Self::Hunter => "Oversteps at home: abuses pile up faster",
            Self::Schemer => "Loyalty wears off twice as fast",
            Self::Loyalist => "Says what you want to hear: −10 to analysis",
        }
    }
    fn change(self, branch: ServiceBranch) -> i32 {
        use ServiceBranch as B;
        match (self, branch) {
            (Self::OldHand, B::HumanSources)
            | (Self::Technician, B::Signals)
            | (Self::Analyst, B::Analysis)
            | (Self::Hunter, B::CounterIntelligence)
            | (Self::Schemer, B::CovertAction) => 10,
            (Self::OldHand, B::Signals)
            | (Self::Technician, B::HumanSources)
            | (Self::Analyst, B::CovertAction) => -5,
            (Self::Loyalist, B::Analysis) => -10,
            _ => 0,
        }
    }
}
simple_enum!(
    /// Something the service can put a ring around.
    Programme {
        Laboratories => "Laboratories",
        Forces => "Bases and depots",
        Cabinet => "The cabinet",
        Politics => "Politics and the press",
    }
);
impl Programme {
    pub fn guards(self, kind: OperationKind) -> bool {
        use OperationKind as K;
        matches!(
            (self, kind),
            (Self::Laboratories, K::StealTechnology | K::ExtractDefector)
                | (Self::Forces, K::Sabotage | K::ArmRebels | K::SupportCoup)
                | (
                    Self::Cabinet,
                    K::TapCommunications | K::RecruitInsider | K::Disinformation
                )
                | (
                    Self::Politics,
                    K::InfluencePolitics | K::LeakScandal | K::SupportMovement
                )
        )
    }
    pub fn text(self) -> &'static str {
        match self {
            Self::Laboratories => "Against theft of technology and defections",
            Self::Forces => "Against sabotage, arms for rebels and plots in the barracks",
            Self::Cabinet => "Against listening posts, insiders and false papers",
            Self::Politics => "Against bought politicians, leaks and paid crowds",
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Chief {
    pub name: String,
    pub quality: ChiefTrait,
    /// 0 through 100, towards the government of the day.
    pub loyalty: i32,
    pub since: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Service {
    /// 0 through 100, in `ServiceBranch::ALL` order.
    pub levels: [i32; 5],
    /// 0 lean, 1 ordinary, 2 generous, 3 lavish.
    pub budget: i32,
    pub focus: ServiceBranch,
    pub powers: ServicePowers,
    pub chief: Chief,
    /// What an inquiry would find, 0 through 100.
    pub abuse: i32,
    pub protected: Option<Programme>,
    /// The day an investigation reports.
    pub inquiry: Option<CampaignDay>,
    pub sweep_after: Option<CampaignDay>,
}
/// Somebody who could lead the service.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChiefCandidate {
    pub name: String,
    pub quality: ChiefTrait,
}
pub const MAX_BUDGET: i32 = 3;
pub const BUDGET_LABELS: [&str; 4] = ["Lean", "Ordinary", "Generous", "Lavish"];
pub(in crate::strategy::statecraft) const BUDGET_SOURCE: &str = "Intelligence budget";
pub(in crate::strategy::statecraft) const POWERS_SOURCE: &str = "Powers of the secret service";
/// A chief is left in place at least this long.
pub const CHIEF_REST_DAYS: u32 = 360;

/// What a branch settles at with an ordinary budget and no special attention.
fn natural_level(content: &Content, id: &CountryId, branch: ServiceBranch, nuclear: bool) -> i32 {
    use ServiceBranch as B;
    let size = (scale(content, id) / 100).clamp(0, 20) as i32;
    let open = content.country(id).is_some_and(|d| d.regime.competitive());
    let habit = match (branch, open) {
        (B::HumanSources, true) => 0,
        (B::HumanSources, false) => 3,
        (B::Signals, true) => 4,
        (B::Signals, false) => -5,
        (B::Analysis, true) => 6,
        (B::Analysis, false) => -6,
        (B::CounterIntelligence, true) => -3,
        (B::CounterIntelligence, false) => 8,
        (B::CovertAction, true) => 0,
        (B::CovertAction, false) => 3,
    };
    34 + size + habit + if nuclear { 6 } else { 0 }
}
impl Service {
    pub(super) fn opening(content: &Content, id: &CountryId, start: CampaignDay) -> Self {
        let open = content.country(id).is_some_and(|d| d.regime.competitive());
        let nuclear = content
            .strategy
            .as_ref()
            .and_then(|s| s.nation(id))
            .is_some_and(|n| n.nuclear);
        let h = crate::stable_hash(format!("opening-chief:{}", id.0).as_bytes());
        let pick = ((h ^ (h >> 29)) >> 7) as usize % ChiefTrait::ALL.len();
        Self {
            levels: std::array::from_fn(|i| {
                natural_level(content, id, ServiceBranch::ALL[i], nuclear)
            }),
            budget: 1,
            focus: if open {
                ServiceBranch::Analysis
            } else {
                ServiceBranch::CounterIntelligence
            },
            powers: ServicePowers::Usual,
            chief: Chief {
                name: invented_name(&id.0, "opening-chief"),
                quality: ChiefTrait::ALL[pick],
                loyalty: 65,
                since: start,
            },
            abuse: 0,
            protected: None,
            inquiry: None,
            sweep_after: None,
        }
    }
    /// Hundredths of a percent of GDP a year.
    pub fn budget_income(&self) -> i32 {
        [3, 0, -4, -9][self.budget.clamp(0, MAX_BUDGET) as usize]
    }
    pub fn level(&self, branch: ServiceBranch) -> i32 {
        let powers = if branch == ServiceBranch::CounterIntelligence {
            self.powers.guard()
        } else {
            0
        };
        (self.levels[branch as usize] + self.chief.quality.change(branch) + powers).clamp(0, 100)
    }
}
impl World {
    pub fn service(&self, id: &CountryId) -> Option<&Service> {
        self.strategy
            .as_ref()?
            .statecraft
            .espionage
            .services
            .get(id)
    }
    pub(super) fn service_mut(&mut self, id: &CountryId) -> &mut Service {
        self.esp_mut().services.get_mut(id).expect("service")
    }
    /// How good a service is today, 0 through 100; 45 is ordinary.
    pub fn branch_level(&self, id: &CountryId, branch: ServiceBranch) -> i32 {
        self.service(id).map_or(45, |s| s.level(branch))
    }
    /// Generic titles; none of them names a real agency.
    pub fn service_title(&self, content: &Content, id: &CountryId) -> &'static str {
        match self.governing_regime(content, id) {
            Ok(Regime::SingleParty) => "Office of State Protection",
            Ok(Regime::AbsoluteMonarchy) => "The court's private office",
            Ok(Regime::Theocracy) => "Office of the Guardians",
            Ok(Regime::Personalist) => "The leader's information office",
            Ok(Regime::Military) => "Information section of the high command",
            _ => "Foreign information service",
        }
    }
    /// Who the service answers to, in one sentence.
    pub fn service_oversight(&self, content: &Content, id: &CountryId) -> &'static str {
        match self.governing_regime(content, id) {
            Ok(Regime::Parliamentary) => {
                "A committee of parliament questions the chief. Abuses come out sooner or later."
            }
            Ok(Regime::Presidential | Regime::SemiPresidential) => {
                "It answers to the head of state, with a committee looking on. Abuses come out sooner or later."
            }
            Ok(Regime::SingleParty) => {
                "It answers to the party, and watches the party for the leader."
            }
            Ok(Regime::Military) => "It answers to the officers who rule, and watches the others.",
            Ok(_) => "It answers to the ruler alone. A disloyal chief is the ruler's own problem.",
            Err(_) => "",
        }
    }
    /// Where a branch is heading, and why.
    pub fn branch_target(
        &self,
        content: &Content,
        id: &CountryId,
        branch: ServiceBranch,
    ) -> Vec<(String, i32)> {
        let Some(s) = self.service(id) else {
            return vec![];
        };
        let mut parts = vec![
            (
                "Size and tradition".into(),
                natural_level(content, id, branch, self.nuclear_power(content, id)),
            ),
            (
                format!(
                    "{} budget",
                    BUDGET_LABELS[s.budget.clamp(0, MAX_BUDGET) as usize]
                ),
                [-8, 0, 10, 18][s.budget.clamp(0, MAX_BUDGET) as usize],
            ),
        ];
        if s.focus == branch {
            parts.push(("First in line for people and money".into(), 15));
        }
        parts.retain(|p| p.1 != 0);
        parts
    }
    /// Three people who could take over. The list changes every quarter.
    pub fn chief_candidates(&self, id: &CountryId) -> Vec<ChiefCandidate> {
        let list = self.day.units() / LIST_DAYS;
        let now = self.service(id).map(|s| s.chief.quality);
        let mut all: Vec<ChiefTrait> = ChiefTrait::ALL
            .iter()
            .copied()
            .filter(|q| Some(*q) != now)
            .collect();
        all.sort_by_key(|q| {
            (
                self.fixed_draw(&format!("chief:{}:{list}:{q:?}", id.0), 1000),
                *q,
            )
        });
        all.into_iter()
            .take(3)
            .map(|quality| ChiefCandidate {
                name: invented_name(&id.0, &format!("{}:chief:{list}:{quality:?}", self.seed)),
                quality,
            })
            .collect()
    }
    pub(super) fn install_chief(&mut self, content: &Content, id: &CountryId, c: ChiefCandidate) {
        let since = self.day;
        let loyalty = if c.quality == ChiefTrait::Loyalist {
            85
        } else {
            65
        };
        let title = self.service_title(content, id);
        self.event(
            id,
            false,
            format!("{} takes over the secret service ({title}).", c.name),
        );
        self.service_mut(id).chief = Chief {
            name: c.name,
            quality: c.quality,
            loyalty,
            since,
        };
    }
    pub(super) fn service_terms(
        &self,
        actor: &CountryId,
        order: &IntelligenceOrder,
    ) -> Result<Quote, String> {
        use IntelligenceOrder as I;
        let mut q = Quote::default();
        let s = self.service(actor).ok_or("There is no service to lead.")?;
        match order {
            I::SetBudget { level } => {
                if !(0..=MAX_BUDGET).contains(level) {
                    return Err(format!("Choose a budget from 0 to {MAX_BUDGET}."));
                }
                if s.budget == *level {
                    return Err("That is already the budget.".into());
                }
                q.influence = 3 * (level - s.budget).max(0);
                let probe = Service {
                    budget: *level,
                    ..s.clone()
                };
                q.lines = vec![
                    match probe.budget_income() {
                        0 => "Paid for inside the ordinary state budget".into(),
                        v if v < 0 => format!("Costs 0.{:02}% of GDP a year", -v),
                        v => format!("Frees 0.{v:02}% of GDP a year"),
                    },
                    match level {
                        0 => "Every branch settles 8 points lower".into(),
                        1 => "Every branch keeps its natural level".into(),
                        2 => "Every branch grows to 10 points above its natural level".into(),
                        _ => "Every branch grows to 18 points above its natural level".into(),
                    },
                ];
            }
            I::SetFocus { branch } => {
                if s.focus == *branch {
                    return Err("That branch already comes first.".into());
                }
                q.influence = 6;
                q.lines = vec![
                    format!("{} grows to 15 points above the rest", branch.label()),
                    format!("{} slowly falls back", s.focus.label()),
                    branch.text().into(),
                ];
            }
            I::SetPowers { powers } => {
                if s.powers == *powers {
                    return Err("Those are already its powers.".into());
                }
                q.influence = if *powers > s.powers { 8 } else { 3 };
                q.lines = vec![
                    match powers.guard() {
                        0 => "Ordinary counter-intelligence".into(),
                        v => format!("{v:+} to counter-intelligence").replace('-', "−"),
                    },
                    match powers.mood() {
                        0 => "No effect on the public mood".into(),
                        v => format!("Public mood {v:+}").replace('-', "−"),
                    },
                ];
                if *powers == ServicePowers::Wide {
                    q.lines.push("Abuses pile up every month".into());
                    q.lines
                        .push("Officers who plot are found out sooner".into());
                }
            }
            I::ReplaceChief { quality } => {
                let until = CampaignDay::new(s.chief.since.units() + CHIEF_REST_DAYS);
                if until > self.day && s.chief.since.units() > 0 {
                    return Err(format!(
                        "{} was appointed only recently. Wait until {}.",
                        s.chief.name,
                        spelled(until)
                    ));
                }
                let c = self
                    .chief_candidates(actor)
                    .into_iter()
                    .find(|c| c.quality == *quality)
                    .ok_or("Nobody like that is on the list this quarter.")?;
                q.influence = 10;
                q.lines = vec![
                    format!("{} replaces {}", c.name, s.chief.name),
                    quality.strength().into(),
                    quality.weakness().into(),
                ];
            }
            I::Protect { programme } => {
                if s.protected == *programme {
                    return Err("That is already so.".into());
                }
                match programme {
                    Some(p) => {
                        q.influence = 6;
                        q.lines = vec![
                            p.text().into(),
                            "Such operations here are 15% less likely to succeed and 10% more likely to be caught".into(),
                            "Costs 0.04 influence a day; one ring at a time".into(),
                        ];
                    }
                    None => q.lines = vec!["The extra guards go home".into()],
                }
            }
            _ => return Err("Not an order for the service.".into()),
        }
        Ok(q)
    }
}
