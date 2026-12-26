//! What a government can do about an uprising, and what others can do with one.
use super::armed_movements::VOTE_FROM;
use super::*;
use crate::strategy::views::{money_text, name, target_name};

/// Days that talks take.
pub const REBEL_TALKS: u32 = 150;
/// Days a programme of reforms runs.
pub const REBEL_REFORM: u32 = 900;
/// Days an amnesty is open.
pub const REBEL_AMNESTY: u32 = 365;
/// Strength of a spy network needed before arms can be delivered.
pub const REBEL_NETWORK: i32 = 20;
/// Share of influence in a smaller state needed to reach either side.
pub const REBEL_CONTACTS: i32 = 5;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RebelOrder {
    /// Offer home rule, or a share of power, and sit down together.
    Talk {
        rising: u64,
    },
    /// Jobs, courts and schools where people are angry.
    Reform {
        rising: u64,
    },
    /// Those who lay down their arms go home.
    Amnesty {
        rising: u64,
    },
    /// Who deals with it until further notice.
    Handle {
        rising: u64,
        stance: RebelStance,
    },
    /// Help one side of somebody else's uprising.
    Back {
        rising: u64,
        side: RebelSide,
    },
    StopBacking {
        rising: u64,
    },
    /// Accept that a province has gone its own way.
    Recognise {
        province: String,
    },
    /// Give a province its own parliament before anybody asks with a rifle.
    GrantHomeRule {
        province: String,
    },
}

