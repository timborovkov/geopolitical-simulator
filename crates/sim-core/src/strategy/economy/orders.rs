//! Who orders what, and what that does to prices and hours.
use super::*;

/// Thousandths of fixed investment that is builders' own work; the rest is materials,
/// machines and fitting.
pub(super) const BUILDING_IN_INVESTMENT: i64 = 280;
/// Thousandths of government consumption that is the work of public employees.
pub(super) const STATE_PAY: i64 = 620;
/// Most that demand for one good may grow to, in thousandths of the opening.
pub(super) const PULL_MOST: i32 = 60_000;

/// What decides how much of an income is kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EconPolicy {
    pub tax: i32,
    pub services: i32,
    pub welfare: i32,
    pub administration: i32,
}
/// Of what shops sell to "households", the part that sectors use up at work: which sector,
/// and thousandths.
pub(in crate::strategy) fn econ_firm_use(good: Good) -> (EconSector, i64) {
    match good {
        Good::Oil => (EconSector::Services, 350),
        Good::Gas => (EconSector::Workshops, 250),
        Good::Coal => (EconSector::Workshops, 600),
        Good::Metals => (EconSector::Workshops, 500),
        Good::Grain => (EconSector::Services, 150),
        Good::Chemicals => (EconSector::Farms, 550),
        Good::Steel => (EconSector::Workshops, 800),
        Good::Machinery => (EconSector::Workshops, 900),
        Good::Vehicles => (EconSector::Services, 300),
        Good::Electronics => (EconSector::Services, 350),
        Good::Consumer => (EconSector::Services, 150),
        Good::Services => (EconSector::Services, 750),
        Good::Pharma | Good::Arms => (EconSector::Services, 0),
    }
}
/// Thousandths by which purchases follow a one-percent change of income, times ten.
fn follows_income(good: Good) -> i64 {
    match good {
        Good::Grain => 250,
        Good::Gas | Good::Coal => 450,
        Good::Oil => 700,
        Good::Pharma => 850,
        Good::Vehicles => 1250,
        Good::Electronics | Good::Services => 1350,
        _ => 900,
    }
}
fn sector_follows(s: EconSector) -> i64 {
    match s {
        EconSector::Farms => 300,
        EconSector::Workshops => 850,
        _ => 1150,
    }
}
/// Percent of a purchase made by workers, public staff, people on transfers and owners.
fn who_buys(follows: i64) -> [i64; ECON_GROUPS] {
    match follows {
        0..=500 => [56, 13, 20, 11],
        501..=1000 => [57, 16, 12, 15],
        _ => [51, 18, 7, 24],
    }
}
/// `ratio` and `power` in thousandths: 1100 to the power 500 is about 1049. Integers only, so
/// every machine agrees.
pub fn econ_power_of(ratio: i64, power: i64) -> i64 {
    if ratio == 1000 || power == 0 {
        return 1000;
    }
    const ONE: i128 = 1 << 30;
    let log = |v: i64| -> i128 {
        let v = i128::from(v.max(1));
        let top = 127 - v.leading_zeros() as i32;
        let mut x = if top <= 30 {
            v << (30 - top)
        } else {
            v >> (top - 30)
        };
        let mut out = i128::from(top) << 30;
        for bit in (0..30).rev() {
            x = x * x / ONE;
            if x >= 2 * ONE {
                x /= 2;
                out += 1 << bit;
            }
        }
        out
    };
    let e = (log(ratio) - log(1000)) * i128::from(power) / 1000;
    let whole = e.div_euclid(ONE);
    let rest = e.rem_euclid(ONE);
    // Repeated square roots of two make up the fraction.
    let mut out = ONE;
    let mut root = 2 * ONE;
    for bit in (0..30).rev() {
        root = ((root * ONE) as u128).isqrt() as i128;
        if rest & (1 << bit) != 0 {
            out = out * root / ONE;
        }
    }
    let scaled = out * 1000;
    let v = match whole {
        w if w >= 0 => (scaled << w.min(40)) / ONE,
        w => (scaled >> (-w).min(80)) / ONE,
    };
    v.clamp(1, 1_000_000_000) as i64
}
/// Income each household group keeps in a year: its part of what is earned, plus public pay
/// and transfers, less tax. The daily accounts pay by the same rules; this is their yearly
/// plan, without the days on which somebody is paid late.
pub fn econ_kept_income(
    content: &Content,
    d: &CountryDefinition,
    first_people: &[i64; ECON_GROUPS],
    people: &[i64; ECON_GROUPS],
    earned: i64,
    policy: EconPolicy,
) -> [i64; ECON_GROUPS] {
    let weight = |i: usize| {
        let share = d.households.get(i).map_or(0, |h| h.income_share);
        i128::from(share) * i128::from(people[i]) * 1000 / i128::from(first_people[i].max(1))
    };
    let whole: i128 = (0..ECON_GROUPS).map(weight).sum::<i128>().max(1);
    let everyone: i64 = people.iter().sum::<i64>().max(1);
    std::array::from_fn(|i| {
        let gross = (i128::from(earned * 70 / 100) * weight(i) / whole) as i64;
        let tax = match &content.income_taxes {
            Some(rules) => {
                let floor = |bps: u32| {
                    (i128::from(earned) * i128::from(people[i]) * i128::from(bps)
                        / (i128::from(everyone) * 10_000)) as i64
                };
                let mut due = 0i128;
                for (at, b) in rules.bands.iter().enumerate() {
                    let least = floor(b.lower_gdp_per_resident_bps.units());
                    let most = rules
                        .bands
                        .get(at + 1)
                        .map_or(gross, |b| floor(b.lower_gdp_per_resident_bps.units()));
                    let rate = rules
                        .marginal_rate_bps(b, policy.tax)
                        .map_or(0, |r| r.units());
                    due += i128::from((gross.min(most) - least).max(0)) * i128::from(rate);
                }
                (due / 10_000) as i64
            }
            None => gross * i64::from(policy.tax) / 100,
        } * i64::from(policy.administration)
            / 100;
        let services = earned * i64::from(policy.services) / 100;
        let welfare = earned * i64::from(policy.welfare) / 100;
        let given = match i {
            0 => welfare / 5,
            1 => services,
            2 => welfare * 4 / 5,
            _ => 0,
        };
        gross - tax + given
    })
}
impl EconOpening {
    /// Orders for one sector in 2000, by buyer.
    pub(super) fn orders(&self, s: usize) -> [i64; ECON_BUYERS] {
        let firms = if s == EconSector::Services as usize {
            self.upkeep.min(self.made[s])
        } else {
            0
        };
        [
            self.homes_sectors[s],
            firms,
            self.invest[s],
            self.state[s],
            0,
        ]
    }
}
impl World {
    /// Income, orders, prices and hours of one country a month from now.
    pub(super) fn econ_next(&self, content: &Content, id: &CountryId) -> Option<EconNation> {
        let state = self.st();
        let n = state.industry.nations.get(id)?;
        let c = self.countries.get(id)?;
        let d = content.country(id)?;
        let mut e = state.economy.nations.get(id)?.clone();
        let first = e.first;

        // Income: what the country earned at today's prices, shared out and taxed.
        let people = self.econ_consumers(id);
        let steady = e.steady();
        let kept = econ_kept_income(
            content,
            d,
            &first.people,
            &people,
            steady,
            EconPolicy {
                tax: c.tax,
                services: c.services,
                welfare: c.welfare,
                administration: c.administration,
            },
        );
        for (budget, kept) in e.budgets.iter_mut().zip(kept) {
            // People keep up their habits for some months.
            *budget += (kept - *budget) / 4;
        }
        self.econ_household_orders(n, &mut e, &people);

        // Companies order what their own work uses up.
        for g in Good::ALL {
            let (s, _) = econ_firm_use(*g);
            let s = s as usize;
            e.firms_pull[g.index()] = (e.sectors[s].made * 1000 / first.made[s].max(1))
                .clamp(0, i64::from(PULL_MOST)) as i32;
        }
        let upkeep: i64 = Good::ALL.iter().map(|g| upkeep_of(n, *g)).sum();
        e.sectors[EconSector::Services as usize].orders[EconBuyer::Firms as usize] =
            upkeep.min(1_000_000_000_000);

        // Investors follow the size of the economy and their mood.
        let size = steady * 1000 / first.gdp.max(1);
        let mood = 1000 + i64::from(n.home.confidence - 50) * 6;
        let goal = (size * mood / 1000).clamp(0, i64::from(PULL_MOST)) as i32;
        e.invest_pull += (goal - e.invest_pull) / 3;
        // The state orders what its budget pays for.
        let worth = steady * 1000 / first.gdp.max(1);
        // The services level is one part of what the state consumes; the rest (courts, police,
        // administration, forces) has other budgets.
        let more = i64::from(c.services - first.services) * 10_000 / econ_profile(id).spent[0];
        let goal = worth * (1000 + more).max(300) / 1000;
        let goal = if c.arrears.0 > 0 { goal * 9 / 10 } else { goal };
        let goal = goal.clamp(0, i64::from(PULL_MOST)) as i32;
        e.state_pull += (goal - e.state_pull) / 4;
        for s in 0..ECON_SECTORS {
            let place = &mut e.sectors[s];
            place.orders[EconBuyer::Investors as usize] =
                first.invest[s] * i64::from(e.invest_pull) / 1000;
            place.orders[EconBuyer::State as usize] =
                first.state[s] * i64::from(e.state_pull) / 1000;
        }
        for place in &mut e.sectors {
            place.month();
        }
        // The state pays its staff what the budget says, whatever the shops charge.
        e.sectors[EconSector::State as usize].price = 10_000;

        e.months.push(e.now);
        if e.months.len() > YEAR {
            e.months.remove(0);
        }
        if (self.day.units() / 30).is_multiple_of(YEAR as u32) {
            let year = e.year();
            e.years.push(year);
            if e.years.len() > YEARS_KEPT {
                e.years.remove(0);
            }
        }
        Some(e)
    }
    /// Four kinds of household spend what they keep on fourteen goods and four sectors.
    fn econ_household_orders(
        &self,
        n: &NationIndustry,
        e: &mut EconNation,
        people: &[i64; ECON_GROUPS],
    ) {
        let first = e.first;
        let mood = 1000 + i64::from(n.home.confidence - 50);
        let homes: [i64; GOODS] =
            std::array::from_fn(|k| first.homes[k] * (1000 - econ_firm_use(Good::ALL[k]).1) / 1000);
        let mut goods = [0i64; GOODS];
        let mut sectors = [0i64; ECON_SECTORS];
        for (group, count) in people.iter().enumerate() {
            let heads = count * 1000 / first.people[group].max(1);
            let income = e.budgets[group] * 1000 / first.income[group].max(1);
            let each = income * 1000 / heads.max(1);
            // Wishes at this income, then what the purse allows at today's prices.
            let wish = |base: i64, follows: i64, taste: i64| {
                let part = base * who_buys(follows)[group] / 100;
                i128::from(part)
                    * i128::from(heads)
                    * i128::from(econ_power_of(each, follows))
                    * i128::from(taste)
                    / 1_000_000_000
            };
            let mut usual = 0i128;
            let mut cost = 0i128;
            let mut wanted = [0i128; GOODS];
            let mut asked = [0i128; ECON_SECTORS];
            for g in Good::ALL {
                let k = g.index();
                let follows = follows_income(*g);
                usual += i128::from(homes[k] * who_buys(follows)[group] / 100);
                wanted[k] = wish(homes[k], follows, 1000 + industry_taste(*g, self.day));
                let price = e.price_at_home(n, *g);
                // The market itself lowers orders for what has become dear.
                let bought = i128::from(industry_price_answer(*g, n.home.prices[k]));
                let before = i128::from(industry_price_answer(*g, first.prices[k]));
                cost += wanted[k] * bought / before.max(1) * i128::from(price) / 10_000;
            }
            for s in EconSector::ALL {
                let k = *s as usize;
                let follows = sector_follows(*s);
                usual += i128::from(first.homes_sectors[k] * who_buys(follows)[group] / 100);
                let price = i64::from(e.sectors[k].price);
                let less = econ_power_of(price / 10, -400);
                asked[k] = wish(first.homes_sectors[k], follows, 1000) * i128::from(less) / 1000;
                cost += asked[k] * i128::from(price) / 10_000;
            }
            let purse = usual * i128::from(income) / 1000 * i128::from(mood) / 1000;
            let fits = |v: i128| (v * purse / cost.max(1)) as i64;
            for (sum, v) in goods.iter_mut().zip(wanted) {
                *sum += fits(v);
            }
            for (sum, v) in sectors.iter_mut().zip(asked) {
                *sum += fits(v);
            }
        }
        for k in 0..GOODS {
            e.homes_pull[k] = if homes[k] > 0 {
                (goods[k] * 1000 / homes[k]).clamp(0, i64::from(PULL_MOST)) as i32
            } else {
                1000
            };
        }
        for (place, v) in e.sectors.iter_mut().zip(sectors) {
            place.orders[EconBuyer::Homes as usize] = v;
        }
    }
}
impl EconPlace {
    /// Prices answer orders within months; hours follow.
    fn month(&mut self) {
        let ratio = (self.wanted() * 1000 / self.made.max(1)).clamp(200, 5000);
        let target = (10_000 + (ratio - 1000) * 9).clamp(6000, 20_000) as i32;
        self.price += (target - self.price) / 4;
        let hours = (i64::from(self.hours) * ratio / 1000).clamp(550, 1060) as i32;
        self.hours += (hours - self.hours) / 5;
    }
}
