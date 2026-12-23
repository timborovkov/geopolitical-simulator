//! How a home price forms and who wants what.
use super::*;

/// What stands between the world price and the price at home, in index hundredths.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HomePriceParts {
    pub world: i64,
    pub freight: i64,
    pub tariff: i64,
    pub detour: i64,
    pub licence: i64,
    pub season: i64,
    pub shortage: i64,
    pub glut: i64,
    pub subsidy: i64,
    pub tax: i64,
    /// What a cap takes off; never positive.
    pub cap: i64,
}
impl HomePriceParts {
    pub fn total(&self) -> i32 {
        (self.free() + self.cap).clamp(1500, 60_000) as i32
    }
    /// The price without a cap.
    pub fn free(&self) -> i64 {
        self.landed() + self.shortage + self.glut
    }
    /// What it costs to bring the good to a shop, before scarcity or glut.
    pub(super) fn landed(&self) -> i64 {
        self.world
            + self.freight
            + self.tariff
            + self.detour
            + self.licence
            + self.season
            + self.subsidy
            + self.tax
    }
}
/// How a household treats a good when money is tight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Want {
    Basic,
    Comfort,
    Luxury,
}
impl Want {
    pub fn of(good: Good) -> Self {
        match good {
            Good::Grain | Good::Gas | Good::Coal | Good::Pharma | Good::Oil => Self::Basic,
            Good::Vehicles | Good::Services | Good::Electronics => Self::Luxury,
            _ => Self::Comfort,
        }
    }
    /// Percent of an income change that shows in demand.
    fn income(self) -> i64 {
        match self {
            Self::Basic => 25,
            Self::Comfort => 90,
            Self::Luxury => 160,
        }
    }
    /// Thousandths of demand put off, or brought forward, for each point of confidence:
    /// a car can wait for better times, bread cannot.
    fn nerves(self) -> i64 {
        match self {
            Self::Basic => 0,
            Self::Comfort => 3,
            Self::Luxury => 7,
        }
    }
    /// Thousandths of demand lost for each point of price.
    fn slope(self) -> i64 {
        match self {
            Self::Basic => -2,
            Self::Comfort => -5,
            Self::Luxury => -8,
        }
    }
    /// Percent of the national bill paid by each social group.
    pub fn shares(self) -> [i64; PURSES] {
        match self {
            // Workers, farmers, clerks, professionals, owners, state staff, students,
            // pensioners, veterans, precarious.
            Self::Basic => [22, 14, 13, 9, 3, 9, 5, 12, 3, 10],
            Self::Comfort => [20, 9, 18, 17, 8, 12, 4, 7, 2, 3],
            Self::Luxury => [10, 4, 15, 27, 25, 11, 3, 3, 1, 1],
        }
    }
}
/// Percent of national growth that shows in demand for a good: richer people buy more
/// software and little more bread.
fn engel(good: Good) -> i64 {
    match good {
        Good::Grain => 55,
        Good::Coal => 60,
        Good::Gas | Good::Oil => 90,
        Good::Electronics | Good::Pharma | Good::Services => 125,
        Good::Vehicles => 115,
        _ => 100,
    }
}
/// Final demand for a good by buyer, in thousandths: homes, public services, builders,
/// forces.
fn split(good: Good) -> [i64; 4] {
    match good {
        Good::Oil => [700, 100, 100, 100],
        Good::Gas => [850, 150, 0, 0],
        Good::Coal => [700, 200, 100, 0],
        Good::Metals => [200, 150, 650, 0],
        Good::Grain => [950, 40, 0, 10],
        Good::Chemicals => [600, 200, 190, 10],
        Good::Steel => [100, 150, 730, 20],
        Good::Machinery => [180, 280, 520, 20],
        Good::Vehicles => [740, 150, 80, 30],
        Good::Electronics => [650, 240, 70, 40],
        Good::Pharma => [600, 390, 0, 10],
        Good::Consumer => [910, 70, 0, 20],
        Good::Services => [500, 420, 40, 40],
        Good::Arms => [0, 0, 0, 1000],
    }
}
/// What drives one country's final demand today.
pub(in crate::strategy::industry) struct Wants {
    /// Yearly needs outside industry at the opening, in millions.
    pub base: i64,
    pub growth: i64,
    pub taste: i64,
    /// Percent of the peacetime needs of the forces.
    pub forces: i64,
    /// Thousandths of ordinary building and of ordinary public purchases.
    pub builders: i64,
    pub state: i64,
}
fn answer_to(price: i32, slope: i64, least: i64, most: i64) -> i64 {
    (1000 + i64::from(price - 10_000) * slope / 100).clamp(least, most)
}
impl IndustryState {
    /// Yearly demand by buyer; industry's own inputs are added by the caller.
    pub(in crate::strategy::industry) fn home_wants(
        &self,
        n: &NationIndustry,
        good: Good,
        w: &Wants,
    ) -> [i64; HOME_BUYERS] {
        let price = self.national_price(n, good);
        let base = w.base * (1000 + (w.growth - 1000) * engel(good) / 100 + w.taste) / 1000;
        let shares = split(good);
        let want = Want::of(good);
        let mut homes = base * shares[0] / 1000 * answer_to(price, want.slope(), 550, 1250) / 1000
            * self.home_income_pull(n, want)
            / 1000
            * self.home_switching(n, good)
            / 1000;
        if n.home.policy(good).ration {
            homes = homes * 78 / 100;
        }
        let state =
            base * shares[1] / 1000 * answer_to(price, -1, 800, 1100) / 1000 * w.state / 1000;
        let builders =
            base * shares[2] / 1000 * answer_to(price, -3, 700, 1200) / 1000 * w.builders / 1000;
        let forces = if good == Good::Arms {
            // Cheap arms tempt ministries far more than cheap grain tempts cooks.
            base * answer_to(price, -5, 700, 1500) / 1000
        } else {
            base * shares[3] / 1000
        } * w.forces
            / 100;
        let mut out = [homes, 0, state, builders, forces, 0];
        // Traders and factories reorder when their stocks run low.
        let k = good.index();
        if n.home.is_open() {
            let short = i64::from(equilibrium_shelf(n.home.fresh[k], 0) - n.home.shelves[k]);
            let total: i64 = n.need[k];
            out[HomeBuyer::Stocks as usize] = total * short.clamp(0, 600) * 6 / 100_000;
        }
        out
    }
    /// How the real incomes of the ten social groups move demand, in thousandths.
    fn home_income_pull(&self, n: &NationIndustry, want: Want) -> i64 {
        if n.home.purse.len() != PURSES {
            return 1000;
        }
        let gap: i64 = want
            .shares()
            .iter()
            .zip(&n.home.purse)
            .map(|(share, purse)| share * i64::from(purse - 1000))
            .sum();
        let nerves = i64::from(n.home.confidence - 50) * want.nerves();
        (1000 + gap * want.income() / 10_000 + nerves).clamp(450, 1800)
    }
    /// Heating and power switch to the cheapest fuel, and dear bread sends cooks to other
    /// shelves.
    fn home_switching(&self, n: &NationIndustry, good: Good) -> i64 {
        const FUELS: [Good; 3] = [Good::Oil, Good::Gas, Good::Coal];
        if !FUELS.contains(&good) || !n.home.is_open() {
            return 1000;
        }
        let used: Vec<i64> = FUELS
            .iter()
            .filter(|g| n.need[g.index()] > 0)
            .map(|g| i64::from(self.national_price(n, *g)))
            .collect();
        let average = used.iter().sum::<i64>() / (used.len() as i64).max(1);
        let gap = i64::from(self.national_price(n, good)) - average;
        (1000 - gap * 400 / average.max(1)).clamp(800, 1200)
    }
    /// The price the home market is heading for, part by part.
    pub(in crate::strategy::industry) fn home_parts(
        &self,
        n: &NationIndustry,
        good: Good,
    ) -> HomePriceParts {
        let k = good.index();
        let world = i64::from(self.prices[k]);
        let need = n.need[k].max(1);
        let mut p = HomePriceParts {
            world,
            ..HomePriceParts::default()
        };
        // From 200 (imports a fifth or more) to -200 (exports as much).
        let lean = ((need - n.made[k]) * 1000 / need).clamp(-200, 200);
        p.freight = world * Self::freight(n) * lean / 200_000;
        p.tariff = (world + p.freight) * i64::from(n.tariffs[k]) * lean.max(0) / 20_000;
        let policy = n.home.policy(good);
        if n.home.is_open() {
            // Goods that come by back roads cost more.
            p.detour = world * i64::from(1000 - n.home.access[k]) * lean.max(0) / 1_000_000;
            p.licence = match policy.licence {
                HomeLicence::Few => world * 3 / 100,
                HomeLicence::Open => 0,
                HomeLicence::Fast => -world / 100,
            };
            p.season = match good {
                Good::Grain => world * i64::from(n.home.season[0]) / 10_000,
                Good::Oil | Good::Gas | Good::Coal => world * i64::from(n.home.season[1]) / 10_000,
                _ => 0,
            };
        }
        let before = p.landed();
        // Makers pass on about a third of what they are given.
        p.subsidy = -before * i64::from(policy.subsidy) * 35 / 10_000;
        p.tax = (before + p.subsidy) * i64::from(policy.tax) / 100;
        let landed = p.landed();
        let miss = i64::from(1000 - n.supply[k]);
        let bite = if policy.ration { 50 } else { 100 };
        p.shortage = landed * (miss * 6 + miss * miss / 45) / 10_000 * bite / 100;
        let unsold = (n.made[k] - n.need[k] - n.exported[k]).max(0) * 1000 / n.made[k].max(1);
        p.glut = -landed * unsold.min(600) * 4 / 10_000;
        if policy.cap > 0 {
            p.cap = (i64::from(policy.cap) * 100 - p.free()).min(0);
        }
        p
    }
    /// Thousandths by which importers would like to change their shipments.
    pub(in crate::strategy::industry) fn home_pull(&self, n: &NationIndustry, good: Good) -> i32 {
        let parts = self.home_parts(n, good);
        let landed = parts.landed().max(1);
        let gain = (i64::from(n.home.prices[good.index()]) - landed) * 1000 / landed;
        let wish = if gain > 60 {
            1000 + (gain - 60)
        } else if parts.cap < 0 && gain < -10 {
            1000 + (gain + 10) * 5
        } else {
            1000
        };
        wish.clamp(300, 1350) as i32
    }
    /// Thousandths of home sales that slip abroad because the price at home is held down.
    pub(in crate::strategy::industry) fn home_drain(&self, n: &NationIndustry, good: Good) -> i32 {
        let k = good.index();
        if n.home.policy(good).cap == 0 {
            return 0;
        }
        let away = i64::from(self.prices[k]) * (1000 - Self::freight(n)) / 1000;
        let gap = (away - i64::from(n.home.prices[k])) * 1000 / away.max(1);
        ((gap - 30).clamp(0, 250) * n.controls[k].percent() / 100) as i32
    }
    /// Workforce the owners want, in thousandths of a full normal shift.
    pub(in crate::strategy::industry) fn home_crew(&self, n: &NationIndustry, good: Good) -> i32 {
        let k = good.index();
        let margin = self.margin(n, good);
        let floor = if n.home.is_open() {
            // The state is slow to dismiss anyone.
            600 + i64::from(n.home.owned[k]) * 3
        } else {
            600
        };
        let keen = margin - i64::from(good.base_margin()) - 50;
        let want = if margin < 0 {
            1000 + margin * 2
        } else {
            1000 + keen.max(0) / 4
        };
        want.clamp(floor, 1060) as i32
    }
    /// Price, workforce, stocks and shipments move a day closer to where they are pulled.
    pub(in crate::strategy::industry) fn home_day(&mut self, id: &CountryId, day: CampaignDay) {
        let n = &self.nations[id];
        let mut home = n.home.clone();
        home.season = seasons(id, day);
        for g in Good::ALL {
            let k = g.index();
            let target = self.home_parts(n, *g).total();
            let gap = target - home.prices[k];
            home.prices[k] =
                (home.prices[k] + gap / 14 + gap.signum() * i32::from(gap.abs() >= 6) * 5)
                    .clamp(1500, 60_000);
            let crew = self.home_crew(n, *g) - home.staff[k];
            // Hiring takes longer than a dismissal, longer still when hands are short.
            let hire = if home.slack < -25 { 1 } else { 3 };
            home.staff[k] += crew.clamp(-4, hire);
            home.haul[k] += (self.home_pull(n, *g) - home.haul[k]).clamp(-6, 4);
            home.drain[k] += (self.home_drain(n, *g) - home.drain[k]).clamp(-5, 5);
        }
        self.nations.get_mut(id).expect("nation").home = home;
    }
}
/// Stocks traders keep at a given level of supply: thin when goods are hard to get, piled
/// up when nobody buys.
pub(in crate::strategy::industry) fn equilibrium_shelf(fresh: i32, unsold: i64) -> i32 {
    (1000 - (1000 - fresh) * 3).clamp(0, 1000) + (unsold * 2).clamp(0, 600) as i32
}
/// Food is cheapest after the harvest, fuel in summer; the south runs half a year apart.
fn seasons(id: &CountryId, day: CampaignDay) -> [i32; 2] {
    let south = matches!(id.0.as_str(), "BRA" | "ZAF");
    let at = (day.units() + if south { 182 } else { 0 }) % 365;
    // A triangle wave that starts at zero on 1 January.
    let wave = |phase: u32, size: i32| {
        let x = ((at + phase) % 365) as i32;
        let up = if x < 91 {
            x
        } else if x < 274 {
            182 - x
        } else {
            x - 365
        };
        up * size / 91
    };
    [wave(0, 350), wave(60, 400)]
}
