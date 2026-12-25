//! The only place where the economy asks who lives and works in a country.
//!
//! Today the answers come from the household accounts and the sourced workforce of 2000. A
//! population by province can take over by answering `econ_consumers`, and by reading posts,
//! pay and prices from here; nothing else in the economy counts people.
use super::*;

simple_enum!(
    /// Kinds of work, in the order a population by province uses. The last two are never offered.
    EconJob {
        Farm => "Farm workers", Industrial => "Industrial workers", Service => "Service workers",
        Public => "Public employees", Professional => "Professionals", Owners => "Owners",
        Bound => "Bound workers", Unemployed => "Unemployed",
    }
);
pub const ECON_JOBS: usize = 8;
/// Of every thousand posts in private services: professionals and owners. AUTHORED.
const SKILLED: i64 = 180;
const OWNERS: i64 = 80;

impl World {
    /// People in each household group.
    pub(super) fn econ_consumers(&self, id: &CountryId) -> [i64; ECON_GROUPS] {
        std::array::from_fn(|i| {
            self.countries
                .get(id)
                .and_then(|c| c.households.get(i))
                .map_or(0, |h| h.population.0 as i64)
        })
    }
    /// Jobs filled against ordinary times, in thousandths. Hours change first; about four
    /// tenths of the change reaches the number of people at work. AUTHORED.
    pub(crate) fn econ_jobs_open(&self, id: &CountryId) -> u128 {
        let Some(e) = self.econ(id) else {
            return 1000;
        };
        let plant: i64 = e.sectors.iter().map(|s| s.plant).sum();
        let worked: i64 = (e.sectors.iter())
            .map(|s| s.plant * i64::from(s.hours) / 1000)
            .sum();
        let hours = worked * 1000 / plant.max(1);
        (1000 + (hours - 1000) * 4 / 10).max(0) as u128
    }
    /// Posts offered in the whole country. They follow what each kind of work makes; output
    /// per worker is still that of 2000.
    pub fn econ_posts(&self, id: &CountryId) -> [i64; ECON_JOBS] {
        let (Some(e), Some(n)) = (self.econ(id), self.national_industry(id)) else {
            return [0; ECON_JOBS];
        };
        let p = econ_profile(id);
        let busy = p.hands * (1000 - p.idle);
        let first = |s: EconSector| e.first.made[s as usize];
        let now = |s: EconSector| e.sector(s).made;
        let goods = |kind: fn(Good) -> bool| -> i64 {
            Good::ALL
                .iter()
                .filter(|g| kind(**g))
                .map(|g| econ_added(n, *g))
                .sum()
        };
        // Traded goods employ the same kinds of people as the sectors they are counted with.
        let grain = goods(|g| g == Good::Grain);
        let software = goods(|g| g == Good::Services);
        let plants = goods(|g| !matches!(g, Good::Grain | Good::Services));
        let of = |jobs: i64, now: i64, first: i64| {
            (i128::from(busy) * i128::from(jobs) * i128::from(now.max(0))
                / (1000 * i128::from(first.max(1)))) as i64
        };
        let [farm, works, offices] = p.jobs;
        let open = e.first.goods;
        let public = first(EconSector::State);
        let private = first(EconSector::Services) + open[2];
        let public_jobs = offices * public / (public + private).max(1);
        let farms = of(
            farm,
            now(EconSector::Farms) + grain,
            first(EconSector::Farms) + open[0],
        );
        let industrial = of(
            works,
            now(EconSector::Workshops) + now(EconSector::Building) + plants,
            first(EconSector::Workshops) + first(EconSector::Building) + open[1],
        );
        let desks = of(
            offices - public_jobs,
            now(EconSector::Services) + software,
            private,
        );
        let skilled = desks * SKILLED / 1000;
        let owners = desks * OWNERS / 1000;
        [
            farms,
            industrial,
            desks - skilled - owners,
            of(public_jobs, now(EconSector::State), public),
            skilled,
            owners,
            0,
            0,
        ]
    }
    /// Cost of what families bought in 2000 at today's prices, in thousandths.
    pub fn econ_prices(&self, id: &CountryId) -> i32 {
        let (Some(e), Some(n)) = (self.econ(id), self.national_industry(id)) else {
            return 1000;
        };
        let (mut before, mut now) = (0i128, 0i128);
        for g in Good::ALL {
            let v = i128::from(e.first.homes[g.index()]);
            before += v;
            now += v * i128::from(e.price_at_home(n, *g)) / 10_000;
        }
        for (v, s) in e.first.homes_sectors.iter().zip(&e.sectors) {
            before += i128::from(*v);
            now += i128::from(*v) * i128::from(s.price) / 10_000;
        }
        (now * 1000 / before.max(1)) as i32
    }
}
