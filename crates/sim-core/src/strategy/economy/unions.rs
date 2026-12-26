//! Customs unions: several countries that share one market, its prices and one currency rate
//! towards the rest of the world. And what governments put in the way of trade.
use super::*;

/// What a closed road adds to the price of goods that have to go round it, in ten-thousandths.
/// AUTHORED.
pub const ECO_DETOUR: i64 = 5000;

/// What stands between one country and the rest of the world, by good.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EcoBorder {
    /// Thousandths of the sellers and of the buyers abroad who are out of reach and were not at the
    /// opening; below nothing where trade has become possible.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub no_sellers: BTreeMap<u8, i64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub no_buyers: BTreeMap<u8, i64>,
    /// Thousandths of what is made for export that the government keeps at home.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kept: BTreeMap<u8, i64>,
    /// Thousandths of the exports that cannot leave because a strait or a pipeline is shut.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub stuck: BTreeMap<u8, i64>,
    /// Thousandths of the usual traffic that a blockade stops.
    #[serde(default)]
    pub blocked: i64,
}
impl EcoBorder {
    pub fn stuck(&self, good: usize) -> i64 {
        self.stuck.get(&(good as u8)).copied().unwrap_or(0)
    }
    /// Ten-thousandths that a detour adds to the price of imports.
    pub fn dearer_imports(&self, good: usize) -> i64 {
        self.no_sellers.get(&(good as u8)).copied().unwrap_or(0) * ECO_DETOUR / 1000
    }
    /// What of the goods on sale exporters may send abroad.
    pub fn may_leave(&self, good: usize, sold: i64) -> i64 {
        sold * (1000 - self.kept.get(&(good as u8)).copied().unwrap_or(0)) / 1000
    }
    /// Ten-thousandths that exporters lose when some buyers are out of reach.
    pub fn cheaper_exports(&self, good: usize) -> i64 {
        self.no_buyers.get(&(good as u8)).copied().unwrap_or(0) * ECO_DETOUR / 1000
    }
}
impl EcoState {
    /// Members of a market, the market's own country included.
    pub fn members_of<'a>(&'a self, market: &'a str) -> impl Iterator<Item = &'a String> + 'a {
        self.lands
            .iter()
            .filter(move |(_, l)| l.market == market)
            .map(|(c, _)| c)
    }
    /// Take a country into another market. What it traded with the members now passes
    /// without merchants; what it sold to them and bought from them on leaving needs merchants again.
    pub fn join_market(&mut self, code: &str, market: &str) {
        let Some(old) = self.lands.get(code).map(|l| l.market.clone()) else {
            return;
        };
        if old == market {
            return;
        }
        // Leaving first: the trade inside the old market becomes foreign trade.
        let l = self.lands.get_mut(code).expect("a country");
        for (g, net) in std::mem::take(&mut l.near).into_iter().enumerate() {
            if eco_table().goods[g].traded {
                l.exports[g] += net.max(0);
                l.imports[g] += (-net).max(0);
            }
        }
        let own = market == code;
        if !own {
            for g in 0..ECO_GOODS {
                let sum = |pick: fn(&EcoLand) -> &Vec<i64>, inside: bool| -> i64 {
                    self.lands
                        .iter()
                        .filter(|(c, l)| c.as_str() != code && (!inside || l.market == market))
                        .map(|(_, l)| pick(l)[g])
                        .sum()
                };
                // Members buy from the newcomer in line with their part of all foreign buying.
                let sold = eco_part(
                    sum(|l| &l.imports, true),
                    1000,
                    sum(|l| &l.imports, false).max(1),
                );
                let bought = eco_part(
                    sum(|l| &l.exports, true),
                    1000,
                    sum(|l| &l.exports, false).max(1),
                );
                let l = &self.lands[code];
                let inside = (l.exports[g] * sold / 1000).min(l.imports[g] * bought / 1000);
                let l = self.lands.get_mut(code).expect("a country");
                l.exports[g] -= inside;
                l.imports[g] -= inside;
            }
        }
        // Every country keeps a market of its own for building firms. Whoever leaves a union
        // begins with its prices.
        let known = self
            .market_at(&old)
            .expect("the market of a country")
            .clone();
        match self.markets.binary_search_by(|m| m.id.as_str().cmp(market)) {
            Ok(i) if own => {
                let points = |v: &Vec<i64>| v[ECO_POINTS];
                let m = &mut self.markets[i];
                let kept = [points(&m.prices), points(&m.buys), points(&m.sells)];
                let rows = [&known.prices, &known.buys, &known.sells];
                for ((row, new), old) in [&mut m.prices, &mut m.buys, &mut m.sells]
                    .into_iter()
                    .zip(rows)
                    .zip(kept)
                {
                    row.clone_from(new);
                    row[ECO_POINTS] = old;
                }
            }
            Ok(_) => {}
            Err(i) => {
                let new = EcoMarket {
                    id: market.into(),
                    till: 0,
                    ..known
                };
                self.markets.insert(i, new);
            }
        }
        let rate = self
            .lands
            .values()
            .find(|l| l.market == market)
            .map(|l| l.rate);
        let l = self.lands.get_mut(code).expect("a country");
        l.market = market.into();
        l.rate = rate.unwrap_or(l.rate);
        // The small change of a market that nobody uses any more.
        if !self.lands.contains_key(&old) && !self.lands.values().any(|l| l.market == old) {
            let gone = self.markets.iter().position(|m| m.id == old);
            let gone = self.markets.remove(gone.expect("the old market"));
            let at = self.markets.iter().position(|m| m.id == market);
            self.markets[at.expect("the new market")].till += gone.till;
        }
    }
    /// Members of a union buy and sell abroad at one rate, the mean of their own by the size of
    /// their trade. With several, all trade would go through the member with the best.
    pub(super) fn even_rates(&mut self) {
        let mut sums: BTreeMap<String, (i128, i128)> = BTreeMap::new();
        for (code, l) in &self.lands {
            if *code != l.market {
                let s = sums.entry(l.market.clone()).or_default();
                let size = i128::from(l.flows.imports + l.flows.exports).max(1);
                s.0 += i128::from(l.rate) * size;
                s.1 += size;
            }
        }
        for l in self.lands.values_mut() {
            if let Some((sum, size)) = sums.get(&l.market) {
                l.rate = (sum / size) as i64;
            }
        }
    }
    /// What the exchange rate has to answer: imports less exports that nobody lent or gave the
    /// money for, and imports and exports together, in dollars of last week.
    pub fn eco_trade_gap(&self, code: &str) -> (i64, i64) {
        self.lands.get(code).map_or((0, 0), |l| l.trade_gap)
    }
    pub(super) fn note_gaps(&mut self, borrowed: &BTreeMap<String, i64>) {
        for (code, l) in &mut self.lands {
            let moved = borrowed.get(code).copied().unwrap_or(0);
            let (come, out) = (l.flows.imports, l.flows.exports);
            l.trade_gap = (come - out - moved - l.aid, come + out);
        }
    }
    /// The exchange rate of every market moves until its trade agrees with what it borrows and is
    /// given.
    pub(super) fn rate_week(&mut self) {
        let mut sums: BTreeMap<String, (i64, i64)> = BTreeMap::new();
        for l in self.lands.values() {
            let s = sums.entry(l.market.clone()).or_default();
            s.0 += l.trade_gap.0;
            s.1 += l.trade_gap.1;
        }
        for l in self.lands.values_mut() {
            let (gap, size) = sums[&l.market];
            let by = eco_part(gap, ECO_ONE, size.max(1)).clamp(-5000, 5000) / 60;
            l.rate = (l.rate + eco_part(l.rate, by, ECO_ONE)).clamp(2000, 50_000);
        }
        self.anchor_rates();
    }
    /// Only what currencies are worth against each other matters, so their mean by trade stays at
    /// one. Aid and other payments that no country of the campaign makes would otherwise carry
    /// all of them the same way, until the prices of the world reach the end of their band.
    pub(super) fn anchor_rates(&mut self) {
        let (mut sum, mut size) = (0, 0);
        for l in self.lands.values() {
            let trade = i128::from(l.flows.imports + l.flows.exports);
            sum += i128::from(l.rate) * trade;
            size += trade;
        }
        let mean = (sum / size.max(1)) as i64;
        if mean > 0 {
            for l in self.lands.values_mut() {
                l.rate = eco_part(l.rate, ECO_ONE, mean).clamp(2000, 50_000);
            }
        }
    }
}
/// Put countries that open in a customs union into one market: that part of their trade which
/// they do with one another needs no trade centres. `inside` is in thousandths of the smaller
/// side of the members' trade in each good.
pub fn eco_join_seeds(seeds: &mut [EcoLandSeed], market: &str, members: &[&str], inside: i64) {
    let at: Vec<usize> = (0..seeds.len())
        .filter(|i| members.contains(&seeds[*i].code.as_str()))
        .collect();
    for i in &at {
        seeds[*i].market = market.into();
        seeds[*i].near = [vec![0; ECO_GOODS], vec![0; ECO_GOODS]];
    }
    for g in 0..ECO_GOODS {
        let sold: i64 = at.iter().map(|i| seeds[*i].exports[g]).sum();
        let bought: i64 = at.iter().map(|i| seeds[*i].imports[g]).sum();
        let near = sold.min(bought) * inside / 1000;
        for i in &at {
            let s = &mut seeds[*i];
            s.near[0][g] = eco_part(s.exports[g], near, sold.max(1));
            s.near[1][g] = eco_part(s.imports[g], near, bought.max(1));
        }
    }
}
