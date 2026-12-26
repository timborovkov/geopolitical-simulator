//! What a government can decide about buildings: where the state builds, how work is done,
//! who owns it and who is kept alive with public money. And what a new site would earn.
use super::growth::HURDLE;
use super::*;

/// Weeks in which a site that the government ordered is finished at the soonest.
pub const ECO_FASTEST: i64 = 13;
/// Levels in hundredths that one order can add.
pub const ECO_ORDER_MOST: i64 = 2000;
/// How far known deposits, land and rivers reach, in percent of what was in use on 1 January
/// 2000. AUTHORED; mines grow old at different speeds, and farmland hardly grows at all.
const REACH: [(&str, i64); 14] = [
    ("arable", 110),
    ("forest", 140),
    ("coast", 120),
    ("river", 170),
    ("deposit:coal", 300),
    ("deposit:iron_ore", 250),
    ("deposit:copper", 200),
    ("deposit:bauxite", 250),
    ("deposit:rare_metals", 200),
    ("deposit:gold", 160),
    ("deposit:phosphates", 200),
    ("deposit:uranium", 300),
    ("deposit:oil", 150),
    ("deposit:gas", 220),
];
/// Hundredths of a level that a famous deposit or a coast has at least.
const LEAST: i64 = 300;

/// The key under which a province keeps that a crop grows there.
fn climate(good: usize) -> String {
    format!("climate:{}", eco_table().goods[good].id)
}

