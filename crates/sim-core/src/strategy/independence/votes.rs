//! Votes on independence, declarations and what a government can do about them.
use super::*;

/// Days between an agreement on a vote and the vote.
pub const AGREED_VOTE: u32 = 360;
/// Days a movement needs to organise a vote of its own.
pub const OWN_VOTE: u32 = 240;
/// Days after a declaration in which the government can still decide.
pub const DECLARED_WAIT: u32 = 360;
/// Percent of the voters who must take part before others take a vote without agreement
/// seriously.
pub const OWN_VOTE_TURNOUT: i32 = 40;
/// Days after a lost vote before the question returns.
const VOTE_SETTLES: u32 = 5400;
/// Days in which a movement can act on a vote it has won without agreement.
const MANDATE_LASTS: u32 = 1080;
/// Organisation a movement needs to hold a vote without a parliament of its own.
const OWN_VOTE_ORGANISED: i32 = 60;

/// Tenths of a percent by which a campaign can move the people, either way.
const VOTE_SWING: i32 = 90;

/// A vote that has been called.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SelfRuleVote {
    pub day: CampaignDay,
    /// Whether the government agreed to it.
    pub agreed: bool,
}
/// Tenths of a percent in one province, or in all of them.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct VoteCount {
    pub yes: i32,
    pub turnout: i32,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SelfRuleResult {
    pub day: CampaignDay,
    pub agreed: bool,
    pub all: VoteCount,
    pub provinces: BTreeMap<String, VoteCount>,
}
impl SelfRuleResult {
    pub fn won(&self) -> bool {
        self.all.yes > 500 && (self.agreed || self.all.turnout >= OWN_VOTE_TURNOUT * 10)
    }
}

