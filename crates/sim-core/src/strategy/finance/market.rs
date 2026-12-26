//! What lenders think: the credit score, the rating, the rate and the appetite for a sale.
use super::*;

/// Worst first. The letters are the game's own scale, not any real agency's.
pub const CREDIT_GRADES: [&str; 20] = [
    "D", "C", "CC", "CCC", "B−", "B", "B+", "BB−", "BB", "BB+", "BBB−", "BBB", "BBB+", "A−", "A",
    "A+", "AA−", "AA", "AA+", "AAA",
];
/// First grade ordinary pension funds are allowed to hold.
pub const SAFE_GRADE: i32 = 10;
pub const MAX_EXTRA: i32 = 200;
/// Basis points above the world rate asked of each grade.
const PREMIUM: [i32; 20] = [
    900, 800, 680, 560, 450, 390, 340, 300, 260, 220, 180, 150, 125, 100, 80, 60, 45, 30, 15, 0,
];
pub fn credit_letters(grade: i32) -> &'static str {
    CREDIT_GRADES[grade.clamp(0, 19) as usize]
}
pub fn credit_grade_of(score: i32) -> i32 {
    (score / 5).clamp(0, 19)
}
pub fn credit_word(grade: i32) -> &'static str {
    match grade {
        ..=0 => "In default",
        1..=3 => "Close to default",
        4..=6 => "Risky",
        7..=9 => "Speculative",
        10..=12 => "Adequate",
        13..=15 => "Good",
        16..=18 => "Very good",
        _ => "The safest there is",
    }
}
/// A rate as people read it: 435 basis points is "4.35%".
pub fn rate_text(bps: i32) -> String {
    let v = bps.abs();
    format!(
        "{}{}.{:02}%",
        if bps < 0 { "−" } else { "" },
        v / 100,
        v % 100
    )
}

