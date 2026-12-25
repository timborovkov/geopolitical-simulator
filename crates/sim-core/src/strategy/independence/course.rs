//! The slow course of a movement: support, organisation, demands and what follows them.
use super::*;

/// Strength at which a movement puts a demand to the government.
pub const SELF_RULE_ASKS: i32 = 34;
/// Strength below which a movement lowers its sights.
const FALLS_BACK: i32 = 9;
/// Strength below which a movement with nothing left to ask for dissolves.
const DISSOLVES: i32 = 5;
/// Days that a movement lives at least, however little is left to ask for.
const LIVES: u32 = 3600;
/// Days a government has for an answer.
pub const SELF_RULE_ANSWER: u32 = 180;
/// No demand in the first year: every government has just taken stock.
pub(super) const OPENING_QUIET: u32 = 360;
/// Days before the same people speak up again.
pub(super) const NEXT_DEMAND: u32 = 1080;
/// Days an aim lasts at least before it moves.
const AIM_LASTS: u32 = 1440;
/// Support at which a people without a movement founds one.
const FOUNDS_AT: i32 = 45;
/// The wish for self-rule of a people that never had a movement.
const PLAIN_WILL: i32 = 12;
/// Days before a people that gave up founds another movement.
const RESTS: u32 = 3600;

