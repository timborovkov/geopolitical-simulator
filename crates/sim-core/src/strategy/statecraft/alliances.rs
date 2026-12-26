//! What an alliance is made of: terms, strength, strain, bases, exercises, shared
//! costs, calls to arms and a decent way out.
//!
//! `Pact::Alliance` stays the fact that two powers are allied. A bond holds the rest
//! and appears and disappears with the pact. All numbers are AUTHORED GAME VALUES.
use super::super::views::{bps, name};
use super::*;

/// Days between announcing that an alliance ends and its end.
pub const NOTICE_DAYS: u32 = 180;
/// Days before the same allies can exercise together again.
pub const JOINT_EXERCISE_DAYS: u32 = 240;
/// Days between two requests to share the costs.
pub const BURDEN_DAYS: u32 = 360;
/// Strength that foreign bases add to what can be brought to bear far away.
pub const BASE_REACH: i32 = 10;
/// Reach at which an army can fight on another continent.
const EXPEDITION: i32 = 45;
/// Powers on one side of a war before crisis backers stay at home.
const COALITION: usize = 3;
const TOO_FAR: &str = "Too far away to send an army";

/// Who promised what.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum AllianceTerms {
    /// Each comes when the other is attacked.
    #[default]
    Defence,
    /// Each also comes when the other attacks.
    Full,
    /// Only `by` has promised to come.
    Guarantee { by: CountryId },
}
impl AllianceTerms {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Defence => "Defence only",
            Self::Full => "Defence and offence",
            Self::Guarantee { .. } => "One-way guarantee",
        }
    }
    /// Whether these terms bind `ally` to fight for its partner.
    pub fn binds(&self, ally: &CountryId, defending: bool) -> bool {
        match self {
            Self::Defence => defending,
            Self::Full => true,
            Self::Guarantee { by } => defending && by == ally,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BondNote {
    pub day: CampaignDay,
    pub text: String,
    pub strain: i32,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Notice {
    pub by: CountryId,
    pub ends: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AllianceBond {
    /// `a` sorts before `b`.
    pub a: CountryId,
    pub b: CountryId,
    pub since: CampaignDay,
    pub terms: AllianceTerms,
    /// Remembered disappointments, 0 through 100.
    pub strain: i32,
    /// Newest last.
    pub notes: Vec<BondNote>,
    /// Allies whose forces may be stationed on the other's soil.
    pub bases: Vec<CountryId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exercised: Option<CampaignDay>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billed: Option<CampaignDay>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notice: Option<Notice>,
}
impl AllianceBond {
    fn new(a: &CountryId, b: &CountryId, day: CampaignDay) -> Self {
        let (a, b) = if a < b { (a, b) } else { (b, a) };
        Self {
            a: a.clone(),
            b: b.clone(),
            since: day,
            terms: AllianceTerms::Defence,
            strain: 0,
            notes: vec![],
            bases: vec![],
            exercised: None,
            billed: None,
            notice: None,
        }
    }
    pub fn joins(&self, id: &CountryId) -> bool {
        &self.a == id || &self.b == id
    }
    pub fn other(&self, id: &CountryId) -> &CountryId {
        if &self.a == id { &self.b } else { &self.a }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AllianceMove {
    /// A new alliance on these terms, or new terms for the one in force.
    Propose {
        terms: AllianceTerms,
    },
    GiveNotice,
    WithdrawNotice,
    RequestBases,
    /// Bring your own forces home, or send theirs home.
    CloseBases,
    Exercise,
    ShareCosts,
    /// Ask an ally that stayed at home to come after all.
    CallToWar {
        war: u64,
    },
}
/// What an ally asks of the player; answered like any other offer.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AllyRequest {
    Terms(AllianceTerms),
    Bases,
    Costs,
}
simple_enum!(CallAnswer {
    Comes => "Would come",
    Asked => "You will be asked",
    Aid => "Money and arms only",
    StandsAside => "Would stand aside",
});
/// One government's answer to a call to arms, with its reasons.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AllyCall {
    pub ally: CountryId,
    pub answer: CallAnswer,
    /// It has an alliance whose terms cover this war.
    pub promised: bool,
    pub reasons: Acceptance,
}

/// Forces stationed abroad in January 2000 that shaped alliances for decades.
const OPENING_BASES: [(&str, &str); 3] = [("USA", "DEU"), ("USA", "GBR"), ("USA", "JPN")];
pub(super) fn opening_bonds(content: &Content) -> Vec<AllianceBond> {
    let (Some(rules), Ok(day)) = (&content.strategy, content.start_day()) else {
        return vec![];
    };
    let mut bonds: Vec<AllianceBond> = rules
        .relations
        .iter()
        .filter(|r| r.pacts.contains(&Pact::Alliance))
        .map(|r| {
            let mut bond = AllianceBond::new(&r.a, &r.b, day);
            for (guest, host) in OPENING_BASES {
                let guest = CountryId(guest.into());
                if bond.joins(&guest) && bond.other(&guest).0 == host {
                    bond.bases.push(guest);
                }
            }
            // The treaty of 1960 binds one side to fight for the other.
            if bond.a.0 == "JPN" && bond.b.0 == "USA" {
                bond.terms = AllianceTerms::Guarantee { by: bond.b.clone() };
            }
            bond
        })
        .collect();
    bonds.sort_by(|x, y| (&x.a, &x.b).cmp(&(&y.a, &y.b)));
    bonds
}
impl StatecraftState {
    pub fn bond(&self, x: &CountryId, y: &CountryId) -> Option<&AllianceBond> {
        self.alliances
            .iter()
            .find(|b| b.joins(x) && b.other(x) == y)
    }
    fn bond_mut(&mut self, x: &CountryId, y: &CountryId) -> Option<&mut AllianceBond> {
        self.alliances
            .iter_mut()
            .find(|b| b.joins(x) && b.other(x) == y)
    }
    /// Allies on whose soil a power may station forces.
    pub fn bases_of<'a>(&'a self, id: &'a CountryId) -> impl Iterator<Item = &'a CountryId> {
        self.alliances
            .iter()
            .filter(move |b| b.bases.contains(id))
            .map(move |b| b.other(id))
    }
}

impl World {
    /// Bonds follow the pacts, however those were signed, broken or dictated away.
    pub(super) fn reconcile_alliances(&mut self) {
        let day = self.day;
        let state = self.st_mut();
        let pairs: Vec<(CountryId, CountryId)> = state
            .relations
            .iter()
            .filter(|r| r.pacts.contains(&Pact::Alliance))
            .map(|r| (r.a.clone(), r.b.clone()))
            .collect();
        let bonds = &mut state.statecraft.alliances;
        // Both lists are sorted by pair, so the common case costs one comparison.
        if bonds.len() == pairs.len()
            && bonds
                .iter()
                .zip(&pairs)
                .all(|(b, p)| b.a == p.0 && b.b == p.1)
        {
            return;
        }
        bonds.retain(|b| pairs.iter().any(|p| b.a == p.0 && b.b == p.1));
        for (a, b) in &pairs {
            if !bonds.iter().any(|x| &x.a == a && &x.b == b) {
                bonds.push(AllianceBond::new(a, b, day));
            }
        }
        bonds.sort_by(|x, y| (&x.a, &x.b).cmp(&(&y.a, &y.b)));
    }
    /// The terms in force; an alliance without a bond yet is a plain defence pact.
    fn terms_between(&self, x: &CountryId, y: &CountryId) -> Option<AllianceTerms> {
        self.st().has_pact(x, y, Pact::Alliance).then(|| {
            self.sc()
                .bond(x, y)
                .map_or(AllianceTerms::Defence, |b| b.terms.clone())
        })
    }
    /// Whether `ally` is bound by treaty to defend `friend`.
    pub(in crate::strategy) fn promised_defence(
        &self,
        ally: &CountryId,
        friend: &CountryId,
    ) -> bool {
        self.terms_between(ally, friend)
            .is_some_and(|t| t.binds(ally, true))
            || self.vouches_for(ally, friend)
    }
    pub(super) fn strain(&mut self, x: &CountryId, y: &CountryId, text: &str, by: i32) {
        let day = self.day;
        if let Some(b) = self.sc_mut().bond_mut(x, y) {
            let before = b.strain;
            nudge(&mut b.strain, by, 0, 100);
            if b.strain != before {
                b.notes.push(BondNote {
                    day,
                    text: text.into(),
                    strain: b.strain - before,
                });
                if b.notes.len() > 8 {
                    b.notes.remove(0);
                }
            }
        }
    }
    /// Strength a power can bring to another continent, allied bases included.
    pub fn reach(&self, id: &CountryId) -> i32 {
        let bases = self.sc().bases_of(id).count() as i32;
        Self::projection(self.nation(id)) + BASE_REACH * bases.min(3)
    }
    /// Readiness that allied bases keep up in peacetime.
    pub(in crate::strategy) fn base_readiness(&self, id: &CountryId) -> i32 {
        2 * (self.sc().bases_of(id).count() as i32).min(3)
    }
    /// Alliances that give each country bases abroad, and that bring foreign soldiers to it.
    pub(super) fn soldiers_abroad(&self) -> BTreeMap<CountryId, (i32, i32)> {
        let mut count: BTreeMap<CountryId, (i32, i32)> = BTreeMap::new();
        for b in self.sc().alliances.iter().filter(|b| !b.bases.is_empty()) {
            for (i, guest) in b.bases.iter().enumerate() {
                if !b.bases[..i].contains(guest) {
                    count.entry(guest.clone()).or_default().0 += 1;
                }
            }
            for (i, side) in [&b.a, &b.b].into_iter().enumerate() {
                if (i == 0 || b.a != b.b) && b.bases.iter().any(|g| g != side) {
                    count.entry(side.clone()).or_default().1 += 1;
                }
            }
        }
        count
    }
    pub(super) fn alliance_effects(
        &self,
        id: &CountryId,
        (abroad, hosted): (i32, i32),
        wanted: &mut Vec<(&'static str, EffectKind, i32)>,
    ) {
        let abroad = abroad.min(3);
        wanted.push(("Bases abroad", EffectKind::Combat, abroad));
        wanted.push(("Bases abroad", EffectKind::InfluenceGain, 2 * abroad));
        wanted.push((
            "Allied soldiers stationed here",
            EffectKind::PublicMood,
            -hosted.min(3),
        ));
        let settled = self.sc().settlements_by(id) as i32;
        wanted.push((
            "Disputes you settled",
            EffectKind::InfluenceGain,
            4 * settled.min(3),
        ));
    }
    /// How hard a government works for its own defence, in percent of what it opened with.
    fn effort(&self, id: &CountryId) -> i32 {
        let n = self.nation(id);
        n.total_force() * 100 / n.baseline_force.max(1)
    }
    /// Powers both governments fear.
    fn shared_threats(&self, x: &CountryId, y: &CountryId) -> Vec<CountryId> {
        let state = self.st();
        state
            .nations
            .keys()
            .filter(|c| *c != x && *c != y)
            .filter(|c| state.opinion(x, c) <= -25 && state.opinion(y, c) <= -25)
            .cloned()
            .collect()
    }
    /// What holds an alliance together and what pulls it apart.
    pub fn alliance_parts(
        &self,
        content: &Content,
        x: &CountryId,
        y: &CountryId,
    ) -> Vec<(String, i32)> {
        let state = self.st();
        let fallback = AllianceBond::new(x, y, self.day);
        let bond = self.sc().bond(x, y).unwrap_or(&fallback);
        let mut parts: Vec<(String, i32)> = vec![];
        let mut add = |label: String, v: i32| {
            if v != 0 {
                parts.push((label, v));
            }
        };
        add(
            "The promise itself".into(),
            match bond.terms {
                AllianceTerms::Defence => 20,
                AllianceTerms::Full => 26,
                AllianceTerms::Guarantee { .. } => 14,
            },
        );
        add(
            "How the governments get along".into(),
            state.opinion(x, y) / 5,
        );
        add("Trust".into(), (self.trust(x, y) + self.trust(y, x)) / 10);
        add("Close partners by interest".into(), self.partnership(x, y));
        let threats = self.shared_threats(x, y);
        if !threats.is_empty() {
            let named: Vec<String> = threats.iter().take(2).map(|c| name(content, c)).collect();
            add(
                format!("Both worry about {}", and_list(&named)),
                (6 * threats.len() as i32).min(14),
            );
        } else {
            add("No common threat".into(), -14);
        }
        let shared = self
            .sc()
            .flashpoints
            .iter()
            .filter(|f| !f.is_settled() && f.heat >= 40)
            .filter(|f| {
                let d = f.id.info();
                matches!((d.stake(x), d.stake(y)), (Some(a), Some(b))
                    if a.side.is_some() && a.side == b.side)
            })
            .count() as i32;
        add("Same side in open disputes".into(), (3 * shared).min(9));
        add(
            "Interests that clash".into(),
            -(self
                .opposed_over(x, y)
                .iter()
                .map(|o| o.2.min(o.3) * 3)
                .sum::<i32>())
            .min(12),
        );
        if self.is_competitive(content, x) != self.is_competitive(content, y) {
            add("Different political systems".into(), -8);
        }
        let years = (self.day.units() - bond.since.units()) / 365;
        add("Years of habit".into(), (years as i32).min(8));
        add(
            "Forces stationed together".into(),
            5 * bond.bases.len() as i32,
        );
        if bond
            .exercised
            .is_some_and(|d| self.day.units() - d.units() <= 540)
        {
            add("Recent joint exercises".into(), 5);
        }
        let gap = (self.effort(x) - self.effort(y)).abs();
        add(
            "One side carries more of the load".into(),
            -((gap - 15).max(0) / 5).min(8),
        );
        if bond.notice.is_some() {
            add("Notice has been given".into(), -25);
        }
        add("Old disappointments".into(), -bond.strain * 2 / 3);
        parts
    }
    /// 0 a dead letter through 100 unshakeable.
    pub fn alliance_strength(&self, content: &Content, x: &CountryId, y: &CountryId) -> i32 {
        self.alliance_parts(content, x, y)
            .iter()
            .map(|p| p.1)
            .sum::<i32>()
            .clamp(0, 100)
    }

    // ---- Calls to arms -------------------------------------------------------

    /// How an allied cabinet weighs a war; at zero or above it marches.
    fn march_reasons(
        &self,
        content: &Content,
        id: &CountryId,
        friend: &CountryId,
        foe: &CountryId,
        defending: bool,
    ) -> Acceptance {
        let state = self.st();
        let (fn_, en) = (name(content, friend), name(content, foe));
        let (warm, other) = (state.opinion(id, friend), state.opinion(id, foe));
        let mut a = Acceptance::default();
        if defending {
            a.add(format!("Their promise to {fn_}"), 10);
        } else {
            a.add("A war they did not choose", -8);
            let case = self.war_case(content, friend, foe, WarGoal::Humiliate);
            a.add("The grounds for this war", case.allies);
            a.add(
                "Their own quarrel with the target",
                self.quarrel(content, id, foe).min(24) / 2,
            );
        }
        a.add(
            format!("Regard for {fn_}"),
            if warm >= 20 {
                (warm - 20) / 2
            } else {
                warm - 20
            },
        );
        a.add(format!("Friendship with {en}"), -other.max(0));
        a.add(format!("Hostility to {en}"), (-other).max(0) / 8);
        if let Some(b) = self.sc().bond(id, friend) {
            a.add("Old disappointments", -b.strain / 4);
            if b.notice.is_some() {
                a.add("The alliance is ending", -12);
            }
        }
        a.add("War weariness", -self.nation(id).exhaustion / 3);
        a.add(
            "Already at war elsewhere",
            -14 * state.wars_of(id).count() as i32,
        );
        if self.is_nuclear(content, foe) && !self.is_nuclear(content, id) {
            a.add(format!("{en} has nuclear weapons"), -5);
        }
        a
    }
    /// Close enough, or with enough ships and bases, to take part.
    pub(in crate::strategy) fn can_reach(
        &self,
        content: &Content,
        id: &CountryId,
        x: &CountryId,
        y: &CountryId,
    ) -> bool {
        let rules = content.strategy.as_ref().expect("strategy rules");
        self.reach(id) >= EXPEDITION
            || rules.adjacent(id, x)
            || rules.adjacent(id, y)
            || rules.neighbourhood(id, x)
    }
    /// Every government with a reason to stand by `leader` against `foe`, what it would
    /// do and why. Governments bound by an organisation, a coalition or tutelage are included.
    pub fn allied_answers(
        &self,
        content: &Content,
        leader: &CountryId,
        foe: &CountryId,
        defending: bool,
    ) -> Vec<AllyCall> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        let mut list: Vec<AllyCall> = vec![];
        for id in state.nations.keys() {
            if id == leader || id == foe || state.at_war(id, leader) {
                continue;
            }
            let promised = self
                .terms_between(id, leader)
                .is_some_and(|t| t.binds(id, defending))
                || defending && self.vouches_for(id, leader);
            let tied = state.nations[id].overlord.as_ref() == Some(leader)
                || defending && state.nations[leader].overlord.as_ref() == Some(id);
            let bound = tied && id != &self.player
                || tied && defending
                || defending && id != &self.player && self.statecraft_bound(id, foe, leader);
            if !promised && !bound {
                continue;
            }
            let mut reasons = self.march_reasons(content, id, leader, foe, defending);
            let foe_name = name(content, foe);
            let torn = state.has_pact(id, foe, Pact::Alliance)
                || state.nations[id].overlord.as_ref() == Some(foe)
                || state.nations[foe].overlord.as_ref() == Some(id);
            let willing = reasons.accepted();
            let near = self.can_reach(content, id, leader, foe);
            let answer = if torn {
                reasons.add(format!("Bound to {foe_name} as well"), -100);
                CallAnswer::StandsAside
            } else if id == &self.player {
                CallAnswer::Asked
            } else if !defending && tied && state.opinion(id, leader) <= -40 {
                // A client held down by force is no use in a war of choice.
                reasons.add("Serves only under duress", -100);
                CallAnswer::StandsAside
            } else if tied || bound && near {
                reasons.add("Bound to fight", 100);
                CallAnswer::Comes
            } else if willing && near {
                CallAnswer::Comes
            } else {
                let score = reasons.score();
                if !near {
                    reasons.add(TOO_FAR, -100);
                }
                if score >= if near { -15 } else { 0 } {
                    CallAnswer::Aid
                } else {
                    CallAnswer::StandsAside
                }
            };
            list.push(AllyCall {
                ally: id.clone(),
                answer,
                promised,
                reasons,
            });
        }
        // Nobody stands in a line beside a government it cannot abide: the closer
        // friend comes, the other stays at home.
        list.sort_by_key(|c| {
            (
                std::cmp::Reverse(state.opinion(&c.ally, leader)),
                c.ally.clone(),
            )
        });
        let mut line: Vec<CountryId> = vec![];
        for c in &mut list {
            match c.answer {
                CallAnswer::Asked => line.push(c.ally.clone()),
                CallAnswer::Comes => {
                    if let Some(other) = line.iter().find(|o| self.estranged(&c.ally, o)) {
                        c.reasons.add(
                            format!("Will not fight beside {}", name(content, other)),
                            -100,
                        );
                        c.answer = CallAnswer::StandsAside;
                    } else if !defending && line.len() >= 2 {
                        c.reasons.add("Others are already going", -100);
                        c.answer = CallAnswer::Aid;
                    } else {
                        line.push(c.ally.clone());
                    }
                }
                _ => {}
            }
        }
        list.sort_by_key(|c| (c.answer, c.ally.clone()));
        list
    }
    /// Promises kept in part or not at all when a war begins.
    pub(in crate::strategy) fn settle_calls(
        &mut self,
        content: &Content,
        leader: &CountryId,
        foe: &CountryId,
        calls: &[AllyCall],
        defending: bool,
    ) {
        for c in calls.iter().filter(|c| c.promised) {
            let (me, them) = (name(content, &c.ally), name(content, leader));
            match c.answer {
                CallAnswer::Comes | CallAnswer::Asked => {}
                CallAnswer::Aid => {
                    let far = c.reasons.reasons.iter().any(|r| r.0 == TOO_FAR);
                    self.send_war_aid(content, &c.ally, leader, if far { 3 } else { 10 });
                }
                CallAnswer::StandsAside if self.st().has_pact(&c.ally, foe, Pact::Alliance) => {
                    self.strain(
                        &c.ally,
                        leader,
                        &format!("{me} was allied to both sides"),
                        10,
                    );
                }
                CallAnswer::StandsAside if defending => {
                    self.strain(&c.ally, leader, &format!("{me} stood aside"), 25);
                    self.shift_trust(leader, &c.ally, -15);
                    self.incident(&c.ally, leader, "Stood aside when called", -12);
                    self.nation_mut(&c.ally).gain_prestige(-4);
                    let text = format!("{me} does not answer the call from {them}.");
                    self.world_news(&[&c.ally, leader], &text);
                }
                CallAnswer::StandsAside => {
                    self.strain(
                        &c.ally,
                        leader,
                        &format!("{me} would not join an attack"),
                        6,
                    );
                }
            }
        }
    }
    /// Whether this call asks the player to help an attacker.
    pub(in crate::strategy) fn called_to_attack(&self, caller: &CountryId, war: u64) -> bool {
        self.st().war(war).and_then(|w| w.side(caller)) == Some(true)
    }
    pub(in crate::strategy) fn call_player(
        &mut self,
        content: &Content,
        war: u64,
        leader: &CountryId,
        foe: &CountryId,
        attacking: bool,
    ) {
        let expires = CampaignDay::new(self.day.units() + 30);
        let state = self.st_mut();
        let id = state.allocate();
        state.proposals.push(Proposal {
            id,
            from: leader.clone(),
            kind: ProposalKind::CallToArms { war },
            expires,
        });
        let (them, enemy) = (name(content, leader), name(content, foe));
        let text = if attacking {
            format!("{them} asks you to join its attack on {enemy}. Answer within 30 days.")
        } else {
            format!("{them} calls on your alliance: {enemy} has attacked. Answer within 30 days.")
        };
        let player = self.player.clone();
        self.event(&player, true, text);
    }
    /// The player will not follow an ally into a war of its own choosing.
    pub(in crate::strategy) fn refuse_to_attack(&mut self, content: &Content, caller: &CountryId) {
        let me = self.player.clone();
        let them = name(content, caller);
        self.strain(&me, caller, "Refused to join an attack", 20);
        self.shift_trust(caller, &me, -15);
        self.incident(&me, caller, "Refused to join an attack", -8);
        self.nation_mut(&me).gain_prestige(-4);
        self.event(
            &me,
            false,
            format!("{them} attacks without you. The alliance survives, with a crack in it."),
        );
    }
    /// A government that took sides in a crisis fights, or pays when it cannot get there.
    pub(super) fn backer_acts(
        &mut self,
        content: &Content,
        war: u64,
        backer: &CountryId,
        leader: &CountryId,
        foe: &CountryId,
        attacking: bool,
    ) {
        let joined = self.st().war(war).is_some_and(|w| w.side(backer).is_some());
        if joined {
            return;
        }
        // Three powers on a side are a coalition; whoever is left sends help instead.
        let full = backer != &self.player
            && self.st().war(war).is_some_and(|w| {
                let side = if attacking {
                    &w.attackers
                } else {
                    &w.defenders
                };
                side.len() >= COALITION
            });
        if !full && self.can_reach(content, backer, leader, foe) {
            self.join_war(content, war, backer, attacking);
        } else {
            self.send_war_aid(content, backer, leader, 0);
        }
    }
    /// Money and arms instead of soldiers.
    fn send_war_aid(&mut self, content: &Content, ally: &CountryId, leader: &CountryId, blow: i32) {
        let amount = self.aid_amount(content, ally, leader);
        let paid =
            self.strategy_spend(ally, Account::External, amount, "War aid to an ally", false);
        self.strategy_receive(leader, paid, "War aid from an ally");
        let n = self.nation_mut(leader);
        n.readiness = (n.readiness + 4).min(100);
        let (me, them) = (name(content, ally), name(content, leader));
        self.strain(ally, leader, &format!("{me} sent aid, not soldiers"), blow);
        self.shift_trust(leader, ally, -blow / 2);
        let text = format!(
            "{me} sends {them} {} in war aid but no soldiers.",
            money_text(paid)
        );
        self.world_news(&[ally, leader], &text);
    }
    pub(super) fn call_aid_terms(&self, content: &Content, proposal: u64) -> Result<Quote, String> {
        let p = self
            .st()
            .proposals
            .iter()
            .find(|p| p.id == proposal && matches!(p.kind, ProposalKind::CallToArms { .. }))
            .ok_or("That call has lapsed.")?;
        let them = name(content, &p.from);
        Ok(Quote {
            cash: Money(self.aid_amount(content, &self.player, &p.from)),
            lines: vec![
                format!("Money and arms for {them}, but no soldiers"),
                "The alliance survives with +10 strain".into(),
                format!("−5 trust with {them} and −2 prestige"),
            ],
            ..Default::default()
        })
    }
    pub(super) fn answer_call_with_aid(&mut self, content: &Content, proposal: u64) {
        let state = self.st_mut();
        let Some(i) = state.proposals.iter().position(|p| p.id == proposal) else {
            return;
        };
        let from = state.proposals.remove(i).from;
        let me = self.player.clone();
        self.send_war_aid(content, &me, &from, 10);
        self.nation_mut(&me).gain_prestige(-2);
    }

    // ---- Orders --------------------------------------------------------------

    fn terms_acceptance(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
        terms: &AllianceTerms,
    ) -> Acceptance {
        let held = self.terms_between(actor, target);
        let mut a = if held.is_some() {
            let mut a = Acceptance::default();
            a.add("Change is a risk", -12);
            a.add(
                "Strength of the alliance",
                (self.alliance_strength(content, actor, target) - 50) / 2,
            );
            a
        } else {
            self.pact_acceptance(content, actor, target, Pact::Alliance)
        };
        // What the promise of each side costs or gains the government that answers.
        let value = |t: &AllianceTerms| match t {
            AllianceTerms::Defence => 0,
            AllianceTerms::Full => -30 + self.quarrel_with_foes_of(content, target, actor),
            AllianceTerms::Guarantee { by } if by == actor => 34,
            AllianceTerms::Guarantee { .. } => -30,
        };
        let change = value(terms) - held.as_ref().map_or(0, value);
        a.add(
            match terms {
                AllianceTerms::Defence => "Each side promises the same",
                AllianceTerms::Full => "Being drawn into your wars",
                AllianceTerms::Guarantee { by } if by == actor => {
                    "You promise; they do not have to"
                }
                AllianceTerms::Guarantee { .. } => "They promise; you do not have to",
            },
            change,
        );
        a
    }
    /// An offensive promise is easier when both have the same enemies.
    fn quarrel_with_foes_of(&self, content: &Content, id: &CountryId, partner: &CountryId) -> i32 {
        self.shared_threats(id, partner)
            .iter()
            .map(|c| self.quarrel(content, id, c).min(20) / 2)
            .max()
            .unwrap_or(0)
    }
    fn bases_acceptance(
        &self,
        content: &Content,
        guest: &CountryId,
        host: &CountryId,
    ) -> Acceptance {
        let mut a = Acceptance::default();
        a.add("Foreign soldiers on their soil", -24);
        a.add(
            "Strength of the alliance",
            (self.alliance_strength(content, guest, host) - 40) / 2,
        );
        a.add(
            "What they fear",
            (self.shared_threats(guest, host).len() as i32 * 6).min(12),
        );
        let (g, h) = (
            self.nation(guest).total_force(),
            self.nation(host).total_force(),
        );
        a.add(
            "Protection worth having",
            (g * 5 / h.max(1) - 5).clamp(-6, 12),
        );
        a.add("Pride", -self.temper(content, host) / 6);
        a
    }
    fn costs_acceptance(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
    ) -> Acceptance {
        let mut a = Acceptance::default();
        a.add("Their own budget comes first", -16);
        a.add(
            "Strength of the alliance",
            (self.alliance_strength(content, actor, target) - 40) / 3,
        );
        a.add(
            "You carry more of the load",
            ((self.effort(actor) - self.effort(target)) / 4).clamp(-10, 12),
        );
        a.add("They lean on your protection", {
            let (g, h) = (
                self.nation(actor).total_force(),
                self.nation(target).total_force(),
            );
            (g * 3 / h.max(1) - 3).clamp(-6, 9)
        });
        a.add(
            "Cash to spare",
            if self.cash_reserve(content, target, 300) > 0 {
                5
            } else {
                -12
            },
        );
        a
    }
    fn costs_amount(&self, content: &Content, actor: &CountryId, target: &CountryId) -> i64 {
        bps(content, actor, 10).min(bps(content, target, 8)).max(1)
    }
    pub(super) fn alliance_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
        action: &AllianceMove,
    ) -> Result<Quote, String> {
        use AllianceMove as M;
        let them = self.other_power(content, actor, target)?;
        let state = self.st();
        let to_player = target == &self.player;
        let waiting = to_player
            && self
                .sc()
                .offers
                .iter()
                .any(|o| &o.from == actor && matches!(o.kind, StatecraftOfferKind::Ally(_)));
        let mut q = Quote::default();
        if let M::Propose { terms } = action {
            if let AllianceTerms::Guarantee { by } = terms
                && by != actor
                && by != target
            {
                return Err("Only one of the two can give the guarantee.".into());
            }
            let held = self.terms_between(actor, target);
            if held.as_ref() == Some(terms) {
                return Err(format!("Those are already the terms with {them}."));
            }
            if held.is_none() {
                // The same rules and price as an ordinary alliance.
                q = self.strategy_terms(
                    content,
                    actor,
                    &StrategyAction::ProposePact {
                        target: target.clone(),
                        pact: Pact::Alliance,
                    },
                )?;
            } else {
                self.cooling(content, actor, target)?;
                q.influence = 20;
            }
            if waiting {
                return Err("That offer is already on the table.".into());
            }
            q.lines = vec![match terms {
                AllianceTerms::Defence => "Each side comes when the other is attacked".into(),
                AllianceTerms::Full => {
                    "Each side is called in every war the other starts or suffers".into()
                }
                AllianceTerms::Guarantee { by } if by == actor => {
                    format!("You come when {them} is attacked; they owe you nothing")
                }
                AllianceTerms::Guarantee { .. } => {
                    format!("{them} comes when you are attacked; you owe them nothing")
                }
            }];
            q.lines
                .push("Neither side can declare war on the other".into());
            q.acceptance = None;
            if !to_player {
                let answer = self.terms_acceptance(content, actor, target, terms);
                q.lines.push(if answer.accepted() {
                    format!("{them} would accept")
                } else {
                    format!("{them} would refuse; asking anyway costs 5 influence")
                });
                q.acceptance = Some(answer);
            }
            return Ok(q);
        }
        if !state.has_pact(actor, target, Pact::Alliance) {
            return Err(format!("{them} is not your ally."));
        }
        let fallback = AllianceBond::new(actor, target, self.day);
        let bond = self.sc().bond(actor, target).unwrap_or(&fallback);
        let wait = |last: Option<CampaignDay>, days: u32, what: &str| match last {
            Some(d) if d.units() + days > self.day.units() => Err(format!(
                "{what} is possible from {}.",
                spelled(CampaignDay::new(d.units() + days))
            )),
            _ => Ok(()),
        };
        match action {
            M::Propose { .. } => {}
            M::GiveNotice => {
                if bond.notice.is_some() {
                    return Err("Notice has already been given.".into());
                }
                q.lines = vec![
                    format!(
                        "The alliance ends in {NOTICE_DAYS} days; until then every promise holds"
                    ),
                    format!("−10 opinion and −8 trust with {them}, but nobody calls it a betrayal"),
                    "−3 prestige when it ends, and no infamy".into(),
                    "You can change your mind until the last day".into(),
                ];
            }
            M::WithdrawNotice => {
                if bond.notice.as_ref().is_none_or(|n| &n.by != actor) {
                    return Err("You have given no notice.".into());
                }
                q.lines = vec!["The alliance goes on, with +5 strain".into()];
            }
            M::RequestBases => {
                if bond.bases.contains(actor) {
                    return Err(format!("Your forces are already welcome in {them}."));
                }
                if waiting {
                    return Err("That request is already on the table.".into());
                }
                self.cooling(content, actor, target)?;
                q.influence = 25;
                q.lines = vec![
                    format!("+{BASE_REACH} reach: more wars and warnings are close enough"),
                    "+1% combat strength and +2 readiness in peacetime, up to three hosts".into(),
                    format!("Public mood in {them} suffers a little"),
                ];
                if !to_player {
                    q.acceptance = Some(self.bases_acceptance(content, actor, target));
                }
            }
            M::CloseBases => {
                if bond.bases.is_empty() {
                    return Err("There are no bases between you.".into());
                }
                q.lines = vec![
                    if bond.bases.contains(actor) {
                        format!("Your forces leave {them}")
                    } else {
                        format!("Forces of {them} go home")
                    },
                    "+6 strain".into(),
                ];
            }
            M::Exercise => {
                wait(
                    bond.exercised,
                    JOINT_EXERCISE_DAYS,
                    "The next joint exercise",
                )?;
                if [actor, target]
                    .iter()
                    .any(|c| state.wars_of(c).next().is_some())
                {
                    return Err("One of you is at war; there is nothing left to rehearse.".into());
                }
                q.influence = 8;
                q.cash = Money(bps(content, actor, 2).max(1));
                q.lines = vec![
                    "+8 readiness for both".into(),
                    "−6 strain and more trust".into(),
                    "Governments you both fear like you a little less".into(),
                ];
            }
            M::ShareCosts => {
                wait(bond.billed, BURDEN_DAYS, "The next request")?;
                if waiting {
                    return Err("That request is already on the table.".into());
                }
                let sum = money_text(self.costs_amount(content, actor, target));
                q.influence = 10;
                q.lines = vec![
                    format!("Yes: {them} pays you {sum} and strain falls by 4"),
                    "No: +5 strain".into(),
                    format!(
                        "Your forces stand at {}% of their opening strength, theirs at {}%",
                        self.effort(actor),
                        self.effort(target)
                    ),
                ];
                if !to_player {
                    q.acceptance = Some(self.costs_acceptance(content, actor, target));
                }
            }
            M::CallToWar { war } => {
                let w = state.war(*war).ok_or("That war is over.")?;
                if !w.leads(actor) {
                    return Err("Only the leading belligerents can call allies.".into());
                }
                if w.side(target).is_some() {
                    return Err(format!("{them} is already in this war."));
                }
                let defending = &w.defender == actor;
                if !bond.terms.binds(target, defending) {
                    return Err(format!("The terms do not oblige {them} to join this war."));
                }
                if to_player {
                    return Err("That government has already been called.".into());
                }
                self.cooling(content, actor, target)?;
                let foe = if defending { &w.attacker } else { &w.defender };
                if let Some(r) = state.relation(target, foe)
                    && (r.pacts.contains(&Pact::Alliance)
                        || r.truce_until.is_some_and(|d| d > self.day))
                {
                    return Err(format!(
                        "{them} is bound to stay out of a war with {}.",
                        name(content, foe)
                    ));
                }
                q.influence = 15;
                q.lines = vec![
                    format!("Yes: {them} enters the war on your side"),
                    "No: +6 strain, and no second request for 60 days".into(),
                ];
                let mut a = self.march_reasons(content, target, actor, foe, defending);
                if !self.can_reach(content, target, actor, foe) {
                    a.add(TOO_FAR, -100);
                }
                a.add("You ask in person", 6);
                if w.score_for(actor) <= -50 {
                    a.add("The war looks lost", -10);
                }
                q.acceptance = Some(a);
            }
        }
        Ok(q)
    }
    fn cooling(&self, content: &Content, x: &CountryId, y: &CountryId) -> Result<(), String> {
        match self
            .st()
            .relation(x, y)
            .and_then(|r| r.cooldown_until)
            .filter(|d| *d > self.day)
        {
            Some(d) => Err(format!(
                "{} is not ready to talk again before {}.",
                name(content, y),
                spelled(d)
            )),
            None => Ok(()),
        }
    }
    fn set_terms(&mut self, x: &CountryId, y: &CountryId, terms: &AllianceTerms) {
        self.sign_pact(x, y, Pact::Alliance);
        self.reconcile_alliances();
        if let Some(b) = self.sc_mut().bond_mut(x, y) {
            b.terms = terms.clone();
            b.notice = None;
        }
    }
    /// Put a request on the player's desk.
    fn ask_player(&mut self, content: &Content, from: &CountryId, request: AllyRequest) {
        let expires = CampaignDay::new(self.day.units() + OFFER_DAYS);
        let state = self.st_mut();
        let id = state.allocate();
        let kind = StatecraftOfferKind::Ally(request);
        let title = ally_request_title(&name(content, from), &kind);
        self.sc_mut().offers.push(StatecraftOffer {
            id,
            from: from.clone(),
            kind,
            expires,
        });
        let player = self.player.clone();
        self.event(
            from,
            false,
            format!("Request sent to {}.", name(content, &player)),
        );
        self.event(
            &player,
            true,
            format!("{title}. Answer within {OFFER_DAYS} days."),
        );
    }
    pub(super) fn apply_alliance(
        &mut self,
        content: &Content,
        id: &CountryId,
        target: &CountryId,
        action: &AllianceMove,
        quote: &Quote,
    ) {
        use AllianceMove as M;
        self.reconcile_alliances();
        let (me, them) = (name(content, id), name(content, target));
        let player = self.player.clone();
        let day = self.day;
        let refused = quote.acceptance.as_ref().is_some_and(|a| !a.accepted());
        let to_player = target == &player;
        match action {
            M::Propose { terms } if to_player => {
                self.set_cooldown(id, target, 180);
                self.ask_player(content, id, AllyRequest::Terms(terms.clone()));
            }
            M::Propose { terms } => {
                if refused {
                    self.set_cooldown(id, target, 60);
                    self.event(id, false, format!("{them} turns down your terms."));
                    return;
                }
                self.set_terms(id, target, terms);
                self.shift_trust(id, target, 4);
                self.shift_trust(target, id, 4);
                self.set_cooldown(id, target, 120);
                let what = terms.label().to_lowercase();
                self.world_news(
                    &[id, target],
                    &format!("{me} and {them} are allied on new terms: {what}."),
                );
            }
            M::GiveNotice => {
                let ends = CampaignDay::new(day.units() + NOTICE_DAYS);
                if let Some(b) = self.sc_mut().bond_mut(id, target) {
                    b.notice = Some(Notice {
                        by: id.clone(),
                        ends,
                    });
                }
                self.incident(id, target, "Notice to end the alliance", -10);
                self.shift_trust(target, id, -8);
                self.event(
                    id,
                    false,
                    format!(
                        "Notice given: the alliance with {them} ends on {}.",
                        spelled(ends)
                    ),
                );
                self.event(
                    target,
                    to_player,
                    format!("{me} will leave your alliance on {}.", spelled(ends)),
                );
            }
            M::WithdrawNotice => {
                if let Some(b) = self.sc_mut().bond_mut(id, target) {
                    b.notice = None;
                }
                self.strain(id, target, &format!("{me} nearly left"), 5);
                let text = format!("{me} and {them} stay allied after all.");
                self.world_news(&[id, target], &text);
            }
            M::RequestBases | M::ShareCosts if to_player => {
                let request = if *action == M::RequestBases {
                    self.set_cooldown(id, target, 180);
                    AllyRequest::Bases
                } else {
                    if let Some(b) = self.sc_mut().bond_mut(id, target) {
                        b.billed = Some(day);
                    }
                    AllyRequest::Costs
                };
                self.ask_player(content, id, request);
            }
            M::RequestBases => {
                self.set_cooldown(id, target, 90);
                if refused {
                    self.event(id, false, format!("{them} will not host your forces."));
                } else {
                    self.open_bases(content, id, target);
                }
            }
            M::CloseBases => {
                let mut guests = vec![];
                if let Some(b) = self.sc_mut().bond_mut(id, target) {
                    // A guest goes home; a host closes the gate.
                    if b.bases.contains(id) {
                        b.bases.retain(|g| g != id);
                    } else {
                        guests = std::mem::take(&mut b.bases);
                    }
                }
                self.strain(id, target, "Bases closed", 6);
                self.event(
                    id,
                    false,
                    format!("The bases shared with {them} are closed."),
                );
                self.event(
                    target,
                    to_player,
                    if guests.is_empty() {
                        format!("{me} brings its forces home from your bases.")
                    } else {
                        format!("{me} asks your forces to leave.")
                    },
                );
            }
            M::Exercise => {
                self.strategy_spend(
                    id,
                    Account::Firms,
                    quote.cash.0,
                    "Joint exercises with an ally",
                    false,
                );
                if let Some(b) = self.sc_mut().bond_mut(id, target) {
                    b.exercised = Some(day);
                }
                for c in [id, target] {
                    let n = self.nation_mut(c);
                    n.readiness = (n.readiness + 8).min(100);
                }
                self.strain(id, target, "Joint exercises", -6);
                self.shift_trust(id, target, 2);
                self.shift_trust(target, id, 2);
                for foe in self.shared_threats(id, target) {
                    self.st_mut().shift_opinion(id, &foe, -3);
                }
                self.event(id, false, format!("Joint exercises held with {them}."));
                self.event(
                    target,
                    false,
                    format!("{me} holds joint exercises with your forces."),
                );
            }
            M::ShareCosts => {
                if let Some(b) = self.sc_mut().bond_mut(id, target) {
                    b.billed = Some(day);
                }
                if refused {
                    self.strain(id, target, "A quarrel over who pays", 5);
                    self.event(
                        id,
                        false,
                        format!("{them} will not pay more for the common defence."),
                    );
                } else {
                    self.pay_share(content, id, target);
                }
            }
            M::CallToWar { war } => {
                self.set_cooldown(id, target, 60);
                if refused {
                    self.strain(id, target, &format!("{them} refused a second call"), 6);
                    self.event(id, false, format!("{them} still stays at home."));
                } else {
                    let attacking = self.st().war(*war).and_then(|w| w.side(id)) == Some(true);
                    self.event(id, false, format!("{them} answers your second call."));
                    self.call_answered(id, target, true);
                    self.join_war(content, *war, target, attacking);
                }
            }
        }
    }
    fn open_bases(&mut self, content: &Content, guest: &CountryId, host: &CountryId) {
        if let Some(b) = self.sc_mut().bond_mut(guest, host)
            && !b.bases.contains(guest)
        {
            b.bases.push(guest.clone());
            b.bases.sort();
        }
        let text = format!(
            "{} opens bases to {}.",
            name(content, host),
            name(content, guest)
        );
        self.world_news(&[guest, host], &text);
    }
    fn pay_share(&mut self, content: &Content, to: &CountryId, from: &CountryId) {
        let sum = self.costs_amount(content, to, from);
        let paid = self.strategy_spend(
            from,
            Account::External,
            sum,
            "Share of the common defence",
            false,
        );
        self.strategy_receive(to, paid, "An ally's share of the common defence");
        self.strain(to, from, "Costs shared", -4);
        let (a, b) = (name(content, to), name(content, from));
        self.event(
            to,
            false,
            format!("{b} pays {} towards the common defence.", money_text(paid)),
        );
        self.event(
            from,
            false,
            format!(
                "You pay {a} {} towards the common defence.",
                money_text(paid)
            ),
        );
    }
    /// What accepting an ally's request means for the player.
    pub(super) fn ally_request_terms(
        &self,
        content: &Content,
        from: &CountryId,
        request: &AllyRequest,
    ) -> Result<Quote, String> {
        let me = self.player.clone();
        let state = self.st();
        let them = name(content, from);
        let mut q = Quote::default();
        let allied = state.has_pact(&me, from, Pact::Alliance);
        match request {
            AllyRequest::Terms(terms) => {
                if state.at_war(&me, from)
                    || state.has_pact(&me, from, Pact::Sanctions)
                    || state.nations[&me].overlord.is_some()
                    || state.nations[from].overlord.is_some()
                {
                    return Err("Events have overtaken this offer.".into());
                }
                q.lines = vec![
                    match terms {
                        AllianceTerms::Defence => "You both come when the other is attacked".into(),
                        AllianceTerms::Full => {
                            "You are both called in every war of the other".into()
                        }
                        AllianceTerms::Guarantee { by } if by == from => {
                            format!("{them} comes when you are attacked; you owe nothing")
                        }
                        AllianceTerms::Guarantee { .. } => {
                            format!("You come when {them} is attacked; they owe nothing")
                        }
                    },
                    "Neither side can declare war on the other".into(),
                ];
            }
            AllyRequest::Bases if allied => {
                q.lines = vec![
                    format!("Forces of {them} are stationed with you: the alliance grows stronger"),
                    "−1 public mood while they stay".into(),
                ];
            }
            AllyRequest::Costs if allied => {
                q.cash = Money(self.costs_amount(content, from, &me));
                q.lines = vec!["−4 strain in the alliance".into()];
            }
            _ => return Err("The alliance is over.".into()),
        }
        Ok(q)
    }
    pub(super) fn answer_ally_request(
        &mut self,
        content: &Content,
        from: &CountryId,
        request: &AllyRequest,
        accept: bool,
    ) {
        let me = self.player.clone();
        self.reconcile_alliances();
        match (request, accept) {
            (AllyRequest::Terms(terms), true) => {
                self.set_terms(&me, from, terms);
                self.event(
                    &me,
                    false,
                    format!(
                        "Allied with {}: {}.",
                        name(content, from),
                        terms.label().to_lowercase()
                    ),
                );
            }
            (AllyRequest::Bases, true) => self.open_bases(content, from, &me),
            (AllyRequest::Costs, true) => self.pay_share(content, from, &me),
            (AllyRequest::Terms(_), false) => {}
            (AllyRequest::Bases, false) => self.strain(&me, from, "Bases refused", 3),
            (AllyRequest::Costs, false) => self.strain(&me, from, "A quarrel over who pays", 5),
        }
    }

    // ---- Time and other governments ------------------------------------------

    pub(super) fn end_noticed_alliances(&mut self, content: &Content) {
        let day = self.day;
        let over: Vec<AllianceBond> = self
            .sc()
            .alliances
            .iter()
            .filter(|b| b.notice.as_ref().is_some_and(|n| n.ends <= day))
            .cloned()
            .collect();
        for b in over {
            let by = b.notice.as_ref().expect("notice").by.clone();
            let other = b.other(&by).clone();
            self.st_mut()
                .relation_mut(&by, &other)
                .pacts
                .retain(|p| *p != Pact::Alliance);
            self.reconcile_alliances();
            self.nation_mut(&by).gain_prestige(-3);
            let text = format!(
                "The alliance between {} and {} ends as announced.",
                name(content, &by),
                name(content, &other)
            );
            self.world_news(&[&by, &other], &text);
        }
    }
    /// Allies disagree about ordinary things, more often when little holds them together.
    fn friction(&mut self, content: &Content, b: &AllianceBond) {
        let strength = self.alliance_strength(content, &b.a, &b.b);
        let key = format!("friction:{}:{}", b.a.0, b.b.0);
        if self.roll(&key, 100) >= 2 + (80 - strength).max(0) / 14 {
            return;
        }
        let cause = [
            "A quarrel over tariffs",
            "Caught listening in on an ally",
            "Opposite votes in the council",
            "A deal struck behind the other's back",
            "A dispute over who commands",
            "Criticism of an ally at home",
        ][self.roll(&format!("{key}:cause"), 6) as usize];
        let by = 6 + self.roll(&format!("{key}:size"), 9);
        self.strain(&b.a, &b.b, cause, by);
        self.incident(&b.a, &b.b, cause, -by / 2);
        for (who, other) in [(&b.a, &b.b), (&b.b, &b.a)] {
            let them = name(content, other);
            let what = cause.to_lowercase();
            self.event(
                who,
                false,
                format!("Friction with {them}: {what}. Strain +{by}."),
            );
        }
    }
    pub(super) fn step_alliances(&mut self, content: &Content) {
        let bonds = self.sc().alliances.clone();
        for b in bonds {
            self.friction(content, &b);
            let gap = (self.effort(&b.a) - self.effort(&b.b)).abs();
            let quarrel: i32 = self
                .opposed_over(&b.a, &b.b)
                .iter()
                .map(|o| o.2.min(o.3))
                .sum();
            let absent = self
                .st()
                .wars
                .iter()
                .any(|w| w.side(&b.a).is_some() != w.side(&b.b).is_some());
            // Time heals, unless the cause is still there.
            let step = if gap >= 45 || quarrel >= 2 {
                i32::from(b.strain < 30)
            } else {
                -i32::from(!absent)
            };
            if let Some(x) = self.sc_mut().bond_mut(&b.a, &b.b) {
                nudge(&mut x.strain, step, 0, 100);
            }
        }
        self.reconcile_alliances();
    }
    pub(super) fn ai_alliances(&mut self, content: &Content, id: &CountryId) {
        let own: Vec<AllianceBond> = self
            .sc()
            .alliances
            .iter()
            .filter(|b| b.joins(id))
            .cloned()
            .collect();
        let rich = self.spare_influence(id) >= 55;
        for b in own {
            let ally = b.other(id).clone();
            let key = |what: &str| format!("{what}:{}", ally.0);
            let strength = self.alliance_strength(content, id, &ally);
            let give = |action| StatecraftOrder::Alliance {
                target: ally.clone(),
                action,
            };
            let quiet = ally != self.player || self.sc().offers.is_empty();
            // An ally left out of a losing war is asked once more.
            let losing = self
                .st()
                .wars_of(id)
                .find(|w| w.leads(id) && w.side(&ally).is_none() && w.score_for(id) <= -15)
                .map(|w| w.id);
            let action = match &b.notice {
                Some(n) if &n.by == id => {
                    if strength < 45 || !self.ai_chance(id, &key("stay"), 25) {
                        continue;
                    }
                    AllianceMove::WithdrawNotice
                }
                Some(_) => continue,
                None if strength < 28 && self.ai_chance(id, &key("leave"), 8) => {
                    AllianceMove::GiveNotice
                }
                None if losing.is_some()
                    && ally != self.player
                    && self.ai_chance(id, &key("again"), 40) =>
                {
                    AllianceMove::CallToWar {
                        war: losing.expect("war"),
                    }
                }
                None if !rich || !quiet => continue,
                None if strength >= 30 && self.ai_chance(id, &key("drill"), 5) => {
                    AllianceMove::Exercise
                }
                None if self.reach(id) >= 40
                    && !b.bases.contains(id)
                    && self.ai_chance(id, &key("bases"), 2) =>
                {
                    AllianceMove::RequestBases
                }
                None if self.effort(id) > self.effort(&ally) + 15
                    && self.ai_chance(id, &key("costs"), 5) =>
                {
                    AllianceMove::ShareCosts
                }
                None if strength >= 70
                    && b.terms == AllianceTerms::Defence
                    && self.temper(content, id) >= 35
                    && self.temper(content, &ally) >= 35
                    && self.ai_chance(id, &key("full"), 3) =>
                {
                    AllianceMove::Propose {
                        terms: AllianceTerms::Full,
                    }
                }
                None => continue,
            };
            let order = StrategyAction::Statecraft(give(action));
            let agreed = self
                .strategy_quote(content, id, &order)
                .is_ok_and(|q| q.acceptance.is_none_or(|a| a.score() >= -6));
            if agreed && self.ai_order(content, id, order) {
                return;
            }
        }
    }
    pub(super) fn alliances_valid(&self) -> bool {
        let state = self.st();
        let day = self.day.units();
        let known = |c: &CountryId| state.nations.contains_key(c);
        let list = &state.statecraft.alliances;
        list.iter().all(|b| {
            b.a < b.b
                && known(&b.a)
                && known(&b.b)
                && (0..=100).contains(&b.strain)
                && b.since.units() <= day
                && b.notes.len() <= 8
                && b.bases.len() <= 2
                && b.bases.iter().all(|c| b.joins(c))
                && b.notice.as_ref().is_none_or(|n| b.joins(&n.by))
                && match &b.terms {
                    AllianceTerms::Guarantee { by } => b.joins(by),
                    _ => true,
                }
        }) && list
            .windows(2)
            .all(|w| (&w[0].a, &w[0].b) < (&w[1].a, &w[1].b))
    }
}
/// "France asks for bases in your country"
pub fn ally_request_title(from: &str, kind: &StatecraftOfferKind) -> String {
    match kind {
        StatecraftOfferKind::Ally(AllyRequest::Terms(t)) => {
            format!("{from} offers an alliance: {}", t.label().to_lowercase())
        }
        StatecraftOfferKind::Ally(AllyRequest::Bases) => {
            format!("{from} asks for bases in your country")
        }
        StatecraftOfferKind::Ally(AllyRequest::Costs) => {
            format!("{from} asks you to share the costs of defence")
        }
        _ => format!("{from} writes to you"),
    }
}
