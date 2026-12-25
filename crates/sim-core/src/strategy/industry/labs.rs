//! Research with a direction: the plan, the national focus, joint programmes,
//! licences and what is kept from rivals. All numbers are AUTHORED GAME VALUES.
use super::*;
use crate::strategy::views::{money_text, name};

/// How a country organises its science: what gets easier and what waits.
#[derive(
    Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
#[serde(rename_all = "snake_case")]
pub enum ResearchFocus {
    #[default]
    Balanced,
    Universities,
    DefenceLaboratories,
    StateChampions,
    StartupTowns,
    ClosedInstitutes,
    GrandProjects,
    BorrowAndImprove,
}
impl ResearchFocus {
    pub const ALL: [Self; 8] = [
        Self::Balanced,
        Self::Universities,
        Self::DefenceLaboratories,
        Self::StateChampions,
        Self::StartupTowns,
        Self::ClosedInstitutes,
        Self::GrandProjects,
        Self::BorrowAndImprove,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Balanced => "Balanced research",
            Self::Universities => "Free universities",
            Self::DefenceLaboratories => "Defence laboratories",
            Self::StateChampions => "National champions",
            Self::StartupTowns => "Start-up towns",
            Self::ClosedInstitutes => "Closed institutes",
            Self::GrandProjects => "Grand projects",
            Self::BorrowAndImprove => "Borrow and improve",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Self::Balanced => "scales",
            Self::Universities => "graduation",
            Self::DefenceLaboratories => "shield_star",
            Self::StateChampions => "factory",
            Self::StartupTowns => "rocket_launch",
            Self::ClosedInstitutes => "castle_turret",
            Self::GrandProjects => "flag_banner",
            Self::BorrowAndImprove => "arrows_merge",
        }
    }
    pub fn text(self) -> &'static str {
        match self {
            Self::Balanced => {
                "Spread the research budget evenly, with no field favoured or delayed."
            }
            Self::Universities => {
                "Fund open university research, at the expense of military fields."
            }
            Self::DefenceLaboratories => {
                "Concentrate funds on military and space research, ahead of medicine and food."
            }
            Self::StateChampions => {
                "Direct research through large industrial firms, ahead of social and computing work."
            }
            Self::StartupTowns => {
                "Support small new firms in computing, medicine and space, ahead of heavy industry."
            }
            Self::ClosedInstitutes => {
                "Run secret state institutes that are hard to spy on but closed to foreign partners."
            }
            Self::GrandProjects => {
                "Put great projects first and accept slower progress in everything else."
            }
            Self::BorrowAndImprove => {
                "Copy what others have already mastered and leave the newest fields to them."
            }
        }
    }
    /// Branches that become easier, and branches that wait.
    pub fn branches(self) -> (&'static [TechBranch], &'static [TechBranch]) {
        use TechBranch::*;
        match self {
            Self::Universities => (&[Society, Medicine, Computing], &[Land, AirSea, Strategic]),
            Self::DefenceLaboratories => (&[Land, AirSea, Strategic, Space], &[Medicine, Food]),
            Self::StateChampions => (&[Industry, Energy, Transport], &[Society, Computing]),
            Self::StartupTowns => (&[Computing, Medicine, Space], &[Industry, Energy]),
            Self::ClosedInstitutes => (&[Strategic, Energy, Space], &[Society, Transport]),
            Self::Balanced | Self::GrandProjects | Self::BorrowAndImprove => (&[], &[]),
        }
    }
    /// Laws or system of rule without which it cannot work.
    pub fn climate(self) -> Option<Climate> {
        match self {
            Self::StartupTowns => {
                Some(Climate::Laws(&[Statute::FreeMarket, Statute::SocialMarket]))
            }
            Self::ClosedInstitutes => Some(Climate::Elected(false)),
            _ => None,
        }
    }
    /// What it does, one plain line each.
    pub fn lines(self) -> Vec<String> {
        let names = |b: &[TechBranch]| {
            let labels: Vec<String> = b.iter().map(|b| b.label().to_lowercase()).collect();
            match labels.split_last() {
                Some((last, rest)) if !rest.is_empty() => {
                    format!("{} and {last}", rest.join(", "))
                }
                _ => labels.join(""),
            }
        };
        let (easy, slow) = self.branches();
        let mut out = vec![];
        if !easy.is_empty() {
            out.push(format!("−{FOCUS_GAIN}% research needed in {}", names(easy)));
            out.push(format!("+{FOCUS_LOSS}% in {}", names(slow)));
        }
        match self {
            Self::Balanced => out.push("Nothing is easier and nothing waits".into()),
            Self::ClosedInstitutes => out.push("Foreign thieves get 20% less".into()),
            Self::GrandProjects => {
                out.push("Great projects move 30% faster, two at a time".into());
                out.push("+6% research needed for everything else".into());
            }
            Self::BorrowAndImprove => {
                out.push("−15% research needed for what others already know".into());
                out.push("+20% for what nobody has mastered yet".into());
            }
            _ => {}
        }
        out
    }
}
const FOCUS_GAIN: i32 = 15;
const FOCUS_LOSS: i32 = 10;
const FOCUS_INFLUENCE: i32 = 20;
/// Days before a new focus can be replaced.
pub const FOCUS_DAYS: u32 = 730;
/// Percent off a technology studied together with another power.
pub const JOINT_DISCOUNT: i32 = 20;
/// Joint programmes one government can run at a time.
pub const MAX_JOINT: usize = 2;
/// Percent of the whole work a licence hands over.
pub const LICENCE_WORK: i32 = 55;
/// Days between two licences bought by one country.
const LICENCE_GAP: u32 = 270;
pub const LAB_OFFER_DAYS: u32 = 45;
/// Added work per power that keeps a technology away, and the most this can add.
const CONTROL_BITE: i32 = 8;
const CONTROL_MOST: i32 = 24;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LabOrder {
    /// Study this and everything it needs, as teams become free.
    Plan {
        tech: String,
    },
    Unplan {
        tech: String,
    },
    PlanFirst {
        tech: String,
    },
    ClearPlan,
    SetFocus {
        focus: ResearchFocus,
    },
    StartProject {
        project: String,
    },
    AbandonProject {
        project: String,
    },
    InvitePartner {
        project: String,
        target: CountryId,
    },
    AnswerMoment {
        moment: u64,
        option: usize,
    },
    ProposeJoint {
        target: CountryId,
        tech: String,
    },
    EndJoint {
        target: CountryId,
        tech: String,
    },
    BuyLicence {
        target: CountryId,
        tech: String,
    },
    SellLicence {
        target: CountryId,
        tech: String,
    },
    AnswerOffer {
        offer: u64,
        accept: bool,
    },
    SetControl {
        target: CountryId,
        on: bool,
    },
}
/// Two governments studying one technology together.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct JointProgramme {
    pub a: CountryId,
    pub b: CountryId,
    pub tech: String,
    pub since: CampaignDay,
}
impl JointProgramme {
    pub fn partner(&self, id: &CountryId) -> Option<&CountryId> {
        if &self.a == id {
            Some(&self.b)
        } else if &self.b == id {
            Some(&self.a)
        } else {
            None
        }
    }
}
/// A refusal to share guarded knowledge with one power.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TechControl {
    pub owner: CountryId,
    pub target: CountryId,
    pub since: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LabOfferKind {
    Joint {
        tech: String,
    },
    /// They sell a licence to the player.
    Sell {
        tech: String,
    },
    /// They want to buy one.
    Buy {
        tech: String,
    },
    Project {
        project: String,
    },
}
/// A letter to the player's laboratories.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LabOffer {
    pub id: u64,
    pub from: CountryId,
    pub kind: LabOfferKind,
    pub expires: CampaignDay,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct LabState {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub joint: Vec<JointProgramme>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub controls: Vec<TechControl>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub offers: Vec<LabOffer>,
    /// Great project to the government that led the first one.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub first_built: BTreeMap<String, CountryId>,
}
impl LabState {
    pub fn controls(&self, owner: &CountryId, target: &CountryId) -> bool {
        self.controls
            .iter()
            .any(|c| &c.owner == owner && &c.target == target)
    }
    pub fn joint_with(&self, id: &CountryId, tech: &str) -> Option<&CountryId> {
        self.joint
            .iter()
            .filter(|j| j.tech == tech)
            .find_map(|j| j.partner(id))
    }
}

