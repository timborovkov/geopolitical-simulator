//! The economy in fourteen groups of goods. Tariffs, sanctions, agreements, wars, stories and
//! cities speak of oil, steel or services, not of sixty goods and seventy kinds of building.
//! They read these figures; after every week they are taken from the buildings and markets, and
//! nothing here moves on its own.
use super::*;

/// Weekly figures of one country by group, in dollars at base prices.
#[derive(Clone, Default)]
struct Groups {
    plants: [i64; GOODS],
    made: [i64; GOODS],
    exports: [i64; GOODS],
    imports: [i64; GOODS],
    /// Orders and what is offered for them.
    buys: [i64; GOODS],
    met: [i64; GOODS],
    /// Value of the orders at the prices of today.
    worth: [i64; GOODS],
    /// Sales and profit of the businesses that make it.
    sales: [i64; GOODS],
    profit: [i64; GOODS],
    staff: [i64; GOODS],
    posts: [i64; GOODS],
    /// Plants by province.
    places: BTreeMap<String, [i64; GOODS]>,
}
/// What a building could make in a week with all its people, for the group it exists for. It is
/// measured with ordinary methods, so better ones raise output and not the size of the plant.
fn plants_of(b: &EcoBuilding) -> [i64; GOODS] {
    let mut out = [0; GOODS];
    let kind = b.info();
    if kind.main >= ECO_GOODS {
        return out;
    }
    let k = coarse()[kind.main].index();
    let work = eco_part(b.size * 10_000, b.skill, ECO_ONE);
    let made = kind.recipe([1, 0, 0]).out.iter();
    for (_, v) in made.filter(|o| o.0 < ECO_GOODS && coarse()[o.0].index() == k) {
        out[k] += eco_weekly(*v, work);
    }
    out
}
/// The share of a building's staff, sales and profit that belongs to a group, in thousandths.
fn main_group(b: &EcoBuilding) -> Option<usize> {
    let main = b.recipe().out.iter().filter(|o| o.0 < ECO_GOODS);
    main.max_by_key(|o| o.1).map(|o| coarse()[o.0].index())
}
impl EcoState {
    fn groups_of(&self, code: &str) -> Groups {
        let mut r = Groups::default();
        let Some(l) = self.lands.get(code) else {
            return r;
        };
        let table = eco_table();
        for p in self.places_of(code) {
            let mut here = [0; GOODS];
            for b in &p.buildings {
                let work = b.work_with(p);
                for (g, v) in b.recipe().out.iter().filter(|o| o.0 < ECO_GOODS) {
                    let made = eco_weekly(*v, work) * b.input / 1000;
                    r.made[coarse()[*g].index()] += l.yields(*g, made);
                }
                if b.is_informal() {
                    continue;
                }
                let plants = plants_of(b);
                for k in 0..GOODS {
                    here[k] += plants[k];
                }
                if let Some(k) = main_group(b) {
                    r.sales[k] += b.sales;
                    r.profit[k] += b.profit;
                    r.staff[k] += b.staff;
                    r.posts[k] += b.posts();
                }
            }
            for (sum, v) in r.plants.iter_mut().zip(here) {
                *sum += v;
            }
            r.places.insert(p.id.clone(), here);
            for (g, slot) in table.local.iter().enumerate().take(ECO_GOODS) {
                if let Some(s) = slot {
                    r.order(g, p.local_buys[*s], p.local_sells[*s], p.local[*s]);
                }
            }
        }
        let market = self.market_of(code);
        for (g, good) in coarse().iter().enumerate() {
            let k = good.index();
            let near = l.near.get(g).copied().unwrap_or(0);
            r.exports[k] += l.ships(g) + near.max(0);
            r.imports[k] += l.imports[g] + (-near).max(0);
            if let Some(m) = market.filter(|_| table.local[g].is_none()) {
                r.order(g, m.buys[g], m.sells[g], m.prices[g]);
            }
        }
        r
    }
}
impl Groups {
    fn order(&mut self, good: usize, buys: i64, sells: i64, price: i64) {
        let k = coarse()[good].index();
        self.buys[k] += buys;
        self.met[k] += buys.min(sells);
        self.worth[k] += eco_part(buys, price, ECO_ONE);
    }
    /// Thousandths of the orders that are met.
    fn supply(&self, k: usize) -> i64 {
        if self.buys[k] == 0 {
            return 1000;
        }
        eco_part(self.met[k], 1000, self.buys[k]).clamp(0, 1000)
    }
    fn price(&self, k: usize) -> i32 {
        if self.buys[k] == 0 {
            return 10_000;
        }
        eco_part(self.worth[k], ECO_ONE, self.buys[k]).clamp(3000, 35_000) as i32
    }
}
/// Yearly millions from weekly dollars.
fn yearly(weekly: i64) -> i64 {
    (weekly * ECO_WEEKS / ECO_MILLION).max(0)
}
/// Weekly dollars that one level of a group could make on the first day.
fn level_worth(good: Good, plants: i64, output: i64) -> i64 {
    let usual = eco_part(output, PLANT_BPS * i64::from(good.info().size), 1_000_000).max(1);
    if plants > 0 {
        // Where a group hardly exists, one ordinary works is not a hundred levels.
        return plants.max(usual / 4);
    }
    usual
}
impl EcoBook {
    fn level_worth(&self, id: &CountryId, good: Good) -> i64 {
        let k = good.index();
        let first = i64::from(industry_profile(id).levels[k]);
        let plants = self.plants.get(k).copied().unwrap_or(0);
        level_worth(
            good,
            plants / first.max(1) * first.min(1),
            self.first_output,
        )
    }
    /// Levels of a group on the scale of 2000, with what was built and lost since.
    fn levels(&self, id: &CountryId, good: Good, plants: i64) -> i32 {
        let k = good.index();
        let more = plants - self.plants.get(k).copied().unwrap_or(0);
        let worth = self.level_worth(id, good);
        let more = (more + worth / 2).div_euclid(worth);
        (i64::from(industry_profile(id).levels[k]) + more).clamp(0, 200) as i32
    }
}
impl World {
    /// Take the figures by group from the economy.
    pub(super) fn show_groups(&mut self, economy: &mut EcoState) {
        let ids: Vec<CountryId> = self.countries.keys().cloned().collect();
        let (mut supply, mut demand, mut rest) = ([0; GOODS], [0; GOODS], [0; GOODS]);
        for code in economy.lands.keys() {
            let r = economy.groups_of(code);
            let power = economy.books.contains_key(code);
            for k in 0..GOODS {
                let used = (r.made[k] + r.imports[k] - r.exports[k]).max(0);
                supply[k] += r.made[k];
                demand[k] += eco_part(used, 1000, r.supply(k).max(100));
                if !power {
                    rest[k] += r.exports[k];
                }
            }
        }
        for id in &ids {
            let r = economy.groups_of(&id.0);
            self.show_country(economy, id, &r);
        }
        let world = economy.world.as_ref();
        let market = &mut self.st_mut().industry;
        for good in Good::ALL {
            let k = good.index();
            let (mut worth, mut all) = (0, 0);
            for g in (0..ECO_GOODS).filter(|g| coarse()[*g] == *good) {
                if let Some(w) = world.filter(|_| eco_table().goods[g].traded) {
                    worth += eco_part(w.buys[g] + 1, w.prices[g], ECO_ONE);
                    all += w.buys[g] + 1;
                }
            }
            if all > 0 {
                let price = eco_part(worth, ECO_ONE, all);
                market.prices[k] = price.clamp(3000, 35_000) as i32;
            }
            market.supply[k] = yearly(supply[k]);
            market.demand[k] = yearly(demand[k]);
            market.rest_exports[k] = yearly(rest[k]);
        }
    }
    fn show_country(&mut self, economy: &mut EcoState, id: &CountryId, r: &Groups) {
        let (Some(l), Some(book)) = (economy.lands.get(&id.0), economy.books.get_mut(&id.0)) else {
            return;
        };
        let held = |good| Self::reserve_held(l, good);
        let pay = eco_part(l.flows.wages, ECO_ONE, l.flows.real.max(1));
        let first = book.plants.is_empty();
        if first {
            book.plants = r.plants.to_vec();
        }
        // The books of the first week give the pay that later pay is compared with.
        if book.first_pay == 0 {
            book.first_pay = pay;
        }
        let state = self.st_mut();
        let Some(n) = state.industry.nations.get_mut(id) else {
            return;
        };
        let home = &mut n.home;
        for good in Good::ALL {
            let k = good.index();
            n.levels[k] = book.levels(id, *good, r.plants[k]);
            n.made[k] = yearly(r.made[k]);
            n.exported[k] = yearly(r.exports[k]);
            n.imported[k] = yearly(r.imports[k]);
            let used = (r.made[k] + r.imports[k] - r.exports[k]).max(0);
            let met = r.supply(k);
            n.need[k] = yearly(eco_part(used, 1000, met.max(100)));
            n.supply[k] = met as i32;
            if good.storable() {
                n.stock[k] = held(*good);
            }
            home.prices[k] = r.price(k);
            home.staff[k] = eco_part(r.staff[k], 1000, r.posts[k].max(1)).clamp(400, 1100) as i32;
            n.margins[k] = eco_part(r.profit[k], 1000, r.sales[k].max(1)).clamp(-1000, 1000) as i32;
        }
        if pay > 0 {
            home.pay = eco_part(pay, 10_000, book.first_pay).clamp(5000, 20_000) as i32;
        } else if home.pay == 0 {
            home.pay = 10_000;
        }
        self.place_levels(id, &r.places, first);
    }
    /// Spread the levels of a power over its provinces as its plants stand.
    fn place_levels(
        &mut self,
        id: &CountryId,
        places: &BTreeMap<String, [i64; GOODS]>,
        first: bool,
    ) {
        let state = self.st_mut();
        let Some(n) = state.industry.nations.get(id) else {
            return;
        };
        let mut own: Vec<(&String, &mut Province)> = (state.provinces.provinces.iter_mut())
            .filter(|(key, p)| p.holder == id.0 && province_profile(key).is_some())
            .collect();
        for k in 0..GOODS {
            let weights = own
                .iter()
                .map(|(key, _)| places.get(*key).map_or(0, |v| v[k]));
            let mut weights: Vec<i64> = weights.collect();
            if weights.iter().all(|w| *w <= 0) {
                weights.fill(1);
            }
            for ((_, p), v) in own.iter_mut().zip(portion(n.levels[k], &weights)) {
                p.levels[k] = v;
            }
        }
        if first {
            for (_, p) in &mut own {
                p.founded = p.levels.iter().sum();
            }
        }
    }
    /// Plants that a story or a national programme gives a country, or takes from it, in levels.
    /// They grow where most of the kind stand and look for their people like any other. False
    /// when nobody there makes such goods.
    pub(super) fn grant_plants(&mut self, id: &CountryId, good: Good, levels: i32) -> bool {
        let state = self.st_mut();
        let economy = &mut state.economy;
        let Some(book) = economy.books.get(&id.0) else {
            return false;
        };
        let k = good.index();
        let mut left = book.level_worth(id, good) * i64::from(levels);
        let mut sites: Vec<(i64, usize, usize)> = vec![];
        for (p, place) in economy
            .places
            .iter()
            .enumerate()
            .filter(|(_, p)| p.land == id.0)
        {
            for (b, x) in place.buildings.iter().enumerate() {
                let plants = plants_of(x)[k];
                if !x.is_informal() && plants > 0 && main_group(x) == Some(k) {
                    sites.push((plants, p, b));
                }
            }
        }
        sites.sort_unstable_by(|a, b| b.cmp(a));
        let mut changed = false;
        for (plants, p, b) in sites {
            let place = &economy.places[p];
            let kind = place.buildings[b].info();
            let queue = &economy.lands[&id.0].queue;
            // A gift stays within the land and deposits of the place, a loss within the plant.
            let most = if left > 0 {
                place.room_for(kind, queue)
            } else {
                place.buildings[b].size / 2
            };
            let x = &mut economy.places[p].buildings[b];
            let size = eco_part(left, x.size, plants).clamp(-most, most.max(0));
            if size != 0 {
                left -= eco_part(plants, size, x.size);
                x.size += size;
                x.staff = x.staff.min(x.posts());
                changed = true;
            }
            if left.abs() < plants / x.size.max(1) {
                break;
            }
        }
        changed
    }
}