impl SelfRuleAim {
    fn next(self) -> Option<Self> {
        Self::ALL.get(self as usize + 1).copied()
    }
    fn before(self) -> Option<Self> {
        (self as usize).checked_sub(1).map(|i| Self::ALL[i])
    }
}
impl World {
    /// Whether what a movement asks for already exists.
    pub fn self_rule_met(&self, m: &SelfRuleMovement, aim: SelfRuleAim) -> bool {
        match aim {
            SelfRuleAim::Rights => m.language >= LanguageStatus::Regional,
            SelfRuleAim::Autonomy => self.self_rule_status(m) >= SelfRuleStatus::Real,
            SelfRuleAim::Federation => {
                self.basic_law(&m.country).is_some()
                    && self.provision(&m.country, Article::Territory) == Provision::FederalState
            }
            SelfRuleAim::Independence => false,
        }
    }
    pub(in crate::strategy) fn independence_monthly(
        &mut self,
        content: &Content,
        ids: &[CountryId],
    ) {
        if self.st().population.is_empty() {
            return;
        }
        let open: Vec<u64> = self.ind().movements.iter().map(|m| m.id).collect();
        for id in open {
            self.step_self_rule(content, id);
        }
        for id in ids {
            self.found_self_rule(content, id);
            self.self_rule_accounts(id);
        }
    }
    fn step_self_rule(&mut self, content: &Content, id: u64) {
        self.step_temper(content, id);
        let Some(m) = self.ind().movement(id).cloned() else {
            return;
        };
        let targets = self.self_rule_targets(&m);
        let day = self.day;
        let long = day.units() - m.policy_since.unwrap_or(m.since).units();
        let average = targets.values().sum::<i32>() / (targets.len() as i32).max(1);
        let goal = match m.policy {
            SelfRulePolicy::Lawful => 25 + average * 3 / 4,
            SelfRulePolicy::Watched => 15 + average * 2 / 3,
            // Prisons break an organisation. Later it learns to work without offices.
            SelfRulePolicy::Suppressed => 6 + average / 3 + (long / 360).min(12) as i32,
        }
        .clamp(0, 100);
        let goal = (goal + m.funds()).min(100);
        let suppressed = m.policy == SelfRulePolicy::Suppressed;
        let fades = (day.units() / 30).is_multiple_of(6);
        let now = self.self_rule_mut(id).expect("movement");
        now.support = targets
            .into_iter()
            .map(|(p, target)| {
                // New provinces join where the others stand.
                let old = m.support.get(&p).copied().unwrap_or(target * 5);
                let gap = target * 10 - old;
                let step = gap.signum() * (gap.abs() / 24 + 1).min(8).min(gap.abs());
                (p, old + step)
            })
            .collect();
        let gap = goal - now.organisation;
        now.organisation += gap.clamp(if suppressed { -2 } else { -1 }, 1);
        if suppressed {
            now.memory = (now.memory + i32::from((day.units() / 30).is_multiple_of(2))).min(100);
        } else if fades {
            now.memory = (now.memory - 1).max(0);
        }
        let m = now.clone();
        if m.support.is_empty() {
            let text = format!(
                "The {} in {} has no province left in which its people live.",
                m.phrase(),
                name(content, &m.country)
            );
            self.end_self_rule(&m, &text);
            return;
        }
        self.watch_friends(content, &m);
        if !self.step_vote(content, &m) {
            self.review_aim(content, &m);
        }
    }
    fn end_self_rule(&mut self, m: &SelfRuleMovement, text: &str) {
        self.note_self_rule(m, text);
        let until = CampaignDay::new(self.day.units() + RESTS);
        let s = self.ind_mut();
        s.movements.retain(|x| x.id != m.id);
        s.rest.insert(rest_key(&m.country, m.people), until);
    }
    fn review_aim(&mut self, content: &Content, m: &SelfRuleMovement) {
        let day = self.day;
        if let Some(d) = &m.demand {
            if d.expires <= day {
                self.answer_self_rule(content, m.id, SelfRuleAnswer::Silence);
            }
            return;
        }
        let strength = self.self_rule_strength(m);
        let settled = day.units() - m.aim_since.units() >= AIM_LASTS;
        let place = name(content, &m.country);
        let met = self.self_rule_met(m, m.aim);
        if strength < FALLS_BACK && settled {
            if met {
                if strength < DISSOLVES
                    && !self.self_rule_fighting(m)
                    && self.day.units() - m.since.units() >= LIVES
                    && self.roll(&format!("gone:{}", m.id), 100) < 2
                {
                    let text = format!(
                        "The {} in {place} has dissolved. Little was left to ask for.",
                        m.phrase()
                    );
                    self.end_self_rule(m, &text);
                }
            } else if let Some(aim) = m.aim.before()
                && self.roll(&format!("lower:{}", m.id), 100) < 2
            {
                self.set_aim(m.id, aim);
                let text = format!(
                    "The {} in {place} now asks only for {}.",
                    m.phrase(),
                    aim.demand()
                );
                self.note_self_rule(m, &text);
                self.event(&m.country.clone(), false, text);
            }
            return;
        }
        if met {
            // Having it is not the end of the road for a strong movement.
            if settled
                && strength >= m.temper.asks_from() + 12
                && let Some(aim) = m.aim.next()
                && self.roll(&format!("more:{}", m.id), 100) < m.temper.hungry()
            {
                self.raise_aim(content, m, aim);
            }
            return;
        }
        if strength < m.temper.asks_from()
            || m.next_demand.is_some_and(|d| d > day)
            || self.roll(&format!("ask:{}", m.id), 100) >= 12
        {
            return;
        }
        let aim = m.promised.unwrap_or(m.aim);
        let expires = CampaignDay::new(day.units() + SELF_RULE_ANSWER);
        let now = self.self_rule_mut(m.id).expect("movement");
        now.demand = Some(SelfRuleDemand {
            aim,
            made: day,
            expires,
        });
        let text = format!(
            "The {} demands {}. An answer is expected by {}.",
            m.phrase(),
            aim.demand(),
            spelled(expires)
        );
        self.note_self_rule(m, &text);
        let mine = m.country == self.player;
        self.event(&m.country.clone(), mine, text);
    }
    pub(super) fn set_aim(&mut self, id: u64, aim: SelfRuleAim) {
        let day = self.day;
        if let Some(m) = self.self_rule_mut(id) {
            m.aim = aim;
            m.aim_since = day;
            m.refusals = 0;
        }
    }
    pub(super) fn raise_aim(&mut self, content: &Content, m: &SelfRuleMovement, aim: SelfRuleAim) {
        self.set_aim(m.id, aim);
        let text = format!(
            "The {} in {} now wants {}.",
            m.phrase(),
            name(content, &m.country),
            aim.demand()
        );
        self.note_self_rule(m, &text);
        self.world_news(&[&m.country], &text);
    }
    /// Peoples who are treated badly enough, or want it enough, found a movement.
    fn found_self_rule(&mut self, content: &Content, id: &CountryId) {
        let Some(first) = self.first_people(id) else {
            return;
        };
        let taken: BTreeSet<PeopleId> = self.ind().within(id).flat_map(|m| m.peoples()).collect();
        let mut peoples: BTreeSet<PeopleId> = BTreeSet::new();
        for (_, p) in self.st().peopled(&id.0) {
            let all = p.count();
            for c in &p.communities {
                if c.people != first
                    && c.papers == PopPapers::Citizen
                    // The rest of a table is no people.
                    && !c.people.id().starts_with("other")
                    && !taken.contains(&c.people)
                    && c.count() * 1000 >= all * i64::from(CLAIM_SHARE)
                {
                    peoples.insert(c.people);
                }
            }
        }
        let day = self.day;
        for people in peoples {
            if self
                .ind()
                .rest
                .get(&rest_key(id, people))
                .is_some_and(|d| *d > day)
                || self.roll(&format!("found:{}:{}", id.0, people.id()), 1000) >= 15
            {
                continue;
            }
            let mut m = SelfRuleMovement {
                id: 0,
                people,
                country: id.clone(),
                aim: SelfRuleAim::Rights,
                since: day,
                aim_since: day,
                will: PLAIN_WILL,
                support: BTreeMap::new(),
                organisation: 10,
                memory: 0,
                language: LanguageStatus::Tolerated,
                self_rule: SelfRuleStatus::None,
                policy: SelfRulePolicy::Lawful,
                policy_since: None,
                demand: None,
                next_demand: Some(CampaignDay::new(day.units() + OPENING_QUIET)),
                promised: None,
                refusals: 0,
                vote: None,
                result: None,
                declared: None,
                parted: None,
                area: vec![],
                friends: BTreeMap::new(),
                temper: plain_temper(),
                leads_until: day,
                tide: 0,
            };
            (m.temper, m.leads_until) = self.choose_temper(&m);
            let targets = self.self_rule_targets(&m);
            let best = targets.values().max().copied().unwrap_or(0);
            if best < FOUNDS_AT {
                continue;
            }
            m.support = targets.into_iter().map(|(p, v)| (p, v * 5)).collect();
            m.id = self.ind_mut().number();
            let text = format!(
                "A {} has been founded in {}. It asks for {}.",
                m.phrase(),
                name(content, id),
                m.aim.demand()
            );
            self.note_self_rule(&m, &text);
            self.ind_mut().movements.push(m);
            self.event(id, false, text);
        }
    }
    /// What the treatment of movements costs a state, by name.
    pub(super) fn self_rule_accounts(&mut self, id: &CountryId) {
        let (mut police, mut mood) = (0, 0);
        let paid = self
            .ind()
            .movements
            .iter()
            .filter_map(|m| m.friends.get(id))
            .filter(|f| f.help == SelfRuleHelp::Money)
            .count() as i32;
        for m in self.ind().within(id) {
            match m.policy {
                SelfRulePolicy::Lawful => {}
                SelfRulePolicy::Watched => police -= 1,
                SelfRulePolicy::Suppressed => {
                    // What the opening budget already pays for is not charged again.
                    if movement_row(id, m.people)
                        .is_none_or(|r| r.policy != SelfRulePolicy::Suppressed)
                    {
                        police -= 3 + self.self_rule_strength(m) / 12;
                        mood -= 1;
                    }
                }
            }
            if movement_row(id, m.people).is_some_and(|r| r.policy == SelfRulePolicy::Watched)
                && m.policy == SelfRulePolicy::Watched
            {
                police += 1;
            }
        }
        let n = self.nation_mut(id);
        n.set_modifier("Police against movements", EffectKind::Income, police);
        n.set_modifier("Money for movements abroad", EffectKind::Income, -3 * paid);
        n.set_modifier("Suppressed movements", EffectKind::PublicMood, mood);
    }
}
impl SelfRuleAim {
    /// The demand as it reads in a sentence.
    pub fn demand(self) -> &'static str {
        match self {
            Self::Rights => "its language in schools and offices",
            Self::Autonomy => "a parliament for its provinces",
            Self::Federation => "a federal constitution",
            Self::Independence => "a state of its own",
        }
    }
}
