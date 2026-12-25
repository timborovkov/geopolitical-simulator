//! What two governments can promise each other about trade. These are articles of
//! ordinary treaties, with their own terms, limits and value.
use super::super::views::{money_text, name};
use super::*;

/// One promise about trade, made by the government on whose side it is listed.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum TradeArticle {
    /// Let the other side's goods of one kind in without duty.
    TariffCut { good: Good },
    /// Buy a fixed amount of one good from the other side every year.
    ImportQuota { good: Good },
    /// Deliver one good at an agreed price, in percent of its ordinary price.
    SupplyContract { good: Good, price: i32 },
    /// No duties either way. Listed once, it binds both.
    FreeTrade,
    /// Never seize or squeeze the other side's investments.
    InvestmentProtection,
    /// Treat the other side no worse than anyone else.
    MostFavoured,
}
/// Lowest and highest agreed price, in percent of the ordinary price.
const PRICES: std::ops::RangeInclusive<i32> = 30..=360;

impl TradeArticle {
    pub fn label(&self) -> &'static str {
        match self {
            Self::TariffCut { .. } => "Tariff cut",
            Self::ImportQuota { .. } => "Import quota",
            Self::SupplyContract { .. } => "Supply contract",
            Self::FreeTrade => "Free trade agreement",
            Self::InvestmentProtection => "Investment protection",
            Self::MostFavoured => "Most-favoured treatment",
        }
    }
    pub fn good(&self) -> Option<Good> {
        match self {
            Self::TariffCut { good }
            | Self::ImportQuota { good }
            | Self::SupplyContract { good, .. } => Some(*good),
            _ => None,
        }
    }
    /// "Supply contract: oil at 105"
    pub fn text(&self) -> String {
        match self {
            Self::SupplyContract { good, price } => {
                format!("{}: {} at {price}", self.label(), good.lower())
            }
            _ => match self.good() {
                Some(g) => format!("{}: {}", self.label(), g.lower()),
                None => self.label().into(),
            },
        }
    }
    pub fn about(&self) -> &'static str {
        match self {
            Self::TariffCut { .. } => {
                "The giver lets these goods in freely; raising the tariff opens a dispute."
            }
            Self::ImportQuota { .. } => "The giver buys a fixed amount every year.",
            Self::SupplyContract { .. } => {
                "Deliveries arrive first and at this price, whatever the market does."
            }
            Self::FreeTrade => "Binds both sides. Makers who lose their shelter will complain.",
            Self::InvestmentProtection => "Companies of the taker invest with the giver.",
            Self::MostFavoured => "The giver may not raise tariffs on what the taker sells.",
        }
    }
    /// Which promise this is, ignoring an agreed price.
    pub(in crate::strategy) fn kind(&self) -> (u8, Option<Good>) {
        let n = match self {
            Self::TariffCut { .. } => 0,
            Self::ImportQuota { .. } => 1,
            Self::SupplyContract { .. } => 2,
            Self::FreeTrade => 3,
            Self::InvestmentProtection => 4,
            Self::MostFavoured => 5,
        };
        (n, self.good())
    }
    pub(in crate::strategy) fn sane(&self) -> bool {
        match self {
            Self::SupplyContract { price, .. } => PRICES.contains(price),
            _ => true,
        }
    }
    /// Changes the law of the land, so a parliament wants a say.
    pub fn needs_approval(&self) -> bool {
        matches!(
            self,
            Self::FreeTrade | Self::InvestmentProtection | Self::TariffCut { .. }
        )
    }
}
type Effects = Vec<(EffectKind, i32)>;

