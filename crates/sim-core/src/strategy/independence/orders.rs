//! What a government can answer and decide, and what follows.
use super::*;

simple_enum!(
    /// An answer to a demand. Silence is what remains when nobody answers.
    SelfRuleAnswer {
        Grant => "Grant it",
        Promise => "Promise it for later",
        Refuse => "Refuse",
        Silence => "No answer",
    }
);
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SelfRuleOrder {
    /// Answer the demand on the desk.
    Answer {
        movement: u64,
        answer: SelfRuleAnswer,
    },
    /// Raise the standing of the language without being asked.
    Language {
        movement: u64,
    },
    /// Give the provinces of the people a parliament of their own.
    Autonomy {
        movement: u64,
    },
    /// Take the parliament away again.
    Revoke {
        movement: u64,
    },
    /// How the authorities treat the movement from now on.
    Treat {
        movement: u64,
        policy: SelfRulePolicy,
    },
    /// Agree to a vote on independence and to its result.
    Vote {
        movement: u64,
    },
    /// Stop a vote that was called without agreement.
    StopVote {
        movement: u64,
    },
    /// Accept a declaration of independence.
    LetGo {
        movement: u64,
    },
    /// Declare it void and take over the offices of the provinces.
    Suspend {
        movement: u64,
    },
    /// Help a movement in another country.
    Befriend {
        movement: u64,
        help: SelfRuleHelp,
    },
    Unfriend {
        movement: u64,
    },
}
impl SelfRuleOrder {
    pub fn movement(&self) -> u64 {
        match self {
            Self::Answer { movement, .. }
            | Self::Language { movement }
            | Self::Autonomy { movement }
            | Self::Revoke { movement }
            | Self::Vote { movement }
            | Self::StopVote { movement }
            | Self::LetGo { movement }
            | Self::Suspend { movement }
            | Self::Befriend { movement, .. }
            | Self::Unfriend { movement }
            | Self::Treat { movement, .. } => *movement,
        }
    }
}
/// Days between two changes of treatment.
const POLICY_LASTS: u32 = 180;

