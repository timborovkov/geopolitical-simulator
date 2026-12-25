//! What a country's money is worth abroad: regimes, reserves, pressure and crises.
//!
//! Two measures are kept apart. `PublicFinance::currency` is the real value, after
//! differences in prices, and is what trade and foreign debt feel. `CurrencyRecord::quote`
//! is the rate on the board, which also carries inflation. A peg holds the quote, so
//! prices that rise faster at home make the currency dearer and dearer until it breaks.
//!
//! Reserves are the central bank's holdings abroad. They are not cash: buying them moves
//! treasury cash to the external account, selling them moves it back, and what the bank
//! spends to hold a rate leaves the reserves only.
use super::*;

simple_enum!(
    /// How a government lets its currency be priced.
    CurrencyRegime { Float => "Floating", Managed => "Managed float", Peg => "Fixed rate", Union => "Shared currency" }
);
impl CurrencyRegime {
    pub fn text(self) -> &'static str {
        match self {
            Self::Float => "The market sets the rate. It absorbs shocks and can swing hard.",
            Self::Managed => {
                "The bank smooths the swings with its reserves. It works while they last."
            }
            Self::Peg => {
                "One fixed rate. Prices stay calmer, but reserves drain if the rate is wrong."
            }
            Self::Union => "One currency and one bank for several countries. No devaluation.",
        }
    }
}
/// The rate on the board at the start of the campaign.
pub const QUOTE_OPENING: i64 = 1_000_000_000;
/// Reserves below this share of output, in basis points, make markets nervous.
pub const SAFE_RESERVES: i64 = 400;
pub const CURRENCY_REST_DAYS: u32 = 360;
pub const UNION_PREPARATION_DAYS: u32 = 540;
const EMPTY_RESERVES: i64 = 80;
const MOST_RESERVES: i64 = 6000;
const LOWEST: i32 = 3000;
const HIGHEST: i32 = 16_000;
/// Money others keep in their own reserves. AUTHORED for the start of the campaign.
pub(super) const TRUSTED_ISSUERS: [&str; 4] = ["USA", "DEU", "FRA", "JPN"];
/// One unit is one unit of January 2000.
pub const SAME_UNIT: i64 = 1_000_000;
/// Room for a currency that lost three zeros several times over.
pub(super) const MOST_QUOTE: i64 = 1_000_000_000_000_000;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CurrencyUnion {
    pub name: String,
    pub members: Vec<CountryId>,
    #[serde(default = "euro_code")]
    pub code: String,
    /// The bank that sets one rate for all members.
    #[serde(default = "euro_bank")]
    pub bank: String,
    /// A union can hold its rate against another currency, as the franc zones do.
    #[serde(default)]
    pub tie: Option<MoneyTie>,
    #[serde(default = "by_size")]
    pub votes: MoneyVotes,
    /// Most debt a member may owe, in percent of output; 0 for no rule.
    #[serde(default)]
    pub debt_limit: i32,
    /// Large enough for the world to save in it.
    #[serde(default = "yes")]
    pub trusted: bool,
}
fn by_size() -> MoneyVotes {
    MoneyVotes::BySize
}
fn yes() -> bool {
    true
}
fn euro_code() -> String {
    EURO.into()
}
fn euro_bank() -> String {
    "European Central Bank".into()
}
/// Campaigns saved while there was only one union hold it alone, or nothing.
pub(super) fn one_or_more_unions<'de, D: serde::Deserializer<'de>>(
    from: D,
) -> Result<Vec<CurrencyUnion>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Shape {
        Many(Vec<CurrencyUnion>),
        One(CurrencyUnion),
        None,
    }
    Ok(match Shape::deserialize(from)? {
        Shape::Many(list) => list,
        Shape::One(union) => vec![union],
        Shape::None => vec![],
    })
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SwapLine {
    pub from: CountryId,
    pub amount: i64,
    pub until: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CurrencyCrisis {
    pub day: CampaignDay,
    /// How much of its value the currency lost at once, in basis points.
    pub drop: i32,
}
/// One country's money. Defaults let campaigns saved before currencies existed go on.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct CurrencyRecord {
    pub regime: CurrencyRegime,
    /// Limits on moving money abroad.
    pub controls: bool,
    pub quote: i64,
    /// What a fixed rate follows. A fixed rate without one follows the average of the world.
    pub tie: Option<MoneyTie>,
    pub reserves: i64,
    /// How hard the market leans on the rate, 0 to 100.
    pub pressure: i32,
    /// The trade balance this country is used to, in basis points of output.
    pub usual_trade: Option<i32>,
    /// The balance at the last month's end.
    pub trade: i32,
    pub swap: Option<SwapLine>,
    pub crises: Vec<CurrencyCrisis>,
    /// The bank keeps its rate high for the currency's sake until this day.
    pub defended_until: Option<CampaignDay>,
    /// Day on which the shared currency replaces this one.
    pub joining: Option<CampaignDay>,
    /// Day on which a prepared exit from the shared currency takes place.
    pub leaving: Option<CampaignDay>,
    /// The money given up for the shared one.
    pub entry: Option<MoneyGivenUp>,
    /// The country gave up its treaty right to stay out of the euro.
    pub opt_out_ended: bool,
    /// Yearly rise of prices the central bank aims for.
    pub target: i32,
    /// Yearly rise of wages.
    pub wages: i32,
    /// What a wage buys; 10 000 at the start.
    pub real_pay: i32,
    pub price_controls: bool,
    /// Price rises that controls have only put off.
    pub held_back: i32,
    pub subsidies: bool,
    pub wage_pact: Option<CampaignDay>,
    pub reforms: u32,
    /// How many units of January 2000 one unit is worth now, in millionths. New money with
    /// three zeros fewer makes it a thousand times larger. The quote counts it in.
    pub old_units: i64,
    pub real_history: Vec<i32>,
    /// The quote as a share of its opening, in ten-thousandths.
    pub quote_history: Vec<i32>,
    pub price_history: Vec<i32>,
    pub reserve_history: Vec<i64>,
}
impl Default for CurrencyRecord {
    fn default() -> Self {
        Self {
            regime: CurrencyRegime::Float,
            controls: false,
            quote: QUOTE_OPENING,
            tie: None,
            reserves: 0,
            pressure: 0,
            usual_trade: None,
            trade: 0,
            swap: None,
            crises: vec![],
            defended_until: None,
            joining: None,
            leaving: None,
            entry: None,
            opt_out_ended: false,
            target: ORDINARY_INFLATION,
            wages: ORDINARY_INFLATION,
            real_pay: 10_000,
            price_controls: false,
            held_back: 0,
            subsidies: false,
            wage_pact: None,
            reforms: 0,
            old_units: SAME_UNIT,
            real_history: vec![],
            quote_history: vec![],
            price_history: vec![],
            reserve_history: vec![],
        }
    }
}
simple_enum!(
    /// Where an opening figure about a currency comes from.
    CurrencySource {
        WorldBank => "World Bank: total reserves including gold (FI.RES.TOTL.CD) over GDP (NY.GDP.MKTP.CD), 1999",
        Authored => "Game value: no official figure or statement could be read",
    }
);
#[derive(Clone, Copy, Debug)]
pub struct CurrencyOpening {
    pub country: &'static str,
    /// Limits on moving money abroad. A game value everywhere.
    pub controls: bool,
    /// Basis points of GDP.
    pub reserves: i32,
    pub reserves_source: CurrencySource,
}
use CurrencyRegime as R;
use CurrencySource as C;
pub(in crate::strategy) const fn currency_of(
    country: &'static str,
    controls: bool,
    reserves: i32,
    reserves_source: CurrencySource,
) -> CurrencyOpening {
    CurrencyOpening {
        country,
        controls,
        reserves,
        reserves_source,
    }
}
/// Reserves were read on 23 December 2026 and rounded to a tenth of a percent of GDP.
#[rustfmt::skip]
pub const CURRENCY_OPENINGS: [CurrencyOpening; 15] = [
    currency_of("BRA", false, 610, C::WorldBank),
    currency_of("CHN", true, 1460, C::WorldBank),
    currency_of("CUB", true, 300, C::Authored),
    currency_of("DEU", false, 420, C::WorldBank),
    currency_of("FRA", false, 460, C::WorldBank),
    currency_of("GBR", false, 270, C::WorldBank),
    currency_of("IND", true, 780, C::WorldBank),
    currency_of("IRN", true, 800, C::Authored),
    currency_of("JPN", false, 630, C::WorldBank),
    currency_of("MMR", true, 390, C::WorldBank),
    currency_of("PRK", true, 200, C::Authored),
    currency_of("RUS", false, 630, C::WorldBank),
    currency_of("SAU", false, 1130, C::WorldBank),
    currency_of("USA", false, 140, C::WorldBank),
    currency_of("ZAF", false, 490, C::WorldBank),
];
/// Every opening currency, those of later countries last.
pub fn currency_openings() -> impl Iterator<Item = &'static CurrencyOpening> {
    static FIRST: &[CurrencyOpening] = &CURRENCY_OPENINGS;
    FIRST.iter().chain(power_kits().iter().map(|k| &k.currency))
}
impl CurrencyRecord {
    pub(super) fn opening(content: &Content, id: &CountryId, inflation: i32) -> Self {
        let base = Self {
            wages: inflation,
            ..Self::default()
        };
        match currency_openings().find(|o| o.country == id.0) {
            Some(o) => Self {
                regime: currency_use(&id.0).map_or(R::Float, |u| u.arrangement.regime()),
                tie: opening_tie(&id.0),
                controls: o.controls,
                reserves: bps(content, id, o.reserves),
                // Changes over the first year count from the opening day.
                quote_history: vec![10_000],
                real_history: vec![10_000],
                ..base
            },
            None => base,
        }
    }
    pub(super) fn valid(&self, day: CampaignDay, size: i64, member: bool) -> bool {
        (self.regime == CurrencyRegime::Union) == member
            && (1..=MOST_QUOTE).contains(&self.quote)
            && self.old_units > 0
            && (self.leaving.is_none() || member)
            && (self.entry.as_ref())
                .is_none_or(|e| member && e.old_units > 0 && e.quote > 0 && e.shared > 0)
            && (self.tie.is_none() || self.regime == CurrencyRegime::Peg)
            && self.tie.as_ref().is_none_or(|t| t.parity > 0)
            // Output can fall while the reserves stay: a few times a year of it is still sound.
            && (0..=size.saturating_mul(4)).contains(&self.reserves)
            && (0..=100).contains(&self.pressure)
            && (0..=1000).contains(&self.target)
            && (LOWEST_INFLATION..=MAX_INFLATION).contains(&self.wages)
            && (4000..=20_000).contains(&self.real_pay)
            && (0..=MAX_INFLATION).contains(&self.held_back)
            && self.swap.as_ref().is_none_or(|s| s.amount > 0)
            && self
                .crises
                .iter()
                .all(|c| c.day <= day && (0..=10_000).contains(&c.drop))
            && self.crises.len() <= 20
            && self.real_history.len() <= HISTORY
            && self.quote_history.len() <= HISTORY
            && self.price_history.len() <= HISTORY
            && self.reserve_history.len() <= HISTORY
    }
}
fn push<T>(list: &mut Vec<T>, value: T, most: usize) {
    list.push(value);
    if list.len() > most {
        list.remove(0);
    }
}

