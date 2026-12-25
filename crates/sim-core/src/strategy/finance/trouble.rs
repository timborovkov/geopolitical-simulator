//! Missed payments, default, settlement with holders and the international lender.
use super::*;

pub const RESCUE_DAYS: u32 = 1095;
pub const RESCUE_OFFER_DAYS: u32 = 45;
const REVIEW_DAYS: u32 = 120;
const TRANCHES: u32 = 4;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RescueOffer {
    pub amount: Money,
    pub rate: i32,
    /// Yearly savings demanded, in basis points of GDP.
    pub cuts: i32,
    pub bargained: bool,
    pub expires: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RescueProgramme {
    pub since: CampaignDay,
    pub until: CampaignDay,
    pub next_review: CampaignDay,
    pub tranche: Money,
    pub left: u32,
    pub rate: i32,
    pub cuts: i32,
    /// Reviews failed.
    pub strikes: u32,
}
impl RescueProgramme {
    pub(super) fn valid(&self, day: CampaignDay) -> bool {
        self.since <= day
            && self.until > day
            && self.next_review > day
            && self.tranche.0 > 0
            && self.left <= TRANCHES
            && (0..=200).contains(&self.cuts)
            && self.strikes < 3
    }
}
impl World {
    /// For other systems: record that a state has stopped honouring its bonds.
    pub fn in_default(&self, id: &CountryId) -> bool {
        self.strategy.is_some() && self.stopped_debt(id) > 0
    }
    /// Is this government in the kind of trouble the international lender exists for?
    pub fn debt_trouble(&self, content: &Content, id: &CountryId) -> Option<String> {
        let p = self.purse(id);
        let size = self.gdp(content, id);
        let cash = self.countries[id].available_cash().0;
        if self.stopped_debt(id) > 0 {
            Some("Payments on the debt have stopped.".into())
        } else if let Some(d) = p.missed_since {
            Some(format!("Payments have been missed since {}.", spelled(d)))
        } else if p.rating <= 1 {
            Some("The rating says default is near.".into())
        } else if p.rating <= 7
            && self.principal_in_cash(id, CampaignDay::new(self.day.units() + 180)) + size / 200
                > cash
        {
            Some("More debt falls due within six months than the treasury can pay.".into())
        } else {
            None
        }
    }
    /// The terms the international lender would put on the table.
    pub(super) fn rescue_terms(&self, content: &Content, id: &CountryId) -> RescueOffer {
        let p = self.purse(id);
        let size = self.gdp(content, id);
        let need = 500 + self.overdue(id) * 10_000 / size;
        RescueOffer {
            amount: Money(self.bps(content, id, need.clamp(500, 900) as i32)),
            rate: self.fin().world_rate + 100,
            cuts: (60 + (9 - p.rating).max(0) * 5 + 15 * p.rescues.min(2) as i32).min(130),
            bargained: false,
            expires: CampaignDay::new(self.day.units() + RESCUE_OFFER_DAYS),
        }
    }
    /// Why the lender would or would not help.
    pub(super) fn rescue_welcome(&self, content: &Content, id: &CountryId) -> Acceptance {
        let mut a = Acceptance::default();
        a.add("The lender exists to help", 18);
        a.add(
            "Governments that bar you from their banks",
            -(self.credit_barred(id) as i32 * 9),
        );
        let friends: i32 = self
            .st()
            .nations
            .keys()
            .filter(|c| *c != id && self.gdp(content, c) * 5 > self.gdp(content, id))
            .map(|c| self.st().opinion(id, c).clamp(-50, 50))
            .sum::<i32>()
            / 40;
        a.add("What its members think of you", friends.clamp(-12, 12));
        a.add(
            "Programmes you walked out of",
            -(self.purse(id).rescues.min(3) as i32 * 4),
        );
        a.add("Your infamy", -(self.infamy(id) - 15).max(0) / 4);
        a
    }
    pub(super) fn start_rescue(&mut self, content: &Content, id: &CountryId, offer: &RescueOffer) {
        let day = self.day;
        let p = self.purse_mut(id);
        p.offer = None;
        p.rescues += 1;
        p.rescue = Some(RescueProgramme {
            since: day,
            until: CampaignDay::new(day.units() + RESCUE_DAYS),
            next_review: CampaignDay::new(day.units() + REVIEW_DAYS),
            tranche: Money((offer.amount.0 / i64::from(TRANCHES)).max(1)),
            left: TRANCHES,
            rate: offer.rate,
            cuts: offer.cuts,
            strikes: 0,
        });
        if p.bank.mandate == BankMandate::Controlled {
            p.bank.mandate = BankMandate::Guided;
        }
        self.pay_tranche(id);
        for (group, points) in [
            (GroupKind::Labour, -10),
            (GroupKind::Civic, -5),
            (GroupKind::CivilService, -8),
            (GroupKind::Business, 5),
        ] {
            self.group_remember(
                id,
                MemoryTopic::Group(group),
                points,
                900,
                "Cuts demanded by the international lender",
            );
        }
        self.group_remember(
            id,
            MemoryTopic::Unrest,
            8,
            540,
            "Cuts demanded by the international lender",
        );
        let place = name(content, id);
        self.event(id, true, format!(
            "Rescue agreed: {} over sixteen months. Public spending falls by {}% of GDP a year until {}, no money may be printed, and the lender checks every four months.",
            money_text(offer.amount.0), percent_text(offer.cuts), spelled(CampaignDay::new(day.units() + RESCUE_DAYS)),
        ));
        self.world_news(
            &[id],
            &format!("{place} accepts a rescue from the international lender."),
        );
    }
    fn pay_tranche(&mut self, id: &CountryId) -> i64 {
        let Some(r) = self.purse(id).rescue.clone().filter(|r| r.left > 0) else {
            return 0;
        };
        if let Some(r) = &mut self.purse_mut(id).rescue {
            r.left -= 1;
        }
        self.borrow_from(
            id,
            CreditHolder::Lender,
            BondTerm::Medium,
            true,
            r.tranche.0,
            r.rate,
            "Rescue loan from the international lender",
        )
    }
    /// What the lender would object to at a review held today.
    pub fn rescue_breach(&self, content: &Content, id: &CountryId) -> Option<&'static str> {
        let p = self.purse(id);
        let r = p.rescue.as_ref()?;
        if p.printed * 10_000 / self.gdp(content, id) > 60 {
            Some("money was printed")
        } else if p.bank.mandate == BankMandate::Controlled {
            Some("the central bank takes orders again")
        } else if self.day.units() - r.since.units() > 300
            && self.public_balance(content, id) < -400
        {
            Some("the state still lives beyond its means")
        } else {
            None
        }
    }
    pub(super) fn step_rescue(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        if self
            .purse(id)
            .offer
            .as_ref()
            .is_some_and(|o| o.expires <= day)
        {
            self.purse_mut(id).offer = None;
            self.event(id, true, "The international lender's offer has lapsed.");
        }
        let Some(r) = self.purse(id).rescue.clone() else {
            return;
        };
        if r.until <= day {
            self.purse_mut(id).rescue = None;
            self.group_remember(id, MemoryTopic::Legitimacy, 4, 540, "The rescue is over");
            self.event(id, true, "The rescue programme ends. The budget is your own again; the loans remain to be repaid.");
            return;
        }
        if r.next_review > day {
            return;
        }
        let breach = self.rescue_breach(content, id);
        if let Some(r) = &mut self.purse_mut(id).rescue {
            r.next_review = CampaignDay::new(day.units() + REVIEW_DAYS);
            r.strikes += u32::from(breach.is_some());
        }
        match breach {
            Some(why) if r.strikes >= 2 => self.end_rescue(content, id, &format!("The international lender walks away: {why}.")),
            Some(why) => self.event(id, true, format!("The lender holds back its money: {why}. A third failed review ends the programme.")),
            None => {
                let got = self.pay_tranche(id);
                if got > 0 {
                    self.event(id, false, format!("The lender is satisfied and pays {}.", money_text(got)));
                }
            }
        }
    }
    pub(super) fn end_rescue(&mut self, content: &Content, id: &CountryId, text: &str) {
        let day = self.day;
        let p = self.purse_mut(id);
        p.rescue = None;
        p.next_rescue = CampaignDay::new(day.units() + 730);
        let f = self.fin_mut();
        f.panic = (f.panic + 4).min(100);
        let grade = self.purse(id).rating - 2;
        self.event(id, true, text.to_string());
        self.set_rating(content, id, grade.max(1));
        let place = name(content, id);
        self.world_news(
            &[id],
            &format!("the rescue programme of {place} collapses."),
        );
    }

    pub(super) fn step_missed(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        let missed = self.overdue(id);
        let small = (self.gdp(content, id) / 10_000).max(1);
        let since = self.purse(id).missed_since;
        if missed <= small {
            if since.is_some() {
                self.purse_mut(id).missed_since = None;
                self.event(
                    id,
                    true,
                    "Every missed payment on the public debt has been made good.",
                );
            }
            return;
        }
        let Some(since) = since else {
            self.purse_mut(id).missed_since = Some(day);
            self.event(id, true, format!(
                "The state misses {} it owes to bond holders. After {MISSED_LIMIT_DAYS} days this counts as a default.",
                money_text(missed),
            ));
            return;
        };
        let days = day.units() - since.units();
        if days == 90 {
            self.event(id, true, "Three months of missed payments. Holders are calling their lawyers; three more months and the state is in default.");
        }
        if days >= MISSED_LIMIT_DAYS {
            self.declare_default(content, id, DefaultScope::Everyone);
        }
    }
    /// Payments stop. The debt stays on the books until the holders agree to a cut.
    pub(super) fn declare_default(
        &mut self,
        content: &Content,
        id: &CountryId,
        scope: DefaultScope,
    ) {
        let day = self.day;
        let mut lenders: Vec<CountryId> = vec![];
        let c = &mut **self.countries.get_mut(id).expect("country");
        // Unpaid interest is lost to the holders and leaves the unpaid bills.
        let lost = c.arrears_external.0;
        c.arrears_external.0 = 0;
        c.arrears.0 -= lost;
        let mut hit = 0;
        if let Some(f) = &mut c.financing {
            if let Some(b) = f.interest_accrual.as_mut().and_then(|i| i.bonds.as_mut()) {
                b.forgiven.0 += lost;
            }
            for b in &mut f.instruments {
                if let DebtOrigin::Bond {
                    holder, stopped, ..
                } = &mut b.origin
                {
                    let caught = match holder {
                        CreditHolder::Lender => false,
                        CreditHolder::Domestic => scope == DefaultScope::Everyone,
                        _ => true,
                    };
                    if caught && b.outstanding.0 > 0 {
                        *stopped = true;
                        hit += b.outstanding.0;
                        if let CreditHolder::State(s) = holder
                            && !lenders.contains(s)
                        {
                            lenders.push(s.clone());
                        }
                    }
                }
            }
        }
        let share = hit * 100 / self.gdp(content, id);
        let world: i64 = self.st().nations.keys().map(|c| self.gdp(content, c)).sum();
        let weight = (self.gdp(content, id) * 200 / world) as i32;
        let p = self.purse_mut(id);
        p.missed_since = None;
        p.sale = None;
        p.defaults.push(DefaultRecord {
            day,
            scope,
            weight: 100,
        });
        p.next_talks = CampaignDay::new(day.units() + 90);
        let f = self.fin_mut();
        f.panic = (f.panic + 10 + weight.min(30)).min(100);
        self.set_rating(content, id, 0);
        let me = id.clone();
        let others: Vec<CountryId> = self
            .st()
            .nations
            .keys()
            .filter(|c| **c != me)
            .cloned()
            .collect();
        for other in &others {
            let by = if lenders.contains(other) { -20 } else { -4 };
            self.st_mut().shift_opinion(id, other, by);
        }
        self.nation_mut(id).gain_prestige(-10);
        self.group_remember(
            id,
            MemoryTopic::Group(GroupKind::Business),
            if scope == DefaultScope::Everyone {
                -22
            } else {
                -10
            },
            1400,
            "Default on the public debt",
        );
        self.group_remember(
            id,
            MemoryTopic::Group(GroupKind::Professionals),
            if scope == DefaultScope::Everyone {
                -16
            } else {
                -5
            },
            1100,
            "Default on the public debt",
        );
        self.group_remember(
            id,
            MemoryTopic::Legitimacy,
            if scope == DefaultScope::Everyone {
                -12
            } else {
                -5
            },
            1100,
            "Default on the public debt",
        );
        self.group_remember(
            id,
            MemoryTopic::Unrest,
            if scope == DefaultScope::Everyone {
                14
            } else {
                6
            },
            540,
            "Default on the public debt",
        );
        let place = name(content, id);
        self.event(id, true, format!(
            "Default: payments stop on bonds worth {share}% of GDP ({}). No market will lend until the holders accept a settlement, and they will remember for fifteen years.",
            scope.label().to_lowercase(),
        ));
        self.world_news(
            &[id],
            &format!("{place} defaults on its debt. Lenders everywhere count their risks."),
        );
    }
    /// Bonds a settlement would cover.
    pub(super) fn talks_cover(&self, id: &CountryId) -> i64 {
        let stopped = self.stopped_debt(id);
        if stopped > 0 {
            return stopped;
        }
        self.countries[id].financing.as_ref().map_or(0, |f| {
            f.instruments
                .iter()
                .filter(|b| {
                    matches!(
                        b.bond_terms(),
                        Some((CreditHolder::Domestic | CreditHolder::Foreign, ..))
                    )
                })
                .map(|b| b.outstanding.0)
                .sum()
        })
    }
    /// Would the holders accept losing this percentage?
    pub(super) fn settlement_welcome(
        &self,
        content: &Content,
        id: &CountryId,
        cut: i32,
    ) -> Acceptance {
        let mut a = Acceptance::default();
        let p = self.purse(id);
        a.add("What they would lose", -cut);
        a.add("Fear of getting nothing", (9 - p.rating).max(0) * 2);
        if self.stopped_debt(id) > 0
            && let Some(d) = p.defaults.last()
        {
            let months = (self.day.units() - d.day.units()) / 30;
            a.add("Tired of waiting", (months as i32 * 2).min(30));
            a.add("Payments have stopped", 12);
        }
        if p.missed_since.is_some() {
            a.add("Payments are being missed", 8);
        }
        if p.rescue.is_some() {
            a.add("The international lender vouches for you", 10);
        }
        a.add(
            "Size of the debt",
            ((self.debt_share(content, id) - 6000) / 400).clamp(0, 12) as i32,
        );
        a.add(
            "They know you can pay",
            -((self.countries[id].available_cash().0 * 100 / self.gdp(content, id) - 4).clamp(0, 20)
                as i32),
        );
        a
    }
    pub(super) fn settle_with_holders(&mut self, content: &Content, id: &CountryId, cut: i32) {
        let day = self.day;
        let agreed = self.stopped_debt(id) == 0;
        let rate = (self.fin().world_rate + 120).min(600);
        let mut kept: Vec<(CreditHolder, bool, i64)> = vec![];
        let mut lost = 0;
        let c = &mut **self.countries.get_mut(id).expect("country");
        if let Some(f) = &mut c.financing {
            for b in &mut f.instruments {
                let Some((holder, _, foreign_money, stopped)) = b.bond_terms() else {
                    continue;
                };
                let market = matches!(holder, CreditHolder::Domestic | CreditHolder::Foreign);
                if b.outstanding.0 == 0 || !(stopped || agreed && market) {
                    continue;
                }
                let left = b.outstanding.0 * i64::from(100 - cut) / 100;
                lost += b.outstanding.0 - left;
                c.debt.0 -= b.outstanding.0;
                match kept
                    .iter_mut()
                    .find(|k| &k.0 == holder && k.1 == foreign_money)
                {
                    Some(k) => k.2 += left,
                    None => kept.push((holder.clone(), foreign_money, left)),
                }
                b.outstanding.0 = 0;
            }
        }
        // New paper comes due in three steps, the first after five years.
        for (holder, foreign_money, left) in kept {
            for (step, term, years) in [
                (0, BondTerm::Medium, 5),
                (1, BondTerm::Long, 10),
                (2, BondTerm::Long, 15),
            ] {
                let part = left / 3 + if step == 0 { left % 3 } else { 0 };
                self.add_bond(
                    id,
                    holder.clone(),
                    term,
                    foreign_money,
                    part,
                    rate,
                    CampaignDay::new(day.units() + years * 365),
                );
            }
        }
        self.shift_worth(id, lost);
        let p = self.purse_mut(id);
        p.missed_since = None;
        p.next_talks = CampaignDay::new(day.units() + 1095);
        if agreed {
            p.defaults.push(DefaultRecord {
                day,
                scope: DefaultScope::Everyone,
                weight: 45,
            });
            p.rests
                .insert("sale".into(), CampaignDay::new(day.units() + 180));
        }
        let grade = if agreed {
            self.purse(id).rating.min(3)
        } else {
            2
        };
        self.set_rating(content, id, grade);
        self.event(id, true, format!(
            "Settlement: holders give up {cut}% of what they were owed, {} in all. The rest is due in five, ten and fifteen years at {}.",
            money_text(lost), rate_text(rate),
        ));
        let place = name(content, id);
        self.world_news(
            &[id],
            &format!("{place} settles with its creditors, who lose {cut}% of their money."),
        );
    }
}
pub(super) fn percent_text(bps: i32) -> String {
    if bps % 100 == 0 {
        format!("{}", bps / 100)
    } else {
        format!("{}.{}", bps / 100, bps % 100 / 10)
    }
}
