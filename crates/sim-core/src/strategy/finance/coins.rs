//! The money of the world: names, opening rates, and the rate between any two currencies.
//!
//! `data/currencies-2000.json` says how many units of each currency one US dollar bought in
//! January 2000, with a source for every row; `scripts/build_currencies.py` writes it. During
//! a campaign every currency has a quote against the average of all (`CurrencyRecord::quote`),
//! which opens at the same figure everywhere. The rate between two currencies follows from
//! both: opening rates times quotes. It is kept as a fraction, so the way back is exactly the
//! inverse, and going round over a third currency changes nothing.
use super::*;
use std::sync::OnceLock;

/// An opening rate that differs from the one in use: millionths a dollar, when, source.
pub type SideRate = (i64, String, String);

/// One currency of 1 January 2000.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct WorldCurrency {
    /// ISO 4217 code of that day.
    pub code: String,
    pub name: String,
    pub many: String,
    pub sign: String,
    /// Units for one US dollar, in millionths.
    pub per_dollar_millionths: i64,
    pub when: String,
    /// Key into the list of sources.
    pub source: String,
    pub quality: String,
    #[serde(default)]
    pub note: Option<String>,
    /// Units for one unit of another currency, by law or treaty.
    #[serde(default)]
    pub parity: Option<(String, String)>,
    /// The official rate, where money really changed hands at the one above.
    #[serde(default)]
    pub official: Option<SideRate>,
    /// The rate of the open market, where the official one above ruled.
    #[serde(default)]
    pub market: Option<SideRate>,
}
simple_enum!(
    /// Exchange arrangements as the International Monetary Fund sorted them at the end of 1999.
    MoneyArrangement {
        Euro => "Euro area",
        Cfa => "CFA franc zone",
        OtherLegalTender => "Uses another country's money",
        Board => "Currency board",
        Peg => "Fixed to one currency",
        BasketPeg => "Fixed to a basket",
        Band => "Fixed within a band",
        CrawlingPeg => "Crawling peg",
        CrawlingBand => "Crawling band",
        Managed => "Managed float",
        Float => "Floating",
    }
);
impl MoneyArrangement {
    /// How the game runs it. A crawling rate is steered with reserves like a managed one.
    pub fn regime(self) -> CurrencyRegime {
        match self {
            Self::Euro | Self::Cfa => CurrencyRegime::Union,
            Self::OtherLegalTender | Self::Board | Self::Peg | Self::BasketPeg | Self::Band => {
                CurrencyRegime::Peg
            }
            Self::CrawlingPeg | Self::CrawlingBand | Self::Managed => CurrencyRegime::Managed,
            Self::Float => CurrencyRegime::Float,
        }
    }
}
/// What one country used on 1 January 2000.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct CurrencyUse {
    pub code: String,
    pub currency: String,
    pub arrangement: MoneyArrangement,
    pub source: String,
    /// Code of the currency a fixed rate is tied to, or "basket".
    #[serde(default)]
    pub anchor: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    /// Code, name and units for one euro of the money given up for it.
    #[serde(default)]
    pub old: Option<(String, String, String)>,
}
#[derive(Deserialize)]
struct MoneyFile {
    sources: BTreeMap<String, String>,
    currencies: Vec<WorldCurrency>,
    countries: Vec<CurrencyUse>,
}
struct MoneyTable {
    sources: BTreeMap<String, String>,
    currencies: BTreeMap<String, WorldCurrency>,
    countries: BTreeMap<String, CurrencyUse>,
}
fn money_table() -> &'static MoneyTable {
    static TABLE: OnceLock<MoneyTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        let text = include_str!("../../../../../data/currencies-2000.json");
        let file: MoneyFile = serde_json::from_str(text).expect("the bundled currencies");
        let mut currencies: BTreeMap<_, _> = file
            .currencies
            .into_iter()
            .map(|c| (c.code.clone(), c))
            .collect();
        // Money given up for the euro keeps its place, for the day a member goes back to it.
        let euro = currencies["EUR"].per_dollar_millionths;
        for (code, name, per_euro) in file.countries.iter().filter_map(|c| c.old.as_ref()) {
            let old = WorldCurrency {
                code: code.clone(),
                name: name.clone(),
                many: format!("{name}s"),
                sign: code.clone(),
                per_dollar_millionths: (i128::from(euro) * i128::from(millionths(per_euro))
                    / 1_000_000) as i64,
                when: currencies["EUR"].when.clone(),
                source: "parity".into(),
                quality: "published".into(),
                note: None,
                parity: Some(("EUR".into(), per_euro.clone())),
                official: None,
                market: None,
            };
            currencies.insert(code.clone(), old);
        }
        MoneyTable {
            sources: file.sources,
            currencies,
            countries: file
                .countries
                .into_iter()
                .map(|c| (c.code.clone(), c))
                .collect(),
        }
    })
}
/// "13.7603" in millionths.
fn millionths(text: &str) -> i64 {
    let (whole, part) = text.split_once('.').unwrap_or((text, ""));
    let digits = format!("{whole}{part:0<6}");
    digits.parse().expect("a decimal with up to six places")
}
/// Every currency of 1 January 2000 by its code, and the money given up for the euro.
pub fn world_currencies() -> impl Iterator<Item = &'static WorldCurrency> {
    money_table().currencies.values()
}
pub fn world_currency(code: &str) -> Option<&'static WorldCurrency> {
    money_table().currencies.get(code)
}
/// What a country used on 1 January 2000.
pub fn currency_use(country: &str) -> Option<&'static CurrencyUse> {
    money_table().countries.get(country)
}
/// The full reference behind a source key of the table.
pub fn currency_source(key: &str) -> &'static str {
    money_table().sources.get(key).map_or("", String::as_str)
}
pub const EURO: &str = "EUR";
/// The name of the anchor that is a mix of the main currencies.
pub const BASKET: &str = "basket";
/// Weights of the four currencies in the special drawing right of 1999 to 2000, in percent.
/// Source: International Monetary Fund. Which basket each country really used is not
/// modelled: all of them follow this one.
const BASKET_WEIGHTS: [(&str, i64); 4] = [("USD", 39), (EURO, 32), ("JPY", 18), ("GBP", 11)];
/// Units for a dollar of January 2000, in millionths, of a shared currency founded later.
const NEW_MONEY_UNITS: i64 = 1_000_000;
/// The countries whose own money others tie theirs to.
const ISSUERS: [(&str, &str); 6] = [
    ("USD", "USA"),
    ("JPY", "JPN"),
    ("GBP", "GBR"),
    ("ZAR", "ZAF"),
    ("INR", "IND"),
    ("SGD", "SGP"),
];

