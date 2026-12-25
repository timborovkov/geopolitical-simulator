//! Orders about the constitution, and how governments the player does not run give them.
use super::*;

/// One order of a government about its own constitution.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CharterOrder {
    /// Propose a new value for one article.
    Amend {
        to: Provision,
        route: AmendRoute,
    },
    /// Ask people and members to vote for the change under way.
    Canvass,
    WithdrawAmendment,
    /// Begin to prepare a new political order.
    Prepare {
        aim: Overhaul,
    },
    TakeStep {
        step: OverhaulStep,
    },
    Launch {
        road: OverhaulRoad,
    },
    DropPlans,
    /// The reigning monarch gives the crown to the first in line.
    Abdicate,
    /// Move somebody to the front of the line of succession.
    NameHeir {
        heir: u32,
    },
    /// Begin a programme that builds up one part of the state.
    Reform {
        what: StateReform,
    },
    /// Answer the question of a missing parliament.
    Interim {
        answer: InterimAnswer,
    },
}
impl World {
    pub(in crate::strategy) fn charter_terms(
        &self,
        content: &Content,
        id: &CountryId,
        order: &CharterOrder,
    ) -> Result<Quote, String> {
        let mut q = Quote::default();
        let b = self
            .basic_law(id)
            .ok_or("This country has no constitution on record.")?;
        let p = self.polity(id);
        match order {
            CharterOrder::Amend { to, route } => {
                self.amendment_bar(id, *to, *route)?;
                let look = self.amendment_outlook(id, *to, *route);
                q.influence = match route {
                    AmendRoute::Regular => 30,
                    AmendRoute::Assembly => 60,
                    AmendRoute::Decree => 20,
                    AmendRoute::Breach => 50,
                };
                q.days = Some(look.days);
                q.lines.push(to.definition().text.into());
                q.lines.extend(self.tenure_lines(id, *to));
                q.lines.push(format!(
                    "{}% chance of success as things stand",
                    look.chance
                ));
                for (stage, reasons) in &look.stages {
                    if stage.need > 0 {
                        let yes: i32 = reasons.iter().map(|(_, v)| v).sum();
                        q.lines.push(format!(
                            "{}: about {}% in favour, {}% needed",
                            stage.body,
                            yes.clamp(1, 99),
                            stage.need
                        ));
                    }
                }
                if *route == AmendRoute::Breach {
                    q.lines
                        .push("If officials refuse, the government is likely to fall".into());
                    q.lines
                        .push("−14 legitimacy for 4 years even if it holds".into());
                }
                for law in p.statutes().filter(|l| to.forbids(*l)) {
                    q.lines
                        .push(format!("Ends the law on {}", law.label().to_lowercase()));
                }
            }
            CharterOrder::Canvass => {
                let a = b
                    .amendment
                    .as_ref()
                    .ok_or("No change of the constitution is under way.")?;
                if a.campaign >= 9 {
                    return Err("Everybody has heard the arguments.".into());
                }
                q.influence = 25;
                q.lines = vec!["+3 points in the votes still to come".into()];
            }
            CharterOrder::WithdrawAmendment => {
                b.amendment
                    .as_ref()
                    .ok_or("No change of the constitution is under way.")?;
                q.lines = vec![
                    "The article stays as it is".into(),
                    "−2 legitimacy for a year".into(),
                ];
            }
            CharterOrder::Prepare { aim } => {
                if b.overhaul.is_some() {
                    return Err("Another change is already being prepared.".into());
                }
                if p.transition.is_some() || p.upheaval.is_some() {
                    return Err("The state must settle first.".into());
                }
                if let Some(day) = p.cooldowns.get(OVERHAUL_KEY) {
                    return Err(format!(
                        "Nobody will follow another attempt before {}.",
                        spelled(*day)
                    ));
                }
                self.overhaul_bar(id, *aim)?;
                let look = self.overhaul_outlook(content, id, *aim);
                let pace: i32 = look.pace.iter().map(|(_, v)| v).sum();
                q.influence = 60;
                q.lines.push(aim.text().into());
                q.lines.push(if pace > 0 {
                    format!(
                        "About {} years of preparation before a vote",
                        (LAWFUL_GROUNDWORK / pace / 12).max(1)
                    )
                } else {
                    "Preparation gets nowhere as things stand".into()
                });
                q.lines
                    .push("Groups that would lose turn against the government at once".into());
                q.lines.extend(look.warnings);
            }
            CharterOrder::TakeStep { step } => {
                let o = b
                    .overhaul
                    .as_ref()
                    .ok_or("No change of the political order is being prepared.")?;
                if o.steps.contains(step) {
                    return Err("Already done.".into());
                }
                if let Some(day) = p.cooldowns.get(STEP_KEY) {
                    return Err(format!(
                        "The last step still takes effect. Next from {}.",
                        spelled(*day)
                    ));
                }
                let gdp = content.country(id).map_or(1, |d| d.gdp.units().max(1));
                q.lines.push("+3 groundwork a month".into());
                match step {
                    OverhaulStep::Campaign => {
                        q.influence = 40;
                        q.cash = Money(gdp / 5000);
                        q.lines.push("+6 in the vote".into());
                    }
                    OverhaulStep::Placements => {
                        q.influence = 40;
                        q.lines.push("+15 if power is taken by force".into());
                        q.lines
                            .push("Officials become less able and less honest".into());
                        if o.aim.direction(&p.regime) < 0 {
                            q.lines.push("Courts lose independence year by year".into());
                        }
                        q.lines.push("−6 legitimacy for 2 years".into());
                    }
                    OverhaulStep::Guarantees => {
                        q.influence = 30;
                        q.cash = Money(gdp / 2500);
                        q.lines
                            .push("Halves the fear of those who now hold power".into());
                        q.lines
                            .push("−4 legitimacy for 2 years: old crimes go unpunished".into());
                    }
                    OverhaulStep::RoundTable => {
                        if self.overhaul_backing(id, o.aim) < 0 {
                            return Err(
                                "Too many groups reject the aim to sit down and agree on it."
                                    .into(),
                            );
                        }
                        q.influence = 50;
                        q.lines.push("+10 in the vote".into());
                    }
                }
            }
            CharterOrder::Launch { road } => {
                let o = b
                    .overhaul
                    .as_ref()
                    .ok_or("No change of the political order is being prepared.")?;
                if o.launched.is_some() {
                    return Err("The decision is already set.".into());
                }
                if p.transition.is_some() || p.upheaval.is_some() {
                    return Err("The state must settle first.".into());
                }
                let need = match road {
                    OverhaulRoad::Lawful => LAWFUL_GROUNDWORK,
                    OverhaulRoad::Force => FORCE_GROUNDWORK,
                };
                if o.groundwork < need {
                    return Err(format!(
                        "Too early: groundwork stands at {}%, {}% is needed.",
                        o.groundwork / 10,
                        need / 10
                    ));
                }
                q.influence = 80;
                q.days = Some(overhaul_days(*road));
                q.lines.push(format!(
                    "{}% chance of success",
                    self.overhaul_chance(id, o.aim, *road)
                ));
                if *road == OverhaulRoad::Force {
                    q.lines.push(
                        "If it fails: −28 legitimacy, unrest and a likely fall from power".into(),
                    );
                    q.lines.push(
                        "People may be hurt, and elected governments will not forget it".into(),
                    );
                } else {
                    q.lines.push(
                        "If it fails: −12 legitimacy for 3 years and an early election".into(),
                    );
                }
            }
            CharterOrder::DropPlans => {
                let o = b
                    .overhaul
                    .as_ref()
                    .ok_or("No change of the political order is being prepared.")?;
                if o.launched.is_some() {
                    return Err("The decision is already set.".into());
                }
                q.lines = vec![
                    "All groundwork is lost".into(),
                    "Opponents calm down within months".into(),
                ];
            }
            CharterOrder::Abdicate => {
                let c = b.crown.as_ref().ok_or("This country has no monarch.")?;
                if c.heirs.is_empty() {
                    return Err("Nobody is in line for the crown.".into());
                }
                if c.disputed_until.is_some() {
                    return Err("The crown is disputed. It cannot be passed on now.".into());
                }
                q.influence = 40;
                let safe: i32 = self.succession_reasons(id).iter().map(|(_, v)| v).sum();
                q.lines.push(format!(
                    "{}% chance of an undisputed succession",
                    safe.clamp(5, 97)
                ));
            }
            CharterOrder::NameHeir { heir } => {
                let c = b.crown.as_ref().ok_or("This country has no monarch.")?;
                if !b.has(Provision::RulingCrown) {
                    return Err("The law of succession names the heir, not the government.".into());
                }
                let h = c.heirs.get(*heir as usize).ok_or("Unknown heir.")?;
                if *heir == 0 {
                    return Err("Already first in line.".into());
                }
                if let Some(day) = p.cooldowns.get(HEIR_KEY) {
                    return Err(format!(
                        "The line of succession is settled until {}.",
                        spelled(*day)
                    ));
                }
                q.influence = 35;
                q.lines.push(format!(
                    "An heir aged {} moves to the front",
                    self.heir_age(h)
                ));
                q.lines
                    .push("+15 to the claim of the new heir, −10 to every other".into());
                q.lines
                    .push("−8 loyalty of the inner circle for 2 years".into());
            }
            CharterOrder::Reform { what } => {
                if let Some(r) = &b.programme {
                    return Err(format!(
                        "One programme at a time. {} runs until {}.",
                        r.what.label(),
                        spelled(r.until)
                    ));
                }
                let now = b.capacity.part(*what);
                if now >= 940 {
                    return Err("There is little left to improve.".into());
                }
                let gdp = content.country(id).map_or(1, |d| d.gdp.units().max(1));
                let gain = ((1000 - now) / 180).max(1) * REFORM_DAYS as i32 / 30;
                q.influence = 35;
                q.cash = Money(gdp / 300);
                q.days = Some(REFORM_DAYS);
                q.lines.push(format!(
                    "{}: from {}% to about {}% in three years",
                    what.label(),
                    now / 10,
                    (now + gain).min(1000) / 10
                ));
                q.lines
                    .push("Laws and orders are carried out more fully".into());
                if *what == StateReform::Honesty {
                    q.lines.push(
                        "Business and officials who gain from bribes resist for 2 years".into(),
                    );
                }
            }
            CharterOrder::Interim { answer } => return self.interim_quote(id, *answer),
        }
        Ok(q)
    }
    pub(in crate::strategy) fn charter_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &CharterOrder,
        quote: &Quote,
    ) -> Result<(), String> {
        if quote.cash.0 > 0 {
            self.strategy_spend(
                id,
                Account::Firms,
                quote.cash.0,
                "Constitutional reform",
                false,
            );
        }
        match order {
            CharterOrder::Reform { what } => {
                let until = CampaignDay::new(self.day.units() + REFORM_DAYS);
                self.charter_mut(id).programme = Some(StateProgramme { what: *what, until });
                if *what == StateReform::Honesty {
                    for k in [GroupKind::Business, GroupKind::CivilService] {
                        self.group_remember(
                            id,
                            MemoryTopic::Group(k),
                            -5,
                            730,
                            "Campaign against bribery",
                        );
                    }
                }
                self.record_politics(
                    id,
                    false,
                    format!("State reform begins: {}.", what.label().to_lowercase()),
                );
            }
            CharterOrder::Interim { answer } => self.answer_interim(id, *answer),
            CharterOrder::Amend { to, route } => self.begin_amendment(id, *to, *route),
            CharterOrder::Canvass => {
                let a = self
                    .charter_mut(id)
                    .amendment
                    .as_mut()
                    .ok_or("Nothing under way.")?;
                a.campaign += 3;
                self.event(id, false, "Ministers tour the country for the new article.");
            }
            CharterOrder::WithdrawAmendment => {
                self.charter_mut(id).amendment = None;
                self.group_remember(
                    id,
                    MemoryTopic::Legitimacy,
                    -2,
                    365,
                    "Constitutional change withdrawn",
                );
                self.record_politics(
                    id,
                    false,
                    "The change of the constitution is withdrawn.".into(),
                );
            }
            CharterOrder::Prepare { aim } => {
                let started = self.day;
                self.charter_mut(id).overhaul = Some(OverhaulPlan {
                    aim: *aim,
                    groundwork: 0,
                    started,
                    steps: vec![],
                    launched: None,
                });
                self.record_politics(
                    id,
                    true,
                    format!(
                        "The government begins to prepare a new order: {}.",
                        aim.label().to_lowercase()
                    ),
                );
            }
            CharterOrder::TakeStep { step } => {
                let o = self
                    .charter_mut(id)
                    .overhaul
                    .as_mut()
                    .ok_or("Nothing is being prepared.")?;
                o.steps.push(*step);
                o.steps.sort_unstable();
                self.set_politics_cooldown(id, STEP_KEY.into(), 180);
                match step {
                    OverhaulStep::Placements => {
                        let c = &mut self.charter_mut(id).capacity;
                        c.officials = (c.officials - 40).max(0);
                        c.honesty = (c.honesty - 30).max(0);
                        self.group_remember(
                            id,
                            MemoryTopic::Legitimacy,
                            -6,
                            730,
                            "Posts given for loyalty",
                        );
                    }
                    OverhaulStep::Guarantees => {
                        self.group_remember(
                            id,
                            MemoryTopic::Legitimacy,
                            -4,
                            730,
                            "Old crimes go unpunished",
                        );
                    }
                    _ => {}
                }
                self.record_politics(id, false, format!("{} is under way.", step.label()));
            }
            CharterOrder::Launch { road } => self.launch_overhaul(id, *road),
            CharterOrder::DropPlans => {
                self.charter_mut(id).overhaul = None;
                self.set_politics_cooldown(id, OVERHAUL_KEY.into(), 365);
                self.record_politics(
                    id,
                    true,
                    "Plans for a new political order are dropped.".into(),
                );
            }
            CharterOrder::Abdicate => self.pass_crown(content, id, "The monarch abdicates"),
            CharterOrder::NameHeir { heir } => {
                let crown = self.charter_mut(id).crown.as_mut().ok_or("No crown.")?;
                let mut h = crown.heirs.remove(*heir as usize);
                h.claim = (h.claim + 15).min(100);
                for other in &mut crown.heirs {
                    other.claim = (other.claim - 10).max(0);
                }
                crown.heirs.insert(0, h);
                self.set_politics_cooldown(id, HEIR_KEY.into(), 730);
                self.group_remember(
                    id,
                    MemoryTopic::Loyalty,
                    -8,
                    730,
                    "The line of succession was changed",
                );
                self.record_politics(id, true, "The monarch names a new first in line.".into());
            }
        }
        Ok(())
    }
    fn capacity_ai(&mut self, content: &Content, id: &CountryId) {
        if let Some(i) = self.charter(id).interim
            && self.ai_chance(id, "interim", 4 + i.pressure / 8)
        {
            let calm = i.pressure < 45;
            let answer = match i.promised {
                // Some governments find a reason to wait.
                Some(d) if d.units() < self.day.units() + 60 && calm => Some(InterimAnswer::Delay),
                Some(_) => None,
                None if calm => Some(InterimAnswer::Council),
                None => Some(InterimAnswer::Promise),
            };
            if let Some(answer) = answer {
                let order = CharterOrder::Interim { answer };
                self.ai_order(content, id, StrategyAction::Charter(order));
            }
        }
        let c = self.charter(id).capacity;
        let weakest = StateReform::ALL
            .iter()
            .copied()
            .min_by_key(|r| c.part(*r))
            .expect("reforms");
        // Rulers who depend on favours rarely start with the courts or with bribery.
        let closed = !self.polity(id).regime.competitive();
        let what = if closed && matches!(weakest, StateReform::Courts | StateReform::Honesty) {
            StateReform::Officials
        } else {
            weakest
        };
        if c.part(what) < 600
            && self.charter(id).programme.is_none()
            && self.countries[id].approval >= 40
            && self.ai_chance(id, "reform", 2)
        {
            self.ai_order(
                content,
                id,
                StrategyAction::Charter(CharterOrder::Reform { what }),
            );
        }
    }
    /// Once a month for every government the player does not run.
    pub(in crate::strategy) fn charters_ai(&mut self, content: &Content, id: &CountryId) {
        let give =
            |w: &mut Self, o: CharterOrder| w.ai_order(content, id, StrategyAction::Charter(o));
        self.capacity_ai(content, id);
        let b = self.charter(id);
        if let Some(plan) = b.overhaul.clone() {
            if plan.launched.is_some() {
                return;
            }
            let lawful = self.overhaul_chance(id, plan.aim, OverhaulRoad::Lawful);
            let force = self.overhaul_chance(id, plan.aim, OverhaulRoad::Force);
            let hard = self.assertiveness(content, id) >= AMBITIOUS;
            if plan.groundwork >= LAWFUL_GROUNDWORK && lawful >= 60 {
                give(
                    self,
                    CharterOrder::Launch {
                        road: OverhaulRoad::Lawful,
                    },
                );
            } else if plan.groundwork >= FORCE_GROUNDWORK && force >= 45 && hard {
                give(
                    self,
                    CharterOrder::Launch {
                        road: OverhaulRoad::Force,
                    },
                );
            } else if self.day.units() - plan.started.units() > PATIENCE_DAYS {
                give(self, CharterOrder::DropPlans);
            } else if self.ai_chance(id, "overhaul-step", 15) {
                for step in [
                    OverhaulStep::Guarantees,
                    OverhaulStep::RoundTable,
                    OverhaulStep::Campaign,
                    OverhaulStep::Placements,
                ] {
                    // Only those who mean to close the system fill posts with their own.
                    let closing = plan.aim.direction(&self.polity(id).regime) < 0;
                    if (step == OverhaulStep::Placements) != closing {
                        continue;
                    }
                    if give(self, CharterOrder::TakeStep { step }) {
                        break;
                    }
                }
            }
            return;
        }
        if b.amendment.is_some() {
            if self.ai_chance(id, "canvass", 25) {
                give(self, CharterOrder::Canvass);
            }
            return;
        }
        // Few governments ever touch the order they came to power under.
        // The wish lasts a year, so that a month without spare influence does not end it.
        let year = self.day.units() / 365;
        let mood = crate::stable_hash(format!("order:{}:{year}:{}", self.seed, id.0).as_bytes());
        let mood = ((mood ^ (mood >> 31)).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 40) % 100;
        if mood >= 20 {
            return;
        }
        let p = self.polity(id);
        let failing = p.legitimacy < 38 || p.unrest > 55;
        // Where voting is a young habit and courts are weak, an ambitious leader may try to
        // stay for good, above all in hard times.
        let young = b.culture.value(CultureAxis::Elections) <= 500 && b.capacity.courts <= 500;
        let ambitious = self.assertiveness(content, id) >= AMBITIOUS;
        let mut wanted = 40;
        let aims: &[Overhaul] = if !p.regime.competitive() {
            if !failing && p.regime != Regime::Military {
                return;
            }
            &[
                Overhaul::SharedRule,
                Overhaul::Presidency,
                Overhaul::Parliament,
            ]
        } else if ambitious && young && (failing || mood < 7) {
            wanted = -100;
            &[Overhaul::StrongRule, Overhaul::PartyRule]
        } else {
            // A quiet country only touches its foundations when nearly everybody agrees.
            wanted = if failing { 40 } else { 180 };
            &[
                Overhaul::Federation,
                Overhaul::CrownAbolished,
                Overhaul::FirmHand,
            ]
        };
        let best = aims
            .iter()
            .copied()
            .filter(|a| self.overhaul_bar(id, *a).is_ok())
            .max_by_key(|a| {
                // Whoever seizes power counts the officers, everybody else the groups.
                if wanted < 0 {
                    self.overhaul_chance(id, *a, OverhaulRoad::Force)
                } else {
                    self.overhaul_backing(id, *a)
                }
            })
            .filter(|a| self.overhaul_backing(id, *a) >= wanted);
        if let Some(aim) = best {
            give(self, CharterOrder::Prepare { aim });
            return;
        }
        // Otherwise one article at a time, when it is wanted and likely to pass.
        let route = if self.charter(id).has(Provision::ByDecree) {
            AmendRoute::Decree
        } else {
            AmendRoute::Regular
        };
        let wish = Provision::ALL
            .iter()
            .copied()
            .filter(|x| self.amendment_bar(id, *x, route).is_ok())
            .map(|x| (self.provision_backing(id, x), x))
            .filter(|(v, _)| *v >= 60)
            .max_by_key(|(v, x)| (*v, std::cmp::Reverse(*x)));
        if let Some((_, to)) = wish
            && self.amendment_outlook(id, to, route).chance >= 50
        {
            give(self, CharterOrder::Amend { to, route });
        }
    }
}
/// Days a government works on a plan before it gives up.
const PATIENCE_DAYS: u32 = 3650;
/// Assertiveness from which a leader reaches for more power.
const AMBITIOUS: i32 = 28;
const STEP_KEY: &str = "overhaul-step";
const HEIR_KEY: &str = "heir";
