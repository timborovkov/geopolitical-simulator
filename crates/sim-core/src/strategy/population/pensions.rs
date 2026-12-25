//! Pensions: when people may stop working, what they get, and who pays.
//!
//! The law decides whether there is a scheme and whether contributions are handed on or
//! saved. A government sets the age, the rate and the benefit; changes come step by step.
//! The Treasury feels only the difference from the start of the campaign, because the
//! opening budget already carries the scheme of 2000.
use super::*;

/// Months a year of difference in the retirement age takes to arrive.
const AGE_PACE: i32 = 1;

/// One country's scheme. Rates and benefits are thousandths of an average wage.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PensionScheme {
    /// Retirement age in months: what holds, and where it is going.
    pub age: i32,
    pub age_goal: i32,
    pub rate: i32,
    pub rate_goal: i32,
    pub benefit: i32,
    pub benefit_goal: i32,
    /// Thousandths of workers and of old people inside the scheme.
    pub cover: i32,
    /// Thousandths of contributions that are saved instead of handed on.
    pub saved: i32,
    /// Thousandths of each new pension that savings have earned so far.
    pub vested: i32,
    /// Savings, in hundredths of a percent of the opening economy.
    pub fund: i32,
    /// The state's balance when the campaign began, in the same unit.
    pub first: i32,
    pub first_age: i32,
    pub first_rate: i32,
    pub first_benefit: i32,
    /// The law the scheme was last arranged for.
    pub law: Option<Statute>,
    /// Anger over the last reforms, 0 to 40; it takes years to fade.
    pub anger: i32,
}
/// A year of the scheme in hundredths of a percent of the economy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PensionYear {
    pub pensioners: i64,
    pub payers: i64,
    pub paid_in: i32,
    pub paid_out: i32,
    /// What savings pay of it.
    pub from_fund: i32,
    /// What the Treasury adds, or keeps when below zero.
    pub gap: i32,
}
/// People beyond the retirement age, from five-year groups.
pub(super) fn past_age(ages: &[i64; AGE_BANDS], months: i32) -> i64 {
    ages.iter()
        .enumerate()
        .map(|(i, n)| {
            let start = i as i32 * 60;
            if i == AGE_BANDS - 1 {
                *n
            } else {
                n * i64::from((start + 60 - months).clamp(0, 60)) / 60
            }
        })
        .sum()
}
impl PensionScheme {
    pub fn year(&self, ages: &[i64; AGE_BANDS], payers: i64) -> PensionYear {
        let pensioners = past_age(ages, self.age);
        let cover = i64::from(self.cover);
        // Wages are about half of the economy, so that one thousandth of an average wage
        // from every worker is half a thousandth of the economy.
        let paid_in = (i64::from(self.rate) * cover * 5 / 1000) as i32;
        let paid_out = (pensioners * 5 * i64::from(self.benefit) * cover / (payers.max(1) * 1000))
            .min(4000) as i32;
        let from_fund = (paid_out * self.vested / 1000).min(self.fund / 12);
        PensionYear {
            pensioners: pensioners * cover / 1000,
            payers: payers * cover / 1000,
            paid_in,
            paid_out,
            from_fund,
            gap: paid_out - from_fund - paid_in * (1000 - self.saved) / 1000,
        }
    }
    /// How the scheme is called.
    pub fn kind(&self) -> &'static str {
        match (self.benefit_goal, self.saved) {
            (0, _) => "Families look after their own",
            (_, 0..=100) => "Pay as you go",
            (_, 101..=799) => "Mixed",
            _ => "Funded",
        }
    }
    fn arrange(&mut self, law: Statute, fallback: (i32, i32)) {
        let keep = |goal: i32, first: i32, fallback: i32| {
            if goal > 0 {
                goal
            } else if first > 0 {
                first
            } else {
                fallback
            }
        };
        if law == Statute::OldAgeAtHome {
            (self.rate_goal, self.benefit_goal, self.saved) = (0, 0, 0);
        } else {
            self.rate_goal = keep(self.rate_goal, self.first_rate, fallback.0);
            self.benefit_goal = keep(self.benefit_goal, self.first_benefit, fallback.1);
            self.saved = if law == Statute::PensionAccounts {
                1000
            } else {
                self.saved.min(500)
            };
            if law == Statute::LaterPension && self.law.is_some() {
                self.age_goal = (self.age_goal + 24).min(75 * 12);
            }
        }
        if self.law.is_some() {
            self.anger = (self.anger + 12).min(40);
        }
        self.law = Some(law);
    }
}
/// Retirement age in months, contribution, benefit and cover in thousandths, savings in
/// hundredths of a percent of the economy: rounded game values for the start of 2000.
fn opening_scheme(code: &str) -> Option<[i32; 5]> {
    Some(match code {
        "GBR" => [750, 120, 310, 900, 200],
        "USA" => [780, 124, 390, 920, 900],
        "FRA" => [720, 165, 520, 960, 20],
        "DEU" => [756, 193, 460, 950, 80],
        "RUS" => [684, 135, 290, 950, 0],
        "CHN" => [684, 200, 550, 180, 0],
        "IND" => [696, 120, 400, 90, 300],
        "JPN" => [732, 173, 400, 950, 2800],
        "BRA" => [660, 200, 550, 500, 100],
        "ZAF" => [756, 60, 200, 600, 400],
        "SAU" => [720, 90, 500, 300, 500],
        "IRN" => [720, 210, 500, 350, 200],
        "CUB" => [684, 140, 450, 950, 0],
        "PRK" => [714, 10, 100, 900, 0],
        "MMR" => [720, 0, 200, 50, 0],
        _ => return None,
    })
}
impl World {
    pub fn pension_scheme(&self, code: &str) -> Option<&PensionScheme> {
        Some(
            &self
                .strategy
                .as_ref()?
                .population
                .countries
                .get(code)?
                .pension,
        )
    }
    pub fn pension_year(&self, code: &str) -> PensionYear {
        let s = self.population_of(code);
        self.pension_scheme(code)
            .map_or_else(PensionYear::default, |p| {
                p.year(&s.ages, s.labour() - s.work[PopJob::Idle as usize])
            })
    }
    pub(super) fn open_pensions(&self, pop: &mut PopulationState) {
        let sums = pension_people(pop);
        for (code, book) in &mut pop.countries {
            let Some(p) = self.st().politics.countries.get(&CountryId(code.clone())) else {
                continue;
            };
            let [age, rate, benefit, cover, fund] =
                opening_scheme(code).unwrap_or([750, 120, 350, 500, 0]);
            let mut s = PensionScheme {
                age,
                age_goal: age,
                rate,
                rate_goal: rate,
                benefit,
                benefit_goal: benefit,
                cover,
                fund,
                first_age: age,
                first_rate: rate,
                first_benefit: benefit,
                law: Some(p.law(LawCategory::Pensions)),
                ..PensionScheme::default()
            };
            if let Some((ages, payers)) = sums.get(code) {
                s.first = s.year(ages, *payers).gap;
            }
            book.pension = s;
        }
    }
    /// Monthly: rules arrive step by step, savings grow, the Treasury covers the gap.
    pub(super) fn pension_month(&mut self, pop: &mut PopulationState) {
        let sums = pension_people(pop);
        for (code, book) in &mut pop.countries {
            let id = CountryId(code.clone());
            let Some(p) = self.st().politics.countries.get(&id) else {
                continue;
            };
            let law = p.law(LawCategory::Pensions);
            let s = &mut book.pension;
            if s.law != Some(law) {
                s.arrange(law, (120, 350));
            }
            let near =
                |now: &mut i32, goal: i32, pace: i32| *now += (goal - *now).clamp(-pace, pace);
            near(&mut s.age, s.age_goal, AGE_PACE);
            near(&mut s.rate, s.rate_goal, 2);
            near(&mut s.benefit, s.benefit_goal, 4);
            if self.day.units().is_multiple_of(60) {
                s.anger = (s.anger - 1).max(0);
            }
            let Some((ages, payers)) = sums.get(code) else {
                continue;
            };
            let year = s.year(ages, *payers);
            // Rights are earned over a working life of forty years.
            near(
                &mut s.vested,
                s.saved,
                i32::from(self.day.units().is_multiple_of(60)) * 4,
            );
            // Savings earn three percent a year above growth in prices and wages.
            let grown = year.paid_in * s.saved / 1000 - year.from_fund + s.fund * 3 / 100;
            s.fund = (s.fund + dithered(grown, 12, self.day.units() / 30)).max(0);
            let gap = s.first - year.gap;
            self.nation_mut(&id).set_modifier(
                "Pensions against 2000",
                EffectKind::Income,
                gap.clamp(-900, 900),
            );
        }
    }
    /// What pensions do to the lives of a group since the start of the campaign.
    pub(in crate::strategy) fn pension_living(&self, id: &CountryId, kind: SocialGroup) -> i32 {
        let Some(s) = self.pension_scheme(&id.0) else {
            return 0;
        };
        match kind {
            SocialGroup::Pensioners => (s.benefit - s.first_benefit) * s.cover / 1000 / 12,
            SocialGroup::Workers | SocialGroup::Clerks | SocialGroup::StateEmployees => {
                (s.first_rate - s.rate) * s.cover / 1000 / 20
            }
            _ => 0,
        }
        .clamp(-15, 12)
    }
    /// Anger of a group over the last pension reform.
    pub(in crate::strategy) fn pension_anger(&self, id: &CountryId, kind: SocialGroup) -> i32 {
        let anger = self.pension_scheme(&id.0).map_or(0, |s| s.anger);
        match kind {
            SocialGroup::Pensioners | SocialGroup::Workers | SocialGroup::StateEmployees => {
                -anger / 3
            }
            SocialGroup::Clerks | SocialGroup::Farmers => -anger / 5,
            _ => 0,
        }
    }
    /// The effect of new rules on the state's balance, in hundredths of a percent of the
    /// economy a year, once everything has arrived.
    pub fn pension_forecast(
        &self,
        code: &str,
        age: i32,
        rate: i32,
        benefit: i32,
        saved: i32,
    ) -> i32 {
        let Some(now) = self.pension_scheme(code) else {
            return 0;
        };
        let s = self.population_of(code);
        let payers = s.labour() - s.work[PopJob::Idle as usize];
        let next = PensionScheme {
            age: age * 12,
            rate,
            benefit,
            saved,
            ..*now
        };
        now.year(&s.ages, payers).gap - next.year(&s.ages, payers).gap
    }
    /// How angry a change makes people, from 0 to 40.
    pub(super) fn reform_anger(now: &PensionScheme, age: i32, rate: i32, benefit: i32) -> i32 {
        ((age * 12 - now.age_goal).max(0) / 2
            + (rate - now.rate_goal).max(0) / 5
            + (now.benefit_goal - benefit).max(0) / 6)
            .min(40)
    }
}
/// A twelfth of a yearly amount, without losing the rest.
fn dithered(yearly: i32, of: i32, turn: u32) -> i32 {
    let rest = yearly.rem_euclid(of);
    yearly.div_euclid(of) + i32::from((turn as i32 % of) < rest)
}
/// Everybody by age, and those in paid work, for each country.
fn pension_people(pop: &PopulationState) -> BTreeMap<String, ([i64; AGE_BANDS], i64)> {
    let mut out: BTreeMap<String, ([i64; AGE_BANDS], i64)> = BTreeMap::new();
    for p in pop.provinces.values() {
        if !pop.countries.contains_key(&p.counted_for) {
            continue;
        }
        let e = out.entry(p.counted_for.clone()).or_default();
        for c in &p.communities {
            for (a, b) in e.0.iter_mut().zip(c.ages) {
                *a += i64::from(b);
            }
        }
        e.1 += p.labour() - p.doing(PopJob::Idle);
    }
    out
}
