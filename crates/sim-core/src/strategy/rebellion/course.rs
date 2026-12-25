//! The course of an uprising: stages, the balance of strength and land in rebel hands.
use super::*;
use crate::strategy::views::target_name;

/// Strength at which armed bands hold land.
pub const REBELS_HOLD: i32 = 30;
/// Strength at which an uprising can divide a country.
pub const REBELS_DIVIDE: i32 = 55;
/// Strength at which the capital itself is in danger.
pub const REBELS_MARCH: i32 = 85;

/// A stage inside the title of a movement's struggle.
fn stage_word(stage: RebelStage) -> &'static str {
    match stage {
        RebelStage::Discontent => "discontent",
        RebelStage::Protest => "protest",
        RebelStage::Bands => "armed struggle",
        RebelStage::Rebellion => "uprising",
        RebelStage::CivilWar => "war of independence",
    }
}

impl World {
    /// What an uprising is called, in a few words.
    pub fn rising_name(&self, content: &Content, r: &RebelRising) -> String {
        let country = target_name(content, &r.country);
        let place = self.province_name(content, &r.home);
        if let Some(m) = self.rising_movement(r) {
            return format!("{}: {} in {place}", m.group(), stage_word(r.stage));
        }
        match (r.stage, r.cause) {
            (RebelStage::CivilWar, _) => format!("Civil war in {country}"),
            (stage, RebelCause::Power) => format!("{} in {country}", stage.label()),
            (stage, _) => format!("{} in {place}", stage.label()),
        }
    }
    /// Why the rebels gain or lose strength each month, in points.
    pub fn rebel_balance(&self, r: &RebelRising) -> Vec<(String, i32)> {
        let mut out: Vec<(String, i32)> = vec![];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                out.push((label.into(), v));
            }
        };
        let state = self.st();
        let day = self.day;
        let rebels = r.backers_of(RebelSide::Rebels).count() as i32;
        let friends = r.backers_of(RebelSide::Government).count() as i32;
        if let Some(id) = self.rebel_power(r) {
            let n = &state.nations[&id];
            if let Some(m) = self.rising_movement(r) {
                let support = m.support.get(&r.home).map_or(0, |v| v / 10);
                add(
                    "Support among the people",
                    ((support - 25) / 8).clamp(-3, 6),
                );
                add("An organised movement", m.organisation / 30);
                if support >= 35 {
                    // A few fighters among their own people are hard to find; an army of them
                    // has more to hold than it can.
                    add(
                        "Small groups are hard to find",
                        ((29 - r.strength) / 5).clamp(0, 4),
                    );
                }
                add(
                    "More land than they can hold",
                    -((r.strength - 65) / 6).clamp(0, 4),
                );
                add(
                    "Land they govern themselves",
                    (r.held.values().sum::<i32>() / 60).min(3),
                );
                add("The fortunes of war this year", self.fortunes_of_war(r));
            } else {
                add(
                    "Support among the people",
                    ((self.province_anger(&r.home) - 35) / 8).clamp(-3, 6),
                );
            }
            let legitimacy = self.polity(&id).legitimacy;
            add("Weak government", ((45 - legitimacy) / 12).clamp(0, 3));
            add(
                "The army is busy elsewhere",
                i32::from(state.wars_of(&id).next().is_some()),
            );
            add(
                "Hills and forests to hide in",
                i32::from(matches!(
                    province_terrain(&r.home),
                    Terrain::Mountains | Terrain::Jungle
                )),
            );
            add("The reach of the state", -2);
            match r.stance {
                RebelStance::Local => {}
                RebelStance::Police => add(
                    "Police operations",
                    if r.stage <= RebelStage::Bands { -2 } else { -1 },
                ),
                RebelStance::Army => add("Army operations", -(3 + n.readiness / 30)),
            }
        } else {
            let stability = state.minors.get(&r.country).map_or(50, |m| m.stability);
            add("A weak state", ((46 - stability) / 9).clamp(-2, 4));
            add("Government troops", -1);
        }
        let old = state.rebels.before.get(&r.id);
        if let Some(o) = old {
            // A force that is nearly beaten has lost its bases too.
            let whole = r.strength >= 12;
            add(
                "Bases, money and men of long standing",
                if whole { o.roots } else { o.roots / 2 },
            );
            // Good and bad seasons of a long war, different in every campaign.
            let key = format!("{}:season:{}:{}", self.seed, r.id, day.units() / 180);
            let season = ((crate::stable_hash(key.as_bytes()) >> 33) % 5) as i32 - 2;
            add("Fortunes of the campaign", season);
        }
        add("Weapons from abroad", (2 * rebels).min(4));
        add("Foreign help for the government", (-2 * friends).max(-4));
        add(
            "Amnesty for those who come home",
            -i32::from(r.amnesty.is_some_and(|d| d > day)),
        );
        add("Talks under way", if r.talks.is_some() { -1 } else { 0 });
        if r.stage >= RebelStage::Rebellion {
            let years = (day.units() - r.stage_since.units()) / 365;
            // A people behind its fighters, or long experience, keeps finding new ones.
            let most = if r.movement.is_some() || old.is_some() {
                2
            } else {
                4
            };
            add("Both sides are tired", -(years.min(most) as i32));
        }
        out
    }
    /// Provinces that would join next, angriest first.
    pub(super) fn next_to_join(&self, r: &RebelRising) -> Option<String> {
        let seat = seat_province(&CountryId(r.country.clone()));
        let all = self
            .st()
            .provinces_of(&r.country)
            .filter(|(id, _)| province_profile(id).is_some())
            .count();
        // Rebels never hold more than half the country without taking it.
        if r.held.len() * 2 >= all {
            return None;
        }
        let beyond = self.provinces_beyond_control(&CountryId(r.country.clone()));
        r.held
            .iter()
            .filter(|(_, v)| **v >= if r.movement.is_some() { 60 } else { 100 })
            .flat_map(|(id, _)| province_neighbours(id))
            .filter(|id| {
                !r.held.contains_key(**id)
                    && Some(**id) != seat
                    && !beyond.contains(**id)
                    && self.st().province_holder(id) == Some(r.country.as_str())
                    && !self.st().theatre.ground.contains_key(**id)
                    && self.rb().rising_in(id).is_none()
                    && (r.movement.is_none() || self.movement_joins(r, id))
                    && (r.movement.is_some()
                        || r.cause == RebelCause::Power
                        || self.rebel_cause_of(id) == r.cause)
            })
            .map(|id| (self.province_anger(id), std::cmp::Reverse(*id)))
            .filter(|(anger, _)| {
                r.movement.is_some() || *anger >= if r.cause == RebelCause::Power { 25 } else { 35 }
            })
            .max()
            .map(|(_, id)| id.0.to_string())
    }
    pub(super) fn step_rising(&mut self, content: &Content, id: u64) {
        let Some(r) = self.rb().rising(id).cloned() else {
            return;
        };
        let minor = self.rebel_power(&r).is_none();
        // A state that has lost its independence has other worries.
        if minor && self.holder_of(&r.country).is_some()
            || !minor && self.st().province_holder(&r.home) != Some(r.country.as_str())
            || r.movement.is_some() && self.rising_movement(&r).is_none()
        {
            self.close_rising(content, id, RebelEnding::Faded);
            return;
        }
        if self.st().theatre.ground.contains_key(&r.home) {
            return;
        }
        let since = self.day.units() - r.stage_since.units();
        if !r.armed() {
            let next = if minor {
                self.minor_step(&r, since)
            } else {
                let anger = self.province_anger(&r.home);
                if self.anger_gone(&r) || self.movement_calm(&r) {
                    self.close_rising(content, id, RebelEnding::Faded);
                    return;
                }
                match r.stage {
                    RebelStage::Discontent if anger >= ANGER_MARCH && since >= 180 => {
                        Some(RebelStage::Protest)
                    }
                    RebelStage::Protest
                        if anger >= ANGER_ARMS
                            && since >= 360
                            && self.roll(&format!("arms:{id}"), 100) < anger - ANGER_ARMS + 8 =>
                    {
                        Some(RebelStage::Bands)
                    }
                    _ => None,
                }
            };
            match next {
                Some(RebelStage::Discontent) => {
                    self.close_rising(content, id, RebelEnding::Faded);
                }
                Some(stage) => self.enter_stage(content, id, stage),
                None => self.finish_talks(content, id),
            }
            return;
        }
        if r.movement.is_some() {
            self.month_of_war(id, &r);
        } else {
            self.month_of_rising(id, &r);
        }
        self.wear(&r);
        self.watch_backers(content, id);
        if self.end_if_decided(content, id) {
            return;
        }
        let r = self.rb().rising(id).expect("uprising").clone();
        let next = match r.stage {
            RebelStage::Bands if r.strength >= REBELS_HOLD + 5 => Some(RebelStage::Rebellion),
            RebelStage::Rebellion
                if r.strength >= REBELS_DIVIDE
                    && (r.cause == RebelCause::Power
                        || r.held.values().filter(|v| **v >= 50).count() >= 3) =>
            {
                Some(RebelStage::CivilWar)
            }
            RebelStage::Rebellion if r.strength < REBELS_HOLD - 12 => Some(RebelStage::Bands),
            _ => None,
        };
        if let Some(stage) = next {
            self.enter_stage(content, id, stage);
        }
    }
    /// One month of an uprising against a government.
    fn month_of_rising(&mut self, id: u64, r: &RebelRising) {
        let luck = self.roll(&format!("rebels:{id}"), 3) - 1;
        let change =
            (self.rebel_balance(r).iter().map(|(_, v)| v).sum::<i32>() + luck).clamp(-6, 6);
        let strength = (r.strength + change).clamp(0, 100);
        let joins = (strength >= REBELS_DIVIDE - 10)
            .then(|| self.next_to_join(r))
            .flatten();
        let rising = self.rising_mut(id).expect("uprising");
        rising.strength = strength;
        rising.trend = strength - r.strength;
        if strength >= REBELS_HOLD {
            let home = rising.home.clone();
            rising.held.entry(home).or_insert(0);
        }
        let pace = (strength - REBELS_HOLD + 5).clamp(-15, 12);
        for v in rising.held.values_mut() {
            *v = (*v + pace).clamp(0, 100);
        }
        rising.held.retain(|_, v| *v > 0);
        if let Some(p) = joins {
            rising.held.insert(p, 10);
        }
    }
    /// The next step of an unarmed quarrel in a smaller state: on, back or nothing yet.
    fn minor_step(&self, r: &RebelRising, since: u32) -> Option<RebelStage> {
        if since < 240 {
            return None;
        }
        let m = self.st().minors.get(&r.country)?;
        if m.stability >= 50 {
            return Some(RebelStage::Discontent);
        }
        let worse = (50 - m.stability) / 4 + 5 * r.backers_of(RebelSide::Rebels).count() as i32
            - 4 * r.backers_of(RebelSide::Government).count() as i32
            - if m.sphere.is_some() { 3 } else { 0 };
        let draw = self.roll(&format!("minor:{}", r.id), 100);
        if draw < worse.max(1) {
            Some(if r.stage == RebelStage::Discontent {
                RebelStage::Protest
            } else {
                RebelStage::CivilWar
            })
        } else if draw >= 92 {
            Some(RebelStage::Discontent)
        } else {
            None
        }
    }
    /// What a month of fighting costs.
    fn wear(&mut self, r: &RebelRising) {
        let Some(id) = self.rebel_power(r) else {
            let odd = (self.day.units() / 30).is_multiple_of(2);
            if let Some(m) = self.st_mut().minors.get_mut(&r.country) {
                m.stability = (m.stability - i32::from(odd)).max(5.min(m.stability));
            }
            return;
        };
        if r.stance == RebelStance::Army
            && r.stage >= RebelStage::Rebellion
            && self.roll(&format!("wear:{}", r.id), 100) < if r.movement.is_some() { 5 } else { 25 }
        {
            let n = self.nation_mut(&id);
            n.army = (n.army - 1).max(5);
        }
        let damage = i32::from(r.strength >= REBELS_HOLD);
        // What a long war costs is spread over its years.
        let seldom = if r.movement.is_some() { 24 } else { 6 };
        for p in r.held.keys() {
            if self.roll(&format!("ruin:{p}"), seldom) == 0
                && let Some(p) = self.st_mut().provinces.provinces.get_mut(p)
            {
                p.infrastructure = (p.infrastructure - damage).max(5.min(p.infrastructure));
            }
        }
    }
    fn enter_stage(&mut self, content: &Content, id: u64, stage: RebelStage) {
        let day = self.day;
        let r = self.rising_mut(id).expect("uprising");
        let worse = stage > r.stage;
        r.stage = stage;
        r.stage_since = day;
        if stage == RebelStage::Bands && worse {
            r.strength = r.strength.max(20);
        }
        if stage == RebelStage::CivilWar && r.strength < 40 {
            r.strength = 40;
            let home = r.home.clone();
            r.held.insert(home, 40);
        }
        let r = r.clone();
        let place = self.province_name(content, &r.home);
        let country = target_name(content, &r.country);
        let power = self.rebel_power(&r);
        let text = match (stage, worse) {
            (RebelStage::Protest, _) if power.is_none() => {
                format!("Shots at a demonstration in {country}. Families stock up on flour.")
            }
            (RebelStage::Protest, _) => format!(
                "Marches in {place} grow every week. If nothing changes, some will take up arms."
            ),
            (RebelStage::Bands, true) => format!(
                "Armed bands attack police posts in {place}. The hills are no longer safe at night."
            ),
            (RebelStage::Bands, false) => {
                format!("The rebels in {place} are driven back into the hills.")
            }
            (RebelStage::Rebellion, _) => {
                format!("Rebellion in {place}: town halls fly another flag.")
            }
            (RebelStage::CivilWar, _) => {
                format!("Civil war in {country}. Two sides now claim to govern it.")
            }
            (RebelStage::Discontent, _) => return,
        };
        if stage == RebelStage::CivilWar {
            self.shift_tension(2);
        }
        match power {
            Some(p) if stage >= RebelStage::Rebellion => self.world_news(&[&p], &text),
            Some(p) => {
                let own = p == self.player;
                self.event(&p, own, text);
            }
            None => self.minor_news(&r.country, &text),
        }
    }
    /// Industry that stands still in land the rebels hold, in percent of each good.
    pub(in crate::strategy) fn rebel_idle(&self, id: &CountryId) -> [i64; GOODS] {
        let mut lost = [0_i64; GOODS];
        let state = self.st();
        let held = state.rebels.against(&id.0).flat_map(|r| {
            let war = self.opening_war(r);
            // The opening figures already leave out what a war of the first day has stopped.
            r.held.iter().map(move |(place, share)| {
                let before = war.and_then(|w| w.held.get(place)).copied().unwrap_or(0);
                (place, (share - before).max(0))
            })
        });
        for (place, share) in held {
            if let Some(p) = state.province(place).filter(|p| p.holder == id.0) {
                for (sum, v) in lost.iter_mut().zip(p.levels) {
                    *sum += i64::from(v * share);
                }
            }
        }
        if let Some(n) = state.industry.nations.get(id) {
            for (sum, all) in lost.iter_mut().zip(n.levels) {
                *sum = *sum * 60 / 100 / i64::from(all.max(1));
            }
        }
        lost
    }
}
