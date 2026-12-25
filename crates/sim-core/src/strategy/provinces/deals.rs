//! Foreign money for a named province: a port or a railway in return for goodwill,
//! interest or the takings.
use super::*;
use crate::strategy::views::{money_text, name, target_name};

/// Days an offer to the player stays open.
pub const PROVINCE_OFFER_DAYS: u32 = 60;

simple_enum!(
    /// What the builder gets for the work.
    ProvinceTerms {
        Grant => "Gift",
        Loan => "Loan",
        Concession => "Concession",
    }
);
impl ProvinceTerms {
    pub fn about(self) -> &'static str {
        match self {
            Self::Grant => "You pay. They remember it.",
            Self::Loan => "They pay you back with interest, if they can.",
            Self::Concession => "You run it for twenty years and keep a share of the takings.",
        }
    }
    /// Percent of the price paid back each year, and for how many years.
    pub fn income(self) -> (i64, u32) {
        match self {
            Self::Grant => (0, 0),
            Self::Loan => (11, 12),
            Self::Concession => (7, 20),
        }
    }
}
/// A foreign offer waiting for the player's answer.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProvinceOffer {
    pub id: u64,
    pub from: CountryId,
    pub province: String,
    pub work: ProvinceWork,
    pub terms: ProvinceTerms,
    pub cost: i64,
    pub expires: CampaignDay,
}
/// Yearly payments for something a foreign government built.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProvinceLease {
    pub project: u64,
    pub province: String,
    pub work: ProvinceWork,
    pub terms: ProvinceTerms,
    pub investor: CountryId,
    /// Who signed. The deal dies with their rule.
    pub host: String,
    pub yearly: i64,
    pub starts: CampaignDay,
    pub until: CampaignDay,
}
impl World {
    fn province_share(
        &self,
        content: &Content,
        id: &CountryId,
        code: &str,
        terms: ProvinceTerms,
    ) -> i32 {
        let full = self.deal_share(content, id, code);
        match terms {
            ProvinceTerms::Grant => full * 3 / 2,
            ProvinceTerms::Loan => full * 3 / 4,
            ProvinceTerms::Concession => full,
        }
    }
    pub(super) fn province_offer_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        province: &str,
        work: ProvinceWork,
        terms: ProvinceTerms,
    ) -> Result<Quote, String> {
        let state = self.st();
        let holder = state.province_holder(province).ok_or("Unknown province.")?;
        if holder == actor.0 {
            return Err("This province is yours: build it yourself.".into());
        }
        self.province_work_refusal(content, province, work)?;
        let place = self.province_name(content, province);
        let host = CountryId(holder.to_string());
        let who = target_name(content, holder);
        let cost = self.province_work_cost(content, province, work);
        let mut q = Quote {
            cash: Money(cost),
            days: Some(self.province_work_days(content, province, work)),
            lines: vec![format!("+{} infrastructure in {place}", work.gain())],
            ..Quote::default()
        };
        let (rate, years) = terms.income();
        if rate > 0 {
            q.lines.push(format!(
                "Pays you {} a year for {years} years once it opens",
                money_text(cost * rate / 100)
            ));
        }
        if state.nations.contains_key(&host) {
            if state.at_war(actor, &host) {
                return Err(format!("You are at war with {who}."));
            }
            if state.has_pact(actor, &host, Pact::Sanctions) {
                return Err(format!("Sanctions stand between you and {who}."));
            }
            if state.provinces.offers.iter().any(|o| &o.from == actor) {
                return Err(format!("{who} is still thinking about your last offer."));
            }
            q.influence = 15;
            let warmth = province_warmth(terms);
            q.lines.push(format!("+{warmth} opinion with {who}"));
            // The player's own government answers in person.
            if host != self.player {
                q.acceptance =
                    Some(self.province_welcome(content, actor, &host, province, terms, cost));
            }
            return Ok(q);
        }
        let minor = state.minors.get(holder).ok_or(format!(
            "{place} broke away and takes no offers from abroad yet."
        ))?;
        self.occupied_refusal(content, holder)?;
        if self.pledged_out(actor, holder).is_some() {
            return Err(format!("You promised by treaty to leave {who} alone."));
        }
        let own = minor.influence.get(actor).copied().unwrap_or(0);
        if own < 10 && terms == ProvinceTerms::Concession {
            return Err(format!(
                "{who} gives concessions only to friends: 10 points of share needed, you have {own}."
            ));
        }
        q.influence = 25;
        q.lines.push(format!(
            "+{} points of share in {who}",
            self.province_share(content, actor, holder, terms)
                .min(100 - own)
        ));
        if rate > 0 {
            q.lines.push(format!(
                "Payments stop if {who} falls apart or changes hands"
            ));
        }
        if let Some(owner) = minor.sphere.as_ref().filter(|o| *o != actor) {
            q.lines.push(format!(
                "−6 opinion with {}, whose sphere this is",
                name(content, owner)
            ));
        }
        Ok(q)
    }
    /// Would another power let these builders in?
    fn province_welcome(
        &self,
        content: &Content,
        from: &CountryId,
        host: &CountryId,
        province: &str,
        terms: ProvinceTerms,
        cost: i64,
    ) -> Acceptance {
        let state = self.st();
        let mut a = Acceptance::default();
        let p = state.province(province).expect("province");
        a.add("Opinion of you", state.opinion(from, host) / 3);
        a.add("The province needs it", (62 - p.infrastructure) / 3);
        a.add(
            "A tight budget at home",
            if self.cash_reserve(content, host, 250) < 0 {
                8
            } else {
                0
            },
        );
        match terms {
            ProvinceTerms::Grant => a.add("It costs them nothing", 8),
            ProvinceTerms::Loan => a.add("It must be paid back", -8),
            ProvinceTerms::Concession => a.add("Foreigners would run it", -16),
        }
        a.add("Safe hands at home", -6);
        if state.has_pact(from, host, Pact::Alliance) {
            a.add("Your alliance", 10);
        }
        if state.has_pact(from, host, Pact::Trade) {
            a.add("Your trade agreement", 5);
        }
        if self.rivals_with(from, host) || self.rivals_with(host, from) {
            a.add("Declared rivalry", -30);
        }
        let debts: i64 = state
            .provinces
            .leases
            .iter()
            .filter(|l| &l.investor == from && l.host == host.0)
            .map(|l| l.yearly)
            .sum();
        a.add(
            "Already owes you for others",
            -((debts * 10).min(cost * 20) / cost.max(1)) as i32,
        );
        a
    }
    /// What an offer means for the side that receives it.
    pub fn province_host_lines(&self, content: &Content, o: &ProvinceOffer) -> Vec<String> {
        let from = name(content, &o.from);
        let mut out = self.province_work_lines(content, &o.province, o.work);
        out.insert(0, format!("{from} pays {}", money_text(o.cost)));
        let (rate, years) = o.terms.income();
        if rate > 0 {
            out.push(format!(
                "You pay {} a year for {years} years once it opens",
                money_text(o.cost * rate / 100)
            ));
        }
        out.push(format!("+{} opinion with {from}", province_warmth(o.terms)));
        out
    }
    pub(super) fn province_offer_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        province: &str,
        work: ProvinceWork,
        terms: ProvinceTerms,
        quote: &Quote,
    ) {
        let place = self.province_name(content, province);
        let Some(holder) = self.st().province_holder(province).map(String::from) else {
            return;
        };
        let host = CountryId(holder.clone());
        if host == self.player {
            let expires = CampaignDay::new(self.day.units() + PROVINCE_OFFER_DAYS);
            let offer = self.st_mut().allocate();
            self.st_mut().provinces.offers.push(ProvinceOffer {
                id: offer,
                from: id.clone(),
                province: province.into(),
                work,
                terms,
                cost: quote.cash.0,
                expires,
            });
            self.event(
                &host,
                true,
                format!(
                    "{} offers to build in {place}: {}, as a {}.",
                    name(content, id),
                    work.label().to_lowercase(),
                    terms.label().to_lowercase()
                ),
            );
            self.event(
                id,
                false,
                format!(
                    "Offer to build in {place} sent to {}.",
                    name(content, &host)
                ),
            );
            return;
        }
        if quote.acceptance.as_ref().is_some_and(|a| !a.accepted()) {
            self.event(
                id,
                false,
                format!(
                    "{} declines your offer to build in {place}.",
                    target_name(content, &holder)
                ),
            );
            return;
        }
        if self.st().minors.contains_key(&holder) {
            let share = self.province_share(content, id, &holder, terms);
            let minor = self
                .st_mut()
                .minors
                .get_mut(&holder)
                .expect("regional state");
            minor.gain(id, share);
            let patron = minor.sphere.clone().filter(|o| o != id);
            if let Some(owner) = patron {
                self.st_mut().shift_opinion(id, &owner, -6);
                self.event(
                    &owner,
                    owner == self.player,
                    format!(
                        "{} will build in {place}, inside your sphere: {}.",
                        name(content, id),
                        work.label().to_lowercase()
                    ),
                );
            }
        } else {
            self.st_mut()
                .shift_opinion(id, &host, province_warmth(terms));
        }
        self.open_province_deal(content, id, province, work, terms, quote.cash.0);
        self.review_spheres(content);
    }
    fn open_province_deal(
        &mut self,
        content: &Content,
        investor: &CountryId,
        province: &str,
        work: ProvinceWork,
        terms: ProvinceTerms,
        cost: i64,
    ) {
        let paid = self.strategy_spend(
            investor,
            Account::External,
            cost,
            "Building in foreign provinces",
            true,
        );
        let project =
            self.start_province_work(content, investor, province, work, Some(terms), paid);
        let host = self
            .st()
            .province_holder(province)
            .unwrap_or(province)
            .to_string();
        let (rate, years) = terms.income();
        if rate > 0 {
            let starts = CampaignDay::new(
                self.day.units() + self.province_work_days(content, province, work),
            );
            self.st_mut().provinces.leases.push(ProvinceLease {
                project,
                province: province.into(),
                work,
                terms,
                investor: investor.clone(),
                host: host.clone(),
                yearly: paid * rate / 100,
                starts,
                until: CampaignDay::new(starts.units() + years * 365),
            });
        }
        let text = format!(
            "{} and {} agree on {} in {}: {} for {}.",
            name(content, investor),
            target_name(content, &host),
            work.label().to_lowercase(),
            self.province_name(content, province),
            terms.label().to_lowercase(),
            money_text(paid)
        );
        let host = CountryId(host);
        if self.st().nations.contains_key(&host) {
            self.world_news(&[investor, &host], &text);
        } else {
            self.world_news(&[investor], &text);
        }
    }
    pub(super) fn province_offer_answer(&mut self, content: &Content, offer: u64, accept: bool) {
        let offers = &mut self.st_mut().provinces.offers;
        let Some(at) = offers.iter().position(|o| o.id == offer) else {
            return;
        };
        let o = offers.remove(at);
        let Some(host) = self.st().province_holder(&o.province).map(String::from) else {
            return;
        };
        let host = CountryId(host);
        let place = self.province_name(content, &o.province);
        if !accept {
            let player = self.player.clone();
            self.st_mut().shift_opinion(&o.from, &player, -3);
            self.event(
                &player,
                false,
                format!(
                    "The offer from {} to build in {place} is turned down.",
                    name(content, &o.from)
                ),
            );
            return;
        }
        if self.countries[&o.from].available_cash().0 < o.cost {
            self.event(
                &host,
                false,
                format!(
                    "{} can no longer pay for the work in {place}.",
                    name(content, &o.from)
                ),
            );
            return;
        }
        self.st_mut()
            .shift_opinion(&o.from, &host, province_warmth(o.terms));
        self.open_province_deal(content, &o.from, &o.province, o.work, o.terms, o.cost);
    }
    pub(in crate::strategy) fn expire_province_offers(&mut self, content: &Content) {
        let day = self.day;
        let stale: Vec<u64> = self
            .st()
            .provinces
            .offers
            .iter()
            .filter(|o| {
                o.expires <= day
                    || self.st().province_holder(&o.province) != Some(self.player.0.as_str())
                    || self.st().at_war(&o.from, &self.player)
            })
            .map(|o| o.id)
            .collect();
        for id in stale {
            self.province_offer_answer(content, id, false);
        }
    }
    /// Collect a month of payments and end the deals nobody honours any more.
    pub(super) fn settle_province_leases(&mut self, content: &Content) {
        let day = self.day;
        for l in self.st().provinces.leases.clone() {
            let state = self.st();
            let host = CountryId(l.host.clone());
            let power = state.nations.contains_key(&host);
            let place = self.province_name(content, &l.province);
            let broken = if state.province_holder(&l.province) != Some(l.host.as_str()) {
                Some(format!("{place} has changed hands"))
            } else if power && state.at_war(&l.investor, &host) {
                Some("the war ends every contract".to_string())
            } else if state.minors.get(&l.host).is_some_and(|m| m.stability < 15) {
                Some(format!("{place} can no longer pay"))
            } else {
                None
            };
            let over = l.until <= day;
            if broken.is_some() || over {
                self.st_mut()
                    .provinces
                    .leases
                    .retain(|x| x.project != l.project);
                let text = match broken {
                    Some(why) => format!(
                        "Your payments for {} stop: {why}.",
                        l.work.label().to_lowercase()
                    ),
                    None => format!(
                        "The contract for {} in {place} is paid off.",
                        l.work.label().to_lowercase()
                    ),
                };
                self.event(&l.investor, false, text);
                continue;
            }
            if l.starts > day {
                continue;
            }
            let due = l.yearly / 12;
            let paid = if power {
                self.strategy_spend(
                    &host,
                    Account::External,
                    due,
                    "Payments for foreign-built works",
                    false,
                )
            } else {
                due
            };
            self.strategy_receive(&l.investor, paid, "Income from works built abroad");
        }
    }
}
fn province_warmth(terms: ProvinceTerms) -> i32 {
    match terms {
        ProvinceTerms::Grant => 8,
        ProvinceTerms::Loan => 3,
        ProvinceTerms::Concession => 2,
    }
}