impl World {
    /// Debt as a share of a year's output, in basis points.
    pub fn debt_share(&self, content: &Content, id: &CountryId) -> i64 {
        self.countries[id].debt.0 * 10_000 / gdp(content, id)
    }
    /// Yearly interest on every bond that is being paid.
    pub fn yearly_interest(&self, id: &CountryId) -> i64 {
        self.countries[id]
            .financing
            .as_ref()
            .map_or(0, |f| (f.bond_numerator().0 / 10_000) as i64)
    }
    /// How cash, debt and savings together moved over the last year, in basis points of
    /// GDP; below zero the state is living beyond its means.
    pub fn public_balance(&self, content: &Content, id: &CountryId) -> i64 {
        let w = &self.purse(id).worth;
        if w.len() < 3 {
            return 0;
        }
        (w[w.len() - 1] - w[0]) * 12 * 10_000 / (w.len() as i64 - 1) / gdp(content, id)
    }
    pub(super) fn net_worth(&self, id: &CountryId) -> i64 {
        let c = &self.countries[id];
        c.available_cash().0 - c.debt.0 - c.arrears.0
            + self.purse(id).fund.as_ref().map_or(0, |f| f.value)
    }
    /// Governments that bar this one from their banks.
    pub fn credit_barred(&self, id: &CountryId) -> usize {
        self.st()
            .trade
            .against(id)
            .filter(|c| c.has(SanctionMeasure::Finance))
            .count()
    }
    fn wars_home(&self, id: &CountryId) -> i32 {
        self.st().wars_of(id).count() as i32
    }
    /// Every reason behind the rating, largest first. The sum is the credit score.
    pub fn credit_score_parts(&self, content: &Content, id: &CountryId) -> Vec<(String, i32)> {
        let p = self.purse(id);
        let c = &self.countries[id];
        let size = gdp(content, id);
        let polity = self.polity(id);
        let mut out: Vec<(String, i32)> = vec![];
        let mut add = |label: &str, v: i64| {
            if v != 0 {
                out.push((label.into(), v as i32));
            }
        };
        add(
            "Long record with lenders",
            i64::from(credit_opening(id).standing),
        );
        add(
            "Size of the debt",
            ((6000 - self.debt_burden(content, id)) / 350).clamp(-26, 10),
        );
        add(
            "Cost of interest",
            -((self.yearly_interest(id) * 10_000 / size - 180) / 25).clamp(0, 14),
        );
        add(
            "Yearly balance",
            (self.public_balance(content, id) / 60).clamp(-12, 5),
        );
        add(
            "Cash in hand",
            ((c.available_cash().0 * 100 / size - 2) / 3).clamp(-3, 3),
        );
        add(
            "Wealth fund",
            p.fund
                .as_ref()
                .map_or(0, |f| (f.value * 100 / size / 4).min(6)),
        );
        add(
            "Growth of industry",
            ((self.industrial_growth(id) - 100) / 12).clamp(-5, 4),
        );
        add(
            "Trust in the government",
            i64::from(((polity.legitimacy - 50) / 10).clamp(-5, 3)),
        );
        add(
            "Unrest",
            -i64::from(((polity.unrest - 30) / 6).clamp(0, 10)),
        );
        if polity.upheaval.is_some() || polity.transition.is_some() {
            add("Fight for power", -8);
        }
        add("War", -i64::from((self.wars_home(id) * 7).min(14)));
        add(
            "Barred from foreign banks",
            -(self.credit_barred(id) as i64 * 2).min(8),
        );
        add(
            "Rising prices",
            -i64::from(((p.inflation - 500) / 120).clamp(0, 14)),
        );
        if !self.currency_trusted(id) {
            let cover = self.currency_cover(content, id);
            add("Hardly any reserves", -((200 - cover) / 40).clamp(0, 5));
        }
        add(
            "Central bank",
            match p.bank.mandate {
                BankMandate::Independent if p.bank.pressed_until.is_none() => 2,
                BankMandate::Controlled => -3,
                _ => 0,
            },
        );
        if p.office.rule == BudgetRule::Brake {
            add("Debt brake", 4);
        }
        add(
            "Past defaults",
            -i64::from(self.default_memory(id) * 34 / 100),
        );
        if p.missed_since.is_some() {
            add("Missed payments", -18);
        }
        if p.rescue.is_some() {
            add("Rescue programme", 4);
        }
        if polity.law(LawCategory::Economy) == Statute::CommandEconomy
            && credit_opening(id).mandate != BankMandate::Controlled
        {
            add("Private property taken over", -6);
        }
        out.sort_by_key(|(_, v)| -v.abs());
        out
    }
    pub fn credit_score(&self, content: &Content, id: &CountryId) -> i32 {
        self.credit_score_parts(content, id)
            .iter()
            .map(|p| p.1)
            .sum()
    }
    /// How heavily past defaults still weigh, 0 to 100 and a little more after several.
    pub fn default_memory(&self, id: &CountryId) -> i32 {
        self.purse(id)
            .defaults
            .iter()
            .map(|d| {
                let age = self.day.units() - d.day.units();
                d.weight * DEFAULT_MEMORY_DAYS.saturating_sub(age) as i32
                    / DEFAULT_MEMORY_DAYS as i32
            })
            .sum::<i32>()
            .min(130)
    }
    /// Plain advice: what would lift the rating and what would sink it.
    pub fn credit_advice(&self, content: &Content, id: &CountryId) -> (Vec<String>, Vec<String>) {
        let p = self.purse(id);
        let share = self.debt_share(content, id);
        let mut up: Vec<String> = vec![];
        let mut down: Vec<String> = vec![];
        if share > 3500 {
            up.push(format!(
                "Bring debt down from {}% of GDP; every 3.5 points count.",
                share / 100
            ));
        }
        if self.public_balance(content, id) < 0 {
            up.push("Stop spending more than the state takes in.".into());
        }
        if p.inflation > 500 {
            up.push("Bring rising prices under control.".into());
        }
        if self.polity(id).unrest > 30 {
            up.push("Calm the streets.".into());
        }
        if self.wars_home(id) > 0 {
            up.push("End the war.".into());
        }
        if p.office.rule == BudgetRule::Free {
            up.push("Bind the budget with a debt brake.".into());
        }
        if p.bank.mandate != BankMandate::Independent {
            up.push("Set the central bank free.".into());
        }
        if self.default_memory(id) > 0 {
            up.push("Time: lenders forget a default over fifteen years.".into());
        }
        down.push(format!(
            "More debt: at {}% of GDP the present rating would slip.",
            (share + 1750) / 100
        ));
        down.push("Missed payments, even once.".into());
        if p.bank.mandate == BankMandate::Independent {
            down.push("Leaning on the central bank.".into());
        }
        if self.wars_home(id) == 0 {
            down.push("A war.".into());
        }
        down.push("Printing money.".into());
        up.truncate(4);
        down.truncate(4);
        (up, down)
    }
    /// What the state would pay to borrow today, reason by reason.
    pub fn borrowing_rate_parts(
        &self,
        content: &Content,
        id: &CountryId,
        term: BondTerm,
        foreign_money: bool,
    ) -> Vec<(String, i32)> {
        let f = self.fin();
        let p = self.purse(id);
        let mut out: Vec<(String, i32)> = vec![];
        let mut add = |label: String, v: i32| {
            if v != 0 {
                out.push((label, v));
            }
        };
        add(
            format!("World rate ({})", f.climate.label().to_lowercase()),
            f.world_rate,
        );
        add(
            format!("Rating {}", credit_letters(p.rating)),
            PREMIUM[p.rating as usize],
        );
        add(
            format!("Term of {}", term.label()),
            [-30, 10, 50][term.index()],
        );
        if foreign_money {
            add("Owed in foreign money".into(), -40);
        } else {
            let stance =
                p.bank.rate - NEUTRAL_RATE - (p.expected_inflation - ORDINARY_INFLATION) / 2;
            add(
                "Central bank rate".into(),
                stance * [60, 35, 15][term.index()] / 100,
            );
            add(
                "Fear of rising prices".into(),
                ((p.expected_inflation - 300) / 5).clamp(0, 500),
            );
            add("Pressure on the currency".into(), p.money.pressure);
        }
        add("Nervous lenders".into(), f.panic * (19 - p.rating) / 6);
        add(
            "Bonds sold this year".into(),
            (p.borrowed * 1000 / gdp(content, id)).min(200) as i32,
        );
        add("War".into(), self.wars_home(id).min(2) * 40);
        add(
            "Barred from foreign banks".into(),
            (self.credit_barred(id) as i32 * 20).min(80),
        );
        if p.outlook < 0 {
            add("Downgrade expected".into(), 20);
        }
        if p.missed_since.is_some() {
            add("Missed payments".into(), 250);
        }
        out
    }
    pub fn borrowing_rate(
        &self,
        content: &Content,
        id: &CountryId,
        term: BondTerm,
        foreign_money: bool,
    ) -> i32 {
        self.borrowing_rate_parts(content, id, term, foreign_money)
            .iter()
            .map(|p| p.1)
            .sum::<i32>()
            .clamp(50, 2500)
    }
    /// Why nobody will buy a new bond at all, if so.
    pub fn market_closed(&self, id: &CountryId) -> Option<&'static str> {
        let p = self.purse(id);
        if self.stopped_debt(id) > 0 {
            Some("Nobody lends to a state in default. Settle with the holders first.")
        } else if p
            .missed_since
            .is_some_and(|d| self.day.units() - d.units() > 30)
        {
            Some("Nobody lends while payments are being missed. Pay, or ask for a rescue.")
        } else {
            None
        }
    }
    /// How much of a sale lenders would take, in percent, and why.
    pub fn bond_demand(
        &self,
        content: &Content,
        id: &CountryId,
        plan: &BondPlan,
    ) -> Vec<(String, i32)> {
        let p = self.purse(id);
        let size = gdp(content, id);
        let mut out = vec![("Lenders with money to place".to_string(), 115)];
        let mut add = |label: &str, v: i64| {
            if v != 0 {
                out.push((label.into(), v as i32));
            }
        };
        add(
            "A risky borrower",
            -i64::from((SAFE_GRADE - 2 - p.rating).max(0) * 9),
        );
        if !plan.foreign && self.keeps_home_lenders(id) {
            add("Banks at home have few other places for their money", 25);
        }
        add(
            "Nervous lenders",
            -i64::from(self.fin().panic * (19 - p.rating) / 25),
        );
        add("Size of the sale", -(plan.amount.0 * 350 / size));
        add("Bonds sold this year", -(p.borrowed * 300 / size));
        add(
            "Debt already owed",
            -((self.debt_burden(content, id) - 9000) / 250).clamp(0, 40),
        );
        add("Extra interest offered", i64::from(plan.extra / 5));
        add("War", -i64::from(self.wars_home(id).min(2) * 8));
        if plan.foreign {
            add(
                "Barred from foreign banks",
                -(self.credit_barred(id) as i64 * 12).min(50),
            );
            if plan.foreign_money {
                add("Paid back in money they trust", 10);
            }
        } else {
            // Savers at home can only spare so much in one go.
            let spare = self.countries[id].accounts.households.0 / 5;
            let short = (plan.amount.0 - spare).max(0) * 100 / plan.amount.0.max(1);
            add("Savings at home run short", -short);
        }
        out
    }
    pub fn expected_demand(&self, content: &Content, id: &CountryId, plan: &BondPlan) -> i32 {
        self.bond_demand(content, id, plan)
            .iter()
            .map(|d| d.1)
            .sum::<i32>()
            .clamp(0, 100)
    }
    /// Percent of bonds falling due whose holders would take new ones instead.
    pub fn refinancing_share(&self, id: &CountryId) -> i32 {
        let p = self.purse(id);
        if !p.office.refinance || self.market_closed(id).is_some() {
            return 0;
        }
        (128 - (SAFE_GRADE - 2 - p.rating).max(0) * 9
            - self.fin().panic * (19 - p.rating) / 11
            - p.missed_since.map_or(0, |_| 25))
        .clamp(0, 100)
    }

    pub(super) fn step_world_credit(&mut self, content: &Content) {
        let day = self.day;
        let f = self.fin();
        let mut climate = f.climate;
        let mut until = f.climate_until;
        if day >= until {
            use CreditClimate as C;
            let r = self.roll("credit-climate", 100);
            climate = match climate {
                C::Normal if r < 40 => C::Easy,
                C::Normal if r < 82 => C::Tight,
                C::Easy if r < 60 => C::Normal,
                C::Easy if r < 82 => C::Tight,
                C::Tight if r < 68 => C::Normal,
                C::Tight if r < 82 => C::Easy,
                C::Crunch if r < 60 => C::Normal,
                C::Crunch => C::Easy,
                _ => C::Crunch,
            };
            // Credit dries up only where there is something to be afraid of.
            if climate == C::Crunch && !self.bubble_waits(content) {
                climate = C::Tight;
            }
            let span = if climate == C::Crunch { 240 } else { 360 };
            until = CampaignDay::new(
                day.units() + span + self.roll("credit-climate-span", span as i32 * 3 / 2) as u32,
            );
        }
        let wars = self.st().wars.len() as i32;
        let (goal, calm) = match climate {
            CreditClimate::Easy => (170, 0),
            CreditClimate::Normal => (250, 5),
            CreditClimate::Tight => (350, 14),
            CreditClimate::Crunch => (400, 45),
        };
        let noise = self.roll("credit-noise", 21) - 10;
        let changed = climate != self.fin().climate;
        let f = self.fin_mut();
        f.climate = climate;
        f.climate_until = until;
        f.world_rate = (f.world_rate + (goal - f.world_rate) / 7 + noise).clamp(80, 900);
        let gap = (calm + wars.min(4) * 2) - f.panic;
        f.panic = (f.panic + gap / 5 + gap.signum()).clamp(0, 100);
        let rate = f.world_rate;
        f.world_history.push(rate);
        if f.world_history.len() > HISTORY {
            f.world_history.remove(0);
        }
        if changed {
            let player = self.player.clone();
            self.event(
                &player,
                climate == CreditClimate::Crunch,
                match climate {
                    CreditClimate::Easy => "World news: money is cheap. Lenders look for borrowers.",
                    CreditClimate::Normal => "World news: credit returns to ordinary terms.",
                    CreditClimate::Tight => "World news: money grows dear. New bonds will cost more.",
                    CreditClimate::Crunch => "World news: a credit crunch. Lenders pull back and weak borrowers may find no buyers.",
                },
            );
        }
    }
    /// The monthly look at one borrower: prices, currency, rating and history.
    pub(super) fn step_credit(&mut self, content: &Content, id: &CountryId) {
        self.revalue_bonds(content, id);
        let worth = self.net_worth(id);
        let day = self.day;
        let p = self.purse_mut(id);
        p.worth.push(worth);
        if p.worth.len() > 13 {
            p.worth.remove(0);
        }
        p.borrowed -= (p.borrowed + 11) / 12;
        let mut target = credit_grade_of(self.credit_score(content, id));
        let p = self.purse(id);
        let (rating, outlook, since) = (p.rating, p.outlook, p.outlook_since);
        if self.stopped_debt(id) > 0 {
            target = 0;
        } else if p.missed_since.is_some_and(|d| day.units() - d.units() > 45) {
            target = target.min(3);
        }
        // A step only counts once the score is clearly past it.
        let score = self.credit_score(content, id);
        if target == rating + 1 && score < target * 5 + 2
            || target == rating - 1 && score > rating * 5 - 3
        {
            target = rating;
        }
        let wanted = (target - rating).signum();
        let waited = day.units() - since.units();
        let patience = match (rating - target).max(0) {
            5.. => 30,
            3..=4 => 60,
            _ => RATING_WARNING_DAYS,
        };
        if wanted != outlook {
            let p = self.purse_mut(id);
            p.outlook = wanted;
            p.outlook_since = day;
            if id == &self.player && wanted != 0 {
                let why = self.outlook_reason(content, id, wanted);
                self.event(
                    id,
                    wanted < 0,
                    format!(
                        "Credit outlook {}: the {} rating may {} within months. {why}",
                        if wanted < 0 { "negative" } else { "positive" },
                        credit_letters(rating),
                        if wanted < 0 { "fall" } else { "rise" },
                    ),
                );
            }
        } else if wanted != 0 && waited >= patience {
            let step = if rating - target >= 5 { 2 } else { 1 };
            self.set_rating(content, id, rating + wanted * step);
        }
        let rate = self.borrowing_rate(content, id, BondTerm::Medium, false);
        let p = self.purse_mut(id);
        p.rate_history.push(rate);
        p.rating_history.push(p.rating);
        for list in [&mut p.rate_history, &mut p.rating_history] {
            if list.len() > HISTORY {
                list.remove(0);
            }
        }
    }
    /// The heaviest thing on the scale in the direction the rating is moving.
    fn outlook_reason(&self, content: &Content, id: &CountryId, direction: i32) -> String {
        self.credit_score_parts(content, id)
            .into_iter()
            .filter(|(l, v)| v.signum() == direction && l != "Long record with lenders")
            .max_by_key(|(_, v)| v.abs())
            .map_or(String::new(), |(l, _)| {
                format!("Main reason: {}.", l.to_lowercase())
            })
    }
    pub(super) fn set_rating(&mut self, content: &Content, id: &CountryId, grade: i32) {
        let day = self.day;
        let p = self.purse_mut(id);
        let old = p.rating;
        p.rating = grade.clamp(0, 19);
        p.outlook = 0;
        p.outlook_since = day;
        let new = p.rating;
        if old == new {
            return;
        }
        let (word, a, b) = (
            if new > old { "raised" } else { "cut" },
            credit_letters(old),
            credit_letters(new),
        );
        let why = self.outlook_reason(content, id, (new - old).signum());
        let rate = rate_text(self.borrowing_rate(content, id, BondTerm::Medium, false));
        self.event(
            id,
            new < old,
            format!(
                "Credit rating {word} from {a} to {b}. New five-year bonds now cost {rate}. {why}"
            ),
        );
        // Abroad only the changes that matter make the papers.
        if (old >= SAFE_GRADE) != (new >= SAFE_GRADE) || new <= 3 {
            let place = name(content, id);
            self.world_news(
                &[id],
                &format!("the credit rating of {place} is {word} from {a} to {b}."),
            );
        }
    }
}
