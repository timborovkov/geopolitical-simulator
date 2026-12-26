//! How people of each profession and class would vote, and what their numbers do to parties.
use super::pockets::BEHIND;
use super::*;
use eco_job::{
    ACADEMIC, BOUND, CAPITALIST, CIVIL, CLERGY, CLERK, ENGINEER, FARMER, IDLE, INFORMAL, LABOURER,
    LANDOWNER, MANAGER, OFFICER, OPERATOR, SHOPKEEPER, SOLDIER,
};

/// Groups in [`CountryPeople::cells`]: every profession in each of the three classes.
pub const POP_CELLS: usize = ECO_JOBS * WEALTH_CLASSES;
/// The most that changes among the people move a party, in tenths of a percent.
const MOST_SHIFT: i64 = 150;

/// Where a profession stands: left to right on the economy, liberal to traditional on
/// society, on the scale of the parties. AUTHORED.
const fn outlook(job: usize) -> (i32, i32) {
    match job {
        CAPITALIST => (45, 5),
        LANDOWNER => (35, 35),
        MANAGER => (25, 0),
        ENGINEER => (5, -15),
        ACADEMIC => (-15, -35),
        CLERGY => (0, 50),
        CIVIL => (-15, -5),
        OFFICER => (10, 30),
        SHOPKEEPER => (25, 15),
        CLERK => (0, -5),
        OPERATOR => (-20, 5),
        LABOURER => (-25, 10),
        FARMER => (5, 35),
        SOLDIER => (0, 25),
        INFORMAL => (-20, 15),
        IDLE => (-30, 5),
        _ => (0, 0),
    }
}
const CLASS_RIGHT: [i32; WEALTH_CLASSES] = [-10, 0, 20];

/// How much a party appeals to a group, 100 for one that agrees with it in everything.
fn appeal(party: &Party, job: usize, class: usize) -> i64 {
    let (economy, society) = outlook(job);
    let far = (party.economy - economy - CLASS_RIGHT[class]).abs()
        + (party.society - society).abs() * 3 / 4;
    let spoken = GroupKind::ALL
        .iter()
        .zip(BEHIND)
        .any(|(k, jobs)| jobs.contains(&job) && party.speaks_for.contains(k));
    i64::from((100 - far * 2 / 3).max(10) + if spoken { 50 } else { 0 })
}
/// Votes of each group in thousandths, a row for every cell: one column for each party and
/// a last one for everybody else. Weighted by `mix` they add up to the support of today.
fn table(parties: &[&Party], mix: &[i32]) -> Vec<Vec<i64>> {
    let rest = (1000 - parties.iter().map(|p| p.support).sum::<i32>()).max(0);
    let goal: Vec<i64> = parties
        .iter()
        .map(|p| p.support)
        .chain([rest])
        .map(i64::from)
        .collect();
    let mut pull: Vec<i64> = goal.iter().map(|g| g * 1000).collect();
    let mut rows = vec![];
    for _ in 0..12 {
        rows = (0..POP_CELLS)
            .map(|cell| {
                let (job, class) = (cell / WEALTH_CLASSES, cell % WEALTH_CLASSES);
                let raw: Vec<i64> = pull
                    .iter()
                    .enumerate()
                    .map(|(i, w)| w * parties.get(i).map_or(70, |p| appeal(p, job, class)))
                    .collect();
                let all = raw.iter().sum::<i64>().max(1);
                raw.iter().map(|v| eco_part(*v, 1000, all)).collect()
            })
            .collect::<Vec<Vec<i64>>>();
        let now = polled(&rows, mix);
        for ((w, goal), now) in pull.iter_mut().zip(&goal).zip(now) {
            *w = eco_part(*w, goal * 100, now.max(1)).max(i64::from(*goal > 0));
        }
    }
    rows
}
/// Result of a vote by these groups in hundred-thousandths. Bound people have no vote.
fn polled(rows: &[Vec<i64>], mix: &[i32]) -> Vec<i64> {
    let voters = |cell: usize| {
        if cell / WEALTH_CLASSES == BOUND {
            0
        } else {
            i64::from(mix[cell])
        }
    };
    let all = (0..POP_CELLS).map(voters).sum::<i64>().max(1);
    let mut out = vec![0; rows.first().map_or(0, Vec::len)];
    for (cell, row) in rows.iter().enumerate() {
        for (o, v) in out.iter_mut().zip(row) {
            *o += v * voters(cell);
        }
    }
    out.iter().map(|v| eco_part(*v, 100, all)).collect()
}
impl World {
    fn voters(&self, id: &CountryId) -> Option<(Vec<&Party>, &CountryPeople)> {
        let p = self.politics_of(id).filter(|p| p.regime.competitive())?;
        let book = self.strategy.as_ref()?.population.countries.get(&id.0)?;
        let parties = p
            .parties
            .iter()
            .filter(|x| x.standing != PartyStanding::Underground)
            .collect();
        (book.cells.len() == POP_CELLS && book.first_cells.len() == POP_CELLS)
            .then_some((parties, book))
    }
    /// How a profession would vote today, in thousandths, the strongest party first. Empty
    /// where nobody chooses between parties.
    pub fn profession_vote(&self, id: &CountryId, job: usize) -> Vec<(PartyId, i32)> {
        let Some((parties, book)) = self.voters(id).filter(|_| job < ECO_JOBS && job != BOUND)
        else {
            return vec![];
        };
        let rows = table(&parties, &book.cells);
        let cells = job * WEALTH_CLASSES..(job + 1) * WEALTH_CLASSES;
        let heads: i64 = book.cells[cells.clone()]
            .iter()
            .map(|v| i64::from(*v))
            .sum();
        if heads == 0 {
            return vec![];
        }
        let mut out: Vec<(PartyId, i32)> = parties
            .iter()
            .enumerate()
            .map(|(i, x)| {
                let sum: i64 = cells
                    .clone()
                    .map(|c| rows[c][i] * i64::from(book.cells[c]))
                    .sum();
                (x.id.clone(), eco_part(sum, 1, heads) as i32)
            })
            .collect();
        out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        out
    }
    /// Tenths of a percent each party has won or lost since the start because professions and
    /// classes have grown or shrunk.
    pub(in crate::strategy) fn people_shift(&self, id: &CountryId, party: &PartyId) -> i32 {
        let Some((parties, book)) = self.voters(id) else {
            return 0;
        };
        let Some(at) = parties.iter().position(|x| &x.id == party) else {
            return 0;
        };
        if book.cells == book.first_cells {
            return 0;
        }
        let rows = table(&parties, &book.cells);
        let gain = polled(&rows, &book.cells)[at] - polled(&rows, &book.first_cells)[at];
        eco_part(gain, 1, 100).clamp(-MOST_SHIFT, MOST_SHIFT) as i32
    }
}
