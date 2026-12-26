//! Harvests, disasters, world events, oil quotas, occupied land and national reserves of the campaign, as
//! the economy meets them.
use super::*;

/// Thousandths of the buildings that stand still in occupied land and in land that rebels hold.
/// AUTHORED, as in the older rules.
const OCCUPIED: i64 = 700;
const REBELLED: i64 = 600;
/// The same while roads, a port or power lines are being rebuilt. AUTHORED.
const DUG_UP: i64 = 20;
/// Percent that a finished stage adds to the power stations of a province, and to what the trade
/// centres of the country handle. AUTHORED.
pub(super) const GRID_POWER: i64 = 8;
pub(super) const PORT_TRADE: i64 = 3;
/// Thousandths of its output that an industry on strike loses. AUTHORED.
const STRUCK: i64 = 700;
/// Crops that depend on the weather of a year.
const CROPS: [&str; 6] = ["grain", "produce", "sugar", "coffee", "tobacco", "fibres"];
/// Day of the year by which the northern harvest is known.
const HARVEST: u32 = 240;

fn position(id: &str) -> usize {
    let goods = &eco_table().goods;
    goods.iter().position(|g| g.id == id).expect("a known good")
}
/// The good that a government stores when it keeps a reserve of a group.
fn stored(group: Good) -> usize {
    position(match group {
        Good::Oil => "fuel",
        Good::Gas => "gas",
        Good::Grain => "grain",
        Good::Metals => "copper",
        _ => "ammunition",
    })
}
impl World {
    /// Before the week: what weather, wars and world events change.
    pub(super) fn follow_nature(&self, content: &Content, economy: &mut EcoState) {
        self.follow_occupation(economy);
        let day = self.day;
        let harvest = (day.units() % 365)
            .checked_sub(HARVEST)
            .is_some_and(|d| d < 7);
        let regions: BTreeMap<&str, &str> = (content.strategy.iter())
            .flat_map(|s| &s.minors)
            .map(|m| (m.code.as_str(), m.region.as_str()))
            .collect();
        let events: Vec<(&MarketEvent, i64)> = (self.st().industry.events.iter())
            .map(|e| (e, e.bite(day)))
            .filter(|e| e.1 > 0)
            .collect();
        for (code, l) in &mut economy.lands {
            if harvest {
                // The year before carries over.
                let luck = self.roll(&format!("eco:harvest:{code}"), 141) - 70;
                let crop = i64::from(luck);
                l.weather.crop = (l.weather.crop + crop * 2) / 3;
            }
            let mut output = [0; ECO_GOODS];
            let mut taste = [0; ECO_GOODS];
            let mut invest = 0;
            // Droughts, floods and storms take more than an ordinary bad year.
            let lost = self.harvest_lost(&CountryId(code.clone()));
            for id in CROPS {
                output[position(id)] += l.weather.crop - lost;
            }
            // Power cuts stop the works that need the national grid.
            let grid = self.st().routes.grids.get(&CountryId(code.clone()));
            let power = grid.map_or(1000, EnergyGrid::industry_power).min(1000);
            if power < 1000 {
                for k in eco_table()
                    .kinds
                    .iter()
                    .filter(|k| k.category == "industry")
                {
                    if k.main < ECO_GOODS {
                        output[k.main] = power - 1000;
                    }
                }
            }
            let nation = self.st().industry.nations.get(&CountryId(code.clone()));
            if let Some(strike) = nation.and_then(|n| n.home.strike) {
                for (g, v) in output.iter_mut().enumerate() {
                    if coarse()[g] == strike.good {
                        *v -= STRUCK;
                    }
                }
            }
            let quota = i64::from(self.org_oil_cut(code));
            output[position("oil")] -= quota * 10;
            for (e, bite) in &events {
                let near = |r: &String| regions.get(code.as_str()) == Some(&r.as_str());
                if !e.region.as_ref().is_none_or(near) {
                    continue;
                }
                // Tenths of a percent at today's strength.
                let force = i64::from(e.strength) * 10 * bite / 1000;
                for (group, supply, share) in e.shock.touches() {
                    let list = if *supply { &mut output } else { &mut taste };
                    for (g, v) in list.iter_mut().enumerate() {
                        if coarse()[g] == *group {
                            *v += force * share / 100;
                        }
                    }
                }
                invest += match e.shock {
                    Shock::CreditSqueeze => -force,
                    Shock::BuildingBoom => force,
                    _ => 0,
                };
            }
            let list = |all: [i64; ECO_GOODS]| -> BTreeMap<u8, i64> {
                let some = all.into_iter().enumerate().filter(|v| v.1 != 0);
                some.map(|(g, v)| (g as u8, v.clamp(-900, 900))).collect()
            };
            (l.weather.output, l.weather.taste) = (list(output), list(taste));
            l.weather.invest = invest.clamp(-900, 900);
        }
        for (id, n) in &self.st().industry.nations {
            for g in Good::ALL.iter().filter(|g| g.storable()) {
                let goal = eco_store_goal(economy, &id.0, *g, n.reserve_days[g.index()]);
                let Some(l) = economy.lands.get_mut(&id.0) else {
                    continue;
                };
                let slot = stored(*g) as u8;
                if goal > 0 || l.stores.contains_key(&slot) {
                    l.stores.entry(slot).or_default().goal = goal;
                }
            }
        }
    }
    fn follow_occupation(&self, economy: &mut EcoState) {
        let s = self.st();
        for p in &mut economy.places {
            let dug_up = s.provinces.projects.iter().any(|w| w.province == p.id);
            p.idle = if dug_up { DUG_UP } else { 0 };
            if s.theatre.ground.contains_key(&p.id) {
                p.idle = OCCUPIED;
            }
        }
        for (place, wound) in &s.shocks.wounds {
            if let Ok(at) = economy.places.binary_search_by(|p| p.id.cmp(place)) {
                let p = &mut economy.places[at];
                p.idle = p.idle.max(i64::from(wound.wreck));
            }
        }
        for (place, share) in s.rebels.risings.iter().flat_map(|r| &r.held) {
            if let Ok(at) = economy.places.binary_search_by(|p| p.id.cmp(place)) {
                let p = &mut economy.places[at];
                p.idle = p.idle.max(i64::from(*share) * REBELLED / 100);
            }
        }
    }
}
/// Dollars at base prices that last a country for some days.
fn eco_store_goal(economy: &EcoState, land: &str, group: Good, days: i32) -> i64 {
    if days == 0 {
        return 0;
    }
    economy.good_report(land, stored(group)).used() * i64::from(days) / 7
}
impl World {
    /// Millions at base prices that a reserve of so many days would hold.
    pub(super) fn reserve_goal(&self, id: &CountryId, group: Good, days: i32) -> i64 {
        eco_store_goal(&self.st().economy, &id.0, group, days) / ECO_MILLION
    }
    pub(super) fn reserve_held(land: &EcoLand, group: Good) -> i64 {
        let store = land.stores.get(&(stored(group) as u8));
        store.map_or(0, |s| s.held / ECO_MILLION)
    }
    /// New roads, berths and power lines of a province, for a stage finished in full or on a
    /// smaller plan.
    pub(super) fn open_ways(&mut self, province: &str, work: ProvinceWork, smaller: bool) {
        let share = if smaller { 1 } else { 2 };
        let economy = &mut self.st_mut().economy;
        let Some(p) = economy.places.iter_mut().find(|p| p.id == province) else {
            return;
        };
        let room = p.traffic().1;
        p.roads += room * i64::from(work.carries()) * share / 200;
        if work == ProvinceWork::Grid {
            let stations = p.buildings.iter_mut();
            for b in stations.filter(|b| b.info().category == "power" && !b.is_informal()) {
                b.size += b.size * GRID_POWER * share / 200;
            }
        }
        let land = p.land.clone();
        let centre = eco_table().kinds.iter().position(|k| k.main == ECO_TRADE);
        if let (ProvinceWork::Port, Some(k), Some(l)) = (work, centre, economy.lands.get_mut(&land))
        {
            *l.offers.entry(k as u8).or_insert(0) += PORT_TRADE * 10_000 * share / 2;
        }
    }
}
