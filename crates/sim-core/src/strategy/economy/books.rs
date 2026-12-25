//! The national accounts, read only: the same total by what was made and by who bought it.
use super::*;

/// One line of the national accounts, in millions a year at opening prices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EconLine {
    pub label: &'static str,
    pub amount: i64,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EconBooks {
    pub total: i64,
    /// Value added by every industry and sector; sums to the total.
    pub made: Vec<EconLine>,
    /// Households, investment, government, exports, imports and what went into stock; sums to
    /// the same total.
    pub spent: Vec<EconLine>,
}
impl World {
    /// Size of an economy in money: what it made over the last twelve months at the prices
    /// of the day, or the opening figure where no economy is simulated.
    pub fn econ_size(&self, content: &Content, id: &CountryId) -> i64 {
        self.econ(id)
            .map_or_else(|| gdp(content, id), |e| e.year().value)
    }
    /// Real growth of the last twelve months on the twelve before, in tenths of a percent.
    pub fn econ_growth(&self, id: &CountryId) -> i32 {
        let Some(e) = self.econ(id) else {
            return 0;
        };
        let now = e.year().volume;
        let before = match e.years.len() {
            0 => e.first.gdp,
            _ if e.months.len() < YEAR => e.first.gdp,
            len => e.years[len - 1].volume,
        };
        ((now - before) * 1000 / before.max(1)) as i32
    }
    /// Farming, industry with building, and services, in tenths of a percent of value added.
    pub fn econ_shares(&self, id: &CountryId) -> [i64; 3] {
        let (Some(e), Some(n)) = (self.econ(id), self.national_industry(id)) else {
            return [0; 3];
        };
        let mut sums = [0i64; 3];
        for g in Good::ALL {
            let kind = match g {
                Good::Grain => 0,
                Good::Services => 2,
                _ => 1,
            };
            sums[kind] += econ_added(n, *g);
        }
        for (s, place) in EconSector::ALL.iter().zip(&e.sectors) {
            let kind = match s {
                EconSector::Farms => 0,
                EconSector::Workshops | EconSector::Building => 1,
                EconSector::Services | EconSector::State => 2,
            };
            sums[kind] += place.made;
        }
        let total = sums.iter().sum::<i64>().max(1);
        sums.map(|v| v * 1000 / total)
    }
    pub fn econ_books(&self, id: &CountryId) -> EconBooks {
        let (Some(e), Some(n)) = (self.econ(id), self.national_industry(id)) else {
            return EconBooks::default();
        };
        let mut out = EconBooks::default();
        for g in Good::ALL {
            let amount = econ_added(n, *g);
            if amount != 0 {
                out.made.push(EconLine {
                    label: g.info().industry,
                    amount,
                });
            }
        }
        for (s, place) in EconSector::ALL.iter().zip(&e.sectors) {
            out.made.push(EconLine {
                label: s.label(),
                amount: place.made,
            });
        }
        out.total = out.made.iter().map(|l| l.amount).sum();

        // Goods delivered to final buyers, and those the sectors used up at work.
        let (mut homes, mut invest, mut state) = (0i64, 0i64, 0i64);
        let mut used = [0i64; ECON_SECTORS];
        for g in Good::ALL {
            let k = g.index();
            let got = |by: HomeBuyer| n.home.demand[k][by as usize] * i64::from(n.supply[k]) / 1000;
            let (s, share) = econ_firm_use(*g);
            let shops = got(HomeBuyer::Homes);
            let firms = homes_split(e, k, share, shops);
            used[s as usize] += firms;
            homes += shops - firms;
            invest += got(HomeBuyer::Builders);
            state += got(HomeBuyer::State) + got(HomeBuyer::Forces);
        }
        for (place, used) in e.sectors.iter().zip(used) {
            let wanted = place.wanted().max(1);
            // Everyone who ordered gets the same part; what a sector used up is in its bill.
            let part = |by: EconBuyer| {
                let v = i128::from(place.orders[by as usize]);
                (v * i128::from(place.made + used) / i128::from(wanted)) as i64
            };
            homes += part(EconBuyer::Homes);
            invest += part(EconBuyer::Investors);
            state += part(EconBuyer::State);
        }
        let exports: i64 = n.exported.iter().sum();
        let imports: i64 = n.imported.iter().sum();
        let stocks = out.total - homes - invest - state - exports + imports;
        out.spent = [
            ("Households", homes),
            ("Investment", invest),
            ("Government", state),
            ("Exports of goods", exports),
            ("Imports of goods", -imports),
            ("Stocks and trade costs", stocks),
        ]
        .into_iter()
        .map(|(label, amount)| EconLine { label, amount })
        .collect();
        out
    }
}
/// The part of shop sales of a good that went to companies.
fn homes_split(e: &EconNation, k: usize, share: i64, sold: i64) -> i64 {
    let firms = share * i64::from(e.firms_pull[k]);
    let homes = (1000 - share) * i64::from(e.homes_pull[k]);
    (i128::from(sold) * i128::from(firms) / i128::from((firms + homes).max(1))) as i64
}
