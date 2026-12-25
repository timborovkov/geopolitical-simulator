//! What a government can do about its home market, and what each step costs.
use super::*;
use crate::strategy::views::money_text;

fn points(price: i32) -> i32 {
    (price + 50) / 100
}
impl World {
    /// Yearly cost of a subsidy, in millions.
    pub fn home_subsidy_bill(&self, id: &CountryId, good: Good, percent: i32) -> i64 {
        self.national_industry(id).map_or(0, |n| {
            let price = i64::from(self.st().industry.national_price(n, good));
            n.made[good.index()] * price / 10_000 * i64::from(percent) / 100
        })
    }
    /// Yearly receipts of a sales tax, in millions. High rates drive sales under the
    /// counter.
    pub fn home_tax_take(&self, id: &CountryId, good: Good, percent: i32) -> i64 {
        let paid = match percent {
            0..=5 => 95,
            6..=10 => 88,
            _ => 70,
        };
        self.national_industry(id).map_or(0, |n| {
            let k = good.index();
            let price = i64::from(self.st().industry.national_price(n, good))
                / i64::from(100 + n.home.policy(good).tax);
            let sold = n.need[k] * i64::from(n.supply[k]) / 1000;
            sold * price / 100 * i64::from(percent) * paid / 10_000
        })
    }
    /// Yearly cost of championing an industry.
    fn home_champion_bill(&self, content: &Content, id: &CountryId) -> i64 {
        self.bps(content, id, 8).max(1)
    }
    /// What the plants of an industry are worth, by the share given in percent.
    fn home_worth(&self, content: &Content, id: &CountryId, good: Good, share: i32) -> i64 {
        let levels = self
            .national_industry(id)
            .map_or(0, |n| i64::from(n.levels[good.index()]));
        let plant = self.gdp(content, id) * PLANT_BPS * i64::from(good.info().size) / 1_000_000;
        (plant * levels * 25 / 100 * i64::from(share) / 100).max(1)
    }
    /// Goods an emergency contract would bring, at base prices: forty days of need.
    fn home_rush(n: &NationIndustry, good: Good) -> i64 {
        n.need[good.index()] * 40 / 365
    }
    fn home_rush_cost(&self, n: &NationIndustry, good: Good) -> i64 {
        // Sellers know when a buyer is desperate.
        Self::home_rush(n, good) * i64::from(self.st().industry.prices[good.index()]) / 10_000 * 135
            / 100
    }
    /// Home price after a change of policy, once the market has had time to follow.
    pub fn home_price_after(&self, id: &CountryId, good: Good, policy: HomePolicy) -> i32 {
        let Some(n) = self.national_industry(id) else {
            return 0;
        };
        let market = &self.st().industry;
        let before = market.home_parts(n, good).total();
        let mut then = n.clone();
        then.home.policy[good.index()] = policy;
        let after = market.home_parts(&then, good).total();
        market.national_price(n, good) + after - before
    }
    fn home_deed_lock(&self, n: &NationIndustry, good: Good) -> Result<(), String> {
        match n.home.deeds.get(&good) {
            Some(day) if self.day.units() < day.units() + DEED_DAYS => Err(format!(
                "Ownership changed recently. The next change can come on {}.",
                spelled(CampaignDay::new(day.units() + DEED_DAYS))
            )),
            _ => Ok(()),
        }
    }
    pub(in crate::strategy::industry) fn home_order_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &HomeOrder,
    ) -> Result<Quote, String> {
        let market = &self.st().industry;
        let n = market.nations.get(actor).ok_or("Unknown government.")?;
        if !n.home.is_open() {
            return Err("Home markets open tomorrow.".into());
        }
        let mut q = Quote::default();
        let year = |v: i64| format!("{} a year", money_text(v));
        let same = || Err("This is the rule today.".to_string());
        let prices = |q: &mut Quote, good: Good, policy: HomePolicy| {
            let now = points(market.national_price(n, good));
            let then = points(self.home_price_after(actor, good, policy));
            q.lines.push(if now == then {
                format!("Home price stays near {now}")
            } else {
                format!("Home price from {now} to about {then}")
            });
        };
        match order {
            HomeOrder::Subsidise { good, percent } => {
                let mut p = *n.home.policy(*good);
                if !HOME_SUBSIDIES.contains(percent) {
                    return Err("Choose 0, 5, 10 or 20 percent.".into());
                }
                if p.subsidy == *percent {
                    return same();
                }
                if n.levels[good.index()] == 0 {
                    return Err(format!(
                        "You have no {} to support.",
                        good.info().industry.to_lowercase()
                    ));
                }
                p.subsidy = *percent;
                q.influence = if *percent > n.home.policy(*good).subsidy {
                    5
                } else {
                    0
                };
                prices(&mut q, *good, p);
                q.lines.push(if *percent == 0 {
                    "Payments end".into()
                } else {
                    format!(
                        "Costs {}, paid every month",
                        year(self.home_subsidy_bill(actor, *good, *percent))
                    )
                });
                q.lines.push(if *percent == 0 {
                    "Weak plants may lay people off".into()
                } else {
                    "Makers keep more jobs, need it or not".into()
                });
            }
            HomeOrder::CapPrice { good, percent } => {
                let mut p = *n.home.policy(*good);
                if !HOME_CAPS.contains(percent) {
                    return Err("Choose no cap, 120, 100 or 85.".into());
                }
                if p.cap == *percent {
                    return same();
                }
                let tighter = *percent > 0 && (p.cap == 0 || *percent < p.cap);
                q.influence = if tighter { 10 } else { 0 };
                p.cap = *percent;
                prices(&mut q, *good, p);
                if *percent == 0 {
                    q.lines.push("Shops fill again as sellers return".into());
                } else {
                    let free = market.home_parts(n, *good).free();
                    let cut = (free - i64::from(*percent) * 100) * 100 / free.max(1);
                    if cut > 0 {
                        q.lines.push(format!(
                            "Makers and importers earn {cut}% less on each sale"
                        ));
                        q.lines
                            .push("Expect fewer imports, more exports and empty shelves".into());
                    } else {
                        q.lines
                            .push("Does nothing until the price climbs above it".into());
                    }
                }
            }
            HomeOrder::TaxSales { good, percent } => {
                let mut p = *n.home.policy(*good);
                if !HOME_TAXES.contains(percent) {
                    return Err("Choose 0, 5, 10 or 20 percent.".into());
                }
                if p.tax == *percent {
                    return same();
                }
                q.influence = if *percent > p.tax { 8 } else { 0 };
                p.tax = *percent;
                prices(&mut q, *good, p);
                q.lines.push(format!(
                    "Brings in {}",
                    year(self.home_tax_take(actor, *good, *percent))
                ));
                if *percent > n.home.policy(*good).tax {
                    q.lines
                        .push("People buy less, and poorer homes feel it first".into());
                }
                if *percent >= 20 {
                    q.lines
                        .push("Almost a third is sold under the counter".into());
                }
            }
            HomeOrder::Ration { good, on } => {
                if matches!(good, Good::Arms | Good::Services) {
                    return Err(format!("{} cannot be rationed.", good.label()));
                }
                let mut p = *n.home.policy(*good);
                if p.ration == *on {
                    return same();
                }
                if *on && n.supply[good.index()] >= 970 {
                    return Err("There is enough for everyone. Nothing to ration.".into());
                }
                p.ration = *on;
                q.influence = if *on { 10 } else { 0 };
                prices(&mut q, *good, p);
                if *on {
                    q.lines.push("Households may buy a fifth less".into());
                    q.lines
                        .push("Factories and services get what is saved".into());
                    q.lines.push("−2 public mood while it lasts".into());
                } else {
                    q.lines.push("Households buy freely again".into());
                }
            }
            HomeOrder::Licence { good, rule } => {
                let mut p = *n.home.policy(*good);
                if p.licence == *rule {
                    return same();
                }
                p.licence = *rule;
                q.influence = 5;
                prices(&mut q, *good, p);
                q.lines.push(
                    match rule {
                        HomeLicence::Few => "No new private plants; those there earn more",
                        HomeLicence::Open => "Anyone with money may build",
                        HomeLicence::Fast => "Private plants open sooner, in 60% of the time",
                    }
                    .into(),
                );
            }
            HomeOrder::Champion { good, on } => {
                let p = *n.home.policy(*good);
                if p.champion == *on {
                    return same();
                }
                let busy = n.home.policy.iter().filter(|p| p.champion).count();
                if *on && busy >= HOME_CHAMPIONS {
                    return Err(format!(
                        "You already back {HOME_CHAMPIONS} industries. Drop one first."
                    ));
                }
                if *on && n.levels[good.index()] == 0 {
                    return Err("Found the industry before you champion it.".into());
                }
                q.influence = if *on { 10 } else { 0 };
                if *on {
                    q.lines
                        .push("+4% output, and companies build here first".into());
                    q.lines.push(format!(
                        "Costs {}, paid every month",
                        year(self.home_champion_bill(content, actor))
                    ));
                } else {
                    q.lines.push("Payments and favours end".into());
                }
            }
            HomeOrder::Nationalise { good } => {
                let k = good.index();
                if n.levels[k] == 0 {
                    return Err("There is nothing to take over.".into());
                }
                if n.home.owned[k] >= 90 {
                    return Err("The state owns this industry already.".into());
                }
                let law = self.polity(actor).law(LawCategory::Economy);
                if law == Statute::FreeMarket {
                    return Err(
                        "Your free market law protects private owners. Change the law first."
                            .into(),
                    );
                }
                self.home_deed_lock(n, *good)?;
                let most = state_share(law).2;
                let share = most - n.home.owned[k];
                q.influence = 20;
                q.cash = Money(self.home_worth(content, actor, *good, share));
                let more =
                    market.margin(n, *good) * n.made[k] / 1000 * i64::from(share) * 35 / 10_000;
                q.lines.push(format!(
                    "The state share rises from {}% to {most}%",
                    n.home.owned[k]
                ));
                q.lines
                    .push(format!("Treasury {} from profits", year(more)));
                q.lines
                    .push("Output slips a little and nobody is dismissed in haste".into());
                q.lines.push("Investors take fright: −15 confidence".into());
            }
            HomeOrder::Privatise { good } => {
                let k = good.index();
                if n.levels[k] == 0 || n.home.owned[k] <= 10 {
                    return Err("There is no state company left to sell.".into());
                }
                let law = self.polity(actor).law(LawCategory::Economy);
                if law == Statute::CommandEconomy {
                    return Err(
                        "A command economy has no private buyers. Change the law first.".into(),
                    );
                }
                self.home_deed_lock(n, *good)?;
                let least = state_share(law).1;
                let share = n.home.owned[k] - least;
                q.influence = 15;
                q.lines.push(format!(
                    "Buyers pay {}",
                    money_text(self.home_worth(content, actor, *good, share) * 80 / 100)
                ));
                let less =
                    market.margin(n, *good) * n.made[k] / 1000 * i64::from(share) * 35 / 10_000;
                q.lines
                    .push(format!("The Treasury gives up {} in profits", year(less)));
                q.lines
                    .push("New owners cut losses, and jobs, sooner".into());
            }
            HomeOrder::EmergencyContract { good } => {
                if matches!(good, Good::Services | Good::Arms) {
                    return Err(format!("{} cannot be bought this way.", good.label()));
                }
                if let Some(day) = n.home.contracts.get(good)
                    && self.day.units() < day.units() + CONTRACT_DAYS
                {
                    return Err(format!(
                        "The last contract is still being shipped. Sign the next after {}.",
                        spelled(CampaignDay::new(day.units() + CONTRACT_DAYS))
                    ));
                }
                if n.home.access[good.index()] < 300 {
                    return Err("No ship can reach you with it.".into());
                }
                q.cash = Money(self.home_rush_cost(n, *good).max(1));
                q.influence = 5;
                q.lines
                    .push("Forty days of normal use, into the national reserve".into());
                q.lines.push("35% above the world price".into());
                q.lines
                    .push("Released by itself while the shortage lasts".into());
            }
            HomeOrder::ReleaseStock { good } => {
                let k = good.index();
                if n.stock[k] == 0 {
                    return Err(format!("The {} reserve is empty.", good.lower()));
                }
                let out = Self::home_release(n, *good);
                q.lines.push(format!(
                    "Puts {} days of supply on the market",
                    out * 365 / n.need[k].max(1)
                ));
                q.lines.push(format!(
                    "Brings in {}",
                    money_text(
                        out * i64::from(market.national_price(n, *good)) / 10_000 * 90 / 100
                    )
                ));
                q.lines
                    .push("Shelves fill and the home price eases for some weeks".into());
            }
            HomeOrder::SettleStrike => {
                let strike = n.home.strike.ok_or("Nobody is on strike.")?;
                q.cash = Money(self.bps(content, actor, 3).max(1));
                q.influence = 5;
                q.lines.push(format!(
                    "{} go back to work tomorrow",
                    strike.good.info().industry
                ));
                q.lines.push("Pay rises by 3% across the country".into());
            }
        }
        Ok(q)
    }
    fn home_release(n: &NationIndustry, good: Good) -> i64 {
        let k = good.index();
        n.stock[k].min(n.need[k] * 30 / 365 + 1)
    }
    /// Move the home price at once by what a change of rules is worth.
    pub(in crate::strategy::industry) fn home_reprice(
        &mut self,
        id: &CountryId,
        before: [i32; GOODS],
    ) {
        let after = self.home_targets(id);
        let home = self.home_mut(id);
        if !home.is_open() {
            return;
        }
        for k in 0..GOODS {
            home.prices[k] = (home.prices[k] + after[k] - before[k]).clamp(1500, 60_000);
        }
    }
    pub(in crate::strategy::industry) fn home_targets(&self, id: &CountryId) -> [i32; GOODS] {
        let market = &self.st().industry;
        let n = &market.nations[id];
        std::array::from_fn(|k| market.home_parts(n, Good::ALL[k]).total())
    }
    pub(in crate::strategy::industry) fn home_order_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &HomeOrder,
        quote: &Quote,
    ) -> Result<String, String> {
        let day = self.day;
        Ok(match order {
            HomeOrder::Subsidise { good, percent } => {
                self.home_mut(id).policy[good.index()].subsidy = *percent;
                format!("{}: subsidy {percent}%.", good.label())
            }
            HomeOrder::CapPrice { good, percent } => {
                self.home_mut(id).policy[good.index()].cap = *percent;
                if *percent == 0 {
                    format!("{}: prices are free again.", good.label())
                } else {
                    format!("{}: no shop may charge more than {percent}.", good.label())
                }
            }
            HomeOrder::TaxSales { good, percent } => {
                self.home_mut(id).policy[good.index()].tax = *percent;
                format!("{}: sales tax {percent}%.", good.label())
            }
            HomeOrder::Ration { good, on } => {
                self.home_mut(id).policy[good.index()].ration = *on;
                if *on {
                    format!("{} are rationed.", good.label())
                } else {
                    format!("{}: rationing ends.", good.label())
                }
            }
            HomeOrder::Licence { good, rule } => {
                self.home_mut(id).policy[good.index()].licence = *rule;
                format!("{}: {}.", good.info().industry, rule.label().to_lowercase())
            }
            HomeOrder::Champion { good, on } => {
                self.home_mut(id).policy[good.index()].champion = *on;
                format!(
                    "{} {} a national priority.",
                    good.info().industry,
                    if *on { "become" } else { "are no longer" }
                )
            }
            HomeOrder::Nationalise { good } => {
                let k = good.index();
                let most = state_share(self.polity(id).law(LawCategory::Economy)).2;
                self.strategy_spend(
                    id,
                    Account::Firms,
                    quote.cash.0,
                    "Compensation for nationalised companies",
                    true,
                );
                let home = self.home_mut(id);
                home.owned[k] = most;
                home.confidence = (home.confidence - 15).max(5);
                home.deeds.insert(*good, day);
                format!("{} are state property.", good.info().industry)
            }
            HomeOrder::Privatise { good } => {
                let k = good.index();
                let least = state_share(self.polity(id).law(LawCategory::Economy)).1;
                let share = self.st().industry.nations[id].home.owned[k] - least;
                let worth = self.home_worth(content, id, *good, share) * 80 / 100;
                let got = self.strategy_receive(id, worth, "Sale of state companies");
                let home = self.home_mut(id);
                home.owned[k] = least;
                home.confidence = (home.confidence + 5).min(95);
                home.deeds.insert(*good, day);
                format!("{} sold for {}.", good.info().industry, money_text(got))
            }
            HomeOrder::EmergencyContract { good } => {
                let k = good.index();
                let goods = Self::home_rush(&self.st().industry.nations[id], *good);
                let paid = self.strategy_spend(
                    id,
                    Account::External,
                    quote.cash.0,
                    &format!("Emergency contract: {}", good.lower()),
                    false,
                );
                let bought = goods * paid / quote.cash.0.max(1);
                let n = self.st_mut().industry.nations.get_mut(id).expect("nation");
                n.stock[k] += bought;
                n.home.contracts.insert(*good, day);
                format!("Emergency contract signed: {}.", good.lower())
            }
            HomeOrder::ReleaseStock { good } => {
                let k = good.index();
                let market = &self.st().industry;
                let n = &market.nations[id];
                let out = Self::home_release(n, *good);
                let worth = out * i64::from(market.national_price(n, *good)) / 10_000 * 90 / 100;
                self.strategy_receive(id, worth, "National reserve put on the market");
                let n = self.st_mut().industry.nations.get_mut(id).expect("nation");
                n.stock[k] -= out;
                // A month and a half of trade fills an ordinary shelf.
                let fill = (out * 365 / n.need[k].max(1) * 1000 / 45) as i32;
                n.home.shelves[k] = (n.home.shelves[k] + fill).min(2000);
                n.supply[k] = (n.supply[k] + fill / 5).min(1000);
                format!("{} released from the national reserve.", good.label())
            }
            HomeOrder::SettleStrike => {
                self.strategy_spend(
                    id,
                    Account::Firms,
                    quote.cash.0,
                    "Strike settlement passed on in pay",
                    false,
                );
                let home = self.home_mut(id);
                home.strike = None;
                for w in &mut home.wages {
                    *w = (*w * 103 / 100).min(16_000);
                }
                "The strike is settled. Work starts again tomorrow.".into()
            }
        })
    }
    /// A month of subsidies, champions and sales taxes.
    pub(super) fn home_pay_policies(&mut self, content: &Content, id: &CountryId) {
        let policy = self.st().industry.nations[id].home.policy;
        let (mut give, mut take) = (0, 0);
        for (g, p) in Good::ALL.iter().zip(&policy) {
            give += self.home_subsidy_bill(id, *g, p.subsidy) / 12;
            take += self.home_tax_take(id, *g, p.tax) / 12;
            if p.champion {
                give += self.home_champion_bill(content, id) / 12;
            }
        }
        if give > 0 {
            self.strategy_spend(id, Account::Firms, give, "Industrial subsidies", false);
        }
        if take > 0 {
            self.strategy_receive(id, take, "Sales taxes on goods");
        }
    }
}
