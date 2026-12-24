//! The treaty desk between powers: what a union asks for, what each government and each
//! people think of it, and why.
use super::*;
use crate::strategy::views::name;

/// Common budget in basis points of each member's output a year.
pub const MAX_FEDERAL_BUDGET: i32 = 300;
/// Powers that can sit at one founding table.
pub const MOST_FOUNDERS: usize = 6;

/// What a treaty of union says.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct UnionTerms {
    pub title: String,
    pub form: UnionForm,
    pub seat: CountryId,
    pub share: PowerShare,
    pub rule: FederalRule,
    /// Sorted, without repeats.
    pub powers: Vec<FederalPower>,
    /// Basis points of output a year that each member pays in.
    pub budget: i32,
    /// Members stand behind each other's debts.
    pub shared_debt: bool,
    /// The treaty says how a member can leave.
    pub exit_right: bool,
}
/// Thresholds of one form of union.
#[derive(Clone, Copy, Debug)]
pub struct UnionNeeds {
    pub opinion: i32,
    pub trust: i32,
    pub support: i32,
    pub allied: i32,
    /// Days of treaty talks.
    pub talks: u32,
}
impl UnionForm {
    pub fn needs(self) -> UnionNeeds {
        let (opinion, trust, support, allied, talks) = match self {
            Self::Political => (50, 30, 40, 5, 360),
            Self::Confederation => (60, 40, 44, 8, 540),
            Self::Federation => (70, 50, 50, 12, 720),
            Self::Merger => (80, 60, 55, 20, 1080),
        };
        UnionNeeds {
            opinion,
            trust,
            support,
            allied,
            talks,
        }
    }
    /// What the form cannot do without.
    pub fn powers(self) -> &'static [FederalPower] {
        use FederalPower as P;
        match self {
            Self::Political => &[],
            Self::Confederation => &[P::Defence],
            Self::Federation | Self::Merger => &[P::Budget, P::Defence, P::Foreign],
        }
    }
    pub fn about(self) -> &'static str {
        match self {
            Self::Political => {
                "Governments sit in one council and stay allied. Nothing else is given up."
            }
            Self::Confederation => "One defence. Foreign policy and money stay at home.",
            Self::Federation => {
                "One foreign policy, one defence and a common budget under a common government."
            }
            Self::Merger => {
                "A federation that becomes one country after five years, with one army and one treasury."
            }
        }
    }
    /// Percent of a parliament that must agree.
    pub fn majority(self) -> i32 {
        match self {
            Self::Political | Self::Confederation => 50,
            Self::Federation | Self::Merger => 66,
        }
    }
    fn attachment(self) -> i32 {
        match self {
            Self::Political => 32,
            Self::Confederation => 44,
            Self::Federation => 56,
            Self::Merger => 72,
        }
    }
    fn reluctance(self) -> i32 {
        match self {
            Self::Political => 60,
            Self::Confederation => 90,
            Self::Federation => 125,
            Self::Merger => 170,
        }
    }
}
impl FederalPower {
    /// Days from the founding until the members hand it over.
    pub fn delay(self) -> u32 {
        match self {
            Self::Budget => 360,
            Self::Currency | Self::Defence => 720,
            Self::Foreign => 1080,
        }
    }
    pub fn about(self) -> &'static str {
        match self {
            Self::Budget => "Every member pays in. The money goes to those with less.",
            Self::Currency => "All members use one money and give up their own interest rate.",
            Self::Defence => {
                "An attack on one brings in all. Weapons are bought together: +5% procurement, +4 combat."
            }
            Self::Foreign => {
                "The leading government decides over war, treaties and votes in the world council for all."
            }
        }
    }
}
impl FederalRule {
    pub fn about(self) -> &'static str {
        match self {
            Self::Council => "Governments choose who leads, every 30 months. Leaders rotate.",
            Self::President => "All citizens vote every four years.",
            Self::Party => "The government of the seat always leads.",
            Self::Crown => {
                "The government of the seat leads in the name of a shared head of state."
            }
        }
    }
    /// Days between two elections; `None` when the seat always leads.
    pub fn term(self) -> Option<u32> {
        match self {
            Self::Council => Some(900),
            Self::President => Some(1461),
            _ => None,
        }
    }
}
impl UnionTerms {
    /// A sensible first draft.
    pub fn draft(form: UnionForm, seat: &CountryId, title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            form,
            seat: seat.clone(),
            share: PowerShare::Population,
            rule: FederalRule::Council,
            powers: form.powers().to_vec(),
            budget: if form >= UnionForm::Federation { 60 } else { 0 },
            shared_debt: false,
            exit_right: form != UnionForm::Merger,
        }
    }
    pub fn has(&self, p: FederalPower) -> bool {
        self.powers.contains(&p)
    }
    /// Put the terms in order: what the form needs is in, and money follows the budget.
    pub fn tidy(mut self) -> Self {
        self.title = self.title.trim().to_string();
        self.powers.extend_from_slice(self.form.powers());
        self.powers.sort();
        self.powers.dedup();
        self.budget = if self.has(FederalPower::Budget) {
            self.budget.clamp(20, MAX_FEDERAL_BUDGET)
        } else {
            0
        };
        self
    }
    /// Whether the text itself makes sense.
    pub fn check(&self) -> Result<(), String> {
        let n = self.title.chars().count();
        if !(3..=40).contains(&n) || self.title.chars().any(char::is_control) {
            return Err("Give the union a name of 3 to 40 letters.".into());
        }
        if self.clone().tidy() != *self {
            return Err(format!(
                "A {} needs more common powers.",
                self.form.label().to_lowercase()
            ));
        }
        Ok(())
    }
}

