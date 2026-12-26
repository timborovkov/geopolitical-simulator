//! A union of states at work: who belongs, who leads, what is shared, how well it holds
//! together, and how members come and go.
use super::*;
use crate::strategy::views::{name, target_name};

/// Days between two motions in the common council.
pub const MOTION_REST: u32 = 180;
/// Days a motion is debated before the vote.
pub const MOTION_DAYS: u32 = 60;
/// Days from the founding of a full merger to one army and one treasury.
pub const MERGER_DAYS: u32 = 1825;
/// Days between a decision to leave and the exit.
pub const EXIT_DAYS: u32 = 360;
/// Discontent at which a member government asks to leave.
pub const LEAVES_AT: i32 = 70;
/// Most that work for the leadership adds before one election.
pub const LEADERSHIP_CAP: i32 = 24;
/// People behind one point of weight of a smaller state, for votes by population.
const PEOPLE_PER_WEIGHT: i64 = 5_000_000;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Federation {
    pub id: u64,
    pub title: String,
    pub form: UnionForm,
    pub seat: CountryId,
    pub founded: CampaignDay,
    pub members: BTreeMap<CountryId, FederalMember>,
    /// Smaller states that belong in their own right.
    #[serde(default)]
    pub small: BTreeMap<String, SmallMember>,
    /// Shared powers and the day each takes effect.
    pub powers: BTreeMap<FederalPower, CampaignDay>,
    pub rule: FederalRule,
    pub share: PowerShare,
    /// Basis points of output each member pays in.
    pub budget: i32,
    pub shared_debt: bool,
    pub exit_right: bool,
    /// The member whose government leads.
    pub leader: CountryId,
    /// Invented head of the common government.
    pub leader_name: String,
    pub leader_since: CampaignDay,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub term_until: Option<CampaignDay>,
    /// 0 through 100.
    pub cohesion: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vote: Option<FederalVote>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_motion: Option<CampaignDay>,
    /// The day on which the members become one country.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub merges: Option<CampaignDay>,
    /// One army and one treasury; members are constituent states.
    #[serde(default)]
    pub merged: bool,
    /// Past elections, newest last.
    #[serde(default)]
    pub elections: Vec<FederalElection>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FederalMember {
    pub joined: CampaignDay,
    /// Percent of its people who want to belong.
    pub support: i32,
    pub discontent: i32,
    /// Won by campaigning for the leadership; spent at the next election.
    #[serde(default)]
    pub campaign: i32,
    #[serde(default)]
    pub decreed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leaves: Option<CampaignDay>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_demand: Option<CampaignDay>,
    /// Army, navy and air strength brought into a merger.
    #[serde(default)]
    pub forces: [i32; 3],
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SmallMember {
    pub joined: CampaignDay,
    pub support: i32,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FederalElection {
    pub day: CampaignDay,
    pub winner: CountryId,
    pub name: String,
    /// Percent of the votes for each candidate country.
    pub results: BTreeMap<CountryId, i32>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FederalMotion {
    Share(FederalPower),
    Return(FederalPower),
    Budget(i32),
    Admit(String),
    Rule(FederalRule),
    /// Become one country.
    Merge,
    Dissolve,
}
impl FederalMotion {
    /// Percent of all votes that must be exceeded.
    pub fn need(&self) -> i32 {
        match self {
            Self::Budget(_) | Self::Admit(_) => 50,
            Self::Merge => 99,
            _ => 66,
        }
    }
    pub fn title(&self, content: &Content) -> String {
        match self {
            Self::Share(p) => format!("Share: {}", p.label().to_lowercase()),
            Self::Return(p) => format!("Return to the members: {}", p.label().to_lowercase()),
            Self::Budget(v) => format!("Common budget of {}.{}% of output", v / 100, v % 100 / 10),
            Self::Admit(code) => format!("Admit {}", target_name(content, code)),
            Self::Rule(r) => format!("New constitution: {}", r.label().to_lowercase()),
            Self::Merge => "Become one country".into(),
            Self::Dissolve => "Dissolve the union".into(),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FederalVote {
    pub id: u64,
    pub motion: FederalMotion,
    pub by: CountryId,
    pub ends: CampaignDay,
    /// Ballots cast by hand: 1 yes, -1 no, 0 abstention.
    pub ballots: BTreeMap<CountryId, i32>,
}
/// A member that left against the will of the rest.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Breakaway {
    pub member: CountryId,
    pub federation: u64,
    pub day: CampaignDay,
    pub leader: CountryId,
}
impl Federation {
    /// Whether a power is already in common hands.
    pub fn shares(&self, p: FederalPower, today: CampaignDay) -> bool {
        self.powers.get(&p).is_some_and(|d| *d <= today)
    }
    pub fn size(&self) -> usize {
        self.members.len() + self.small.len()
    }
    /// The state that others see: one actor on the map once foreign policy is shared.
    pub fn speaks_as_one(&self, today: CampaignDay) -> bool {
        self.shares(FederalPower::Foreign, today)
    }
}

impl World {
    pub fn federations(&self) -> &[Federation] {
        self.unions_state().map_or(&[], |u| &u.federations)
    }
    pub fn federation(&self, id: u64) -> Option<&Federation> {
        self.federations().iter().find(|f| f.id == id)
    }
    /// The union a power belongs to.
    pub fn federation_of(&self, id: &CountryId) -> Option<&Federation> {
        self.federations()
            .iter()
            .find(|f| f.members.contains_key(id))
    }
    /// The union a smaller state belongs to in its own right.
    pub fn federation_of_small(&self, code: &str) -> Option<&Federation> {
        self.federations()
            .iter()
            .find(|f| f.small.contains_key(code))
    }
    /// The power whose word counts abroad for this one: itself, or the leader of a union
    /// with a common foreign policy.
    pub fn speaks_for(&self, id: &CountryId) -> CountryId {
        self.federation_of(id)
            .filter(|f| f.speaks_as_one(self.day))
            .map_or_else(|| id.clone(), |f| f.leader.clone())
    }
    pub(in crate::strategy) fn fed_mut(&mut self, id: u64) -> Option<&mut Federation> {
        self.un_mut().federations.iter_mut().find(|f| f.id == id)
    }

    // ---- Beginning --------------------------------------------------------------

    /// Turn a group of states into a federation. Powers move step by step over three
    /// years. Other systems, such as an international organisation at the end of its
    /// integration, call this when their own conditions are met.
    pub fn begin_federation(
        &mut self,
        content: &Content,
        members: &[CountryId],
        small_members: &[String],
        title: &str,
        seat: &CountryId,
    ) -> Result<(), String> {
        let Some(state) = &self.strategy else {
            return Err("This campaign has no unions.".into());
        };
        let mut ids = members.to_vec();
        ids.sort();
        ids.dedup();
        if ids.is_empty() || ids.len() != members.len() || !ids.contains(seat) {
            return Err("A union needs different members, one of which holds the seat.".into());
        }
        if ids.len() + small_members.len() < 2 {
            return Err("A union needs at least two members.".into());
        }
        for (i, id) in ids.iter().enumerate() {
            let Some(n) = state.nations.get(id) else {
                return Err(format!("Unknown country: {}.", id.0));
            };
            let who = name(content, id);
            if let Some(f) = self.federation_of(id) {
                return Err(format!("{who} already belongs to the {}.", f.title));
            }
            if n.overlord.is_some() {
                return Err(format!("{who} is not independent."));
            }
            if let Some(foe) = ids[i + 1..].iter().find(|o| state.at_war(id, o)) {
                return Err(format!("{who} and {} are at war.", name(content, foe)));
            }
        }
        for (i, code) in small_members.iter().enumerate() {
            if small_members[..i].contains(code) {
                return Err("A state can only join once.".into());
            }
            self.may_join_as_state(content, code, &ids)?;
        }
        let mut terms = UnionTerms::draft(UnionForm::Federation, seat, title);
        if self.currency_can_unite(&ids) && !ids.iter().any(|m| self.keeps_own_money(m)) {
            terms.powers.push(FederalPower::Currency);
        }
        let terms = terms.tidy();
        terms.check()?;
        let support: BTreeMap<CountryId, (i32, bool)> = ids
            .iter()
            .map(|m| {
                let s = self.union_support(content, m, &ids, &terms).0;
                // The road there has already persuaded a majority.
                (m.clone(), (s.max(50), false))
            })
            .collect();
        self.erect_union(content, &terms, &support, small_members);
        Ok(())
    }
    /// Unions among some of these powers give way to the larger one they now found.
    pub(in crate::strategy) fn end_smaller_unions(
        &mut self,
        content: &Content,
        powers: &[CountryId],
        title: &str,
    ) {
        let older: Vec<u64> = self
            .federations()
            .iter()
            .filter(|f| f.members.keys().all(|m| powers.contains(m)))
            .map(|f| f.id)
            .collect();
        for id in older {
            self.dissolve_union(content, id, &format!("Its members found the {title}."));
        }
    }
    /// A money the world saves in, outside the shared one, is not given up lightly.
    fn keeps_own_money(&self, id: &CountryId) -> bool {
        self.currency_trusted(id) && self.currency_union_of(id).is_none()
    }
    pub(in crate::strategy) fn may_join_as_state(
        &self,
        content: &Content,
        code: &str,
        members: &[CountryId],
    ) -> Result<(), String> {
        if !self.st().minors.contains_key(code) {
            return Err(format!("Unknown state: {code}."));
        }
        let place = target_name(content, code);
        if let Some(f) = self.federation_of_small(code) {
            return Err(format!("{place} already belongs to the {}.", f.title));
        }
        self.occupied_refusal(content, code)?;
        match self
            .state_bond(code)
            .filter(|b| b.step >= Some(StateStep::Protected) && !members.contains(&b.patron))
        {
            Some(b) => Err(format!(
                "{place} is a protectorate of {}.",
                name(content, &b.patron)
            )),
            None => Ok(()),
        }
    }
    pub(in crate::strategy) fn found_union(&mut self, content: &Content, p: &UnionProject) {
        let support = p
            .members
            .iter()
            .map(|(id, m)| (id.clone(), (m.support, m.route == VoteRoute::Decree)))
            .collect();
        self.erect_union(content, &p.terms, &support, &[]);
    }
    pub(in crate::strategy) fn erect_union(
        &mut self,
        content: &Content,
        terms: &UnionTerms,
        support: &BTreeMap<CountryId, (i32, bool)>,
        small: &[String],
    ) {
        let day = self.day;
        let id = self.st_mut().allocate();
        let after = |days: u32| CampaignDay::new(day.units() + days);
        let ids: Vec<CountryId> = support.keys().cloned().collect();
        let members = support
            .iter()
            .map(|(id, (support, decreed))| {
                (id.clone(), FederalMember::new(day, *support, *decreed))
            })
            .collect();
        let small_members = small
            .iter()
            .map(|c| {
                (
                    c.clone(),
                    SmallMember {
                        joined: day,
                        support: 55,
                    },
                )
            })
            .collect();
        let leader = terms.seat.clone();
        let leader_name = self.federal_name(&leader, id, 0);
        self.un_mut().federations.push(Federation {
            id,
            title: terms.title.clone(),
            form: terms.form,
            seat: terms.seat.clone(),
            founded: day,
            members,
            small: small_members,
            powers: terms
                .powers
                .iter()
                .map(|p| (*p, after(p.delay())))
                .collect(),
            rule: terms.rule,
            share: terms.share,
            budget: terms.budget,
            shared_debt: terms.shared_debt,
            exit_right: terms.exit_right,
            leader,
            leader_name,
            leader_since: day,
            term_until: terms.rule.term().map(after),
            cohesion: 55,
            vote: None,
            next_motion: Some(after(MOTION_REST)),
            merges: (terms.form == UnionForm::Merger).then(|| after(MERGER_DAYS)),
            merged: false,
            elections: vec![],
        });
        for code in small {
            self.settle_into_union(code);
        }
        // Members are allies from the first day.
        for (i, a) in ids.iter().enumerate() {
            for b in &ids[i + 1..] {
                self.reconcile_members(a, b);
            }
        }
        for id in &ids {
            self.nation_mut(id).gain_prestige(5);
            // A project that was still open for one of them has lost its point.
            self.un_mut()
                .projects
                .retain(|p| !p.members.contains_key(id));
        }
        // A state too large to ignore appears; those with reason to fear it take note.
        if terms.form >= UnionForm::Federation {
            for id in &ids {
                self.raise_alarm(content, &terms.seat, &id.0, 4, "A new union of states");
            }
        }
        let mut names: Vec<String> = ids.iter().map(|i| name(content, i)).collect();
        names.extend(small.iter().map(|c| target_name(content, c)));
        let text = format!("{} found the {}.", and_list(&names), terms.title);
        let involved: Vec<&CountryId> = ids.iter().collect();
        self.world_news(&involved, &text);
        let mut about: Vec<&str> = ids.iter().map(|i| i.0.as_str()).collect();
        about.extend(small.iter().map(String::as_str));
        self.record_statehood(&about, &text);
        self.federal_accounts(content);
    }
    fn reconcile_members(&mut self, a: &CountryId, b: &CountryId) {
        if self.st().at_war(a, b) {
            return;
        }
        let r = self.st_mut().relation_mut(a, b);
        r.pacts
            .retain(|p| !matches!(p, Pact::Sanctions | Pact::Nonaggression));
        r.sanctioned_by = None;
        for pact in [Pact::Alliance, Pact::Trade] {
            if !self.st().has_pact(a, b, pact) {
                self.sign_pact(a, b, pact);
            }
        }
    }
    /// Its old agreement gives way to membership.
    fn settle_into_union(&mut self, code: &str) {
        self.un_mut().bonds.remove(code);
    }
    fn federal_name(&self, home: &CountryId, union: u64, serial: u64) -> String {
        let h = crate::stable_hash(
            format!("{}:federal:{union}:{}:{serial}", self.seed, home.0).as_bytes(),
        );
        let mixed = (h ^ (h >> 31)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        politics::federal_person(home, (mixed >> 40) as usize, (mixed >> 20) as usize % 1000)
    }
    pub(in crate::strategy) fn admit_power(
        &mut self,
        content: &Content,
        federation: u64,
        id: &CountryId,
        support: i32,
        decreed: bool,
    ) {
        let day = self.day;
        let Some(f) = self.fed_mut(federation) else {
            return;
        };
        f.members
            .insert(id.clone(), FederalMember::new(day, support, decreed));
        let (title, others): (String, Vec<CountryId>) = (
            f.title.clone(),
            f.members.keys().filter(|m| *m != id).cloned().collect(),
        );
        for o in &others {
            self.reconcile_members(id, o);
        }
        let text = format!("{} joins the {title}.", name(content, id));
        let mut involved: Vec<&CountryId> = others.iter().collect();
        involved.push(id);
        self.world_news(&involved, &text);
        self.record_statehood(&[&id.0], &text);
        self.federal_accounts(content);
        if self.federation(federation).is_some_and(|f| f.merged) {
            self.pool_forces(federation);
        }
    }

    // ---- Votes and elections ----------------------------------------------------

    /// Each member's share of the votes in thousandths, smaller states included.
    pub fn federal_weights(&self, content: &Content, f: &Federation) -> BTreeMap<String, i32> {
        let people = |code: &str| match content.country(&CountryId(code.into())) {
            Some(c) => (c.population.0 as i64).max(1),
            None => i64::from(self.minor_weight(content, code)) * PEOPLE_PER_WEIGHT,
        };
        let codes: Vec<String> = f
            .members
            .keys()
            .map(|m| m.0.clone())
            .chain(f.small.keys().cloned())
            .collect();
        let raw: Vec<i64> = codes
            .iter()
            .map(|c| match f.share {
                PowerShare::Equal => 1000,
                _ => people(c),
            })
            .collect();
        let raw = if f.share == PowerShare::SeatLeads {
            let rest: i64 = codes
                .iter()
                .zip(&raw)
                .filter(|(c, _)| **c != f.seat.0)
                .map(|(_, v)| v)
                .sum();
            codes
                .iter()
                .zip(raw)
                .map(|(c, v)| if *c == f.seat.0 { rest.max(1) } else { v })
                .collect()
        } else {
            raw
        };
        let total: i64 = raw.iter().sum::<i64>().max(1);
        codes
            .into_iter()
            .zip(raw)
            .map(|(c, v)| (c, (v * 1000 / total) as i32))
            .collect()
    }
    /// How a member government leans on a motion, with reasons.
    pub fn federal_stance(
        &self,
        content: &Content,
        f: &Federation,
        motion: &FederalMotion,
        by: &CountryId,
        voter: &str,
    ) -> Acceptance {
        let mut a = Acceptance::default();
        let id = CountryId(voter.into());
        if voter == by.0 {
            a.add("Its own motion", 80);
            return a;
        }
        let Some(m) = f.members.get(&id) else {
            // Smaller states like rules that bind the large ones.
            let s = f.small.get(voter).map_or(50, |s| s.support);
            a.add("Support for the union", (s - 45) / 2);
            a.add(
                "Its own interest",
                match motion {
                    FederalMotion::Budget(v) => (v - f.budget) / 6,
                    FederalMotion::Admit(_) => 12,
                    FederalMotion::Dissolve | FederalMotion::Merge => -35,
                    FederalMotion::Return(_) => -10,
                    _ => 6,
                },
            );
            return a;
        };
        a.add("Support for the union", (m.support - 50) / 2);
        a.add(
            format!("Opinion of {}", name(content, by)),
            self.st().opinion(&id, by) / 5,
        );
        a.add("Discontent", -m.discontent / 4);
        let leads = f.leader == id;
        let payer = self.federal_balance(content, f, &id);
        match motion {
            FederalMotion::Share(p) => {
                a.add(
                    "Handing over more",
                    match p {
                        FederalPower::Budget => -12,
                        FederalPower::Currency | FederalPower::Defence => -18,
                        FederalPower::Foreign => -30,
                    },
                );
                a.add("How well the union holds", (f.cohesion - 50) / 3);
                a.add("It leads the union", if leads { 12 } else { 0 });
            }
            FederalMotion::Return(_) => {
                a.add("Getting a power back", 6);
                a.add("How well the union holds", (50 - f.cohesion) / 2);
                a.add("It leads the union", if leads { -20 } else { 0 });
            }
            FederalMotion::Budget(v) => {
                let more = v - f.budget;
                a.add(
                    "What it pays or receives",
                    if payer >= 0 { more / 6 } else { -more / 6 },
                );
            }
            FederalMotion::Admit(code) => {
                a.add("A larger union", 6);
                a.add("Interests there", 4 * interest_in(&id, code));
                a.add("It would cost money", if payer < 0 { -5 } else { -2 });
            }
            FederalMotion::Rule(r) => {
                let could = r.term().is_some();
                a.add(
                    "Who could lead",
                    match (id == f.seat, could) {
                        (true, true) => -10,
                        (true, false) => 25,
                        (false, true) => 14,
                        (false, false) => -40,
                    },
                );
            }
            FederalMotion::Merge => {
                a.add("The end of its own state", if leads { -20 } else { -70 });
                a.add("How well the union holds", f.cohesion / 2);
            }
            FederalMotion::Dissolve => {
                a.add("What has been built", -30);
                a.add("How well the union holds", 50 - f.cohesion);
                a.add("Discontent", m.discontent / 2);
            }
        }
        a
    }
    /// Thousandths of the votes for and against as things stand.
    pub fn federal_count(&self, content: &Content, f: &Federation, v: &FederalVote) -> (i32, i32) {
        let (mut yes, mut no) = (0, 0);
        for (code, weight) in self.federal_weights(content, f) {
            let id = CountryId(code.clone());
            let ballot = match v.ballots.get(&id) {
                Some(b) => *b,
                None if id == self.player && f.members.contains_key(&id) => 0,
                None => {
                    if self
                        .federal_stance(content, f, &v.motion, &v.by, &code)
                        .accepted()
                    {
                        1
                    } else {
                        -1
                    }
                }
            };
            match ballot {
                1 => yes += weight,
                -1 => no += weight,
                _ => {}
            }
        }
        (yes, no)
    }
    pub(in crate::strategy) fn federal_vote_passes(
        motion: &FederalMotion,
        yes: i32,
        no: i32,
    ) -> bool {
        yes > 0 && yes * 100 > motion.need() * (yes + no)
    }
    pub(in crate::strategy) fn cast_federal_vote(
        &mut self,
        federation: u64,
        id: &CountryId,
        ballot: i32,
    ) {
        if let Some(v) = self.fed_mut(federation).and_then(|f| f.vote.as_mut()) {
            v.ballots.insert(id.clone(), ballot);
        }
    }
    pub(in crate::strategy) fn open_federal_vote(
        &mut self,
        content: &Content,
        federation: u64,
        by: &CountryId,
        motion: &FederalMotion,
    ) {
        let day = self.day.units();
        let vote = self.st_mut().allocate();
        let player = self.player.clone();
        let Some(f) = self.fed_mut(federation) else {
            return;
        };
        f.vote = Some(FederalVote {
            id: vote,
            motion: motion.clone(),
            by: by.clone(),
            ends: CampaignDay::new(day + MOTION_DAYS),
            ballots: [(by.clone(), 1)].into(),
        });
        f.next_motion = Some(CampaignDay::new(day + MOTION_DAYS + MOTION_REST));
        let (title, ours) = (f.title.clone(), f.members.contains_key(&player));
        let what = motion.title(content);
        if ours && by != &self.player {
            let text = format!(
                "{} puts a motion to the council of the {title}. {what}.",
                name(content, by)
            );
            self.union_matter(
                MOTION_DAYS - 5,
                UnionMatterKind::Vote { federation, vote },
                &text,
            );
        }
    }
    fn close_federal_vote(&mut self, content: &Content, federation: u64) {
        let Some((f, v)) = self
            .federation(federation)
            .and_then(|f| Some((f.clone(), f.vote.clone()?)))
        else {
            return;
        };
        let (yes, no) = self.federal_count(content, &f, &v);
        let passed = Self::federal_vote_passes(&v.motion, yes, no);
        self.fed_mut(federation).expect("union").vote = None;
        let involved: Vec<&CountryId> = f.members.keys().collect();
        let share = yes * 100 / (yes + no).max(1);
        let text = format!(
            "Council of the {}: {}. {} with {share}% of the votes.",
            f.title,
            v.motion.title(content),
            if passed { "Passed" } else { "Rejected" }
        );
        self.world_news(&involved, &text);
        // Being outvoted leaves a mark.
        for (id, m) in &f.members {
            let voted = v.ballots.get(id).copied().unwrap_or_else(|| {
                let s = self.federal_stance(content, &f, &v.motion, &v.by, &id.0);
                if s.accepted() { 1 } else { -1 }
            });
            let _ = m;
            if (voted == -1 && passed || voted == 1 && !passed && id == &v.by)
                && let Some(m) = self.fed_mut(federation).and_then(|f| f.members.get_mut(id))
            {
                m.discontent = (m.discontent + 6).min(100);
            }
        }
        if !passed {
            return;
        }
        self.record_statehood(&[&v.by.0], &text);
        let day = self.day.units();
        let after = |d: u32| CampaignDay::new(day + d);
        match &v.motion {
            FederalMotion::Share(p) => {
                let f = self.fed_mut(federation).expect("union");
                f.powers.insert(*p, after(p.delay() / 2));
                if *p == FederalPower::Budget && f.budget == 0 {
                    f.budget = 60;
                }
                f.outgrow();
            }
            FederalMotion::Return(p) => {
                let f = self.fed_mut(federation).expect("union");
                f.powers.remove(p);
                if *p == FederalPower::Budget {
                    f.budget = 0;
                }
                f.outgrow();
            }
            FederalMotion::Budget(b) => self.fed_mut(federation).expect("union").budget = *b,
            FederalMotion::Rule(r) => {
                let f = self.fed_mut(federation).expect("union");
                f.rule = *r;
                f.term_until = r.term().map(|_| after(180));
                if r.term().is_none() {
                    let seat = f.seat.clone();
                    self.install_leader(content, federation, &seat, BTreeMap::new());
                }
            }
            FederalMotion::Admit(code) => {
                let ids: Vec<CountryId> = f.members.keys().cloned().collect();
                if self.may_join_as_state(content, code, &ids).is_ok() {
                    let support = self.state_support(content, &f.leader, code).0.clamp(35, 80);
                    let day = self.day;
                    self.fed_mut(federation).expect("union").small.insert(
                        code.clone(),
                        SmallMember {
                            joined: day,
                            support,
                        },
                    );
                    self.settle_into_union(code);
                    let text = format!(
                        "{} joins the {} as a member state.",
                        target_name(content, code),
                        f.title
                    );
                    self.world_news(&involved, &text);
                    self.record_statehood(&[code], &text);
                }
            }
            FederalMotion::Merge => {
                let f = self.fed_mut(federation).expect("union");
                f.form = UnionForm::Merger;
                f.exit_right = false;
                f.merges = Some(after(MERGER_DAYS));
            }
            FederalMotion::Dissolve => {
                self.dissolve_union(content, federation, "Its members part in peace.");
            }
        }
        self.federal_accounts(content);
    }
    /// Votes each candidate country would win today, in percent.
    pub fn federal_race(&self, content: &Content, f: &Federation) -> BTreeMap<CountryId, i32> {
        let weights = self.federal_weights(content, f);
        let mut points: BTreeMap<CountryId, i32> = BTreeMap::new();
        let terms = f
            .elections
            .iter()
            .rev()
            .take_while(|e| e.winner == f.leader)
            .count() as i32
            + 1;
        for (id, m) in &f.members {
            let friends: Vec<i32> = f
                .members
                .keys()
                .filter(|o| *o != id)
                .map(|o| self.st().opinion(id, o))
                .collect();
            let liked = friends.iter().sum::<i32>() / (friends.len() as i32).max(1);
            let home = weights.get(&id.0).copied().unwrap_or(0) / 10;
            let mut v = 20
                + liked / 3
                + self.countries[id].approval / 4
                + self.nation(id).prestige / 5
                + m.campaign
                - self.infamy(id) / 3;
            // People vote for their own first; governments care less about size.
            v += match f.rule {
                FederalRule::President => home * 2 / 3,
                _ => home / 3,
            };
            if &f.leader == id {
                v -= match f.rule {
                    FederalRule::Council => 14 * terms,
                    _ => 7 * terms - 5,
                };
            }
            points.insert(id.clone(), v.max(2));
        }
        // The strongest candidates draw votes from the weak ones.
        let squares: i32 = points.values().map(|v| v * v / 10).sum::<i32>().max(1);
        points
            .into_iter()
            .map(|(id, v)| (id, v * v / 10 * 100 / squares))
            .collect()
    }
    fn hold_federal_election(&mut self, content: &Content, federation: u64) {
        let Some(f) = self.federation(federation).cloned() else {
            return;
        };
        let mut race = self.federal_race(content, &f);
        for (id, v) in &mut race {
            *v = (*v + self.roll(&format!("federal:{}", id.0), 13) - 6).max(0);
        }
        let Some(winner) = race
            .iter()
            .max_by_key(|(id, v)| (**v, std::cmp::Reverse((*id).clone())))
            .map(|(id, _)| id.clone())
        else {
            return;
        };
        let term = f.rule.term().unwrap_or(1461);
        let until = CampaignDay::new(self.day.units() + term);
        let x = self.fed_mut(federation).expect("union");
        x.term_until = Some(until);
        for m in x.members.values_mut() {
            m.campaign = 0;
        }
        self.install_leader(content, federation, &winner, race);
    }
    fn install_leader(
        &mut self,
        content: &Content,
        federation: u64,
        winner: &CountryId,
        results: BTreeMap<CountryId, i32>,
    ) {
        let Some(f) = self.federation(federation).cloned() else {
            return;
        };
        let day = self.day;
        let changed = &f.leader != winner;
        let person = if changed {
            self.federal_name(winner, federation, f.elections.len() as u64 + 1)
        } else {
            f.leader_name.clone()
        };
        let x = self.fed_mut(federation).expect("union");
        x.leader = winner.clone();
        x.leader_name = person.clone();
        if changed {
            x.leader_since = day;
        }
        x.elections.push(FederalElection {
            day,
            winner: winner.clone(),
            name: person.clone(),
            results,
        });
        if x.elections.len() > 20 {
            x.elections.remove(0);
        }
        if changed && f.merged {
            // The army follows the common government.
            self.move_forces(&f.leader, winner);
        }
        self.nation_mut(winner).gain_prestige(3);
        let involved: Vec<&CountryId> = f.members.keys().collect();
        let text = if changed {
            format!(
                "{person} of {} now leads the {}.",
                name(content, winner),
                f.title
            )
        } else {
            format!("{person} stays at the head of the {}.", f.title)
        };
        self.world_news(&involved, &text);
        self.record_statehood(&[&winner.0], &text);
    }

    // ---- Every day and month ------------------------------------------------------

    pub(in crate::strategy) fn federations_daily(&mut self, content: &Content) {
        if self.un().federations.is_empty() && self.un().breakaways.is_empty() {
            return;
        }
        let day = self.day;
        let ids: Vec<u64> = self.un().federations.iter().map(|f| f.id).collect();
        for id in ids {
            let f = self.federation(id).expect("union").clone();
            for (p, _) in f.powers.iter().filter(|(_, d)| **d == day) {
                self.power_takes_effect(content, id, *p);
            }
            if f.merges.is_some_and(|d| d <= day) {
                self.complete_merger(content, id);
            }
            if f.vote.as_ref().is_some_and(|v| v.ends <= day) {
                self.close_federal_vote(content, id);
            }
            let Some(f) = self.federation(id).cloned() else {
                continue;
            };
            if f.term_until.is_some_and(|d| d <= day) {
                self.hold_federal_election(content, id);
            }
            let leaving: Vec<CountryId> = f
                .members
                .iter()
                .filter(|(_, m)| m.leaves.is_some_and(|d| d <= day))
                .map(|(c, _)| c.clone())
                .collect();
            for m in leaving {
                self.leave_union(content, id, &m, true);
            }
            self.stand_together(content, id);
        }
        self.settle_breakaways(content);
    }
    /// An attack on one is an attack on all; with one foreign policy every war is common.
    fn stand_together(&mut self, content: &Content, id: u64) {
        let Some(f) = self.federation(id) else {
            return;
        };
        let (foreign, defence) = (
            f.shares(FederalPower::Foreign, self.day),
            f.shares(FederalPower::Defence, self.day),
        );
        if !foreign && !defence {
            return;
        }
        let ids: Vec<CountryId> = f.members.keys().cloned().collect();
        let mut joins: Vec<(u64, CountryId, bool)> = vec![];
        for w in &self.st().wars {
            let sides: Vec<bool> = ids.iter().filter_map(|m| w.side(m)).collect();
            let Some(attacking) = sides.first().copied() else {
                continue;
            };
            if sides.iter().any(|s| *s != attacking) || attacking && !foreign {
                continue;
            }
            joins.extend(
                ids.iter()
                    .filter(|m| w.side(m).is_none())
                    .map(|m| (w.id, m.clone(), attacking)),
            );
        }
        for (war, m, attacking) in joins {
            self.join_war(content, war, &m, attacking);
        }
    }
    fn power_takes_effect(&mut self, content: &Content, id: u64, p: FederalPower) {
        let Some(f) = self.federation(id).cloned() else {
            return;
        };
        let ids: Vec<CountryId> = f.members.keys().cloned().collect();
        match p {
            FederalPower::Currency => {
                for m in &ids {
                    self.take_union_currency(content, m, &ids);
                }
            }
            FederalPower::Foreign => {
                // The common government takes over what each member had promised.
                for m in ids.iter().filter(|m| **m != f.leader) {
                    self.copy_pacts(m, &f.leader, &ids);
                }
                self.share_pacts(&f);
            }
            _ => {}
        }
        let involved: Vec<&CountryId> = ids.iter().collect();
        let text = format!("The {} takes over: {}.", f.title, p.label().to_lowercase());
        self.world_news(&involved, &text);
        self.record_statehood(&[], &text);
        self.federal_accounts(content);
    }
    /// `to` gains the treaties of `from` with everybody outside, where nothing forbids it.
    fn copy_pacts(&mut self, from: &CountryId, to: &CountryId, members: &[CountryId]) {
        for pact in [Pact::Alliance, Pact::Trade, Pact::Nonaggression] {
            for partner in self.st().partners(from, pact) {
                let state = self.st();
                if members.contains(&partner)
                    || state.has_pact(to, &partner, pact)
                    || pact == Pact::Nonaggression && state.has_pact(to, &partner, Pact::Alliance)
                    || state.has_pact(to, &partner, Pact::Sanctions)
                    || state.at_war(to, &partner)
                    || state.opinion(to, &partner) < -20
                {
                    continue;
                }
                self.sign_pact(to, &partner, pact);
            }
        }
    }
    /// Members hold the treaties of the leading government, no more and no fewer.
    fn share_pacts(&mut self, f: &Federation) {
        let ids: Vec<CountryId> = f.members.keys().cloned().collect();
        for m in ids.iter().filter(|m| **m != f.leader) {
            self.copy_pacts(&f.leader, m, &ids);
            for partner in self.st().partners(m, Pact::Alliance) {
                if !ids.contains(&partner)
                    && !self.st().has_pact(&f.leader, &partner, Pact::Alliance)
                {
                    self.st_mut()
                        .relation_mut(m, &partner)
                        .pacts
                        .retain(|p| *p != Pact::Alliance);
                }
            }
        }
    }
    pub(in crate::strategy) fn federations_monthly(&mut self, content: &Content) {
        let ids: Vec<u64> = self.un().federations.iter().map(|f| f.id).collect();
        if ids.is_empty() {
            return;
        }
        for id in ids {
            let Some(f) = self.federation(id).cloned() else {
                continue;
            };
            let day = self.day;
            // Working together brings governments closer, or drives them apart.
            let members: Vec<CountryId> = f.members.keys().cloned().collect();
            let drift = match f.cohesion {
                60.. => 2,
                40..=59 => 1,
                _ => 0,
            };
            for (i, a) in members.iter().enumerate() {
                for b in &members[i + 1..] {
                    if self.st().opinion(a, b) < 85 {
                        self.st_mut().shift_opinion(a, b, drift);
                    }
                    self.reconcile_members_quietly(a, b);
                }
            }
            if f.shares(FederalPower::Foreign, day) {
                self.share_pacts(&f);
            }
            let cohesion = self.cohesion_target(content, &f).0;
            let mut feelings = vec![];
            for m in &members {
                feelings.push((
                    m.clone(),
                    self.member_support_target(content, &f, m),
                    self.discontent_target(content, &f, m).0,
                ));
            }
            // Smaller members keep their place whoever courts them.
            for code in f.small.keys() {
                let minor = &self.st().minors[code];
                if let Some(owner) = minor.sphere.clone().filter(|o| f.members.contains_key(o)) {
                    let gap = 65 - minor.influence.get(&owner).copied().unwrap_or(0);
                    if gap > 0 {
                        self.st_mut()
                            .minors
                            .get_mut(code)
                            .expect("state")
                            .gain(&owner, gap.min(3));
                    }
                }
            }
            let lost: Vec<String> = f
                .small
                .keys()
                .filter(|c| self.holder_of(c).is_some())
                .cloned()
                .collect();
            let x = self.fed_mut(id).expect("union");
            approach(&mut x.cohesion, cohesion, 1);
            for (m, support, discontent) in feelings {
                let m = x.members.get_mut(&m).expect("member");
                approach(&mut m.support, support, 1);
                approach(&mut m.discontent, discontent, 1);
            }
            for s in x.small.values_mut() {
                approach(&mut s.support, 30 + cohesion / 2, 1);
            }
            for code in &lost {
                x.small.remove(code);
            }
            if x.size() < 2 {
                self.dissolve_union(content, id, "Too few members are left.");
                continue;
            }
            if f.merged {
                self.common_treasury(content, id);
            }
            self.review_members(content, id);
        }
        self.federal_accounts(content);
    }
    /// Nothing that a third party arranges can put members at odds in law.
    fn reconcile_members_quietly(&mut self, a: &CountryId, b: &CountryId) {
        if !self.st().has_pact(a, b, Pact::Alliance) || self.st().has_pact(a, b, Pact::Sanctions) {
            self.reconcile_members(a, b);
        }
    }
    /// Net payment from the common budget to a member, in basis points of its output.
    pub fn federal_balance(&self, content: &Content, f: &Federation, id: &CountryId) -> i32 {
        if !f.shares(FederalPower::Budget, self.day) || f.budget == 0 {
            return 0;
        }
        let people = |c: &CountryId| {
            content
                .country(c)
                .map_or(1, |d| (d.population.0 as i64).max(1) / 1000)
                .max(1)
        };
        let pot: i64 = f
            .members
            .keys()
            .map(|m| self.bps(content, m, f.budget))
            .sum();
        // One fifth pays for the common offices and the smaller members; the rest goes
        // back by population.
        let pot = pot * 4 / 5;
        let all: i64 = f.members.keys().map(&people).sum::<i64>().max(1);
        let back = pot / 1000 * people(id) / all * 1000;
        let net = back - self.bps(content, id, f.budget);
        // Nobody's economy can absorb more than this in one year.
        (net * 10_000 / self.gdp(content, id)).clamp(-300, 400) as i32
    }
    pub(in crate::strategy) fn federal_accounts(&mut self, content: &Content) {
        let day = self.day;
        let mut effects: BTreeMap<CountryId, [i32; 5]> = BTreeMap::new();
        for f in &self.un().federations {
            let years = (day.units() - f.founded.units()) / 365;
            for id in f.members.keys() {
                // New offices cost first; open borders and common rules pay later.
                let income = match years {
                    0 | 1 => -12,
                    2 | 3 => 0,
                    y => {
                        let depth = 8 + 6 * f.powers.values().filter(|d| **d <= day).count() as i32;
                        depth * (y as i32 - 3).min(5) / 5 * f.cohesion / 70
                    }
                };
                let defence = f.shares(FederalPower::Defence, day);
                let voice = if f.shares(FederalPower::Foreign, day) {
                    if &f.leader == id { 30 } else { -15 }
                } else {
                    0
                };
                effects.insert(
                    id.clone(),
                    [
                        income,
                        if defence { 4 } else { 0 },
                        if defence { 5 } else { 0 },
                        voice,
                        self.federal_balance(content, f, id),
                    ],
                );
            }
        }
        let ids: Vec<CountryId> = self.countries.keys().cloned().collect();
        for id in ids {
            let [income, combat, procurement, voice, budget] =
                effects.get(&id).copied().unwrap_or_default();
            let n = self.nation_mut(&id);
            n.set_modifier(UNION_SOURCE, EffectKind::Income, income);
            n.set_modifier(UNION_SOURCE, EffectKind::Combat, combat);
            n.set_modifier(UNION_SOURCE, EffectKind::Procurement, procurement);
            n.set_modifier(UNION_SOURCE, EffectKind::InfluenceGain, voice);
            n.set_modifier(UNION_BUDGET_SOURCE, EffectKind::Income, budget);
        }
    }

    // ---- How well it holds ----------------------------------------------------------

    pub fn cohesion_target(&self, content: &Content, f: &Federation) -> (i32, Reasons) {
        let mut parts: Reasons = vec![("States with their own past".into(), 25)];
        let n = (f.members.len() as i32).max(1);
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                parts.push((label.into(), v));
            }
        };
        let ids: Vec<&CountryId> = f.members.keys().collect();
        let support = f.members.values().map(|m| m.support).sum::<i32>() / n;
        let discontent = f.members.values().map(|m| m.discontent).sum::<i32>() / n;
        add("Support of the people", (support - 40) * 2 / 3);
        add("Discontent of the members", -discontent / 3);
        let mut opinions = vec![];
        let mut mixed = false;
        let mut threat = false;
        for (i, a) in ids.iter().enumerate() {
            for b in &ids[i + 1..] {
                opinions.push(self.st().opinion(a, b));
                threat |= self.common_threat(a, b).is_some();
                mixed |= self
                    .governing_regime(content, a)
                    .is_ok_and(|r| r.competitive())
                    != self
                        .governing_regime(content, b)
                        .is_ok_and(|r| r.competitive());
            }
        }
        if !opinions.is_empty() {
            add(
                "Opinion of each other",
                opinions.iter().sum::<i32>() / opinions.len() as i32 / 5,
            );
        }
        if threat {
            add("A common threat", 8);
        }
        if mixed {
            add("Different systems of government", -20);
        }
        let years = (self.day.units() - f.founded.units()) as i32 / 365;
        add("Years together", years.min(12));
        if f.rule.term().is_none() && f.members.len() > 1 {
            add("The seat always leads", -8);
        }
        let total: i32 = parts.iter().map(|p| p.1).sum();
        (total.clamp(0, 100), parts)
    }
    fn member_support_target(&self, content: &Content, f: &Federation, id: &CountryId) -> i32 {
        let ids: Vec<CountryId> = f.members.keys().cloned().collect();
        let terms = f.as_terms();
        let years = f
            .members
            .get(id)
            .map_or(0, |m| (self.day.units() - m.joined.units()) as i32 / 365);
        // Living in a union makes it ordinary, but distant offices are easy to blame.
        let deep = f.powers.values().filter(|d| **d <= self.day).count() as i32;
        let blame = if &f.leader == id { 1 } else { 4 };
        (self.union_support(content, id, &ids, &terms).0 + years.min(10) - blame * deep)
            .clamp(0, 100)
    }
    /// Where the discontent of a member government is heading.
    pub fn discontent_target(
        &self,
        content: &Content,
        f: &Federation,
        id: &CountryId,
    ) -> (i32, Reasons) {
        let mut parts: Reasons = vec![("Sovereignty given up".into(), 18)];
        let Some(m) = f.members.get(id) else {
            return (0, parts);
        };
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                parts.push((label.into(), v));
            }
        };
        let deep = f.powers.values().filter(|d| **d <= self.day).count() as i32;
        add("Common powers", 3 * deep);
        add("Support of its people", (50 - m.support) / 2);
        if m.decreed {
            add("Its people were never asked", 15);
        }
        add(
            "What it pays or receives",
            (-self.federal_balance(content, f, id) / 12).clamp(-12, 15),
        );
        if &f.leader == id {
            add("It leads the union", -15);
        } else {
            add(
                &format!("Opinion of {}", name(content, &f.leader)),
                -self.st().opinion(id, &f.leader) / 6,
            );
            if f.rule.term().is_none() {
                add("It can never lead", 10);
            }
            if self.st().wars_of(id).any(|w| w.attackers.contains(id)) {
                add("A war it did not choose", 12);
            }
        }
        if f.merged && &f.leader != id {
            add("Only a constituent state", 8);
        }
        let years = (self.day.units() - m.joined.units()) as i32 / 365;
        add("Years together", -years.min(12));
        let total: i32 = parts.iter().map(|p| p.1).sum();
        (total.clamp(0, 100), parts)
    }

    // ---- Leaving ------------------------------------------------------------------

    fn review_members(&mut self, content: &Content, id: u64) {
        let Some(f) = self.federation(id).cloned() else {
            return;
        };
        let day = self.day;
        for (m, state) in &f.members {
            if m == &self.player
                || m == &f.leader
                || state.discontent < LEAVES_AT
                || state.leaves.is_some()
                || state.next_demand.is_some_and(|d| d > day)
                || self.st().wars_of(m).next().is_some()
                || self.roll(&format!("secede:{}", m.0), 100) >= 10
            {
                continue;
            }
            self.demand_exit(content, id, m);
        }
    }
    /// A member government asks to go. With a right to leave it simply goes.
    pub(in crate::strategy) fn demand_exit(
        &mut self,
        content: &Content,
        federation: u64,
        member: &CountryId,
    ) {
        let day = self.day.units();
        let Some(f) = self.federation(federation).cloned() else {
            return;
        };
        let me = name(content, member);
        if let Some(m) = self
            .fed_mut(federation)
            .and_then(|f| f.members.get_mut(member))
        {
            m.next_demand = Some(CampaignDay::new(day + 1095));
        }
        if f.exit_right || member == &f.leader {
            self.set_exit(content, federation, member);
            return;
        }
        if f.leader == self.player {
            self.union_matter(
                90,
                UnionMatterKind::Secession {
                    federation,
                    member: member.clone(),
                },
                &format!("{me} wants to leave the {}.", f.title),
            );
            return;
        }
        let open = self
            .governing_regime(content, &f.leader)
            .is_ok_and(|r| r.competitive());
        let hard = self.assertiveness(content, &f.leader) + if open { 0 } else { 30 };
        let consent = self.roll(&format!("consent:{}", member.0), 100) >= hard;
        self.answer_secession(content, federation, member, consent);
    }
    fn set_exit(&mut self, content: &Content, federation: u64, member: &CountryId) {
        let on = CampaignDay::new(self.day.units() + EXIT_DAYS);
        let Some(f) = self.fed_mut(federation) else {
            return;
        };
        let title = f.title.clone();
        if let Some(m) = f.members.get_mut(member) {
            m.leaves = Some(on);
        }
        let text = format!(
            "{} will leave the {title} on {}.",
            name(content, member),
            spelled(on)
        );
        self.world_news(&[member], &text);
        self.record_statehood(&[&member.0], &text);
    }
    /// Would a refused member go anyway? Percent.
    pub fn breakaway_chance(&self, content: &Content, f: &Federation, member: &CountryId) -> i32 {
        let Some(m) = f.members.get(member) else {
            return 0;
        };
        let force = |c: &CountryId| self.nation(c).total_force().max(1);
        let own = force(member) + m.forces.iter().sum::<i32>();
        let ratio = (own * 100 / force(&f.leader)).min(150);
        (m.discontent - 60 + self.assertiveness(content, member) / 3 + ratio / 5 - f.cohesion / 4)
            .clamp(5, 95)
    }
    pub(in crate::strategy) fn secession_choices(
        &self,
        content: &Content,
        federation: u64,
        member: &CountryId,
    ) -> Vec<(UnionChoice, String)> {
        use UnionChoice as C;
        let Some(f) = self.federation(federation) else {
            return vec![];
        };
        let them = name(content, member);
        vec![
            (
                C::LetGo,
                format!(
                    "{them} leaves in {EXIT_DAYS} days. It takes its share of the army home and stays a friend."
                ),
            ),
            (
                C::Concede,
                format!(
                    "20 influence and {}. Discontent in {them} −25, and three years of quiet.",
                    crate::strategy::views::money_text(self.bps(content, &f.leader, 20))
                ),
            ),
            (
                C::Refuse,
                format!(
                    "{}% chance that {them} breaks away. That means war. +6 infamy, −8 cohesion.",
                    self.breakaway_chance(content, f, member)
                ),
            ),
        ]
    }
    pub(in crate::strategy) fn concede_to_member(
        &mut self,
        content: &Content,
        federation: u64,
        member: &CountryId,
    ) {
        let Some(f) = self.federation(federation) else {
            return;
        };
        let leader = f.leader.clone();
        let cost = self.bps(content, &leader, 20);
        self.nation_mut(&leader).influence = (self.nation(&leader).influence - 2000).max(0);
        let paid = self.strategy_spend(
            &leader,
            Account::External,
            cost,
            "Payments to a member state",
            false,
        );
        self.strategy_receive(member, paid, "Payments from the union");
        if let Some(m) = self
            .fed_mut(federation)
            .and_then(|f| f.members.get_mut(member))
        {
            m.discontent = (m.discontent - 25).max(0);
        }
        let text = format!(
            "{} gives {} more money and more say.",
            name(content, &leader),
            name(content, member)
        );
        self.world_news(&[&leader, member], &text);
    }
    pub(in crate::strategy) fn answer_secession(
        &mut self,
        content: &Content,
        federation: u64,
        member: &CountryId,
        consent: bool,
    ) {
        let Some(f) = self.federation(federation).cloned() else {
            return;
        };
        if !f.members.contains_key(member) {
            return;
        }
        if consent {
            self.set_exit(content, federation, member);
            return;
        }
        let them = name(content, member);
        self.add_infamy(&f.leader, 6, &format!("Refused to let {them} go"));
        let chance = self.breakaway_chance(content, &f, member);
        let goes =
            member == &self.player || self.roll(&format!("break:{}", member.0), 100) < chance;
        if let Some(x) = self.fed_mut(federation) {
            x.cohesion = (x.cohesion - 8).max(0);
        }
        if !goes {
            let text = format!("{them} stays in the {} under protest.", f.title);
            self.world_news(&[&f.leader, member], &text);
            return;
        }
        let text = format!(
            "{them} declares that it no longer belongs to the {}.",
            f.title
        );
        self.world_news(&[&f.leader, member], &text);
        self.record_statehood(&[&member.0, &f.leader.0], &text);
        self.leave_union(content, federation, member, false);
        let day = self.day;
        self.un_mut().breakaways.push(Breakaway {
            member: member.clone(),
            federation,
            day,
            leader: f.leader.clone(),
        });
        self.start_war(content, &f.leader, member, WarGoal::Humiliate);
    }
    /// A won war brings the member back; anything else confirms its freedom.
    fn settle_breakaways(&mut self, content: &Content) {
        let list = self.un().breakaways.clone();
        for b in list {
            if self.st().at_war(&b.leader, &b.member) {
                continue;
            }
            self.un_mut()
                .breakaways
                .retain(|x| x.member != b.member || x.day != b.day);
            let won = self.st().concluded.iter().rev().any(|c| {
                c.started >= b.day
                    && c.winner.as_ref() == Some(&b.leader)
                    && (c.attacker == b.member || c.defender == b.member)
            });
            if won
                && self.federation(b.federation).is_some()
                && self.federation_of(&b.member).is_none()
            {
                self.admit_power(content, b.federation, &b.member, 30, true);
                if let Some(m) = self
                    .fed_mut(b.federation)
                    .and_then(|f| f.members.get_mut(&b.member))
                {
                    m.discontent = 60;
                    m.next_demand = Some(CampaignDay::new(b.day.units() + RETRY_DAYS));
                }
            }
        }
    }
    pub(in crate::strategy) fn leave_union(
        &mut self,
        content: &Content,
        federation: u64,
        member: &CountryId,
        friendly: bool,
    ) {
        let Some(f) = self.federation(federation).cloned() else {
            return;
        };
        let Some(m) = f.members.get(member) else {
            return;
        };
        if f.merged {
            // Everybody takes home what they brought, as far as it still exists.
            if member == &f.leader {
                for (other, o) in f.members.iter().filter(|(c, _)| *c != member) {
                    self.return_forces(member, other, o.forces);
                }
            } else {
                self.return_forces(&f.leader, member, m.forces);
            }
        }
        let x = self.fed_mut(federation).expect("union");
        x.members.remove(member);
        x.vote = None;
        x.cohesion = (x.cohesion - 10).max(0);
        let left: Vec<CountryId> = x.members.keys().cloned().collect();
        let heir = left
            .iter()
            .max_by_key(|c| (self.gdp(content, c), std::cmp::Reverse((*c).clone())))
            .cloned();
        let text = format!("{} leaves the {}.", name(content, member), f.title);
        let mut involved: Vec<&CountryId> = f.members.keys().collect();
        involved.sort();
        self.world_news(&involved, &text);
        self.record_statehood(&[&member.0], &text);
        match heir {
            None => {
                self.un_mut().federations.retain(|x| x.id != federation);
            }
            Some(_) if f.size() - 1 < 2 => {
                self.dissolve_union(content, federation, "Too few members are left.");
            }
            Some(heir) => {
                if &f.seat == member {
                    self.fed_mut(federation).expect("union").seat = heir.clone();
                }
                if &f.leader == member {
                    let next = if f.rule.term().is_none() {
                        self.federation(federation).expect("union").seat.clone()
                    } else {
                        heir
                    };
                    // Forces were already returned above; the rest pool again.
                    self.fed_mut(federation).expect("union").merged = false;
                    self.install_leader(content, federation, &next, BTreeMap::new());
                    if f.merged {
                        self.fed_mut(federation).expect("union").merged = true;
                        self.pool_forces(federation);
                    }
                }
            }
        }
        for other in f.members.keys().filter(|c| *c != member) {
            self.st_mut()
                .shift_opinion(member, other, if friendly { -10 } else { -30 });
            if !friendly {
                self.shift_trust(other, member, -15);
            }
        }
        self.federal_accounts(content);
    }
    pub(in crate::strategy) fn dissolve_union(
        &mut self,
        content: &Content,
        federation: u64,
        why: &str,
    ) {
        let Some(f) = self.federation(federation).cloned() else {
            return;
        };
        if f.merged {
            for (other, o) in f.members.iter().filter(|(c, _)| **c != f.leader) {
                self.return_forces(&f.leader, other, o.forces);
            }
        }
        self.un_mut().federations.retain(|x| x.id != federation);
        let until = CampaignDay::new(self.day.units() + RETRY_DAYS);
        for id in f.members.keys() {
            self.un_mut().rest.insert(id.clone(), until);
        }
        let involved: Vec<&CountryId> = f.members.keys().collect();
        let text = format!("The {} is dissolved. {why}", f.title);
        self.world_news(&involved, &text);
        let about: Vec<&str> = f.members.keys().map(|i| i.0.as_str()).collect();
        self.record_statehood(&about, &text);
        self.federal_accounts(content);
    }

    // ---- One army, one treasury --------------------------------------------------------

    pub(in crate::strategy) fn complete_merger(&mut self, content: &Content, id: u64) {
        let Some(f) = self.fed_mut(id) else {
            return;
        };
        f.merges = None;
        f.merged = true;
        let f = f.clone();
        self.pool_forces(id);
        let involved: Vec<&CountryId> = f.members.keys().collect();
        let text = format!(
            "The {} is one country now, with one army and one treasury.",
            f.title
        );
        self.world_news(&involved, &text);
        let about: Vec<&str> = f.members.keys().map(|i| i.0.as_str()).collect();
        self.record_statehood(&about, &text);
        self.federal_accounts(content);
    }
    /// Forces that members still hold themselves join the common army.
    fn pool_forces(&mut self, id: u64) {
        let Some(f) = self.federation(id).cloned() else {
            return;
        };
        for m in f.members.keys() {
            let n = self.nation(m);
            let own = [n.army, n.navy, n.air];
            if m != &f.leader {
                self.move_forces(m, &f.leader);
            }
            if let Some(x) = self.fed_mut(id).and_then(|f| f.members.get_mut(m))
                && x.forces == [0; 3]
            {
                x.forces = own;
            }
        }
    }
    fn move_forces(&mut self, from: &CountryId, to: &CountryId) {
        let n = self.nation(from);
        self.return_forces(from, to, [n.army, n.navy, n.air]);
        let left = self.nation(from).baseline_force;
        self.nation_mut(from).baseline_force = 0;
        let n = self.nation_mut(to);
        n.baseline_force = (n.baseline_force + left).min(1500);
        self.nation_mut(from).recruits.clear();
    }
    /// Hand over up to this strength; upkeep already in the budget goes along.
    fn return_forces(&mut self, from: &CountryId, to: &CountryId, amounts: [i32; 3]) {
        for (branch, amount) in [Branch::Army, Branch::Navy, Branch::Air]
            .into_iter()
            .zip(amounts)
        {
            let space = 999 - self.nation(to).force(branch);
            let moved = amount
                .min(self.nation(from).force(branch))
                .min(space)
                .max(0);
            *self.nation_mut(from).force_mut(branch) -= moved;
            *self.nation_mut(to).force_mut(branch) += moved;
            let base = moved.min(self.nation(from).baseline_force);
            self.nation_mut(from).baseline_force -= base;
            let n = self.nation_mut(to);
            n.baseline_force = (n.baseline_force + base).min(1500);
        }
    }
    /// Surplus cash of the constituent states goes to the common government, which in
    /// turn pays their bills and debts when they cannot.
    fn common_treasury(&mut self, content: &Content, id: u64) {
        let Some(f) = self.federation(id).cloned() else {
            return;
        };
        for m in f.members.keys().filter(|m| **m != f.leader) {
            let cash = self.countries[m].available_cash().0;
            let (low, high) = (self.bps(content, m, 60), self.bps(content, m, 200));
            if cash > high {
                let paid = self.strategy_spend(
                    m,
                    Account::External,
                    (cash - high) / 4,
                    "Paid to the common treasury",
                    false,
                );
                self.strategy_receive(&f.leader, paid, "Received from the constituent states");
            } else if cash < low {
                let spare = (self.countries[&f.leader].available_cash().0
                    - self.bps(content, &f.leader, 60))
                .max(0);
                let paid = self.strategy_spend(
                    &f.leader,
                    Account::External,
                    (low - cash).min(spare),
                    "Bills and debts of the constituent states",
                    false,
                );
                self.strategy_receive(m, paid, "Received from the common treasury");
            }
        }
    }
    /// The ranking counts one country once: the leading government stands for all.
    pub(in crate::strategy) fn fold_merged(&self, scores: &mut [PowerScore]) {
        for f in self.federations().iter().filter(|f| f.merged) {
            let (mut economy, mut reach) = (0, 0);
            for s in scores
                .iter_mut()
                .filter(|s| s.country != f.leader && f.members.contains_key(&s.country))
            {
                economy += std::mem::take(&mut s.economy);
                reach += std::mem::take(&mut s.reach);
            }
            if let Some(s) = scores.iter_mut().find(|s| s.country == f.leader) {
                s.economy += economy;
                s.reach += reach;
            }
        }
    }
    /// A member of a full merger that does not lead it: a constituent state.
    pub fn constituent_state(&self, id: &CountryId) -> bool {
        self.federation_of(id)
            .is_some_and(|f| f.merged && &f.leader != id)
    }
}
impl FederalMember {
    fn new(day: CampaignDay, support: i32, decreed: bool) -> Self {
        Self {
            joined: day,
            support,
            discontent: if decreed { 40 } else { 25 },
            campaign: 0,
            decreed,
            leaves: None,
            next_demand: None,
            forces: [0; 3],
        }
    }
}
impl Federation {
    pub fn as_terms(&self) -> UnionTerms {
        UnionTerms {
            title: self.title.clone(),
            form: self.form,
            seat: self.seat.clone(),
            share: self.share,
            rule: self.rule,
            powers: self.powers.keys().copied().collect(),
            budget: self.budget,
            shared_debt: self.shared_debt,
            exit_right: self.exit_right,
        }
    }
    /// What a union does decides what it is.
    fn outgrow(&mut self) {
        if self.form == UnionForm::Merger {
            return;
        }
        let has = |p: &FederalPower| self.powers.contains_key(p);
        self.form = if UnionForm::Federation.powers().iter().all(has) {
            UnionForm::Federation
        } else if has(&FederalPower::Defence) {
            UnionForm::Confederation
        } else {
            UnionForm::Political
        };
    }
}
