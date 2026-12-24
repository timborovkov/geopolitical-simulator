//! What a government pays for today and what it gets for it later. Money moves at once;
//! schools, hospitals, jobs and lives follow over months and years.
use super::*;

/// Months a lasting bonus from a focus, an event or research needs to reach full strength.
pub const BONUS_MONTHS: i32 = 6;
/// Thousandths of the workforce idle for each point of income tax above the usual.
const JOBS_PER_TAX: i32 = 4;
/// Thousandths of health for each medical technology learned.
const HEALTH_PER_CURE: i32 = 8;

/// How far a country has come in feeling what its budget has decided.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct LongRun {
    /// Services people actually get, in hundredths of a percent of GDP.
    pub services: i32,
    /// Income tax employers have adjusted to, in hundredths of a percent.
    pub employers: i32,
    /// Income tax the whole economy has grown around, in hundredths of a percent.
    pub usual_tax: i32,
    /// Health of the people, 1000 when the campaign began.
    pub health: i32,
    /// Medical technologies the country already had when the campaign began.
    #[serde(default)]
    pub old_medicine: i32,
}
/// When a consequence of a budget decision is felt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeltWhen {
    AtOnce,
    Later(&'static str),
}
impl FeltWhen {
    pub fn label(self) -> &'static str {
        match self {
            Self::AtOnce => "At once",
            Self::Later(when) => when,
        }
    }
}
/// One consequence: when, what, and whether it is good, bad (negative) or neither.
pub type Consequence = (FeltWhen, String, i32);