impl EcoKind {
    /// The part of nature that it needs, with a limit in levels.
    pub fn bound_by(&self) -> Option<&str> {
        REACH
            .iter()
            .map(|r| r.0)
            .find(|r| *r == self.limit)
            .filter(|_| self.main < ECO_GOODS)
    }
    /// The best main method that a country knows.
    pub fn best_known(&self, known: &std::collections::BTreeSet<String>) -> u8 {
        let open = |m: &EcoMethod| m.needs.is_empty() || known.contains(&m.needs);
        self.methods[0].iter().rposition(open).unwrap_or(0) as u8
    }
}
impl EcoPlace {
    /// Measure land, coasts and deposits by what is in use at the opening.
    pub(super) fn open_limits(&mut self, coast: bool, known_for: &[usize]) {
        self.limits.clear();
        for b in &self.buildings {
            let k = b.info();
            if let Some(by) = k.bound_by() {
                let room = self.limits.entry(by.to_string()).or_insert(0);
                *room += b.size;
                if known_for.contains(&k.main) {
                    *room = (*room).max(LEAST);
                }
            }
        }
        for (by, percent) in REACH {
            if let Some(room) = self.limits.get_mut(by) {
                *room = (*room * percent + 99) / 100;
            }
        }
        // Coffee and rubber do not grow everywhere: only where they stood in 2000, and there other
        // land can be planted with them.
        for b in &self.buildings {
            let main = b.info().main;
            if b.info().category == "farm" && eco_needs_nature(main) {
                let room = (b.size * 250 / 100).max(LEAST);
                self.limits.insert(climate(main), room);
            }
        }
        if coast {
            let room = self.limits.entry("coast".into()).or_insert(LEAST);
            *room = (*room).max(LEAST);
        } else {
            self.limits.remove("coast");
        }
    }
    /// Hundredths of a level that land, coast or deposit still allow, less what is on order.
    /// Nothing limits the rest.
    pub fn room_for(&self, kind: &EcoKind, queue: &[EcoProject]) -> i64 {
        if kind.limit == "coast" && !self.limits.contains_key("coast") {
            return 0;
        }
        if kind.category == "farm" && eco_needs_nature(kind.main) {
            let own = |k: u8| eco_table().kinds[usize::from(k)].main == kind.main;
            let there: i64 = (self.buildings.iter())
                .filter(|b| own(b.kind))
                .map(|b| b.size)
                .sum();
            let coming: i64 = (queue.iter())
                .filter(|q| q.place == self.id && !q.renews && own(q.kind))
                .map(|q| q.size)
                .sum();
            let room = self.limits.get(&climate(kind.main)).copied();
            return (room.unwrap_or(0) - there - coming).max(0);
        }
        let Some(by) = kind.bound_by() else {
            return i64::MAX;
        };
        let used: i64 = self
            .buildings
            .iter()
            .filter(|b| b.info().bound_by() == Some(by))
            .map(|b| b.size)
            .sum();
        let kinds = &eco_table().kinds;
        let coming: i64 = queue
            .iter()
            .filter(|q| q.place == self.id && !q.renews)
            .filter(|q| kinds[usize::from(q.kind)].bound_by() == Some(by))
            .map(|q| q.size)
            .sum();
        (self.limits.get(by).copied().unwrap_or(0) - used - coming).max(0)
    }
    pub fn building(&self, kind: usize) -> Option<&EcoBuilding> {
        self.buildings.iter().find(|b| usize::from(b.kind) == kind)
    }
}
/// What one level would do each week at the prices of today, in dollars.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EcoForecast {
    pub posts: i64,
    /// Good and dollars at base prices.
    pub makes: Vec<(usize, i64)>,
    pub uses: Vec<(usize, i64)>,
    pub sales: i64,
    pub inputs: i64,
    pub upkeep: i64,
    pub wages: i64,
    pub profit: i64,
    /// Building points, and what they cost.
    pub points: i64,
    pub cost: i64,
}
impl EcoForecast {
    /// Yearly profit in ten-thousandths of the cost.
    pub fn yearly_return(&self) -> i64 {
        eco_part(self.profit * ECO_WEEKS, ECO_ONE, self.cost.max(1))
    }
}
impl EcoState {
    /// The price of a good or of building points in a place.
    pub fn price_in(&self, place: &EcoPlace, good: usize) -> i64 {
        let of = |id: &str| self.market_at(id).map_or(ECO_ONE, |m| m.prices[good]);
        if good == ECO_POINTS {
            of(&place.land)
        } else if let Some(slot) = eco_table().local[good] {
            place.local[slot]
        } else {
            let market = self.lands.get(&place.land).map(|l| l.market.as_str());
            of(market.unwrap_or(&place.land))
        }
    }
    /// A new building as it would open: with the best method the country knows and with the
    /// skill that its businesses of the same sort have.
    pub fn new_building(&self, place: &EcoPlace, kind: usize) -> EcoBuilding {
        let k = &eco_table().kinds[kind];
        let known = &self.lands[&place.land].known;
        let method = [k.best_known(known), 0, 0];
        let r = k.recipe(method);
        let (mut made, mut hands, mut pay, mut paid) = (0, 0, 0, 0);
        for p in self.places_of(&place.land) {
            for b in p.buildings.iter().filter(|b| !b.info().public()) {
                if b.is_informal() || b.staff < 10 {
                    continue;
                }
                if p.id == place.id {
                    pay += b.wage * b.staff / 100;
                    paid += b.staff;
                }
                if b.info().sector() == k.sector() && b.info().bound_by().is_none() {
                    let each = b.recipe().added.max(0) / b.recipe().all_posts.max(1);
                    made += eco_part(each, b.skill, ECO_ONE) * (b.staff / 10);
                    hands += b.staff / 10;
                }
            }
        }
        let promise = r.added.max(1) / r.all_posts.max(1);
        let skill = if k.public() || hands == 0 {
            ECO_ONE
        } else {
            eco_part(made / hands, ECO_ONE, promise.max(1)).clamp(ECO_ONE / 20, ECO_ONE * 5 / 2)
        };
        EcoBuilding {
            kind: kind as u8,
            method,
            size: 0,
            staff: 0,
            wage: (pay * 100 / paid.max(1)).max(1),
            skill,
            cash: 0,
            input: 1000,
            sold: 1000,
            sales: 0,
            profit: 0,
            state: 0,
            abroad: 0,
            taken: self.lands[&place.land]
                .offers
                .get(&(kind as u8))
                .copied()
                .unwrap_or(0)
                .max(0),
            fixed: false,
        }
    }
    /// What one more level like this building would do at today's prices.
    pub fn forecast(&self, place: &EcoPlace, b: &EcoBuilding) -> EcoForecast {
        let land = &self.lands[&place.land];
        let (k, r) = (b.info(), b.recipe());
        let work = eco_part(b.skill, 1_000_000, ECO_ONE);
        let work = if k.public() { 1_000_000 } else { work };
        let work = eco_part(work, eco_scale(b.size), eco_scale(0));
        let week = |v: i64| eco_part(v, work, ECO_WEEKS * 1_000_000);
        let mut f = EcoForecast {
            posts: r.all_posts,
            points: b.level_cost(land.cost),
            ..EcoForecast::default()
        };
        for &(g, v) in &r.out {
            if g < ECO_PRICED {
                f.sales += eco_part(week(v), self.price_in(place, g), ECO_ONE);
                f.makes.push((g, week(v)));
            } else if g == ECO_TRADE {
                f.sales += eco_part(week(v), land.fee, ECO_FEE);
            }
        }
        for &(g, v) in &r.uses {
            let amount = week(v) * land.usage[g] / 1000;
            f.inputs += eco_part(amount, self.price_in(place, g), ECO_ONE);
            f.uses.push((g, amount));
        }
        let points = self.price_in(place, ECO_POINTS);
        f.cost = eco_part(f.points, points, ECO_ONE);
        f.upkeep = f.cost / (k.life * ECO_WEEKS).max(1);
        let wages = eco_part(r.pay, b.wage, 100);
        f.wages = wages + eco_part(wages, land.taxes.payroll, ECO_ONE);
        f.profit = f.sales - f.inputs - f.upkeep - f.wages;
        f
    }
    fn place_index(&self, id: &str) -> Option<usize> {
        self.places.binary_search_by(|p| p.id.as_str().cmp(id)).ok()
    }
    /// Put a site of the state on the queue. `size` is in hundredths of a level.
    pub fn order_site(&mut self, place: &str, kind: usize, size: i64) -> Option<u64> {
        let p = &self.places[self.place_index(place)?];
        let like = p.building(kind).filter(|b| b.size > 1).cloned();
        let like = like.unwrap_or_else(|| self.new_building(p, kind));
        let code = p.land.clone();
        self.next_project += 1;
        let id = self.next_project;
        let land = self.lands.get_mut(&code)?;
        let points = eco_part(like.level_cost(land.cost), size, 100).max(1);
        land.queue.push(EcoProject {
            id,
            place: place.into(),
            kind: kind as u8,
            size,
            renews: false,
            method: None,
            points,
            done: 0,
            pace: 0,
            private: false,
            ordered: true,
        });
        Some(id)
    }
    /// A finished site opens. What the state paid for belongs to the state.
    pub(super) fn open_site(&mut self, q: &EcoProject) {
        let Some(i) = self.place_index(&q.place) else {
            return;
        };
        let kind = usize::from(q.kind);
        let at = self.places[i]
            .buildings
            .iter()
            .position(|b| b.kind == q.kind);
        let at = match at {
            Some(at) => at,
            None if q.renews => return,
            None => {
                let new = self.new_building(&self.places[i], kind);
                let list = &mut self.places[i].buildings;
                let at = list.partition_point(|b| b.kind < q.kind);
                list.insert(at, new);
                at
            }
        };
        let p = &mut self.places[i];
        let Some(land) = self.lands.get_mut(&p.land) else {
            return;
        };
        let b = &mut p.buildings[at];
        let untried = land.untried(b);
        if q.renews {
            let (known, account) = (&land.known, &mut land.growth);
            if let Some(method) = q.method {
                // Where the new method needs fewer posts, the plant keeps its people and makes more.
                let hands = b.recipe().all_posts;
                b.grow(account, true, |b| {
                    b.take_method(method);
                    b.size = eco_part(b.size, hands, b.recipe().all_posts.max(1)).max(1);
                });
                return;
            }
            b.taken += q.size.min(untried);
            b.grow(account, true, |b| {
                b.skill += eco_part(b.skill, q.size, 1_000_000).max(1);
            });
            if !b.fixed {
                b.renew_method(known);
            }
            return;
        }
        let built = |owned: i64, part: i64| {
            eco_part(owned, b.size, (b.size + q.size).max(1))
                + eco_part(part, q.size, (b.size + q.size).max(1))
        };
        b.state = built(b.state, if q.private { 0 } else { 1000 });
        b.abroad = built(b.abroad, 0);
        b.grow(&mut land.growth, false, |b| b.size += q.size);
    }
    /// Have all buildings of a kind in a country work by another method in one of the three
    /// groups. The state pays for the sites, and each building changes when its own is done.
    pub fn order_method(&mut self, land: &str, kind: usize, group: usize, method: u8) {
        let mut sites = vec![];
        for p in self.places.iter().filter(|p| p.land == land) {
            for b in p.buildings.iter().filter(|b| usize::from(b.kind) == kind) {
                let mut next = b.method;
                next[group] = method;
                if next != b.method {
                    sites.push(self.refit(p, b, next, true));
                }
            }
        }
        for p in self.places.iter_mut().filter(|p| p.land == land) {
            let same = |b: &&mut EcoBuilding| usize::from(b.kind) == kind;
            for b in p.buildings.iter_mut().filter(same) {
                b.fixed = true;
            }
        }
        if let Some(l) = self.lands.get_mut(land) {
            l.queue
                .retain(|q| q.method.is_none() || usize::from(q.kind) != kind);
        }
        self.queue_refits(sites);
    }
    /// What a share of a building is worth: what it would cost to build, less a third where it
    /// loses money, and the cash it holds.
    pub fn worth_of(&self, place: &str, kind: usize) -> i64 {
        let Some(p) = self.place(place) else { return 0 };
        let Some(b) = p.building(kind) else { return 0 };
        let points = eco_part(b.level_cost(self.lands[&p.land].cost), b.size, 100);
        let cost = eco_part(points, self.price_in(p, ECO_POINTS), ECO_ONE);
        let cost = if b.profit < 0 { cost * 2 / 3 } else { cost };
        cost + b.cash.max(0)
    }
    /// The state takes over what private owners have, or sells what it has. Money goes from the
    /// Treasury to the owners' pool or the other way; `price` in dollars.
    pub fn change_owner(&mut self, place: &str, kind: usize, to_state: bool, price: i64) {
        let Some(i) = self.place_index(place) else {
            return;
        };
        let p = &mut self.places[i];
        let Some(l) = self.lands.get_mut(&p.land) else {
            return;
        };
        if let Some(b) = p.buildings.iter_mut().find(|b| usize::from(b.kind) == kind) {
            b.state = if to_state { 1000 } else { 0 };
            b.abroad = 0;
            let paid = if to_state { price } else { -price };
            l.treasury -= paid;
            l.pool += paid;
        }
    }
    /// Now and then investors look for something that a province does not have yet. Returns the
    /// place, the kind and the points for one level.
    pub(super) fn founding(&self, code: &str, luck: u64) -> Option<(usize, usize, i64)> {
        const LOOKS: u64 = 12;
        let l = &self.lands[code];
        let t = eco_table();
        let mine: Vec<usize> = (0..self.places.len())
            .filter(|i| self.places[*i].land == code)
            .collect();
        let i = *mine.get((luck % mine.len().max(1) as u64) as usize)?;
        let p = &self.places[i];
        if !p.spare || p.hands < 500 || p.access_after(20) < 1000 {
            return None;
        }
        let mut best: Option<(i64, usize, i64)> = None;
        for n in 0..LOOKS {
            let kind = ((luck >> 8).wrapping_add(n * 31) % t.kinds.len() as u64) as usize;
            let k = &t.kinds[kind];
            if k.public()
                || k.category == "subsistence"
                || k.main >= ECO_GOODS
                || k.serves()
                || p.building(kind).is_some_and(|b| b.size > 20)
                || p.room_for(k, &l.queue) < 20
            {
                continue;
            }
            // Something nobody buys here and nobody can fetch is not worth making.
            let market = self.market_of(code)?;
            if !k.local() && market.buys[k.main] == 0 {
                continue;
            }
            let f = self.forecast(p, &self.new_building(p, kind));
            let gain = f.yearly_return();
            if gain > 800 && best.is_none_or(|b| b.0 < gain) {
                best = Some((gain, kind, f.points));
            }
        }
        best.map(|(_, kind, points)| (i, kind, points))
    }
    /// Once a month firms compare the ways of working that they know at today's prices and take
    /// a better one. Where the government has chosen, its choice stands.
    pub(super) fn choose_methods(&mut self) {
        let mut changes = vec![];
        for (i, p) in self.places.iter().enumerate() {
            let known = &self.lands[&p.land].known;
            for (j, b) in p.buildings.iter().enumerate() {
                let k = b.info();
                if b.fixed || k.public() || b.staff < 20 || b.is_informal() {
                    continue;
                }
                // Each looks twice a year.
                if !(self.week / ECO_MONTH + i as u32 + j as u32).is_multiple_of(6) {
                    continue;
                }
                if k.methods[1].len() < 2 && k.methods[2].len() < 2 {
                    continue;
                }
                let now = self.forecast(p, b);
                let mut best = (now.profit + now.sales / 25, b.method);
                for group in 1..3 {
                    for (m, info) in k.methods[group].iter().enumerate() {
                        if m == usize::from(b.method[group])
                            || !(info.needs.is_empty() || known.contains(&info.needs))
                        {
                            continue;
                        }
                        let mut other = b.clone();
                        other.method[group] = m as u8;
                        let f = self.forecast(p, &other);
                        // The same people can run more of a method that needs fewer.
                        if f.profit > best.0 {
                            best = (f.profit, other.method);
                        }
                    }
                }
                // It must earn back what the site costs.
                if best.1 == b.method || self.refits(p, b.kind) {
                    continue;
                }
                let site = self.refit(p, b, best.1, false);
                let more = eco_part((best.0 - now.profit) * ECO_WEEKS, b.size, 100);
                if eco_part(more, ECO_ONE, site.points) > HURDLE {
                    changes.push(site);
                }
            }
        }
        self.queue_refits(changes);
    }
    /// Lower use that research has found spreads over about three years.
    pub(super) fn apply_gains(&mut self) {
        const MONTHS: i64 = 36;
        for l in self.lands.values_mut() {
            if l.thrifts.is_empty() {
                continue;
            }
            for (g, left) in &mut l.thrifts {
                let now = (*left / MONTHS).max(1).min(*left);
                *left -= now;
                let usage = &mut l.usage[usize::from(*g)];
                *usage = (*usage - eco_part(*usage, now, 1_000_000)).max(200);
            }
            l.thrifts.retain(|_, left| *left > 0);
        }
    }
}
impl EcoBuilding {
    /// Work by another method with the output per worker of the day before; people learn the
    /// rest over the years.
    fn take_method(&mut self, next: [u8; 3]) {
        let k = self.info();
        let made = |r: &EcoRecipe| r.out.iter().map(|o| o.1).sum::<i64>() / r.all_posts.max(1);
        let (now, then) = (made(self.recipe()), made(k.recipe(next)).max(1));
        if next[0] != self.method[0] && !k.public() {
            self.skill = eco_part(self.skill, now, then).max(1);
        }
        self.method = next;
    }
}