impl World {
    pub(in crate::strategy) fn similar_rule(
        &self,
        content: &Content,
        a: &CountryId,
        b: &CountryId,
    ) -> bool {
        match (
            self.governing_regime(content, a),
            self.governing_regime(content, b),
        ) {
            (Ok(x), Ok(y)) => x == y || x.competitive() && y.competitive(),
            _ => false,
        }
    }
    /// Years two powers have been allied.
    pub fn allied_years(&self, a: &CountryId, b: &CountryId) -> i32 {
        self.strategy
            .as_ref()
            .and_then(|s| s.statecraft.bond(a, b))
            .map_or(0, |x| (self.day.units() - x.since.units()) as i32 / 365)
    }
    /// A power both have reason to fear.
    pub(in crate::strategy) fn common_threat(
        &self,
        a: &CountryId,
        b: &CountryId,
    ) -> Option<CountryId> {
        let fears = |x: &CountryId, t: &CountryId| {
            self.st().opinion(x, t) <= -40 || self.alarm(x, t) >= ALARM_ACTS
        };
        self.countries
            .keys()
            .find(|t| *t != a && *t != b && fears(a, t) && fears(b, t))
            .cloned()
    }
    /// How many people in one country want a union on these terms, with reasons.
    pub fn union_support(
        &self,
        content: &Content,
        id: &CountryId,
        members: &[CountryId],
        terms: &UnionTerms,
    ) -> (i32, Reasons) {
        let others: Vec<&CountryId> = members.iter().filter(|m| *m != id).collect();
        let mut parts: Reasons = vec![("Most people are undecided".into(), 50)];
        if others.is_empty() {
            return (50, parts);
        }
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                parts.push((label.into(), v));
            }
        };
        let n = others.len() as i32;
        let state = self.st();
        let mean = |f: &dyn Fn(&CountryId) -> i32| others.iter().map(|o| f(o)).sum::<i32>() / n;
        add("Attached to their own country", -terms.form.attachment());
        add(
            "Opinion of the partners",
            mean(&|o| state.opinion(id, o)) * 2 / 5,
        );
        add(
            "Years as allies",
            mean(&|o| self.allied_years(id, o)).min(12),
        );
        if others
            .iter()
            .all(|o| self.sc().orgs.close_pair(&id.0, &o.0))
        {
            add("Already in one close organisation", 6);
        }
        if self
            .currency_union_of(id)
            .is_some_and(|u| others.iter().all(|o| u.members.contains(o)))
        {
            add("Already one currency", 5);
        }
        if others.iter().any(|o| self.common_threat(id, o).is_some()) {
            add("A common threat", 6);
        }
        let near = |o: &&CountryId| {
            let rules = content.strategy.as_ref().expect("rules");
            rules.adjacent(id, o) || self.sc().orgs.close_pair(&id.0, &o.0)
        };
        if !others.iter().all(near) {
            add("Far from each other", -12);
        }
        if others.iter().any(|o| !self.similar_rule(content, id, o)) {
            add("A different system of government", -16);
        }
        add(
            "Trust in your own government",
            (self.countries[id].approval - 50) / 5,
        );
        add("Infamy of the partners", -mean(&|o| self.infamy(o)) / 3);
        if &terms.seat != id {
            add("The seat is abroad", -4);
        }
        add("A right to leave", if terms.exit_right { 5 } else { -4 });
        if terms.shared_debt {
            let worst = others
                .iter()
                .map(|o| self.debt_share(content, o) as i32 / 100)
                .max();
            add(
                "Debts of the partners",
                -((worst.unwrap_or(0) - 60) / 10).clamp(0, 10),
            );
        }
        if terms.share == PowerShare::SeatLeads && &terms.seat != id {
            add("The seat outvotes everybody", -8);
        }
        let total: i32 = parts.iter().map(|p| p.1).sum();
        (total.clamp(0, 100), parts)
    }
    /// What a union needs, with the weakest pair behind every number.
    pub fn union_conditions(
        &self,
        content: &Content,
        members: &[CountryId],
        terms: &UnionTerms,
    ) -> Vec<UnionCondition> {
        let needs = terms.form.needs();
        let state = self.st();
        let mut pairs: Vec<(&CountryId, &CountryId)> = vec![];
        for (i, a) in members.iter().enumerate() {
            pairs.extend(members[i + 1..].iter().map(|b| (a, b)));
        }
        let weakest = |f: &dyn Fn(&CountryId, &CountryId) -> i32| {
            pairs
                .iter()
                .map(|(a, b)| {
                    (
                        f(a, b),
                        format!("{} and {}.", name(content, a), name(content, b)),
                    )
                })
                .min_by_key(|x| x.0)
                .unwrap_or((0, String::new()))
        };
        let (opinion, between) = weakest(&|a, b| state.opinion(a, b));
        let (trust, doubt) = weakest(&|a, b| self.trust(a, b).min(self.trust(b, a)));
        let (allied, newest) = weakest(&|a, b| self.allied_years(a, b));
        let (support, least) = members
            .iter()
            .map(|m| {
                (
                    self.union_support(content, m, members, terms).0,
                    format!("Lowest in {}.", name(content, m)),
                )
            })
            .min_by_key(|x| x.0)
            .unwrap_or((0, String::new()));
        let (infamy, feared) = members
            .iter()
            .map(|m| (self.infamy(m), format!("Highest: {}.", name(content, m))))
            .max_by_key(|x| x.0)
            .unwrap_or((0, String::new()));
        let mut list = vec![
            UnionCondition::least("Opinion of each other", opinion, needs.opinion, between),
            UnionCondition::least("Trust in each other", trust, needs.trust, doubt),
            UnionCondition::least("Years allied", allied, needs.allied, newest),
            UnionCondition::least("Support in every country", support, needs.support, least),
            UnionCondition::most("Infamy", infamy, 30, feared),
            UnionCondition::yes(
                "Trade ties",
                pairs.iter().all(|(a, b)| {
                    state.has_pact(a, b, Pact::Trade) || self.sc().orgs.close_pair(&a.0, &b.0)
                }),
                "A trade agreement or a close organisation shared by all of them.",
            ),
            UnionCondition::yes(
                "Peace",
                members.iter().all(|m| state.wars_of(m).next().is_none()),
                "No member may be at war.",
            ),
            UnionCondition::yes(
                "All independent",
                members.iter().all(|m| state.nations[m].overlord.is_none()),
                "A client cannot sign away what it does not hold.",
            ),
        ];
        if terms.form >= UnionForm::Federation {
            list.push(UnionCondition::yes(
                "Similar government",
                pairs.iter().all(|(a, b)| self.similar_rule(content, a, b)),
                "Elected governments do not federate with rulers nobody voted for.",
            ));
        }
        if terms.has(FederalPower::Currency) {
            list.push(UnionCondition::yes(
                "One money for all",
                self.currency_can_unite(members),
                "Only one shared currency can exist, and it must already be used by a member.",
            ));
        }
        list
    }
    pub(in crate::strategy) fn currency_can_unite(&self, members: &[CountryId]) -> bool {
        self.finance_state()
            .and_then(|f| f.currency_union.as_ref())
            .is_some_and(|u| u.members.iter().any(|m| members.contains(m)))
    }
    /// How another government answers a proposal of union.
    pub fn union_answer(
        &self,
        content: &Content,
        id: &CountryId,
        members: &[CountryId],
        by: &CountryId,
        terms: &UnionTerms,
    ) -> Acceptance {
        let mut a = Acceptance::default();
        let state = self.st();
        let them = name(content, by);
        a.add("What it would give up", -terms.form.reluctance());
        a.add(format!("Opinion of {them}"), state.opinion(id, by) / 2);
        a.add(format!("Trust in {them}"), self.trust(id, by) / 2);
        if state.has_pact(id, by, Pact::Alliance) {
            a.add("Allies", 10);
        }
        a.add("Years as allies", self.allied_years(id, by).min(15));
        if self.sc().orgs.close_pair(&id.0, &by.0) {
            a.add("In one close organisation", 8);
        }
        if self
            .currency_union_of(id)
            .is_some_and(|u| u.members.contains(by))
        {
            a.add("One currency", 8);
        }
        a.add(
            "System of government",
            if self.similar_rule(content, id, by) {
                8
            } else {
                -40
            },
        );
        let support = self.union_support(content, id, members, terms).0;
        a.add("Support of its people", (support - 40) / 2);
        if let Some(t) = self.common_threat(id, by) {
            a.add(format!("Fear of {}", name(content, &t)), 10);
        }
        if &terms.seat == id {
            a.add("It holds the seat", 8);
        } else {
            a.add("The seat is abroad", -10);
            if terms.share == PowerShare::SeatLeads {
                a.add("The seat outvotes it", -14);
            }
            if terms.rule.term().is_none() {
                a.add("It could never lead", -18);
            }
        }
        if terms.exit_right {
            a.add("It can leave again", 10);
        }
        let extra = terms.powers.len() as i32 - terms.form.powers().len() as i32;
        a.add("Further powers handed over", -6 * extra);
        if terms.shared_debt {
            let gap = (self.debt_share(content, by) - self.debt_share(content, id)) as i32 / 100;
            a.add("Sharing debts", (-gap / 5).clamp(-15, 8));
        }
        a.add(format!("Infamy of {them}"), -self.infamy(by) / 2);
        a.add(
            "Pride",
            -content
                .strategy
                .as_ref()
                .and_then(|s| s.nation(id))
                .map_or(0, |n| n.assertiveness)
                / 6,
        );
        if terms.has(FederalPower::Defence) && self.nuclear_nation(id).armed() {
            a.add("Its nuclear forces", -20);
        }
        a
    }
}
