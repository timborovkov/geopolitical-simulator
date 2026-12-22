//! Political orders: price, legality, consequences and application.
use super::super::views::bps;
use super::engine::law_key;
use super::views::{lower, total};
use super::*;

fn percent_line(label: &str, value: i32) -> String {
    format!("{label}: {value}%")
}
fn signed(v: i32) -> String {
    if v < 0 {
        format!("−{}", v.unsigned_abs())
    } else {
        format!("+{v}")
    }
}
impl World {
    fn politics_ready(&self, id: &CountryId, key: &str, what: &str) -> Result<(), String> {
        match self.polity(id).cooldowns.get(key) {
            Some(day) => Err(format!("{what} again from {}.", date(*day))),
            None => Ok(()),
        }
    }
    fn movement(&self, id: &CountryId, movement: u64) -> Result<&PopularMovement, String> {
        self.polity(id)
            .movements
            .iter()
            .find(|m| m.id == movement)
            .ok_or_else(|| "That movement no longer exists.".into())
    }
    /// What the government would look like after a change of partners.
    pub fn legitimacy_with(&self, id: &CountryId, coalition: &[GroupKind]) -> i32 {
        let p = self.polity(id);
        let clout = p.clout();
        let worth = |list: &[GroupKind]| {
            let mut bond = 0;
            for (i, a) in list.iter().enumerate() {
                for b in &list[i + 1..] {
                    bond += affinity(*a, *b);
                }
            }
            list.iter().map(|k| clout[*k as usize]).sum::<i32>() / 2 + bond.clamp(-20, 10)
                - 4 * (list.len() as i32 - 3).max(0)
        };
        (total(&self.legitimacy_reasons(id)) + worth(coalition) - worth(&p.coalition)).clamp(0, 100)
    }
    pub(super) fn with_group(&self, id: &CountryId, group: GroupKind, add: bool) -> Vec<GroupKind> {
        let mut list = self.polity(id).coalition.clone();
        list.retain(|k| *k != group);
        if add {
            list.push(group);
            list.sort_unstable();
        }
        list
    }
    /// Price, legality and plain-language consequences. The shared quote then checks
    /// that the government can pay.
    pub(in crate::strategy) fn politics_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &PoliticsOrder,
    ) -> Result<Quote, String> {
        let p = self
            .politics_of(actor)
            .ok_or("Domestic politics are not available in this campaign.")?;
        let c = &self.countries[actor];
        let elected = p.regime.competitive();
        let mut q = Quote::default();
        let cash = |amount: i32| Money(bps(content, actor, amount).max(1));
        let group_name = |k: GroupKind| self.group_name(actor, k);
        let needs_bill = || {
            p.bill
                .as_ref()
                .ok_or_else(|| "No bill is under way. Propose a law first.".to_string())
        };
        match order {
            PoliticsOrder::Include { group } | PoliticsOrder::Exclude { group } => {
                let add = matches!(order, PoliticsOrder::Include { .. });
                if p.governs(*group) == add {
                    return Err(if add {
                        "Already in government.".into()
                    } else {
                        "Not in government.".into()
                    });
                }
                if p.next_reshuffle > self.day {
                    return Err(format!(
                        "The government was reshuffled recently. Try again from {}.",
                        date(p.next_reshuffle)
                    ));
                }
                if p.upheaval.is_some() {
                    return Err("Nobody changes sides until the standoff is over.".into());
                }
                if add {
                    if p.coalition.len() >= MAX_COALITION {
                        return Err(format!(
                            "A government holds {MAX_COALITION} groups at most. Drop one first."
                        ));
                    }
                    if p.group(*group).mood < 20 {
                        return Err(format!(
                            "{} would refuse to serve with you. Raise their approval to 20 first.",
                            group_name(*group)
                        ));
                    }
                    q.influence = 10;
                } else {
                    if pillar(&p.regime) == Some(*group) {
                        return Err(format!(
                            "{}: this group is the state here. Change the system of rule to govern without it.",
                            group_name(*group)
                        ));
                    }
                    if p.coalition.len() == 1 {
                        return Err("Someone has to govern. Bring in another group first.".into());
                    }
                    q.influence = 5;
                    q.lines
                        .push("−12 approval from the group for a year".into());
                }
                let now = total(&self.legitimacy_reasons(actor)).clamp(0, 100);
                let next = self.legitimacy_with(actor, &self.with_group(actor, *group, add));
                q.lines.insert(
                    0,
                    format!("Legitimacy settles at {next} ({})", signed(next - now)),
                );
                q.lines
                    .push(format!("No further change for {RESHUFFLE_DAYS} days"));
            }
            PoliticsOrder::Court { group } => {
                self.politics_ready(
                    actor,
                    &format!("court:{}", group.label()),
                    "They have had their favour. You can offer more",
                )?;
                q.influence = 10;
                q.cash = cash(3);
                q.lines.push(format!(
                    "{} approval for a year: {}",
                    signed(self.favour(actor, *group)),
                    group_name(*group)
                ));
                q.lines.push(if elected {
                    "+3 legislative support".into()
                } else {
                    "+6 loyalty for a year".into()
                });
            }
            PoliticsOrder::Purge { group } => {
                if elected {
                    return Err("Elected governments cannot purge. Drop the group instead.".into());
                }
                self.politics_ready(
                    actor,
                    "purge",
                    "The last purge is still under way. Start one",
                )?;
                q.influence = 20;
                q.lines = vec![
                    format!(
                        "{}: a quarter of its power and its leader gone",
                        group_name(*group)
                    ),
                    "−20 approval from the group for two years".into(),
                    "+12 loyalty for a year, −6 legitimacy".into(),
                    "−6 elite support".into(),
                ];
                if *group == GroupKind::Security && p.plot_since.is_some() {
                    q.lines
                        .push("Breaks up the plot, if the arrests come in time".into());
                }
            }
            PoliticsOrder::Propose { law, decree } => {
                let category = law.category();
                if p.law(category) == *law {
                    return Err("Already in force.".into());
                }
                if let Some(b) = &p.bill {
                    return Err(format!(
                        "{} is under way. Finish or withdraw it first.",
                        b.law.label()
                    ));
                }
                if p.transition.is_some() || p.upheaval.is_some() {
                    return Err("The state must settle before it can pass laws.".into());
                }
                law.suits(&p.regime)?;
                self.politics_ready(
                    actor,
                    &law_key(category),
                    &format!("{} is settled for now. Reopen it", category.label()),
                )?;
                let phases = self.law_phases(actor, *decree).len() as u32;
                if *decree {
                    if category == LawCategory::Rule {
                        return Err(
                            "No decree can replace the constitution. Use the ordinary route."
                                .into(),
                        );
                    }
                    if elected && !p.emergency() {
                        return Err(
                            "Elected governments rule by decree only in a state of emergency."
                                .into(),
                        );
                    }
                    q.influence = 20;
                    q.days = Some(12);
                    q.lines = vec![
                        "Certain to pass".into(),
                        "−9 legitimacy for 18 months, +8 unrest for 8 months".into(),
                        "Opposed groups are twice as angry".into(),
                    ];
                } else {
                    let leanings = self.law_leanings(actor, *law);
                    if !leanings.iter().any(|l| l.governs && l.lean > 0) {
                        let friend = leanings
                            .iter()
                            .filter(|l| l.lean > 0)
                            .max_by_key(|l| (l.clout * l.lean, std::cmp::Reverse(l.group)));
                        return Err(match friend {
                            Some(l) => format!(
                                "No group in government will sponsor it. {} would, if brought in.",
                                group_name(l.group)
                            ),
                            None => {
                                "Nobody in the country wants this law more than the current one."
                                    .into()
                            }
                        });
                    }
                    let odds = self.law_odds(actor, *law);
                    q.influence = if category == LawCategory::Rule {
                        40
                    } else {
                        15
                    };
                    q.days =
                        Some(phases * self.review_days(actor) * 100 / odds.advance.max(20) as u32);
                    q.lines.push(format!(
                        "{phases} stages, {}% chance to move on at each review",
                        odds.advance
                    ));
                    if category == LawCategory::Rule {
                        q.lines.push(
                            "The constitution changes afterwards, at a cost of 1% of GDP or less"
                                .into(),
                        );
                    }
                }
                for e in self.law_change(actor, *law) {
                    q.lines.push(effect_text(content, actor, &e));
                }
            }
            PoliticsOrder::Push => {
                let b = needs_bill()?;
                if b.decree {
                    return Err("The decree is already signed.".into());
                }
                if b.pushed {
                    return Err(format!(
                        "You have called in every favour for this review. Wait until {}.",
                        date(b.next_review)
                    ));
                }
                q.influence = 20;
                q.lines
                    .push("+15 to the chance of the next review. Half carries over.".into());
            }
            PoliticsOrder::Compromise => {
                let b = needs_bill()?;
                if b.decree || b.compromise {
                    return Err("The text is already settled.".into());
                }
                if b.law.category() == LawCategory::Rule {
                    return Err("A constitution cannot be phased in.".into());
                }
                q.lines = vec![
                    "Opponents fight half as hard".into(),
                    "Benefits arrive at half strength for 18 months after it passes".into(),
                    "−5 approval from its supporters for a year".into(),
                ];
            }
            PoliticsOrder::Withdraw => {
                let b = needs_bill()?;
                if b.decree {
                    return Err("The decree is already signed.".into());
                }
                q.lines = vec![
                    format!(
                        "{} cannot return for {FAILED_LAW_REST_DAYS} days",
                        b.law.label()
                    ),
                    "−3 legitimacy for 6 months".into(),
                ];
            }
            PoliticsOrder::Referendum => {
                if !elected {
                    return Err("Referendums need an elected system of rule.".into());
                }
                let b = needs_bill()?;
                if b.referendum.is_some() {
                    return Err("The date is already set.".into());
                }
                if b.decree {
                    return Err("The decree is already signed.".into());
                }
                if b.phase == 0 {
                    return Err("Voters need a text. Get the bill past drafting first.".into());
                }
                self.politics_ready(actor, "referendum", "The country has just voted. Ask")?;
                q.influence = 25;
                q.cash = cash(4);
                q.days = Some(45);
                let chance = total(&self.referendum_reasons(actor, b.law)).clamp(10, 90);
                q.lines = vec![
                    percent_line("Chance of a yes today", chance),
                    "Yes: the law passes at once, +8 legitimacy".into(),
                    "No: the bill dies, −10 legitimacy".into(),
                ];
            }
            PoliticsOrder::Concede { movement } => {
                let m = self.movement(actor, *movement)?;
                if p.transition.is_some() || p.upheaval.is_some() {
                    return Err("The state must settle before it can pass laws.".into());
                }
                if m.defending {
                    if p.bill.as_ref().is_none_or(|b| b.decree) {
                        return Err("There is no bill left to withdraw.".into());
                    }
                    q.lines = vec![
                        "The bill is withdrawn and the movement goes home".into(),
                        "−5 legitimacy for 6 months".into(),
                    ];
                } else {
                    if let Some(b) = &p.bill {
                        return Err(if b.law == m.law {
                            "The bill is already under way.".into()
                        } else {
                            format!(
                                "{} is under way. Finish or withdraw it first.",
                                b.law.label()
                            )
                        });
                    }
                    q.lines = vec![
                        format!(
                            "A bill for {} starts at once with +15 momentum",
                            lower(m.law.label())
                        ),
                        "−25 radicalism".into(),
                        "It needs no sponsor in government".into(),
                    ];
                }
            }
            PoliticsOrder::Negotiate { movement } | PoliticsOrder::Repress { movement } => {
                let m = self.movement(actor, *movement)?;
                if m.next_answer > self.day {
                    return Err(format!(
                        "They are still weighing your last answer. Try again from {}.",
                        date(m.next_answer)
                    ));
                }
                if matches!(order, PoliticsOrder::Negotiate { .. }) {
                    q.influence = 15;
                    q.lines = vec![
                        "−15 radicalism, and tempers cool while talks last".into(),
                        "Talks last 120 days".into(),
                    ];
                } else {
                    let (anger, authority) = self.repression_cost(actor);
                    q.cash = cash(2);
                    q.lines = vec![
                        format!("−{} support for the movement", self.repression_force(actor)),
                        "+12 radicalism among those who stay".into(),
                        format!("−{authority} legitimacy for a year"),
                        format!("−{anger} approval from its leaders and civic movements"),
                        "−2 opinion with every government".into(),
                    ];
                }
            }
            PoliticsOrder::Broadcast => {
                self.politics_ready(
                    actor,
                    "broadcast",
                    "People have heard enough for now. Speak to them",
                )?;
                q.influence = 8;
                q.cash = cash(3);
                q.lines.push(format!(
                    "+{} legitimacy for six months",
                    self.broadcast_gain(actor)
                ));
                q.lines.push(if elected {
                    "+8 momentum for the bill under way".into()
                } else {
                    "−4 unrest for six months".into()
                });
            }
            PoliticsOrder::Inquiry => {
                if !elected {
                    return Err("Nobody would believe an inquiry here.".into());
                }
                if p.unrest < 15 && p.group(GroupKind::Civic).mood >= 45 {
                    return Err("There is nothing to inquire into. The country is calm.".into());
                }
                self.politics_ready(actor, "inquiry", "One inquiry at a time. Open another")?;
                q.influence = 12;
                q.lines = vec![
                    "−8 unrest and +3 legitimacy for 8 months".into(),
                    format!("+8 approval: {}", group_name(GroupKind::Civic)),
                    format!("−8 approval: {}", group_name(GroupKind::CivilService)),
                    "−3 legislative support".into(),
                ];
            }
            PoliticsOrder::SackMinisters => {
                if p.unrest < 20 && p.legitimacy >= 45 {
                    return Err("Nobody is calling for resignations.".into());
                }
                self.politics_ready(
                    actor,
                    "sack",
                    "The new ministers have just arrived. Replace them",
                )?;
                q.influence = 10;
                q.lines = vec![
                    "−8 unrest for 8 months".into(),
                    "−5 approval from every group in government for a year".into(),
                    "−4 elite support".into(),
                ];
            }
            PoliticsOrder::Succession => {
                if elected {
                    return Err("Voters settle the succession here.".into());
                }
                if p.succession >= 90 {
                    return Err("The succession is as settled as it can be.".into());
                }
                self.politics_ready(
                    actor,
                    "succession",
                    "The circle needs time to accept the heir. Go further",
                )?;
                q.influence = 25;
                q.lines = vec![
                    format!(
                        "Succession rises from {} to {}",
                        p.succession,
                        (p.succession + 25).min(90)
                    ),
                    "−6 loyalty for a year while rivals adjust".into(),
                    "At 60 or more, a change at the top passes quietly".into(),
                ];
            }
            PoliticsOrder::Emergency { declare: true } => {
                if p.emergency() {
                    return Err("Already in force.".into());
                }
                if p.stage < UnrestStage::Strikes && self.st().wars_of(actor).next().is_none() {
                    return Err("There is no war, strike wave or crisis to justify it.".into());
                }
                self.politics_ready(
                    actor,
                    "emergency",
                    "The last emergency is too fresh. Declare another",
                )?;
                q.influence = 15;
                q.days = Some(EMERGENCY_DAYS);
                q.lines = vec![
                    "−14 unrest while it lasts".into(),
                    format!("−{} legitimacy while it lasts", if elected { 8 } else { 3 }),
                    "Laws can be passed by decree".into(),
                    "Civic movements, unions and professionals resent it".into(),
                ];
            }
            PoliticsOrder::Emergency { declare: false } => {
                if !p.emergency() {
                    return Err("No state of emergency is in force.".into());
                }
                q.lines = vec![
                    "Restores normal rule at once".into(),
                    "+3 legitimacy for 6 months".into(),
                ];
            }
            PoliticsOrder::AnswerUpheaval { answer } => {
                let u = p
                    .upheaval
                    .as_ref()
                    .ok_or("The government is not under threat.")?;
                if u.answers.contains(answer) {
                    return Err("You have already done that.".into());
                }
                let odds = self.upheaval_odds(actor);
                match answer {
                    UpheavalAnswer::Negotiate => {
                        if u.answers.contains(&UpheavalAnswer::Resist) {
                            return Err("Nobody will talk after the shooting started.".into());
                        }
                        q.influence = 30;
                        q.lines = vec![
                            format!(
                                "Chance to survive rises from {odds}% to {}%",
                                (odds + 15).min(95)
                            ),
                            "−6 unrest".into(),
                        ];
                    }
                    UpheavalAnswer::Resist => {
                        q.cash = cash(8);
                        q.lines = vec![
                            format!(
                                "Chance to survive rises from {odds}% to {}%",
                                (odds + 20).min(95)
                            ),
                            "−6 legitimacy and −6 opinion everywhere if you win".into(),
                            "Closes the door to talks".into(),
                        ];
                    }
                    UpheavalAnswer::Yield => {
                        q.lines = vec![
                            match self.upheaval_target(actor) {
                                Some(r) => {
                                    format!("They take power and prepare {}", lower(r.label()))
                                }
                                None if elected => "New elections within 30 days".into(),
                                None => "The inner circle chooses a new leader".into(),
                            },
                            "No fighting: smaller losses in money and prestige, none in the army"
                                .into(),
                            "You keep playing under the new order".into(),
                        ];
                    }
                }
            }
        }
        debug_assert!(c.population.0 > 0);
        Ok(q)
    }
    fn favour(&self, id: &CountryId, group: GroupKind) -> i32 {
        if self.polity(id).group(group).leader.quality == GroupTrait::Dealmaker {
            18
        } else {
            12
        }
    }
    fn broadcast_gain(&self, id: &CountryId) -> i32 {
        match self.law_in_force(id, LawCategory::Speech) {
            Statute::StatePress => 7,
            Statute::OpenRecords => 4,
            _ => 5,
        }
    }
    fn repression_force(&self, id: &CountryId) -> i32 {
        12 + self.polity(id).order().clamp(0, 24) / 2
    }
    /// Approval and legitimacy lost by breaking a movement by force.
    fn repression_cost(&self, id: &CountryId) -> (i32, i32) {
        match self.law_in_force(id, LawCategory::Speech) {
            Statute::StatePress => (6, 2),
            Statute::LicensedPress => (9, 4),
            Statute::FreePress => (14, 9),
            _ => (16, 11),
        }
    }
    /// Influence in the quote is already charged; cash is not.
    pub(in crate::strategy) fn politics_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &PoliticsOrder,
        quote: &Quote,
    ) -> Result<(), String> {
        use MemoryTopic as Topic;
        if quote.cash.0 > 0 {
            self.strategy_spend(id, Account::Firms, quote.cash.0, "Domestic politics", false);
        }
        let day = self.day;
        let elected = self.polity(id).regime.competitive();
        let after = |days: u32| CampaignDay::new(day.units() + days);
        let text = match order {
            PoliticsOrder::Include { group } | PoliticsOrder::Exclude { group } => {
                let add = matches!(order, PoliticsOrder::Include { .. });
                let coalition = self.with_group(id, *group, add);
                let p = self.polity_mut(id);
                p.coalition = coalition;
                p.next_reshuffle = after(RESHUFFLE_DAYS);
                if !add {
                    self.remember(
                        id,
                        Topic::Group(*group),
                        -12,
                        365,
                        "Dropped from government",
                    );
                }
                format!(
                    "{}: {} the government.",
                    self.group_name(id, *group),
                    if add { "joined" } else { "left" }
                )
            }
            PoliticsOrder::Court { group } => {
                let favour = self.favour(id, *group);
                self.remember(
                    id,
                    Topic::Group(*group),
                    favour,
                    365,
                    if elected { "Party deal" } else { "Patronage" },
                );
                if elected {
                    let c = self.countries.get_mut(id).expect("country");
                    c.legislative_support = (c.legislative_support + 3).min(100);
                } else {
                    self.remember(id, Topic::Loyalty, 6, 365, "Patronage");
                }
                self.set_politics_cooldown(id, format!("court:{}", group.label()), 365);
                format!(
                    "Your {1} is accepted: {0}.",
                    self.group_name(id, *group),
                    if elected { "deal" } else { "patronage" }
                )
            }
            PoliticsOrder::Purge { group } => {
                self.remember(id, Topic::Group(*group), -20, 730, "The purge");
                self.remember(id, Topic::Loyalty, 12, 365, "Fear after the purge");
                self.remember(id, Topic::Legitimacy, -6, 365, "The purge");
                self.replace_leader(id, *group, "is appointed");
                let c = self.countries.get_mut(id).expect("country");
                c.elite_support = (c.elite_support - 6).max(0);
                let p = self.polity_mut(id);
                let g = p.group_mut(*group);
                g.power = (g.power * 3 / 4).max(1);
                if *group == GroupKind::Security && p.loyalty >= 35 {
                    p.plot_since = None;
                }
                self.set_politics_cooldown(id, "purge".into(), 540);
                format!("Arrests at dawn. Purged: {}.", self.group_name(id, *group))
            }
            PoliticsOrder::Propose { law, decree } => {
                self.open_bill(id, *law, *decree, false);
                if *decree {
                    format!("{} is ordered by decree.", law.label())
                } else {
                    format!("{} goes to drafting.", law.label())
                }
            }
            PoliticsOrder::Push => {
                let b = self.polity_mut(id).bill.as_mut().ok_or("No bill")?;
                b.momentum = (b.momentum + 15).min(80);
                b.pushed = true;
                format!("You call in favours for {}.", lower(b.law.label()))
            }
            PoliticsOrder::Compromise => {
                let b = self.polity_mut(id).bill.as_mut().ok_or("No bill")?;
                b.compromise = true;
                let law = b.law;
                for l in self.law_leanings(id, law) {
                    if l.lean > 0 {
                        self.remember(id, Topic::Group(l.group), -5, 365, "A watered-down law");
                    }
                }
                format!("{} is softened to win over its critics.", law.label())
            }
            PoliticsOrder::Withdraw => {
                self.remember(id, Topic::Legitimacy, -3, 180, "A bill withdrawn");
                self.fail_bill(id, "The bill is withdrawn.");
                return Ok(());
            }
            PoliticsOrder::Referendum => {
                self.set_politics_cooldown(id, "referendum".into(), 730);
                let b = self.polity_mut(id).bill.as_mut().ok_or("No bill")?;
                b.referendum = Some(after(45));
                // The chamber waits for the voters.
                b.next_review = after(60);
                format!(
                    "A referendum on {} is called for {}.",
                    lower(b.law.label()),
                    date(after(45))
                )
            }
            PoliticsOrder::Concede { movement } => {
                let m = self.movement(id, *movement)?.clone();
                if m.defending {
                    self.remember(id, Topic::Legitimacy, -5, 180, "Bowed to pressure");
                    self.remember(id, Topic::Group(m.leader), 6, 365, "We were heard");
                    self.fail_bill(id, "The bill is withdrawn under pressure.");
                    return Ok(());
                }
                self.open_bill(id, m.law, false, true);
                let p = self.polity_mut(id);
                p.bill.as_mut().expect("bill").momentum = 15;
                let m = p
                    .movements
                    .iter_mut()
                    .find(|x| x.id == *movement)
                    .ok_or("No movement")?;
                m.radicalism = (m.radicalism - 25).max(0);
                format!(
                    "The government takes up the demand: {}.",
                    lower(m.law.label())
                )
            }
            PoliticsOrder::Negotiate { movement } => {
                let m = self
                    .polity_mut(id)
                    .movements
                    .iter_mut()
                    .find(|m| m.id == *movement)
                    .ok_or("No movement")?;
                m.radicalism = (m.radicalism - 15).max(0);
                m.talks_until = Some(after(120));
                m.next_answer = after(120);
                let title = lower(&movement_title(m));
                format!("Talks open with the movement: {title}.")
            }
            PoliticsOrder::Repress { movement } => {
                let force = self.repression_force(id);
                let (anger, authority) = self.repression_cost(id);
                let m = self
                    .polity_mut(id)
                    .movements
                    .iter_mut()
                    .find(|m| m.id == *movement)
                    .ok_or("No movement")?;
                m.support = (m.support - force).max(0);
                m.radicalism = (m.radicalism + 12).min(100);
                m.talks_until = None;
                m.next_answer = after(75);
                let leader = m.leader;
                let title = lower(&movement_title(m));
                self.remember(id, Topic::Group(leader), -anger, 365, "Repression");
                if leader != GroupKind::Civic {
                    self.remember(
                        id,
                        Topic::Group(GroupKind::Civic),
                        -anger,
                        365,
                        "Repression",
                    );
                }
                self.remember(id, Topic::Legitimacy, -authority, 365, "Repression");
                self.world_opinion(id, -2);
                format!("Police break up the movement: {title}.")
            }
            PoliticsOrder::Broadcast => {
                let gain = self.broadcast_gain(id);
                self.remember(
                    id,
                    Topic::Legitimacy,
                    gain,
                    180,
                    if elected {
                        "Public campaign"
                    } else {
                        "Propaganda"
                    },
                );
                if elected {
                    if let Some(b) = &mut self.polity_mut(id).bill {
                        b.momentum = (b.momentum + 8).min(80);
                    }
                } else {
                    self.remember(id, Topic::Unrest, -4, 180, "Propaganda");
                }
                self.set_politics_cooldown(id, "broadcast".into(), 270);
                if elected {
                    "Ministers take the case to the country.".into()
                } else {
                    "Every channel carries the same good news.".into()
                }
            }
            PoliticsOrder::Inquiry => {
                self.remember(id, Topic::Unrest, -8, 240, "Public inquiry");
                self.remember(id, Topic::Legitimacy, 3, 240, "Public inquiry");
                self.remember(id, Topic::Group(GroupKind::Civic), 8, 365, "Public inquiry");
                self.remember(
                    id,
                    Topic::Group(GroupKind::CivilService),
                    -8,
                    365,
                    "Public inquiry",
                );
                let c = self.countries.get_mut(id).expect("country");
                c.legislative_support = (c.legislative_support - 3).max(0);
                self.set_politics_cooldown(id, "inquiry".into(), 540);
                "A judge opens a public inquiry.".into()
            }
            PoliticsOrder::SackMinisters => {
                self.remember(id, Topic::Unrest, -8, 240, "Ministers sacked");
                for k in self.polity(id).coalition.clone() {
                    self.remember(id, Topic::Group(k), -5, 365, "Our minister was sacked");
                }
                let c = self.countries.get_mut(id).expect("country");
                c.elite_support = (c.elite_support - 4).max(0);
                self.set_politics_cooldown(id, "sack".into(), 540);
                "Three ministers discover a sudden wish to see their families.".into()
            }
            PoliticsOrder::Succession => {
                let p = self.polity_mut(id);
                p.succession = (p.succession + 25).min(90);
                self.remember(id, Topic::Loyalty, -6, 365, "Rivals passed over");
                self.set_politics_cooldown(id, "succession".into(), 365);
                "An heir appears at the leader's side in every photograph.".into()
            }
            PoliticsOrder::Emergency { declare } => {
                self.polity_mut(id).emergency_until = declare.then(|| after(EMERGENCY_DAYS));
                self.set_politics_cooldown(id, "emergency".into(), EMERGENCY_DAYS + 365);
                let place = super::super::views::name(content, id);
                if *declare {
                    self.world_politics(id, &format!("{place} declares a state of emergency."));
                    "A state of emergency is declared.".into()
                } else {
                    self.remember(id, Topic::Legitimacy, 3, 180, "Normal rule restored");
                    "The state of emergency is lifted.".into()
                }
            }
            PoliticsOrder::AnswerUpheaval { answer } => {
                if *answer == UpheavalAnswer::Yield {
                    self.fall(content, id, true);
                    return Ok(());
                }
                if let Some(u) = &mut self.polity_mut(id).upheaval {
                    u.answers.push(*answer);
                    u.answers.sort_unstable();
                }
                if *answer == UpheavalAnswer::Negotiate {
                    self.remember(id, Topic::Unrest, -6, 180, "Talks at the palace");
                    "Envoys carry offers across the barricades.".into()
                } else {
                    "Loyal units take up positions around the ministries.".into()
                }
            }
        };
        self.record_politics(id, false, text);
        self.refresh_effects(content, id);
        Ok(())
    }
    fn open_bill(&mut self, id: &CountryId, law: Statute, decree: bool, conceded: bool) {
        let days = if decree { 12 } else { self.review_days(id) };
        let day = self.day;
        self.polity_mut(id).bill = Some(Bill {
            law,
            decree,
            started: day,
            phase: 0,
            next_review: CampaignDay::new(day.units() + days),
            stalls: 0,
            momentum: 0,
            pushed: false,
            compromise: false,
            conceded,
            referendum: None,
            reviews: vec![],
        });
    }
}