/// A rate that follows another currency.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MoneyTie {
    /// Code of the anchor, or `BASKET`.
    pub to: String,
    /// This currency's quote for one of the anchor's, in billionths.
    pub parity: i64,
}
impl MoneyTie {
    fn opening(to: &str) -> Self {
        Self {
            to: to.into(),
            parity: QUOTE_OPENING,
        }
    }
}
/// The opening tie of a country with a fixed rate of its own.
pub(super) fn opening_tie(country: &str) -> Option<MoneyTie> {
    let used = currency_use(country)?;
    let own = used.arrangement.regime() == CurrencyRegime::Peg;
    own.then(|| MoneyTie::opening(used.anchor.as_deref().unwrap_or(BASKET)))
}
/// The unions of 1 January 2000 among the countries of a campaign. A union needs two.
pub(super) fn opening_unions<'a>(
    countries: impl Iterator<Item = &'a CountryId>,
) -> Vec<CurrencyUnion> {
    let mut unions: BTreeMap<&str, CurrencyUnion> = BTreeMap::new();
    for id in countries {
        let Some(used) = currency_use(&id.0) else {
            continue;
        };
        if used.arrangement.regime() != CurrencyRegime::Union {
            continue;
        }
        let code = used.currency.as_str();
        let (bank, tie) = match code {
            "XOF" => (
                "Central Bank of West African States",
                Some(MoneyTie::opening(EURO)),
            ),
            "XAF" => (
                "Bank of Central African States",
                Some(MoneyTie::opening(EURO)),
            ),
            _ => ("European Central Bank", None),
        };
        unions
            .entry(code)
            .or_insert_with(|| CurrencyUnion {
                name: world_currency(code)
                    .expect("a listed currency")
                    .name
                    .clone(),
                members: vec![],
                code: code.into(),
                bank: bank.into(),
                tie,
                votes: MoneyVotes::BySize,
                debt_limit: 0,
                trusted: true,
            })
            .members
            .push(id.clone());
    }
    let mut unions: Vec<_> = unions
        .into_values()
        .filter(|u| u.members.len() > 1)
        .collect();
    for u in &mut unions {
        u.members.sort();
    }
    unions
}

