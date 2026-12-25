//! Large changes of the political order: prepared over years, carried by groups, resisted
//! by others, and decided once.
use super::*;

simple_enum!(
    /// What a government wants its country to become.
    Overhaul {
        Parliament => "Rule by parliament",
        Presidency => "Elected presidency",
        SharedRule => "President and parliament",
        CrownRestored => "Constitutional monarchy",
        CrownAbolished => "Republic instead of a crown",
        CrownRule => "Rule by the crown",
        ClergyRule => "Rule by the clergy",
        PartyRule => "One-party state",
        StrongRule => "Rule by one leader",
        ArmyRule => "Rule by the army",
        Federation => "Federation",
        Centralisation => "Unitary state",
        FirmHand => "Open market, limited freedoms",
    }
);
simple_enum!(
    /// How the change is finally made.
    OverhaulRoad { Lawful => "By agreement and vote", Force => "By force" }
);
simple_enum!(
    /// One piece of preparation; each can be done once.
    OverhaulStep {
        Campaign => "Public campaign",
        Placements => "Loyal people in key posts",
        Guarantees => "Guarantees for those who lose",
        RoundTable => "Round table with the groups",
    }
);
/// A change under preparation.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct OverhaulPlan {
    pub aim: Overhaul,
    /// From 0 to 1000.
    pub groundwork: i32,
    pub started: CampaignDay,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<OverhaulStep>,
    /// The decision, once the government has called for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launched: Option<OverhaulLaunch>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct OverhaulLaunch {
    pub road: OverhaulRoad,
    pub decided: CampaignDay,
}
/// What an aim changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverhaulGoal {
    pub regime: Option<Regime>,
    pub provisions: Vec<Provision>,
    pub laws: Vec<Statute>,
}
/// Everything a player should know before starting or launching.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverhaulOutlook {
    /// Hundredths by which each group welcomes or opposes the change.
    pub groups: Vec<(GroupKind, i32)>,
    /// Points of groundwork gained in a month.
    pub pace: Reasons,
    pub lawful: Reasons,
    pub force: Reasons,
    /// Change of opinion in each other country, if the change is lawful.
    pub abroad: Vec<(CountryId, i32)>,
    pub warnings: Vec<String>,
}
pub const LAWFUL_GROUNDWORK: i32 = 600;
pub const FORCE_GROUNDWORK: i32 = 350;
pub const OVERHAUL_REST_DAYS: u32 = 1825;
const VOTE_DAYS: u32 = 120;
const FORCE_DAYS: u32 = 7;