impl World {
    pub(super) fn research_mut(&mut self, id: &CountryId) -> &mut ResearchState {
        &mut self
            .st_mut()
            .industry
            .nations
            .get_mut(id)
            .expect("nation")
            .research
    }
    /// Whether the laws or the system of rule of a country fit.
    pub fn climate_holds(&self, id: &CountryId, climate: Climate) -> bool {
        match climate {
            Climate::Laws(laws) => laws
                .iter()
                .any(|l| self.law_in_force(id, l.category()) == *l),
            Climate::Elected(yes) => {
                self.law_in_force(id, LawCategory::Rule)
                    .regime()
                    .is_some_and(|r| r.competitive())
                    == yes
            }
        }
    }
    /// Percent more strength per branch from technology: army, navy, air force.
    pub fn branch_technology(&self, id: &CountryId) -> [i32; 3] {
        let mut out = [0; 3];
        if let Some(n) = self.national_industry(id) {
            for e in n.research.effects() {
                if let TechEffect::Force(branch, v) = e {
                    out[*branch as usize] += v;
                }
            }
        }
        out
    }
    /// What a technology costs here beyond its plain price, from choices made at home
    /// and abroad.
    pub(super) fn lab_cost_parts(
        &self,
        id: &CountryId,
        t: &Tech,
        known_abroad: bool,
        parts: &mut Vec<(String, i32)>,
    ) {
        let market = &self.st().industry;
        let r = &market.nations[id].research;
        let (easy, slow) = r.focus.branches();
        if easy.contains(&t.branch) {
            parts.push((r.focus.label().into(), -FOCUS_GAIN));
        } else if slow.contains(&t.branch) {
            parts.push((r.focus.label().into(), FOCUS_LOSS));
        }
        match r.focus {
            ResearchFocus::GrandProjects => parts.push((r.focus.label().into(), 6)),
            ResearchFocus::BorrowAndImprove => {
                parts.push((r.focus.label().into(), if known_abroad { -15 } else { 20 }))
            }
            _ => {}
        }
        if known_abroad {
            let learning: i32 = r
                .effects()
                .map(|e| match e {
                    TechEffect::Learning(v) => *v,
                    _ => 0,
                })
                .sum();
            if learning > 0 {
                parts.push(("Quick to learn from others".into(), -learning.min(25)));
            }
        }
        if t.bond.is_some_and(|b| self.climate_holds(id, b.climate)) {
            parts.push(("Suits your laws".into(), -BOND_DISCOUNT));
        }
        if let Some(p) = PROJECTS
            .iter()
            .find(|p| p.helps == Some(t.key) && r.built.contains_key(p.key))
        {
            parts.push((p.name.into(), -PROJECT_HELP));
        }
        if market.labs.joint_with(id, t.key).is_some() {
            parts.push(("Joint programme".into(), -JOINT_DISCOUNT));
        }
        if t.branch.guarded() {
            let shut = market
                .labs
                .controls
                .iter()
                .filter(|c| {
                    &c.target == id && market.nations[&c.owner].research.known.contains(t.key)
                })
                .count() as i32;
            if shut > 0 {
                parts.push((
                    "Kept from you by rivals".into(),
                    (shut * CONTROL_BITE).min(CONTROL_MOST),
                ));
            }
        }
    }
    /// Effects that change the country once, or for good, when something is finished.
    pub(super) fn grant_effects(&mut self, id: &CountryId, source: &str, effects: &[TechEffect]) {
        for e in effects {
            match e {
                TechEffect::Crew => {
                    let n = self.st_mut().industry.nations.get_mut(id).expect("nation");
                    n.crews = (n.crews + 1).min(MAX_CREWS);
                }
                TechEffect::Team => {
                    let r = self.research_mut(id);
                    r.teams = (r.teams + 1).min(MAX_TEAMS);
                }
                TechEffect::Nation(kind, amount) => {
                    self.nation_mut(id).grow_modifier(source, *kind, *amount);
                }
                TechEffect::Prestige(v) => self.nation_mut(id).gain_prestige(*v),
                _ => {}
            }
        }
    }
    /// Lasting effects of what every country already knew on the first day.
    pub(super) fn open_laboratories(&mut self, ids: &[CountryId]) {
        for id in ids {
            let known: Vec<&Tech> = self.st().industry.nations[id].research.known().collect();
            for t in known {
                for e in t.effects {
                    if let TechEffect::Nation(kind, amount) = e {
                        self.nation_mut(id).set_modifier(t.name, *kind, *amount);
                    }
                }
            }
        }
        self.settle_bonds(ids);
    }
    /// Extras that hold only while the laws suit them.
    fn settle_bonds(&mut self, ids: &[CountryId]) {
        for id in ids {
            let wanted: Vec<(String, EffectKind, i32)> = self.st().industry.nations[id]
                .research
                .known()
                .filter_map(|t| {
                    let b = t.bond?;
                    let v = if self.climate_holds(id, b.climate) {
                        b.effect.1
                    } else {
                        0
                    };
                    Some((t.bond_source(), b.effect.0, v))
                })
                .collect();
            for (source, kind, v) in wanted {
                let now: i32 = self
                    .nation(id)
                    .modifiers
                    .iter()
                    .filter(|m| m.source == source && m.kind == kind)
                    .map(|m| m.amount)
                    .sum();
                if now != v {
                    self.nation_mut(id).set_modifier(&source, kind, v);
                }
            }
        }
    }
    /// Every day: planned work starts when a team is free, unanswered matters lapse.
    pub(super) fn labs_daily(&mut self, content: &Content, ids: &[CountryId]) {
        self.step_projects(content, ids);
        let day = self.day;
        for id in ids {
            self.start_planned(id);
            let r = &self.st().industry.nations[id].research;
            if r.moment.as_ref().is_some_and(|m| m.expires <= day) {
                self.answer_moment(content, id, 0);
            }
        }
        self.st_mut()
            .industry
            .labs
            .offers
            .retain(|o| o.expires > day);
    }
    pub(super) fn labs_monthly(&mut self, content: &Content, ids: &[CountryId]) {
        self.settle_bonds(ids);
        for id in ids {
            let focus = self.st().industry.nations[id].research.focus;
            if focus.climate().is_some_and(|c| !self.climate_holds(id, c)) {
                let r = self.research_mut(id);
                r.focus = ResearchFocus::Balanced;
                r.focus_since = None;
                self.event(
                    id,
                    id == &self.player.clone(),
                    format!(
                        "{} cannot survive the new laws. Research has no focus.",
                        focus.label()
                    ),
                );
            }
        }
        let broken: Vec<JointProgramme> = self
            .st()
            .industry
            .labs
            .joint
            .iter()
            .filter(|j| {
                // Quarrels end it, and so does taking the other side of a fork.
                self.st().opinion(&j.a, &j.b) < -15
                    || self.st().at_war(&j.a, &j.b)
                    || [&j.a, &j.b].iter().any(|id| {
                        tech(&j.tech).is_none_or(|t| {
                            matches!(self.tech_status(id, t), TechStatus::Closed(_))
                        })
                    })
            })
            .cloned()
            .collect();
        for j in broken {
            self.st_mut().industry.labs.joint.retain(|x| x != &j);
            let title = tech(&j.tech).map_or("", |t| t.name);
            let text = format!(
                "{} and {} end their joint work on {title}.",
                name(content, &j.a),
                name(content, &j.b)
            );
            for id in [&j.a, &j.b] {
                self.event(id, false, text.clone());
            }
        }
        self.draw_moments(content, ids);
    }
    /// Free teams take the next thing in the plan that can be studied.
    fn start_planned(&mut self, id: &CountryId) {
        loop {
            let r = &self.st().industry.nations[id].research;
            if r.queue.is_empty() || r.active.len() >= r.teams as usize {
                return;
            }
            let next = r.queue.iter().find(|k| {
                tech(k).is_some_and(|t| self.tech_status(id, t) == TechStatus::Available)
            });
            let Some(key) = next.cloned() else {
                return;
            };
            self.begin_research(id, &key);
        }
    }
    pub(super) fn begin_research(&mut self, id: &CountryId, key: &str) {
        let r = self.research_mut(id);
        let done = r.shelved.remove(key).unwrap_or(0);
        r.queue.retain(|q| q != key);
        r.active.push(ActiveResearch {
            tech: key.into(),
            done,
        });
    }
    /// After a technology is mastered: tidy the plan and share with a partner.
    pub(super) fn after_learning(&mut self, content: &Content, id: &CountryId, t: &'static Tech) {
        let closed: Vec<String> = self.st().industry.nations[id]
            .research
            .queue
            .iter()
            .filter(|k| {
                tech(k).is_none_or(|x| matches!(self.tech_status(id, x), TechStatus::Closed(_)))
            })
            .cloned()
            .collect();
        for key in closed {
            self.drop_from_plan(id, &key);
        }
        let r = self.research_mut(id);
        r.queue.retain(|k| k != t.key);
        if r.moment.as_ref().is_some_and(|m| m.subject == t.key) {
            r.moment = None;
        }
        let Some(other) = self.st().industry.labs.joint_with(id, t.key).cloned() else {
            return;
        };
        self.st_mut()
            .industry
            .labs
            .joint
            .retain(|j| j.tech != t.key || j.partner(id) != Some(&other));
        self.shift_work(&other, t.key, 30);
        self.st_mut().shift_opinion(id, &other, 4);
        let (me, them) = (name(content, id), name(content, &other));
        self.event(
            &other,
            false,
            format!(
                "{me} finishes {} and shares the notes: +30% of the work.",
                t.name
            ),
        );
        self.event(
            id,
            false,
            format!("{them} receives your notes on {}.", t.name),
        );
    }
    /// Remove one entry and everything in the plan that needs it.
    fn drop_from_plan(&mut self, id: &CountryId, key: &str) {
        let queue = &mut self.research_mut(id).queue;
        let mut gone = vec![key.to_string()];
        while let Some(k) = gone.pop() {
            queue.retain(|q| q != &k);
            gone.extend(
                queue
                    .iter()
                    .filter(|q| tech(q).is_some_and(|t| t.requires.contains(&k.as_str())))
                    .cloned(),
            );
        }
    }
    /// The best thing thieves could copy, with the share of the work it saves.
    pub fn theft_prize(
        &self,
        owner: &CountryId,
        target: &CountryId,
    ) -> Option<(&'static Tech, i32)> {
        let (mine, theirs) = (
            &self.national_industry(owner)?.research,
            &self.national_industry(target)?.research,
        );
        let t = theirs
            .known()
            .filter(|t| {
                matches!(
                    self.tech_status(owner, t),
                    TechStatus::Available | TechStatus::Active(..)
                )
            })
            .max_by_key(|t| {
                (
                    mine.active.iter().any(|a| a.tech == t.key),
                    mine.queue.iter().any(|k| k == t.key),
                    t.cost(),
                    t.key,
                )
            })?;
        let sum = |r: &ResearchState, pick: fn(&TechEffect) -> i32| -> i32 {
            r.effects().map(pick).sum()
        };
        let skill = sum(mine, |e| match e {
            TechEffect::Spying(v) => *v,
            _ => 0,
        });
        let mut guard = sum(theirs, |e| match e {
            TechEffect::Secrecy(v) => *v,
            _ => 0,
        });
        if theirs.focus == ResearchFocus::ClosedInstitutes {
            guard += 20;
        }
        Some((t, (35 + skill / 2 - guard / 2).clamp(10, 60)))
    }
    /// Agents come home with a suitcase.
    pub(in crate::strategy) fn steal_technology(&mut self, owner: &CountryId, target: &CountryId) {
        match self.theft_prize(owner, target) {
            Some((t, share)) => {
                self.shift_work(owner, t.key, share);
                self.event(
                    owner,
                    false,
                    format!("Copied blueprints: {share}% of the work on {}.", t.name),
                );
            }
            None => self.grant_research(owner, 150),
        }
    }

