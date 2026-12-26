//! Named cities: up to three real places in every province, how many people live there,
//! and what stands there.
//!
//! Names, places and opening sizes come from data. Everything else is worked out from
//! the province: how many people it has, how many of them live in towns, its industry,
//! and what war has done to it. The save only keeps what cannot be worked out again
//! ([`CityChange`]). Speeds, limits and shares are AUTHORED GAME VALUES.
//!
//! Cities follow the people who live in towns, read in one place only:
//! [`World::town_figures`]. It answers from the communities of the province, and from an
//! estimate in campaigns that do not follow their people.
use super::*;

mod names;
mod table;
mod views;
pub use names::*;
pub use table::*;
pub use views::*;

simple_enum!(
    /// Size on the map and in the news.
    CityRank {
        Village => "Village",
        Town => "Town",
        City => "City",
        Metropolis => "Metropolis",
    }
);
impl CityRank {
    /// People a place needs to rise to this rank. It keeps the rank until it has lost a tenth.
    pub fn people(self) -> i64 {
        match self {
            Self::Village => 0,
            Self::Town => 10_000,
            Self::City => 100_000,
            Self::Metropolis => 1_000_000,
        }
    }
    fn of(people: i64) -> Self {
        let all = Self::ALL.iter().rev();
        let mut fits = all.filter(|r| people >= r.people());
        fits.next().copied().unwrap_or(Self::Village)
    }
    fn after(self, people: i64) -> Self {
        let plain = Self::of(people);
        if plain < self && people * 10 >= self.people() * 9 {
            self
        } else {
            plain
        }
    }
}
/// What has happened to a city that its province does not already tell.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CityChange {
    /// A name given by a government.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// People drawn in or driven away, in thousandths of its size.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub pull: i32,
    /// Buildings in ruins, 0 through 100.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub ruin: i32,
    /// Set while the rank differs from the one it began with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rank: Option<CityRank>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct CityState {
    /// By province, then by kind. Only cities that differ from the table.
    pub changed: BTreeMap<String, BTreeMap<CityKind, CityChange>>,
    /// Town people counted when a province was first measured, where that differs from
    /// the estimate. Growth is told against it, so a new source moves no city by itself.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub counted: BTreeMap<String, i64>,
}
/// How many people of a province live in towns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TownFigures {
    /// Thousandths of the province's people.
    pub share: i32,
    pub people: i64,
}
impl CityState {
    pub fn is_empty(&self) -> bool {
        self.changed.is_empty() && self.counted.is_empty()
    }
    pub fn change(&self, province: &str, kind: CityKind) -> Option<&CityChange> {
        self.changed.get(province)?.get(&kind)
    }
    /// Buildings that a disaster brought down at once. They are cleared month by month.
    pub(super) fn ruin_by(&mut self, province: &str, by: i32) {
        let Some(group) = city_group(province) else {
            return;
        };
        for city in &group.hubs {
            let share = match city.kind {
                CityKind::Main => 100,
                CityKind::Port => 85,
                CityKind::Works => 60,
                CityKind::Town => 40,
            };
            let mut change = self
                .change(province, city.kind)
                .cloned()
                .unwrap_or_default();
            change.ruin = (change.ruin + by * share / 100).clamp(0, 100);
            self.keep(province, city.kind, change);
        }
    }
    fn keep(&mut self, province: &str, kind: CityKind, change: CityChange) {
        if change != CityChange::default() {
            let row = self.changed.entry(province.into()).or_default();
            row.insert(kind, change);
        } else if let Some(row) = self.changed.get_mut(province) {
            row.remove(&kind);
            if row.is_empty() {
                self.changed.remove(province);
            }
        }
    }
}

/// Least and most a city can stray from what its province would give it.
const PULL: std::ops::RangeInclusive<i32> = -700..=1500;
/// Ruin that fighting alone can cause.
const SHELLED: i32 = 45;
const RAIDED: i32 = 20;