impl World {
    /// Yearly quantity a supply contract delivers, at ordinary prices: at most a fifth
    /// of what the buyer uses and two fifths of what the seller has to spare.
    pub fn contract_volume(&self, giver: &CountryId, taker: &CountryId, good: Good) -> i64 {
        let (Some(g), Some(t)) = (self.national_industry(giver), self.national_industry(taker))
        else {
            return 0;
        };
        let k = good.index();
        let spare = (g.made[k] - g.need[k]).max(0) * 2 / 5;
        let gap = (t.need[k] - t.made[k]).max(0);
        spare.min(t.need[k] / 5).min(gap)
    }
    /// Lasting effects of a trade article on the giver and on the taker.
    pub(in crate::strategy) fn trade_article_effects(
        &self,
        content: &Content,
        giver: &CountryId,
        taker: &CountryId,
        article: &TradeArticle,
    ) -> (Effects, Effects) {
        use EffectKind as E;
        use TradeArticle as T;
        let share = |v: i64, id: &CountryId, low: i64, high: i64| {
            (v * 10_000 / self.gdp(content, id)).clamp(low, high) as i32
        };
        match article {
            T::TariffCut { good } => {
                let flow = self.trade_flow(taker, giver, *good);
                let duty = self
                    .national_industry(giver)
                    .map_or(0, |n| i64::from(n.tariffs[good.index()]));
                (
                    vec![(E::Income, -share(flow * duty / 100, giver, 0, 6))],
                    vec![(E::Income, share(flow * (6 + duty / 4) / 100, taker, 1, 8))],
                )
            }
            T::ImportQuota { good } => {
                let flow = self.trade_flow(taker, giver, *good);
                (
                    vec![(E::Income, -share(flow / 100, giver, 0, 2))],
                    vec![(E::Income, share(flow * 5 / 100, taker, 1, 5))],
                )
            }
            T::SupplyContract { good, price } => {
                let volume = self.contract_volume(giver, taker, *good);
                let today = i64::from(self.st().industry.prices[good.index()]);
                // What the buyer saves the seller forgoes, and the other way round.
                let saved = volume * (today - i64::from(*price) * 100) / 10_000;
                (
                    vec![(E::Income, share(-saved, giver, -12, 12))],
                    vec![(E::Income, share(saved, taker, -12, 12))],
                )
            }
            T::FreeTrade => {
                let gain = |id: &CountryId, other: &CountryId| {
                    share(self.trade_value(content, id, other) * 2 / 5, id, 1, 10)
                };
                (
                    vec![(E::Income, gain(giver, taker))],
                    vec![(E::Income, gain(taker, giver))],
                )
            }
            T::InvestmentProtection => {
                let (g, t) = (
                    self.scale(content, giver).max(1),
                    self.scale(content, taker).max(1),
                );
                (
                    vec![
                        (E::Income, (3 * t / g).clamp(1, 6) as i32),
                        (E::InfluenceGain, -2),
                    ],
                    vec![(E::Income, (2 * g / t).clamp(1, 5) as i32)],
                )
            }
            T::MostFavoured => (vec![], vec![(E::Income, 1)]),
        }
    }
    /// Points a trade article is worth beyond its lasting effects.
    pub(in crate::strategy) fn trade_article_points(
        &self,
        content: &Content,
        giver: &CountryId,
        taker: &CountryId,
        article: &TradeArticle,
        for_giver: bool,
    ) -> i32 {
        use TradeArticle as T;
        match (article, for_giver) {
            (T::TariffCut { good }, true) => {
                -3 - self.shelter(giver, *good) - i32::from(*good == Good::Grain) * 3
            }
            (T::TariffCut { .. } | T::ImportQuota { .. }, false) => 1,
            (T::ImportQuota { good }, true) => -4 - self.shelter(giver, *good) / 2,
            (T::SupplyContract { .. }, true) => {
                if self.st().opinion(giver, taker) < 0 {
                    -6
                } else {
                    2
                }
            }
            (T::SupplyContract { good, .. }, false) => {
                let volume = self.contract_volume(giver, taker, *good);
                let need = self
                    .national_industry(taker)
                    .map_or(1, |n| n.need[good.index()].max(1));
                // Deliveries that come whatever happens are worth paying for.
                2 + (volume * 30 / need) as i32
            }
            (T::FreeTrade, true) => -5 - self.wariness(content, giver, taker),
            (T::FreeTrade, false) => -5 - self.wariness(content, taker, giver),
            (T::InvestmentProtection, true) => -7,
            (T::MostFavoured, true) => -3,
            (T::InvestmentProtection | T::MostFavoured, false) => 3,
        }
    }
    /// How much a home industry would mind foreign goods, 0 through 6.
    fn shelter(&self, id: &CountryId, good: Good) -> i32 {
        self.national_industry(id).map_or(0, |n| {
            let k = good.index();
            if n.levels[k] == 0 {
                return 0;
            }
            let struggling = self.industry_margin(id, good) < 60;
            2 + i32::from(n.tariffs[k] > 0) * 2 + i32::from(struggling) * 2
        })
    }
    /// Fear of being swamped by a much larger economy.
    fn wariness(&self, content: &Content, id: &CountryId, other: &CountryId) -> i32 {
        (self.scale(content, other) / self.scale(content, id).max(1)).clamp(0, 6) as i32
    }
    pub(in crate::strategy) fn trade_article_legal(
        &self,
        content: &Content,
        giver: &CountryId,
        taker: &CountryId,
        article: &TradeArticle,
    ) -> Result<(), String> {
        use TradeArticle as T;
        let state = self.st();
        let (who, them) = (name(content, giver), name(content, taker));
        match article {
            T::TariffCut { good } | T::ImportQuota { good } => {
                if self.trade_flow(taker, giver, *good) < self.bps(content, taker, 1).max(1) {
                    return Err(format!(
                        "{them} sells {who} too little {} for this to matter.",
                        good.lower()
                    ));
                }
            }
            T::SupplyContract { good, price } => {
                if self.contract_volume(giver, taker, *good) <= 0 {
                    return Err(format!(
                        "{who} has no {} to spare that {them} needs.",
                        good.lower()
                    ));
                }
                let today = state.industry.prices[good.index()] / 100;
                if (price - today).abs() * 100 > today * 35 {
                    return Err(format!(
                        "Nobody signs at {price} while the world price stands at {today}."
                    ));
                }
                if state.industry.nations[giver].controls[good.index()] == ExportControl::Ban {
                    return Err(format!("{who} bans the export of {}.", good.lower()));
                }
            }
            T::FreeTrade => {
                if !state.has_pact(giver, taker, Pact::Trade) {
                    return Err(format!(
                        "A trade agreement between {who} and {them} comes first."
                    ));
                }
                let free = TreatyArticle::Trade(T::FreeTrade);
                if state
                    .statecraft
                    .treaties_between(giver, taker)
                    .any(|t| t.a_gives.contains(&free) || t.b_gives.contains(&free))
                {
                    return Err("Free trade between you is already agreed.".into());
                }
            }
            T::InvestmentProtection | T::MostFavoured => {}
        }
        Ok(())
    }
    /// Trade articles `giver` could usefully promise `taker` today, weightiest first.
    pub fn trade_options(
        &self,
        content: &Content,
        giver: &CountryId,
        taker: &CountryId,
    ) -> Vec<TreatyArticle> {
        use TradeArticle as T;
        let mut list = vec![T::FreeTrade];
        let ranked = |flow: &dyn Fn(Good) -> i64| {
            let mut rows: Vec<(i64, Good)> = Good::ALL
                .iter()
                .map(|g| (flow(*g), *g))
                .filter(|r| r.0 > 0)
                .collect();
            rows.sort_by_key(|(v, g)| (std::cmp::Reverse(*v), *g));
            rows
        };
        let sold = ranked(&|g| self.trade_flow(taker, giver, g));
        for (i, (_, good)) in sold.iter().take(4).enumerate() {
            list.push(T::TariffCut { good: *good });
            if i < 2 {
                list.push(T::ImportQuota { good: *good });
            }
        }
        let delivered = ranked(&|g| self.contract_volume(giver, taker, g));
        for (_, good) in delivered.iter().take(3) {
            let today = self.st().industry.prices[good.index()] / 100;
            for percent in [100, 90, 110] {
                list.push(T::SupplyContract {
                    good: *good,
                    price: (today * percent / 100).clamp(*PRICES.start(), *PRICES.end()),
                });
            }
        }
        list.push(T::InvestmentProtection);
        list.push(T::MostFavoured);
        list.into_iter()
            .map(TreatyArticle::Trade)
            .filter(|x| self.article_legal(content, giver, taker, x).is_ok())
            .collect()
    }
    /// The same draft with a better contract price for the side that would not sign.
    pub(in crate::strategy) fn price_counters(draft: &TreatyDraft) -> Vec<TreatyDraft> {
        let moved = |list: &[TreatyArticle], percent: i32| -> Vec<TreatyArticle> {
            list.iter()
                .map(|x| match x {
                    TreatyArticle::Trade(TradeArticle::SupplyContract { good, price }) => {
                        TreatyArticle::Trade(TradeArticle::SupplyContract {
                            good: *good,
                            price: price * percent / 100,
                        })
                    }
                    other => other.clone(),
                })
                .collect()
        };
        [5, 10, 20]
            .into_iter()
            .map(|step| TreatyDraft {
                // They pay less for what they receive and earn more on what they deliver.
                give: moved(&draft.give, 100 - step),
                want: moved(&draft.want, 100 + step),
                ..draft.clone()
            })
            .filter(|next| next != draft)
            .collect()
    }
    /// What a trade article amounts to, in words, for the treaty table.
    pub(in crate::strategy) fn trade_article_lines(
        &self,
        giver: &CountryId,
        taker: &CountryId,
        article: &TradeArticle,
    ) -> Vec<String> {
        let mut lines = vec![];
        match article {
            TradeArticle::SupplyContract { good, price } => {
                let volume = self.contract_volume(giver, taker, *good);
                let today = self.st().industry.prices[good.index()] / 100;
                lines.push(format!(
                    "About {} a year; the world price is {today}",
                    money_text((volume * i64::from(*price) / 100).max(1))
                ));
            }
            TradeArticle::TariffCut { good } | TradeArticle::ImportQuota { good } => {
                lines.push(format!(
                    "On sales of about {} a year",
                    money_text(self.trade_flow(taker, giver, *good).max(1))
                ));
            }
            _ => {}
        }
        lines.push(article.about().into());
        lines
    }
    /// Deliveries promised under contracts in force: seller, buyer, good and yearly quantity.
    pub(in crate::strategy) fn contracted_deliveries(
        &self,
    ) -> Vec<(CountryId, CountryId, Good, i64)> {
        let state = self.st();
        let mut out = vec![];
        for t in &state.statecraft.treaties {
            for giver in [&t.a, &t.b] {
                let taker = t.other(giver);
                for x in t.gives(giver) {
                    let TreatyArticle::Trade(TradeArticle::SupplyContract { good, .. }) = x else {
                        continue;
                    };
                    if state.industry.nations[giver].controls[good.index()] != ExportControl::Ban {
                        let volume = self.contract_volume(giver, taker, *good);
                        out.push((giver.clone(), taker.clone(), *good, volume));
                    }
                }
            }
        }
        out
    }
    /// Industries that gain and lose at home, in millions of yearly sales, largest first.
    pub fn deal_sectors(
        &self,
        id: &CountryId,
        other: &CountryId,
        gives: &[TreatyArticle],
        gets: &[TreatyArticle],
    ) -> Vec<(Good, i64)> {
        use TradeArticle as T;
        let mut rows: BTreeMap<Good, i64> = BTreeMap::new();
        let mut add = |g: Good, v: i64| *rows.entry(g).or_insert(0) += v;
        let made = |g: Good| {
            self.national_industry(id)
                .is_some_and(|n| n.levels[g.index()] > 0)
        };
        for (list, giving) in [(gives, true), (gets, false)] {
            for x in list {
                let TreatyArticle::Trade(t) = x else {
                    continue;
                };
                match t {
                    // Freer imports cost home makers about a tenth of that trade.
                    T::TariffCut { good } | T::ImportQuota { good } if giving => {
                        if made(*good) {
                            add(*good, -self.trade_flow(other, id, *good) / 10);
                        }
                    }
                    T::TariffCut { good } | T::ImportQuota { good } => {
                        add(*good, self.trade_flow(id, other, *good) / 10);
                    }
                    T::SupplyContract { good, .. } => {
                        if giving {
                            add(*good, self.contract_volume(id, other, *good) / 4);
                        } else if made(*good) {
                            add(*good, -self.contract_volume(other, id, *good) / 20);
                        }
                    }
                    T::FreeTrade => {
                        for g in Good::ALL {
                            add(*g, self.trade_flow(id, other, *g) / 12);
                            if made(*g) {
                                add(*g, -self.trade_flow(other, id, *g) / 12);
                            }
                        }
                    }
                    T::InvestmentProtection | T::MostFavoured => {}
                }
            }
        }
        let mut out: Vec<(Good, i64)> = rows.into_iter().filter(|(_, v)| *v != 0).collect();
        out.sort_by_key(|(g, v)| (std::cmp::Reverse(v.abs()), *g));
        out.truncate(6);
        out
    }
}
