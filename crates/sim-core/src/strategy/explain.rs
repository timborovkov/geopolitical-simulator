//! What the headline numbers are made of. Read only: nothing here changes a campaign.
use super::*;

/// Where approval is heading, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApprovalOutlook {
    pub now: i32,
    /// The level the present conditions would settle at, 5 to 95.
    pub heading: i32,
    /// Points for and against, averaged over all households.
    pub parts: Vec<(&'static str, i32)>,
}
/// One line of the average daily balance, in millions a day.
pub type BalancePart = (&'static str, i64);

impl World {
    /// The same terms as the monthly poll, weighted by the size of each household
    /// group. Approval closes about a quarter of the gap every month.
    ///
    /// Companies pay out their profits once a month, on the day of the poll. Between two
    /// polls the last payment is counted in, so that the outlook sees the income the next
    /// poll will see.
    pub fn approval_outlook(&self, content: &Content, id: &CountryId) -> Option<ApprovalOutlook> {
        let c = self.countries.get(id)?;
        let definition = content.country(id)?;
        let profits = (c.business.as_ref())
            .and_then(|b| b.last_decision.as_ref())
            .filter(|d| d.day < self.day);
        let total = c.population.0.max(1) as i64;
        let mut sums = [0_i64; 6];
        let mut heading = 0_i64;
        let service =
            (self.felt_services(id) * 5 / 100).min(90) * c.report.service_delivery / 100 / 3;
        let energy = (c.report.energy_coverage - 90) / 2;
        let bills = if c.arrears.0 > 0 { -20 } else { 0 };
        let mood = self.strategy_mood(id);
        for h in &c.households {
            let extra = (profits.iter().flat_map(|d| &d.owners))
                .find(|o| o.group == h.id)
                .map_or(0, |o| o.amount.0);
            let income = h.income.0 + extra;
            let due = |income: i64| match &content.income_taxes {
                Some(rules) => rules
                    .assess_for_population(
                        definition,
                        h.population,
                        Money(income),
                        c.tax,
                        c.administration,
                        content.demographics.is_some(),
                    )
                    .map_or(0, |a| a.collectible.0),
                None => {
                    crate::income_taxes::flat_withholding(Money(income), c.tax, c.administration).0
                }
            };
            let tax = if extra > 0 { due(income) } else { h.tax.0 };
            let purchasing = if h.basket_cost.0 == 0 {
                100
            } else {
                ((income - tax) * 100 / h.basket_cost.0).clamp(0, 150) as i32
            };
            let burden = if income == 0 {
                0
            } else {
                (tax * 100 / income) as i32
            };
            let jobless = 100
                - (h.employed.0 * 100)
                    .checked_div(h.working_age.0)
                    .unwrap_or(100) as i32;
            let own = [
                h.food_coverage - 70,
                energy,
                service,
                purchasing / 5,
                -(burden / 2),
                -(jobless / 3),
            ];
            let weight = h.population.0 as i64;
            for (sum, part) in sums.iter_mut().zip(own) {
                *sum += i64::from(part) * weight;
            }
            let target = (20 + own.iter().sum::<i32>() + bills + mood).clamp(5, 95);
            heading += i64::from(target) * weight;
        }
        let labels = [
            "Food on the table",
            "Energy supply",
            "Public services",
            "What wages buy",
            "Tax burden",
            "People out of work",
        ];
        let mut parts = vec![("Benefit of the doubt", 20)];
        parts.extend(labels.into_iter().zip(sums.map(|s| (s / total) as i32)));
        parts.push(("Unpaid bills", bills));
        if let Some(n) = self.strategy.as_ref().and_then(|s| s.nations.get(id)) {
            parts.push((
                "Laws, projects and events",
                n.modifier(EffectKind::PublicMood).clamp(-30, 30),
            ));
            parts.push(("War weariness", -(n.exhaustion / 3)));
            parts.push(("Good times taken for granted", -n.expectations));
        }
        parts.retain(|(_, v)| *v != 0);
        Some(ApprovalOutlook {
            now: c.approval,
            heading: (heading / total) as i32,
            parts,
        })
    }
    /// Splits [`World::average_daily_balance`] of the player's country. The lines
    /// always add up to it. Tax on public wages is paid once a month, so the first month
    /// shows less than a normal one.
    pub fn daily_balance_parts(&self, content: &Content) -> Vec<BalancePart> {
        let id = &self.player;
        let c = &self.countries[id];
        let total = self.average_daily_balance(content);
        let opening = content.start_day().map_or(0, crate::CampaignDay::units);
        let window = self.day.units().saturating_sub(opening).min(30);
        if window == 0 {
            return vec![];
        }
        if let Some(l) = (self.strategy.as_ref()).and_then(|s| s.economy.lands.get(&id.0)) {
            let day = |weekly: i64| weekly / 7 / ECO_MILLION;
            let (f, strategic) = (&l.flows, self.strategy_income(content, id).0 / 365);
            let mut parts = vec![
                ("Income tax", day(f.tax_wages)),
                ("Tax on goods", day(f.tax_goods)),
                ("Payroll contributions", day(f.tax_payroll)),
                ("Tax on profits", day(f.tax_dividends())),
                ("Import duties", day(f.duties)),
                ("Pensions and benefits", -day(f.transfers)),
                ("Trade, spheres, forces and envoys", strategic),
                ("Interest on debt", -c.report.interest.0),
            ];
            let rest = total - parts.iter().map(|(_, v)| v).sum::<i64>();
            parts.push(("Offices, schools, hospitals and building", rest));
            parts.retain(|(_, v)| *v != 0);
            return parts;
        }
        let taxes = self
            .ledger
            .iter()
            .filter(|e| &e.country == id && e.to == Account::Treasury)
            .filter(|e| e.day.units() + window > self.day.units())
            .filter(|e| e.reason.to_string().contains("ncome tax"))
            .map(|e| e.amount.0)
            .sum::<i64>()
            / i64::from(window);
        let (strategic, _) = self.strategy_income(content, id);
        let strategic = strategic / 365;
        let interest = -c.report.interest.0;
        let mut parts = vec![
            ("Income tax", taxes),
            ("Trade, spheres, forces and envoys", strategic),
            ("Interest on debt", interest),
        ];
        let rest = total - taxes - strategic - interest;
        parts.push(("Services, welfare and running costs", rest));
        parts.retain(|(_, v)| *v != 0);
        parts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approval_parts_predict_the_next_poll() {
        let content = Content::grand_strategy_bundled().unwrap();
        for code in ["DEU", "CHN", "SAU"] {
            let mut world = World::new(&content, CountryId(code.into()), 7).unwrap();
            world.advance(&content, DaySpan::new(95)).unwrap();
            let id = world.player.clone();
            let outlook = world.approval_outlook(&content, &id).unwrap();
            let sum: i32 = outlook.parts.iter().map(|(_, v)| v).sum();
            assert!(
                (sum.clamp(5, 95) - outlook.heading).abs() <= 4,
                "{code}: {outlook:?}"
            );
            // Reading changes nothing.
            let before = world.hash();
            world.approval_outlook(&content, &id);
            assert_eq!(world.hash(), before);
            let (now, heading) = (outlook.now, outlook.heading);
            world.advance(&content, DaySpan::new(30)).unwrap();
            let next = world.player_country().approval;
            if (heading - now).abs() > 6 {
                assert_eq!(
                    (next - now).signum(),
                    (heading - now).signum(),
                    "{code}: {now} heading {heading}, but {next} a month later"
                );
            }
        }
    }
    /// Company profits reach households on the day of the poll alone. The outlook in
    /// between must not read as if they had stopped.
    #[test]
    fn the_outlook_holds_steady_between_polls() {
        let content = Content::grand_strategy_bundled().unwrap();
        for code in ["DEU", "SAU"] {
            let mut world = World::new(&content, CountryId(code.into()), 7).unwrap();
            world.advance(&content, DaySpan::new(120)).unwrap();
            let id = world.player.clone();
            let mut seen = vec![];
            for _ in 0..30 {
                let outlook = world.approval_outlook(&content, &id).unwrap();
                seen.push(outlook.heading);
                world.advance(&content, DaySpan::new(1)).unwrap();
            }
            let (low, high) = (seen.iter().min().unwrap(), seen.iter().max().unwrap());
            assert!(high - low <= 3, "{code}: {seen:?}");
        }
    }
    #[test]
    fn the_balance_holds_steady_on_the_day_monthly_bills_are_paid() {
        let content = Content::grand_strategy_bundled().unwrap();
        let mut world = World::new(&content, CountryId("DEU".into()), 3).unwrap();
        world.advance(&content, DaySpan::new(35)).unwrap();
        let mut last = world.average_daily_balance(&content);
        let daily = world.player_country().report.spending.0;
        for _ in 0..62 {
            world.advance(&content, DaySpan::new(1)).unwrap();
            let now = world.average_daily_balance(&content);
            assert!((now - last).abs() < daily / 5, "{last} to {now}");
            last = now;
        }
    }
    #[test]
    fn balance_parts_add_up_to_the_figure_in_the_bar() {
        let content = Content::grand_strategy_bundled().unwrap();
        for days in [0, 5, 45] {
            let mut world = World::new(&content, CountryId("DEU".into()), 7).unwrap();
            world.advance(&content, DaySpan::new(days)).unwrap();
            let parts = world.daily_balance_parts(&content);
            let sum: i64 = parts.iter().map(|(_, v)| v).sum();
            assert_eq!(sum, world.average_daily_balance(&content));
            assert_eq!(
                days > 0,
                parts.iter().any(|(l, v)| *l == "Income tax" && *v > 0)
            );
        }
    }
}