fn drift(now: i32, target: i32, months: i32) -> i32 {
    let gap = target - now;
    now + gap / months + (gap % months).signum()
}
fn service_points(hundredths: i32) -> i32 {
    (hundredths * 5 / 100).min(90) / 3
}
fn healthy(services_above: i32, welfare_above: i32, medicine: i32) -> i32 {
    (1000 + services_above * 20 + welfare_above * 8 + medicine).clamp(700, 1300)
}
impl LongRun {
    pub(super) fn valid(&self) -> bool {
        (0..=10_000).contains(&self.services)
            && (0..=10_000).contains(&self.employers)
            && (0..=10_000).contains(&self.usual_tax)
            && (700..=1300).contains(&self.health)
    }
}
impl World {
    /// Services people actually get, in hundredths of a percent of GDP. New money needs
    /// years to become teachers, nurses and buildings; cuts bite faster.
    pub fn felt_services(&self, id: &CountryId) -> i32 {
        self.long_run(id)
            .map_or(self.countries[id].services * 100, |l| l.services)
    }
    pub fn long_run(&self, id: &CountryId) -> Option<&LongRun> {
        self.strategy.as_ref()?.nations.get(id)?.long_run.as_ref()
    }
    fn medicine_known(&self, id: &CountryId) -> i32 {
        self.national_industry(id).map_or(0, |n| {
            n.research
                .known()
                .filter(|t| t.branch == TechBranch::Medicine)
                .count() as i32
        })
    }
    /// Health gained from medicine learned since the campaign began.
    fn cures(&self, id: &CountryId) -> i32 {
        self.long_run(id).map_or(0, |l| {
            (self.medicine_known(id) - l.old_medicine) * HEALTH_PER_CURE
        })
    }
    /// Thousandths of the workforce idle because of what income tax has done to hiring.
    pub(super) fn tax_drag(&self, id: &CountryId) -> i32 {
        self.long_run(id).map_or(0, |l| {
            ((l.employers - l.usual_tax) * JOBS_PER_TAX / 100).clamp(-40, 120)
        })
    }
    pub(super) fn long_run_monthly(&mut self, content: &Content, ids: &[CountryId]) {
        for id in ids {
            let Some(d) = content.country(id) else {
                continue;
            };
            let c = &self.countries[id];
            let hunger = if c.report.food_coverage > 0 {
                (98 - c.report.food_coverage).max(0)
            } else {
                0
            };
            let (services, welfare, tax) = (c.services, c.welfare, c.tax);
            let medicine = self.medicine_known(id);
            let usual = d.services.units() as i32;
            let above = welfare - d.welfare.units() as i32;
            let n = self.nation_mut(id);
            let l = n.long_run.get_or_insert(LongRun {
                services: services * 100,
                employers: tax * 100,
                usual_tax: tax * 100,
                health: 1000,
                old_medicine: medicine,
            });
            let pace = if services * 100 < l.services { 10 } else { 16 };
            l.services = drift(l.services, services * 100, pace);
            l.employers = drift(l.employers, tax * 100, 8);
            l.usual_tax = drift(l.usual_tax, l.employers, 120);
            let health = healthy(
                l.services / 100 - usual,
                above,
                (medicine - l.old_medicine) * HEALTH_PER_CURE - hunger * 4,
            );
            l.health = drift(l.health, health, 40);
            for m in &mut n.modifiers {
                if let Some(full) = m.growing_to {
                    let step = (full.abs() + BONUS_MONTHS - 1) / BONUS_MONTHS;
                    m.amount += (full - m.amount).clamp(-step, step);
                    if m.amount == full {
                        m.growing_to = None;
                    }
                }
            }
        }
    }
    /// Health scales births and deaths, in thousandths, for campaigns that track it.
    pub(crate) fn health_of_nations(&self) -> BTreeMap<CountryId, i32> {
        self.strategy
            .iter()
            .flat_map(|s| &s.nations)
            .filter_map(|(id, n)| Some((id.clone(), n.long_run.as_ref()?.health)))
            .collect()
    }
    /// What changing a tax or a budget share brings, in the order people feel it.
    pub fn policy_timeline(&self, content: &Content, policy: &str, value: i32) -> Vec<Consequence> {
        let id = &self.player;
        let (Some(_), Some(c), Some(d)) =
            (&self.strategy, self.countries.get(id), content.country(id))
        else {
            return vec![];
        };
        let mut out: Vec<Consequence> = vec![];
        let long = |now: i32, then: i32| {
            let v = (then - now) * 100 / now.max(1);
            (v != 0).then(|| {
                let (births, deaths) = if v > 0 { ("more", "fewer") } else { ("fewer", "more") };
                (
                    FeltWhen::Later("Over five to ten years"),
                    format!("Health changes: about {0}% {births} births and {0}% {deaths} deaths a year", v.abs()),
                    v,
                )
            })
        };
        let usual = d.services.units() as i32;
        let above = c.welfare - d.welfare.units() as i32;
        let cures = self.cures(id);
        let health = healthy(c.services - usual, above, cures);
        match policy {
            "income_tax" if value != c.tax => {
                let up = value > c.tax;
                out.push((
                    FeltWhen::AtOnce,
                    if up {
                        "The state collects more and people take home less"
                    } else {
                        "The state collects less and people take home more"
                    }
                    .into(),
                    0,
                ));
                let able: u64 = c.households.iter().map(|h| h.working_age.0).sum();
                let share = (value - c.tax).abs() * JOBS_PER_TAX;
                let jobs = able as i64 * i64::from(share) / 1000;
                let jobs = match jobs {
                    1_000_000.. => format!(
                        "{}.{} million",
                        jobs / 1_000_000,
                        jobs % 1_000_000 / 100_000
                    ),
                    _ => format!("{},000", (jobs / 10_000 * 10).max(1)),
                };
                out.push((
                    FeltWhen::Later("Over one to two years"),
                    format!(
                        "Employers adjust: about {jobs} {} jobs",
                        if up { "fewer" } else { "more" }
                    ),
                    if up { -1 } else { 1 },
                ));
            }
            "services" if value != c.services => {
                let up = value > c.services;
                out.push((
                    FeltWhen::AtOnce,
                    if up {
                        "The treasury pays more; new staff are hired and trained"
                    } else {
                        "The treasury pays less; posts stay empty"
                    }
                    .into(),
                    0,
                ));
                let v = service_points(value * 100) - service_points(c.services * 100);
                if v != 0 {
                    out.push((
                        FeltWhen::Later(if up {
                            "Over two to three years"
                        } else {
                            "Within a year or two"
                        }),
                        format!("People notice it in schools and clinics: {v:+} approval"),
                        v,
                    ));
                }
                out.extend(long(health, healthy(value - usual, above, cures)));
            }
            "welfare" if value != c.welfare => {
                out.push((
                    FeltWhen::AtOnce,
                    if value > c.welfare {
                        "Benefits rise with the next payment"
                    } else {
                        "Benefits fall with the next payment"
                    }
                    .into(),
                    value - c.welfare,
                ));
                out.extend(long(
                    health,
                    healthy(c.services - usual, value - d.welfare.units() as i32, cures),
                ));
            }
            _ => {}
        }
        out
    }
    /// Decisions already paid for whose results are still on their way.
    pub fn still_to_come(&self, content: &Content) -> Vec<String> {
        let id = &self.player;
        let (Some(l), Some(c), Some(d)) = (
            self.long_run(id),
            self.countries.get(id),
            content.country(id),
        ) else {
            return vec![];
        };
        let mut out = vec![];
        let gap = service_points(c.services * 100) - service_points(l.services);
        if gap != 0 {
            out.push(format!(
                "Public services: you pay for {}% of GDP, people so far get {}.{}%",
                c.services,
                l.services / 100,
                l.services % 100 / 10
            ));
        }
        let jobs = c.tax * 100 - l.employers;
        if jobs.abs() >= 50 {
            out.push(format!(
                "Income tax: employers have not yet {} for the new rate",
                if jobs > 0 { "cut jobs" } else { "hired" }
            ));
        }
        let health = healthy(
            c.services - d.services.units() as i32,
            c.welfare - d.welfare.units() as i32,
            self.cures(id),
        );
        if (health - l.health).abs() >= 15 {
            out.push(format!(
                "Health is slowly {}: births and deaths follow over years",
                if health > l.health {
                    "improving"
                } else {
                    "getting worse"
                }
            ));
        }
        out
    }
}
impl Modifier {
    /// A lasting change to how the country works, which takes half a year to settle in.
    pub(crate) fn settle_in(&mut self) {
        use EffectKind as E;
        if matches!(self.kind, E::Income | E::Production | E::Research) && self.amount.abs() > 1 {
            self.growing_to = Some(self.amount);
            self.amount =
                (self.amount.abs() + BONUS_MONTHS - 1) / BONUS_MONTHS * self.amount.signum();
        }
    }
}
