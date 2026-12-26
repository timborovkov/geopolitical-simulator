//! Matters the service lays on the player's desk: prices, odds and results in plain
//! view. The last answer is always free and applies if nobody decides.
use super::*;

simple_enum!(
    /// What has changed while an operation was being prepared.
    Complication {
        Guard => "Tighter security at the target",
        Talker => "An indiscreet agent",
        Opening => "An unexpected opening",
    }
);
impl Complication {
    /// Change to success and exposure if the plan goes ahead unchanged.
    pub fn change(self) -> (i32, i32) {
        match self {
            Self::Guard => (-8, 5),
            Self::Talker => (0, 10),
            Self::Opening => (12, 0),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DilemmaKind {
    Complication {
        target: CountryId,
        turn: Complication,
    },
    /// An investigation has produced a name. `guilty` is never shown.
    Suspect {
        name: String,
        guilty: bool,
        evidence: i32,
    },
    Scandal,
    ProudChief,
    /// A stranger offers secrets. `genuine` is never shown.
    WalkIn {
        target: CountryId,
        genuine: bool,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Dilemma {
    pub id: u64,
    pub kind: DilemmaKind,
    pub since: CampaignDay,
    pub expires: CampaignDay,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DilemmaAnswer {
    pub label: &'static str,
    pub influence: i32,
    /// Ten-thousandths of GDP.
    pub cash: i32,
    pub lines: Vec<String>,
}
pub const DILEMMA_DAYS: u32 = 20;
pub const MAX_DILEMMAS: usize = 4;
/// Chance that false papers fed through a real traitor are believed.
const PLAY_BACK: i32 = 60;
const DENIAL: i32 = 50;
const FILES: i32 = 30;

fn answer(label: &'static str, influence: i32, cash: i32, lines: &[&str]) -> DilemmaAnswer {
    DilemmaAnswer {
        label,
        influence,
        cash,
        lines: lines.iter().map(|l| (*l).to_owned()).collect(),
    }
}
fn odds_line((good, bad): (i32, i32)) -> String {
    let mut parts = vec![];
    for (v, what) in [(good, "chance of success"), (bad, "chance of being caught")] {
        if v != 0 {
            parts.push(format!("{v:+}% {what}").replace('-', "−"));
        }
    }
    parts.join(", ")
}
impl Dilemma {
    pub fn title(&self) -> &'static str {
        match &self.kind {
            DilemmaKind::Complication { turn, .. } => turn.label(),
            DilemmaKind::Suspect { .. } => "A suspect in the service",
            DilemmaKind::Scandal => "Parliamentary inquiry",
            DilemmaKind::ProudChief => "Ambitions of the service chief",
            DilemmaKind::WalkIn { .. } => "An offer of secret papers",
        }
    }
    pub(super) fn known(&self, known: impl Fn(&CountryId) -> bool) -> bool {
        match &self.kind {
            DilemmaKind::Complication { target, .. } | DilemmaKind::WalkIn { target, .. } => {
                known(target)
            }
            DilemmaKind::Suspect { name, evidence, .. } => {
                !name.is_empty() && (0..=100).contains(evidence)
            }
            DilemmaKind::Scandal | DilemmaKind::ProudChief => true,
        }
    }
    pub fn story(&self, content: &Content, world: &World) -> String {
        let me = &world.player;
        let chief = world
            .service(me)
            .map_or(String::new(), |s| s.chief.name.clone());
        let text = match &self.kind {
            DilemmaKind::Complication { target, turn } => {
                let them = name(content, target);
                match turn {
                    Complication::Guard => format!(
                        "Your people in {them} report new guards at the entrance and stricter checks on visitors."
                    ),
                    Complication::Talker => format!(
                        "One of the helpers in {them} drinks heavily and has begun to talk about the work."
                    ),
                    Complication::Opening => format!(
                        "Many of the staff at the office in {them} are away this week. It is an unusually good chance to act."
                    ),
                }
            }
            DilemmaKind::Suspect { name, evidence, .. } => format!(
                "The investigation points to one person: {name}, an adviser with a good record and money that cannot be explained. The investigators call the case {evidence}% certain."
            ),
            DilemmaKind::Scandal => "A newspaper has files that show the service opened the letters of ordinary citizens. The committee of parliament wants to hear the chief under oath.".into(),
            DilemmaKind::ProudChief => format!(
                "{chief} keeps files on ministers, chooses which reports reach you, and has begun to receive visitors at home."
            ),
            DilemmaKind::WalkIn { target, .. } => format!(
                "A stranger has asked for protection and offers papers from a ministry in {}. They could be worth a great deal, or have been written for you.",
                name(content, target)
            ),
        };
        crate::strategy::with_articles(&text)
    }
    pub fn answers(&self) -> Vec<DilemmaAnswer> {
        match &self.kind {
            DilemmaKind::Complication { turn, .. } => vec![
                DilemmaAnswer {
                    lines: vec!["30 days longer".into(), odds_line((8, -6))],
                    ..answer("Wait for a better moment", 0, 0, &[])
                },
                DilemmaAnswer {
                    lines: vec![odds_line((10, 4))],
                    ..answer("Put more people and money in", 5, 1, &[])
                },
                answer(
                    "Call it off",
                    0,
                    0,
                    &["The operation ends here", "The network loses 4 strength"],
                ),
                DilemmaAnswer {
                    lines: vec![odds_line(turn.change())],
                    ..answer("Go ahead as planned", 0, 0, &[])
                },
            ],
            DilemmaKind::Suspect { evidence, .. } => vec![
                answer(
                    "Arrest and put on trial",
                    0,
                    0,
                    &[
                        "If guilty: the leak is closed, +2 prestige, and the case can be held against the government behind it",
                        "If innocent: −2 approval, and an abuse on the service's record",
                    ],
                ),
                DilemmaAnswer {
                    lines: vec![
                        format!(
                            "If guilty: {PLAY_BACK}% chance that the other side believes your papers for a year; otherwise the traitor gets away"
                        ),
                        "If innocent: nothing happens".into(),
                    ],
                    ..answer("Leave in place and feed false papers", 10, 0, &[])
                },
                answer(
                    "Retire early, without a word",
                    0,
                    0,
                    &[
                        "If guilty: the leak is closed and nobody is blamed",
                        "If innocent: −2 elite support",
                    ],
                ),
                DilemmaAnswer {
                    lines: vec![format!(
                        "Nothing changes. A traitor would stay: the file says {evidence}%"
                    )],
                    ..answer("Close the file", 0, 0, &[])
                },
            ],
            DilemmaKind::Scandal => vec![
                answer(
                    "Open the files to the committee",
                    0,
                    0,
                    &[
                        "−1 approval",
                        "Past abuses are mostly dealt with",
                        "Counter-intelligence loses 4 points; the chief 15 loyalty",
                    ],
                ),
                answer(
                    "Dismiss the chief",
                    5,
                    0,
                    &[
                        "A deputy takes over",
                        "Most past abuses go with the old chief",
                    ],
                ),
                DilemmaAnswer {
                    lines: vec![
                        format!("{DENIAL}% chance that it blows over"),
                        "Otherwise −4 approval and −4 legitimacy".into(),
                    ],
                    ..answer("Deny everything", 0, 0, &[])
                },
                answer(
                    "Promise a report next year",
                    0,
                    0,
                    &["−2 approval", "The matter will come back"],
                ),
            ],
            DilemmaKind::ProudChief => vec![
                DilemmaAnswer {
                    lines: vec![
                        "A deputy takes over".into(),
                        format!(
                            "{FILES}% chance that private files reach the newspapers: −3 prestige"
                        ),
                    ],
                    ..answer("Dismiss the chief", 8, 0, &[])
                },
                answer(
                    "Give the chief a more comfortable post",
                    0,
                    2,
                    &["+25 loyalty of the chief"],
                ),
                answer(
                    "Split the service in two",
                    6,
                    0,
                    &[
                        "+15 loyalty of the chief, who now has a rival",
                        "Human sources and covert action lose 5 points",
                    ],
                ),
                answer(
                    "Look the other way",
                    0,
                    0,
                    &[
                        "−2 elite support; the ruling circle or the government's standing loses 5 points",
                    ],
                ),
            ],
            DilemmaKind::WalkIn { .. } => vec![
                answer(
                    "Take the papers",
                    0,
                    0,
                    &[
                        "If genuine: +10 strength for your network there and a much better picture of the country",
                        "If a trap: −12 strength for your network there",
                    ],
                ),
                answer(
                    "Take a month to check the story",
                    7,
                    0,
                    &[
                        "If genuine: +6 strength for your network there and a better picture of the country",
                        "If a trap: you see through it and lose nothing",
                    ],
                ),
                answer(
                    "Turn the stranger away",
                    0,
                    0,
                    &["Nothing gained, nothing lost"],
                ),
            ],
        }
    }
}
impl World {
    pub(super) fn open_dilemma(&mut self, content: &Content, kind: DilemmaKind) -> bool {
        if self.esp().dilemmas.len() >= MAX_DILEMMAS {
            return false;
        }
        let d = Dilemma {
            id: self.st_mut().allocate(),
            kind,
            since: self.day,
            expires: self.in_days(DILEMMA_DAYS),
        };
        let me = self.player.clone();
        self.event(
            &me,
            true,
            format!("{}. {}", d.title(), d.story(content, self)),
        );
        let day = self.day;
        let e = self.esp_mut();
        e.dilemmas.push(d);
        e.last_dilemma = Some(day);
        true
    }
    pub(super) fn dilemma_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        id: u64,
        option: usize,
    ) -> Result<Quote, String> {
        let d = self
            .esp()
            .dilemmas
            .iter()
            .find(|d| d.id == id && actor == &self.player)
            .ok_or("That matter is already settled.")?;
        let a = d
            .answers()
            .into_iter()
            .nth(option)
            .ok_or("Unknown answer.")?;
        Ok(Quote {
            influence: a.influence,
            cash: Money(self.bps(content, actor, a.cash)),
            lines: a.lines,
            ..Default::default()
        })
    }
    fn next_chief(&mut self, content: &Content, id: &CountryId) {
        if let Some(c) = self.chief_candidates(id).into_iter().next() {
            self.install_chief(content, id, c);
        }
    }
    pub(super) fn settle_dilemma(&mut self, content: &Content, id: u64, option: usize) {
        let Some(at) = self.esp().dilemmas.iter().position(|d| d.id == id) else {
            return;
        };
        let d = self.esp_mut().dilemmas.remove(at);
        let me = self.player.clone();
        let Some(a) = d.answers().into_iter().nth(option) else {
            return;
        };
        let cost = self.bps(content, &me, a.cash);
        if cost > 0 {
            self.strategy_spend(&me, Account::Firms, cost, "Secret service", false);
        }
        let well = |w: &Self, percent: i32| w.roll(&format!("dilemma:{id}"), 100) < percent;
        let result: String = match (&d.kind, option) {
            (DilemmaKind::Complication { target, turn }, _) => {
                self.settle_complication(&me, target, *turn, option)
            }
            (DilemmaKind::Suspect { name, guilty, .. }, _) => {
                self.settle_suspect(content, &me, name, *guilty, option, well(self, PLAY_BACK))
            }
            (DilemmaKind::Scandal, 0) => {
                self.shift_approval(&me, -1);
                let s = self.service_mut(&me);
                s.abuse = (s.abuse - 60).max(0);
                let c = &mut s.levels[ServiceBranch::CounterIntelligence as usize];
                *c = (*c - 4).max(0);
                s.chief.loyalty = (s.chief.loyalty - 15).max(0);
                "The committee holds long and open hearings.".into()
            }
            (DilemmaKind::Scandal, 1) => {
                self.next_chief(content, &me);
                let s = self.service_mut(&me);
                s.abuse = (s.abuse - 40).max(0);
                "The old chief is dismissed.".into()
            }
            (DilemmaKind::Scandal, 2) => {
                if well(self, DENIAL) {
                    let s = self.service_mut(&me);
                    s.abuse = (s.abuse - 20).max(0);
                    "Other news soon replaces the story.".into()
                } else {
                    self.shift_approval(&me, -4);
                    if let Some(p) = self.st_mut().politics.countries.get_mut(&me) {
                        p.legitimacy = (p.legitimacy - 4).max(0);
                    }
                    let s = self.service_mut(&me);
                    s.abuse = (s.abuse - 40).max(0);
                    "The newspaper publishes proof the next day.".into()
                }
            }
            (DilemmaKind::Scandal, _) => {
                self.shift_approval(&me, -2);
                let s = self.service_mut(&me);
                s.abuse = (s.abuse - 15).max(0);
                "The committee will return to the matter.".into()
            }
            (DilemmaKind::ProudChief, 0) => {
                self.next_chief(content, &me);
                if well(self, FILES) {
                    self.nation_mut(&me).gain_prestige(-3);
                    "Private files are leaked to the newspapers within a week.".into()
                } else {
                    "The chief hands over the office and the files without resistance.".into()
                }
            }
            (DilemmaKind::ProudChief, 1) => {
                let c = &mut self.service_mut(&me).chief;
                c.loyalty = (c.loyalty + 25).min(100);
                "The chief accepts the new post and promises loyalty.".into()
            }
            (DilemmaKind::ProudChief, 2) => {
                let s = self.service_mut(&me);
                s.chief.loyalty = (s.chief.loyalty + 15).min(100);
                for b in [ServiceBranch::HumanSources, ServiceBranch::CovertAction] {
                    s.levels[b as usize] = (s.levels[b as usize] - 5).max(0);
                }
                "The two services now compete with and watch each other.".into()
            }
            (DilemmaKind::ProudChief, _) => {
                self.chief_schemes(content, &me);
                "The visitors keep coming.".into()
            }
            (DilemmaKind::WalkIn { target, genuine }, 0 | 1) => {
                let careful = option == 1;
                if *genuine {
                    self.shift_network(&me, target, if careful { 6 } else { 10 });
                    self.file_dossier(content, target, if careful { 20 } else { 30 });
                    "The papers prove to be genuine.".into()
                } else if careful {
                    "The story proves false, and the stranger disappears.".into()
                } else {
                    self.shift_network(&me, target, -12);
                    "The papers were false, and two of your people have been identified by the other side."
                        .into()
                }
            }
            (DilemmaKind::WalkIn { .. }, _) => {
                "The stranger leaves, and the papers remain unread.".into()
            }
        };
        self.event(&me, false, format!("{}: {}. {result}", d.title(), a.label));
    }
    fn settle_complication(
        &mut self,
        me: &CountryId,
        target: &CountryId,
        turn: Complication,
        option: usize,
    ) -> String {
        let list = &mut self.sc_mut().operations;
        let Some(at) = list
            .iter()
            .position(|o| &o.owner == me && &o.target == target)
        else {
            return "The operation is already over.".into();
        };
        if option == 2 {
            list.remove(at);
            self.shift_network(me, target, -4);
            return "The operation is cancelled, and your people return.".into();
        }
        let o = &mut list[at];
        let (good, bad) = match option {
            0 => {
                o.ready = CampaignDay::new(o.ready.units() + 30);
                (8, -6)
            }
            1 => (10, 4),
            _ => turn.change(),
        };
        o.chance = (o.chance + good).clamp(10, 90);
        o.exposure = (o.exposure + bad).clamp(5, 80);
        format!(
            "{}% chance of success, {}% chance of being caught.",
            o.chance, o.exposure
        )
    }
    fn settle_suspect(
        &mut self,
        content: &Content,
        me: &CountryId,
        who: &str,
        guilty: bool,
        option: usize,
        believed: bool,
    ) -> String {
        // The traitor may have left between the report and the decision.
        let guilty = guilty && self.leak(me).is_some();
        match (option, guilty) {
            (0, true) => {
                self.plug_leak(content, me, true);
                self.nation_mut(me).gain_prestige(2);
                format!("{who} confesses during questioning.")
            }
            (0, false) => {
                self.shift_approval(me, -2);
                let s = self.service_mut(me);
                s.abuse = (s.abuse + 12).min(100);
                format!("The court finds nothing. {who} was innocent.")
            }
            (1, true) if believed => {
                let by = self.leak(me).map(|l| l.0);
                self.plug_leak(content, me, false);
                if let Some(by) = by {
                    self.add_asset(AssetKind::Deception, me, &by, 360);
                }
                "The other side believes the false papers.".into()
            }
            (1, true) => {
                if let Some((by, officer)) = self.leak(me) {
                    match officer {
                        Some(o) => self.esp_mut().officers.retain(|x| x.id != o),
                        None => self.drop_asset(AssetKind::Insider, &by, me),
                    }
                }
                format!("{who} escapes abroad before the arrest.")
            }
            (1, false) => "The false papers never reach the other side.".into(),
            (2, true) => {
                self.plug_leak(content, me, false);
                format!("{who} is retired and loses access to secret files.")
            }
            (2, false) => {
                if let Some(c) = self.countries.get_mut(me) {
                    nudge(&mut c.elite_support, -2, 0, 100);
                }
                format!("{who} leaves the service with a pension.")
            }
            _ => "The case is closed without action.".into(),
        }
    }
    /// A disloyal chief who is left alone builds a kingdom of his own.
    pub(super) fn chief_schemes(&mut self, content: &Content, id: &CountryId) {
        let open = self.is_competitive(content, id);
        if let Some(c) = self.countries.get_mut(id) {
            nudge(&mut c.elite_support, -2, 0, 100);
        }
        if let Some(p) = self.st_mut().politics.countries.get_mut(id) {
            let v = if open {
                &mut p.legitimacy
            } else {
                &mut p.loyalty
            };
            *v = (*v - 5).max(0);
        }
        let c = &mut self.service_mut(id).chief;
        c.loyalty = (c.loyalty + 8).min(100);
    }
}