impl Overhaul {
    pub fn text(self) -> &'static str {
        match self {
            Self::Parliament => {
                "Voters elect a parliament, and the government needs its confidence."
            }
            Self::Presidency => "Voters elect a president who governs beside an elected congress.",
            Self::SharedRule => {
                "An elected president shares power with a government that answers to parliament."
            }
            Self::CrownRestored => "A monarch represents the state. An elected parliament governs.",
            Self::CrownAbolished => {
                "The monarchy ends. An elected or appointed president represents the state."
            }
            Self::CrownRule => {
                "The monarch governs and answers to no parliament. Free elections end."
            }
            Self::ClergyRule => {
                "Senior clergy decide who may stand for office and which laws are valid."
            }
            Self::PartyRule => {
                "One party holds the state. Other parties may not compete for power."
            }
            Self::StrongRule => {
                "One leader rules through loyal officials. Elections no longer decide anything."
            }
            Self::ArmyRule => "Officers dissolve the elected bodies and govern by order.",
            Self::Federation => "Regions receive their own governments, laws and taxes.",
            Self::Centralisation => "The capital takes back the powers of the regions.",
            Self::FirmHand => {
                "Trade and property stay open while press, assembly and privacy are restricted. Elections continue on unequal terms."
            }
        }
    }
    pub fn goal(self) -> OverhaulGoal {
        use Provision as P;
        let regime = match self {
            Self::Parliament | Self::CrownRestored => Some(Regime::Parliamentary),
            Self::Presidency => Some(Regime::Presidential),
            Self::SharedRule => Some(Regime::SemiPresidential),
            Self::CrownRule => Some(Regime::AbsoluteMonarchy),
            Self::ClergyRule => Some(Regime::Theocracy),
            Self::PartyRule => Some(Regime::SingleParty),
            Self::StrongRule => Some(Regime::Personalist),
            Self::ArmyRule => Some(Regime::Military),
            _ => None,
        };
        let provisions = match self {
            Self::CrownRestored => vec![P::ConstitutionalCrown],
            Self::CrownAbolished => vec![P::Republic],
            Self::Federation => vec![P::FederalState],
            Self::Centralisation => vec![P::UnitaryState],
            Self::FirmHand => vec![P::SpeechLimited, P::AssemblyLimited, P::PrivacyLimited],
            _ => vec![],
        };
        let laws = match self {
            Self::Federation => vec![Statute::FederalStates],
            Self::Centralisation => vec![Statute::AppointedGovernors],
            Self::FirmHand => vec![Statute::GuidedMarket, Statute::LicensedPress],
            _ => vec![],
        };
        OverhaulGoal {
            regime,
            provisions,
            laws,
        }
    }
    /// Whether the change opens (1) or closes (-1) the political system.
    pub(in crate::strategy) fn direction(self, now: &Regime) -> i32 {
        match self {
            Self::FirmHand => -1,
            _ => self.goal().regime.map_or(0, |r| {
                i32::from(r.competitive()) - i32::from(now.competitive())
            }),
        }
    }
}
fn sum(list: &Reasons) -> i32 {
    list.iter().map(|(_, v)| v).sum()
}
impl World {
    /// Whether the government prepares to open (1) or to close (−1) the political system.
    pub(in crate::strategy) fn overhaul_direction(&self, id: &CountryId) -> i32 {
        self.basic_law(id)
            .and_then(|b| b.overhaul.as_ref())
            .map_or(0, |o| o.aim.direction(&self.polity(id).regime))
    }
    /// Freedoms people have, by article and by law, from 0 to 12: today and when the
    /// campaign began. A closed state that grants them one by one makes a change of system
    /// less frightening.
    pub fn freedoms_granted(&self, id: &CountryId) -> (i32, i32) {
        use Statute as S;
        let count = |b: &BasicLaw, laws: &[Statute]| {
            let rights = [
                Provision::SpeechDenied,
                Provision::AssemblyDenied,
                Provision::BeliefDenied,
                Provision::EqualityDenied,
                Provision::TrialDenied,
                Provision::PrivacyDenied,
            ];
            let missing = laws.iter().filter(|l| {
                matches!(
                    l,
                    S::StatePress
                        | S::NoBallot
                        | S::LoyalCourts
                        | S::SecretPolice
                        | S::UnionsBanned
                        | S::OfficialUnions
                        | S::CentralRule
                        | S::AppointedGovernors
                )
            });
            let missing = missing.count() + rights.iter().filter(|r| b.has(**r)).count();
            12 - missing as i32
        };
        let b = self.charter(id);
        let laws: Vec<Statute> = self.polity(id).statutes().collect();
        let first = BasicLaw::opening(id, &b.origin);
        (count(b, &laws), count(&first, &opening_laws_of(id)))
    }
    /// How far attachment to the monarchy speaks for a new crown (above 0) or against the
    /// end of the present one (below 0).
    fn royal_feeling(&self, id: &CountryId, aim: Overhaul) -> i32 {
        let loyal = self.charter(id).culture.value(CultureAxis::Crown);
        match aim {
            Overhaul::CrownAbolished => (300 - loyal).min(0),
            Overhaul::CrownRestored | Overhaul::CrownRule => (loyal - 500).min(300),
            _ => 0,
        }
    }
    /// Why an aim makes no sense for this country today.
    pub fn overhaul_bar(&self, id: &CountryId, aim: Overhaul) -> Result<(), String> {
        let b = self.charter(id);
        let p = self.polity(id);
        let elected = p.regime.competitive();
        let goal = aim.goal();
        let done = match aim {
            Overhaul::CrownRestored => b.has(Provision::ConstitutionalCrown),
            Overhaul::CrownAbolished => !b.crowned(),
            _ => {
                goal.regime.as_ref().is_none_or(|r| *r == p.regime)
                    && goal.provisions.iter().all(|x| b.has(*x))
            }
        };
        if done {
            return Err("The country is already governed this way.".into());
        }
        match aim {
            Overhaul::CrownAbolished if !elected => Err(
                "The monarch governs. Move to rule by parliament or a president instead.".into(),
            ),
            Overhaul::FirmHand if !elected => {
                Err("This needs an elected government to begin with.".into())
            }
            Overhaul::Federation | Overhaul::Centralisation
                if goal.laws.iter().any(|l| l.suits(&p.regime).is_err()) =>
            {
                Err("The present system of rule does not allow it.".into())
            }
            _ => Ok(()),
        }
    }
    /// How a group sees the whole change, reason by reason, in hundredths of a point.
    pub fn overhaul_parts(&self, id: &CountryId, kind: GroupKind, aim: Overhaul) -> Reasons {
        let goal = aim.goal();
        let now = self.polity(id).regime.clone();
        let mut parts: Vec<Reasons> = vec![];
        if let Some(r) = goal.regime.filter(|r| *r != now) {
            parts.push(self.law_view(id, kind, Statute::of_regime(&r)));
        }
        for x in goal.provisions {
            if !self.charter(id).has(x) {
                parts.push(self.provision_view(id, kind, x));
            }
        }
        // The strongest part counts in full, the rest by half.
        parts.sort_by_key(|list| std::cmp::Reverse(sum(list).abs()));
        let mut out: BTreeMap<String, i32> = BTreeMap::new();
        for (n, list) in parts.into_iter().enumerate() {
            for (label, v) in list {
                *out.entry(label).or_default() += if n == 0 { v } else { v / 2 };
            }
        }
        let mood = self.polity(id).group(kind).mood;
        let mut add = |label: &str, v: i32| {
            *out.entry(label.into()).or_default() += v;
        };
        add("Trust in this government", (mood - 50).max(0) * 3);
        if aim.direction(&now) > 0 {
            let (now, first) = self.freedoms_granted(id);
            add(
                "Reforms people already live with",
                35 * (now - first).max(0),
            );
        }
        if aim.direction(&now) < 0 {
            // Only when the state visibly breaks down do people trade freedom for order.
            let p = self.polity(id);
            let fear = 4 * (40 - p.legitimacy).max(0) + 3 * (p.unrest - 50).max(0);
            let share = if kind == GroupKind::Civic { 2 } else { 1 };
            add("Fear of disorder", fear.min(120) / share);
        }
        if let Some(plan) = self.charter(id).overhaul.as_ref().filter(|o| o.aim == aim) {
            // What has been discussed for years frightens fewer people.
            add("Years of debate", plan.groundwork / 10);
            if pillar(&self.polity(id).regime) == Some(kind)
                && plan.steps.contains(&OverhaulStep::Guarantees)
            {
                add("Guarantees", 90);
            }
            if kind == GroupKind::Security && plan.steps.contains(&OverhaulStep::Placements) {
                add("Loyal people in key posts", 60);
            }
        }
        out.into_iter().filter(|(_, v)| *v != 0).collect()
    }
    pub fn overhaul_view(&self, id: &CountryId, kind: GroupKind, aim: Overhaul) -> i32 {
        sum(&self.overhaul_parts(id, kind, aim)).clamp(-600, 600)
    }
    /// The open system of rule a closed state prepares, if it does.
    pub(in crate::strategy) fn prepared_opening(&self, id: &CountryId) -> Option<Regime> {
        let aim = self.basic_law(id)?.overhaul.as_ref()?.aim;
        (aim.direction(&self.polity(id).regime) > 0).then(|| aim.goal().regime)?
    }
    /// Whether a group is against the change the government prepares.
    pub(in crate::strategy) fn resists_overhaul(&self, id: &CountryId, kind: GroupKind) -> bool {
        self.basic_law(id)
            .and_then(|b| b.overhaul.as_ref())
            .is_some_and(|o| self.overhaul_view(id, kind, o.aim) < 0)
    }
    /// The government has fallen: its plan goes with it if the victors opposed the change.
    pub(in crate::strategy) fn abandon_overhaul(&mut self, id: &CountryId, victor: GroupKind) {
        if self.resists_overhaul(id, victor) {
            self.charter_mut(id).overhaul = None;
            self.set_politics_cooldown(id, OVERHAUL_KEY.into(), OVERHAUL_REST_DAYS);
            self.note_constitution(
                id,
                "The government falls, and its plans for the state are dropped.".into(),
            );
        }
    }
    /// Support across the country, from −300 to 300.
    pub fn overhaul_backing(&self, id: &CountryId, aim: Overhaul) -> i32 {
        GroupKind::ALL
            .iter()
            .map(|k| self.overhaul_view(id, *k, aim).clamp(-300, 300) * self.group_strength(id, *k))
            .sum::<i32>()
            / 100
    }
    /// How much closer a month of work brings the change.
    pub fn overhaul_pace(&self, id: &CountryId, aim: Overhaul) -> Reasons {
        let b = self.charter(id);
        let p = self.polity(id);
        let backing = self.overhaul_backing(id, aim);
        let way = aim.direction(&p.regime);
        let mut out: Reasons = vec![
            ("Steady preparation".into(), 14),
            ("What the groups want".into(), (backing / 10).clamp(-14, 20)),
            (
                "Officials able to prepare it".into(),
                (b.capacity.officials - 300) / 100,
            ),
        ];
        if p.legitimacy < 40 {
            out.push((
                "The present order is failing".into(),
                (40 - p.legitimacy) / 3,
            ));
        }
        if way < 0 {
            out.push((
                "Courts and press watch closely".into(),
                -(b.capacity.courts / 120 + b.freedom() / 14),
            ));
        }
        out.push((
            "Attachment to the monarchy".into(),
            self.royal_feeling(id, aim) / 60,
        ));
        if way > 0 {
            let hold = pillar(&p.regime).map_or(0, |k| self.overhaul_view(id, k, aim).min(0));
            out.push(("Those in power delay it".into(), (hold / 40).max(-8)));
        }
        if let Some(plan) = b.overhaul.as_ref().filter(|o| o.aim == aim)
            && !plan.steps.is_empty()
        {
            out.push(("Steps already taken".into(), 3 * plan.steps.len() as i32));
        }
        out.retain(|(_, v)| *v != 0);
        out
    }
    /// Chance that the decisive day goes the government's way.
    pub fn overhaul_odds(&self, id: &CountryId, aim: Overhaul, road: OverhaulRoad) -> Reasons {
        let b = self.charter(id);
        let p = self.polity(id);
        let c = &self.countries[id];
        let plan = b.overhaul.as_ref().filter(|o| o.aim == aim);
        let ground = plan.map_or(0, |o| o.groundwork);
        let step = |s| plan.is_some_and(|o| o.steps.contains(&s));
        let backing = self.overhaul_backing(id, aim);
        let way = aim.direction(&p.regime);
        // Under a firm hand people go on voting, so fewer of them see what is at stake.
        let seen = if aim == Overhaul::FirmHand { 2 } else { 3 };
        let habit = b.culture.value(CultureAxis::Elections);
        let mut out: Reasons = vec![];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                out.push((label.into(), v));
            }
        };
        if road == OverhaulRoad::Lawful {
            add("An open question", 25);
            add("Groundwork", ground / 40);
            add("What the groups want", (backing / 4).clamp(-50, 45));
            add("Popularity of the government", (c.approval - 50) / 3);
            let royal = self.royal_feeling(id, aim);
            add("Attachment to the monarchy", royal / 14);
            if aim == Overhaul::CrownAbolished && royal <= -150 {
                add("Campaign for the monarchy", -6);
            }
            if b.has(Provision::TwoThirdsRegions) {
                add("Most regions must agree", -10);
            }
            if way < 0 {
                add(
                    "Voters used to choosing",
                    -(habit - 350).max(0) / 15 * seen / 3,
                );
                add("Strength of the courts", -b.capacity.courts / 50);
            }
            let hold = pillar(&p.regime)
                .filter(|_| way > 0)
                .map_or(0, |k| self.overhaul_view(id, k, aim).min(0));
            let eased = if step(OverhaulStep::Guarantees) { 2 } else { 1 };
            add("Those in power fear for themselves", hold / 14 / eased);
            if step(OverhaulStep::Campaign) {
                add("Public campaign", 6);
            }
            if step(OverhaulStep::RoundTable) {
                add("Agreed at the round table", 10);
            }
        } else {
            let officers = p.group(GroupKind::Security);
            add("Surprise", 15);
            add("Groundwork", ground / 40);
            add("Officers", (officers.mood - 50) / 2);
            add(
                "What officers think of the change",
                self.overhaul_view(id, GroupKind::Security, aim)
                    .clamp(-300, 300)
                    / 20,
            );
            add("What the groups want", (backing / 6).clamp(-35, 25));
            add("Strength of the courts", -b.capacity.courts / 30);
            add(
                "Voters used to choosing",
                -(habit - 250).max(0) / 18 * seen / 3,
            );
            add("Disorder in the streets", (p.unrest - 40).max(0) / 5);
            if step(OverhaulStep::Placements) {
                add("Loyal people in key posts", 15);
            }
        }
        out
    }
    pub fn overhaul_chance(&self, id: &CountryId, aim: Overhaul, road: OverhaulRoad) -> i32 {
        sum(&self.overhaul_odds(id, aim, road)).clamp(1, 95)
    }
    /// How each other government would take the change.
    pub fn overhaul_abroad(
        &self,
        id: &CountryId,
        aim: Overhaul,
        road: OverhaulRoad,
    ) -> Vec<(CountryId, i32)> {
        let way = aim.direction(&self.polity(id).regime);
        let forced = road == OverhaulRoad::Force;
        self.st()
            .politics
            .countries
            .iter()
            .filter(|(c, _)| *c != id)
            .map(|(c, p)| {
                let v = if p.regime.competitive() {
                    let firm = aim == Overhaul::FirmHand;
                    let taste = match way {
                        1 => 14,
                        -1 if firm => -8,
                        -1 => -20,
                        _ => 0,
                    };
                    taste - if forced { 10 } else { 0 }
                } else {
                    // Closed systems dislike the example of an open one next door.
                    -4 * way.max(0)
                };
                (c.clone(), v)
            })
            .filter(|(_, v)| *v != 0)
            .collect()
    }
    pub fn overhaul_outlook(
        &self,
        content: &Content,
        id: &CountryId,
        aim: Overhaul,
    ) -> OverhaulOutlook {
        let regime = &self.polity(id).regime;
        let way = aim.direction(regime);
        let mut warnings = vec![];
        if way < 0 {
            let clubs: Vec<String> = self
                .st()
                .statecraft
                .orgs
                .list
                .iter()
                .filter(|o| {
                    o.conditions.contains(&OrgCondition::OpenGovernment)
                        && o.members.iter().any(|m| m.code == id.0)
                })
                .map(|o| o.name.clone())
                .collect();
            if !clubs.is_empty() && aim != Overhaul::FirmHand {
                warnings.push(format!(
                    "These organisations suspend members without contested elections: {}",
                    clubs.join(", ")
                ));
            }
            warnings.push("Elected governments may answer with sanctions".into());
            warnings.push("Educated people and investors lose confidence for years".into());
        } else if way > 0 {
            warnings.push("The first years bring disorder and weaker administration".into());
            warnings.push("The government can lose the first free election".into());
            let aid: i64 = self.opening_aid(content, id).iter().map(|(_, v)| v).sum();
            if aid > 0 {
                warnings.push(format!("Elected governments offer aid of ${aid}m"));
            }
        }
        warnings.push(format!(
            "A failed attempt rules out another for {} years",
            OVERHAUL_REST_DAYS / 365
        ));
        OverhaulOutlook {
            groups: GroupKind::ALL
                .iter()
                .map(|k| (*k, self.overhaul_view(id, *k, aim)))
                .collect(),
            pace: self.overhaul_pace(id, aim),
            lawful: self.overhaul_odds(id, aim, OverhaulRoad::Lawful),
            force: self.overhaul_odds(id, aim, OverhaulRoad::Force),
            abroad: self.overhaul_abroad(id, aim, OverhaulRoad::Lawful),
            warnings,
        }
    }
    /// What richer elected governments pay to a country that opens, in millions.
    fn opening_aid(&self, content: &Content, id: &CountryId) -> Vec<(CountryId, i64)> {
        let gdp = |c: &CountryId| content.country(c).map_or(0, |d| d.gdp.units());
        let need = gdp(id) / 200;
        let donors: Vec<(CountryId, i64)> = self
            .st()
            .politics
            .countries
            .iter()
            .filter(|(c, p)| {
                *c != id
                    && p.regime.competitive()
                    && gdp(c) > 2 * gdp(id)
                    && self.st().opinion(c, id) > -20
            })
            .map(|(c, _)| (c.clone(), gdp(c)))
            .collect();
        let all: i64 = donors.iter().map(|(_, g)| g).sum::<i64>().max(1);
        donors
            .into_iter()
            .map(|(c, g)| {
                let share = (need * g / all).min(g / 5000);
                let cash = self.countries[&c].available_cash().0.max(0);
                (c, share.min(cash / 20))
            })
            .filter(|(_, v)| *v > 0)
            .collect()
    }
    pub(in crate::strategy) fn overhaul_monthly(&mut self, id: &CountryId) {
        let Some(plan) = self.charter(id).overhaul.clone() else {
            return;
        };
        if plan.launched.is_some() {
            return;
        }
        if self.overhaul_bar(id, plan.aim).is_err() {
            self.charter_mut(id).overhaul = None;
            return;
        }
        let pace = sum(&self.overhaul_pace(id, plan.aim)).clamp(-25, 40);
        let o = self.charter_mut(id).overhaul.as_mut().expect("plan");
        o.groundwork = (o.groundwork + pace).clamp(0, 1000);
        // Loyal appointees replace independent judges as posts fall vacant.
        if o.steps.contains(&OverhaulStep::Placements)
            && plan.aim.direction(&self.polity(id).regime) < 0
        {
            let c = &mut self.charter_mut(id).capacity;
            c.courts = (c.courts - 5).max(150);
        }
        // Nothing of this size stays hidden, and those who would lose organise first.
        // Early steps look harmless to most; the closer the change, the louder the answer.
        let ground = self.charter(id).overhaul.as_ref().expect("plan").groundwork;
        let alarm = 400 + ground * 6 / 10;
        let mut against = 0;
        for k in GroupKind::ALL {
            let view = self.overhaul_view(id, *k, plan.aim);
            if view <= -100 {
                against += self.group_strength(id, *k);
                let by = (view / 40).max(-10) * alarm / 1000;
                self.group_remember(
                    id,
                    MemoryTopic::Group(*k),
                    by,
                    180,
                    "Plans to change the state",
                );
            }
        }
        if against >= 25 {
            self.group_remember(
                id,
                MemoryTopic::Unrest,
                against / 7 * alarm / 1000,
                90,
                "Protest against a new order",
            );
        }
    }
    pub(in crate::strategy) fn step_overhaul(&mut self, content: &Content, id: &CountryId) {
        let Some(plan) = self.charter(id).overhaul.clone() else {
            return;
        };
        let Some(launch) = plan.launched.filter(|l| l.decided <= self.day) else {
            return;
        };
        let p = self.polity(id);
        if p.transition.is_some()
            || p.upheaval.is_some()
            || self.overhaul_bar(id, plan.aim).is_err()
        {
            self.charter_mut(id).overhaul = None;
            return;
        }
        let odds = self.overhaul_chance(id, plan.aim, launch.road);
        let won = self.roll(&format!("overhaul:{}", id.0), 100) < odds;
        if won {
            self.win_overhaul(content, id, plan.aim, launch.road);
        } else {
            self.lose_overhaul(content, id, plan.aim, launch.road);
        }
    }
    fn win_overhaul(
        &mut self,
        content: &Content,
        id: &CountryId,
        aim: Overhaul,
        road: OverhaulRoad,
    ) {
        let place = super::super::views::name(content, id);
        let way = aim.direction(&self.polity(id).regime);
        let forced = road == OverhaulRoad::Force;
        let goal = aim.goal();
        for (c, v) in self.overhaul_abroad(id, aim, road) {
            self.st_mut().shift_opinion(id, &c, v);
        }
        for k in GroupKind::ALL {
            let view = self.overhaul_view(id, *k, aim);
            let by = (view / 25).clamp(-20, 12);
            self.group_remember(id, MemoryTopic::Group(*k), by, 1825, aim.label());
        }
        if way > 0 {
            for (c, v) in self.opening_aid(content, id) {
                let paid =
                    self.strategy_spend(&c, Account::External, v, "Aid to a new democracy", false);
                self.strategy_receive(id, paid, "Aid for the new constitution");
            }
            self.group_remember(
                id,
                MemoryTopic::Unrest,
                10,
                730,
                "Old powers resist the new order",
            );
        }
        let b = self.charter_mut(id);
        b.overhaul = None;
        b.capacity.officials = (b.capacity.officials - 30 * way.abs()).max(0);
        if way < 0 {
            b.capacity.courts = (b.capacity.courts - 120).max(0);
            b.capacity.honesty = (b.capacity.honesty - 40).max(0);
        }
        if forced {
            self.group_remember(
                id,
                MemoryTopic::Legitimacy,
                -15,
                1460,
                "Power taken by force",
            );
            self.group_remember(id, MemoryTopic::Unrest, 16, 730, "Power taken by force");
        }
        let text = format!(
            "{} is decided {}.",
            aim.label(),
            if forced { "by force" } else { "by a vote" }
        );
        self.note_constitution(id, text.clone());
        self.record_politics(id, true, text);
        self.world_politics(
            id,
            &format!(
                "{place} changes its political order: {}.",
                aim.label().to_lowercase()
            ),
        );
        let now = self.polity(id).regime.clone();
        if let Some(target) = goal.regime.filter(|r| *r != now) {
            let leader = GroupKind::ALL
                .iter()
                .copied()
                .filter(|k| !forced || *k != GroupKind::Civic)
                .max_by_key(|k| self.overhaul_view(id, *k, aim) * self.group_strength(id, *k))
                .expect("a group");
            let since = self.day;
            self.charter_mut(id).promised = goal.provisions;
            self.polity_mut(id).transition = Some(Transition {
                target,
                cause: if forced {
                    TransitionCause::Coup
                } else {
                    TransitionCause::Settlement
                },
                leader,
                since,
            });
        } else {
            for x in goal.provisions {
                self.write_provision(content, id, x);
            }
            for law in goal.laws {
                let p = self.polity(id);
                if law.suits(&p.regime).is_ok()
                    && p.law(law.category()) != law
                    && self.law_conflict(id, law).is_none()
                {
                    self.install_law(id, law, vec![]);
                }
            }
            self.fit_laws(id);
        }
        self.refresh_effects(content, id);
    }
    fn lose_overhaul(
        &mut self,
        content: &Content,
        id: &CountryId,
        aim: Overhaul,
        road: OverhaulRoad,
    ) {
        self.charter_mut(id).overhaul = None;
        self.set_politics_cooldown(id, OVERHAUL_KEY.into(), OVERHAUL_REST_DAYS);
        let place = super::super::views::name(content, id);
        let text = if road == OverhaulRoad::Lawful {
            self.group_remember(
                id,
                MemoryTopic::Legitimacy,
                -12,
                1095,
                "A new order was rejected",
            );
            self.shift_approval(id, -6);
            format!("{} is rejected in the vote.", aim.label())
        } else {
            let why = "A failed seizure of power";
            self.group_remember(id, MemoryTopic::Legitimacy, -28, 1460, why);
            self.group_remember(id, MemoryTopic::Unrest, 26, 540, why);
            self.group_remember(id, MemoryTopic::Loyalty, -25, 1095, why);
            self.shift_approval(id, -15);
            self.world_opinion(id, -8);
            format!(
                "The attempt to impose {} fails. Units and officials refuse their orders.",
                aim.label().to_lowercase()
            )
        };
        if self.polity(id).regime.competitive() {
            self.call_early_election(id);
        }
        self.note_constitution(id, text.clone());
        self.record_politics(id, true, text.clone());
        self.world_politics(id, &format!("{place}: {text}"));
    }
    pub(in crate::strategy) fn launch_overhaul(&mut self, id: &CountryId, road: OverhaulRoad) {
        let days = overhaul_days(road);
        let decided = CampaignDay::new(self.day.units() + days);
        let o = self.charter_mut(id).overhaul.as_mut().expect("plan");
        o.launched = Some(OverhaulLaunch { road, decided });
        let text = format!(
            "{}: the decision falls on {}.",
            o.aim.label(),
            spelled(decided)
        );
        self.record_politics(id, true, text);
    }
}
pub(in crate::strategy) const OVERHAUL_KEY: &str = "overhaul";
pub(in crate::strategy) fn overhaul_days(road: OverhaulRoad) -> u32 {
    match road {
        OverhaulRoad::Lawful => VOTE_DAYS,
        OverhaulRoad::Force => FORCE_DAYS,
    }
}
