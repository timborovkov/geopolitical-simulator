//! The economy inside a campaign: it opens with the campaign, takes a step every week and
//! follows borders and people.
use super::*;
use std::sync::{Arc, OnceLock};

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
/// The economy of 1 January 2000 is the same in every campaign, so it is solved once.
fn opening() -> SharedEconomy {
    static OPENING: OnceLock<SharedEconomy> = OnceLock::new();
    OPENING
        .get_or_init(|| SharedEconomy(Arc::new(EcoState::opening(&eco_world_seeds()))))
        .clone()
}
impl World {
    /// Campaigns whose people live in provinces have an economy of goods and buildings.
    pub(crate) fn open_economy(&mut self) {
        let peopled = |s: &StrategyState| !s.population.is_empty() && s.economy.is_empty();
        if self.strategy.as_ref().is_some_and(peopled) {
            let mut economy = opening();
            self.open_books(&mut economy);
            self.st_mut().economy = economy;
        }
    }
    pub(super) fn economy_daily(&mut self) {
        self.open_economy();
        if self.st().economy.is_empty() || !self.day.units().is_multiple_of(7) {
            return;
        }
        let mut economy = std::mem::take(&mut self.st_mut().economy);
        self.follow_map(&mut economy);
        self.bring_books(&mut economy);
        economy.run_week();
        self.close_books(&mut economy);
        self.st_mut().economy = economy;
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
