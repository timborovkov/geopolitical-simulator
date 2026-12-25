//! The settings and payments of a government that the campaign decides: tax rates, the size
//! of public services, transfers, and money that other parts of the game spend.
use super::*;

/// Dollars in the unit that the Treasury of a campaign counts in.
pub const ECO_MILLION: i64 = 1_000_000;
/// Food and energy that people and firms cannot do without.
const FOOD: [&str; 5] = ["grain", "meat", "fish", "produce", "groceries"];
const ENERGY: [&str; 4] = ["coal", "gas", "fuel", "electricity"];

/// The settings of a government, in percent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EcoSettings {
    pub tax: i32,
    pub offices: i32,
    pub services: i32,
    pub welfare: i32,
}
/// What the campaign and the economy last agreed on for one country.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EcoBook {
    /// Settings in percent, as the campaign shows them.
    pub tax: i32,
    /// How well the tax offices collect, in percent.
    pub offices: i32,
    pub services: i32,
    pub welfare: i32,
    /// Services at the start, and their size now in thousandths of it.
    pub first_services: i32,
    pub staffing: i64,
    /// Balances in millions after the last week; a change since then is somebody's payment.
    pub firms: i64,
    pub homes: i64,
    pub abroad: i64,
    /// What a person is used to buying a week, in thousandths of a dollar of base prices.
    pub used_to: i64,
    /// Output of a week at the start in dollars, and ten-thousandths of it by the figures
    /// published last. They appear once a year.
    pub first_output: i64,
    pub grown: i64,
    /// Building by the state at the start, in ten-thousandths of output.
    #[serde(default)]
    pub first_works: i64,
    /// Percent of duty on imports and on exports of a good that the government set itself.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub border: BTreeMap<u8, [i32; 2]>,
    /// Technologies whose effects have reached the economy, and the percent that national efforts
    /// gave industry, power and farms when they were last counted.
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub learned: std::collections::BTreeSet<String>,
    #[serde(default)]
    pub efforts: [i64; 3],
    /// What homes ordered last week, by good, in dollars at base prices.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shopped: Vec<i64>,
    /// The same for the lower, the middle and the upper class.
    #[serde(default)]
    pub shoppers: Vec<[i64; ECO_CLASSES]>,
    /// What the plants of each of the fourteen groups of goods could make a week on the first day,
    /// in dollars at base prices, and the ten-thousandths of real output that were paid as wages.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plants: Vec<i64>,
    #[serde(default)]
    pub first_pay: i64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub past: Vec<EcoPast>,
}
impl EcoState {
    /// Money that others in the campaign paid to or took from firms, homes and foreigners
    /// since last week, in dollars. The Treasury has already paid or received its side.
    pub fn enter_payments(
        &mut self,
        pops: &mut dyn EcoPops,
        land: &str,
        firms: i64,
        homes: i64,
        abroad: i64,
    ) {
        let Some(l) = self.lands.get_mut(land) else {
            return;
        };
        l.issued -= abroad;
        l.pool += firms;
        let mut left = homes;
        for p in self.places.iter().filter(|p| p.land == land) {
            let part = eco_part(homes, l.elders.get(&p.id).copied().unwrap_or(0), 1_000_000);
            if part < 0 {
                left += pops.charge(&p.id, -part);
                continue;
            }
            let heads = pops.heads(&p.id);
            let all = heads.iter().sum::<i64>().max(1);
            for (job, n) in heads.iter().enumerate() {
                let sum = eco_part(part, *n, all);
                left -= sum - pops.receive(&p.id, job, sum);
            }
        }
        // Banks take what is left over, or lend it when homes are short.
        l.pool += left;
    }
    /// Follow the settings of the government. Rates move at once, offices and schools over
    /// some years.
    pub fn follow_settings(&mut self, land: &str, now: EcoSettings) {
        let (Some(l), Some(b)) = (self.lands.get_mut(land), self.books.get_mut(land)) else {
            return;
        };
        let EcoSettings {
            tax,
            offices,
            services,
            welfare,
        } = now;
        if (tax, offices) != (b.tax, b.offices) {
            for rate in [
                &mut l.taxes.wages,
                &mut l.taxes.goods,
                &mut l.taxes.payroll,
                &mut l.taxes.dividends,
            ] {
                *rate = eco_part(
                    *rate,
                    (tax * offices).into(),
                    (b.tax * b.offices).max(1).into(),
                )
                .clamp(0, 6000);
            }
            (b.tax, b.offices) = (tax, offices);
        }
        l.transfers = (l.transfers + i64::from(welfare - b.welfare) * 100).max(0);
        b.welfare = welfare;
        b.services = services;
        if !self.week.is_multiple_of(ECO_MONTH) {
            return;
        }
        let aim = i64::from(services) * 1000 / i64::from(b.first_services.max(1));
        let before = b.staffing.max(1);
        b.staffing += (aim - before).clamp(-before / 60, before / 90);
        if b.staffing == before {
            return;
        }
        let now = b.staffing;
        for p in self.places.iter_mut().filter(|p| p.land == land) {
            for x in p.buildings.iter_mut().filter(|x| x.info().serves()) {
                x.size = eco_part(x.size, now, before).max(1);
            }
        }
    }
    /// Percent of the orders for some goods that the market of a country could meet.
    fn met(&self, land: &str, goods: &[&str]) -> i32 {
        let Some(m) = self.market_of(land) else {
            return 100;
        };
        let (mut want, mut got) = (0, 0);
        for (g, _) in (eco_table().goods.iter().enumerate())
            .filter(|(_, info)| goods.contains(&info.id.as_str()))
        {
            want += m.buys[g];
            got += m.buys[g].min(m.sells[g]);
        }
        if want == 0 {
            return 100;
        }
        eco_part(got, 100, want) as i32
    }
    pub fn food_met(&self, land: &str) -> i32 {
        self.met(land, &FOOD)
    }
    pub fn energy_met(&self, land: &str) -> i32 {
        self.met(land, &ENERGY)
    }
    /// Percent of the posts in offices, schools and hospitals that are filled.
    pub fn services_staffed(&self, land: &str) -> i32 {
        let (mut posts, mut staff) = (0, 0);
        for b in self.places_of(land).flat_map(|p| &p.buildings) {
            if b.info().serves() {
                posts += b.posts();
                staff += b.staff;
            }
        }
        eco_part(staff, 100, posts.max(1)).clamp(0, 100) as i32
    }
    pub fn people_in(&self, land: &str) -> i64 {
        self.places_of(land).map(|p| p.people).sum()
    }
    /// What a person buys a week, in thousandths of a dollar of base prices.
    pub fn bought(&self, land: &str) -> i64 {
        let Some(l) = self.lands.get(land) else {
            return 0;
        };
        let real = eco_part(l.flows.homes, ECO_ONE, l.price_level.max(1));
        eco_part(real, 1000, self.people_in(land).max(1))
    }
    /// Thousandths of the workforce that has work.
    pub fn working(&self, pops: &dyn EcoPops, land: &str) -> i64 {
        let (mut idle, mut all) = (0, 0);
        for p in self.places_of(land) {
            let heads = pops.heads(&p.id);
            idle += heads[eco_job::IDLE];
            all += heads.iter().sum::<i64>();
        }
        1000 - eco_part(idle, 1000, all.max(1))
    }
    /// Cash of firms with the investment pool, and savings of homes.
    pub fn purses_of(&self, pops: &dyn EcoPops, land: &str) -> (i64, i64) {
        let pool = self.lands.get(land).map_or(0, |l| l.pool);
        self.places_of(land).fold((pool, 0), |(firms, homes), p| {
            (
                firms + p.buildings.iter().map(|b| b.cash).sum::<i64>(),
                homes + pops.saved(&p.id),
            )
        })
    }
}