/// How many units of one currency buy one of another, as an exact fraction.
#[derive(Clone, Copy, Debug)]
pub struct CrossRate {
    pub units: u128,
    pub per: u128,
}
fn common(mut a: u128, mut b: u128) -> u128 {
    while b > 0 {
        (a, b) = (b, a % b);
    }
    a.max(1)
}
impl PartialEq for CrossRate {
    fn eq(&self, other: &Self) -> bool {
        let (a, b) = (self.reduced(), other.reduced());
        (a.units, a.per) == (b.units, b.per)
    }
}
impl Eq for CrossRate {}
impl CrossRate {
    pub const ONE: Self = Self { units: 1, per: 1 };
    fn reduced(self) -> Self {
        let by = common(self.units, self.per);
        Self {
            units: self.units / by,
            per: self.per / by,
        }
    }
    pub fn inverse(self) -> Self {
        Self {
            units: self.per,
            per: self.units,
        }
    }
    /// From A to B and on to C.
    pub fn then(self, next: Self) -> Self {
        // Crosswise first, so that the products stay small.
        let a = Self {
            units: self.units,
            per: next.per,
        }
        .reduced();
        let b = Self {
            units: next.units,
            per: self.per,
        }
        .reduced();
        Self {
            units: a.units * b.units,
            per: a.per * b.per,
        }
        .reduced()
    }
    /// The rate in millionths, for charts and comparisons.
    pub fn millionths(self) -> i64 {
        let r = self.reduced();
        i64::try_from(r.units.saturating_mul(1_000_000) / r.per).unwrap_or(i64::MAX)
    }
    /// The rate with at least four significant figures: "0.3042", "7.336", "546,333".
    pub fn text(self) -> String {
        let r = self.reduced();
        let mut places = 4u32;
        if r.units >= r.per * 1000 {
            places = 0;
        } else if r.units >= r.per * 10 {
            places = 2;
        } else {
            while r.units * 10u128.pow(places) < r.per * 1000 && places < 12 {
                places += 1;
            }
        }
        let scale = 10u128.pow(places);
        let v = (r.units * scale + r.per / 2) / r.per;
        let whole = grouped(v / scale);
        if places == 0 {
            return whole;
        }
        format!("{whole}.{:0width$}", v % scale, width = places as usize)
    }
}
fn grouped(v: u128) -> String {
    let digits = v.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// What a country counts in today, for showing sums in its own money.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoneyUnit {
    pub code: String,
    pub name: String,
    pub many: String,
    pub sign: String,
    /// Units for one dollar in January 2000, in millionths, with zeros dropped since.
    pub per_dollar_millionths: i64,
}

