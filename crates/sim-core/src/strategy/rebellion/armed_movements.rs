//! The armed stage of a movement for self-rule: who takes up arms, where it spreads and
//! what remains of it afterwards.
use super::*;
use crate::strategy::views::name;
use std::collections::BTreeSet;

/// Tenths of a percent of the people in a province who must support a movement before its
/// fighters can hold land there.
const JOINS_FROM: i32 = 350;
/// Legitimacy below which a state falls apart under armed pressure.
const COLLAPSE_LEGITIMACY: i32 = 30;
/// Readiness below which soldiers no longer fight for the state.
const COLLAPSE_READINESS: i32 = 10;
/// Strength from which fighters for a state only sign for a vote about it.
pub(super) const VOTE_FROM: i32 = 45;
/// Days from such a peace to the vote.
const PEACE_VOTE: u32 = 1800;
/// Days before two sides whose talks broke down sit down again.
const TALKS_AGAIN: u32 = 1080;

fn arms_key(m: &SelfRuleMovement) -> String {
    format!("arms:{}:{}", m.country.0, m.people.id())
}
impl OpeningWar {
    pub(super) fn stage(&self) -> RebelStage {
        if self.held.is_empty() {
            RebelStage::Bands
        } else {
            RebelStage::Rebellion
        }
    }
}
impl World {
    /// Whether this campaign knows movements. Older ones go by the temper of a province.
    pub(super) fn movements_known(&self) -> bool {
        !self.st().population.is_empty()
    }
    /// Whether this is a struggle for territory that takes years: fighters against a state
    /// that still stands. Where it falls apart, things move within months.
    pub fn long_war(&self, r: &RebelRising) -> bool {
        if r.movement.is_some() {
            return true;
        }
        self.movements_known()
            && r.armed()
            && r.cause == RebelCause::Power
            && (self.rebel_power(r)).is_some_and(|id| !self.state_collapses(&id))
    }
    /// A government that hardly anybody accepts, or whose soldiers no longer fight.
    pub fn state_collapses(&self, id: &CountryId) -> bool {
        self.polity(id).legitimacy < COLLAPSE_LEGITIMACY
            || self
                .st()
                .nations
                .get(id)
                .is_some_and(|n| n.readiness < COLLAPSE_READINESS)
    }
    pub(in crate::strategy) fn rising_movement(
        &self,
        r: &RebelRising,
    ) -> Option<&SelfRuleMovement> {
        self.ind()
            .movement(r.movement?)
            .filter(|m| m.self_rule != SelfRuleStatus::Separate)
    }
    /// Whether peaceful means have been tried or are closed.
    pub fn lawful_way_closed(&self, m: &SelfRuleMovement) -> bool {
        m.self_rule != SelfRuleStatus::Separate
            && m.vote.is_none()
            && (m.policy == SelfRulePolicy::Suppressed
                || m.refusals > 0 && self.self_rule_status(m) != SelfRuleStatus::Real)
    }
    /// Anger that a movement without a lawful way brings to a province, and whose.
    pub(super) fn movement_anger(&self, province: &str) -> Option<(&'static str, i32)> {
        let state = self.st();
        let holder = CountryId(state.province_holder(province)?.to_string());
        state
            .independence
            .within(&holder)
            .filter(|m| m.support.contains_key(province) && self.lawful_way_closed(m))
            .filter_map(|m| {
                let c = (self.self_rule_claims(m).into_iter()).find(|c| c.province == province)?;
                Some((m.group(), c.support * c.share / 25_000))
            })
            .filter(|(_, v)| *v > 0)
            .max_by_key(|(group, v)| (*v, std::cmp::Reverse(*group)))
    }
    /// Whether a movement for independence speaks for most people of a province.
    pub(super) fn wants_to_leave(&self, country: &CountryId, province: &str) -> bool {
        (self.ind().within(country))
            .filter(|m| m.aim == SelfRuleAim::Independence && m.support.contains_key(province))
            .any(|m| {
                (self.self_rule_claims(m).iter()).any(|c| c.province == province && c.share >= 500)
            })
    }
    pub(super) fn movement_joins(&self, r: &RebelRising, province: &str) -> bool {
        self.rising_movement(r).is_some_and(|m| {
            self.self_rule_claims(m).iter().any(|c| {
                c.province == province && c.support >= JOINS_FROM && c.share >= CLAIM_SHARE
            })
        })
    }
    /// Percent of a province that fighters can come to hold where their people is a small
    /// minority: its own villages and little more.
    pub(super) fn movement_reach(&self, r: &RebelRising) -> BTreeMap<String, i32> {
        self.rising_movement(r).map_or_else(BTreeMap::new, |m| {
            self.self_rule_claims(m)
                .into_iter()
                .filter(|c| c.share < CLAIM_SHARE)
                .map(|c| (c.province, c.share / 10 + 10))
                .collect()
        })
    }
    /// Whether an unarmed quarrel has found a lawful way again.
    pub(super) fn movement_calm(&self, r: &RebelRising) -> bool {
        self.rising_movement(r).is_some_and(|m| {
            !self.lawful_way_closed(m) || self.self_rule_strength(m) < m.temper.arms_from() / 2
        })
    }
    /// Movements without a lawful way take to the streets, and later perhaps to arms.
    pub(super) fn movement_risings(
        &mut self,
        content: &Content,
        id: &CountryId,
        beyond: &BTreeSet<String>,
    ) {
        let day = self.day;
        let ready: Vec<SelfRuleMovement> = self
            .ind()
            .within(id)
            .filter(|m| {
                m.aim >= SelfRuleAim::Autonomy
                    && self.lawful_way_closed(m)
                    && !self.rb().risings.iter().any(|r| r.movement == Some(m.id))
                    && self.ind().rest.get(&arms_key(m)).is_none_or(|d| *d <= day)
            })
            .cloned()
            .collect();
        for m in ready {
            if self.self_rule_strength(&m) < m.temper.arms_from() {
                continue;
            }
            let home = self
                .self_rule_claims(&m)
                .into_iter()
                .filter(|c| c.support >= JOINS_FROM && !beyond.contains(&c.province))
                .filter(|c| province_profile(&c.province).is_some())
                .filter(|c| self.province_anger(&c.province) >= ANGER_HEARD)
                .filter(|c| self.rb().rising_in(&c.province).is_none())
                .max_by_key(|c| (c.support, std::cmp::Reverse(c.province.clone())));
            let Some(home) = home.map(|c| c.province) else {
                continue;
            };
            let rising = self.open_rising(
                id.0.clone(),
                home.clone(),
                RebelCause::OwnCountry,
                RebelStage::Discontent,
            );
            if let Some(r) = self.rising_mut(rising) {
                r.movement = Some(m.id);
            }
            let text = format!(
                "Discontent in {}. In the {} more and more people say that petitions lead nowhere.",
                self.province_name(content, &home),
                m.phrase()
            );
            self.event(id, id == &self.player.clone(), text);
        }
    }
    /// Fighting that was under way when the campaign began.
    pub(in crate::strategy) fn open_war(&mut self, movement: u64, war: &OpeningWar) {
        let Some(m) = self.ind().movement(movement) else {
            return;
        };
        let country = m.country.0.clone();
        if self.st().province_holder(&war.home) != Some(country.as_str()) {
            return;
        }
        let next = self.open_rising(
            country,
            war.home.clone(),
            RebelCause::OwnCountry,
            war.stage(),
        );
        let id = OPENING_WARS + movement;
        if let Some(r) = self.rising_mut(next) {
            r.id = id;
        }
        self.st_mut().next_id = next;
        if let Some(r) = self.rising_mut(id) {
            r.movement = Some(movement);
            r.strength = war.strength;
            r.held.clone_from(&war.held);
            r.stance = if war.army {
                RebelStance::Army
            } else {
                RebelStance::Police
            };
        }
        for p in std::iter::once(&war.home).chain(war.held.keys()) {
            let angry = self.anger_target(p).max(ANGER_ARMS);
            self.rb_mut().anger.insert(p.clone(), angry);
        }
    }
    /// The entry of the opening table for a war that has gone on since the first day.
    pub(super) fn opening_war(&self, r: &RebelRising) -> Option<&'static OpeningWar> {
        let m = self.rising_movement(r).filter(|m| m.since == r.began)?;
        movement_row(&m.country, m.people)?.war.as_ref()
    }
    /// Percent chance that talks with this uprising end in a signature. In a
    /// long war the two sides may still part without one.
    pub fn talks_chance(&self, r: &RebelRising) -> i32 {
        if !r.armed() || !self.long_war(r) {
            return 100;
        }
        (30 + 3 * self.rebel_talks(r).score()).clamp(10, 85)
    }
    pub(super) fn talks_collapse(&mut self, content: &Content, r: &RebelRising) {
        let later = CampaignDay::new(self.day.units() + TALKS_AGAIN);
        if let Some(r) = self.rising_mut(r.id) {
            r.talks = None;
            r.next_talks = Some(later);
        }
        let Some(m) = self.rising_movement(r).cloned() else {
            if let Some(id) = self.rebel_power(r) {
                let text = format!(
                    "Talks between {} and the rebels break down. The fighting goes on.",
                    name(content, &id)
                );
                self.world_news(&[&id], &text);
            }
            return;
        };
        if let Some(m) = self.ind_mut().movements.iter_mut().find(|x| x.id == m.id) {
            m.memory = (m.memory + 4).min(100);
        }
        let text = format!(
            "Talks between {} and the {} break down. The fighting goes on.",
            name(content, &m.country),
            m.phrase()
        );
        self.world_news(&[&m.country], &text);
    }
    /// Whether a peace signed now would have to promise a vote on independence: fighters who
    /// hold their own ask for one, where the constitution does not forbid it.
    pub fn peace_with_vote(&self, r: &RebelRising) -> bool {
        r.armed()
            && r.strength >= VOTE_FROM
            && self.rising_movement(r).is_some_and(|m| {
                m.aim == SelfRuleAim::Independence && self.vote_law(&m.country).is_ok()
            })
    }
    /// Year in which a war older than the campaign began.
    pub fn rising_since(&self, r: &RebelRising) -> Option<i32> {
        self.opening_war(r).map(|w| w.since)
    }
    /// Strength that fighters of a movement gain or lose in a year as things stand. Fronts in
    /// balance hold still, and even a clear advantage takes years to tell.
    pub fn rebel_yearly(&self, r: &RebelRising) -> i32 {
        match self.rebel_advantage(r) {
            -1..=1 => 0,
            v => v * 3 / 2,
        }
    }
    pub(super) fn rebel_advantage(&self, r: &RebelRising) -> i32 {
        (self.rebel_balance(r).iter().map(|(_, v)| v))
            .sum::<i32>()
            .clamp(-8, 8)
    }
    /// One month of a long war: strength by a point at most, land behind it.
    pub(super) fn month_of_war(&mut self, id: u64, r: &RebelRising) {
        let yearly = self.rebel_yearly(r);
        let step = if self.roll(&format!("rebels:{id}"), 12) < yearly.abs() {
            yearly.signum()
        } else {
            0
        };
        let strength = (r.strength + step).clamp(0, 100);
        let joins =
            (yearly > 0 && strength >= REBELS_DIVIDE && self.roll(&format!("joins:{id}"), 6) == 0)
                .then(|| self.next_to_join(r))
                .flatten();
        let most = self.movement_reach(r);
        let rising = self.rising_mut(id).expect("uprising");
        rising.strength = strength;
        rising.trend = step;
        let home = rising.home.clone();
        if strength >= REBELS_HOLD {
            rising.held.entry(home.clone()).or_insert(0);
        }
        for (p, v) in &mut rising.held {
            // What this strength can hold: more at the centre of the war than elsewhere.
            let base = if *p == home { 20 } else { 30 };
            let can = ((strength - base) * 3 / 2)
                .min(most.get(p).copied().unwrap_or(100))
                .clamp(0, 100);
            if strength < REBELS_HOLD {
                *v -= 1;
            } else if yearly > 0 && *v < can {
                *v += 1;
            } else if yearly < 0 && *v > can {
                *v -= 1;
            }
        }
        rising.held.retain(|_, v| *v > 0);
        if let Some(p) = joins {
            rising.held.insert(p, 5);
        }
    }
    /// How the fighting goes in a year of the campaign, from −2 to 2.
    pub(super) fn fortunes_of_war(&self, r: &RebelRising) -> i32 {
        self.lasting_roll(&format!("war:{}:{}", r.id, self.day.units() / 360), 5) - 2
    }
    /// How the two sides speak of each other in a half-year, from −8 to 8.
    pub(super) fn table_mood(&self, r: &RebelRising) -> i32 {
        self.lasting_roll(&format!("table:{}:{}", r.id, self.day.units() / 180), 17) - 8
    }
    pub(super) fn rest_from_arms(&mut self, r: &RebelRising, until: CampaignDay) {
        if let Some(key) = self.rising_movement(r).map(arms_key) {
            self.ind_mut().rest.insert(key, until);
        }
    }
    /// What an uprising leaves behind for its movement. Tells whether that says it all.
    pub(super) fn movement_after(
        &mut self,
        content: &Content,
        r: &RebelRising,
        id: &CountryId,
        ending: RebelEnding,
    ) -> bool {
        let Some(m) = self.rising_movement(r).cloned() else {
            return false;
        };
        match ending {
            RebelEnding::Faded | RebelEnding::Takeover => false,
            RebelEnding::Defeated => {
                if let Some(m) = self.ind_mut().movements.iter_mut().find(|x| x.id == m.id) {
                    m.organisation = (m.organisation - 25).max(0);
                    m.memory = (m.memory + 12).min(100);
                }
                false
            }
            RebelEnding::Settled => {
                for p in r.held.keys().chain([&r.home]) {
                    self.calm_anger(p, 20);
                }
                let day = self.day;
                let vote = self.peace_with_vote(r).then(|| SelfRuleVote {
                    day: CampaignDay::new(day.units() + PEACE_VOTE),
                    agreed: true,
                });
                let promised = vote.is_some();
                // A ruler who answers to nobody signs a peace and keeps the movement under watch.
                let policy = if self.polity(id).regime.competitive() {
                    SelfRulePolicy::Lawful
                } else {
                    SelfRulePolicy::Watched
                };
                if let Some(m) = self.ind_mut().movements.iter_mut().find(|x| x.id == m.id) {
                    if !promised {
                        m.aim = SelfRuleAim::Autonomy;
                    }
                    m.vote = vote;
                    m.aim_since = day;
                    m.refusals = 0;
                    m.demand = None;
                    m.memory = (m.memory - 15).max(0);
                    m.policy = policy;
                    m.policy_since = Some(day);
                }
                let text = format!(
                    "{} and the {} sign a peace: a parliament for their provinces and {}.",
                    name(content, id),
                    m.phrase(),
                    if promised {
                        "a vote on independence in five years"
                    } else {
                        "an end to the fighting"
                    }
                );
                self.world_news(&[id], &text);
                self.grant_autonomy(content, m.id);
                true
            }
            RebelEnding::Breakaway => {
                let seat = seat_province(id);
                let area: Vec<String> = r
                    .held
                    .iter()
                    .filter(|(p, share)| **share >= 50 && seat != Some(p.as_str()))
                    .map(|(p, _)| p.clone())
                    .collect();
                self.reward_backers(content, r, id, RebelSide::Rebels);
                self.shift_tension(2);
                self.separate_self_rule(content, m.id, area, false);
                true
            }
        }
    }
}
