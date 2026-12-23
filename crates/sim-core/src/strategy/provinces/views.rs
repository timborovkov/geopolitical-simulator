//! Read-only views of provinces for clients, orders and the AI.
use super::*;

/// Where an industry could go and what the place does for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvinceChoice {
    pub province: String,
    /// Points for and against, by reason.
    pub reasons: Vec<(String, i32)>,
    pub score: i32,
    pub room: i32,
}
impl ProvinceState {
    /// Industry levels a province can hold. A new road or power line makes room.
    pub fn capacity(&self, id: &str) -> i32 {
        let Some(p) = self
            .provinces
            .get(id)
            .filter(|_| province_profile(id).is_some())
        else {
            return 0;
        };
        let [rail, port, grid] = p.stages;
        p.founded + 3 + p.infrastructure / 12 + rail * 2 + port + grid * 3
    }
    /// Levels standing and under construction.
    pub fn planned(&self, id: &str) -> i32 {
        self.provinces.get(id).map_or(0, Province::industry)
            + self.sites.values().filter(|s| s.province == id).count() as i32
    }
    pub fn room(&self, id: &str) -> i32 {
        self.capacity(id) - self.planned(id)
    }
    /// Why an industry would do well or badly here, in points.
    pub fn site_reasons(&self, id: &str, good: Good) -> Vec<(String, i32)> {
        let (Some(p), Some(profile)) = (self.provinces.get(id), province_profile(id)) else {
            return vec![];
        };
        let mut out = vec![];
        let mut add = |label: String, v: i32| {
            if v != 0 {
                out.push((label, v));
            }
        };
        if profile.special(good) {
            add(format!("Known for {}", good.lower()), 8);
        } else if good.info().extracted {
            add(format!("Little {} here", good.lower()), -40);
        }
        add(
            format!("Infrastructure {}", p.infrastructure),
            (p.infrastructure - 50) / 4,
        );
        add(format!("Mood {}", p.mood), (p.mood - 40).min(0) / 4);
        add(
            "Idle workers".into(),
            (6 - self.planned(id)).clamp(0, 6) / 2,
        );
        let room = self.room(id);
        if room <= 0 {
            add("No room left".into(), -30 + 3 * room);
        } else if room <= 2 {
            add("Nearly full".into(), -4);
        }
        out
    }
    fn site_score(&self, id: &str, good: Good) -> i32 {
        self.site_reasons(id, good).iter().map(|(_, v)| v).sum()
    }
    fn sites_for(&self, holder: &CountryId, good: Good) -> Vec<(i32, &String)> {
        self.provinces
            .iter()
            .filter(|(key, p)| p.holder == holder.0 && province_profile(key).is_some())
            .map(|(key, _)| (self.site_score(key, good), key))
            .collect()
    }
    /// The site planners would pick. Never empty while the power holds a province.
    pub(super) fn best_site(&self, holder: &CountryId, good: Good) -> Option<String> {
        self.sites_for(holder, good)
            .into_iter()
            .min_by_key(|(score, key)| (-score, (*key).clone()))
            .map(|(_, key)| key.clone())
    }
    pub(super) fn worst_site(&self, holder: &CountryId, good: Good) -> Option<String> {
        self.sites_for(holder, good)
            .into_iter()
            .filter(|(_, key)| self.provinces[*key].levels[good.index()] > 0)
            .min_by_key(|(score, key)| (*score, (*key).clone()))
            .map(|(_, key)| key.clone())
    }
}
impl World {
    /// Name of a province, or of the smaller state that is one.
    pub fn province_name(&self, content: &Content, id: &str) -> String {
        province_profile(id).map_or_else(
            || crate::strategy::views::target_name(content, id),
            |p| p.name.clone(),
        )
    }
    /// Every site a power could use for an industry, best first.
    pub fn province_choices(&self, id: &CountryId, good: Good) -> Vec<ProvinceChoice> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        let s = &state.provinces;
        let mut out: Vec<ProvinceChoice> = s
            .sites_for(id, good)
            .into_iter()
            .map(|(score, key)| ProvinceChoice {
                province: key.clone(),
                reasons: s.site_reasons(key, good),
                score,
                room: s.room(key),
            })
            .collect();
        out.sort_by_key(|c| (-c.score, c.province.clone()));
        out
    }
    /// Where the mood of a province is heading, by cause.
    pub fn province_mood_parts(&self, id: &str, occupied: bool) -> Vec<(String, i32)> {
        let state = self.st();
        let (Some(p), Some(profile)) = (state.province(id), province_profile(id)) else {
            return vec![];
        };
        let holder = CountryId(p.holder.clone());
        let approval = self.countries.get(&holder).map_or(50, |c| c.approval);
        let mut out = vec![("Approval of the government".to_string(), approval)];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                out.push((label.into(), v));
            }
        };
        add("Old quarrel with the capital", -profile.restive);
        add("Roads, power and services", (p.infrastructure - 50) / 8);
        add(
            "Industrial jobs",
            ((p.industry() - p.founded) * 2).clamp(-8, 8),
        );
        add(
            "Under a new flag",
            if holder == profile.country { 0 } else { -10 },
        );
        add("Under enemy occupation", if occupied { -30 } else { 0 });
        out
    }
    /// Provinces of the powers held by an enemy, read off the fighting. Land fronts
    /// take the nearest provinces first; landings take the coast.
    pub fn occupied_provinces(&self) -> BTreeMap<String, CountryId> {
        let mut out = BTreeMap::new();
        let Some(state) = &self.strategy else {
            return out;
        };
        for front in &state.theatre.fronts {
            if front.kind == FrontKind::Proxy || front.progress.abs() < 15 {
                continue;
            }
            let landing = front.kind == FrontKind::Landing;
            if landing && front.progress < 0 {
                continue;
            }
            let (winner, loser) = if front.progress > 0 {
                (&front.sides[0], &front.sides[1])
            } else {
                (&front.sides[1], &front.sides[0])
            };
            let spots = |id: &CountryId| -> Vec<&'static ProvinceProfile> {
                state
                    .provinces_of(&id.0)
                    .filter_map(|(key, _)| province_profile(key))
                    .collect()
            };
            let near = spots(winner);
            let theirs = spots(loser);
            let total = theirs.len();
            let mut reach: Vec<(i64, &str)> = theirs
                .iter()
                .filter(|p| !landing || p.port)
                .map(|p| {
                    let gap = near
                        .iter()
                        .map(|q| distance(p.at, q.at))
                        .min()
                        .unwrap_or(i64::MAX);
                    (gap, p.id.as_str())
                })
                .collect();
            reach.sort();
            // A complete breakthrough holds six provinces in ten.
            let taken = (total as i32 * front.progress.abs() * 6 / 1000).max(1) as usize;
            for (_, id) in reach.into_iter().take(taken) {
                out.entry(id.to_string()).or_insert_with(|| winner.clone());
            }
        }
        out
    }
}
/// Rough squared distance between two places in tenths of a degree.
pub(super) fn distance(a: [i32; 2], b: [i32; 2]) -> i64 {
    let mut dx = i64::from((a[0] - b[0]).abs());
    if dx > 1800 {
        dx = 3600 - dx;
    }
    let dy = i64::from(a[1] - b[1]);
    // Degrees of longitude shrink towards the poles.
    let high = i64::from((a[1] + b[1]).abs() / 20).min(80);
    let dx = dx * (100 - high * high / 90) / 100;
    dx * dx + dy * dy
}
