//! How uprisings end, and what they leave behind.
use super::climate::QUIET_AFTER_RISING;
use super::*;
use crate::strategy::views::{name, target_name};

/// Years after which a province that broke away may think again.
const RETURN_YEARS: u32 = 12;

impl World {
    /// Settle an armed uprising whose outcome is clear. Tells whether it is over.
    pub(super) fn end_if_decided(&mut self, content: &Content, id: u64) -> bool {
        let r = self.rb().rising(id).expect("uprising").clone();
        if r.talks.is_some_and(|d| d <= self.day) {
            self.finish_talks(content, id);
            return self.rb().rising(id).is_none();
        }
        if r.strength <= 0 {
            self.close_rising(content, id, RebelEnding::Defeated);
            return true;
        }
        if r.talks.is_some() {
            return false;
        }
        let months = (self.day.units() - r.stage_since.units()) / 30;
        let roll = |w: &Self, percent: i32| w.roll(&format!("rebels:end:{id}"), 100) < percent;
        let ending = match self.rebel_power(&r) {
            None if r.strength >= REBELS_MARCH && months >= 12 && roll(self, 25) => {
                Some(RebelEnding::Takeover)
            }
            None if months >= 48 && roll(self, 4) => Some(RebelEnding::Settled),
            None => None,
            Some(_) if r.cause == RebelCause::Power => (r.stage == RebelStage::CivilWar
                && r.strength >= REBELS_MARCH - 10
                && months >= 18
                && roll(self, if r.strength >= REBELS_MARCH { 15 } else { 5 }))
            .then_some(RebelEnding::Takeover),
            Some(_)
                if r.movement.is_some()
                    && r.strength < 10
                    && self.rebel_yearly(&r) < 0
                    && roll(self, 4) =>
            {
                Some(RebelEnding::Defeated)
            }
            Some(_) => (r.stage >= RebelStage::Rebellion
                && r.strength >= REBELS_DIVIDE + 10
                && r.held
                    .get(&r.home)
                    .is_some_and(|v| *v >= if r.movement.is_some() { 65 } else { 100 })
                && months >= 30
                && roll(self, 6))
            .then_some(RebelEnding::Breakaway),
        };
        match ending {
            Some(e) => {
                self.close_rising(content, id, e);
                true
            }
            None => false,
        }
    }
    pub(super) fn finish_talks(&mut self, content: &Content, id: u64) {
        let Some(r) = (self.rb().rising(id))
            .filter(|r| r.talks.is_some_and(|d| d <= self.day))
            .cloned()
        else {
            return;
        };
        if self.roll(&format!("peace:{id}"), 100) < self.talks_chance(&r) {
            self.close_rising(content, id, RebelEnding::Settled);
        } else {
            self.talks_collapse(content, &r);
        }
    }
    /// Every uprising against a government ends at once, and the anger behind it.
    pub(in crate::strategy) fn quell_risings(&mut self, content: &Content, id: &CountryId) {
        let risings: Vec<u64> = self.rb().against(&id.0).map(|r| r.id).collect();
        for rising in risings {
            self.close_rising(content, rising, RebelEnding::Faded);
        }
        let provinces: Vec<String> = (self.st().provinces_of(&id.0))
            .map(|(p, _)| p.to_owned())
            .collect();
        for p in provinces {
            self.calm_anger(&p, 0);
        }
    }
    pub(super) fn close_rising(&mut self, content: &Content, id: u64, ending: RebelEnding) {
        let since = self.rb().rising(id).and_then(|r| self.rising_since(r));
        let list = &mut self.rb_mut().risings;
        let Some(at) = list.iter().position(|r| r.id == id) else {
            return;
        };
        let r = list.remove(at);
        let day = self.day;
        let rest = if r.stage == RebelStage::Discontent {
            1095
        } else {
            QUIET_AFTER_RISING
        };
        let until = CampaignDay::new(day.units() + rest);
        if self.rising_movement(&r).is_some() {
            self.rest_from_arms(&r, until);
        } else {
            self.rb_mut().rest.insert(r.country.clone(), until);
        }
        let s = self.rb_mut();
        if ending != RebelEnding::Faded || r.stage > RebelStage::Protest {
            s.records.push(RebelRecord {
                country: r.country.clone(),
                home: r.home.clone(),
                cause: r.cause,
                began: r.began,
                ended: day,
                peak: r.stage,
                ending,
                since,
            });
            if s.records.len() > REBEL_RECORDS {
                s.records.remove(0);
            }
        }
        match self.rebel_power(&r) {
            Some(power) => self.power_after(content, &r, &power, ending),
            None => self.minor_after(content, &r, ending),
        }
    }
    fn power_after(
        &mut self,
        content: &Content,
        r: &RebelRising,
        id: &CountryId,
        ending: RebelEnding,
    ) {
        if self.movement_after(content, r, id, ending) {
            return;
        }
        let place = self.province_name(content, &r.home);
        let country = name(content, id);
        let mut places: Vec<String> = r.held.keys().cloned().collect();
        if !places.contains(&r.home) {
            places.push(r.home.clone());
        }
        let text = match ending {
            RebelEnding::Faded => {
                if r.stage >= RebelStage::Protest {
                    self.event(id, false, format!("The marches in {place} have ended."));
                }
                return;
            }
            RebelEnding::Defeated => {
                for p in &places {
                    self.calm_anger(p, 35);
                }
                self.nation_mut(id).gain_prestige(3);
                self.reward_backers(content, r, id, RebelSide::Government);
                if r.stage >= RebelStage::Rebellion {
                    format!("The rebellion in {place} is over. The government has won.")
                } else {
                    format!("The last armed bands in {place} give up.")
                }
            }
            RebelEnding::Settled => {
                for p in &places {
                    self.calm_anger(p, 20);
                }
                if r.cause == RebelCause::Power {
                    self.rebels_join_politics(id);
                    format!(
                        "The war of words and weapons in {country} ends with a signature. The opposition gets a voice."
                    )
                } else {
                    let day = self.day;
                    for p in &places {
                        self.rb_mut().home_rule.insert(p.clone(), day);
                    }
                    let text = format!(
                        "{country} and the leaders of {place} sign. The province gets its own parliament."
                    );
                    self.record_statehood(&[&id.0, &r.home], &text);
                    text
                }
            }
            RebelEnding::Takeover => {
                for p in &places {
                    self.calm_anger(p, 15);
                }
                self.rebels_take_power(content, id);
                self.reward_backers(content, r, id, RebelSide::Rebels);
                self.shift_tension(2);
                format!("The rebels enter the capital. {country} has a new government.")
            }
            RebelEnding::Breakaway => self.break_away(content, r, id),
        };
        self.world_news(&[id], &text);
    }
    /// The side they paid for won. Gratitude is worth something.
    pub(super) fn reward_backers(
        &mut self,
        content: &Content,
        r: &RebelRising,
        id: &CountryId,
        winner: RebelSide,
    ) {
        let place = name(content, id);
        for (b, _) in r.backers_of(winner) {
            self.st_mut()
                .shift_opinion(b, id, if winner == RebelSide::Rebels { 30 } else { 12 });
            self.nation_mut(b).gain_prestige(3);
            self.event(b, false, format!("The side you helped in {place} has won."));
        }
    }
    /// The rebel provinces leave. The country keeps its capital and most of its land.
    fn break_away(&mut self, content: &Content, r: &RebelRising, id: &CountryId) -> String {
        let day = self.day;
        let seat = seat_province(id);
        let old = province_profile(&r.home).map(|p| p.country.clone());
        let back = r.cause == RebelCause::OldFlag;
        let mut gone = vec![];
        for (p, share) in &r.held {
            if *share < 50 || seat == Some(p.as_str()) {
                continue;
            }
            let to = match &old {
                Some(o) if back => o.0.clone(),
                _ => p.clone(),
            };
            self.calm_anger(p, 0);
            if self.transfer_province(p, &to).is_err() {
                continue;
            }
            if !back {
                self.rb_mut().free.insert(
                    p.clone(),
                    FreeProvince {
                        from: id.clone(),
                        since: day,
                        recognised: false,
                    },
                );
            }
            self.rb_mut().home_rule.remove(p);
            if let Some(p) = self.st_mut().provinces.provinces.get_mut(p) {
                p.mood = (p.mood + 25).min(80);
            }
            gone.push(self.province_name(content, p));
        }
        self.th_mut().claims.retain(|p, _| !r.held.contains_key(p));
        self.nation_mut(id).gain_prestige(-12);
        self.shift_approval(id, -6);
        self.shift_tension(2);
        for b in r.backers_of(RebelSide::Rebels).map(|(b, _)| b) {
            self.nation_mut(b).gain_prestige(4);
        }
        let list = gone.join(" and ");
        let country = name(content, id);
        let text = match &old {
            Some(o) if back => format!("{list} returns to {}.", name(content, o)),
            _ => format!("{list} breaks away from {country} and governs itself."),
        };
        self.record_statehood(&[&id.0, &r.home], &text);
        text
    }
    fn minor_after(&mut self, content: &Content, r: &RebelRising, ending: RebelEnding) {
        let place = target_name(content, &r.country);
        let Some(m) = self.st_mut().minors.get_mut(&r.country) else {
            return;
        };
        let text = match ending {
            RebelEnding::Faded | RebelEnding::Breakaway => {
                if r.stage < RebelStage::Protest {
                    return;
                }
                m.stability = (m.stability + 4).min(95);
                format!("{place} steps back from the brink.")
            }
            RebelEnding::Defeated => {
                m.stability = (m.stability + 14).min(60);
                for (b, _) in r.backers_of(RebelSide::Government) {
                    m.gain(b, 15);
                }
                for (b, _) in r.backers_of(RebelSide::Rebels) {
                    m.influence.insert(b.clone(), 0);
                }
                format!("The civil war in {place} is over. The government has won.")
            }
            RebelEnding::Settled => {
                m.stability = (m.stability + 20).min(60);
                format!("The two sides in {place} sign a peace and share the government.")
            }
            RebelEnding::Takeover => {
                m.stability = (m.stability + 12).min(50);
                // The old government's friends are not the new one's.
                let old: Vec<CountryId> = m.influence.keys().cloned().collect();
                for b in old {
                    if !r.backers.contains_key(&b)
                        && let Some(v) = m.influence.get_mut(&b)
                    {
                        *v = *v * 2 / 3;
                    }
                }
                for (b, _) in r.backers_of(RebelSide::Government) {
                    if let Some(v) = m.influence.get_mut(b) {
                        *v /= 4;
                    }
                }
                for (b, _) in r.backers_of(RebelSide::Rebels) {
                    m.gain(b, 35);
                }
                format!("The rebels enter the capital. {place} has a new government.")
            }
        };
        m.influence.retain(|_, v| *v > 0);
        if let Some(s) = &m.sphere
            && !m.influence.contains_key(s)
        {
            m.sphere = None;
        }
        self.minor_news(&r.country, &text);
        for (b, side) in &r.backers {
            let won = matches!(
                (ending, side.side),
                (RebelEnding::Defeated, RebelSide::Government)
                    | (RebelEnding::Takeover, RebelSide::Rebels)
            );
            if won {
                self.nation_mut(b).gain_prestige(3);
                self.event(b, false, format!("The side you helped in {place} has won."));
            }
        }
        self.review_spheres(content);
    }
    /// Provinces on their own: the wound heals, and a few think again.
    pub(super) fn review_free_provinces(&mut self, content: &Content) {
        let list: Vec<(String, FreeProvince)> = self
            .rb()
            .free
            .iter()
            .map(|(p, f)| (p.clone(), f.clone()))
            .collect();
        for (p, f) in list {
            let years = (self.day.units() - f.since.units()) / 365;
            if self.st().province_holder(&p) != Some(p.as_str()) {
                self.rb_mut().free.remove(&p);
                continue;
            }
            let place = self.province_name(content, &p);
            let country = name(content, &f.from);
            if !f.recognised
                && f.from != self.player
                && years >= 4
                && self.roll(&format!("recognise:{p}"), 100) < 2
            {
                self.recognise_province(content, &f.from, &p);
                continue;
            }
            let trusted = self
                .politics_of(&f.from)
                .is_some_and(|x| x.legitimacy >= 60 && self.countries[&f.from].approval >= 55);
            if years >= RETURN_YEARS
                && trusted
                && self.roll(&format!("return:{p}"), 1000) < 6
                && self.transfer_province(&p, &f.from.0).is_ok()
            {
                let day = self.day;
                self.rb_mut().free.remove(&p);
                self.rb_mut().home_rule.insert(p.clone(), day);
                let text = format!("{place} votes to rejoin {country}, with its own parliament.");
                self.world_news(&[&f.from], &text);
                self.record_statehood(&[&f.from.0, &p], &text);
            }
        }
    }
    pub(super) fn recognise_province(&mut self, content: &Content, id: &CountryId, p: &str) {
        if let Some(f) = self.rb_mut().free.get_mut(p) {
            f.recognised = true;
        }
        let others: Vec<CountryId> = self
            .countries
            .keys()
            .filter(|c| *c != id)
            .cloned()
            .collect();
        for c in others {
            self.st_mut().shift_opinion(id, &c, 4);
        }
        let text = format!(
            "{} recognises {} as a state of its own.",
            name(content, id),
            self.province_name(content, p)
        );
        self.world_news(&[id], &text);
        self.record_statehood(&[&id.0, p], &text);
    }
}
