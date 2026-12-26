//! The economy inside a campaign: it opens with the campaign, takes a step every week and
//! follows borders and people.
use super::*;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

/// The economy of the world, shared between copies of the campaign like its people are.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SharedEconomy(Arc<EcoState>);
impl std::ops::Deref for SharedEconomy {
    type Target = EcoState;
    fn deref(&self) -> &EcoState {
        &self.0
    }
}
impl std::ops::DerefMut for SharedEconomy {
    fn deref_mut(&mut self) -> &mut EcoState {
        Arc::make_mut(&mut self.0)
    }
}
impl Serialize for SharedEconomy {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize(serializer)
    }
}
impl<'de> Deserialize<'de> for SharedEconomy {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        EcoState::deserialize(deserializer).map(|s| Self(Arc::new(s)))
    }
}
/// The economy of 1 January 2000 is the same in every campaign with the same provinces, so it is
/// solved once for each set of them.
fn opening(provinces: &BTreeMap<String, Province>) -> SharedEconomy {
    static OPENINGS: OnceLock<Mutex<BTreeMap<Vec<String>, SharedEconomy>>> = OnceLock::new();
    let known = OPENINGS.get_or_init(Mutex::default);
    let mut known = known.lock().unwrap_or_else(PoisonError::into_inner);
    known
        .entry(provinces.keys().cloned().collect())
        .or_insert_with(|| {
            let seeds = eco_seeds_where(|id| provinces.contains_key(id));
            let mut economy = EcoState::opening(&seeds);
            economy.look_ahead();
            SharedEconomy(Arc::new(economy))
        })
        .clone()
}
impl World {
    /// Campaigns whose people live in provinces have an economy of goods and buildings.
    pub(crate) fn open_economy(&mut self) {
        let state = self.strategy.as_ref();
        if state.is_some_and(|s| !s.population.is_empty() && s.economy.is_empty()) {
            let mut economy = opening(&self.st().provinces.provinces);
            self.open_books(&mut economy);
            // Who refuses to trade today is part of the trade of 1999.
            self.set_borders(&mut economy);
            self.show_groups(&mut economy);
            self.st_mut().economy = economy;
            self.st_mut().industry.accept();
        }
    }
    pub(super) fn economy_daily(&mut self, content: &Content) {
        self.open_economy();
        if self.st().economy.is_empty() || !self.day.units().is_multiple_of(7) {
            return;
        }
        let mut economy = std::mem::take(&mut self.st_mut().economy);
        self.follow_map(&mut economy);
        self.set_borders(&mut economy);
        self.follow_nature(content, &mut economy);
        self.follow_research(&mut economy);
        self.bring_books(&mut economy);
        let sites = self.ordered_sites(&economy);
        economy.run_week();
        self.tell_openings(sites, &economy);
        self.close_books(&mut economy);
        self.show_groups(&mut economy);
        self.st_mut().economy = economy;
    }
    /// Sites that the player ordered.
    fn ordered_sites(&self, economy: &EcoState) -> Vec<EcoProject> {
        let land = economy.lands.get(&self.player.0);
        let queue = land.into_iter().flat_map(|l| &l.queue);
        queue.filter(|q| q.ordered).cloned().collect()
    }
    /// What the player ordered and opened this week.
    fn tell_openings(&mut self, before: Vec<EcoProject>, economy: &EcoState) {
        let left = self.ordered_sites(economy);
        let me = self.player.clone();
        for q in before {
            if left.iter().any(|l| l.id == q.id) {
                continue;
            }
            let kind = &eco_table().kinds[usize::from(q.kind)].name;
            let place = province_profile(&q.place).map_or(q.place.clone(), |p| p.name.clone());
            let text = format!("Construction complete: {kind} in {place}.");
            self.event(&me, false, text);
        }
    }
    /// A saved economy has every dollar it began with or was issued, known countries and
    /// no negative staff.
    pub(super) fn economy_validate(&self) -> Result<(), String> {
        let e = &self.st().economy;
        if e.is_empty() {
            return Ok(());
        }
        if e.all_money() - e.all_issued() != e.own_money {
            return Err("Money appeared in the economy or vanished from it".into());
        }
        if e.places.windows(2).any(|p| p[0].id >= p[1].id)
            || e.places.iter().any(|p| !e.lands.contains_key(&p.land))
            || !e
                .books
                .keys()
                .map(String::as_str)
                .eq(self.countries.keys().map(|id| &*id.0))
        {
            return Err("The economy knows other places or countries than the campaign".into());
        }
        let absurd = |b: &EcoBuilding| b.staff < 0 || b.size < 0;
        if e.places.iter().flat_map(|p| &p.buildings).any(absurd) {
            return Err("A building of the economy has negative staff or size".into());
        }
        Ok(())
    }
    /// Provinces that changed hands, and once a month the number of people.
    fn follow_map(&self, economy: &mut EcoState) {
        let s = self.st();
        let moved: Vec<(String, String)> = economy
            .places
            .iter()
            .filter_map(|p| {
                let holder = s.province_holder(&p.id)?;
                (holder != p.land).then(|| (p.id.clone(), holder.to_string()))
            })
            .collect();
        for (place, holder) in moved {
            economy.hand_over(&place, &holder);
        }
        if !economy.week.is_multiple_of(ECO_MONTH) {
            return;
        }
        for (id, p) in &s.population.provinces {
            let schooling = p.mean(|c| c.schooling.into());
            economy.count_people(id, p.count(), p.labour(), schooling.into());
        }
        for land in economy.lands.keys().cloned().collect::<Vec<_>>() {
            economy.count_homes(&land);
        }
    }
}
