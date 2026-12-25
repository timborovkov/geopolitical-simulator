//! Political culture: what a country is used to, and how it colours the views of groups.
//!
//! Culture belongs to institutions and shared experience, never to a people or a faith.
use super::*;

simple_enum!(
    /// One slow value of political culture.
    CultureAxis {
        Elections => "Habit of elections",
        Liberty => "Habit of free speech",
        Faith => "Weight of religion",
        Authority => "Trust in a strong hand",
        Crown => "Attachment to a monarchy",
        Autonomy => "Wish for self-government",
    }
);
impl CultureAxis {
    pub fn text(self) -> &'static str {
        match self {
            Self::Elections => "How used people are to choosing their government.",
            Self::Liberty => "How used people are to speaking, printing and living freely.",
            Self::Faith => "How much religion counts in daily and public life.",
            Self::Authority => "How readily people follow a leader who answers to nobody.",
            Self::Crown => "How many people would want or keep a king or queen.",
            Self::Autonomy => "How strongly regions want to decide for themselves.",
        }
    }
}
/// Values from 0 to 1000 in `CultureAxis::ALL` order.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(transparent)]
pub struct PoliticalCulture {
    pub values: [i32; 6],
}
/// The value at which a habit pulls in neither direction.
const INDIFFERENT: [i32; 6] = [250, 250, 500, 600, 500, 500];
/// How much each group cares about a value, in percent, in `GroupKind::ALL` order.
const CARE: [[i32; 6]; 8] = [
    [80, 60, 30, 60, 60, 40],
    [100, 70, 40, 60, 40, 40],
    [70, 40, 80, 80, 90, 80],
    [110, 110, 40, 70, 50, 50],
    [60, 40, 50, 100, 80, 40],
    [80, 50, 40, 90, 70, 40],
    [70, 50, 150, 90, 110, 50],
    [130, 140, 40, 60, 30, 70],
];
impl PoliticalCulture {
    pub fn value(&self, axis: CultureAxis) -> i32 {
        self.values[axis as usize]
    }
    /// How far a value stands from indifference. Somebody who never voted does not hate
    /// elections: missing habits count for half.
    fn lean(&self, i: usize) -> i32 {
        let gap = self.values[i] - INDIFFERENT[i];
        if i < 2 && gap < 0 { gap / 2 } else { gap }
    }
    /// What a group thinks of a law in such a country: its interest and what it is used to,
    /// in hundredths of a point.
    pub(in crate::strategy) fn opinion(&self, kind: GroupKind, law: Statute) -> i32 {
        law.stance(kind) * 100 + self.pull(&culture_weights(law), kind)
    }
    /// How culture moves a group towards something, in hundredths of a point.
    pub fn pull(&self, weights: &[i32; 6], kind: GroupKind) -> i32 {
        (0..6)
            .map(|i| weights[i] * self.lean(i) * CARE[kind as usize][i] / 600)
            .sum()
    }
}
/// Hundredths of a point to the nearest whole one.
pub(in crate::strategy) fn whole_points(v: i32) -> i32 {
    (v + 50 * v.signum()) / 100
}
/// What each law asks of political culture, in `CultureAxis::ALL` order.
pub(in crate::strategy) fn culture_weights(law: Statute) -> [i32; 6] {
    use Statute as S;
    match law {
        S::ParliamentaryRule => [2, 1, 0, -2, 0, 0],
        S::PresidentialRule => [2, 0, 0, 0, -1, 0],
        S::SemiPresidentialRule => [2, 0, 0, -1, -1, 0],
        S::OnePartyRule => [-3, -2, -1, 2, -1, -1],
        S::RoyalRule => [-3, -2, 1, 1, 3, 0],
        S::ClericalRule => [-2, -2, 3, 1, -1, 0],
        S::PersonalRule | S::MilitaryRule => [-3, -2, 0, 2, -1, -1],
        S::NoBallot => [-3, -1, 0, 2, 0, 0],
        S::ApprovedLists => [-2, -1, 0, 1, 0, 0],
        S::OpenBallot => [2, 1, 0, 0, 0, 0],
        S::ProportionalBallot => [2, 1, 0, -1, 0, 0],
        S::StatePress => [-1, -3, 0, 2, 0, 0],
        S::LicensedPress => [0, -2, 0, 1, 0, 0],
        S::FreePress => [1, 2, 0, -1, 0, 0],
        S::OpenRecords => [1, 2, 0, -1, 0, 0],
        S::SecretPolice => [-1, -3, 0, 2, 0, 0],
        S::Gendarmerie => [0, -1, 0, 1, 0, 0],
        S::CommunityPolicing => [0, 1, 0, -1, 0, 0],
        S::PoliticalArmy => [-2, -1, 0, 1, 0, 0],
        S::UnionsBanned => [-1, -2, 0, 1, 0, 0],
        S::OfficialUnions => [-1, -1, 0, 1, 0, 0],
        S::FreeUnions => [1, 1, 0, 0, 0, 0],
        S::FaithSchools => [0, 0, 2, 0, 0, 0],
        S::LoyalCourts => [-1, -2, 0, 2, 0, 0],
        S::IndependentCourts | S::ConstitutionalCourt => [1, 1, 0, -1, 0, 0],
        S::BulkCollection => [0, -2, 0, 2, 0, 0],
        S::WarrantOnly | S::DataRights => [0, 1, 0, -1, 0, 0],
        S::Guardianship => [0, -2, 2, 1, 0, 0],
        S::TraditionalFamily => [0, 0, 1, 1, 0, 0],
        S::EqualRights | S::FamilyLeave => [0, 1, -1, 0, 0, 0],
        S::CentralRule => [0, 0, 0, 1, 0, -3],
        S::AppointedGovernors => [-1, 0, 0, 1, 0, -2],
        S::ElectedCouncils => [1, 0, 0, 0, 0, 1],
        S::FederalStates => [0, 0, 0, -1, 0, 3],
        S::ExitPermits | S::ResidencePermits => [0, -1, 0, 1, 0, 0],
        S::NoDeparture | S::FixedResidence => [0, -3, 0, 2, 0, 0],
        S::PrisonLabour => [0, -1, 0, 1, 0, 0],
        S::BondedLabour | S::Serfdom => [0, -3, 0, 1, 0, 0],
        _ => [0; 6],
    }
}
/// The group that would lose or gain its hold on the state with a system of rule.
fn stake(kind: GroupKind, now: &Regime, next: &Regime) -> i32 {
    let (from, to) = (pillar(now), pillar(next));
    if from == to {
        0
    } else if from == Some(kind) {
        -2
    } else if to == Some(kind) {
        1
    } else {
        0
    }
}
impl World {
    /// What a group thinks of a law here, in hundredths of a point, before comparing it
    /// with the law in force. Each part is one the player can read.
    fn law_parts(&self, id: &CountryId, kind: GroupKind, law: Statute) -> [i32; 2] {
        let culture = self
            .basic_law(id)
            .map_or(0, |b| b.culture.pull(&culture_weights(law), kind));
        [law.stance(kind) * 100, culture]
    }
    /// Interest and culture together, in hundredths of a point.
    pub(in crate::strategy) fn law_taste(
        &self,
        id: &CountryId,
        kind: GroupKind,
        law: Statute,
    ) -> i32 {
        self.law_parts(id, kind, law).iter().sum()
    }
    /// How much better a group likes one law than another, in whole points.
    pub(in crate::strategy) fn law_gain(
        &self,
        id: &CountryId,
        kind: GroupKind,
        new: Statute,
        old: Statute,
    ) -> i32 {
        whole_points(self.law_taste(id, kind, new) - self.law_taste(id, kind, old))
    }
    /// What a part of society thinks of a law: the views of the interest groups its people
    /// lean towards, and its own needs, in hundredths of a point.
    pub(in crate::strategy) fn social_taste(
        &self,
        id: &CountryId,
        kind: SocialGroup,
        law: Statute,
    ) -> i32 {
        let shared: i32 = kind
            .leaning()
            .iter()
            .zip(GroupKind::ALL)
            .map(|(share, k)| *share as i32 * self.law_taste(id, *k, law))
            .sum();
        (shared / 100 + 100 * kind.own_taste(law)).clamp(-400, 400)
    }
    /// Why a group would welcome or oppose a law in place of the one in force, in hundredths
    /// of a point.
    pub fn law_view(&self, id: &CountryId, kind: GroupKind, law: Statute) -> Reasons {
        let p = self.polity(id);
        let now = p.law(law.category());
        let (new, old) = (self.law_parts(id, kind, law), self.law_parts(id, kind, now));
        let mut out: Reasons = vec![
            ("Interests".into(), new[0] - old[0]),
            ("Political culture".into(), new[1] - old[1]),
        ];
        if let Some(target) = law.regime() {
            out.push((
                "Hold on the state".into(),
                100 * stake(kind, &p.regime, &target),
            ));
            if target != p.regime {
                out.push(("Fear of upheaval".into(), -p.legitimacy.clamp(10, 80)));
            }
        }
        // Personal temper and hard times matter where the rules of the state are at stake.
        if culture_weights(law) != culture_weights(now) {
            self.present_parts(id, kind, &mut out);
        }
        out.retain(|(_, v)| *v != 0);
        out
    }
    /// The leader's temper and the state of the country.
    pub(in crate::strategy) fn present_parts(
        &self,
        id: &CountryId,
        kind: GroupKind,
        out: &mut Reasons,
    ) {
        let p = self.polity(id);
        let sum: i32 = out.iter().map(|(_, v)| v).sum();
        let temper = match p.group(kind).leader.quality {
            GroupTrait::Pragmatist if sum < 0 => 50,
            GroupTrait::Hardliner if sum < 0 => -50,
            GroupTrait::Firebrand if sum > 0 => 50,
            _ => 0,
        };
        out.push(("Their leader".into(), temper));
        if !p.governs(kind) {
            out.push((
                "The present order is failing".into(),
                (40 - p.legitimacy).clamp(0, 30) * 4,
            ));
        }
    }
    /// The same in whole points, from −3 to 3.
    pub(in crate::strategy) fn law_lean(
        &self,
        id: &CountryId,
        kind: GroupKind,
        law: Statute,
    ) -> i32 {
        let sum: i32 = self.law_view(id, kind, law).iter().map(|(_, v)| v).sum();
        whole_points(sum).clamp(-3, 3)
    }
    /// How far a group has gained or lost ways of life it knew when the campaign began.
    pub(in crate::strategy) fn custom_mood(&self, id: &CountryId, kind: GroupKind) -> i32 {
        let Some(b) = self.basic_law(id) else {
            return 0;
        };
        let p = self.polity(id);
        let sum: i32 = opening_laws_of(id)
            .into_iter()
            .map(|old| {
                let now = p.law(old.category());
                b.culture.pull(&culture_weights(now), kind)
                    - b.culture.pull(&culture_weights(old), kind)
            })
            .sum::<i32>()
            + b.culture
                .pull(&culture_weights(Statute::of_regime(&p.regime)), kind)
            - b.culture
                .pull(&culture_weights(Statute::of_regime(&b.origin)), kind);
        whole_points(sum * 3).clamp(-18, 9)
    }
    /// Why a group would welcome or oppose a change of one article, in hundredths of a point.
    pub fn provision_view(&self, id: &CountryId, kind: GroupKind, next: Provision) -> Reasons {
        let b = self.charter(id);
        let now = b.provision(next.article());
        let (n, o) = (next.definition(), now.definition());
        let k = kind as usize;
        let mut out: Reasons = vec![
            ("Interests".into(), 100 * (n.stances[k] - o.stances[k])),
            (
                "Political culture".into(),
                b.culture.pull(&n.weights, kind) - b.culture.pull(&o.weights, kind),
            ),
        ];
        self.present_parts(id, kind, &mut out);
        out.retain(|(_, v)| *v != 0);
        out
    }
    pub fn provision_lean(&self, id: &CountryId, kind: GroupKind, next: Provision) -> i32 {
        let sum: i32 = self
            .provision_view(id, kind, next)
            .iter()
            .map(|(_, v)| v)
            .sum();
        whole_points(sum).clamp(-3, 3)
    }
    /// Support across the country, from −300 to 300, weighted by strength.
    pub fn provision_backing(&self, id: &CountryId, next: Provision) -> i32 {
        GroupKind::ALL
            .iter()
            .map(|k| self.provision_lean(id, *k, next) * self.group_strength(id, *k))
            .sum()
    }
    /// What the present system teaches people to expect.
    fn culture_goal(&self, id: &CountryId) -> [i32; 6] {
        let p = self.polity(id);
        let b = self.charter(id);
        let elected = p.regime.competitive();
        let freedom = b.freedom();
        let elections = if elected { 650 + 3 * freedom } else { 80 };
        let liberty = 80 + freedom * 9;
        let faith = match b.provision(Article::Religion) {
            Provision::ReligiousLaw => 750,
            Provision::ReligionControlled => 250,
            _ => 380,
        };
        let c = &self.countries[id];
        // Disorder and want make people look for somebody who promises to end both.
        let trouble = p.unrest.max(0) * 4 + (45 - c.approval).max(0) * 6;
        let authority = 150 + (1000 - (elections + liberty) / 2).max(0) * 7 / 10 + trouble;
        let crown = if b.crowned() { 700 } else { 60 };
        let autonomy = match b.provision(Article::Territory) {
            Provision::FederalState => 700,
            Provision::DevolvedState => 550,
            _ => 300,
        };
        [elections, liberty, faith, authority, crown, autonomy]
    }
    /// A generation of thirty years closes about six tenths of the distance.
    pub(in crate::strategy) fn drift_culture(&mut self, id: &CountryId) {
        let goal = self.culture_goal(id);
        let month = self.day.units() / 30;
        let b = self.charter_mut(id);
        for (i, v) in b.culture.values.iter_mut().enumerate() {
            let gap = goal[i].clamp(0, 1000) - *v;
            // Religion and attachment to a crown change half as fast.
            let span = if i == 2 || i == 4 { 800 } else { 400 };
            // Whole steps spread over the months, so that small gaps close as well.
            let due = |m: u32| i64::from(gap.abs()) * i64::from(m) / i64::from(span);
            let step = due(month % span + 1) - due(month % span);
            *v = (*v + gap.signum() * step as i32).clamp(0, 1000);
        }
    }
}