    // ---- Dealing with other laboratories -----------------------------------------

    fn lab_partner_check(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
    ) -> Result<String, String> {
        let state = self.st();
        if actor == target || !state.nations.contains_key(target) {
            return Err("Choose another power.".into());
        }
        let them = name(content, target);
        if state.at_war(actor, target) {
            return Err(format!("You are at war with {them}."));
        }
        if state.has_pact(actor, target, Pact::Sanctions) {
            return Err(format!("Sanctions stand between you and {them}."));
        }
        let labs = &state.industry.labs;
        if labs.controls(actor, target) || labs.controls(target, actor) {
            return Err(format!("Technology controls stand between you and {them}."));
        }
        Ok(them)
    }
    fn open_tech(&self, id: &CountryId, t: &Tech) -> bool {
        matches!(
            self.tech_status(id, t),
            TechStatus::Available | TechStatus::Active(..)
        )
    }
    /// Why `other` would or would not work with `asker` on something.
    fn lab_trust(
        &self,
        other: &CountryId,
        asker: &CountryId,
        guarded: bool,
        military: bool,
    ) -> Acceptance {
        let state = self.st();
        let mut a = Acceptance::default();
        a.add("Ordinary caution", -18);
        a.add("Opinion of you", state.opinion(other, asker) / 2);
        if state.has_pact(other, asker, Pact::Alliance) {
            a.add("Alliance", 20);
        }
        if state.has_pact(other, asker, Pact::Trade) {
            a.add("Trade agreement", 8);
        }
        if military && !state.has_pact(other, asker, Pact::Alliance) {
            a.add("Military secrets", -25);
        } else if guarded {
            a.add("Sensitive knowledge", -6);
        }
        a
    }
    pub(super) fn joint_view(&self, other: &CountryId, asker: &CountryId, t: &Tech) -> Acceptance {
        let mut a = self.lab_trust(other, asker, t.branch.guarded(), t.branch.military());
        let n = &self.st().industry.nations;
        let gap = n[asker].research.known.len() as i32 - n[other].research.known.len() as i32;
        a.add(
            if gap >= 0 {
                "You have much to teach"
            } else {
                "You have much to learn"
            },
            (gap / 3).clamp(-8, 8),
        );
        if n[other].research.active.iter().any(|x| x.tech == t.key) {
            a.add("Already working on it", 8);
        }
        a
    }
    fn seller_view(&self, seller: &CountryId, buyer: &CountryId, t: &Tech) -> Acceptance {
        let mut a = self.lab_trust(seller, buyer, t.branch.guarded(), t.branch.military());
        a.add("The price", 14);
        let holders = self
            .st()
            .industry
            .nations
            .values()
            .filter(|n| n.research.known.contains(t.key))
            .count();
        if holders <= 2 {
            a.add("Their lead in the field", -12);
        }
        a
    }
    fn buyer_view(
        &self,
        content: &Content,
        buyer: &CountryId,
        seller: &CountryId,
        price: i64,
    ) -> Acceptance {
        let mut a = Acceptance::default();
        a.add("Time saved", 12);
        a.add("Opinion of you", self.st().opinion(buyer, seller) / 3);
        if self.cash_reserve(content, buyer, 250) < price {
            a.add("The Treasury says no", -60);
        }
        a
    }
    /// What a licence is worth between these two, in millions.
    pub fn licence_price(
        &self,
        content: &Content,
        seller: &CountryId,
        buyer: &CountryId,
        t: &Tech,
    ) -> i64 {
        let points = self.research_cost(buyer, t).0 / 100 * i64::from(LICENCE_WORK) / 100;
        let share = (points / 45).max(2) as i32;
        self.bps(content, buyer, share)
            .min(self.bps(content, seller, share * 4))
            .max(1)
    }
    fn licence_check(
        &self,
        content: &Content,
        seller: &CountryId,
        buyer: &CountryId,
        t: &Tech,
    ) -> Result<(), String> {
        let n = &self.st().industry.nations;
        if !n[seller].research.known.contains(t.key) {
            return Err(format!("{} has not mastered it.", name(content, seller)));
        }
        if !self.open_tech(buyer, t) {
            let who = if buyer == &self.player {
                "You cannot".into()
            } else {
                format!("{} cannot", name(content, buyer))
            };
            return Err(format!("{who} make use of it yet."));
        }
        if let Some(d) = n[buyer].research.last_licence {
            let next = d.units() + LICENCE_GAP;
            if next > self.day.units() {
                return Err(format!(
                    "The last licence is still being unpacked. Free again on {}.",
                    spelled(CampaignDay::new(next))
                ));
            }
        }
        Ok(())
    }
    fn sign_licence(
        &mut self,
        content: &Content,
        seller: &CountryId,
        buyer: &CountryId,
        t: &'static Tech,
    ) {
        let price = self.licence_price(content, seller, buyer, t);
        let paid = self.strategy_spend(buyer, Account::External, price, "Licence bought", false);
        self.strategy_receive(seller, paid, "Licence sold");
        self.shift_work(buyer, t.key, LICENCE_WORK);
        let day = self.day;
        self.research_mut(buyer).last_licence = Some(day);
        self.st_mut().shift_opinion(seller, buyer, 2);
        let (s, b) = (name(content, seller), name(content, buyer));
        for id in [seller, buyer] {
            self.event(
                id,
                false,
                format!(
                    "{b} buys a licence for {} from {s}: {}.",
                    t.name,
                    money_text(paid)
                ),
            );
        }
    }
    fn joint_count(&self, id: &CountryId) -> usize {
        let labs = &self.st().industry.labs;
        labs.joint
            .iter()
            .filter(|j| j.partner(id).is_some())
            .count()
    }
    fn joint_check(
        &self,
        content: &Content,
        a: &CountryId,
        b: &CountryId,
        t: &Tech,
    ) -> Result<(), String> {
        for id in [a, b] {
            let me = id == &self.player;
            let who = if me { "You".into() } else { name(content, id) };
            if self.has_tech(id, t.key) {
                return Err(format!(
                    "{who} already master{} it.",
                    if me { "" } else { "s" }
                ));
            }
            if !self.open_tech(id, t) {
                return Err(format!("{who} cannot study it yet."));
            }
            if self.joint_count(id) >= MAX_JOINT {
                return Err(format!(
                    "{who} already share{} {MAX_JOINT} programmes.",
                    if me { "" } else { "s" }
                ));
            }
        }
        let labs = &self.st().industry.labs;
        if labs.joint.iter().any(|j| j.partner(a) == Some(b)) {
            return Err("One joint programme with each power at a time.".into());
        }
        if labs.joint_with(a, t.key).is_some() || labs.joint_with(b, t.key).is_some() {
            return Err("Someone else is already part of this work.".into());
        }
        Ok(())
    }
    fn sign_joint(&mut self, content: &Content, a: &CountryId, b: &CountryId, t: &'static Tech) {
        let since = self.day;
        self.st_mut().industry.labs.joint.push(JointProgramme {
            a: a.clone(),
            b: b.clone(),
            tech: t.key.into(),
            since,
        });
        self.st_mut().shift_opinion(a, b, 3);
        for id in [a, b] {
            let r = self.research_mut(id);
            if !r.active.iter().any(|x| x.tech == t.key) {
                r.queue.retain(|k| k != t.key);
                r.queue.insert(0, t.key.into());
            }
            self.start_planned(id);
            self.event(
                id,
                false,
                format!(
                    "{} and {} study {} together: −{JOINT_DISCOUNT}% of the work for both.",
                    name(content, a),
                    name(content, b),
                    t.name
                ),
            );
        }
    }
    fn partner_check(
        &self,
        content: &Content,
        lead: &CountryId,
        partner: &CountryId,
        p: &GreatProject,
    ) -> Result<(), String> {
        let r = &self.st().industry.nations[lead].research;
        let run = r
            .projects
            .iter()
            .find(|r| r.project == p.key)
            .ok_or("Begin the project first.")?;
        if !p.shared {
            return Err("This technology must be developed at home.".into());
        }
        if run.partner.is_some() {
            return Err("It already has a partner.".into());
        }
        if self.has_built(partner, p.key) {
            return Err(format!("{} already has one.", name(content, partner)));
        }
        if self.project_run(partner, p.key).is_some() {
            return Err(format!("{} is building its own.", name(content, partner)));
        }
        Ok(())
    }
    pub fn has_built(&self, id: &CountryId, key: &str) -> bool {
        self.national_industry(id)
            .is_some_and(|n| n.research.built.contains_key(key))
    }
    fn partner_view(
        &self,
        content: &Content,
        partner: &CountryId,
        lead: &CountryId,
        p: &GreatProject,
    ) -> Acceptance {
        let mut a = self.lab_trust(partner, lead, true, false);
        a.add("A share of the prestige", 12);
        if self.cash_reserve(content, partner, 250) < self.bps(content, partner, p.yearly) {
            a.add("The Treasury says no", -60);
        }
        a
    }

