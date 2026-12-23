//! Work, pay, private building, ownership and strikes, once a month.
use super::*;

/// Percent of each industry's jobs held by unskilled, skilled and graduate workers.
fn skills(good: Good) -> [i64; HOME_SKILLS] {
    match good {
        Good::Grain => [75, 20, 5],
        Good::Coal | Good::Metals => [55, 38, 7],
        Good::Consumer => [60, 32, 8],
        Good::Oil | Good::Gas | Good::Steel => [35, 50, 15],
        Good::Vehicles | Good::Chemicals => [30, 50, 20],
        Good::Machinery | Good::Arms => [20, 55, 25],
        Good::Electronics => [30, 35, 35],
        Good::Pharma => [10, 35, 55],
        Good::Services => [3, 17, 80],
    }
}
/// Thousandths of the workforce that industry employs; the rest serve, trade and govern.
const INDUSTRY_SHARE: i64 = 260;
/// Percent of running costs that is pay.
const PAY_SHARE: i64 = 60;

impl HomeMarket {
    /// Thousandths of ordinary running costs at today's pay.
    pub(in crate::strategy::industry) fn wage_bill(&self, good: Good) -> i64 {
        if !self.is_open() {
            return 1000;
        }
        let pay: i64 = skills(good)
            .iter()
            .zip(&self.wages)
            .map(|(share, wage)| share * i64::from(*wage))
            .sum::<i64>()
            / 100;
        1000 + (pay - 10_000) * PAY_SHARE / 1000
    }
    /// Thousandths of a full normal shift at work.
    pub(in crate::strategy::industry) fn shift(&self, good: Good) -> i64 {
        match self.staff[good.index()] {
            0 => 1000,
            v => i64::from(v),
        }
    }
    /// Thousandths of ordinary output per shift: strikes, harvests, tired deposits, and
    /// the slack of state ownership.
    pub(in crate::strategy::industry) fn yield_of(&self, good: Good) -> i64 {
        if !self.is_open() {
            return 1000;
        }
        let k = good.index();
        let mut out = 1000 - i64::from(self.owned[k] - self.founded[k]) * 6 / 10;
        if good == Good::Grain {
            out = out * i64::from(self.harvest) / 1000;
        }
        if k < self.wear.len() {
            out = out * (10_000 - i64::from(self.wear[k])) / 10_000;
        }
        if self.policy(good).champion {
            out = out * 104 / 100;
        }
        if self.strike.as_ref().is_some_and(|s| s.good == good) {
            out = out * 65 / 100;
        }
        out
    }
    /// Draw on commercial stocks for a day; answers what share of the gap they cover.
    pub(in crate::strategy::industry) fn serve_shelves(
        &mut self,
        good: Good,
        fresh: i32,
        unsold: i64,
    ) -> i64 {
        // Nobody keeps software or a power cut in a warehouse.
        if good == Good::Services {
            return 0;
        }
        let shelf = &mut self.shelves[good.index()];
        let usual = equilibrium_shelf(fresh, unsold);
        let above = *shelf - usual;
        *shelf += above.signum() * -(above.abs() / 45 + 1).min(above.abs());
        i64::from(above.clamp(0, 500)) * 14 / 10
    }
    pub(in crate::strategy::industry) fn pay_mood(&self, living: i64, usual: i64) -> i32 {
        if !self.is_open() {
            return 0;
        }
        let real = i64::from(self.pay()) * usual.max(1) / living.max(1);
        let idle = i64::from(self.slack.max(0)) / 25;
        (((real - 10_000) / 400).clamp(-3, 3) - idle).clamp(-4, 3) as i32
    }
    pub(in crate::strategy::industry) fn queue_mood(&self) -> i32 {
        let rations = self.policy.iter().filter(|p| p.ration).count() as i32;
        let empty = (0..GOODS)
            .filter(|k| self.policy[*k].cap > 0 && self.fresh[*k] < 900)
            .count() as i32;
        -(rations * 2 + empty + i32::from(self.strike.is_some())).min(5)
    }
}
impl IndustryState {
    /// Industrial jobs by skill at today's shifts.
    fn skilled_jobs(n: &NationIndustry) -> [i64; HOME_SKILLS] {
        let mut out = [0; HOME_SKILLS];
        for g in Good::ALL {
            let k = g.index();
            let jobs = i64::from(n.levels[k])
                * i64::from(g.info().jobs * n.methods[k].info().jobs)
                * n.home.shift(*g)
                / 100;
            for (slot, share) in out.iter_mut().zip(skills(*g)) {
                *slot += jobs * share / 100;
            }
        }
        out.map(|v| v.max(1))
    }
    /// Give a country its first home prices, workforce and owners.
    pub(in crate::strategy::industry) fn open_home(&mut self, id: &CountryId) {
        let n = &self.nations[id];
        let prices = Good::ALL
            .iter()
            .map(|g| self.home_parts(n, *g).total())
            .collect::<Vec<_>>();
        let prices: [i32; GOODS] = prices.try_into().expect("one price per good");
        let staff = std::array::from_fn(|k| self.home_crew(n, Good::ALL[k]));
        let law = World::law_at_start(id, LawCategory::Economy).unwrap_or(Statute::GuidedMarket);
        let (share, _, most) = state_share(law);
        let owned: [i32; GOODS] = std::array::from_fn(|k| {
            // Oil, mines and arms are rarely left to the market alone.
            let more = match Good::ALL[k] {
                Good::Oil | Good::Gas | Good::Coal | Good::Metals | Good::Arms => share,
                Good::Grain | Good::Consumer => -share / 2,
                _ => 0,
            };
            (share + more).clamp(0, most.max(share))
        });
        let old = &n.home;
        let mut home = HomeMarket {
            prices,
            history: vec![prices],
            demand: old.demand,
            shelves: old.shelves,
            fresh: old.fresh,
            staff,
            haul: [1000; GOODS],
            access: old.access,
            owned,
            founded: owned,
            confidence: 50,
            mood_before: 50,
            wages: [10_000; HOME_SKILLS],
            wage_history: vec![10_000],
            harvest: 1000,
            purse: vec![1000; PURSES],
            ..HomeMarket::default()
        };
        if home.access.iter().all(|v| *v == 0) {
            home.access = [1000; GOODS];
            home.shelves = [1000; GOODS];
            home.fresh = n.supply;
        }
        let n = self.nations.get_mut(id).expect("nation");
        n.home = home;
        let jobs = Self::skilled_jobs(n);
        n.home.usual_skills = jobs;
        n.home.jobs_before = jobs.iter().sum();
        // Closed borders and the time of year count from the first day.
        let n = &self.nations[id];
        let prices: [i32; GOODS] =
            std::array::from_fn(|k| self.home_parts(n, Good::ALL[k]).total());
        let home = &mut self.nations.get_mut(id).expect("nation").home;
        home.prices = prices;
        home.history = vec![prices];
        let back = self.home_return(&self.nations[id]);
        self.nations.get_mut(id).expect("nation").home.usual_return = back;
    }
    /// Profit in thousandths of all industrial output.
    pub(in crate::strategy::industry) fn home_return(&self, n: &NationIndustry) -> i32 {
        let made: i64 = n.made.iter().sum();
        let profit: i64 = Good::ALL
            .iter()
            .map(|g| n.made[g.index()] * self.margin(n, *g) / 1000)
            .sum();
        (profit * 1000 / made.max(1)).clamp(-1500, 1500) as i32
    }
    /// The price level of a household basket, 10 000 at ordinary world prices.
    pub(in crate::strategy::industry) fn home_living(&self, n: &NationIndustry) -> i64 {
        HOME_BASKET
            .iter()
            .map(|(g, w)| w * i64::from(self.national_price(n, *g)))
            .sum::<i64>()
            / HOME_BASKET.iter().map(|(_, w)| w).sum::<i64>()
    }
}
impl World {
    /// Once a month: pay, purses, investors, private sites, strikes and running policies.
    pub(in crate::strategy::industry) fn home_monthly(
        &mut self,
        content: &Content,
        ids: &[CountryId],
    ) {
        for id in ids {
            self.home_pay_policies(content, id);
            self.home_labour(id);
            self.home_owners(id);
            self.home_builders(content, id);
            self.home_closures(id);
            self.home_strikes(content, id);
            self.home_harvest(id);
            let home = self.home_mut(id);
            let (prices, pay) = (home.prices, home.pay());
            home.history.push(prices);
            home.wage_history.push(pay);
            if home.history.len() > HOME_HISTORY {
                home.history.remove(0);
            }
            if home.wage_history.len() > HOME_HISTORY {
                home.wage_history.remove(0);
            }
        }
    }
    pub(in crate::strategy::industry) fn home_mut(&mut self, id: &CountryId) -> &mut HomeMarket {
        &mut self
            .st_mut()
            .industry
            .nations
            .get_mut(id)
            .expect("nation")
            .home
    }
    /// What unions add to pay under today's labour law, in hundredths of a percent.
    fn home_unions(law: Option<Statute>) -> i32 {
        match law {
            Some(Statute::UnionsBanned) => -250,
            Some(Statute::FreeUnions) => 250,
            Some(Statute::BoardSeats) => 300,
            _ => 0,
        }
    }
    fn home_labour(&mut self, id: &CountryId) {
        let law = Self::home_unions(Some(self.polity(id).law(LawCategory::Labour)))
            - Self::home_unions(Self::law_at_start(id, LawCategory::Labour));
        let market = &self.st().industry;
        let n = &market.nations[id];
        let drag = self.tax_drag(id);
        let mut home = n.home.clone();
        let jobs = IndustryState::skilled_jobs(n);
        let total: i64 = jobs.iter().sum();
        // Displaced people look for other work and mostly find it within two years.
        let change = (total - home.jobs_before) * INDUSTRY_SHARE / home.jobs_before.max(1);
        let boom = (home.confidence - 50) / 8;
        // High income tax leaves some people idle for as long as it is new.
        let above = home.slack - drag;
        home.slack -= change as i32 + above * 6 / 100 + above.signum() + boom;
        home.slack = home.slack.clamp(-60, 400);
        home.jobs_before = total;
        let living = market.home_living(n);
        let dear = ((living - n.usual_living) * 10_000 / n.usual_living.max(1)) as i32;
        for (s, now) in jobs.iter().enumerate() {
            let usual = &mut home.usual_skills[s];
            let wanted = ((now - *usual) * 1000 / (*usual).max(1)).clamp(-400, 400) as i32;
            *usual += (now - *usual) * 3 / 100 + (now - *usual).signum();
            // Employers bid for hands that are scarce; the idle settle for less.
            let target = 10_000 + wanted * 6 - home.slack * [12, 9, 6][s] + dear * 40 / 100 + law;
            let step = (target.clamp(7000, 16_000) - home.wages[s]) / 9;
            home.wages[s] += step;
        }
        let profit = market.home_return(n) - home.usual_return;
        let grain = i64::from(home.prices[Good::Grain.index()]) - 10_000;
        let slack = i64::from(home.slack);
        let wages = home.wages.map(|w| i64::from(w) / 10);
        let hire = 1000 - slack * 8 / 10;
        let nominal = [
            (wages[0] * 6 + wages[1] * 4) / 10 * hire / 1000,
            1000 + grain / 20 + i64::from(home.harvest - 1000) / 3,
            wages[1] * hire / 1000,
            wages[2],
            1000 + i64::from(profit) * 2,
            500 + wages[1] / 2,
            1000,
            1000,
            1000,
            wages[0] * (1000 - slack * 2) / 1000,
        ];
        // The poor spend most of what they have on food, heat and clothes.
        let thirds = [10, 10, 9, 6, 3, 8, 11, 12, 11, 14];
        for (at, pay) in nominal.iter().enumerate() {
            let burden = 1000 + i64::from(dear) / 10 * thirds[at] / 10;
            let target = (pay * 1000 / burden.max(400)).clamp(400, 2000) as i32;
            home.purse[at] += (target - home.purse[at]) / 3;
        }
        *self.home_mut(id) = home;
    }
    /// Investors look at profits, the news and one another.
    fn home_owners(&mut self, id: &CountryId) {
        let state = self.st();
        let n = &state.industry.nations[id];
        let back = state.industry.home_return(n);
        let war = state.wars_of(id).next().is_some();
        let tension = state.tension;
        // A sixth of a month's profit is set aside, up to two years of it.
        let year: i64 = Good::ALL
            .iter()
            .map(|g| n.made[g.index()] * state.industry.margin(n, *g) / 1000)
            .sum();
        let earned = year / 72;
        let most_saved = year.max(0) / 3;
        let (_, least, most) = state_share(self.polity(id).law(LawCategory::Economy));
        let home = self.home_mut(id);
        let gap = back - home.usual_return;
        home.usual_return += gap / 20 + gap.signum();
        home.till = (home.till + earned).clamp(0, most_saved);
        let target =
            53 + gap - (tension - 25) / 6 - if war { 12 } else { 0 } - home.slack.max(0) / 8;
        let now = home.confidence;
        // Optimism feeds on itself for a while, and so does gloom.
        let herd = (now - home.mood_before) * 3 / 4;
        home.confidence = (now + (target - now) / 8 + herd).clamp(5, 95);
        home.mood_before = now;
        // A new economic order changes who owns what, a point at a time.
        for k in 0..GOODS {
            if home.owned[k] > most {
                home.owned[k] -= 1;
            } else if home.owned[k] < least {
                home.owned[k] += 1;
            }
        }
    }
    /// Chance in percent that a new site opens this month, sites at once, and whether a
    /// plan rather than a profit decides.
    pub(in crate::strategy::industry) fn home_drive(&self, id: &CountryId) -> (i32, usize, bool) {
        let bold = self.national_industry(id).map_or(0, |n| n.home.confidence);
        match self.polity(id).law(LawCategory::Economy) {
            Statute::FreeMarket => (bold * 30 / 100, 3, false),
            Statute::SocialMarket => (bold * 24 / 100, 2, false),
            Statute::CommandEconomy => (9, 2, true),
            _ => (bold * 18 / 100, 2, false),
        }
    }
    fn home_builders(&mut self, content: &Content, id: &CountryId) {
        // Finished plants first.
        let home = self.home_mut(id);
        let mut opened = vec![];
        for s in &mut home.sites {
            s.done += 30;
        }
        home.sites.retain(|s| {
            if s.done >= s.days {
                opened.push(s.good);
            }
            s.done < s.days
        });
        for good in opened {
            if self.st().industry.nations[id].levels[good.index()] >= self.industry_cap(id, good) {
                continue;
            }
            let n = self.st_mut().industry.nations.get_mut(id).expect("nation");
            n.levels[good.index()] = (n.levels[good.index()] + 1).min(200);
            if id == &self.player {
                self.event(
                    id,
                    false,
                    format!(
                        "Companies open new {} without waiting for you.",
                        good.info().industry.to_lowercase()
                    ),
                );
            }
        }
        let (chance, room, plan) = self.home_drive(id);
        if self.st().industry.nations[id].home.sites.len() >= room
            || self.roll(&format!("home:site:{}", id.0), 100) >= chance
        {
            return;
        }
        let Some(good) = self.home_site_choice(id, plan) else {
            return;
        };
        let i = self.investment(content, id, good);
        let policy = *self.st().industry.nations[id].home.policy(good);
        let quick = policy.champion || policy.licence == HomeLicence::Fast;
        // A company without savings builds nothing.
        if self.st().industry.nations[id].home.till < i.cost {
            return;
        }
        let days = if quick {
            i.days * 3 / 4
        } else {
            i.days * 5 / 4
        };
        let home = self.home_mut(id);
        home.till -= i.cost;
        home.dues += i.cost;
        home.sites.push(HomeSite {
            good,
            done: 0,
            days: days.max(30),
            state: plan,
        });
    }
    /// A day's wages for builders on company sites, paid with the other incomes of the day.
    pub(crate) fn home_pay_builders(&mut self, id: &CountryId) {
        let Some(dues) = self.home_market(id).map(|h| h.dues).filter(|v| *v > 0) else {
            return;
        };
        let paid = self.pay(
            id,
            Account::External,
            Account::Households,
            (dues / 90 + 1).min(dues),
            "Builders on company sites",
        );
        self.home_mut(id).dues -= paid;
    }
    /// The industry private owners, or planners, would build next.
    pub(in crate::strategy::industry) fn home_site_choice(
        &self,
        id: &CountryId,
        plan: bool,
    ) -> Option<Good> {
        let market = &self.st().industry;
        let n = &market.nations[id];
        let taste = industry_profile(id).taste;
        Good::ALL
            .iter()
            .filter(|&g| {
                let k = g.index();
                let known =
                    n.levels[k] > 0 || g.info().needs.is_none_or(|t| n.research.known.contains(t));
                known
                    && n.planned(*g) + n.home.building(*g) < self.industry_cap(id, *g)
                    && (plan || n.home.policy(*g).licence != HomeLicence::Few)
                    && (n.need[k] > 0 || n.levels[k] > 0)
                    // Weapons are ordered by governments.
                    && *g != Good::Arms
            })
            .filter_map(|g| {
                let k = g.index();
                let policy = n.home.policy(*g);
                let mut score = if plan {
                    // The plan looks at empty shelves and at what planners admire.
                    i64::from(1000 - n.supply[k]) + if taste.contains(g) { 60 } else { 0 }
                        - n.home.building(*g) as i64 * 60
                } else {
                    let margin = if n.levels[k] > 0 {
                        market.margin(n, *g)
                    } else {
                        i64::from(g.base_margin())
                            + (i64::from(market.national_price(n, *g)) - 10_500) / 10
                    };
                    if margin < 110 {
                        return None;
                    }
                    margin - i64::from(n.home.building(*g)) * 60
                        + i64::from(n.levels[k].min(12)) * 2
                };
                if policy.champion {
                    score += 60;
                }
                if policy.licence == HomeLicence::Fast {
                    score += 30;
                }
                let whim = self.roll(&format!("home:pick:{}:{k}", id.0), 50);
                Some((score + i64::from(whim), *g))
            })
            .max()
            .map(|(_, g)| g)
    }
    /// Plants that lose money year after year close; the state holds on longer.
    fn home_closures(&mut self, id: &CountryId) {
        for g in Good::ALL {
            let k = g.index();
            let market = &self.st().industry;
            let n = &market.nations[id];
            let bleeding = n.levels[k] > 1 && market.margin(n, *g) < -40;
            let months = n.home.losses[k];
            let patience = 12 + n.home.owned[k] * 48 / 100;
            let shut = bleeding
                && months >= patience
                && self.roll(&format!("home:close:{}:{k}", id.0), 100) < 20;
            let home = self.home_mut(id);
            home.losses[k] = if bleeding {
                (months + 1).min(120)
            } else {
                months / 2
            };
            if !shut {
                continue;
            }
            home.losses[k] = patience / 2;
            self.st_mut()
                .industry
                .nations
                .get_mut(id)
                .expect("nation")
                .levels[k] -= 1;
            if id == &self.player {
                self.event(
                    id,
                    true,
                    format!(
                        "{} close after a long run of losses. Their workers look for new jobs.",
                        g.info().industry
                    ),
                );
            }
        }
    }
    fn home_strikes(&mut self, content: &Content, id: &CountryId) {
        let day = self.day;
        let home = &self.st().industry.nations[id].home;
        if let Some(strike) = home.strike {
            if strike.until <= day {
                let home = self.home_mut(id);
                home.strike = None;
                // The last offer is rarely nothing.
                for w in &mut home.wages[..2] {
                    *w = (*w + 120).min(16_000);
                }
                if id == &self.player {
                    self.event(
                        id,
                        false,
                        format!(
                            "The strike in {} is over. Pay went up a little.",
                            strike.good.info().industry.to_lowercase()
                        ),
                    );
                }
            }
            return;
        }
        // Pay lost to inflation counts as well; a wage pact keeps the peace.
        let Some(kept) = self.money_strike_pay(id) else {
            return;
        };
        let books = self.industry_books(content, id);
        let n = &self.st().industry.nations[id];
        let real =
            i64::from(home.pay()) * n.usual_living.max(1) / books.living.max(1) * kept / 10_000;
        let anger = ((9900 - real) / 25).clamp(0, 60) as i32;
        let voice = match self.polity(id).law(LawCategory::Labour) {
            Statute::UnionsBanned => 25,
            Statute::OfficialUnions => 40,
            _ => 100,
        };
        let chance = (8 + anger * 4) * voice / 100;
        if self.roll(&format!("home:strike:{}", id.0), 1000) >= chance {
            return;
        }
        let good = Good::ALL
            .iter()
            .filter(|g| n.levels[g.index()] >= 3 && **g != Good::Services)
            .max_by_key(|g| {
                let jobs = n.levels[g.index()] * g.info().jobs;
                (
                    jobs.min(30) + self.roll(&format!("home:union:{}:{}", id.0, g.index()), 40),
                    **g,
                )
            })
            .copied();
        let Some(good) = good else {
            return;
        };
        let length = 25 + self.roll(&format!("home:strike:{}:days", id.0), 40) as u32;
        self.home_mut(id).strike = Some(HomeStrike {
            good,
            since: day,
            until: CampaignDay::new(day.units() + length),
        });
        if id == &self.player {
            self.event(
                id,
                true,
                format!(
                    "Strike: work stops across your {}. Settle it, or wait it out.",
                    good.info().industry.to_lowercase()
                ),
            );
        }
    }
    /// Weather once a year, and deposits that give a little less every month.
    fn home_harvest(&mut self, id: &CountryId) {
        let start = self.day.units();
        let luck = 930 + self.roll(&format!("home:harvest:{}", id.0), 141);
        let bad = self.roll(&format!("home:weather:{}", id.0), 100) < 7;
        let n = self.st_mut().industry.nations.get_mut(id).expect("nation");
        // The crop is known at the end of summer; the year before carries over.
        if start % 360 / 30 == 8 {
            let crop = if bad { luck - 90 } else { luck };
            n.home.harvest = (n.home.harvest + crop * 2) / 3;
        }
        let deposits = industry_profile(id).deposits;
        for (k, cap) in deposits.iter().enumerate() {
            if *cap > 0 && n.levels[k] > 0 {
                // Fields worked at their limit tire fastest; new finds and better tools
                // are what research brings.
                let use_of = n.levels[k] * 100 / cap;
                n.home.wear[k] = (n.home.wear[k] + 1 + use_of.min(120) / 60).min(1500);
            }
        }
    }
    /// The household economy counts everyone out of work; this layer adds what its own
    /// booms and slumps have done to that number. In thousandths of the workforce.
    pub fn home_jobless(&self, id: &CountryId) -> i32 {
        let Some(c) = self.countries.get(id) else {
            return 0;
        };
        let (mut able, mut busy) = (0i64, 0i64);
        for h in &c.households {
            able += h.working_age.0 as i64;
            busy += h.employed.0 as i64;
        }
        let ordinary = ((able - busy) * 1000 / able.max(1)) as i32;
        let slack = self.national_industry(id).map_or(0, |n| n.home.slack);
        (ordinary + slack).clamp(5, 700)
    }
}
