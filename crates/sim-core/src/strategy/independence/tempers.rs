//! What makes one campaign differ from another: who leads a movement, which line a
//! government takes, and the tide of opinion. All of it follows from the seed and the
//! campaign's own events. A clear policy weighs more than any of them.
use super::*;

simple_enum!(
    /// The character of those who lead a movement at present.
    SelfRuleTemper {
        Patient => "Patient leaders",
        Bargaining => "Leaders who bargain",
        Uncompromising => "Uncompromising leaders",
    }
);
/// How far the tide of opinion moves support at most, in percent points.
pub const SELF_RULE_TIDE: i32 = 12;
/// How far a head of government's own view moves the line, either way.
const OWN_VIEW: i32 = 22;

pub(super) fn plain_temper() -> SelfRuleTemper {
    SelfRuleTemper::Bargaining
}
impl SelfRuleTemper {
    /// Refusals of a demand after which they ask for more.
    pub fn refusals(self) -> i32 {
        match self {
            Self::Patient => 3,
            Self::Bargaining => 2,
            Self::Uncompromising => 1,
        }
    }
    /// Strength at which they put a demand to the government.
    pub fn asks_from(self) -> i32 {
        SELF_RULE_ASKS
            + match self {
                Self::Patient => 4,
                Self::Bargaining => 0,
                Self::Uncompromising => -6,
            }
    }
    /// Strength at which some of them turn to arms once the lawful way is closed.
    pub fn arms_from(self) -> i32 {
        match self {
            Self::Patient => 45,
            Self::Bargaining => 28,
            Self::Uncompromising => 16,
        }
    }
    /// Percent for leaving that a good campaign must promise before they call a vote.
    pub(super) fn dares(self) -> i32 {
        match self {
            Self::Patient => 65,
            Self::Bargaining => 55,
            Self::Uncompromising => 48,
        }
    }
    /// Percent chance a month that a strong movement asks for more than it has got.
    pub(super) fn hungry(self) -> i32 {
        match self {
            Self::Patient => 1,
            Self::Bargaining => 2,
            Self::Uncompromising => 5,
        }
    }
}
impl World {
    /// A draw that stays the same for as long as its key does.
    pub(in crate::strategy) fn lasting_roll(&self, key: &str, n: u64) -> i32 {
        let h = crate::stable_hash(format!("{}:lasting:{key}", self.seed).as_bytes());
        let mixed = (h ^ (h >> 29)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        i32::try_from((mixed >> 33) % n.max(1)).unwrap_or(0)
    }
    pub(super) fn choose_temper(&self, m: &SelfRuleMovement) -> (SelfRuleTemper, CampaignDay) {
        let key = format!("{}:{}", m.country.0, m.people.id());
        let draw = self.roll(&format!("temper:{key}"), 100);
        // Prison and refusal discredit those who wanted to talk.
        let anger = m.memory / 5
            + if m.policy == SelfRulePolicy::Suppressed {
                15
            } else {
                0
            };
        let temper = if draw < 40 - anger {
            SelfRuleTemper::Patient
        } else if draw < 78 - anger {
            SelfRuleTemper::Bargaining
        } else {
            SelfRuleTemper::Uncompromising
        };
        let years = 1440 + 30 * self.roll(&format!("term:{key}"), 85) as u32;
        (temper, CampaignDay::new(self.day.units() + years))
    }
    /// New leaders and the slow tide of opinion.
    pub(super) fn step_temper(&mut self, content: &Content, id: u64) {
        let day = self.day;
        let Some(m) = self.ind().movement(id).cloned() else {
            return;
        };
        if (day.units() / 30).is_multiple_of(6) {
            let pull = -m.tide.signum() * i32::from(m.tide.abs() >= SELF_RULE_TIDE * 2 / 3);
            let step = self.roll(&format!("tide:{id}"), 7) - 3 + pull;
            if let Some(m) = self.self_rule_mut(id) {
                m.tide = (m.tide + step).clamp(-SELF_RULE_TIDE, SELF_RULE_TIDE);
            }
        }
        if m.leads_until > day {
            return;
        }
        let (temper, until) = self.choose_temper(&m);
        if let Some(m) = self.self_rule_mut(id) {
            m.temper = temper;
            m.leads_until = until;
        }
        if temper != m.temper {
            let text = format!(
                "The {} in {} has new leaders: {}.",
                m.phrase(),
                name(content, &m.country),
                match temper {
                    SelfRuleTemper::Patient => "they count on time and persuasion",
                    SelfRuleTemper::Bargaining => "they look for a deal",
                    SelfRuleTemper::Uncompromising => "they want no more delays",
                }
            );
            self.note_self_rule(&m, &text);
            self.event(&m.country.clone(), false, text);
        }
    }
    /// How hard a government is on movements at home, by cause. Above zero it refuses and
    /// polices, below zero it listens.
    pub fn self_rule_line(&self, content: &Content, id: &CountryId) -> Vec<(String, i32)> {
        let polity = self.polity(id);
        let open = polity.regime.competitive();
        let mut out = vec![];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                out.push((label.to_string(), v));
            }
        };
        add("Temper of the state", self.assertiveness(content, id) / 2);
        add("Answers to nobody", if open { 0 } else { 30 });
        // A country used to self-governing regions listens to them when it is governed by
        // consent.
        let regions = (self.charter(id).culture.value(CultureAxis::Autonomy) - 500) / 25;
        add(
            "Used to regions that govern themselves",
            if open { -regions.max(0) } else { 0 },
        );
        let clout = polity.clout();
        let part = |g: GroupKind| clout[g as usize];
        add(
            "Security services against civic movements",
            ((part(GroupKind::Security) - part(GroupKind::Civic)) / 2).clamp(-10, 10),
        );
        add(
            "Has other troubles",
            -((polity.unrest - 50) / 5).clamp(0, 8),
        );
        let view = self.lasting_roll(
            &format!("line:{}:{}", id.0, polity.office_since.units()),
            (2 * OWN_VIEW + 1) as u64,
        ) - OWN_VIEW;
        add(
            if view > 0 {
                "This leader wants a firm hand"
            } else {
                "This leader wants to talk"
            },
            view,
        );
        out
    }
    pub(in crate::strategy) fn self_rule_hardness(&self, content: &Content, id: &CountryId) -> i32 {
        self.self_rule_line(content, id)
            .iter()
            .map(|(_, v)| v)
            .sum()
    }
}
