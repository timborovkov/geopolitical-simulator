//! What a finished focus does. Nearly everything goes through an existing system: a bill
//! still has to pass, a partner still decides, a great project still costs money.
use super::*;

/// A subject for a treaty that both sides put on the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusDeal {
    Trade,
    Investment,
    Energy,
    Technology,
    Research,
    Arms,
    Transit,
    Basing,
    Intelligence,
}
impl FocusDeal {
    pub fn article(self) -> TreatyArticle {
        match self {
            Self::Trade => TreatyArticle::TradeAccess,
            Self::Investment => TreatyArticle::Investment,
            Self::Energy => TreatyArticle::EnergySupply,
            Self::Technology => TreatyArticle::TechnologySharing,
            Self::Research => TreatyArticle::JointResearch,
            Self::Arms => TreatyArticle::ArmsSales,
            Self::Transit => TreatyArticle::MilitaryTransit,
            Self::Basing => TreatyArticle::BasingRights,
            Self::Intelligence => TreatyArticle::IntelligenceSharing,
        }
    }
}
/// One consequence of a focus or of an answer to a letter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FocusReward {
    /// A plain effect of the shared kind; lasting kinds stay for good.
    Gain(EffectKind, i32),
    Toward(&'static str, i32),
    World(i32),
    Region(&'static str, i32),
    Foothold(&'static str, i32),
    Spirit(&'static str),
    EndSpirit(&'static str),
    /// Put a bill on the table; the usual votes follow.
    Law(Statute),
    Claim(&'static str),
    Heat(FlashpointId, i32),
    Talks(FlashpointId, i32),
    Offer(&'static str, Pact),
    /// Offer one article and ask for another.
    Treaty(&'static str, FocusDeal, FocusDeal),
    Embassy(&'static str),
    /// By key: "eu", "nato".
    JoinOrg(&'static str),
    Cohesion(i32),
    Rivalry(&'static str),
    Factory(Good),
    Method(Good, PlantMethod),
    Project(&'static str),
    Tech(&'static str),
    Research(i32),
    Doctrine(Doctrine),
    Commander,
    Service(ServiceBranch, i32),
    Group(GroupKind, i32),
    Wing(Wing, i32),
    /// Tenths of a percent of the vote, and some order in the ranks.
    Party(i32),
    Legitimacy(i32),
    Unrest(i32),
    Loyalty(i32),
    Succession(i32),
    Infamy(i32),
    /// News that asks for a decision, some days later.
    Letter(&'static str, u32),
}
/// Whether a reward has happened.
pub(super) enum FocusDelivery {
    Done,
    /// Not possible today; try again later.
    Later,
}
/// Days a reward keeps trying before it is written off.
pub(super) const REWARD_PATIENCE: u32 = 1095;
/// Research points handed over when a technology cannot be learned outright.
const TECH_SHARE: i32 = 60;

impl FocusReward {
    pub fn icon(&self) -> &'static str {
        match self {
            Self::Gain(kind, _) => match kind {
                EffectKind::Cash | EffectKind::Income => "coins",
                EffectKind::Approval | EffectKind::PublicMood => "smiley",
                EffectKind::EnergyCapacity => "lightning",
                EffectKind::FoodCapacity => "grains",
                EffectKind::Research => "flask",
                EffectKind::Production => "factory",
                EffectKind::Army | EffectKind::Combat | EffectKind::Readiness => "shield",
                EffectKind::Navy => "anchor",
                EffectKind::Air => "airplane",
                EffectKind::Prestige => "star",
                EffectKind::Covert => "eye",
                _ => "hexagon",
            },
            Self::Toward(..) | Self::World(_) => "handshake",
            Self::Region(..) | Self::Foothold(..) => "map_pin",
            Self::Spirit(_) | Self::EndSpirit(_) => "flag_banner",
            Self::Law(_) => "gavel",
            Self::Claim(_) => "map",
            Self::Heat(_, v) if *v > 0 => "fire",
            Self::Heat(..) | Self::Talks(..) => "dove",
            Self::Offer(..) => "handshake",
            Self::Treaty(..) => "scroll",
            Self::Embassy(_) => "buildings",
            Self::JoinOrg(_) | Self::Cohesion(_) => "users_three",
            Self::Rivalry(_) => "sword",
            Self::Factory(_) => "factory",
            Self::Method(..) => "gear",
            Self::Project(_) => "hard_hat",
            Self::Tech(_) | Self::Research(_) => "atom",
            Self::Doctrine(_) => "strategy",
            Self::Commander => "medal",
            Self::Service(..) => "binoculars",
            Self::Group(..) | Self::Wing(..) | Self::Party(_) => "users",
            Self::Legitimacy(_) | Self::Loyalty(_) | Self::Succession(_) => "crown",
            Self::Unrest(_) => "fist",
            Self::Infamy(_) => "warning",
            Self::Letter(..) => "envelope",
        }
    }
    /// `Some(true)` for plainly welcome, `Some(false)` for a price, `None` for a matter
    /// of taste.
    pub fn welcome(&self) -> Option<bool> {
        match self {
            Self::Gain(EffectKind::Tension, v)
            | Self::Unrest(v)
            | Self::Infamy(v)
            | Self::Heat(_, v) => Some(*v < 0),
            Self::Gain(_, v)
            | Self::Toward(_, v)
            | Self::World(v)
            | Self::Region(_, v)
            | Self::Foothold(_, v)
            | Self::Cohesion(v)
            | Self::Service(_, v)
            | Self::Group(_, v)
            | Self::Party(v)
            | Self::Legitimacy(v)
            | Self::Loyalty(v)
            | Self::Succession(v)
            | Self::Talks(_, v) => Some(*v > 0),
            Self::Factory(_)
            | Self::Method(..)
            | Self::Tech(_)
            | Self::Research(_)
            | Self::Doctrine(_)
            | Self::Commander => Some(true),
            _ => None,
        }
    }
}
fn plus(v: i32) -> String {
    if v < 0 {
        format!("−{}", -v)
    } else {
        format!("+{v}")
    }
}
/// Name of a power or a smaller state for the middle of a sentence.
fn place(content: &Content, code: &str) -> String {
    crate::strategy::views::with_articles(&target_name(content, code))
}
impl World {
    pub fn focus_spirit_text(
        &self,
        content: &Content,
        id: &CountryId,
        spirit: &FocusSpirit,
    ) -> Vec<String> {
        spirit
            .effects
            .iter()
            .map(|(kind, amount)| {
                self.effect_text(
                    content,
                    id,
                    &Effect {
                        kind: *kind,
                        amount: *amount,
                        days: None,
                        target: None,
                    },
                )
            })
            .collect()
    }
}
impl World {
    /// When a national spirit ends.
    pub fn focus_spirit_end(
        &self,
        content: &Content,
        id: &CountryId,
        spirit: &FocusSpirit,
    ) -> String {
        match spirit.end {
            FocusSpiritEnd::Years(1) => "for a year".into(),
            FocusSpiritEnd::Years(y) => format!("for {y} years"),
            FocusSpiritEnd::While(c) => {
                format!(
                    "while this holds: {}",
                    self.focus_check(content, id, &c).line()
                )
            }
            FocusSpiritEnd::Open => "until another focus ends it".into(),
            FocusSpiritEnd::Rule => "until the system of rule changes".into(),
        }
    }
    /// One consequence as a sentence, with the present odds where others decide.
    pub fn focus_reward_text(
        &self,
        content: &Content,
        id: &CountryId,
        reward: &FocusReward,
    ) -> String {
        use FocusReward as R;
        let effect = |kind, amount, target: Option<&str>| {
            self.effect_text(
                content,
                id,
                &Effect {
                    kind,
                    amount,
                    days: None,
                    target: target.map(String::from),
                },
            )
        };
        let plan = focus_plan(id);
        match reward {
            R::Gain(kind, v) => effect(*kind, *v, None),
            R::Toward(code, v) => effect(EffectKind::Opinion, *v, Some(code)),
            R::World(v) => effect(EffectKind::Opinion, *v, Some("all")),
            R::Region(region, v) => effect(EffectKind::RegionInfluence, *v, Some(region)),
            R::Foothold(code, v) if self.is_power(code) => {
                effect(EffectKind::Opinion, *v, Some(code))
            }
            R::Foothold(code, v) => format!("{} influence share in {}", plus(*v), place(content, code)),
            R::Spirit(key) => plan.and_then(|p| p.spirit(key)).map_or_else(
                || (*key).to_string(),
                |s| {
                    format!(
                        "National spirit \"{}\": {}, {}",
                        s.name,
                        self.focus_spirit_text(content, id, s).join(", "),
                        self.focus_spirit_end(content, id, s)
                    )
                },
            ),
            R::EndSpirit(key) => format!(
                "Ends the national spirit \"{}\"",
                plan.and_then(|p| p.spirit(key)).map_or(*key, |s| s.name)
            ),
            R::Law(law) => {
                let politics = &self.st().politics.countries[id];
                if politics.law(law.category()) == *law {
                    format!("{} is law already: +10 influence instead", law.label())
                } else if let Err(why) = law.suits(&politics.regime) {
                    format!("A bill for {}. Not possible now: {why}", law.label())
                } else if politics.regime.competitive() {
                    format!("A bill goes before parliament: {}. It can still fail", law.label())
                } else {
                    format!("The ruling circle takes up a law: {}", law.label())
                }
            }
            R::Claim(code) => format!(
                "A public case against {}, ready for use in a demand or worse",
                place(content, code)
            ),
            R::Heat(at, v) => format!("{} heat in a dispute: {}", plus(*v), at.info().name),
            R::Talks(at, v) => format!("{} progress in talks: {}", plus(*v), at.info().name),
            R::Offer(code, pact) => {
                let to = CountryId((*code).into());
                let what = pact.label().to_lowercase();
                let who = place(content, code);
                if self.st().has_pact(id, &to, *pact) {
                    format!("+10 opinion with {who}, already bound to you by this: {what}")
                } else {
                    let score = self.pact_acceptance(content, id, &to, *pact).score() + 5;
                    let mood = if to == self.player {
                        "the answer is yours".to_string()
                    } else if score >= 0 {
                        "they would say yes today".to_string()
                    } else {
                        format!("they would say no today, {} points short", -score)
                    };
                    format!("+10 opinion with {who}, then an offer of a pact ({what}): {mood}")
                }
            }
            R::Treaty(code, give, want) => format!(
                "A treaty draft for {}: you give {}, they give {}. They may refuse",
                place(content, code),
                give.article().label().to_lowercase(),
                want.article().label().to_lowercase()
            ),
            R::Embassy(code) => {
                let to = CountryId((*code).into());
                let who = place(content, code);
                match self.ties(id, &to).raised() {
                    Some(level) => format!(
                        "Closer relations with {who}, if both sides are ready: {}",
                        level.label().to_lowercase()
                    ),
                    None => format!("+6 opinion with {who}"),
                }
            }
            R::JoinOrg(org) => {
                format!("An application to join the {}; its members decide", org.to_uppercase())
            }
            R::Cohesion(v) => format!("{} cohesion in every close organisation you belong to", plus(*v)),
            R::Rivalry(code) => format!("Declares {} a rival", place(content, code)),
            R::Factory(good) => format!(
                "A new plant at no cost: {}, one more level",
                good.info().industry.to_lowercase()
            ),
            R::Method(good, method) => format!(
                "{} changes its way of working: {}. Without the technology, 60 research points instead",
                good.info().industry,
                method.info().label.to_lowercase()
            ),
            R::Project(key) => project(key).map_or_else(
                || (*key).to_string(),
                |p| {
                    let status = match self.project_status(id, p) {
                        ProjectStatus::Built(_) => "already built: +4 prestige instead".into(),
                        ProjectStatus::Running(_) => "already under way: 60 research points instead".into(),
                        ProjectStatus::Ready => {
                            format!("begins as soon as there is room and money, for {} a year",
                                money_text(self.bps(content, id, p.yearly)))
                        }
                        ProjectStatus::Locked(why) => {
                            format!("waits up to three years. {why}")
                        }
                    };
                    format!("Great project \"{}\": {status}", p.name)
                },
            ),
            R::Tech(key) => tech(key).map_or_else(
                || (*key).to_string(),
                |t| {
                    if self.has_tech(id, key) {
                        format!("{} is known already: {TECH_SHARE} research points instead", t.name)
                    } else if self.focus_can_learn(id, t) {
                        format!("Technology: {}", t.name)
                    } else {
                        format!(
                            "Technology: {}, if its groundwork is done by then; otherwise {TECH_SHARE} research points",
                            t.name
                        )
                    }
                },
            ),
            R::Research(v) => format!("{} research points", plus(*v)),
            R::Doctrine(path) => {
                let staff = self.st().theatre.command(id);
                match staff.and_then(|c| c.doctrine.map(|d| (d, c.steps))) {
                    Some((d, 4)) => format!("{} is complete: +10 readiness instead", d.label()),
                    Some((d, _)) => format!("The next step of your doctrine: {}", d.label()),
                    None => format!("The staff take up a doctrine: {}", path.label()),
                }
            }
            R::Commander => {
                "An able officer takes over your least experienced formation".into()
            }
            R::Service(branch, v) => {
                format!("{} to a branch of the secret service: {}", plus(*v), branch.label().to_lowercase())
            }
            R::Group(kind, v) => format!("{} mood: {}", plus(*v), self.group_name(id, *kind)),
            R::Wing(wing, v) => format!(
                "{} weight inside the government: {}",
                plus(*v),
                wing_name(&self.st().politics.countries[id].regime, *wing).to_lowercase()
            ),
            R::Party(v) => {
                let sign = if *v < 0 { "−" } else { "+" };
                let v = v.unsigned_abs();
                format!("{sign}{}.{}% support for the governing party", v / 10, v % 10)
            }
            R::Legitimacy(v) => format!("{} legitimacy for two years", plus(*v)),
            R::Unrest(v) => format!("{} unrest for a year", plus(*v)),
            R::Loyalty(v) => format!("{} loyalty in the inner circle for two years", plus(*v)),
            R::Succession(v) => format!("{} to a settled succession", plus(*v)),
            R::Infamy(v) => format!("{} infamy", plus(*v)),
            R::Letter(_, days) => format!(
                "A surprise: something will need a decision, some {} months later",
                (days / 30).max(1)
            ),
        }
    }
    /// Carry out one consequence for a government.
    pub(super) fn focus_deliver(
        &mut self,
        content: &Content,
        id: &CountryId,
        source: &str,
        reward: &FocusReward,
    ) -> FocusDelivery {
        use FocusDelivery::{Done, Later};
        use FocusReward as R;
        let plain = |w: &mut Self, kind, amount, target: Option<&str>| {
            let effect = Effect {
                kind,
                amount,
                days: None,
                target: target.map(String::from),
            };
            w.apply_effects(content, id, &[effect], source);
        };
        let power = |code: &str| CountryId(code.into());
        match reward {
            R::Gain(kind, v) => plain(self, *kind, *v, None),
            R::Toward(code, v) => plain(self, EffectKind::Opinion, *v, Some(code)),
            R::World(v) => plain(self, EffectKind::Opinion, *v, Some("all")),
            R::Region(region, v) => plain(self, EffectKind::RegionInfluence, *v, Some(region)),
            R::Foothold(code, v) if self.is_power(code) => {
                plain(self, EffectKind::Opinion, *v, Some(code));
            }
            R::Foothold(code, v) => {
                if let Some(m) = self.st_mut().minors.get_mut(*code) {
                    m.gain(id, *v);
                }
            }
            R::Spirit(key) => self.begin_focus_spirit(content, id, key),
            R::EndSpirit(key) => self.end_focus_spirit(id, key),
            R::Law(law) => {
                let politics = &self.st().politics.countries[id];
                if politics.law(law.category()) == *law {
                    plain(self, EffectKind::Influence, 10, None);
                } else if law.suits(&politics.regime).is_err() || !self.focus_bill(id, *law) {
                    return Later;
                } else {
                    let text = if self.st().politics.countries[id].regime.competitive() {
                        format!("{source}: {} goes to drafting.", law.label())
                    } else {
                        format!("{source}: the ruling circle takes up {}.", law.label())
                    };
                    self.event(id, false, text);
                }
            }
            R::Claim(code) => self.prepare_case(content, id, code),
            R::Heat(at, v) => self.focus_stir_flashpoint(*at, *v, 0),
            R::Talks(at, v) => self.focus_stir_flashpoint(*at, 0, *v),
            R::Offer(code, pact) => {
                let to = power(code);
                let bound = self.st().has_pact(id, &to, *pact);
                let order = StrategyAction::ProposePact {
                    target: to.clone(),
                    pact: *pact,
                };
                // Goodwill comes first, so that the answer is given in its light.
                if !bound && self.strategy_terms(content, id, &order).is_err() {
                    return Later;
                }
                plain(self, EffectKind::Opinion, 10, Some(code));
                if !bound {
                    self.focus_free_order(content, id, &order);
                }
            }
            R::Treaty(code, give, want) => {
                let order = StrategyAction::Statecraft(StatecraftOrder::ProposeTreaty {
                    target: power(code),
                    draft: TreatyDraft {
                        give: vec![give.article()],
                        want: vec![want.article()],
                        years: 5,
                        favour: false,
                    },
                });
                if self.strategy_terms(content, id, &order).is_err() {
                    return Later;
                }
                self.focus_free_order(content, id, &order);
            }
            R::Embassy(code) => {
                let to = power(code);
                if self.ties(id, &to).raised().is_none() {
                    plain(self, EffectKind::Opinion, 6, Some(code));
                } else {
                    let order =
                        StrategyAction::Statecraft(StatecraftOrder::Embassy(EmbassyOrder::Raise {
                            target: to,
                        }));
                    if self.strategy_terms(content, id, &order).is_err() {
                        return Later;
                    }
                    self.focus_free_order(content, id, &order);
                }
            }
            R::JoinOrg(org) => {
                let found = self.st().statecraft.orgs.find(org).map(|o| o.id);
                let Some(org) = found else {
                    return Later;
                };
                let order =
                    StrategyAction::Statecraft(StatecraftOrder::Organisation(OrgOrder::Apply {
                        org,
                    }));
                if self.strategy_terms(content, id, &order).is_err() {
                    return Later;
                }
                self.focus_free_order(content, id, &order);
            }
            R::Cohesion(v) => {
                for b in &mut self.st_mut().statecraft.orgs.list {
                    if b.close() && b.active(&id.0) {
                        b.cohesion = (b.cohesion + v).clamp(0, 100);
                    }
                }
            }
            R::Rivalry(code) => {
                let order = StrategyAction::Statecraft(StatecraftOrder::DeclareRivalry {
                    target: power(code),
                });
                if self.strategy_terms(content, id, &order).is_ok() {
                    self.focus_free_order(content, id, &order);
                }
            }
            R::Factory(good) => {
                let cap = self.industry_cap(id, *good);
                let n = self.st_mut().industry.nations.get_mut(id).expect("nation");
                let level = &mut n.levels[good.index()];
                if *level < cap.min(200) {
                    *level += 1;
                    self.settle_provinces();
                } else {
                    plain(self, EffectKind::Cash, 12, None);
                }
            }
            R::Method(good, method) => {
                let known = method.info().tech.is_none_or(|t| self.has_tech(id, t));
                let n = self.st_mut().industry.nations.get_mut(id).expect("nation");
                if known && n.levels[good.index()] > 0 && n.methods[good.index()] != *method {
                    n.methods[good.index()] = *method;
                } else {
                    self.grant_research(id, TECH_SHARE);
                }
            }
            R::Project(key) => {
                let Some(p) = project(key) else {
                    return Done;
                };
                match self.project_status(id, p) {
                    ProjectStatus::Built(_) => plain(self, EffectKind::Prestige, 4, None),
                    ProjectStatus::Running(_) => self.grant_research(id, TECH_SHARE),
                    ProjectStatus::Locked(_) => return Later,
                    ProjectStatus::Ready => {
                        let order =
                            StrategyAction::Industry(IndustryOrder::Lab(LabOrder::StartProject {
                                project: p.key.into(),
                            }));
                        if self.strategy_terms(content, id, &order).is_err() {
                            return Later;
                        }
                        self.focus_free_order(content, id, &order);
                    }
                }
            }
            R::Tech(key) => match tech(key) {
                Some(t) if self.focus_can_learn(id, t) => self.focus_learn(content, id, t),
                _ => self.grant_research(id, TECH_SHARE),
            },
            R::Research(v) => self.grant_research(id, *v),
            R::Doctrine(path) => {
                let command = self.command_mut(id);
                if command.steps >= 4 {
                    plain(self, EffectKind::Readiness, 10, None);
                } else {
                    command.doctrine.get_or_insert(*path);
                    command.steps += 1;
                }
            }
            R::Commander => {
                let command = self.command_mut(id);
                command.officers += 1;
                let next = Commander::appoint(id, command.officers, 45);
                if let Some(f) = command
                    .formations
                    .iter_mut()
                    .min_by_key(|f| (f.commander.experience, f.id))
                    && f.commander.experience < next.experience
                {
                    let text = format!("{} takes command of the {}.", next.name, f.name);
                    f.commander = next;
                    self.event(id, false, text);
                } else {
                    plain(self, EffectKind::Readiness, 6, None);
                }
            }
            R::Service(branch, v) => {
                if let Some(s) = self.st_mut().statecraft.espionage.services.get_mut(id) {
                    let level = &mut s.levels[*branch as usize];
                    *level = (*level + v).clamp(0, 100);
                }
            }
            R::Group(kind, v) => {
                self.group_remember(id, MemoryTopic::Group(*kind), *v, 730, source);
            }
            R::Wing(wing, v) => self.focus_shift_wing(id, *wing, *v),
            R::Party(v) => self.focus_lift_party(id, *v),
            R::Legitimacy(v) => {
                self.group_remember(id, MemoryTopic::Legitimacy, *v, 730, source);
            }
            R::Unrest(v) => self.group_remember(id, MemoryTopic::Unrest, *v, 365, source),
            R::Loyalty(v) => self.group_remember(id, MemoryTopic::Loyalty, *v, 730, source),
            R::Succession(v) => {
                let p = self.polity_mut(id);
                p.succession = (p.succession + v).clamp(0, 100);
            }
            R::Infamy(v) => self.add_infamy(id, *v, source),
            R::Letter(key, days) => {
                // The post is never quite on time.
                let late = self.roll(&format!("letter:{}:{key}", id.0), 30) as u32;
                let arrives = CampaignDay::new(self.day.units() + days + late);
                let state = self.st_mut();
                let letter = PendingLetter {
                    id: state.allocate(),
                    key: (*key).into(),
                    arrives,
                };
                state
                    .focuses
                    .nations
                    .entry(id.clone())
                    .or_default()
                    .letters
                    .push(letter);
            }
        }
        Done
    }
    fn focus_can_learn(&self, id: &CountryId, t: &'static Tech) -> bool {
        matches!(
            self.tech_status(id, t),
            TechStatus::Available | TechStatus::Active(..)
        ) && self
            .national_industry(id)
            .is_some_and(|n| t.requires.iter().all(|k| n.research.known.contains(*k)))
    }
    /// An order the plan has already paid for with its own price; money still counts.
    fn focus_free_order(&mut self, content: &Content, id: &CountryId, action: &StrategyAction) {
        let Ok(quote) = self.strategy_terms(content, id, action) else {
            return;
        };
        let before = self.nation(id).influence;
        self.nation_mut(id).influence = before.max(quote.influence * 100);
        if let Err(reason) = self.apply_strategy(content, id, action) {
            // Only a lack of cash can end here, and then nothing has happened yet.
            self.event(id, false, format!("Not carried out: {reason}"));
        }
        self.nation_mut(id).influence = before;
    }
}
