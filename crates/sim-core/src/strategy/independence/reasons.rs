//! Why people support self-rule, which provinces a movement claims and how strong it is.
use super::*;

/// Thousandths of a province that make a people its clear majority.
pub const CORE_SHARE: i32 = 600;
/// Thousandths of a province from which a people claims it without a historic tie.
pub const CLAIM_SHARE: i32 = 300;

/// One province a movement claims.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelfRuleClaim {
    pub province: String,
    /// People of the movement there, and their thousandths of everybody.
    pub count: i64,
    pub share: i32,
    pub standing: ClaimStanding,
    /// Tenths of a percent of them who support the movement.
    pub support: i32,
}
/// What the people of a movement have in one province.
#[derive(Clone, Copy, Default)]
struct Lives {
    count: i64,
    all: i64,
    living: i64,
    radical: i64,
    loyal: i64,
}
fn lives(p: &ProvincePeople, peoples: &[PeopleId]) -> Lives {
    let mut out = Lives {
        all: p.count(),
        ..Lives::default()
    };
    // Citizens of other countries do not decide where a border runs.
    for c in p
        .communities
        .iter()
        .filter(|c| peoples.contains(&c.people) && c.papers == PopPapers::Citizen)
    {
        let n = c.count();
        out.count += n;
        out.living += n * i64::from(c.living);
        out.radical += n * i64::from(c.radical);
        out.loyal += n * i64::from(c.loyal);
    }
    out
}
impl SelfRuleMovement {
    pub fn homeland(&self) -> &'static [String] {
        self.row().map_or(&[], |r| &r.homeland)
    }
    /// The provinces it runs once it has separated.
    pub fn own_area(&self) -> &[String] {
        if self.area.is_empty() {
            self.homeland()
        } else {
            &self.area
        }
    }
    fn row(&self) -> Option<&'static MovementRow> {
        movement_row(&self.country, self.people)
    }
    /// Every people it speaks for, the largest first.
    pub fn peoples(&self) -> Vec<PeopleId> {
        let with = self.row().map_or(&[][..], |r| &r.with);
        std::iter::once(self.people)
            .chain(with.iter().filter_map(|p| PeopleId::find(p)))
            .collect()
    }
    /// The name of those it speaks for.
    pub fn group(&self) -> &'static str {
        (self.row().and_then(|r| r.name.as_deref())).unwrap_or_else(|| self.people.name())
    }
    /// Whether it is the movement of a region and not of a people wherever it lives.
    pub fn regional(&self) -> bool {
        self.row().is_some_and(|r| r.region)
    }
    pub fn title(&self) -> String {
        format!("Movement of the {}", self.group())
    }
    /// The same inside a sentence.
    pub fn phrase(&self) -> String {
        format!("movement of the {}", self.group())
    }
}
impl World {
    /// Average standard of living in a country.
    fn mean_living(&self, id: &CountryId) -> i32 {
        let (mut n, mut sum) = (0, 0);
        for (_, p) in self.st().peopled(&id.0) {
            let count = p.count();
            n += count;
            sum += count * i64::from(p.mean(|c| i64::from(c.living)));
        }
        (sum / n.max(1)) as i32
    }
    /// The largest people of a country.
    pub(super) fn first_people(&self, id: &CountryId) -> Option<PeopleId> {
        let mut heads: BTreeMap<PeopleId, i64> = BTreeMap::new();
        for (_, p) in self.st().peopled(&id.0) {
            for c in &p.communities {
                *heads.entry(c.people).or_default() += c.count();
            }
        }
        heads
            .into_iter()
            .max_by_key(|(people, n)| (*n, std::cmp::Reverse(*people)))
            .map(|(people, _)| people)
    }
    /// Provinces a movement claims, those with most of its people first.
    pub fn self_rule_claims(&self, m: &SelfRuleMovement) -> Vec<SelfRuleClaim> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        let home = m.homeland();
        let (group, region) = (m.peoples(), m.regional());
        let seat = seat_province(&m.country);
        // Who has a known homeland does not claim every place where many of them live, and
        // nobody claims a capital for having moved there.
        let enough = if home.is_empty() {
            CLAIM_SHARE
        } else {
            CORE_SHARE
        };
        let mut out: Vec<SelfRuleClaim> = state
            .peopled(&m.country.0)
            .filter_map(|(id, p)| {
                let l = lives(p, &group);
                let share = (l.count * 1000 / l.all.max(1)) as i32;
                let native = home.iter().any(|h| h == id);
                if l.count == 0 || !native && (region || share < enough || seat == Some(id)) {
                    return None;
                }
                let standing = if share >= CORE_SHARE {
                    ClaimStanding::Core
                } else if share >= CLAIM_SHARE {
                    ClaimStanding::Disputed
                } else {
                    ClaimStanding::Homeland
                };
                Some(SelfRuleClaim {
                    province: id.into(),
                    count: l.count,
                    share,
                    standing,
                    support: m.support.get(id).copied().unwrap_or(0),
                })
            })
            .collect();
        out.sort_by_key(|c| (-c.count, c.province.clone()));
        out
    }
    /// Provinces that would get a parliament of their own: where the people is a
    /// majority, or the largest claim when it is one nowhere. Never the capital.
    pub fn self_rule_provinces(&self, m: &SelfRuleMovement) -> Vec<String> {
        let claims = self.self_rule_claims(m);
        let seat = seat_province(&m.country);
        let open = |c: &&SelfRuleClaim| seat != Some(c.province.as_str());
        let own: Vec<String> = claims
            .iter()
            .filter(open)
            .filter(|c| c.share >= 500)
            .map(|c| c.province.clone())
            .collect();
        if own.is_empty() {
            (claims.iter().find(open).map(|c| c.province.clone()))
                .into_iter()
                .collect()
        } else {
            own
        }
    }
    /// How far the people govern themselves today, however it came about.
    pub fn self_rule_status(&self, m: &SelfRuleMovement) -> SelfRuleStatus {
        let own = self.self_rule_provinces(m);
        let rule = &self.st().rebels.home_rule;
        if m.self_rule == SelfRuleStatus::Separate {
            return m.self_rule;
        }
        if !own.is_empty() && own.iter().all(|p| rule.contains_key(p)) {
            SelfRuleStatus::Real
        } else {
            m.self_rule
        }
    }
    /// Provinces of a country that its government does not run, because a movement does.
    pub fn provinces_beyond_control(&self, id: &CountryId) -> BTreeSet<String> {
        let Some(state) = &self.strategy else {
            return BTreeSet::new();
        };
        state
            .independence
            .within(id)
            .filter(|m| m.self_rule == SelfRuleStatus::Separate)
            .flat_map(|m| m.own_area())
            .filter(|p| state.province_holder(p) == Some(id.0.as_str()))
            .cloned()
            .collect()
    }
    /// Causes shared by the whole people. The first is what no law or income explains.
    fn self_rule_common(&self, m: &SelfRuleMovement) -> Vec<(String, i32)> {
        let id = &m.country;
        let will = if m.will < 0 {
            "At home in this state"
        } else {
            "Wish to govern themselves"
        };
        let mut out = vec![(will.to_string(), m.will)];
        if m.tide != 0 {
            out.push(("Opinion in these years".to_string(), m.tide));
        }
        let mut add = |label: String, v: i32| {
            if v != 0 {
                out.push((label, v));
            }
        };
        add(
            format!("Language: {}", m.language.label().to_lowercase()),
            match m.language {
                LanguageStatus::Restricted => 12,
                LanguageStatus::Tolerated => 5,
                LanguageStatus::Regional => -3,
                LanguageStatus::Official => -8,
            },
        );
        let status = self.self_rule_status(m);
        add(
            status.label().into(),
            match status {
                SelfRuleStatus::None => 4,
                SelfRuleStatus::Paper => 3,
                SelfRuleStatus::Real => -14,
                // Nothing the government does there is felt any more, for good or ill.
                SelfRuleStatus::Separate => 0,
            },
        );
        if self.basic_law(id).is_some() {
            use Provision as P;
            add(
                "Regions in the constitution".into(),
                match self.provision(id, Article::Territory) {
                    P::FederalState => -6,
                    P::DevolvedState => -2,
                    _ => 0,
                },
            );
            add(
                "Equality before the law".into(),
                match self.provision(id, Article::Equality) {
                    P::EqualityDenied => 8,
                    P::EqualityLimited => 4,
                    _ => 0,
                },
            );
            if self.other_faith(m) {
                add(
                    "Their faith against the state's".into(),
                    match self.provision(id, Article::Religion) {
                        P::ReligiousLaw => 8,
                        P::EstablishedChurch => 2,
                        _ => 0,
                    } + match self.provision(id, Article::Belief) {
                        P::BeliefDenied => 6,
                        P::BeliefLimited => 3,
                        _ => 0,
                    },
                );
            }
        }
        add(
            m.policy.state().into(),
            match m.policy {
                SelfRulePolicy::Lawful => 0,
                SelfRulePolicy::Watched => 2,
                // Fear keeps some at home; the arrests bring others in.
                SelfRulePolicy::Suppressed => 6,
            },
        );
        add("Remembered wrongs".into(), m.memory / 5);
        add("Forced labour".into(), self.bondage_weight(&id.0));
        if let Some(p) = self.politics_of(id) {
            add(
                "Trust in the government".into(),
                -((p.legitimacy - 50) / 5).clamp(-8, 8),
            );
        }
        add(
            "A state of their own people abroad".into(),
            if self.kin_state(m) { 5 } else { 0 },
        );
        add("Governments that speak up for them".into(), m.voices());
        out
    }
    /// Whether most of the people hold another faith than most of the country.
    fn other_faith(&self, m: &SelfRuleMovement) -> bool {
        let mut own: BTreeMap<&str, i64> = BTreeMap::new();
        let mut all: BTreeMap<&str, i64> = BTreeMap::new();
        let (group, home, region) = (m.peoples(), m.homeland(), m.regional());
        for (id, p) in self.st().peopled(&m.country.0) {
            let near = !region || home.iter().any(|h| h == id);
            for c in &p.communities {
                let n = c.count();
                for (f, share) in &c.faiths {
                    let family = f.profile().family.as_str();
                    let heads = n * i64::from(*share);
                    *all.entry(family).or_default() += heads;
                    if near && group.contains(&c.people) {
                        *own.entry(family).or_default() += heads;
                    }
                }
            }
        }
        let first = |b: &BTreeMap<&str, i64>| {
            b.iter()
                .max_by_key(|(f, n)| (**n, std::cmp::Reverse(**f)))
                .map(|(f, _)| f.to_string())
        };
        first(&own) != first(&all)
    }
    /// Whether the people is the majority of a country next to nobody else's.
    fn kin_state(&self, m: &SelfRuleMovement) -> bool {
        // A region that wants to leave its own people is not drawn to them abroad.
        !m.regional()
            && self.st().population.countries.keys().any(|code| {
                *code != m.country.0
                    && self.st().peopled(code).next().is_some()
                    && self.first_people(&CountryId(code.clone())) == Some(m.people)
            })
    }
    /// Causes that differ from province to province.
    fn self_rule_local(
        &self,
        m: &SelfRuleMovement,
        province: &str,
        mean: i32,
    ) -> Vec<(String, i32)> {
        let Some(p) = self.st().province_people(province) else {
            return vec![];
        };
        let l = lives(p, &m.peoples());
        let n = l.count.max(1);
        let mut out = vec![];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                out.push((label.to_string(), v));
            }
        };
        let gap = mean - (l.living / n) as i32;
        add(
            if gap > 0 {
                "They live worse than the country"
            } else {
                "They live better than the country"
            },
            // Losing a good life is a risk; a worse one is a grievance.
            (gap * 2 / 3).clamp(-6, 12),
        );
        add(
            "Radicals among them",
            (((l.radical / n) as i32 - 12) / 3).clamp(0, 12),
        );
        add(
            "Loyal to the state",
            -(((l.loyal / n) as i32 - 14) / 3).clamp(0, 10),
        );
        if let Some(land) = province_profile(province) {
            // Both figures are thousandths of the country; above one the province pays in.
            let pays = (land.economy * 100 / land.people.max(1) - 110) / 12;
            add("Pays more than its share", pays.clamp(0, 6));
            let riches = [Good::Oil, Good::Gas, Good::Metals]
                .iter()
                .filter(|g| land.special(**g))
                .count() as i32;
            add("Own oil, gas or ore", riches * 2);
            add("A port of their own", i32::from(land.port));
        }
        out
    }
    /// Percent of the people in a province who will come to support the movement if things
    /// stay as they are, by cause.
    pub fn self_rule_parts(&self, m: &SelfRuleMovement, province: &str) -> Vec<(String, i32)> {
        let mut out = self.self_rule_common(m);
        out.extend(self.self_rule_local(m, province, self.mean_living(&m.country)));
        out
    }
    /// The same for every claimed province at once.
    pub(super) fn self_rule_targets(&self, m: &SelfRuleMovement) -> BTreeMap<String, i32> {
        let sum = |v: Vec<(String, i32)>| v.iter().map(|(_, n)| n).sum::<i32>();
        let common = sum(self.self_rule_common(m));
        let mean = self.mean_living(&m.country);
        self.self_rule_claims(m)
            .into_iter()
            .map(|c| {
                let local = sum(self.self_rule_local(m, &c.province, mean));
                (c.province, (common + local).clamp(0, 100))
            })
            .collect()
    }
    /// Percent of the people in the claimed provinces who support the movement.
    pub fn self_rule_support(&self, m: &SelfRuleMovement) -> i32 {
        let claims = self.self_rule_claims(m);
        let all: i64 = claims.iter().map(|c| c.count).sum();
        let sum: i64 = claims.iter().map(|c| c.count * i64::from(c.support)).sum();
        (sum / all.max(1) / 10) as i32
    }
    /// Pressure on the government, 0 through 100: support that is organised.
    pub fn self_rule_strength(&self, m: &SelfRuleMovement) -> i32 {
        self.self_rule_support(m) * (40 + m.organisation * 6 / 10) / 100
    }
    /// Choose the wish for self-rule so that the opening support explains itself.
    pub(super) fn settle_will(&self, m: &mut SelfRuleMovement, support: i32) {
        m.will = 50;
        let claims = self.self_rule_claims(m);
        let targets = self.self_rule_targets(m);
        let all: i64 = claims.iter().map(|c| c.count).sum();
        let sum: i64 = claims
            .iter()
            .map(|c| c.count * i64::from(targets[&c.province]))
            .sum();
        let now = (sum / all.max(1)) as i32;
        m.will = (50 + support - now).clamp(-50, 100);
        m.support = self
            .self_rule_targets(m)
            .into_iter()
            .map(|(p, v)| (p, v * 10))
            .collect();
    }
}

impl SelfRulePolicy {
    /// How a movement is treated now, as opposed to the name of the order.
    pub fn state(self) -> &'static str {
        match self {
            Self::Lawful => "Free to organise",
            Self::Watched => "Under watch",
            Self::Suppressed => "Suppressed",
        }
    }
}
