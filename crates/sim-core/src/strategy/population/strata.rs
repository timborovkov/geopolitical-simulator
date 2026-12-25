//! The class people belong to in their own country.
//!
//! What a home can buy follows from its wealth on one scale for the world. Its class does
//! not: it follows from the profession and from income against the national median, so that
//! a rich country has a lower class and a poor one an upper class.
use super::*;
use eco_job::{
    ACADEMIC, BOUND, CAPITALIST, CIVIL, CLERGY, CLERK, ENGINEER, IDLE, LANDOWNER, MANAGER, OFFICER,
    SHOPKEEPER,
};

/// Income of one person against the national median, in percent. AUTHORED.
const OWNER_FROM: i64 = 200;
const MIDDLE_FROM: i64 = 75;
const RISEN_FROM: i64 = 150;
const RICH_FROM: i64 = 500;

impl WealthClass {
    /// The class of a profession whose people have this much of the median income, in percent.
    pub fn at_home(job: usize, percent: i64) -> Self {
        match job {
            BOUND | IDLE => Self::Lower,
            _ if percent >= RICH_FROM => Self::Upper,
            CAPITALIST | LANDOWNER if percent >= OWNER_FROM => Self::Upper,
            CAPITALIST | LANDOWNER | MANAGER | ENGINEER | ACADEMIC | CLERGY | CIVIL | OFFICER
            | SHOPKEEPER | CLERK
                if percent >= MIDDLE_FROM =>
            {
                Self::Middle
            }
            _ if percent >= RISEN_FROM => Self::Middle,
            _ => Self::Lower,
        }
    }
    /// Who belongs to it, in words.
    pub fn rule(self) -> String {
        match self {
            Self::Lower => format!(
                "Workers, farmers and the unemployed, and anybody whose household has less than {MIDDLE_FROM}% of the national median income a head."
            ),
            Self::Middle => format!(
                "Trained and office professions from {MIDDLE_FROM}% of the national median income a head, other workers from {RISEN_FROM}%, and owners who earn less than {OWNER_FROM}%."
            ),
            Self::Upper => format!(
                "Owners from {OWNER_FROM}% of the national median income a head, and anybody from {RICH_FROM}%."
            ),
        }
    }
}
impl PopulationState {
    /// Every group of people with one profession in a country: profession, people, and the
    /// thousandth part of a week's income of one of them.
    fn earners(&self, code: &str) -> Vec<(usize, i64, i64)> {
        let mut out = vec![];
        for p in self.provinces.values().filter(|p| p.counted_for == code) {
            for c in &p.communities {
                let (people, labour) = (c.count(), c.labour().max(1));
                for t in c.trades.iter().filter(|t| t.workers > 0) {
                    let heads = eco_part(people, t.heads(), labour);
                    if heads > 0 {
                        out.push((t.job.into(), heads, eco_part(t.income, 1000, heads)));
                    }
                }
            }
        }
        out
    }
    /// Income of the person in the middle, in thousandths of the unit of [`PopTrade::income`]
    /// a week. Zero where no economy is followed.
    pub fn median_income(&self, code: &str) -> i64 {
        median(&mut self.earners(code))
    }
    /// Ten-thousandths of a country's people by profession and class, class by class within
    /// each profession.
    pub(super) fn mix(&self, code: &str) -> Vec<i32> {
        let mut earners = self.earners(code);
        let middle = median(&mut earners).max(1);
        let mut sums = [0; POP_CELLS];
        for (job, heads, income) in earners {
            let class = WealthClass::at_home(job, eco_part(income, 100, middle));
            sums[job * WEALTH_CLASSES + class as usize] += heads;
        }
        let all = sums.iter().sum::<i64>().max(1);
        sums.map(|v| eco_part(v, 10_000, all) as i32).to_vec()
    }
    /// Thousandths of a country's people in each class.
    pub fn class_shares(&self, code: &str) -> [i32; WEALTH_CLASSES] {
        by_class(&self.mix(code))
    }
}
/// Thousandths in each class of what [`PopulationState::mix`] returns.
pub(super) fn by_class(mix: &[i32]) -> [i32; WEALTH_CLASSES] {
    std::array::from_fn(|c| mix.iter().skip(c).step_by(WEALTH_CLASSES).sum::<i32>() / 10)
}
fn median(earners: &mut [(usize, i64, i64)]) -> i64 {
    earners.sort_unstable_by_key(|e| e.2);
    let all: i64 = earners.iter().map(|e| e.1).sum();
    let mut seen = 0;
    for (_, heads, income) in earners {
        seen += *heads;
        if seen * 2 >= all {
            return *income;
        }
    }
    0
}
