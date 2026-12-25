//! What other governments do with provinces: connect the ones that pay, settle
//! setbacks, and now and then build abroad for influence or income.
use super::*;

impl World {
    pub(in crate::strategy) fn provinces_ai(&mut self, content: &Content, id: &CountryId) {
        self.ai_province_setbacks(content, id);
        let fighting = self.st().wars_of(id).next().is_some();
        if fighting {
            return;
        }
        if self.ai_chance(id, "province:work", 14)
            && self.province_projects(&id.0).count() < 2
            && self.cash_reserve(content, id, 380) > 0
        {
            self.ai_improve(content, id);
        }
        if self.ai_chance(id, "province:abroad", 6) && self.cash_reserve(content, id, 480) > 0 {
            self.ai_build_abroad(content, id);
        }
    }
    fn ai_province_setbacks(&mut self, content: &Content, id: &CountryId) {
        let stuck: Vec<u64> = self
            .st()
            .provinces
            .projects
            .iter()
            .filter(|w| &w.payer == id && w.trouble.is_some())
            .map(|w| w.id)
            .collect();
        for project in stuck {
            let answer = if self.cash_reserve(content, id, 350) > 0 {
                ProvinceAnswer::Pay
            } else if self.ai_chance(id, "province:cut", 25) {
                ProvinceAnswer::Cut
            } else {
                ProvinceAnswer::Wait
            };
            self.province_order(content, id, ProvinceOrder::Settle { project, answer });
        }
    }
    fn province_order(&mut self, content: &Content, id: &CountryId, order: ProvinceOrder) -> bool {
        self.ai_order(content, id, StrategyAction::Province(order))
    }
    /// Which work helps a province most.
    fn ai_work_for(&self, content: &Content, id: &str) -> Option<ProvinceWork> {
        let state = self.st();
        let p = state.province(id)?;
        let place = state.economy.places.iter().find(|p| p.id == id);
        let tight = place.is_some_and(|p| p.access() < 1000);
        ProvinceWork::ALL
            .iter()
            .filter(|w| self.province_work_refusal(content, id, **w).is_ok())
            .max_by_key(|w| {
                let value = match w {
                    ProvinceWork::Rail => 12 + if tight { 8 } else { 0 },
                    ProvinceWork::Port => 9,
                    ProvinceWork::Grid => 6,
                };
                (value - 5 * p.stages[**w as usize], **w)
            })
            .copied()
    }
    fn ai_improve(&mut self, content: &Content, id: &CountryId) {
        let best = self
            .st()
            .provinces_of(&id.0)
            .filter_map(|(key, p)| {
                let profile = province_profile(key)?;
                let need = (92 - p.infrastructure).max(0);
                let value = need * (30 + profile.economy.min(200)) / 40
                    + (45 - p.mood).max(0)
                    + self.roll(&format!("province:{}:{key}", id.0), 25);
                Some((value, key.to_string()))
            })
            .filter(|(v, _)| *v >= 25)
            .max();
        if let Some((_, province)) = best
            && let Some(work) = self.ai_work_for(content, &province)
        {
            self.province_order(content, id, ProvinceOrder::Improve { province, work });
        }
    }
    /// One idea abroad: a state worth courting, or a friendly power that needs money.
    fn ai_build_abroad(&mut self, content: &Content, id: &CountryId) {
        let state = self.st();
        let Some(rules) = &content.strategy else {
            return;
        };
        let mut ideas: Vec<(i32, String)> = rules
            .minors
            .iter()
            // A full nation is asked province by province, like the older powers.
            .filter(|m| !self.is_dual(&m.code))
            .filter(|m| self.occupied_refusal(content, &m.code).is_ok())
            .filter_map(|m| {
                let s = &state.minors[&m.code];
                let own = s.influence.get(id).copied().unwrap_or(0);
                let friend = s
                    .sphere
                    .as_ref()
                    .is_some_and(|o| o != id && state.has_pact(id, o, Pact::Alliance));
                ((15..80).contains(&own) && !friend)
                    .then(|| (m.weight * 4 + own / 2, m.code.clone()))
            })
            .collect();
        for (key, p) in &state.provinces.provinces {
            let host = CountryId(p.holder.clone());
            if province_profile(key).is_none() || &host == id || !state.nations.contains_key(&host)
            {
                continue;
            }
            let warm = state.opinion(id, &host);
            if warm >= 15 && p.infrastructure < 58 {
                ideas.push((warm / 3 + (58 - p.infrastructure) / 2, key.clone()));
            }
        }
        let best = ideas
            .into_iter()
            .map(|(v, key)| (v + self.roll(&format!("abroad:{}:{key}", id.0), 30), key))
            .max();
        let Some((_, province)) = best else { return };
        let Some(work) = self.ai_work_for(content, &province) else {
            return;
        };
        let terms = match self.roll(&format!("abroad:terms:{}", id.0), 10) {
            0..=3 => ProvinceTerms::Grant,
            4..=6 => ProvinceTerms::Loan,
            _ => ProvinceTerms::Concession,
        };
        let order = ProvinceOrder::Offer {
            province,
            work,
            terms,
        };
        // A polite government asks first and does not collect refusals.
        let welcome = self
            .strategy_quote(content, id, &StrategyAction::Province(order.clone()))
            .is_ok_and(|q| {
                q.cash.0 * 2 < self.countries[id].available_cash().0
                    && q.acceptance.is_none_or(|a| a.accepted())
            });
        if welcome {
            self.province_order(content, id, order);
        }
    }
}