impl World {
    /// Provinces that would vote: where the people is a majority or close to one, else its
    /// homeland. The capital never does.
    pub fn vote_provinces(&self, m: &SelfRuleMovement) -> Vec<SelfRuleClaim> {
        let seat = seat_province(&m.country);
        let open: Vec<SelfRuleClaim> = self
            .self_rule_claims(m)
            .into_iter()
            .filter(|c| seat != Some(c.province.as_str()))
            .collect();
        let near: Vec<SelfRuleClaim> = open
            .iter()
            .filter(|c| c.standing != ClaimStanding::Homeland)
            .cloned()
            .collect();
        if near.is_empty() { open } else { near }
    }
    /// The count if the vote were held today, with the campaign moving `swing` tenths of a
    /// percent of the people towards leaving.
    pub fn vote_count(&self, m: &SelfRuleMovement, agreed: bool, swing: i32) -> SelfRuleResult {
        let mut provinces = BTreeMap::new();
        let (mut voters, mut cast, mut yes) = (0_i64, 0_i64, 0_i64);
        for c in self.vote_provinces(m) {
            let own = (c.support + swing).clamp(0, 1000);
            // Neighbours of another people seldom want the new border. Without an agreement
            // most of them, and many who would say no, stay at home.
            let (others, came, stayed): (i32, i32, i32) = if agreed {
                ((100 + swing / 2).clamp(0, 1000), 780, 740)
            } else {
                (50, (250 + own * 6 / 10).min(850), 120)
            };
            let share = i64::from(c.share);
            let a = share * i64::from(came);
            let b = (1000 - share) * i64::from(stayed);
            // Of those who stay at home in a vote without agreement most are against it.
            let own_yes = if agreed {
                own
            } else {
                (own * 1000 / came).min(970)
            };
            let y = (a * i64::from(own_yes) + b * i64::from(others)) / 1000;
            let count = VoteCount {
                yes: (y * 1000 / (a + b).max(1)) as i32,
                turnout: ((a + b) / 1000) as i32,
            };
            let all = self
                .st()
                .province_people(&c.province)
                .map_or(0, ProvincePeople::count);
            voters += all;
            cast += all * i64::from(count.turnout);
            yes += all * i64::from(count.turnout) * i64::from(count.yes) / 1000;
            provinces.insert(c.province, count);
        }
        SelfRuleResult {
            day: self.day,
            agreed,
            all: VoteCount {
                yes: (yes * 1000 / cast.max(1)) as i32,
                turnout: (cast / voters.max(1)) as i32,
            },
            provinces,
        }
    }
    /// Percent for leaving that a vote today would bring, from a bad campaign to a good one.
    pub fn vote_outlook(&self, m: &SelfRuleMovement, agreed: bool) -> (i32, i32) {
        let at = |swing| self.vote_count(m, agreed, swing).all.yes / 10;
        (at(-VOTE_SWING), at(VOTE_SWING))
    }
    /// Why a government could not lawfully agree to a vote, or what the law says.
    pub(in crate::strategy) fn vote_law(&self, id: &CountryId) -> Result<&'static str, String> {
        if self.basic_law(id).is_none() {
            return Ok("No constitution says anything about it");
        }
        match self.provision(id, Article::Secession) {
            Provision::SecessionBarred => Err(
                "The constitution forbids any part to leave. Amend “Leaving the state” first."
                    .into(),
            ),
            Provision::SecessionByVote => Ok("The constitution provides for such a vote"),
            _ => Ok("The constitution does not mention it"),
        }
    }
    pub(super) fn vote_terms(&self, m: &SelfRuleMovement, q: &mut Quote) -> Result<(), String> {
        let law = self.vote_law(&m.country)?;
        if m.vote.as_ref().is_some_and(|v| v.agreed) {
            return Err("The vote has been agreed already.".into());
        }
        if self.self_rule_fighting(m) {
            return Err("There is fighting in their provinces. End it first.".into());
        }
        let lawful = self.basic_law(&m.country).is_some()
            && self.provision(&m.country, Article::Secession) == Provision::SecessionByVote;
        q.influence = if lawful { 15 } else { 30 };
        q.lines.push(law.into());
        let (low, high) = self.vote_outlook(m, true);
        q.lines
            .push(format!("Held today, {low}% to {high}% would vote to leave"));
        q.lines
            .push("If they vote to leave, you let the provinces with a majority go".into());
        q.lines.push(format!(
            "If they vote to stay, the question rests for {} years",
            VOTE_SETTLES / 360
        ));
        q.lines.push("−3 approval at home".into());
        Ok(())
    }
    pub(super) fn self_rule_fighting(&self, m: &SelfRuleMovement) -> bool {
        self.self_rule_claims(m).iter().any(|c| {
            self.rb()
                .rising_in(&c.province)
                .is_some_and(RebelRising::armed)
                || self.st().theatre.ground.contains_key(&c.province)
        })
    }
    pub(super) fn agree_vote(&mut self, content: &Content, movement: u64) {
        let day = self.day;
        let Some(m) = self.self_rule_mut(movement) else {
            return;
        };
        m.demand = None;
        // A vote that is already being prepared keeps its day.
        let held = m
            .vote
            .as_ref()
            .map_or(CampaignDay::new(day.units() + AGREED_VOTE), |v| v.day);
        m.vote = Some(SelfRuleVote {
            day: held,
            agreed: true,
        });
        let m = m.clone();
        self.shift_approval(&m.country, -3);
        let text = format!(
            "{} and the {} agree on a vote about independence on {}.",
            name(content, &m.country),
            m.phrase(),
            spelled(held)
        );
        self.note_self_rule(&m, &text);
        self.world_news(&[&m.country], &text);
        self.record_statehood(&[&m.country.0], &text);
    }
    pub(super) fn stop_vote(&mut self, content: &Content, movement: u64) {
        let Some(m) = self.self_rule_mut(movement) else {
            return;
        };
        m.vote = None;
        m.memory = (m.memory + 15).min(100);
        m.organisation = (m.organisation - 6).max(0);
        m.refusals += 1;
        let m = m.clone();
        self.elected_frown(&m.country, 4);
        let text = format!(
            "{} stops the vote of the {}. Police seize ballot boxes and close polling places.",
            name(content, &m.country),
            m.phrase()
        );
        self.note_self_rule(&m, &text);
        self.world_news(&[&m.country], &text);
    }
    /// Votes, declarations and their deadlines. Tells whether the movement is busy with them.
    pub(super) fn step_vote(&mut self, content: &Content, m: &SelfRuleMovement) -> bool {
        if m.self_rule == SelfRuleStatus::Separate {
            return false;
        }
        let day = self.day;
        if let Some(v) = &m.vote {
            if v.day <= day {
                self.count_vote(content, m, v.agreed);
            }
            return true;
        }
        if let Some(since) = m.declared {
            if since.units() + DECLARED_WAIT <= day.units() {
                self.outlast(content, m);
            }
            return true;
        }
        if m.aim != SelfRuleAim::Independence || self.self_rule_fighting(m) {
            return false;
        }
        let strength = self.self_rule_strength(m);
        if let Some(r) = m.result.as_ref().filter(|r| {
            r.won() && !r.agreed && r.day.units() + MANDATE_LASTS >= day.units() && m.refusals > 0
        }) {
            if strength >= m.temper.asks_from()
                && self.roll(&format!("declare:{}", m.id), 100) < 3 * m.temper.hungry()
            {
                let yes = r.all.yes / 10;
                self.declare(content, m, yes);
                return true;
            }
            return false;
        }
        let able = m.policy != SelfRulePolicy::Suppressed
            && (self.self_rule_status(m) == SelfRuleStatus::Real
                || m.organisation >= OWN_VOTE_ORGANISED);
        let settled =
            (m.result.as_ref()).is_none_or(|r| r.day.units() + VOTE_SETTLES <= day.units());
        if able
            && settled
            && m.demand.is_none()
            && m.refusals > 0
            && strength >= m.temper.asks_from()
            // Nobody calls a vote to lose it.
            && self.vote_outlook(m, false).1 >= m.temper.dares()
            && self.roll(&format!("vote:{}", m.id), 100) < 6
        {
            let held = CampaignDay::new(day.units() + OWN_VOTE);
            if let Some(m) = self.self_rule_mut(m.id) {
                m.vote = Some(SelfRuleVote {
                    day: held,
                    agreed: false,
                });
            }
            let text = format!(
                "The {} in {} calls a vote on independence for {}. The government has not agreed to it.",
                m.phrase(),
                name(content, &m.country),
                spelled(held)
            );
            self.note_self_rule(m, &text);
            self.world_news(&[&m.country], &text);
            return true;
        }
        false
    }
    fn count_vote(&mut self, content: &Content, m: &SelfRuleMovement, agreed: bool) {
        let swing = self.roll(&format!("campaign:{}", m.id), 2 * VOTE_SWING + 1) - VOTE_SWING;
        let result = self.vote_count(m, agreed, swing);
        let day = self.day;
        let won = result.won();
        let (yes, turnout) = (result.all.yes / 10, result.all.turnout / 10);
        let place = name(content, &m.country);
        let now = self.self_rule_mut(m.id).expect("movement");
        now.vote = None;
        now.result = Some(result.clone());
        if !won {
            now.next_demand = Some(CampaignDay::new(day.units() + VOTE_SETTLES));
            now.organisation = (now.organisation - 10).max(0);
            now.memory = (now.memory - if agreed { 15 } else { 0 }).max(0);
            now.refusals = 0;
        }
        let m = now.clone();
        let text = if agreed {
            format!(
                "The provinces of the {} vote on leaving {place}: {yes}% for it, turnout {turnout}%. {}",
                m.group(),
                if won { "They leave." } else { "They stay." }
            )
        } else {
            format!(
                "The {} holds its vote on leaving {place} without the government: {yes}% for it, turnout {turnout}%.{}",
                m.phrase(),
                if won {
                    ""
                } else {
                    " Few abroad take the result as a mandate."
                }
            )
        };
        self.note_self_rule(&m, &text);
        self.world_news(&[&m.country], &text);
        self.record_statehood(&[&m.country.0], &text);
        if won && agreed {
            let area = self.leaving(&m);
            self.separate_self_rule(content, m.id, area, true);
        } else if !won {
            // Voters have asked for less than the movement did.
            self.set_aim(m.id, SelfRuleAim::Autonomy);
        }
    }
    /// Provinces in which the last vote had a majority, or all that would vote.
    pub fn leaving(&self, m: &SelfRuleMovement) -> Vec<String> {
        let voted: Vec<String> = m
            .result
            .iter()
            .flat_map(|r| &r.provinces)
            .filter(|(p, c)| {
                c.yes > 500 && self.st().province_holder(p) == Some(m.country.0.as_str())
            })
            .map(|(p, _)| p.clone())
            .collect();
        if voted.is_empty() {
            self.self_rule_provinces(m)
        } else {
            voted
        }
    }
    fn declare(&mut self, content: &Content, m: &SelfRuleMovement, yes: i32) {
        let day = self.day;
        let now = self.self_rule_mut(m.id).expect("movement");
        now.declared = Some(day);
        now.demand = None;
        let text = format!(
            "The {} declares independence from {}, after a vote with {yes}% in favour that the government did not accept.",
            m.phrase(),
            name(content, &m.country)
        );
        self.note_self_rule(m, &text);
        self.shift_tension(1);
        self.world_news(&[&m.country], &text);
        self.record_statehood(&[&m.country.0], &text);
    }
    /// Nobody has answered a declaration for a year: it holds or it withers.
    fn outlast(&mut self, content: &Content, m: &SelfRuleMovement) {
        if self.self_rule_strength(m) >= SELF_RULE_ASKS
            && self.self_rule_status(m) == SelfRuleStatus::Real
        {
            let area = self.leaving(m);
            self.separate_self_rule(content, m.id, area, false);
            return;
        }
        let day = self.day;
        let now = self.self_rule_mut(m.id).expect("movement");
        now.declared = None;
        now.result = None;
        now.organisation = (now.organisation - 10).max(0);
        now.next_demand = Some(CampaignDay::new(day.units() + NEXT_DEMAND));
        let text = format!(
            "A year after its declaration the {} still governs nothing. {} goes on as before.",
            m.phrase(),
            name(content, &m.country)
        );
        self.note_self_rule(m, &text);
        self.world_news(&[&m.country], &text);
    }
    /// The capital takes the powers of the provinces back after a declaration.
    pub(super) fn suspend_self_rule(&mut self, content: &Content, movement: u64) {
        let Some(m) = self.ind().movement(movement).cloned() else {
            return;
        };
        for p in self.self_rule_provinces(&m) {
            self.rb_mut().home_rule.remove(&p);
        }
        let protected = self.basic_law(&m.country).is_some()
            && self.provision(&m.country, Article::Assembly) == Provision::AssemblyProtected;
        let day = self.day;
        let now = self.self_rule_mut(movement).expect("movement");
        now.declared = None;
        now.result = None;
        now.self_rule = SelfRuleStatus::None;
        now.organisation = (now.organisation - 15).max(0);
        now.memory = (now.memory + 25).min(100);
        now.refusals += 1;
        now.next_demand = Some(CampaignDay::new(day.units() + NEXT_DEMAND));
        now.policy = if protected {
            SelfRulePolicy::Watched
        } else {
            SelfRulePolicy::Suppressed
        };
        now.policy_since = Some(day);
        let m = now.clone();
        self.elected_frown(&m.country, 6);
        let text = format!(
            "{} declares the independence of the {} void, takes over their offices and arrests their leaders.",
            name(content, &m.country),
            m.group()
        );
        self.note_self_rule(&m, &text);
        self.world_news(&[&m.country], &text);
        self.record_statehood(&[&m.country.0], &text);
    }
    /// The provinces are lost to the government, by agreement or in fact.
    pub(in crate::strategy) fn separate_self_rule(
        &mut self,
        content: &Content,
        movement: u64,
        area: Vec<String>,
        agreed: bool,
    ) {
        let Some(old) = self.ind().movement(movement).cloned() else {
            return;
        };
        if area.is_empty() {
            return;
        }
        for p in &area {
            self.rb_mut().home_rule.remove(p);
            self.calm_anger(p, 0);
        }
        let day = self.day;
        let now = self.self_rule_mut(movement).expect("movement");
        now.self_rule = SelfRuleStatus::Separate;
        now.area = area.clone();
        now.parted = Some(SelfRuleParting { day, agreed });
        now.aim = SelfRuleAim::Independence;
        now.vote = None;
        now.demand = None;
        now.declared = None;
        let (prestige, approval) = if agreed { (-4, -3) } else { (-10, -6) };
        let id = old.country.clone();
        self.nation_mut(&id).gain_prestige(prestige);
        self.shift_approval(&id, approval);
        let names: Vec<String> = area
            .iter()
            .map(|p| self.province_name(content, p))
            .collect();
        let list = names.join(" and ");
        let text = if agreed {
            format!(
                "{} hands over {list} to the {}.",
                name(content, &id),
                old.phrase()
            )
        } else {
            format!(
                "{} no longer governs {list}. The {} runs the area.",
                name(content, &id),
                old.phrase()
            )
        };
        self.note_self_rule(&old, &text);
        self.world_news(&[&id], &text);
        let mut about = vec![id.0.as_str()];
        about.extend(area.iter().map(String::as_str));
        self.record_statehood(&about, &text);
    }
}
