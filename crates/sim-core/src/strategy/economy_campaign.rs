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
/// The economy of 1 January 2000 is the same in every campaign that opens with the same people in
/// the same provinces, so it is solved once for each of them.
fn opening(census: Census) -> SharedEconomy {
    static OPENINGS: OnceLock<Mutex<BTreeMap<Census, SharedEconomy>>> = OnceLock::new();
    let known = OPENINGS.get_or_init(Mutex::default);
    let mut known = known.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(economy) = known.get(&census) {
        return economy.clone();
    }
    let seeds = eco_seeds_where(|id| census.contains_key(id), &census);
    let mut economy = EcoState::opening(&seeds);
    economy.look_ahead();
    let economy = SharedEconomy(Arc::new(economy));
    known.insert(census, economy.clone());
    economy
}
/// Homes of a campaign: the pops where they are followed, and the plain homes of the few
/// territories that are not.
pub(super) struct CampaignHomes<'a> {
    pops: &'a mut PopulationState,
    plain: &'a mut EcoPeople,
}
impl CampaignHomes<'_> {
    fn at(&self, place: &str) -> &dyn EcoPops {
        if self.plain.0.contains_key(place) {
            &*self.plain
        } else {
            &*self.pops
        }
    }
    fn at_mut(&mut self, place: &str) -> &mut dyn EcoPops {
        if self.plain.0.contains_key(place) {
            &mut *self.plain
        } else {
            &mut *self.pops
        }
    }
}
impl EcoPops for CampaignHomes<'_> {
    fn heads(&self, place: &str) -> [i64; ECO_JOBS] {
        self.at(place).heads(place)
    }
    fn staff(
        &mut self,
        place: &str,
        wanted: &[i64; ECO_JOBS],
        pay: &[i64; ECO_JOBS],
    ) -> [i64; ECO_JOBS] {
        self.at_mut(place).staff(place, wanted, pay)
    }
    fn receive(&mut self, place: &str, job: usize, dollars: i64) -> i64 {
        self.at_mut(place).receive(place, job, dollars)
    }
    fn help(&mut self, place: &str, dollars: i64) -> Option<i64> {
        self.at_mut(place).help(place, dollars)
    }
    fn plan(
        &mut self,
        place: &str,
        needs: &[i64; ECO_NEEDS],
        habits: &[i64],
        orders: &mut [i64; ECO_NEEDS],
    ) {
        self.at_mut(place).plan(place, needs, habits, orders);
    }
    fn plan_by_class(
        &mut self,
        place: &str,
        needs: &[i64; ECO_NEEDS],
        habits: &[i64],
    ) -> EcoClassOrders {
        self.at_mut(place).plan_by_class(place, needs, habits)
    }
    fn tastes(&self, place: &str) -> [i64; ECO_GOODS] {
        self.at(place).tastes(place)
    }
    fn charge(&mut self, place: &str, dollars: i64) -> i64 {
        self.at_mut(place).charge(place, dollars)
    }
    fn lend(&mut self, place: &str) -> i64 {
        self.at_mut(place).lend(place)
    }
    fn spare(&self, place: &str) -> bool {
        self.at(place).spare(place)
    }
    fn saved(&self, place: &str) -> i64 {
        self.at(place).saved(place)
    }
    fn purse(&self) -> i64 {
        self.pops.purse() + self.plain.purse()
    }
}
impl World {
    /// Campaigns whose people live in provinces have an economy of goods and buildings.
    pub(crate) fn open_economy(&mut self) {
        let state = self.strategy.as_ref();
        if state.is_some_and(|s| !s.population.is_empty() && s.economy.is_empty()) {
            let homes = &self.st().population.provinces;
            let count = |p: &ProvincePeople| (p.count(), p.labour());
            let census = homes.iter().map(|(id, p)| (id.clone(), count(p)));
            let mut economy = opening(census.collect());
            self.employ_people(&economy);
            let pop = &self.st().population;
            // Homes the campaign follows itself leave the plain ones of the economy.
            economy
                .people
                .0
                .retain(|id, _| pop.provinces.get(id).is_none_or(|p| p.market.is_none()));
            self.with_homes(&mut economy, |world, economy, homes| {
                world.open_books(economy, homes);
            });
            // Who refuses to trade today is part of the trade of 1999.
            self.set_borders(&mut economy);
            self.show_groups(&mut economy);
            self.st_mut().economy = economy;
            self.st_mut().industry.accept();
        }
    }
    /// Do something with the economy and the homes of the campaign.
    fn with_homes(
        &mut self,
        economy: &mut EcoState,
        act: impl FnOnce(&mut Self, &mut EcoState, &mut CampaignHomes),
    ) {
        let mut population = std::mem::take(&mut self.st_mut().population);
        let mut plain = std::mem::take(&mut economy.people);
        let mut homes = CampaignHomes {
            pops: &mut population,
            plain: &mut plain,
        };
        act(self, economy, &mut homes);
        economy.people = plain;
        self.st_mut().population = population;
    }
    /// One week of the economy with the households of the campaign and nothing else: no
    /// calendar, borders or budgets. For trying out what a change does to markets.
    pub fn run_economy_week(&mut self) {
        let mut economy = std::mem::take(&mut self.st_mut().economy);
        self.with_homes(&mut economy, |_, economy, homes| {
            economy.run_week_with(homes);
        });
        self.st_mut().economy = economy;
    }
    /// Every dollar there is less what central banks have issued. It never changes.
    pub fn economy_money(&self) -> i64 {
        let s = self.st();
        s.economy.all_money() + s.population.purse() - s.economy.all_issued()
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
        let sites = self.ordered_sites(&economy);
        self.with_homes(&mut economy, |world, economy, homes| {
            world.bring_books(economy, homes);
            economy.run_week_with(homes);
            world.close_books(economy, homes);
        });
        self.tell_openings(sites, &economy);
        self.show_groups(&mut economy);
        if economy.week.is_multiple_of(ECO_MONTH) {
            self.st_mut().population.follow_labourers(&economy);
            self.st_mut().population.follow_support(&mut economy);
        }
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
        if self.economy_money() != e.own_money {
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
        // Where the campaign follows the people it also says where support is needed.
        let plain: std::collections::BTreeSet<String> = economy
            .places
            .iter()
            .filter(|p| !s.population.provinces.contains_key(&p.id))
            .map(|p| p.land.clone())
            .collect();
        for land in plain {
            economy.count_homes(&land);
        }
    }
}
