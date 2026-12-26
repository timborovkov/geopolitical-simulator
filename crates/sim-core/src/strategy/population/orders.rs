//! Orders about people: guards, visas, refugees, papers and expulsions.
use super::*;
use crate::strategy::views::{Quote, target_name};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PopulationOrder {
    /// Pay for a larger or smaller border guard.
    Guard { level: GuardLevel },
    /// What citizens of one country need to come here.
    Visa { country: String, rule: VisaRule },
    /// What happens to people who flee here.
    Refugees { rule: RefugeeRule },
    /// Give papers to those who live here without them.
    Amnesty,
    /// Set the retirement age in years, and contribution, benefit and the saved part of
    /// contributions in thousandths.
    Pension {
        age: i32,
        rate: i32,
        benefit: i32,
        saved: i32,
    },
    /// Look for people without papers and take them back, or stop doing so.
    Expel { on: bool },
}
/// Thousandths of those without papers whom a campaign can find in a month.
const EXPULSION_PACE: i32 = 20;

impl World {
    pub fn border_service(&self, code: &str) -> Option<&BorderService> {
        Some(
            &self
                .strategy
                .as_ref()?
                .population
                .countries
                .get(code)?
                .borders,
        )
    }
    pub(in crate::strategy) fn population_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &PopulationOrder,
    ) -> Result<Quote, String> {
        let pop = &self.st().population;
        let book = pop
            .countries
            .get(&actor.0)
            .ok_or("This campaign does not follow its people.")?;
        let b = &book.borders;
        let mut q = Quote::default();
        let without = || self.population_of(&actor.0).papers[PopPapers::Without as usize];
        match order {
            PopulationOrder::Guard { level } => {
                if b.level == *level {
                    return Err("The border guard already has this size.".into());
                }
                let more = level.cost() - b.level.cost();
                q.influence = 5;
                q.lines.push(format!(
                    "{} a year {} for the Treasury",
                    crate::strategy::money_text(self.bps(content, actor, more.abs())),
                    if more > 0 { "more" } else { "less" }
                ));
                let target = self.guard_target(&actor.0, *level);
                q.lines.push(format!(
                    "Quality of the guard moves from {} to {target}, {}",
                    b.quality,
                    if target > b.quality {
                        "one point a month"
                    } else {
                        "two points a month"
                    }
                ));
            }
            PopulationOrder::Visa { country, rule } => {
                if country == &actor.0 || !pop.countries.contains_key(country) {
                    return Err("Choose another country.".into());
                }
                if b.visas.get(country).copied().unwrap_or(VisaRule::Usual) == *rule {
                    return Err("That rule is already in force.".into());
                }
                if self.free_movement(&actor.0, country) {
                    return Err("A treaty lets these people come and go without a visa.".into());
                }
                q.influence = 8;
                let place = target_name(content, country);
                q.lines.push(match rule {
                    VisaRule::Usual => format!("Citizens of {place} apply like everybody else"),
                    VisaRule::Easy => {
                        format!("Citizens of {place} get visas quickly; +5 opinion")
                    }
                    VisaRule::Barred => {
                        format!("No visas for citizens of {place}; −12 opinion")
                    }
                });
                if *rule == VisaRule::Barred {
                    q.lines.push(format!(
                        "Some will come anyway: the guard stops {}% of them",
                        b.quality
                    ));
                }
            }
            PopulationOrder::Refugees { rule } => {
                if b.refugees == *rule {
                    return Err("That is what happens today.".into());
                }
                q.influence = 8;
                q.lines.push(match rule {
                    RefugeeRule::TurnAway => {
                        "Nobody is taken in. Some hide, and the others go back".into()
                    }
                    RefugeeRule::Camps => "Six in ten are taken in, and live badly".into(),
                    RefugeeRule::Settle => {
                        "Nine in ten are taken in and may stay as residents in time".into()
                    }
                });
                q.lines.push(match rule {
                    RefugeeRule::TurnAway => "Prestige −20: other governments notice".into(),
                    _ => "Costs follow the number of people who come".into(),
                });
            }
            PopulationOrder::Amnesty => {
                let n = without();
                if n < 1000 {
                    return Err("Hardly anybody here lives without papers.".into());
                }
                let mood = amnesty_mood(n, book.years.last().copied().unwrap_or(0));
                q.influence = 25;
                q.lines.push(format!("{} people get papers", count_text(n)));
                q.lines.push(format!("−{mood} approval at home"));
                q.lines
                    .push("They pay taxes and can change employers freely".into());
                q.lines
                    .push("Others may come in the hope of a second amnesty".into());
            }
            PopulationOrder::Pension {
                age,
                rate,
                benefit,
                saved,
            } => {
                let s = &book.pension;
                let law = self.st().politics.countries[actor].law(LawCategory::Pensions);
                if law == Statute::OldAgeAtHome {
                    return Err("There is no state pension. Change the law first.".into());
                }
                if !(50..=75).contains(age)
                    || !(0..=350).contains(rate)
                    || !(100..=800).contains(benefit)
                    || !(0..=1000).contains(saved)
                {
                    return Err("Those numbers are out of range.".into());
                }
                let allowed = if law == Statute::PensionAccounts {
                    500..=1000
                } else {
                    0..=500
                };
                if !allowed.contains(saved) {
                    return Err(if law == Statute::PensionAccounts {
                        "Private accounts need at least half of the contributions.".into()
                    } else {
                        "Saving more than half needs a law on private pension accounts.".into()
                    });
                }
                if (s.age_goal, s.rate_goal, s.benefit_goal, s.saved)
                    == (age * 12, *rate, *benefit, *saved)
                {
                    return Err("The scheme already works like this.".into());
                }
                let anger = Self::reform_anger(s, *age, *rate, *benefit);
                q.influence = 15 + anger / 2;
                let gain = self.pension_forecast(&actor.0, *age, *rate, *benefit, *saved);
                q.lines.push(format!(
                    "The Treasury {} {} a year once it is complete",
                    if gain >= 0 { "saves" } else { "pays" },
                    crate::strategy::money_text(self.bps(content, actor, gain.abs()))
                ));
                if *saved > s.saved {
                    q.lines.push(
                        "Costs come first: saved money cannot pay the pensioners of today".into(),
                    );
                }
                if anger > 0 {
                    q.lines.push(format!(
                        "−{} mood among workers and pensioners, fading over years",
                        anger / 3
                    ));
                }
                q.lines
                    .push("Age moves a month each month, money a little at a time".into());
            }
            PopulationOrder::Expel { on } => {
                if (b.expelling > 0) == *on {
                    return Err("That is what happens today.".into());
                }
                if *on {
                    let n = without();
                    if n < 1000 {
                        return Err("Hardly anybody here lives without papers.".into());
                    }
                    let month = n * i64::from(EXPULSION_PACE) / 1000 * i64::from(b.quality) / 100;
                    q.influence = 15;
                    q.lines.push(format!(
                        "About {} people a month are taken away, at {}",
                        count_text(month),
                        crate::strategy::money_text((month * 6 / 1000).max(1))
                    ));
                    q.lines
                        .push("Employers lose workers, and their home countries object".into());
                } else {
                    q.lines.push("The raids stop".into());
                }
            }
        }
        Ok(q)
    }
    pub(in crate::strategy) fn population_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &PopulationOrder,
    ) -> Result<(), String> {
        let report = match order {
            PopulationOrder::Guard { level } => {
                format!(
                    "The border guard is ordered to {}.",
                    level.label().to_lowercase()
                )
            }
            PopulationOrder::Visa { country, rule } => format!(
                "Visas for citizens of {}: {}.",
                target_name(content, country),
                rule.label().to_lowercase()
            ),
            PopulationOrder::Refugees { rule } => {
                format!("Refugees at the border: {}.", rule.label().to_lowercase())
            }
            PopulationOrder::Amnesty => "People without papers may register as residents.".into(),
            PopulationOrder::Pension { age, .. } => {
                format!("The pension rules change; people will retire at {age}.")
            }
            PopulationOrder::Expel { on: true } => "Raids look for people without papers.".into(),
            PopulationOrder::Expel { on: false } => {
                "The raids on people without papers end.".into()
            }
        };
        let summary = matches!(order, PopulationOrder::Amnesty)
            .then(|| self.population_of(&id.0).papers[PopPapers::Without as usize]);
        let book = self
            .st_mut()
            .population
            .countries
            .get_mut(&id.0)
            .ok_or("Unknown country")?;
        match order {
            PopulationOrder::Guard { level } => book.borders.level = *level,
            PopulationOrder::Visa { country, rule } => {
                if *rule == VisaRule::Usual {
                    book.borders.visas.remove(country);
                } else {
                    book.borders.visas.insert(country.clone(), *rule);
                }
                let by = match rule {
                    VisaRule::Usual => 0,
                    VisaRule::Easy => 5,
                    VisaRule::Barred => -12,
                };
                let other = CountryId(country.clone());
                if by != 0 && self.st().nations.contains_key(&other) {
                    self.st_mut().shift_opinion(&other, id, by);
                }
            }
            PopulationOrder::Refugees { rule } => {
                book.borders.refugees = *rule;
                if *rule == RefugeeRule::TurnAway {
                    let n = self.nation_mut(id);
                    n.prestige = (n.prestige - 20).max(0);
                }
            }
            PopulationOrder::Amnesty => {
                let n = summary.unwrap_or(0);
                let mood = amnesty_mood(n, book.years.last().copied().unwrap_or(0));
                // They count fully in the economy from now on.
                book.settled += n * 2 / 3;
                book.borders.expelling = 0;
                for p in self.st_mut().population.provinces.values_mut() {
                    if p.counted_for != id.0 {
                        continue;
                    }
                    for c in &mut p.communities {
                        if c.papers == PopPapers::Without {
                            c.papers = PopPapers::Resident;
                        }
                    }
                    gather(&mut p.communities, 1, MAX_COMMUNITIES + NEWCOMERS);
                }
                self.shift_approval(id, -mood);
            }
            PopulationOrder::Pension {
                age,
                rate,
                benefit,
                saved,
            } => {
                let anger = Self::reform_anger(&book.pension, *age, *rate, *benefit);
                let s = &mut book.pension;
                s.anger = (s.anger + anger).min(40);
                (s.age_goal, s.rate_goal) = (age * 12, *rate);
                (s.benefit_goal, s.saved) = (*benefit, *saved);
            }
            PopulationOrder::Expel { on } => {
                book.borders.expelling = if *on { EXPULSION_PACE } else { 0 };
            }
        }
        self.event(id, false, report);
        Ok(())
    }
    /// What other governments do about borders: seldom, and for a reason.
    pub(in crate::strategy) fn population_ai(&mut self, content: &Content, id: &CountryId) {
        if !self.ai_chance(id, "people", 12) {
            return;
        }
        if self.ai_pensions(content, id) {
            return;
        }
        let Some(b) = self.border_service(&id.0).cloned() else {
            return;
        };
        if self.ai_neighbours(content, id, &b) {
            return;
        }
        let s = self.population_of(&id.0);
        let hidden = s.papers[PopPapers::Without as usize] * 1000 / s.people.max(1);
        let closed = self.entry_openness(&id.0) < 200 || self.exit_freedom(&id.0) < 500;
        let rich = self.cash_reserve(content, id, 300) > 0;
        let act = |world: &mut Self, order| {
            world.ai_order(content, id, StrategyAction::Population(order));
        };
        if closed && b.level < GuardLevel::Dense && rich {
            act(
                self,
                PopulationOrder::Guard {
                    level: GuardLevel::Dense,
                },
            );
        } else if !rich && !closed && b.level > GuardLevel::Regular && self.ai_chance(id, "cut", 15)
        {
            act(
                self,
                PopulationOrder::Guard {
                    level: GuardLevel::Regular,
                },
            );
        } else if hidden >= 25 && b.expelling == 0 {
            let open = self.entry_openness(&id.0) > 600;
            if open && self.ai_chance(id, "amnesty", 10) {
                act(self, PopulationOrder::Amnesty);
            } else if !open && self.ai_chance(id, "expel", 20) {
                act(self, PopulationOrder::Expel { on: true });
            }
        } else if hidden < 10 && b.expelling > 0 {
            act(self, PopulationOrder::Expel { on: false });
        }
    }
    /// Close the door to a country that closed its own, open it again when that ends, and turn
    /// to camps and guards when more people flee here than the country can take in.
    fn ai_neighbours(&mut self, content: &Content, id: &CountryId, b: &BorderService) -> bool {
        let barred = |world: &Self, by: &str, whom: &str| {
            world
                .border_service(by)
                .is_some_and(|o| o.visas.get(whom) == Some(&VisaRule::Barred))
        };
        let books = &self.st().population.countries;
        let mut answer = None;
        for other in books.keys().filter(|o| **o != id.0) {
            let mine = b.visas.get(other).copied().unwrap_or(VisaRule::Usual);
            let theirs = barred(self, other, &id.0);
            // Easy visas end where a law keeps nearly everybody out.
            let shut = mine == VisaRule::Easy && self.entry_openness(other) < 200;
            let rule = match (mine, theirs) {
                (VisaRule::Barred, false) => VisaRule::Usual,
                (VisaRule::Barred, true) => continue,
                (_, true) => VisaRule::Barred,
                _ if shut => VisaRule::Usual,
                _ => continue,
            };
            if !self.free_movement(&id.0, other) {
                answer = Some((other.clone(), rule));
                break;
            }
        }
        if let Some((country, rule)) = answer {
            if self.ai_chance(id, "visas", 40) {
                let order = PopulationOrder::Visa { country, rule };
                self.ai_order(content, id, StrategyAction::Population(order));
                return true;
            }
            return false;
        }
        // People who came for good within a year, for every thousand who live here.
        let s = self.population_of(&id.0);
        let come = s.flows.arrived * 1000 / s.people.max(1);
        let rule = match b.refugees {
            RefugeeRule::Settle if come > 25 => RefugeeRule::Camps,
            RefugeeRule::Camps if come > 60 => RefugeeRule::TurnAway,
            RefugeeRule::TurnAway if come < 10 => RefugeeRule::Camps,
            _ => return false,
        };
        if !self.ai_chance(id, "refuge", 30) {
            return false;
        }
        let order = PopulationOrder::Refugees { rule };
        self.ai_order(content, id, StrategyAction::Population(order));
        true
    }
    /// Governments put pension reform off until the bill has grown by one percent of the
    /// economy, and then do as little as they can.
    fn ai_pensions(&mut self, content: &Content, id: &CountryId) -> bool {
        let Some(s) = self.pension_scheme(&id.0).copied() else {
            return false;
        };
        let worse = self.pension_year(&id.0).gap - s.first;
        if s.law == Some(Statute::OldAgeAtHome) || worse < 100 || s.anger > 5 {
            return false;
        }
        let elected = self.politics_of(id).is_some_and(|p| p.regime.competitive());
        if !self.ai_chance(id, "pension", if elected { 15 } else { 30 }) {
            return false;
        }
        let years = s.age_goal / 12;
        let (age, rate) = if years < 67 {
            (years + 1, s.rate_goal)
        } else {
            (years, (s.rate_goal + 10).min(300))
        };
        self.ai_order(
            content,
            id,
            StrategyAction::Population(PopulationOrder::Pension {
                age,
                rate,
                benefit: s.benefit_goal.clamp(100, 800),
                saved: s.saved,
            }),
        )
    }
}
/// Approval an amnesty costs: up to eight points when every tenth person is concerned.
fn amnesty_mood(n: i64, people: i64) -> i32 {
    (2 + n * 60 / people.max(1)).min(8) as i32
}
/// A number of people as a reader would say it.
pub fn count_text(n: i64) -> String {
    match n {
        100_000_000.. => format!("{} million", (n + 500_000) / 1_000_000),
        999_500.. => {
            let tenths = (n + 50_000) / 100_000;
            format!("{}.{} million", tenths / 10, tenths % 10)
        }
        10_000.. => format!("{},000", (n + 500) / 1000),
        1000.. => format!("{},{:03}", n / 1000, n % 1000),
        _ => n.to_string(),
    }
}