/// Opening share of people who live in towns, in thousandths: an estimate from roads and
/// power, and never less than the named cities already hold.
fn opening_urban(group: &CityGroup, infrastructure: i32) -> i64 {
    let named: i64 = group.hubs.iter().map(|h| i64::from(h.people)).sum();
    let least = named * 1000 / i64::from(group.people.max(1)) + 60;
    (160 + i64::from(infrastructure) * 8).max(least).min(970)
}
impl World {
    fn city_days(&self, content: &Content) -> i64 {
        let start = content.start_day().map_or(0, CampaignDay::units);
        i64::from(self.day.units().saturating_sub(start))
    }
    /// The only place where cities ask how many people live in towns.
    pub fn town_figures(&self, content: &Content, province: &str) -> TownFigures {
        let real = self
            .strategy
            .as_ref()
            .and_then(|s| s.province_people(province));
        // Campaigns that do not follow their people keep the estimate.
        real.map_or_else(
            || self.estimated_towns(content, province),
            |p| TownFigures {
                share: p.towns,
                people: p.town_people(),
            },
        )
    }
    /// The province's share of its country's people, and a share in towns that creeps up
    /// as farms need fewer hands, faster where most people still live in villages.
    fn estimated_towns(&self, content: &Content, province: &str) -> TownFigures {
        let Some(group) = city_group(province) else {
            return TownFigures::default();
        };
        let days = self.city_days(content);
        let all = province_profile(province)
            .and_then(|p| {
                let country = self.countries.get(&p.country)?;
                Some(country.population.0 as i64 / 1000 * i64::from(p.people))
            })
            .unwrap_or_else(|| group.grown(days));
        let opening = opening_urban(group, self.opening_roads(content, province));
        let share = opening + (970 - opening).pow(2) / 970 * days.min(60 * 365) / (80 * 365);
        TownFigures {
            share: share as i32,
            people: all * share / 1000,
        }
    }
    /// Town people on the first day, by the estimate.
    fn opening_towns(&self, content: &Content, group: &CityGroup) -> i64 {
        let share = opening_urban(group, self.opening_roads(content, &group.province));
        (i64::from(group.people) * share).max(1)
    }
    fn opening_roads(&self, content: &Content, province: &str) -> i32 {
        province_profile(province).map_or_else(
            || {
                let rules = content.strategy.as_ref();
                rules.and_then(|r| r.minor(province)).map_or(40, |m| {
                    super::provinces::minor_infrastructure(&m.region, m.stability)
                })
            },
            |p| p.infrastructure,
        )
    }
    /// People living in a named city today.
    pub fn city_people(&self, content: &Content, province: &str, kind: CityKind) -> i64 {
        let (Some(group), Some(city)) = (city_group(province), city_profile(province, kind)) else {
            return 0;
        };
        let pull = self
            .strategy
            .as_ref()
            .and_then(|s| s.cities.change(province, kind))
            .map_or(0, |c| c.pull);
        let counted = self
            .strategy
            .as_ref()
            .and_then(|s| s.cities.counted.get(province));
        let (now, base) = match counted {
            Some(base) => (self.town_figures(content, province).people, *base),
            None => (
                self.estimated_towns(content, province).people,
                self.opening_towns(content, group),
            ),
        };
        let size = i128::from(city.people) * 1000 * i128::from(1000 + pull) / 1000;
        let grown = size * i128::from(now) / i128::from(base.max(1));
        // Nobody can live in a city who does not live in a town.
        let most = i128::from(self.town_figures(content, province).people);
        grown.min(most).max(1) as i64
    }
    /// Remembers the first count of a source that does not agree with the estimate.
    fn count_towns(&mut self, content: &Content, group: &CityGroup) {
        let province = group.province.as_str();
        if self.st().cities.counted.contains_key(province) {
            return;
        }
        let real = self.town_figures(content, province).people;
        let guess = self.estimated_towns(content, province).people;
        if real != guess && real > 0 && guess > 0 {
            // What this source would have said on the first day.
            let opening = i128::from(self.opening_towns(content, group));
            let base = (i128::from(real) * opening / i128::from(guess)).max(1) as i64;
            let counted = &mut self.st_mut().cities.counted;
            counted.insert(group.province.clone(), base);
        }
    }
    /// Reasons people move to a city or leave it, in thousandths of its size.
    pub fn city_pull(&self, province: &str, kind: CityKind) -> Vec<(String, i32)> {
        let (state, Some(group)) = (self.st(), city_group(province)) else {
            return vec![];
        };
        let Some(p) = state.province(province) else {
            return vec![];
        };
        let mut out = vec![];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                out.push((label.to_string(), v));
            }
        };
        let jobs = (p.industry() - p.founded) * 12;
        let near = match kind {
            CityKind::Works => 150,
            CityKind::Main => 100,
            CityKind::Port | CityKind::Town => 70,
        };
        // One new plant means more to a small province.
        let size = (3000 / i64::from(group.people.max(1)).isqrt().max(1)).clamp(30, 200) as i32;
        add(
            if jobs < 0 {
                "Closed plants"
            } else {
                "New industry"
            },
            (jobs * near / 100 * size / 100).clamp(-300, 700),
        );
        let [rail, port, grid] = p.stages;
        add("Roads and railways", rail * 15);
        add("Port", port * if kind == CityKind::Port { 60 } else { 10 });
        add("Power grid", grid * 10);
        add("Unrest", (p.mood - 40).min(0) * 3);
        let ruin = state.cities.change(province, kind).map_or(0, |c| c.ruin);
        add("Ruined homes", -ruin * 6);
        if self.city_front(province) {
            add("Fighting nearby", -80);
        }
        if state.theatre.ground.contains_key(province) {
            add("Occupation", -100);
        }
        out
    }
    /// Armies are fighting over this province now.
    fn city_front(&self, province: &str) -> bool {
        let t = &self.st().theatre;
        let aimed = |x: &Option<String>| x.as_deref() == Some(province);
        t.axes.values().any(|a| {
            (aimed(&a.target[0]) && a.ground[0] > 0) || (aimed(&a.target[1]) && a.ground[1] > 0)
        }) || t.campaigns.iter().any(|c| c.target == province)
    }
    /// Damage that keeps coming back while its cause lasts: the level it moves to.
    fn city_wounds(&self, province: &str, kind: CityKind) -> i32 {
        let state = self.st();
        let holder = state.province_holder(province).unwrap_or(province);
        let share = match kind {
            CityKind::Main => 100,
            CityKind::Port => 85,
            CityKind::Works => 80,
            CityKind::Town => 65,
        };
        let struck = state.nuclear.scars.get(holder).map_or(0, |s| s.ruin) * share / 100;
        let armed = state
            .rebels
            .rising_in(province)
            .is_some_and(RebelRising::armed);
        let shelled = if self.city_front(province) {
            SHELLED * share / 100
        } else if armed {
            RAIDED * share / 100
        } else {
            0
        };
        struck.max(shelled).min(100)
    }
    pub fn city_ruin(&self, province: &str, kind: CityKind) -> i32 {
        let state = self.strategy.as_ref();
        let change = state.and_then(|s| s.cities.change(province, kind));
        change.map_or(0, |c| c.ruin)
    }
    pub fn city_rank(&self, province: &str, kind: CityKind) -> CityRank {
        let state = self.strategy.as_ref();
        let kept = state.and_then(|s| s.cities.change(province, kind)?.rank);
        let opened = city_profile(province, kind).map_or(0, |c| i64::from(c.people) * 1000);
        kept.unwrap_or_else(|| CityRank::of(opened))
    }
    pub(super) fn cities_monthly(&mut self, content: &Content) {
        for group in city_groups() {
            let province = group.province.as_str();
            let Some(holder) = self.st().province_holder(province).map(str::to_owned) else {
                continue;
            };
            self.count_towns(content, group);
            let quick = self
                .st()
                .province(province)
                .is_some_and(|p| p.infrastructure >= 60);
            for city in &group.hubs {
                let kind = city.kind;
                let old = self.st().cities.change(province, kind);
                let mut new = old.cloned().unwrap_or_default();
                let wounds = self.city_wounds(province, kind);
                new.ruin = if wounds > new.ruin {
                    // Bombs work at once, shells over months.
                    let step = ((wounds - new.ruin) / 3).max(2);
                    (new.ruin + step).min(wounds)
                } else {
                    (new.ruin - if quick { 2 } else { 1 }).max(wounds)
                };
                let aim: i32 = self.city_pull(province, kind).iter().map(|(_, v)| v).sum();
                let gap = aim.clamp(*PULL.start(), *PULL.end()) - new.pull;
                // People leave faster than they come.
                let pace = if gap < 0 { 12 } else { 36 };
                new.pull += gap / pace + (gap % pace).signum();
                let before = self.city_rank(province, kind);
                self.st_mut().cities.keep(province, kind, new.clone());
                let people = self.city_people(content, province, kind);
                let rank = before.after(people);
                if rank == before {
                    continue;
                }
                let opened = CityRank::of(i64::from(city.people) * 1000);
                new.rank = (rank != opened).then_some(rank);
                self.st_mut().cities.keep(province, kind, new);
                self.city_news(&holder, province, kind, before, rank);
            }
        }
    }
    /// One line when a place in the player's country passes a mark.
    fn city_news(
        &mut self,
        holder: &str,
        province: &str,
        kind: CityKind,
        from: CityRank,
        to: CityRank,
    ) {
        if holder != self.player.0 || from.max(to) < CityRank::City {
            return;
        }
        let name = self.city_name(province, kind).to_owned();
        let text = match (to > from, from.max(to)) {
            (true, CityRank::Metropolis) => format!("{name} has reached one million inhabitants."),
            (true, _) => format!("{name} has reached 100,000 inhabitants."),
            (false, CityRank::Metropolis) => {
                format!("{name} has fallen well below one million inhabitants.")
            }
            (false, _) => format!("{name} has fallen well below 100,000 inhabitants."),
        };
        let player = self.player.clone();
        self.event(&player, false, text);
    }
    pub(super) fn cities_validate(&self) -> Result<(), String> {
        for (province, people) in &self.st().cities.counted {
            if city_group(province).is_none() || *people <= 0 {
                return Err(format!("Invalid count of towns: {province}"));
            }
        }
        for (province, row) in &self.st().cities.changed {
            for (kind, c) in row {
                if city_profile(province, *kind).is_none()
                    || !PULL.contains(&c.pull)
                    || !(0..=100).contains(&c.ruin)
                    || c.name
                        .as_ref()
                        .is_some_and(|n| checked_name(n) != Ok(n.clone()))
                    || c == &CityChange::default()
                {
                    return Err(format!("Invalid city: {province}/{}", kind.key()));
                }
            }
        }
        Ok(())
    }
}