impl World {
    /// Taxes a year that stay in the provinces of a people once they govern themselves.
    fn autonomy_share(&self, m: &SelfRuleMovement) -> i32 {
        self.self_rule_provinces(m)
            .iter()
            .filter(|p| !self.st().rebels.home_rule.contains_key(*p))
            .filter_map(|p| province_profile(p))
            .map(|p| (p.economy / 12).clamp(1, 12))
            .sum()
    }
    fn autonomy_terms(
        &self,
        content: &Content,
        m: &SelfRuleMovement,
        q: &mut Quote,
    ) -> Result<(), String> {
        if self.self_rule_status(m) == SelfRuleStatus::Real {
            return Err("They already have a parliament of their own.".into());
        }
        let places: Vec<String> = self.self_rule_provinces(m);
        if places.is_empty() {
            return Err("They live in no province outside the capital.".into());
        }
        if (places.iter()).any(|p| {
            self.rb().rising_in(p).is_some_and(RebelRising::armed)
                || self.st().theatre.ground.contains_key(p)
        }) {
            return Err("There is fighting in their provinces. End it first.".into());
        }
        let names: Vec<String> = places
            .iter()
            .map(|p| self.province_name(content, p))
            .collect();
        q.influence = 35 + 5 * (places.len() as i32 - 1);
        q.lines
            .push(format!("Own parliament for {}", names.join(", ")));
        q.lines
            .push("Support for the movement settles about 18 lower".into());
        q.lines.push(format!(
            "Its own taxes: {} a year less for you",
            money_text(bps(content, &m.country, self.autonomy_share(m)))
        ));
        if !self.polity(&m.country).regime.competitive() {
            q.lines
                .push("The ruling circle dislikes it: −3 loyalty".into());
        }
        Ok(())
    }
    fn language_terms(
        &self,
        content: &Content,
        m: &SelfRuleMovement,
        q: &mut Quote,
    ) -> Result<(), String> {
        let Some(next) = LanguageStatus::ALL.get(m.language as usize + 1) else {
            return Err("Their language is already official.".into());
        };
        q.influence = 15;
        q.cash = Money(bps(content, &m.country, 2));
        q.lines.push(format!(
            "The language of the {} becomes: {}",
            m.group(),
            next.label().to_lowercase()
        ));
        q.lines
            .push("Teachers, forms and signs have to be paid for".into());
        q.lines
            .push("Support for the movement settles 5 to 8 lower".into());
        Ok(())
    }
    pub(in crate::strategy) fn self_rule_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &SelfRuleOrder,
    ) -> Result<Quote, String> {
        let m = self
            .ind()
            .movement(order.movement())
            .ok_or("That movement no longer exists.")?;
        match order {
            SelfRuleOrder::Befriend { help, .. } => {
                let mut q = Quote::default();
                self.friend_terms(content, actor, m, *help, &mut q)?;
                return Ok(q);
            }
            SelfRuleOrder::Unfriend { .. } => {
                if !m.friends.contains_key(actor) {
                    return Err("You are not helping them.".into());
                }
                let mut q = Quote::default();
                q.lines.push("The help stops today".into());
                return Ok(q);
            }
            _ => {}
        }
        if &m.country != actor {
            return Err("That is another government's affair.".into());
        }
        let refusal = SelfRuleAnswer::Refuse;
        if m.self_rule == SelfRuleStatus::Separate
            && !matches!(order, SelfRuleOrder::Answer { answer, .. } if *answer == refusal)
        {
            return Err("The government does not control these provinces.".into());
        }
        let mut q = Quote::default();
        match order {
            SelfRuleOrder::Language { .. } => self.language_terms(content, m, &mut q)?,
            SelfRuleOrder::Autonomy { .. } => self.autonomy_terms(content, m, &mut q)?,
            SelfRuleOrder::Answer { answer, .. } => {
                let d = m.demand.as_ref().ok_or("There is no open demand.")?;
                match answer {
                    SelfRuleAnswer::Grant => match d.aim {
                        SelfRuleAim::Rights => self.language_terms(content, m, &mut q)?,
                        SelfRuleAim::Autonomy => self.autonomy_terms(content, m, &mut q)?,
                        SelfRuleAim::Federation => {
                            return Err(
                                "A federal state needs an amendment of the constitution.".into()
                            );
                        }
                        SelfRuleAim::Independence => {
                            self.vote_terms(m, &mut q)?;
                        }
                    },
                    SelfRuleAnswer::Promise => {
                        if d.aim == SelfRuleAim::Independence {
                            return Err(
                                "No government can promise that a part of the state will leave."
                                    .into(),
                            );
                        }
                        if m.promised.is_some() {
                            return Err("You promised it before. They want to see it now.".into());
                        }
                        q.influence = 10;
                        q.lines.push("The question rests for three years".into());
                        q.lines
                            .push("A broken promise is remembered longer than a refusal".into());
                    }
                    SelfRuleAnswer::Refuse => {
                        q.lines
                            .push("Remembered wrongs +8, and support grows".into());
                        q.lines.push(match m.temper.refusals() - m.refusals {
                            ..=1 => "After this refusal they will ask for more".into(),
                            n => format!("After {n} more refusals they will ask for more"),
                        });
                    }
                    SelfRuleAnswer::Silence => return Err("Say yes, no or later.".into()),
                }
            }
            SelfRuleOrder::Befriend { .. } | SelfRuleOrder::Unfriend { .. } => {}
            SelfRuleOrder::Vote { .. } => {
                if m.vote.is_none() && m.aim != SelfRuleAim::Independence {
                    return Err("They are not asking for independence.".into());
                }
                self.vote_terms(m, &mut q)?;
            }
            SelfRuleOrder::StopVote { .. } => {
                match &m.vote {
                    None => return Err("Nobody has called a vote.".into()),
                    Some(v) if v.agreed => {
                        return Err("You have agreed to this vote.".into());
                    }
                    Some(_) => {}
                }
                q.influence = 20;
                q.lines
                    .push("Organisation −6, remembered wrongs +15".into());
                q.lines
                    .push("−4 opinion with every elected government".into());
                q.lines
                    .push("Closing a lawful way makes an armed one more likely".into());
            }
            SelfRuleOrder::LetGo { .. } => {
                if m.declared.is_none() {
                    return Err("They have not declared independence.".into());
                }
                let places: Vec<String> = self
                    .leaving(m)
                    .iter()
                    .map(|p| self.province_name(content, p))
                    .collect();
                q.influence = 10;
                q.lines.push(format!("You give up {}", places.join(", ")));
                q.lines.push(
                    "−4 prestige and −3 approval, half of what losing them would cost".into(),
                );
            }
            SelfRuleOrder::Suspend { .. } => {
                if m.declared.is_none() {
                    return Err("They have not declared independence.".into());
                }
                q.influence = 40;
                q.lines
                    .push("Their parliament is dissolved and its leaders are arrested".into());
                q.lines
                    .push("Organisation −15, remembered wrongs +25".into());
                q.lines
                    .push("−6 opinion with every elected government".into());
                q.lines.push("Some of them may take up arms".into());
            }
            SelfRuleOrder::Revoke { .. } => {
                if self.self_rule_status(m) != SelfRuleStatus::Real {
                    return Err("They have no parliament of their own.".into());
                }
                let federal = self.basic_law(actor).is_some()
                    && self.provision(actor, Article::Territory) == Provision::FederalState;
                if federal {
                    return Err("The constitution protects the regions of a federal state.".into());
                }
                q.influence = 45;
                q.lines.push("Their taxes flow to the capital again".into());
                q.lines
                    .push("Remembered wrongs +25: support for the movement rises for years".into());
                if self.polity(actor).regime.competitive() {
                    q.lines.push("−4 approval at home".into());
                }
                q.lines
                    .push("−4 opinion with every elected government".into());
            }
            SelfRuleOrder::Treat { policy, .. } => {
                if m.policy == *policy {
                    return Err("That is how it is treated now.".into());
                }
                let ready = m
                    .policy_since
                    .map(|d| CampaignDay::new(d.units() + POLICY_LASTS));
                if let Some(ready) = ready.filter(|d| *d > self.day) {
                    return Err(format!(
                        "The authorities need until {} to carry out the last change.",
                        spelled(ready)
                    ));
                }
                if *policy == SelfRulePolicy::Suppressed
                    && self.basic_law(actor).is_some()
                    && self.provision(actor, Article::Assembly) == Provision::AssemblyProtected
                {
                    return Err(
                        "The constitution protects parties and meetings. No court would allow it."
                            .into(),
                    );
                }
                q.influence = match policy {
                    SelfRulePolicy::Lawful => 10,
                    SelfRulePolicy::Watched => 15,
                    SelfRulePolicy::Suppressed => 30,
                };
                match policy {
                    SelfRulePolicy::Lawful => {
                        q.lines
                            .push("Parties, papers and meetings are legal".into());
                        q.lines
                            .push("Organisation grows, wrongs are slowly forgotten".into());
                    }
                    SelfRulePolicy::Watched => {
                        q.lines.push("Agents, files and some closed offices".into());
                        q.lines.push("Organisation grows more slowly".into());
                    }
                    SelfRulePolicy::Suppressed => {
                        q.lines
                            .push("Arrests and bans: organisation falls by 2 a month".into());
                        q.lines.push(
                            "Remembered wrongs grow every other month and support with them".into(),
                        );
                        q.lines.push(format!(
                            "Police: {} a year, public mood −1",
                            money_text(bps(content, actor, 3 + self.self_rule_strength(m) / 12))
                        ));
                        q.lines
                            .push("−3 opinion with every elected government".into());
                    }
                }
            }
        }
        Ok(q)
    }
    pub(in crate::strategy) fn self_rule_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &SelfRuleOrder,
        quote: &Quote,
    ) -> Result<(), String> {
        if quote.cash.0 > 0 {
            self.strategy_spend(
                id,
                Account::Firms,
                quote.cash.0,
                if matches!(order, SelfRuleOrder::Befriend { .. }) {
                    "Movements abroad"
                } else {
                    "Language rights"
                },
                false,
            );
        }
        match order {
            SelfRuleOrder::Answer { movement, answer } => {
                self.answer_self_rule(content, *movement, *answer);
            }
            SelfRuleOrder::Language { movement } => self.raise_language(content, *movement),
            SelfRuleOrder::Autonomy { movement } => self.grant_autonomy(content, *movement),
            SelfRuleOrder::Vote { movement } => self.agree_vote(content, *movement),
            SelfRuleOrder::StopVote { movement } => self.stop_vote(content, *movement),
            SelfRuleOrder::LetGo { movement } => {
                let m = self.ind().movement(*movement).ok_or("That is over.")?;
                let area = self.leaving(m);
                self.separate_self_rule(content, *movement, area, true);
            }
            SelfRuleOrder::Suspend { movement } => self.suspend_self_rule(content, *movement),
            SelfRuleOrder::Befriend { movement, help } => {
                self.befriend(content, id, *movement, *help);
            }
            SelfRuleOrder::Unfriend { movement } => self.unfriend(content, id, *movement),
            SelfRuleOrder::Revoke { movement } => self.revoke_autonomy(content, *movement),
            SelfRuleOrder::Treat { movement, policy } => {
                let day = self.day;
                let m = self.self_rule_mut(*movement).ok_or("That is over.")?;
                m.policy = *policy;
                m.policy_since = Some(day);
                let m = m.clone();
                let place = name(content, id);
                let text = match policy {
                    SelfRulePolicy::Lawful => {
                        format!("{place} lets the {} organise freely.", m.phrase())
                    }
                    SelfRulePolicy::Watched => {
                        format!("{place} puts the {} under watch.", m.phrase())
                    }
                    SelfRulePolicy::Suppressed => {
                        format!("{place} bans the {} and arrests its leaders.", m.phrase())
                    }
                };
                self.note_self_rule(&m, &text);
                if *policy == SelfRulePolicy::Suppressed {
                    self.elected_frown(id, 3);
                    self.world_news(&[id], &text);
                } else {
                    self.event(id, false, text);
                }
            }
        }
        self.self_rule_accounts(id);
        Ok(())
    }
    /// Elected governments think less of a state for what it did.
    pub(super) fn elected_frown(&mut self, id: &CountryId, by: i32) {
        let others: Vec<CountryId> = self
            .st()
            .politics
            .countries
            .iter()
            .filter(|(c, p)| *c != id && p.regime.competitive())
            .map(|(c, _)| c.clone())
            .collect();
        for c in others {
            self.st_mut().shift_opinion(id, &c, -by);
        }
    }
    fn raise_language(&mut self, content: &Content, movement: u64) {
        let Some(m) = self.self_rule_mut(movement) else {
            return;
        };
        if let Some(next) = LanguageStatus::ALL.get(m.language as usize + 1) {
            m.language = *next;
        }
        let m = m.clone();
        let text = format!(
            "{} raises the standing of the language of the {}: {}.",
            name(content, &m.country),
            m.group(),
            m.language.label().to_lowercase()
        );
        self.note_self_rule(&m, &text);
        self.world_news(&[&m.country], &text);
    }
    pub(in crate::strategy) fn grant_autonomy(&mut self, content: &Content, movement: u64) {
        let Some(m) = self.ind().movement(movement).cloned() else {
            return;
        };
        let day = self.day;
        let places = self.self_rule_provinces(&m);
        for p in &places {
            self.rb_mut().home_rule.entry(p.clone()).or_insert(day);
        }
        if let Some(m) = self.self_rule_mut(movement) {
            m.self_rule = SelfRuleStatus::Real;
        }
        if !self.polity(&m.country).regime.competitive() {
            let p = self.polity_mut(&m.country);
            p.loyalty = (p.loyalty - 3).max(0);
        }
        let names: Vec<String> = places
            .iter()
            .map(|p| self.province_name(content, p))
            .collect();
        let text = format!(
            "{} gives {} {}.",
            name(content, &m.country),
            names.join(" and "),
            if names.len() == 1 {
                "a parliament of its own"
            } else {
                "a parliament of their own"
            }
        );
        self.note_self_rule(&m, &text);
        self.world_news(&[&m.country], &text);
        let mut about = vec![m.country.0.as_str()];
        about.extend(places.iter().map(String::as_str));
        self.record_statehood(&about, &text);
    }
    fn revoke_autonomy(&mut self, content: &Content, movement: u64) {
        let Some(m) = self.ind().movement(movement).cloned() else {
            return;
        };
        for p in self.self_rule_provinces(&m) {
            self.rb_mut().home_rule.remove(&p);
        }
        if let Some(m) = self.self_rule_mut(movement) {
            m.self_rule = SelfRuleStatus::None;
            m.memory = (m.memory + 25).min(100);
            m.next_demand = None;
        }
        if self.polity(&m.country).regime.competitive() {
            self.shift_approval(&m.country, -4);
        }
        self.elected_frown(&m.country, 4);
        let text = format!(
            "{} closes the parliament of the {}.",
            name(content, &m.country),
            m.group()
        );
        self.note_self_rule(&m, &text);
        self.world_news(&[&m.country], &text);
        self.record_statehood(&[&m.country.0], &text);
    }
    pub(super) fn answer_self_rule(
        &mut self,
        content: &Content,
        movement: u64,
        answer: SelfRuleAnswer,
    ) {
        let day = self.day;
        let next = CampaignDay::new(day.units() + NEXT_DEMAND);
        let Some(m) = self.self_rule_mut(movement) else {
            return;
        };
        let Some(d) = m.demand.take() else {
            return;
        };
        m.next_demand = Some(next);
        let broken = m.promised.take() == Some(d.aim);
        match answer {
            SelfRuleAnswer::Grant => {}
            SelfRuleAnswer::Promise => m.promised = Some(d.aim),
            SelfRuleAnswer::Refuse | SelfRuleAnswer::Silence => {
                m.refusals += 1;
                let wrong = if answer == SelfRuleAnswer::Refuse {
                    8
                } else {
                    5
                };
                m.memory = (m.memory + wrong + if broken { 10 } else { 0 }).min(100);
            }
        }
        let m = m.clone();
        let place = name(content, &m.country);
        let what = d.aim.demand();
        let text = match answer {
            SelfRuleAnswer::Grant => {
                match d.aim {
                    SelfRuleAim::Rights => self.raise_language(content, movement),
                    SelfRuleAim::Independence => self.agree_vote(content, movement),
                    _ => self.grant_autonomy(content, movement),
                }
                return;
            }
            SelfRuleAnswer::Promise => {
                format!("{place} promises the {} {what}.", m.phrase())
            }
            SelfRuleAnswer::Refuse if broken => {
                format!("{place} breaks its promise to the {}.", m.phrase())
            }
            SelfRuleAnswer::Refuse => format!("{place} refuses the {} {what}.", m.phrase()),
            SelfRuleAnswer::Silence => {
                format!("{place} leaves the {} without an answer.", m.phrase())
            }
        };
        self.note_self_rule(&m, &text);
        self.event(&m.country.clone(), false, text);
        if m.refusals >= m.temper.refusals()
            && d.aim == m.aim
            && let Some(aim) = SelfRuleAim::ALL.get(m.aim as usize + 1)
        {
            self.raise_aim(content, &m, *aim);
        }
    }
}