impl World {
    /// Whether the other side would sit down, with reasons. At zero or above they do.
    pub fn rebel_talks(&self, r: &RebelRising) -> Acceptance {
        let mut a = Acceptance::default();
        a.add("They want to be heard", 12);
        if r.armed() {
            a.add("They think they can win", -(r.strength - 25).max(0) / 2);
        }
        let losing = if self.long_war(r) {
            r.armed() && self.rebel_yearly(r) < 0
        } else {
            r.trend < 0
        };
        if losing {
            a.add("They are losing ground", 8);
        }
        if r.stage >= RebelStage::Rebellion {
            let years = (self.day.units() - r.stage_since.units()) / 365;
            a.add("Years without a decision", (6 * years as i32).min(24));
        }
        a.add(
            "Help from abroad",
            -6 * r.backers_of(RebelSide::Rebels).count() as i32,
        );
        if r.reform.is_some_and(|d| d > self.day) {
            a.add("Reforms they can see", 8);
        }
        if r.amnesty.is_some_and(|d| d > self.day) {
            a.add("Amnesty", 5);
        }
        match r.stance {
            RebelStance::Army => a.add("Soldiers in the villages", -8),
            RebelStance::Police => a.add("Police on every corner", -3),
            RebelStance::Local => {}
        }
        if let Some(id) = self.rebel_power(r) {
            a.add(
                "Whether your word is trusted",
                (self.polity(&id).legitimacy - 45) / 4,
            );
        }
        match r.cause {
            RebelCause::Power => a.add("They want you gone", -10),
            RebelCause::OldFlag => a.add("They want their old country", -8),
            RebelCause::OwnCountry => {}
        }
        if let Some(m) = self.rising_movement(r) {
            if m.aim == SelfRuleAim::Independence {
                a.add("They fight for a state and not for a parliament", -14);
            }
            a.add("Wrongs they remember", -(m.memory / 8));
            if r.strength >= VOTE_FROM
                && m.aim == SelfRuleAim::Independence
                && !self.peace_with_vote(r)
            {
                a.add("The constitution forbids a vote on independence", -8);
            }
            a.add("The mood between the two sides", self.table_mood(r));
            a.add(
                m.temper.label(),
                match m.temper {
                    SelfRuleTemper::Patient => 8,
                    SelfRuleTemper::Bargaining => 3,
                    SelfRuleTemper::Uncompromising => -8,
                },
            );
        }
        a
    }
    /// Monthly chance that secret help is discovered, by cause.
    pub fn rebel_exposure(&self, r: &RebelRising, by: &CountryId) -> Vec<(String, i32)> {
        let mut out = vec![("Weapons leave traces".to_string(), 3)];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                out.push((label.into(), v));
            }
        };
        if let Some(id) = self.rebel_power(r) {
            add("Their counter-intelligence", self.counter_intelligence(&id));
            add("Your network there", -(self.network_cover(by, &id) / 4));
        }
        if r.stage == RebelStage::CivilWar {
            add("Reporters at the front", 1);
        }
        out
    }
    /// Percent chance a month, never below one.
    pub fn rebel_exposure_chance(&self, r: &RebelRising, by: &CountryId) -> i32 {
        self.rebel_exposure(r, by)
            .iter()
            .map(|(_, v)| v)
            .sum::<i32>()
            .clamp(1, 20)
    }
    pub(in crate::strategy) fn rebel_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &RebelOrder,
    ) -> Result<Quote, String> {
        let mut q = Quote::default();
        let find = |id: u64| self.rb().rising(id).ok_or("That is over.".to_string());
        let own = |id: u64| {
            let r = find(id)?;
            if r.country == actor.0 {
                Ok(r)
            } else {
                Err("That is another government's affair.".to_string())
            }
        };
        let busy = |r: &RebelRising| {
            r.talks.map_or(Ok(()), |d| {
                Err(format!("Talks are under way until {}.", spelled(d)))
            })
        };
        match order {
            RebelOrder::Talk { rising } => {
                let r = own(*rising)?;
                busy(r)?;
                if let Some(d) = r.next_talks.filter(|d| *d > self.day) {
                    return Err(format!("They will not listen again before {}.", spelled(d)));
                }
                q.influence = 30;
                q.days = Some(REBEL_TALKS);
                if r.cause == RebelCause::Power {
                    q.lines
                        .push("Ends it with a share of power: unrest −15, legitimacy −4".into());
                    if self.polity(actor).regime.competitive() {
                        q.lines.push("The country votes early".into());
                    }
                } else {
                    let place = self.province_name(content, &r.home);
                    q.lines.push(format!(
                        "Ends it with home rule in {place}: anger there settles 30 lower"
                    ));
                    q.lines
                        .push("Part of its taxes stays in the province for good".into());
                }
                if self.long_war(r) && r.armed() {
                    if self.peace_with_vote(r) {
                        q.lines
                            .push("They hold their own: the peace includes a vote on independence in five years".into());
                    }
                    q.lines.push(format!(
                        "{}% chance today that the talks succeed",
                        self.talks_chance(r)
                    ));
                }
                q.acceptance = Some(self.rebel_talks(r));
            }
            RebelOrder::Reform { rising } => {
                let r = own(*rising)?;
                if let Some(d) = r.reform.filter(|d| *d > self.day) {
                    return Err(format!("Reforms run until {}.", spelled(d)));
                }
                q.influence = 20;
                q.cash = Money(self.bps(content, actor, 12));
                q.days = Some(REBEL_REFORM);
                q.lines
                    .push("Anger settles 16 lower while it runs; it takes months to tell".into());
                q.lines
                    .push("Costs 0.12% of the economy a year on top".into());
            }
            RebelOrder::Amnesty { rising } => {
                let r = own(*rising)?;
                if !r.armed() {
                    return Err("Nobody has taken up arms yet.".into());
                }
                if let Some(d) = r.amnesty.filter(|d| *d > self.day) {
                    return Err(format!("The offer stands until {}.", spelled(d)));
                }
                q.influence = 15;
                q.days = Some(REBEL_AMNESTY);
                let now = self.amnesty_yield(r);
                q.lines.push(if self.long_war(r) {
                    format!("Rebel strength −{now} at once, and their advantage 1 lower for a year")
                } else if now > 0 {
                    format!("Rebel strength −{now} at once, and −1 a month")
                } else {
                    "Rebel strength −1 a month; few come home while they are winning".into()
                });
                q.lines.push("Anger settles 8 lower for a year".into());
                q.lines.push("−1 approval: not everybody forgives".into());
            }
            RebelOrder::Handle { rising, stance } => {
                let r = own(*rising)?;
                if r.stance == *stance {
                    return Err("Those are already the orders.".into());
                }
                match stance {
                    RebelStance::Local => q
                        .lines
                        .push("Troops and special police go back to barracks".into()),
                    RebelStance::Police => {
                        q.influence = 5;
                        q.lines.push(if r.armed() {
                            "Works against bands, hardly against a rebellion".into()
                        } else {
                            "Keeps the streets quiet: anger settles 6 lower".into()
                        });
                    }
                    RebelStance::Army => {
                        if !r.armed() {
                            return Err("There is nobody to fight: they only march.".into());
                        }
                        let n = &self.st().nations[actor];
                        q.influence = 10;
                        q.lines
                            .push(format!("Rebel strength −{} a month", 3 + n.readiness / 30));
                        q.lines.push("Anger there settles 7 higher".into());
                        q.lines.push(format!(
                            "Ties down about {} army strength and costs money and lives",
                            2 + r.strength / 12 + r.held.len() as i32
                        ));
                        if r.stage >= RebelStage::Rebellion {
                            q.lines.push("+2 infamy when the shelling starts".into());
                        }
                    }
                }
            }
            RebelOrder::Back { rising, side } => {
                let r = find(*rising)?;
                if r.country == actor.0 {
                    return Err("That is your own country.".into());
                }
                if !r.armed() {
                    return Err("Nobody has taken up arms yet.".into());
                }
                if r.backers.contains_key(actor) {
                    return Err("You are already helping one side.".into());
                }
                if self
                    .rb()
                    .risings
                    .iter()
                    .filter(|r| r.backers.contains_key(actor))
                    .count()
                    >= 2
                {
                    return Err("You already have a hand in two such wars.".into());
                }
                let place = target_name(content, &r.country);
                let power = self.rebel_power(r);
                q.influence = 25;
                q.cash = Money(self.bps(content, actor, 3));
                q.lines
                    .push("Costs 0.07% of the economy a year while it lasts".into());
                match (&power, side) {
                    (Some(id), RebelSide::Government) => {
                        if self.st().opinion(actor, id) < 0 {
                            return Err(format!("{place} does not want your help."));
                        }
                        q.lines.push("Rebel strength −2 a month".into());
                        q.lines.push("+8 opinion now, +12 if they win".into());
                    }
                    (Some(id), RebelSide::Rebels) => {
                        if self.st().has_pact(actor, id, Pact::Alliance) {
                            return Err(format!("{place} is your ally."));
                        }
                        let strength = self.network(actor, id).map_or(0, |n| n.strength);
                        if strength < REBEL_NETWORK {
                            return Err(format!(
                                "Needs a spy network of {REBEL_NETWORK} in {place}; yours is {strength}."
                            ));
                        }
                        q.lines.push("Rebel strength +2 a month".into());
                        q.lines
                            .push("If they take power: +30 opinion and +3 prestige".into());
                        q.lines.push(format!(
                            "{}% chance a month of being found out: −25 opinion, +6 infamy, and grounds for war",
                            self.rebel_exposure_chance(r, actor)
                        ));
                    }
                    (None, _) => {
                        let m = &self.st().minors[&r.country];
                        let share = m.influence.get(actor).copied().unwrap_or(0);
                        if share < REBEL_CONTACTS {
                            return Err(format!(
                                "Needs {REBEL_CONTACTS}% influence in {place} to reach anybody; you have {share}%."
                            ));
                        }
                        if *side == RebelSide::Rebels {
                            if m.sphere.as_ref() == Some(actor) {
                                return Err(format!(
                                    "{place} is in your sphere: its government is yours."
                                ));
                            }
                            q.lines.push("Rebel strength +2 a month".into());
                            q.lines
                                .push("If they win: +35 share of influence there".into());
                            q.lines.push(format!(
                                "{}% chance a month of being found out: +4 infamy and −10 share",
                                self.rebel_exposure_chance(r, actor)
                            ));
                        } else {
                            q.lines.push("Rebel strength −2 a month".into());
                            q.lines
                                .push("If they win: +15 share of influence there".into());
                            q.lines
                                .push("If they lose, three quarters of your share is gone".into());
                        }
                    }
                }
            }
            RebelOrder::StopBacking { rising } => {
                let r = find(*rising)?;
                if !r.backers.contains_key(actor) {
                    return Err("You are not helping either side.".into());
                }
                q.lines.push("The shipments stop today".into());
            }
            RebelOrder::Recognise { province } => {
                let place = self.province_name(content, province);
                let f = self
                    .rb()
                    .free
                    .get(province)
                    .filter(|f| &f.from == actor)
                    .ok_or(format!("{place} has not left you."))?;
                if f.recognised {
                    return Err(format!("You have already recognised {place}."));
                }
                q.lines.push("+4 opinion with everybody".into());
                q.lines.push("−2 approval at home".into());
            }
            RebelOrder::GrantHomeRule { province } => {
                let place = self.province_name(content, province);
                if self.st().province_holder(province) != Some(actor.0.as_str())
                    || province_profile(province).is_none()
                {
                    return Err(format!("{place} is not yours."));
                }
                if self.rb().home_rule.contains_key(province) {
                    return Err(format!("{place} already has its own parliament."));
                }
                if self
                    .rb()
                    .rising_in(province)
                    .is_some_and(RebelRising::armed)
                {
                    return Err("Too late for a gift: sit down with them first.".into());
                }
                if self.province_anger(province) < 20 {
                    return Err(format!("Nobody in {place} is asking for it."));
                }
                q.influence = 35;
                q.lines.push("Anger there settles 30 lower for good".into());
                let kept = province_profile(province).map_or(1, |p| (p.economy / 12).clamp(1, 12));
                q.lines.push(format!(
                    "Its own taxes: {} a year less for you",
                    money_text(self.bps(content, actor, kept))
                ));
                if !self.polity(actor).regime.competitive() {
                    q.lines
                        .push("The ruling circle dislikes it: −3 loyalty".into());
                }
            }
        }
        Ok(q)
    }
    /// Rebels who would come home the day an amnesty is declared.
    fn amnesty_yield(&self, r: &RebelRising) -> i32 {
        let home = ((60 - r.strength) / 5).clamp(0, 9);
        // In a long war few come home for a pardon.
        if self.long_war(r) { home / 4 } else { home }
    }
    pub(in crate::strategy) fn rebel_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &RebelOrder,
        quote: &Quote,
    ) -> Result<(), String> {
        let refused = quote.acceptance.as_ref().is_some_and(|a| !a.accepted());
        if quote.cash.0 > 0 && !refused {
            self.strategy_spend(id, Account::Firms, quote.cash.0, "Uprising", false);
        }
        let until = |w: &Self, days: u32| CampaignDay::new(w.day.units() + days);
        match order {
            RebelOrder::Talk { rising } => {
                let ready = until(self, REBEL_TALKS);
                let later = until(self, 360);
                let r = self.rising_mut(*rising).ok_or("That is over.")?;
                if refused {
                    r.next_talks = Some(later);
                    self.event(id, false, "They will not talk to this government now.");
                } else {
                    r.talks = Some(ready);
                    let r = r.clone();
                    let place = self.province_name(content, &r.home);
                    self.event(
                        id,
                        false,
                        format!("Talks begin with the people of {place}."),
                    );
                }
            }
            RebelOrder::Reform { rising } => {
                let end = until(self, REBEL_REFORM);
                self.rising_mut(*rising).ok_or("That is over.")?.reform = Some(end);
                self.event(id, false, "A programme for the angry provinces begins.");
            }
            RebelOrder::Amnesty { rising } => {
                let end = until(self, REBEL_AMNESTY);
                let home = self
                    .rb()
                    .rising(*rising)
                    .map_or(0, |r| self.amnesty_yield(r));
                let r = self.rising_mut(*rising).ok_or("That is over.")?;
                r.amnesty = Some(end);
                r.strength = (r.strength - home).max(1);
                self.shift_approval(id, -1);
                self.event(id, false, "An amnesty for all who lay down their arms.");
            }
            RebelOrder::Handle { rising, stance } => {
                let r = self.rising_mut(*rising).ok_or("That is over.")?;
                r.stance = *stance;
                let r = r.clone();
                let place = self.province_name(content, &r.home);
                if *stance == RebelStance::Army && r.stage >= RebelStage::Rebellion {
                    self.add_infamy(id, 2, &format!("Shelling in {place}"));
                }
                self.event(
                    id,
                    false,
                    match stance {
                        RebelStance::Local => format!("The troops leave {place}."),
                        RebelStance::Police => format!("Special police arrive in {place}."),
                        RebelStance::Army => format!("The army moves into {place}."),
                    },
                );
            }
            RebelOrder::Back { rising, side } => {
                let since = self.day;
                let open = *side == RebelSide::Government;
                let r = self.rising_mut(*rising).ok_or("That is over.")?;
                r.backers.insert(
                    id.clone(),
                    RebelBacking {
                        side: *side,
                        since,
                        known: open,
                    },
                );
                let r = r.clone();
                let place = target_name(content, &r.country);
                if open {
                    if let Some(them) = self.rebel_power(&r) {
                        self.incident(id, &them, "Help against the rebels", 8);
                    }
                    let text = format!(
                        "{} sends weapons to the government of {place}.",
                        name(content, id)
                    );
                    self.world_news(&[id], &text);
                } else {
                    self.event(
                        id,
                        false,
                        format!("Crates without labels cross into {place}."),
                    );
                }
            }
            RebelOrder::StopBacking { rising } => {
                let r = self.rising_mut(*rising).ok_or("That is over.")?;
                r.backers.remove(id);
                let place = r.country.clone();
                let place = target_name(content, &place);
                self.event(id, false, format!("The shipments to {place} stop."));
            }
            RebelOrder::Recognise { province } => {
                self.shift_approval(id, -2);
                self.recognise_province(content, id, province);
            }
            RebelOrder::GrantHomeRule { province } => {
                let day = self.day;
                self.rb_mut().home_rule.insert(province.clone(), day);
                if !self.polity(id).regime.competitive() {
                    let p = self.polity_mut(id);
                    p.loyalty = (p.loyalty - 3).max(0);
                }
                let text = format!(
                    "{} receives its own parliament within {}.",
                    self.province_name(content, province),
                    name(content, id)
                );
                self.world_news(&[id], &text);
                self.record_statehood(&[&id.0, province], &text);
            }
        }
        self.rebel_accounts(id);
        Ok(())
    }
    /// Secret help may come to light, and then it has a price.
    pub(super) fn watch_backers(&mut self, content: &Content, id: u64) {
        let Some(r) = self.rb().rising(id).cloned() else {
            return;
        };
        for (b, _) in r.backers_of(RebelSide::Rebels).filter(|(_, b)| !b.known) {
            if self.roll(&format!("traces:{id}:{}", b.0), 100) >= self.rebel_exposure_chance(&r, b)
            {
                continue;
            }
            if let Some(x) = self.rising_mut(id).and_then(|r| r.backers.get_mut(b)) {
                x.known = true;
            }
            let (us, place) = (name(content, b), target_name(content, &r.country));
            if let Some(them) = self.rebel_power(&r) {
                self.incident(b, &them, "Weapons for rebels", -25);
                self.shift_trust(&them, b, -20);
                self.add_infamy(b, 6, &format!("Armed rebels in {place}"));
                self.add_ground(
                    content,
                    &them,
                    b,
                    GroundKind::ExposedOperation,
                    Some(&r.home),
                    25,
                );
                self.shift_tension(1);
            } else {
                self.add_infamy(b, 4, &format!("Armed rebels in {place}"));
                if let Some(m) = self.st_mut().minors.get_mut(&r.country)
                    && let Some(v) = m.influence.get_mut(b)
                {
                    *v = (*v - 10).max(1);
                }
            }
            let text = format!(
                "Crates found in {place} were packed in {us}. The rebels have a friend abroad."
            );
            match self.rebel_power(&r) {
                Some(them) => self.world_news(&[b, &them], &text),
                None => self.world_news(&[b], &text),
            }
        }
    }
    /// Arms delivered by a covert operation reach whoever is fighting.
    pub(in crate::strategy) fn arm_rising(&mut self, them: &CountryId, points: i32) {
        let strongest = (self.rb().risings.iter())
            .filter(|r| r.country == them.0 && r.armed())
            .max_by_key(|r| (r.strength, r.id));
        let Some((id, long)) = strongest.map(|r| (r.id, self.long_war(r))) else {
            return;
        };
        if let Some(r) = self.rising_mut(id) {
            // One shipment does not decide a long war.
            let points = if long { points / 3 } else { points };
            r.strength = (r.strength + points).min(100);
        }
    }
}