    // ---- Orders --------------------------------------------------------------------

    pub(super) fn lab_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &LabOrder,
    ) -> Result<Quote, String> {
        let market = &self.st().industry;
        let r = &market.nations[actor].research;
        let find = |key: &str| tech(key).ok_or("Unknown technology.");
        let mut q = Quote::default();
        match order {
            LabOrder::Plan { tech: key } => {
                let t = find(key)?;
                match self.tech_status(actor, t) {
                    TechStatus::Known => return Err("Already mastered.".into()),
                    TechStatus::Active(..) => return Err("Already under way.".into()),
                    TechStatus::Closed(why) => return Err(why),
                    _ => {}
                }
                if r.queue.iter().any(|k| k == key) {
                    return Err("Already in the plan.".into());
                }
                let path = tech_path(&r.known, t);
                for step in &path {
                    if let TechStatus::Closed(why) = self.tech_status(actor, step) {
                        return Err(format!("The way there needs {}. {why}", step.name));
                    }
                    if let Some(rival) = step.excludes
                        && (r.queue.iter().any(|k| k == rival)
                            || path.iter().any(|p| p.key == rival))
                    {
                        let rival = tech(rival).map_or("", |t| t.name);
                        return Err(format!(
                            "{rival} is in the plan and rules out {}. Take it out first.",
                            step.name
                        ));
                    }
                }
                let points: i64 = path.iter().map(|t| self.research_left(actor, t)).sum();
                let rate = self.research_rate(content, actor).0.max(1);
                q.days = Some((points / rate + 1).clamp(1, 20_000) as u32);
                q.lines.push(match path.len() {
                    1 => "Starts as soon as a team is free".into(),
                    n => format!("{n} technologies, one after another"),
                });
                for step in path.iter().take(7) {
                    if path.len() > 1 {
                        q.lines
                            .push(format!("{} ({})", step.name, step.branch.label()));
                    }
                }
                if path.len() > 7 {
                    q.lines.push(format!("and {} more", path.len() - 7));
                }
            }
            LabOrder::Unplan { tech: key } => {
                if !r.queue.iter().any(|k| k == key) {
                    return Err("It is not in the plan.".into());
                }
                q.lines
                    .push("Whatever needs it leaves the plan as well".into());
            }
            LabOrder::PlanFirst { tech: key } => {
                match r.queue.iter().position(|k| k == key) {
                    None => return Err("It is not in the plan.".into()),
                    Some(0) => return Err("Already first.".into()),
                    _ => {}
                }
                q.lines
                    .push("Moves to the front with whatever it needs".into());
            }
            LabOrder::ClearPlan => {
                if r.queue.is_empty() {
                    return Err("The plan is empty.".into());
                }
                q.lines.push("Running projects carry on".into());
            }
            LabOrder::SetFocus { focus } => {
                if r.focus == *focus {
                    return Err("This is the focus today.".into());
                }
                if let Some(c) = focus.climate()
                    && !self.climate_holds(actor, c)
                {
                    return Err(format!("Works only {}.", lower_first(&c.text())));
                }
                if let Some(d) = r.focus_since {
                    let free = d.units() + FOCUS_DAYS;
                    if free > self.day.units() {
                        return Err(format!(
                            "The research focus was changed recently. You can change it again on {}.",
                            spelled(CampaignDay::new(free))
                        ));
                    }
                }
                q.influence = FOCUS_INFLUENCE;
                q.lines = focus.lines();
                q.lines.push("Stands for at least two years".into());
            }
            LabOrder::StartProject { project: key } => {
                let p = project(key).ok_or("Unknown project.")?;
                self.project_terms(content, actor, p, &mut q)?;
            }
            LabOrder::AbandonProject { project: key } => {
                if !r.projects.iter().any(|x| &x.project == key) {
                    return Err("You do not lead that project.".into());
                }
                q.lines.push("The work and the money are lost".into());
                q.lines.push("−3 prestige".into());
            }
            LabOrder::InvitePartner {
                project: key,
                target,
            } => {
                self.lab_partner_check(content, actor, target)?;
                let p = project(key).ok_or("Unknown project.")?;
                self.partner_check(content, actor, target, p)?;
                q.influence = 8;
                q.lines
                    .push(format!("Each pays {PARTNER_SHARE}% of the yearly cost"));
                q.lines.push("The rest is finished a fifth sooner".into());
                q.lines.push("Both have it at the end".into());
                q.acceptance = Some(self.partner_view(content, target, actor, p));
            }
            LabOrder::AnswerMoment { moment, option } => {
                self.moment_terms(content, actor, *moment, *option, &mut q)?;
            }
            LabOrder::ProposeJoint { target, tech: key } => {
                self.lab_partner_check(content, actor, target)?;
                let t = find(key)?;
                self.joint_check(content, actor, target, t)?;
                q.influence = 8;
                q.lines.push(format!(
                    "−{JOINT_DISCOUNT}% of the work on {} for both",
                    t.name
                ));
                q.lines
                    .push("Whoever finishes first hands over 30% of the work".into());
                q.acceptance = Some(self.joint_view(target, actor, t));
            }
            LabOrder::EndJoint { target, tech: key } => {
                if market.labs.joint_with(actor, key) != Some(target) {
                    return Err("There is no such programme.".into());
                }
                q.lines
                    .push(format!("−6 opinion with {}", name(content, target)));
            }
            LabOrder::BuyLicence { target, tech: key } => {
                self.lab_partner_check(content, actor, target)?;
                let t = find(key)?;
                self.licence_check(content, target, actor, t)?;
                q.cash = Money(self.licence_price(content, target, actor, t));
                q.influence = 4;
                q.lines
                    .push(format!("{LICENCE_WORK}% of the work on {} at once", t.name));
                q.lines.push("Your own teams do the rest".into());
                q.lines.push("One licence every nine months".into());
                q.acceptance = Some(self.seller_view(target, actor, t));
            }
            LabOrder::SellLicence { target, tech: key } => {
                self.lab_partner_check(content, actor, target)?;
                let t = find(key)?;
                self.licence_check(content, actor, target, t)?;
                let price = self.licence_price(content, actor, target, t);
                q.influence = 4;
                q.lines
                    .push(format!("+{} to your Treasury", money_text(price)));
                q.lines.push(format!(
                    "{} does {LICENCE_WORK}% of the work in one step",
                    name(content, target)
                ));
                q.acceptance = Some(self.buyer_view(content, target, actor, price));
            }
            LabOrder::AnswerOffer { offer, accept } => {
                let o = market
                    .labs
                    .offers
                    .iter()
                    .find(|o| o.id == *offer && actor == &self.player)
                    .ok_or("That offer has gone.")?;
                if !accept {
                    q.lines.push("They will ask somebody else".into());
                    return Ok(q);
                }
                self.lab_partner_check(content, actor, &o.from)?;
                match &o.kind {
                    LabOfferKind::Joint { tech: key } => {
                        let t = find(key)?;
                        self.joint_check(content, actor, &o.from, t)?;
                        q.lines.push(format!(
                            "−{JOINT_DISCOUNT}% of the work on {} for both",
                            t.name
                        ));
                    }
                    LabOfferKind::Sell { tech: key } => {
                        let t = find(key)?;
                        self.licence_check(content, &o.from, actor, t)?;
                        q.cash = Money(self.licence_price(content, &o.from, actor, t));
                        q.lines
                            .push(format!("{LICENCE_WORK}% of the work on {} at once", t.name));
                    }
                    LabOfferKind::Buy { tech: key } => {
                        let t = find(key)?;
                        self.licence_check(content, actor, &o.from, t)?;
                        let price = self.licence_price(content, actor, &o.from, t);
                        q.lines
                            .push(format!("+{} to your Treasury", money_text(price)));
                        q.lines.push(format!(
                            "{} does {LICENCE_WORK}% of the work on {} in one step",
                            name(content, &o.from),
                            t.name
                        ));
                    }
                    LabOfferKind::Project { project: key } => {
                        let p = project(key).ok_or("Unknown project.")?;
                        self.partner_check(content, &o.from, actor, p)?;
                        q.lines.push(format!(
                            "Costs {} a year until it is finished",
                            money_text(self.bps(content, actor, p.yearly * PARTNER_SHARE / 100))
                        ));
                        for e in p.effects {
                            q.lines
                                .push(format!("Then {}", self.tech_effect_text(content, actor, e)));
                        }
                    }
                }
            }
            LabOrder::SetControl { target, on } => {
                if actor == target || !self.st().nations.contains_key(target) {
                    return Err("Choose another power.".into());
                }
                let them = name(content, target);
                if market.labs.controls(actor, target) == *on {
                    return Err("That is the rule today.".into());
                }
                if *on {
                    let state = self.st();
                    if state.has_pact(actor, target, Pact::Alliance)
                        || state.has_pact(actor, target, Pact::Trade)
                    {
                        return Err(format!(
                            "You have an agreement with {them}. End it before closing the laboratories."
                        ));
                    }
                    q.influence = 12;
                    q.lines.push(format!(
                        "{them} needs {CONTROL_BITE}% more work on computing, space and military technology you already know"
                    ));
                    q.lines
                        .push("No licences, joint programmes or shared projects".into());
                    q.lines.push(format!("−12 opinion with {them}"));
                    q.lines.push("+1 world tension".into());
                } else {
                    if self.technology_sanctioned(actor, target) {
                        return Err(format!(
                            "Your sanctions on {them} include technology. Change those instead."
                        ));
                    }
                    q.lines.push(format!("+4 opinion with {them}"));
                }
            }
        }
        Ok(q)
    }
    /// Apply a priced order and say what happened.
    pub(super) fn lab_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &LabOrder,
        quote: &Quote,
    ) -> Result<String, String> {
        let me = name(content, id);
        let title = |key: &str| tech(key).map_or("", |t| t.name);
        let agreed = quote.acceptance.as_ref().is_none_or(Acceptance::accepted);
        Ok(match order {
            LabOrder::Plan { tech: key } => {
                let t = tech(key).ok_or("Unknown technology.")?;
                let r = self.research_mut(id);
                let path = tech_path(&r.known, t);
                for step in path {
                    if !r.queue.iter().any(|k| k == step.key)
                        && !r.active.iter().any(|a| a.tech == step.key)
                    {
                        r.queue.push(step.key.into());
                    }
                }
                self.start_planned(id);
                format!("Research plan: the way to {}.", t.name)
            }
            LabOrder::Unplan { tech: key } => {
                self.drop_from_plan(id, key);
                format!("Out of the research plan: {}.", title(key))
            }
            LabOrder::PlanFirst { tech: key } => {
                let r = self.research_mut(id);
                let path = tech(key).map_or(vec![], |t| tech_path(&r.known, t));
                let front: Vec<String> = path
                    .iter()
                    .map(|t| t.key.to_string())
                    .filter(|k| r.queue.contains(k))
                    .collect();
                r.queue.retain(|k| !front.contains(k));
                r.queue.splice(0..0, front);
                self.start_planned(id);
                format!("First in the research plan: {}.", title(key))
            }
            LabOrder::ClearPlan => {
                self.research_mut(id).queue.clear();
                "The research plan is empty.".into()
            }
            LabOrder::SetFocus { focus } => {
                let day = self.day;
                let r = self.research_mut(id);
                r.focus = *focus;
                r.focus_since = Some(day);
                format!("Research focus: {}.", focus.label().to_lowercase())
            }
            LabOrder::StartProject { project: key } => {
                let p = project(key).ok_or("Unknown project.")?;
                self.begin_project(id, p);
                if id != &self.player {
                    let text = format!("{me} begins work on its {}.", p.name);
                    self.world_news(&[], &text);
                }
                format!("Work begins: {}.", p.name)
            }
            LabOrder::AbandonProject { project: key } => {
                self.stop_project(id, key);
                self.nation_mut(id).gain_prestige(-3);
                format!("Abandoned: {}.", project(key).map_or("", |p| p.name))
            }
            LabOrder::InvitePartner {
                project: key,
                target,
            } => {
                let p = project(key).ok_or("Unknown project.")?;
                let them = name(content, target);
                if target == &self.player {
                    let kind = LabOfferKind::Project {
                        project: key.clone(),
                    };
                    self.write_offer(content, id, kind);
                    return Ok(format!("{them} is asked to join the {}.", p.name));
                }
                if agreed {
                    self.join_project(id, target, key);
                    self.st_mut().shift_opinion(id, target, 4);
                    let text = format!("{me} and {them} build the {} together.", p.name);
                    self.world_news(&[id, target], &text);
                    return Ok(format!("{them} joins the {}.", p.name));
                }
                format!("{them} will not join the {}.", p.name)
            }
            LabOrder::AnswerMoment { option, .. } => {
                self.answer_moment(content, id, *option);
                return Ok(String::new());
            }
            LabOrder::ProposeJoint { target, tech: key } => {
                let t = tech(key).ok_or("Unknown technology.")?;
                let them = name(content, target);
                if target == &self.player {
                    let kind = LabOfferKind::Joint { tech: key.clone() };
                    self.write_offer(content, id, kind);
                    return Ok(format!("{them} is asked to share the work on {}.", t.name));
                }
                if agreed {
                    self.sign_joint(content, id, target, t);
                    return Ok(String::new());
                }
                format!("{them} prefers to study {} alone.", t.name)
            }
            LabOrder::EndJoint { target, tech: key } => {
                self.st_mut()
                    .industry
                    .labs
                    .joint
                    .retain(|j| &j.tech != key || j.partner(id) != Some(target));
                self.st_mut().shift_opinion(id, target, -6);
                format!(
                    "Joint work on {} with {} ends.",
                    title(key),
                    name(content, target)
                )
            }
            LabOrder::BuyLicence { target, tech: key } => {
                let t = tech(key).ok_or("Unknown technology.")?;
                if target == &self.player {
                    let kind = LabOfferKind::Buy { tech: key.clone() };
                    self.write_offer(content, id, kind);
                    return Ok(format!("A licence for {} is requested.", t.name));
                }
                if agreed {
                    self.sign_licence(content, target, id, t);
                    return Ok(String::new());
                }
                format!("{} will not sell {}.", name(content, target), t.name)
            }
            LabOrder::SellLicence { target, tech: key } => {
                let t = tech(key).ok_or("Unknown technology.")?;
                if target == &self.player {
                    let kind = LabOfferKind::Sell { tech: key.clone() };
                    self.write_offer(content, id, kind);
                    return Ok(format!("A licence for {} is offered.", t.name));
                }
                if agreed {
                    self.sign_licence(content, id, target, t);
                    return Ok(String::new());
                }
                format!("{} does not want {} today.", name(content, target), t.name)
            }
            LabOrder::AnswerOffer { offer, accept } => {
                let offers = &mut self.st_mut().industry.labs.offers;
                let at = offers
                    .iter()
                    .position(|o| o.id == *offer)
                    .ok_or("That offer has gone.")?;
                let o = offers.remove(at);
                let them = name(content, &o.from);
                if !accept {
                    self.st_mut().shift_opinion(id, &o.from, -1);
                    return Ok(format!("You decline the letter from {them}."));
                }
                match &o.kind {
                    LabOfferKind::Joint { tech: key } => {
                        let t = tech(key).ok_or("Unknown technology.")?;
                        self.sign_joint(content, &o.from, id, t);
                    }
                    LabOfferKind::Sell { tech: key } => {
                        let t = tech(key).ok_or("Unknown technology.")?;
                        self.sign_licence(content, &o.from, id, t);
                    }
                    LabOfferKind::Buy { tech: key } => {
                        let t = tech(key).ok_or("Unknown technology.")?;
                        self.sign_licence(content, id, &o.from, t);
                    }
                    LabOfferKind::Project { project: key } => {
                        self.join_project(&o.from, id, key);
                        self.st_mut().shift_opinion(id, &o.from, 4);
                        let p = project(key).ok_or("Unknown project.")?;
                        return Ok(format!("You join {them} in building the {}.", p.name));
                    }
                }
                return Ok(String::new());
            }
            LabOrder::SetControl { target, on } => {
                let them = name(content, target);
                let since = self.day;
                let labs = &mut self.st_mut().industry.labs;
                if *on {
                    labs.controls.push(TechControl {
                        owner: id.clone(),
                        target: target.clone(),
                        since,
                    });
                    labs.joint.retain(|j| j.partner(id) != Some(target));
                    self.st_mut().shift_opinion(id, target, -12);
                    self.shift_tension(1);
                    let text = format!("{me} closes its laboratories to {them}.");
                    self.world_news(&[id, target], &text);
                    return Ok(String::new());
                }
                labs.controls
                    .retain(|c| &c.owner != id || &c.target != target);
                self.st_mut().shift_opinion(id, target, 4);
                let text = format!("{me} lifts its technology controls on {them}.");
                self.world_news(&[id, target], &text);
                return Ok(String::new());
            }
        })
    }
    fn write_offer(&mut self, content: &Content, from: &CountryId, kind: LabOfferKind) {
        let expires = CampaignDay::new(self.day.units() + LAB_OFFER_DAYS);
        let id = self.st_mut().allocate();
        self.st_mut().industry.labs.offers.push(LabOffer {
            id,
            from: from.clone(),
            kind,
            expires,
        });
        let player = self.player.clone();
        let text = format!("{} writes to your laboratories.", name(content, from));
        self.event(&player, false, text);
    }
    /// Hundredths of a point still to do on a technology here.
    pub fn research_left(&self, id: &CountryId, t: &Tech) -> i64 {
        let need = self.research_cost(id, t).0;
        let done = self.national_industry(id).map_or(0, |n| {
            n.research
                .active
                .iter()
                .find(|a| a.tech == t.key)
                .map(|a| a.done)
                .or_else(|| n.research.shelved.get(t.key).copied())
                .unwrap_or(0)
        });
        (need - done).max(0)
    }
    pub(super) fn labs_valid(&self) -> bool {
        let state = self.st();
        let day = self.day;
        let known = |id: &CountryId| state.nations.contains_key(id);
        let labs = &state.industry.labs;
        let soon = |d: CampaignDay, span: u32| d > day && d.units() <= day.units() + span;
        labs.joint.iter().all(|j| {
            known(&j.a) && known(&j.b) && j.a != j.b && tech(&j.tech).is_some() && j.since <= day
        }) && labs
            .controls
            .iter()
            .all(|c| known(&c.owner) && known(&c.target) && c.owner != c.target && c.since <= day)
            && labs.offers.iter().all(|o| {
                known(&o.from)
                    && o.from != self.player
                    && o.id < state.next_id
                    && soon(o.expires, LAB_OFFER_DAYS)
                    && match &o.kind {
                        LabOfferKind::Project { project: key } => project(key).is_some(),
                        LabOfferKind::Joint { tech: key }
                        | LabOfferKind::Sell { tech: key }
                        | LabOfferKind::Buy { tech: key } => tech(key).is_some(),
                    }
            })
            && labs
                .first_built
                .iter()
                .all(|(k, c)| project(k).is_some() && known(c))
            && state.industry.nations.iter().all(|(id, n)| {
                let r = &n.research;
                r.built
                    .iter()
                    .all(|(k, d)| project(k).is_some() && *d <= day)
                    && r.projects.len() <= 2
                    && r.projects.iter().all(|p| {
                        project(&p.project).is_some()
                            && !r.built.contains_key(&p.project)
                            && (0..p.need).contains(&p.done)
                            && p.partner.as_ref().is_none_or(|c| known(c) && c != id)
                    })
                    && r.moment.as_ref().is_none_or(|m| {
                        m.id < state.next_id
                            && m.day <= day
                            && soon(m.expires, MOMENT_DAYS)
                            && (tech(&m.subject).is_some() || project(&m.subject).is_some())
                    })
                    && [r.focus_since, r.last_moment, r.last_licence]
                        .iter()
                        .flatten()
                        .all(|d| *d <= day)
            })
    }
}
fn lower_first(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map_or(String::new(), |c| c.to_lowercase().chain(chars).collect())
}
