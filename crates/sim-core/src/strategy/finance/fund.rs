//! Wealth funds: savings the state owns but does not hold as cash.
use super::*;

simple_enum!(
    /// What the savings are for.
    FundPurpose { RainyDay => "Rainy day", FutureGenerations => "Future generations", Stakes => "Strategic stakes", HomeDevelopment => "Home development" }
);
simple_enum!(FundRisk { Careful => "Careful", Balanced => "Balanced", Bold => "Bold" });
simple_enum!(
    /// Where regular savings come from.
    FundSource { Reserves => "Only what you put in", Surplus => "Spare cash", Exports => "Energy exports" }
);
impl FundPurpose {
    pub fn text(self) -> &'static str {
        match self {
            Self::RainyDay => {
                "Savings for bad years. Money can be withdrawn within 30 days and nobody objects."
            }
            Self::FutureGenerations => {
                "Savings for future generations. Withdrawing the capital causes a scandal."
            }
            Self::Stakes => {
                "Shares in foreign industry. They give influence abroad and cause suspicion there."
            }
            Self::HomeDevelopment => {
                "Loans to firms at home. Returns are lower, but the country grows a little."
            }
        }
    }
    /// Days before a withdrawal arrives.
    pub fn notice(self) -> u32 {
        match self {
            Self::RainyDay => 30,
            Self::Stakes | Self::HomeDevelopment => 120,
            Self::FutureGenerations => 180,
        }
    }
    /// Percent of the assets kept in other countries.
    pub fn abroad(self) -> i64 {
        match self {
            Self::HomeDevelopment => 0,
            Self::RainyDay => 60,
            _ => 80,
        }
    }
}
pub const MAX_PAYOUT: i32 = 600;
pub const FUND_START_BPS: i32 = 50;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct WealthFund {
    pub since: CampaignDay,
    pub purpose: FundPurpose,
    pub risk: FundRisk,
    pub source: FundSource,
    /// Yearly payout to the treasury, in basis points of the assets.
    pub payout: i32,
    /// What the assets would fetch, stakes included. Not cash.
    pub value: i64,
    pub paid_in: i64,
    pub paid_out: i64,
    /// Return of the last twelve months, in basis points.
    pub returns: Vec<i32>,
    pub history: Vec<i64>,
    pub withdrawals: Vec<FundWithdrawal>,
    /// Part of the value placed in one country's industry.
    pub stakes: BTreeMap<CountryId, i64>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FundWithdrawal {
    pub amount: i64,
    pub ready: CampaignDay,
}
impl WealthFund {
    /// The one fund the world opens with. The Saudi state's investment fund dates from
    /// 1971, though only a secondary account could be opened; its size is authored.
    pub(super) fn opening(content: &Content, id: &CountryId, start: CampaignDay) -> Option<Self> {
        (id.0 == "SAU").then(|| Self {
            value: gdp(content, id) * 5 / 100,
            ..Self::new(
                start,
                FundPurpose::HomeDevelopment,
                FundRisk::Careful,
                FundSource::Reserves,
            )
        })
    }
    pub(super) fn new(
        since: CampaignDay,
        purpose: FundPurpose,
        risk: FundRisk,
        source: FundSource,
    ) -> Self {
        Self {
            since,
            purpose,
            risk,
            source,
            payout: 0,
            value: 0,
            paid_in: 0,
            paid_out: 0,
            returns: vec![],
            history: vec![],
            withdrawals: vec![],
            stakes: BTreeMap::new(),
        }
    }
    pub(super) fn valid(&self, day: CampaignDay) -> bool {
        self.since <= day
            && self.value >= 0
            && self.paid_in >= 0
            && self.paid_out >= 0
            && (0..=MAX_PAYOUT).contains(&self.payout)
            && self.returns.len() <= 12
            && self.history.len() <= HISTORY
            && self.withdrawals.len() <= 6
            && self
                .withdrawals
                .iter()
                .all(|w| w.amount > 0 && w.ready > day)
            && self.stakes.values().all(|v| *v > 0)
            && self.stakes.values().sum::<i64>() <= self.value
    }
    pub fn staked(&self) -> i64 {
        self.stakes.values().sum()
    }
    /// Promised to the treasury but not yet paid.
    pub fn on_its_way(&self) -> i64 {
        self.withdrawals.iter().map(|w| w.amount).sum()
    }
}
impl World {
    /// Part of a fund other governments have locked, and which governments did it.
    pub fn fund_frozen(&self, id: &CountryId) -> (i64, Vec<CountryId>) {
        let Some(f) = &self.purse(id).fund else {
            return (0, vec![]);
        };
        let by: Vec<CountryId> = self
            .st()
            .trade
            .against(id)
            .filter(|c| c.has(SanctionMeasure::Finance))
            .map(|c| c.by.clone())
            .collect();
        let loose = f.value - f.staked();
        let stakes: i64 = f
            .stakes
            .iter()
            .filter(|(c, _)| by.contains(c))
            .map(|(_, v)| v)
            .sum();
        // One government can lock a third of what is kept abroad; three lock it all.
        let abroad = loose * f.purpose.abroad() / 100 * (by.len() as i64).min(3) / 3;
        (abroad + stakes, by)
    }
    /// What could be taken out today.
    pub fn fund_free(&self, id: &CountryId) -> i64 {
        self.purse(id).fund.as_ref().map_or(0, |f| {
            (f.value - f.staked() - f.on_its_way() - self.fund_frozen(id).0).max(0)
        })
    }
    /// Expected yearly return and the size of an ordinary good or bad year, in basis points.
    pub fn fund_prospects(purpose: FundPurpose, risk: FundRisk) -> (i32, i32) {
        let (gain, swing) = match risk {
            FundRisk::Careful => (180, 250),
            FundRisk::Balanced => (300, 800),
            FundRisk::Bold => (400, 1500),
        };
        match purpose {
            FundPurpose::HomeDevelopment => (gain / 2, swing * 3 / 4),
            _ => (gain, swing),
        }
    }
    /// Cash leaves for the fund; the fund's assets grow by exactly what was paid.
    pub(super) fn fund_deposit(&mut self, id: &CountryId, amount: i64) -> i64 {
        let Some(purpose) = self.purse(id).fund.as_ref().map(|f| f.purpose) else {
            return 0;
        };
        let to = if purpose == FundPurpose::HomeDevelopment {
            Account::Firms
        } else {
            Account::External
        };
        let paid = self.strategy_spend(id, to, amount, "Paid into the wealth fund", true);
        if let Some(f) = &mut self.purse_mut(id).fund {
            f.value += paid;
            f.paid_in += paid;
        }
        paid
    }
    /// Assets are sold and the money arrives; the value falls by exactly what arrived.
    fn fund_payment(&mut self, id: &CountryId, amount: i64, reason: &str) -> i64 {
        let Some(purpose) = self.purse(id).fund.as_ref().map(|f| f.purpose) else {
            return 0;
        };
        // Assets at home are sold to savers at home.
        let got = if purpose == FundPurpose::HomeDevelopment {
            self.savers_pay(id, Account::Households, amount, reason)
        } else {
            self.pay(id, Account::External, Account::Treasury, amount, reason)
        };
        self.countries
            .get_mut(id)
            .expect("country")
            .budget
            .revenue
            .0 += got;
        if let Some(f) = &mut self.purse_mut(id).fund {
            f.value -= got;
            f.paid_out += got;
        }
        got
    }
    pub(super) fn step_fund(&mut self, _content: &Content, id: &CountryId) {
        let day = self.day;
        let Some(f) = &mut self.purse_mut(id).fund else {
            return;
        };
        if f.withdrawals.iter().all(|w| w.ready > day) {
            return;
        }
        let ready: i64 = f
            .withdrawals
            .iter()
            .filter(|w| w.ready <= day)
            .map(|w| w.amount)
            .sum();
        f.withdrawals.retain(|w| w.ready > day);
        let free = f.value - f.stakes.values().sum::<i64>();
        let got = self.fund_payment(id, ready.min(free), "Taken out of the wealth fund");
        self.event(
            id,
            false,
            format!("{} arrives from the wealth fund.", money_text(got)),
        );
        let gone = self
            .purse(id)
            .fund
            .as_ref()
            .is_some_and(|f| f.value * 200 < f.paid_in.max(1) && f.withdrawals.is_empty());
        if gone {
            self.purse_mut(id).fund = None;
            self.event(id, true, "The wealth fund is empty and is closed.");
        }
    }
    /// Yearly energy sold abroad, from the industry books, in millions.
    pub fn energy_exports(&self, id: &CountryId) -> i64 {
        self.st().industry.nations.get(id).map_or(0, |n| {
            [Good::Oil, Good::Gas, Good::Coal]
                .iter()
                .map(|g| n.exported[g.index()])
                .sum()
        })
    }
    pub(super) fn fund_month(&mut self, content: &Content, id: &CountryId) {
        let Some(f) = self.purse(id).fund.clone() else {
            return;
        };
        let (gain, swing) = Self::fund_prospects(f.purpose, f.risk);
        let climate = match self.fin().climate {
            CreditClimate::Easy => 25,
            CreditClimate::Normal => 0,
            CreditClimate::Tight => -20,
            CreditClimate::Crunch => -90,
        };
        // Funds share most of their luck: markets move together.
        let shared = self.roll("fund-markets", 201) - 100;
        let own = self.roll(&format!("fund:{}", id.0), 201) - 100;
        let month = gain / 12 + (shared * 2 + own + climate) * swing / 1200;
        let locked = self.fund_frozen(id).0;
        let earning = f.value - locked;
        let moved = earning * i64::from(month) / 10_000;
        let day = self.day;
        if let Some(f) = &mut self.purse_mut(id).fund {
            let before = f.value;
            f.value = (f.value + moved).max(0);
            for v in f.stakes.values_mut() {
                *v = (*v * f.value / before.max(1)).max(1);
            }
            f.returns.push(month);
            if f.returns.len() > 12 {
                f.returns.remove(0);
            }
            f.history.push(f.value);
            if f.history.len() > HISTORY {
                f.history.remove(0);
            }
        }
        if f.payout > 0 {
            let share = (f.value * i64::from(f.payout) / 120_000).min(self.fund_free(id));
            if share > 0 {
                self.fund_payment(id, share, "Yearly payout of the wealth fund");
            }
        }
        let cash = self.countries[id].available_cash().0;
        let saving = match f.source {
            FundSource::Reserves => 0,
            FundSource::Surplus => (cash - self.bps(content, id, 500)).max(0) / 18,
            FundSource::Exports => {
                (self.energy_exports(id) / 120).min(cash - self.bps(content, id, 300))
            }
        };
        if saving > 0 {
            self.fund_deposit(id, saving);
        }
        // A large foreign owner is never quite welcome.
        if day.units().is_multiple_of(180) {
            for (host, v) in &f.stakes {
                if *v * 10_000 / self.gdp(content, host) > 150 {
                    self.st_mut().shift_opinion(id, host, -2);
                }
            }
        }
    }
    /// Points of goodwill bought by owning part of another country's industry.
    pub fn stake_weight(&self, content: &Content, owner: &CountryId, host: &CountryId) -> i32 {
        self.purse(owner)
            .fund
            .as_ref()
            .and_then(|f| f.stakes.get(host))
            .map_or(0, |v| {
                (v * 10_000 / self.gdp(content, host) / 25).clamp(1, 8) as i32
            })
    }
    /// Would the host let a foreign state buy in?
    pub(super) fn stake_welcome(
        &self,
        content: &Content,
        owner: &CountryId,
        host: &CountryId,
        amount: i64,
    ) -> Acceptance {
        let mut a = Acceptance::default();
        a.add("Fresh money for industry", 12);
        a.add("Opinion of you", self.st().opinion(owner, host) / 4);
        a.add("Trust in your word", self.trust(host, owner) / 6);
        a.add("Your infamy", -(self.infamy(owner) - 10).max(0) / 3);
        let held = self
            .purse(owner)
            .fund
            .as_ref()
            .and_then(|f| f.stakes.get(host))
            .copied()
            .unwrap_or(0);
        a.add(
            "Fear of a foreign owner",
            -(((held + amount) * 10_000 / self.gdp(content, host) / 8).min(60) as i32),
        );
        if self.rivals_with(owner, host) || self.rivals_with(host, owner) {
            a.add("Declared rivalry", -30);
        }
        if self.st().has_pact(owner, host, Pact::Alliance) {
            a.add("Alliance", 10);
        }
        if self.polity(host).law(LawCategory::Economy) == Statute::CommandEconomy {
            a.add("The state owns everything here", -25);
        }
        a
    }
}
