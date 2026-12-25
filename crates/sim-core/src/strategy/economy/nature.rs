//! What weather, war and world events do to output and orders, and the reserves that governments
//! keep against them. The campaign sets the figures; the week uses them.
use super::*;

/// Weeks over which a government fills a reserve, and those in which it sells most of one. AUTHORED.
const STORE_FILLS: i64 = 78;
const STORE_SELLS: i64 = 13;
/// A reserve is opened when fewer thousandths of the orders are met, and filled only while more
/// are, so that filling it does not make the shortage it is kept for.
const STORE_OPENS: i64 = 900;
const STORE_WAITS: i64 = 950;
/// Weeks in which what lies in store would be lost: about 6% a year. AUTHORED.
const STORE_LASTS: i64 = 830;

/// A good that the government keeps in store, in dollars at base prices.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EcoStore {
    pub held: i64,
    pub goal: i64,
}
/// What is unusual in a country today; empty in an ordinary week.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct EcoWeather {
    /// Thousandths by which the output of a good is above or below the ordinary.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub output: BTreeMap<u8, i64>,
    /// The same for the taste of homes, compared with other goods for the same need.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub taste: BTreeMap<u8, i64>,
    /// Thousandths by which investors spend more or less.
    pub invest: i64,
    /// Thousandths by which the last crop was above or below an ordinary one.
    pub crop: i64,
}
impl EcoLand {
    /// What of an ordinary output is really made, by good.
    pub(in crate::strategy) fn yields(&self, good: usize, made: i64) -> i64 {
        match self.weather.output.get(&(good as u8)) {
            Some(v) => made * (1000 + v).max(0) / 1000,
            None => made,
        }
    }
    pub(super) fn taste_of(&self, good: usize) -> i64 {
        let today = self.weather.taste.get(&(good as u8)).copied().unwrap_or(0);
        self.tastes[good] * (1000 + today).max(100) / 1000
    }
    /// What the government buys for its reserves this week, and negative what it releases.
    /// `market` holds the orders and offers of last week.
    pub(super) fn store_plans(&self, market: &EcoMarket) -> Vec<(usize, i64)> {
        let mut plans = vec![];
        for (g, s) in &self.stores {
            let g = usize::from(*g);
            let gap = market.buys[g] - market.sells[g];
            let met = eco_part(market.sells[g], 1000, market.buys[g].max(1));
            let plan = if met < STORE_OPENS && s.goal > 0 {
                -s.held.min(gap)
            } else if s.goal > s.held && self.treasury > 0 && met >= STORE_WAITS {
                (s.goal - s.held).min(s.goal / STORE_FILLS + 1)
            } else if s.held > s.goal {
                -(s.held - s.goal).min((s.held + s.goal) / STORE_SELLS + 1)
            } else {
                0
            };
            if plan != 0 {
                plans.push((g, plan));
            }
        }
        plans
    }
    /// A little spoils every week, and what is empty and not wanted is forgotten.
    pub(super) fn age_stores(&mut self) {
        for s in self.stores.values_mut() {
            s.held -= s.held / STORE_LASTS;
        }
        self.stores.retain(|_, s| s.held > 0 || s.goal > 0);
    }
}