impl World {
    /// Code of the money a country uses now: that of its union, or its own.
    pub fn money_code(&self, id: &CountryId) -> String {
        if let Some(u) = self.currency_union_of(id) {
            return u.code.clone();
        }
        match currency_use(&id.0) {
            Some(CurrencyUse {
                old: Some((code, ..)),
                ..
            }) => code.clone(),
            Some(used) if used.arrangement == MoneyArrangement::Cfa => id.0.clone(),
            Some(used) => used.currency.clone(),
            None => id.0.clone(),
        }
    }
    /// The unit a country counts in. A country that left the franc zone starts from its value.
    pub fn money_unit(&self, id: &CountryId) -> MoneyUnit {
        let code = self.money_code(id);
        if let Some(u) = self.currency_union_of(id)
            && world_currency(&code).is_none()
        {
            // Founded during the campaign: one unit started as a dollar's worth.
            return MoneyUnit {
                name: u.name.clone(),
                many: format!("{}s", u.name),
                sign: code.clone(),
                per_dollar_millionths: NEW_MONEY_UNITS,
                code,
            };
        }
        let opening = currency_use(&id.0).map_or("USD", |u| u.currency.as_str());
        let known = world_currency(&code);
        let c = known
            .or_else(|| world_currency(opening))
            .expect("a listed currency");
        let worth = i128::from(self.unit_worth(id));
        let units = i128::from(c.per_dollar_millionths) * i128::from(SAME_UNIT) / worth;
        MoneyUnit {
            name: if known.is_some() {
                c.name.clone()
            } else {
                "new franc".into()
            },
            many: if known.is_some() {
                c.many.clone()
            } else {
                "new francs".into()
            },
            sign: c.sign.clone(),
            per_dollar_millionths: (units as i64).max(1),
            code,
        }
    }
    /// Units of January 2000 in one unit of the money in use, in millionths.
    fn unit_worth(&self, id: &CountryId) -> i64 {
        if self.currency_union_of(id).is_some() {
            SAME_UNIT
        } else {
            self.coin(id).old_units
        }
    }
    /// The quote of one present unit as a share of its opening, in ten-thousandths.
    pub(super) fn quote_share(&self, id: &CountryId) -> i32 {
        let now = i128::from(self.coin(id).quote) * i128::from(SAME_UNIT)
            / i128::from(self.unit_worth(id));
        (now / i128::from(QUOTE_OPENING / 10_000)).min(100_000_000) as i32
    }
    /// Units of `one`'s money for one unit of `other`'s, today.
    pub fn exchange_rate(&self, one: &CountryId, other: &CountryId) -> CrossRate {
        self.rate_of(one, other, self.coin(one).quote, self.coin(other).quote)
    }
    /// The same some months ago. `None` when it was not recorded.
    pub fn exchange_rate_before(
        &self,
        one: &CountryId,
        other: &CountryId,
        months: usize,
    ) -> Option<CrossRate> {
        let at = |id: &CountryId| {
            let h = &self.coin(id).quote_history;
            let share = i128::from(h[h.len().checked_sub(months + 1)?].max(1));
            let quote =
                share * i128::from(QUOTE_OPENING / 10_000) * i128::from(self.unit_worth(id))
                    / i128::from(SAME_UNIT);
            Some((quote as i64).max(1))
        };
        Some(self.rate_of(one, other, at(one)?, at(other)?))
    }
    /// The rate at the end of every month recorded for both, oldest first.
    pub fn exchange_rate_history(&self, one: &CountryId, other: &CountryId) -> Vec<CrossRate> {
        let months = |id: &CountryId| self.coin(id).quote_history.len();
        (0..months(one).min(months(other)))
            .rev()
            .filter_map(|m| self.exchange_rate_before(one, other, m))
            .collect()
    }
    fn rate_of(&self, one: &CountryId, other: &CountryId, mine: i64, theirs: i64) -> CrossRate {
        if self.money_code(one) == self.money_code(other) {
            return CrossRate::ONE;
        }
        // Units that changed since are in the quotes already.
        let open = |id: &CountryId| {
            let known = world_currency(&self.money_code(id));
            if known.is_none() && self.currency_union_of(id).is_some() {
                return NEW_MONEY_UNITS as u128;
            }
            let first = || world_currency(&currency_use(&id.0)?.currency);
            known
                .or_else(first)
                .map_or(1_000_000, |c| c.per_dollar_millionths) as u128
        };
        CrossRate {
            units: open(one) * theirs.max(1) as u128,
            per: open(other) * mine.max(1) as u128,
        }
        .reduced()
    }
    /// How a currency moved against another over some months, in basis points: below zero when
    /// `one`'s money buys less of `other`'s than before.
    pub fn exchange_rate_change(
        &self,
        one: &CountryId,
        other: &CountryId,
        months: usize,
    ) -> Option<i32> {
        let before = self.exchange_rate_before(one, other, months)?;
        let now = self.exchange_rate_before(one, other, 0)?;
        // Units for one foreign unit then, against now.
        let ratio = before.then(now.inverse()).millionths();
        Some(((ratio - 1_000_000) / 100).clamp(-10_000, 1_000_000) as i32)
    }
    /// The quote of an anchor. `None` when nobody issues that money any more.
    fn anchor_quote(&self, code: &str) -> Option<i64> {
        if code == BASKET {
            let sum: i64 = BASKET_WEIGHTS
                .iter()
                .map(|(c, w)| w * self.anchor_quote(c).unwrap_or(QUOTE_OPENING))
                .sum();
            return Some(sum / 100);
        }
        let union = self.fin().currency_unions.iter().find(|u| u.code == code);
        if let Some(u) = union {
            return Some(self.coin(u.members.first()?).quote);
        }
        let issuer = ISSUERS.iter().find(|(c, _)| *c == code)?.1;
        let id = CountryId(issuer.into());
        let known = self.fin().nations.contains_key(&id) && self.money_code(&id) == code;
        known.then(|| self.coin(&id).quote)
    }
    /// The quote a tie asks for today. An anchor that is gone is replaced by the basket.
    pub(super) fn tied_quote(&self, tie: &MoneyTie) -> Option<i64> {
        let anchor = self.anchor_quote(&tie.to)?;
        let q = i128::from(anchor) * i128::from(tie.parity) / i128::from(QUOTE_OPENING);
        Some((q as i64).clamp(1, MOST_QUOTE))
    }
    /// Tie a quote to an anchor as the two stand now.
    pub(super) fn tie_to(&self, to: &str, quote: i64) -> MoneyTie {
        let (to, anchor) = match self.anchor_quote(to) {
            Some(q) => (to, q),
            None => (BASKET, self.anchor_quote(BASKET).unwrap_or(QUOTE_OPENING)),
        };
        // Rounded up, so that the quote comes out as it went in.
        let parity = (i128::from(quote) * i128::from(QUOTE_OPENING) + i128::from(anchor) - 1)
            / i128::from(anchor.max(1));
        MoneyTie {
            to: to.into(),
            parity: i64::try_from(parity).unwrap_or(i64::MAX).max(1),
        }
    }
    /// The currency a country would tie its own to: the one it is tied to or was in 2000, the
    /// euro in and around Europe, the dollar elsewhere.
    pub fn usual_anchor(&self, id: &CountryId) -> String {
        if let Some(t) = &self.coin(id).tie {
            return t.to.clone();
        }
        let own = self.money_code(id);
        let used = currency_use(&id.0).and_then(|u| u.anchor.clone());
        let near = ["DEU", "FRA", "ITA"].iter().any(|c| {
            let c = CountryId((*c).into());
            *id != c && self.sc().orgs.close_pair(&id.0, &c.0)
        });
        let choice = used.unwrap_or_else(|| if near { EURO } else { "USD" }.into());
        if choice == own { BASKET.into() } else { choice }
    }
    /// How many steps a fixed rate is away from a free one, so that anchors move first.
    pub(super) fn tie_depth(&self, id: &CountryId) -> u8 {
        let mut depth = 0;
        let mut at = id.clone();
        while depth < 4 {
            let Some(t) = &self.coin(&at).tie else {
                break;
            };
            depth += 1;
            match ISSUERS.iter().find(|(c, _)| *c == t.to) {
                Some((_, issuer))
                    if self
                        .fin()
                        .nations
                        .contains_key(&CountryId((*issuer).into())) =>
                {
                    at = CountryId((*issuer).into());
                }
                _ => break,
            }
        }
        depth
    }
}