impl World {
    /// Campaigns saved before currencies existed get the opening records once.
    pub(super) fn open_older_currencies(&mut self, content: &Content) {
        let f = self.fin();
        let blank = CurrencyRecord::default();
        if !f.currency_unions.is_empty() || f.nations.values().any(|p| p.money != blank) {
            return;
        }
        let unions = opening_unions(f.nations.keys());
        let ids: Vec<CountryId> = f.nations.keys().cloned().collect();
        for id in &ids {
            let prices = self.purse(id).inflation;
            self.purse_mut(id).money = CurrencyRecord::opening(content, id, prices);
        }
        self.fin_mut().currency_unions = unions;
    }
    pub(in crate::strategy) fn coin(&self, id: &CountryId) -> &CurrencyRecord {
        &self.purse(id).money
    }
    pub(super) fn coin_mut(&mut self, id: &CountryId) -> &mut CurrencyRecord {
        &mut self.purse_mut(id).money
    }
    /// The countries that share this one's currency, itself included.
    pub fn currency_union_of(&self, id: &CountryId) -> Option<&CurrencyUnion> {
        let unions = &self.finance_state()?.currency_unions;
        unions.iter().find(|u| u.members.contains(id))
    }
    /// The euro, while it has members.
    pub fn euro_union(&self) -> Option<&CurrencyUnion> {
        let unions = &self.finance_state()?.currency_unions;
        unions.iter().find(|u| u.code == EURO)
    }
    /// Is this money others save in?
    pub fn currency_trusted(&self, id: &CountryId) -> bool {
        TRUSTED_ISSUERS.contains(&id.0.as_str())
            && self.purse(id).rating >= 15
            && self.purse(id).inflation < 800
            || self
                .currency_union_of(id)
                .is_some_and(|u| u.tie.is_none() && u.trusted)
    }
    /// Reserves and a friend's promise together, in basis points of output.
    pub fn currency_cover(&self, content: &Content, id: &CountryId) -> i64 {
        let m = self.coin(id);
        let line = m.swap.as_ref().map_or(0, |s| s.amount);
        (m.reserves + line) * 10_000 / self.gdp(content, id)
    }
    /// What the currency ought to be worth, reason by reason, around 10 000.
    pub fn currency_value_parts(&self, content: &Content, id: &CountryId) -> Vec<(String, i32)> {
        let p = self.purse(id);
        let m = &p.money;
        let polity = self.polity(id);
        // Limits on moving money blunt both greed and fear.
        let flows = if m.controls { 2 } else { 1 };
        let mut out = vec![];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                out.push((label.to_string(), v));
            }
        };
        let world = NEUTRAL_RATE - ORDINARY_INFLATION + (self.fin().world_rate - 260) / 2;
        add(
            "Interest after inflation",
            ((p.bank.rate - p.expected_inflation - world) * 3).clamp(-1500, 1500) / flows,
        );
        if let Some(usual) = m.usual_trade {
            let better = m.trade - usual - self.fin().trade_drift;
            add("Trade with the world", (better * 2).clamp(-1500, 1500));
        }
        let trusted = self.currency_trusted(id);
        if !trusted {
            let cover = self.currency_cover(content, id);
            add(
                "Thin reserves",
                -((SAFE_RESERVES - cover).clamp(0, SAFE_RESERVES) as i32),
            );
        }
        let panic = self.fin().panic;
        if trusted {
            add("A safe place in bad times", panic * 8);
        } else {
            add(
                "Nervous investors",
                -(panic * (19 - p.rating)).min(1500) / flows,
            );
        }
        let before = p.rating_history.first().copied().unwrap_or(p.rating);
        add(
            "Change in credit rating",
            ((p.rating - before) * 70).clamp(-700, 700),
        );
        add(
            "Rising prices",
            -((p.inflation - 400) / 2).clamp(0, 2000) / flows,
        );
        add(
            "Money printed",
            -((p.printed * 30_000 / self.gdp(content, id)).min(2500) as i32),
        );
        add("Unrest", -((polity.unrest - 40) * 15).max(0) / flows);
        if polity.upheaval.is_some() || polity.transition.is_some() {
            add("Fight for power", -800 / flows);
        }
        add("War", -(self.st().wars_of(id).count().min(2) as i32) * 500);
        add(
            "Barred from foreign banks",
            -(self.credit_barred(id) as i32 * 150).min(900),
        );
        if self.stopped_debt(id) > 0 {
            add("Default", -2000);
        }
        out.sort_by_key(|(_, v)| -v.abs());
        out
    }
    pub fn currency_fair_value(&self, content: &Content, id: &CountryId) -> i32 {
        let sum: i32 = self
            .currency_value_parts(content, id)
            .iter()
            .map(|p| p.1)
            .sum();
        (10_000 + sum).clamp(LOWEST + 500, HIGHEST - 2000)
    }
    pub(super) fn trade_share(&self, content: &Content, id: &CountryId) -> i32 {
        let t = self.home_trade_value(id);
        ((t.exports - t.imports) * 10_000 / self.gdp(content, id)) as i32
    }
    /// Real value now against `months` ago, in basis points.
    pub fn currency_change(&self, id: &CountryId, months: usize) -> i32 {
        let p = self.purse(id);
        let h = &p.money.real_history;
        let then = h
            .len()
            .checked_sub(months)
            .and_then(|i| h.get(i))
            .or(h.first())
            .copied()
            .unwrap_or(p.currency);
        (p.currency - then) * 100 / (then / 100).max(1)
    }
    /// The rate on the board now against `months` ago, in basis points.
    pub fn currency_quote_change(&self, id: &CountryId, months: usize) -> i32 {
        let h = &self.coin(id).quote_history;
        let then = h
            .len()
            .checked_sub(months + 1)
            .and_then(|i| h.get(i))
            .or(h.first());
        match (then, h.last()) {
            (Some(a), Some(b)) if *a > 0 => {
                ((i64::from(*b) - i64::from(*a)) * 10_000 / i64::from(*a)) as i32
            }
            _ => 0,
        }
    }

    /// Move the real value and carry the quote along, prices included.
    fn move_currency(&mut self, id: &CountryId, real: i32) {
        let abroad = self.fin().world_prices;
        let p = self.purse_mut(id);
        let old = i128::from(p.currency);
        p.currency = real.clamp(LOWEST, HIGHEST);
        let drift = 120_000 + i128::from(p.inflation - abroad);
        let q = i128::from(p.money.quote) * i128::from(p.currency) * 120_000 / (old * drift);
        p.money.quote = (q as i64).clamp(1, MOST_QUOTE);
    }
    /// Hold the quote, times `ratio` in millionths: prices alone move the real value.
    fn hold_quote(&mut self, id: &CountryId, ratio: i64) {
        let abroad = self.fin().world_prices;
        let p = self.purse_mut(id);
        let drift = 120_000 + i64::from(p.inflation - abroad);
        let real = i64::from(p.currency) * ratio / 1_000_000 * drift / 120_000;
        p.currency = (real as i32).clamp(LOWEST, HIGHEST);
        let q = i128::from(p.money.quote) * i128::from(ratio) / 1_000_000;
        p.money.quote = (q as i64).clamp(1, MOST_QUOTE);
    }
    /// A sudden revaluation at the government's or the market's order, in basis points.
    pub(super) fn jump_currency(&mut self, id: &CountryId, by: i32) {
        let p = self.purse_mut(id);
        let old = p.currency;
        p.currency = (old + old * by / 10_000).clamp(LOWEST, HIGHEST);
        let q = i128::from(p.money.quote) * i128::from(p.currency) / i128::from(old);
        p.money.quote = (q as i64).clamp(1, MOST_QUOTE);
        self.renew_tie(id);
    }
    /// After a step up or down, a fixed rate holds the new level against its anchor.
    pub(super) fn renew_tie(&mut self, id: &CountryId) {
        if let Some(t) = &self.coin(id).tie {
            let tie = self.tie_to(&t.to, self.coin(id).quote);
            self.coin_mut(id).tie = Some(tie);
        }
    }
    /// Fix a rate where it stands, or let go of the anchor.
    pub(super) fn set_regime(&mut self, id: &CountryId, regime: CurrencyRegime) {
        let tie = (regime == R::Peg).then(|| {
            let to = self.usual_anchor(id);
            self.tie_to(&to, self.coin(id).quote)
        });
        let m = self.coin_mut(id);
        (m.regime, m.tie) = (regime, tie);
    }
    /// A fixed rate goes where its anchor goes.
    fn follow_anchor(&mut self, id: &CountryId) {
        let Some(tie) = self.coin(id).tie.clone() else {
            // A record from before anchors were kept: it is tied from today.
            let tie = self.tie_to(&self.usual_anchor(id), self.coin(id).quote);
            self.coin_mut(id).tie = Some(tie);
            self.hold_quote(id, 1_000_000);
            return;
        };
        let Some(quote) = self.tied_quote(&tie) else {
            // Nobody issues the anchor any more.
            let tie = self.tie_to(BASKET, self.coin(id).quote);
            self.coin_mut(id).tie = Some(tie);
            self.hold_quote(id, 1_000_000);
            return;
        };
        self.follow_quote(id, quote);
    }
    /// Take over a quote that others decide; the real value moves with it and with prices.
    fn follow_quote(&mut self, id: &CountryId, quote: i64) {
        let old = i128::from(self.coin(id).quote);
        let ratio = i128::from(quote) * 1_000_000 / old.max(1);
        self.hold_quote(id, i64::try_from(ratio).unwrap_or(i64::MAX));
        self.coin_mut(id).quote = quote;
    }
    fn market_noise(&self, id: &CountryId) -> i32 {
        let width = 70 + (19 - self.purse(id).rating) * 8;
        self.roll(&format!("currency:{}", id.0), 2 * width + 1) - width
    }
    /// Every balance has another side, so only what sets a country apart moves its currency.
    pub(super) fn measure_world_trade(&mut self, content: &Content) {
        let ids: Vec<CountryId> = self.fin().nations.keys().cloned().collect();
        let (mut weight, mut drift, mut prices) = (0i64, 0i64, 0i64);
        for id in &ids {
            let now = self.trade_share(content, id);
            let w = self.gdp(content, id) / 1000;
            let p = self.purse_mut(id);
            let usual = p.money.usual_trade.get_or_insert(now);
            // People grow used to a new balance over some years.
            *usual += (now - *usual) / 30;
            let moved = i64::from(now - *usual);
            p.money.trade = now;
            weight += w;
            drift += w * moved.clamp(-1000, 1000);
            prices += w * i64::from(p.inflation.min(1500));
        }
        let f = self.fin_mut();
        f.trade_drift = (drift / weight.max(1)) as i32;
        f.world_prices = (prices / weight.max(1)) as i32;
    }
    /// Every shared currency moves once a month for all its members, tied ones last.
    pub(super) fn step_currency_unions(&mut self, content: &Content) {
        let mut unions = self.fin().currency_unions.clone();
        unions.sort_by_key(|u| u.tie.is_some());
        for u in unions {
            let quote = match &u.tie {
                Some(tie) => self.tied_quote(tie),
                None => None,
            };
            let quote = quote.unwrap_or_else(|| self.free_union_quote(content, &u));
            for id in &u.members {
                self.follow_quote(id, quote);
            }
        }
    }
    /// Where the market takes a shared currency, from its members weighed by size.
    fn free_union_quote(&self, content: &Content, u: &CurrencyUnion) -> i64 {
        let (mut weight, mut fair, mut real, mut prices) = (0i64, 0i64, 0i64, 0i64);
        for id in &u.members {
            let w = (self.gdp(content, id) / 1000).max(1);
            weight += w;
            fair += w * i64::from(self.currency_fair_value(content, id));
            real += w * i64::from(self.purse(id).currency);
            prices += w * i64::from(self.purse(id).inflation);
        }
        let (fair, real, prices) = (fair / weight, real / weight, prices / weight);
        let key = if u.code == EURO {
            "currency-union".to_string()
        } else {
            format!("currency-union:{}", u.code)
        };
        let noise = i64::from(self.roll(&key, 141) - 70);
        let new = real + (fair - real) / 7 + noise;
        let drift = 120_000 + prices - i64::from(self.fin().world_prices);
        let ratio = new * 1_000_000 / real.max(1) * 120_000 / drift;
        let old = self.coin(&u.members[0]).quote;
        let quote = i128::from(old) * i128::from(ratio) / 1_000_000;
        (quote as i64).clamp(1, MOST_QUOTE)
    }
    pub(super) fn step_currency(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        let size = self.gdp(content, id);
        let m = self.coin_mut(id);
        if m.defended_until.is_some_and(|d| d <= day) {
            m.defended_until = None;
        }
        if m.swap.as_ref().is_some_and(|s| s.until <= day) {
            m.swap = None;
            self.event(
                id,
                false,
                "A friend's promise to support the currency runs out.",
            );
        }
        let before = self.purse(id).currency;
        let fair = self.currency_fair_value(content, id);
        let gap = fair - before;
        let noise = self.market_noise(id);
        let regime = self.coin(id).regime;
        match regime {
            R::Union => {}
            R::Float => {
                // Most months are calm; now and then the market moves all at once.
                let jump = if self.roll(&format!("currency-jump:{}", id.0), 100) < 3 {
                    (gap.signum() * 300 + gap / 4).clamp(-900, 900)
                } else {
                    0
                };
                self.move_currency(id, before + gap / 7 + noise + jump);
            }
            R::Managed => {
                self.move_currency(id, before + gap / 14 + noise / 2);
                self.spend_reserves(content, id, i64::from(gap) * size / 10_000 / 70);
            }
            R::Peg => {
                self.follow_anchor(id);
                self.spend_reserves(content, id, i64::from(gap) * size / 10_000 / 60);
            }
        }
        self.step_pressure(content, id, fair);
        let worth = self.purse(id).currency;
        self.revalue_fund(id, before, worth);
        let share = self.quote_share(id);
        let m = self.coin_mut(id);
        push(&mut m.real_history, worth, HISTORY);
        push(&mut m.quote_history, share, HISTORY);
        let held = m.reserves;
        push(&mut m.reserve_history, held, HISTORY);
        self.finish_joining(content, id);
    }
    /// The bank buys or sells its own currency; only reserves change hands.
    fn spend_reserves(&mut self, content: &Content, id: &CountryId, by: i64) {
        let size = self.gdp(content, id);
        // Banks stop piling up money abroad once they hold plenty.
        let have = self.coin(id).reserves * 10_000 / size;
        let by = if by > 0 {
            by * (MOST_RESERVES - have).max(0) / MOST_RESERVES
        } else {
            by
        };
        let m = self.coin_mut(id);
        m.reserves = (m.reserves + by).clamp(0, size.max(m.reserves));
    }
    /// Why traders bet against the currency, reason by reason, on a scale of 0 to 100.
    pub fn currency_pressure_parts(&self, content: &Content, id: &CountryId) -> Vec<(String, i32)> {
        self.pressure_parts(content, id, self.currency_fair_value(content, id))
    }
    fn pressure_parts(&self, content: &Content, id: &CountryId, fair: i32) -> Vec<(String, i32)> {
        let p = self.purse(id);
        let m = &p.money;
        let held = matches!(m.regime, R::Peg | R::Managed);
        let mut out = vec![(
            "Dearer than it is worth".to_string(),
            (p.currency - fair) / if m.regime == R::Peg { 32 } else { 45 },
        )];
        let mut add = |label: &str, v: i32| out.push((label.to_string(), v));
        if held {
            let cover = self.currency_cover(content, id);
            add("Thin reserves", ((SAFE_RESERVES - cover).max(0) / 9) as i32);
            add(
                "Savers doubt a rate held while prices run away",
                self.price_doubt(id),
            );
        }
        if !self.currency_trusted(id) {
            add("Nervous investors", self.fin().panic * (19 - p.rating) / 40);
        }
        if m.controls {
            let sum: i32 = out.iter().map(|p| p.1).sum();
            out.push(("Limits on moving money".into(), -(sum.max(0) / 3)));
        }
        if m.defended_until.is_some() {
            out.push(("The bank defends it".into(), -12));
        }
        out.retain(|p| p.1 != 0);
        out
    }
    /// Prices that rise fast wear down a held rate. A bank of its own and prices that clearly
    /// calm down win the savers back.
    fn price_doubt(&self, id: &CountryId) -> i32 {
        let p = self.purse(id);
        let mut doubt = ((p.inflation - 1000) / 150).clamp(0, 22);
        if p.bank.mandate == BankMandate::Independent {
            doubt = doubt * 2 / 3;
        }
        let h = &p.money.price_history;
        let before = h[h.len().saturating_sub(12)..].first();
        if before.is_some_and(|b| p.inflation < b - b / 5) {
            doubt /= 2;
        }
        doubt
    }
    fn step_pressure(&mut self, content: &Content, id: &CountryId, fair: i32) {
        let held = matches!(self.coin(id).regime, R::Peg | R::Managed);
        let dear = self.purse(id).currency - fair;
        let goal: i32 = self
            .pressure_parts(content, id, fair)
            .iter()
            .map(|p| p.1)
            .sum();
        let goal = goal.clamp(0, 100);
        let attacked = held && self.speculators_strike(id, dear);
        let m = self.coin_mut(id);
        let old = m.pressure;
        if attacked {
            m.pressure += 42;
        }
        m.pressure += (goal - m.pressure) / 3 + (goal - m.pressure).signum();
        m.pressure = m.pressure.clamp(0, 100);
        let now = m.pressure;
        if !held {
            return;
        }
        if id == &self.player && old < 45 && now >= 45 {
            self.event(
                id,
                true,
                "Traders bet against the currency. The bank spends reserves to hold it.",
            );
        }
        if now >= 55 {
            // Savers run for the door, and the bank has to meet them.
            let run = self.gdp(content, id) * i64::from(now - 50) / 5000;
            self.spend_reserves(content, id, -run);
        }
        let m = self.coin(id);
        let size = self.gdp(content, id);
        if m.reserves * 10_000 / size < EMPTY_RESERVES && !self.draw_swap(content, id) && now >= 35
        {
            self.currency_crisis(content, id);
        }
    }
    /// Now and then big traders bet against a rate they think is too good to last.
    fn speculators_strike(&self, id: &CountryId, dear: i32) -> bool {
        if self.currency_trusted(id) {
            return false;
        }
        let p = self.purse(id);
        let doubt =
            8 + dear.clamp(0, 3000) / 50 + self.fin().panic / 3 + (SAFE_GRADE - p.rating).max(0);
        let doubt = if p.money.controls { doubt / 2 } else { doubt };
        self.roll(&format!("attack:{}", id.0), 1000) < doubt
    }
    /// A friend steps in: its reserves become yours, and you owe them back.
    fn draw_swap(&mut self, content: &Content, id: &CountryId) -> bool {
        let Some(line) = self.coin_mut(id).swap.take() else {
            return false;
        };
        let lent = line.amount.min(self.coin(&line.from).reserves);
        if lent <= 0 {
            return false;
        }
        self.coin_mut(&line.from).reserves -= lent;
        self.coin_mut(id).reserves += lent;
        let rate = self.fin().world_rate + 50;
        self.bond_owed_to_state(id, &line.from, Money(lent), rate, BondTerm::Medium);
        let (me, friend) = (name(content, id), name(content, &line.from));
        self.world_news(
            &[id, &line.from],
            &format!(
                "{friend} lends {me} reserves worth {} to hold its currency.",
                money_text(lent)
            ),
        );
        true
    }
    /// The market wins: the fixed or managed rate is gone and the currency falls.
    pub fn currency_crisis(&mut self, content: &Content, id: &CountryId) {
        if self.strategy.is_none() || self.currency_union_of(id).is_some() {
            return;
        }
        let day = self.day;
        let dear = self.purse(id).currency - self.currency_fair_value(content, id);
        let drop = 1200 + dear.clamp(0, 2200) + self.roll(&format!("crash:{}", id.0), 600);
        self.jump_currency(id, -drop);
        let p = self.purse_mut(id);
        p.expected_inflation = (p.expected_inflation + drop / 8).min(MAX_INFLATION);
        let m = &mut p.money;
        (m.regime, m.tie) = (R::Float, None);
        m.pressure = 20;
        m.joining = None;
        push(&mut m.crises, CurrencyCrisis { day, drop }, 20);
        let f = self.fin_mut();
        f.panic = (f.panic + 5).min(100);
        // Fear looks for the next weak rate.
        let others: Vec<CountryId> = f
            .nations
            .iter()
            .filter(|(c, p)| {
                *c != id
                    && p.rating < SAFE_GRADE + 3
                    && matches!(p.money.regime, R::Peg | R::Managed)
            })
            .map(|(c, _)| c.clone())
            .collect();
        for c in others {
            let m = self.coin_mut(&c);
            m.pressure = (m.pressure + 8).min(100);
        }
        self.group_remember(id, MemoryTopic::Legitimacy, -5, 540, "The currency crashed");
        for group in [GroupKind::Business, GroupKind::Professionals] {
            self.group_remember(
                id,
                MemoryTopic::Group(group),
                -6,
                540,
                "The currency crashed",
            );
        }
        if *id == self.player {
            self.event(
                id,
                true,
                format!(
                    "The currency breaks. The bank gives up its rate and your money loses {}% of its value.",
                    drop / 100
                ),
            );
            return;
        }
        let me = name(content, id);
        self.world_news(
            &[id],
            &format!(
                "currency crisis in {me}. The bank gives up its rate and the currency loses {}% of its value.",
                drop / 100
            ),
        );
    }
    /// What a fund holds abroad is worth more at home when the currency falls.
    fn revalue_fund(&mut self, id: &CountryId, before: i32, now: i32) {
        if let Some(f) = &mut self.purse_mut(id).fund {
            let abroad =
                (f.value - f.stakes.values().sum::<i64>()).max(0) * f.purpose.abroad() / 100;
            let new = abroad * i64::from(before) / i64::from(now.max(1));
            f.value = (f.value + new - abroad).max(0);
        }
    }
    /// What entry to the shared currency still lacks.
    pub fn union_entry_bars(&self, content: &Content, id: &CountryId) -> Vec<String> {
        let p = self.purse(id);
        let mut out = vec![];
        let Some(u) = self.euro_union() else {
            return vec!["There is no shared currency to join.".into()];
        };
        let shared = self.st().statecraft.orgs.list.iter().any(|o| {
            o.has(OrgArticle::CustomsUnion)
                && o.active(&id.0)
                && u.members.iter().all(|m| o.has_member(&m.0))
        });
        if !shared {
            out.push("You share no trade bloc with all its members.".into());
        }
        if self.currency_trusted(id) {
            out.push("The world saves in your own money. It will not give that up.".into());
        }
        if self.euro_opt_out(id) {
            out.push("Your opt-out from the euro stands. Give it up first.".into());
        }
        if self.currency_union_of(id).is_some() {
            out.push("Leave your present shared currency first.".into());
        }
        if p.inflation > 400 {
            out.push(format!(
                "Prices rise {} a year; the limit is 4%.",
                rate_text(p.inflation)
            ));
        }
        let share = self.debt_share(content, id) / 100;
        if share > 80 {
            out.push(format!("Debt is {share}% of GDP; the limit is 80%."));
        }
        if self.default_memory(id) > 20 || self.stopped_debt(id) > 0 {
            out.push("The last default is not forgotten.".into());
        }
        out
    }
    fn finish_joining(&mut self, content: &Content, id: &CountryId) {
        if self.coin(id).joining.is_none_or(|d| d > self.day) {
            return;
        }
        self.coin_mut(id).joining = None;
        if let Some(why) = self.union_entry_bars(content, id).first().cloned() {
            self.event(
                id,
                true,
                format!("Entry to the shared currency fails. {why}"),
            );
            return;
        }
        self.adopt_shared_currency(content, id, EURO);
    }
    /// Members of a federation with a common currency change over to the one some of them use.
    pub(in crate::strategy) fn take_union_currency(
        &mut self,
        content: &Content,
        id: &CountryId,
        partners: &[CountryId],
    ) {
        let shared = partners.iter().find_map(|p| self.currency_union_of(p));
        if let Some(code) = shared.or(self.euro_union()).map(|u| u.code.clone())
            && self.currency_union_of(id).is_none()
        {
            self.coin_mut(id).joining = None;
            self.adopt_shared_currency(content, id, &code);
        }
    }
    pub(super) fn adopt_shared_currency(&mut self, content: &Content, id: &CountryId, code: &str) {
        let unions = &mut self.fin_mut().currency_unions;
        let Some(u) = unions.iter_mut().find(|u| u.code == code) else {
            return;
        };
        let first = u.members[0].clone();
        u.members.push(id.clone());
        u.members.sort();
        let title = u.name.clone();
        let rate = self.purse(&first).bank.rate;
        let (quote, history, aim) = {
            let m = self.coin(&first);
            (m.quote, m.quote_history.clone(), m.target)
        };
        // From today on this is the rate of the new money, and so is its past.
        self.give_up_money(id, quote, history, rate, aim);
        let me = name(content, id);
        self.world_news(&[id], &format!("{me} adopts the {title}."));
    }
    /// Out of the shared currency, prepared over a year or overnight.
    pub(super) fn leave_currency_union(
        &mut self,
        content: &Content,
        id: &CountryId,
        prepared: bool,
    ) {
        let day = self.day;
        let Some(title) = self.currency_union_of(id).map(|u| u.name.clone()) else {
            return;
        };
        let dear = self.purse(id).currency - self.currency_fair_value(content, id);
        let drop = if prepared {
            (500 + dear.clamp(0, 2000) / 2).min(1500)
        } else {
            1500
        };
        // Read before the shared currency is gone.
        let why = self.leaving_reason(content, id);
        // Old debt abroad stays in the old money, unless there was time to change some of it.
        let left = self.leave_membership(id, if prepared { 50 } else { 0 });
        let p = self.purse_mut(id);
        let fear = if prepared { 80 } else { 250 };
        p.expected_inflation = (p.expected_inflation + fear).min(MAX_INFLATION);
        self.jump_currency(id, -drop);
        push(
            &mut self.coin_mut(id).crises,
            CurrencyCrisis { day, drop },
            20,
        );
        let f = self.fin_mut();
        f.panic = (f.panic + if prepared { 4 } else { 15 }).min(100);
        for m in left {
            self.st_mut()
                .shift_opinion(&m, id, if prepared { -8 } else { -20 });
        }
        let me = name(content, id);
        self.world_news(
            &[id],
            &format!("{me} leaves the {title} and brings back its own money.{why}"),
        );
    }
}
