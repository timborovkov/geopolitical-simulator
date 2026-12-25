//! Anger in the provinces: where it settles, why, and when it finds a name.
use super::*;

/// Anger at which a province first makes itself heard.
pub const ANGER_HEARD: i32 = 36;
/// Anger at which people march.
pub const ANGER_MARCH: i32 = 46;
/// Anger at which some may take up arms.
pub const ANGER_ARMS: i32 = 52;
/// Anger below which nobody marches any more.
const ANGER_GONE: i32 = 25;
/// Days a country stays quiet after an uprising has ended.
pub(super) const QUIET_AFTER_RISING: u32 = 3650;
/// Days in which the way a government came to power is still disputed.
const DISPUTED_DAYS: u32 = 1095;

impl World {
    /// Where lasting anger in a province of a power settles, by cause.
    pub fn province_anger_parts(&self, id: &str) -> Vec<(String, i32)> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        let (Some(p), Some(profile)) = (state.province(id), province_profile(id)) else {
            return vec![];
        };
        let holder = CountryId(p.holder.clone());
        let (Some(c), Some(polity)) = (self.countries.get(&holder), self.politics_of(&holder))
        else {
            return vec![];
        };
        let mut out: Vec<(String, i32)> = vec![];
        let mut add = |label: String, v: i32| {
            if v != 0 {
                out.push((label, v));
            }
        };
        add(format!("Mood {}", p.mood), ((40 - p.mood) * 3 / 2).max(0));
        add(
            "Old quarrel with the capital".into(),
            profile.restive * 3 / 2,
        );
        add(
            "No vote that could change anything".into(),
            if polity.regime.competitive() { 0 } else { 5 },
        );
        let foreign = holder != profile.country;
        add("Under a new flag".into(), if foreign { 15 } else { 0 });
        add("Forced labour".into(), self.bondage_weight(&holder.0) * 3);
        add(
            "Weak government".into(),
            ((50 - polity.legitimacy) * 2 / 3).clamp(0, 20),
        );
        add(
            "Unrest in the whole country".into(),
            ((polity.unrest - 40) / 2).clamp(0, 20),
        );
        let clout = polity.clout();
        if let Some(g) = polity
            .groups
            .iter()
            .filter(|g| clout[g.kind as usize] >= 12 && g.mood < 32)
            .min_by_key(|g| (g.mood, g.kind))
        {
            add(
                format!("{} have turned away", self.group_name(&holder, g.kind)),
                ((32 - g.mood) / 2).min(10),
            );
        }
        let changed = polity.office_since.units() + DISPUTED_DAYS > self.day.units();
        let forced = polity.rest_until > self.day;
        add(
            "Disputed takeover of power".into(),
            if changed && forced && polity.legitimacy < 50 {
                12
            } else {
                0
            },
        );
        add(
            "Tired of the war".into(),
            (state.nations[&holder].exhaustion / 6).min(10),
        );
        add(
            "A government people trust".into(),
            -((c.approval - 55).max(0) / 2 + (polity.legitimacy - 60).max(0) / 3),
        );
        if let Some((group, v)) = self.movement_anger(id) {
            add(format!("Movement of the {group} has no lawful way"), v);
        }
        let s = &state.rebels;
        if s.home_rule.contains_key(id) {
            add("Home rule".into(), -30);
        }
        for r in s.risings.iter().filter(|r| r.covers(id)) {
            add(
                "Reforms under way".into(),
                if r.reform.is_some_and(|d| d > self.day) {
                    -16
                } else {
                    0
                },
            );
            add(
                "Amnesty".into(),
                if r.amnesty.is_some_and(|d| d > self.day) {
                    -8
                } else {
                    0
                },
            );
            match r.stance {
                RebelStance::Local => {}
                // Fear keeps people at home for a while; it does not make friends.
                RebelStance::Police => add(
                    "Police on every corner".into(),
                    if r.armed() { 2 } else { -6 },
                ),
                RebelStance::Army => add("Soldiers in the villages".into(), 7),
            }
            let agents = r.backers_of(RebelSide::Rebels).count() as i32;
            add("Agitation from abroad".into(), (5 * agents).min(10));
        }
        out
    }
    pub(super) fn anger_target(&self, id: &str) -> i32 {
        self.province_anger_parts(id)
            .iter()
            .map(|(_, v)| v)
            .sum::<i32>()
            .clamp(0, 100)
    }
    /// Lasting anger in a province, 0 through 100.
    pub fn province_anger(&self, id: &str) -> i32 {
        self.strategy
            .as_ref()
            .and_then(|s| s.rebels.anger.get(id).copied())
            .unwrap_or(0)
    }
    pub(super) fn settle_anger(&mut self) {
        let ids: Vec<String> = self
            .st()
            .provinces
            .provinces
            .iter()
            .filter(|(id, p)| {
                self.st().nations.contains_key(&CountryId(p.holder.clone()))
                    && province_profile(id).is_some()
                    && !self.st().theatre.ground.contains_key(*id)
            })
            .map(|(id, _)| id.clone())
            .collect();
        for id in ids {
            let target = self.anger_target(&id);
            let now = self.province_anger(&id);
            // It takes years to build and is slow to forget.
            let next = now + (target - now).clamp(-1, if target - now > 25 { 2 } else { 1 });
            let anger = &mut self.rb_mut().anger;
            if next == 0 {
                anger.remove(&id);
            } else {
                anger.insert(id, next);
            }
        }
    }
    pub(in crate::strategy) fn calm_anger(&mut self, id: &str, to: i32) {
        if let Some(v) = self.rb_mut().anger.get_mut(id) {
            *v = (*v).min(to);
        }
    }
    /// What an uprising that begins here would want.
    pub(super) fn rebel_cause_of(&self, id: &str) -> RebelCause {
        let (Some(p), Some(profile)) = (self.st().province(id), province_profile(id)) else {
            return RebelCause::Power;
        };
        if p.holder != profile.country.0 {
            RebelCause::OldFlag
        } else if profile.restive >= 8 && !self.movements_known() {
            RebelCause::OwnCountry
        } else {
            RebelCause::Power
        }
    }
    /// Give lasting anger a name, one uprising of each kind in a country at a time.
    pub(super) fn begin_risings(&mut self, content: &Content, ids: &[CountryId]) {
        let day = self.day;
        for id in ids {
            // Nobody rises against an administration that is not there.
            let beyond = self.provinces_beyond_control(id);
            self.movement_risings(content, id, &beyond);
            if self.rb().rest.get(&id.0).is_some_and(|d| *d > day) {
                continue;
            }
            for cause in RebelCause::ALL {
                if self.rb().against(&id.0).any(|r| r.cause == *cause) {
                    continue;
                }
                let mut angry: Vec<(i32, String)> = self
                    .st()
                    .provinces_of(&id.0)
                    .filter(|(p, _)| province_profile(p).is_some() && !beyond.contains(*p))
                    .filter(|(p, _)| self.province_anger(p) >= ANGER_HEARD)
                    .filter(|(p, _)| self.rebel_cause_of(p) == *cause)
                    .filter(|(p, _)| self.rb().rising_in(p).is_none())
                    .map(|(p, _)| (-self.province_anger(p), p.to_string()))
                    .collect();
                angry.sort();
                // Where most people want to leave the country, they do not lead a rising to
                // replace its government.
                if *cause == RebelCause::Power {
                    let Some(at) = (angry.iter()).position(|(_, p)| !self.wants_to_leave(id, p))
                    else {
                        continue;
                    };
                    angry.swap(0, at);
                }
                // One unhappy province does not overthrow a government.
                let need = if *cause == RebelCause::Power { 3 } else { 1 };
                if angry.len() < need {
                    continue;
                }
                let home = angry.swap_remove(0).1;
                self.open_rising(id.0.clone(), home.clone(), *cause, RebelStage::Discontent);
                let place = self.province_name(content, &home);
                self.event(
                    id,
                    id == &self.player.clone(),
                    match cause {
                        RebelCause::OwnCountry => {
                            format!("Discontent in {place}. More and more people talk of a country of their own.")
                        }
                        RebelCause::OldFlag => {
                            format!("Discontent in {place}. Old flags hang from the windows at night.")
                        }
                        RebelCause::Power => {
                            format!("Discontent in {place} and beyond. People say this government has to go.")
                        }
                    },
                );
            }
        }
    }
    pub(super) fn open_rising(
        &mut self,
        country: String,
        home: String,
        cause: RebelCause,
        stage: RebelStage,
    ) -> u64 {
        let day = self.day;
        let id = self.st_mut().allocate();
        self.rb_mut().risings.push(RebelRising {
            id,
            country,
            home,
            cause,
            movement: None,
            stage,
            began: day,
            stage_since: day,
            strength: 0,
            trend: 0,
            held: BTreeMap::new(),
            backers: BTreeMap::new(),
            stance: RebelStance::Local,
            talks: None,
            next_talks: None,
            reform: None,
            amnesty: None,
        });
        id
    }
    /// Now and then a fragile smaller state begins to come apart.
    pub(super) fn minor_risings(&mut self, content: &Content) {
        if self.roll("rebels:minor", 1000) >= 32 {
            return;
        }
        let day = self.day;
        let weak: Vec<(i32, String)> = self
            .st()
            .minors
            .iter()
            .filter(|(code, m)| {
                m.stability < 48
                    && !self.is_dual(code)
                    && self.holder_of(code).is_none()
                    && self.rb().against(code).next().is_none()
                    && self.rb().rest.get(*code).is_none_or(|d| *d <= day)
            })
            .map(|(code, m)| (50 - m.stability, code.clone()))
            .collect();
        let mut draw = self.roll("rebels:where", weak.iter().map(|w| w.0).sum());
        let Some((_, code)) = weak.into_iter().find(|(w, _)| {
            draw -= w;
            draw < 0
        }) else {
            return;
        };
        self.open_rising(
            code.clone(),
            code.clone(),
            RebelCause::Power,
            RebelStage::Discontent,
        );
        let text = format!(
            "The government of {} is losing its grip. Some of its opponents are looking for weapons.",
            super::super::views::target_name(content, &code)
        );
        self.minor_news(&code, &text);
    }
    /// News about a smaller state, for those with a stake in it and for the player.
    pub(super) fn minor_news(&mut self, code: &str, text: &str) {
        let concerned: Vec<CountryId> = self.st().minors.get(code).map_or(vec![], |m| {
            m.influence
                .iter()
                .filter(|(_, v)| **v >= 25)
                .map(|(id, _)| id.clone())
                .collect()
        });
        let refs: Vec<&CountryId> = concerned.iter().collect();
        self.world_news(&refs, text);
    }
    /// Whether an uprising that has not taken up arms is over.
    pub(super) fn anger_gone(&self, r: &RebelRising) -> bool {
        self.province_anger(&r.home) < ANGER_GONE
    }
}
impl RebelRising {
    /// Whether what is done about this uprising is felt in a province.
    pub fn covers(&self, province: &str) -> bool {
        self.home == province || self.held.contains_key(province)
    }
}
