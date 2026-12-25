//! What the screens show: who makes and who uses a good, what holds a building back, and how
//! prices, output and the budget moved.
use super::*;
use crate::strategy::EcoOrder;

/// Figures of a country that are kept once every four weeks.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EcoPast {
    /// Prices of all goods and of building points at home, in ten-thousandths.
    pub prices: Vec<i64>,
    /// Weekly output at market and at base prices, taxes and spending, in millions.
    pub gdp: i64,
    pub real: i64,
    pub taxes: i64,
    pub outlays: i64,
    pub level: i64,
}
/// Four years of figures.
pub const ECO_KEPT: usize = 52;

/// Weekly makers and users of a good in one country, in dollars at base prices.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EcoGoodReport {
    pub price: i64,
    /// What it costs abroad in the money of this country. Nothing for goods that do not travel.
    pub abroad: Option<i64>,
    /// Kind of building and amount, the largest first.
    pub makers: Vec<(usize, i64)>,
    pub users: Vec<(usize, i64)>,
    /// Province and what it makes, the largest first.
    pub places: Vec<(String, i64)>,
    pub homes: i64,
    /// The same for the lower, the middle and the upper class.
    pub classes: [i64; ECO_CLASSES],
    /// What the government keeps in store, and wants to.
    pub reserve: EcoStore,
    /// Ordered by building sites; only building points.
    pub sites: i64,
    pub imports: i64,
    pub exports: i64,
    /// What other members of the customs union sent, less what they took. Nothing outside one.
    pub near: i64,
    /// Orders and offers in the whole market, which other countries of a union share.
    pub buys: i64,
    pub sells: i64,
}
impl EcoGoodReport {
    pub fn made(&self) -> i64 {
        self.makers.iter().map(|m| m.1).sum()
    }
    pub fn used(&self) -> i64 {
        self.users.iter().map(|m| m.1).sum::<i64>() + self.homes + self.sites
    }
}
/// All buildings of one kind in a country.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EcoKindReport {
    pub kind: usize,
    pub places: usize,
    pub size: i64,
    pub staff: i64,
    pub posts: i64,
    /// Weekly dollars.
    pub sales: i64,
    pub profit: i64,
    pub wages: i64,
    pub cash: i64,
    /// What they would cost to build, in dollars.
    pub worth: i64,
    /// Thousandths by size that the state owns.
    pub state: i64,
}
impl EcoKindReport {
    /// Yearly profit in ten-thousandths of what the buildings cost.
    pub fn yearly_return(&self) -> i64 {
        eco_part(self.profit * ECO_WEEKS, ECO_ONE, self.worth.max(1))
    }
}
/// Why a building makes less than it could, or earns too little.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EcoBrake {
    /// Thousandths of posts filled.
    Staff(i64),
    /// Thousandths of its inputs that arrive, and the scarcest good.
    Inputs(i64, usize),
    /// Thousandths of its goods that find a buyer.
    Buyers(i64),
    /// Thousandths of its goods that roads carry.
    Roads(i64),
    Losses,
}
/// One more level of a building in a province, and what it would bring.
#[derive(Clone, Debug)]
pub struct EcoSite {
    pub place: String,
    pub kind: usize,
    pub forecast: EcoForecast,
}
impl EcoSite {
    pub fn order(&self) -> EcoOrder {
        EcoOrder::Build {
            place: self.place.clone(),
            kind: eco_table().kinds[self.kind].id.clone(),
            levels: 1,
        }
    }
}
impl EcoLand {
    /// People at work outside smallholdings and odd jobs.
    pub fn staff_at_work(&self, economy: &EcoState) -> i64 {
        economy
            .places
            .iter()
            .filter(|p| {
                economy
                    .lands
                    .get(&p.land)
                    .is_some_and(|l| std::ptr::eq(l, self))
            })
            .flat_map(|p| &p.buildings)
            .filter(|b| !b.is_informal())
            .map(|b| b.staff)
            .sum()
    }
}
impl EcoState {
    /// Where one more level of a business would earn most: the best province for each kind, or
    /// all kinds in one province.
    pub fn best_sites(&self, land: &str, only: Option<&str>) -> Vec<EcoSite> {
        let Some(l) = self.lands.get(land) else {
            return vec![];
        };
        let mut best: BTreeMap<usize, EcoSite> = BTreeMap::new();
        for p in self.places_of(land) {
            if only.is_some_and(|id| id != p.id) || p.hands < 500 {
                continue;
            }
            for (kind, k) in eco_table().kinds.iter().enumerate() {
                if k.public() || k.category == "subsistence" || p.room_for(k, &l.queue) < 100 {
                    continue;
                }
                let like = p.building(kind).filter(|b| b.size > 1).cloned();
                let like = like.unwrap_or_else(|| self.new_building(p, kind));
                let forecast = self.forecast(p, &like);
                let back = forecast.yearly_return();
                if back > 0
                    && best
                        .get(&kind)
                        .is_none_or(|b| b.forecast.yearly_return() < back)
                {
                    let place = p.id.clone();
                    best.insert(
                        kind,
                        EcoSite {
                            place,
                            kind,
                            forecast,
                        },
                    );
                }
            }
        }
        let mut list: Vec<EcoSite> = best.into_values().collect();
        list.sort_by_key(|s| (-s.forecast.yearly_return(), s.kind));
        list
    }
    /// The price of a good in a country; for goods that do not travel the mean of its provinces.
    pub fn mean_price(&self, land: &str, good: usize) -> i64 {
        if good == ECO_POINTS {
            return self.market_at(land).map_or(ECO_ONE, |m| m.prices[good]);
        }
        let Some(slot) = eco_table().local[good] else {
            return self.market_of(land).map_or(ECO_ONE, |m| m.prices[good]);
        };
        let (mut sum, mut all) = (0, 0);
        for p in self.places_of(land) {
            let size = p.local_sells[slot] / 1000 + 1;
            sum += p.local[slot] * size;
            all += size;
        }
        if all == 0 { ECO_ONE } else { sum / all }
    }
    /// What the orders and offers of one good are made of, at the staff and methods of today.
    pub fn good_report(&self, land: &str, good: usize) -> EcoGoodReport {
        let t = eco_table();
        let mut r = EcoGoodReport {
            price: self.mean_price(land, good),
            ..EcoGoodReport::default()
        };
        let Some(l) = self.lands.get(land) else {
            return r;
        };
        let (mut makers, mut users) = (vec![0; t.kinds.len()], vec![0; t.kinds.len()]);
        for p in self.places_of(land) {
            let mut here = 0;
            for b in &p.buildings {
                let (kind, recipe) = (usize::from(b.kind), b.recipe());
                let work = b.work_with(p);
                for (_, v) in recipe.out.iter().filter(|o| o.0 == good) {
                    let made = l.yields(good, eco_weekly(*v, work) * b.input / 1000);
                    makers[kind] += made;
                    here += made;
                }
                if good == ECO_POINTS {
                    users[kind] += b.wear(l.cost);
                }
                for (_, v) in recipe.uses.iter().filter(|u| u.0 == good) {
                    users[kind] +=
                        eco_weekly(*v, work) * l.usage[good] / 1000 * (1000 + b.input) / 2000;
                }
            }
            if here > 0 {
                r.places.push((p.id.clone(), here));
            }
            if let Some(slot) = t.local[good] {
                r.buys += p.local_buys[slot];
                r.sells += p.local_sells[slot];
            }
        }
        let ranked = |list: Vec<i64>| {
            let mut list: Vec<_> = list.into_iter().enumerate().filter(|m| m.1 > 0).collect();
            list.sort_by_key(|m| (-m.1, m.0));
            list
        };
        r.makers = ranked(makers);
        r.users = ranked(users);
        r.places.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        if good == ECO_POINTS {
            r.sites = l.queue.iter().map(EcoProject::weekly).sum();
        }
        if let Some(s) = l.stores.get(&(good as u8)) {
            r.reserve = *s;
        }
        if let Some(book) = self.books.get(land) {
            r.homes = book.shopped.get(good).copied().unwrap_or(0);
            r.classes = book.shoppers.get(good).copied().unwrap_or_default();
        }
        if t.goods.get(good).is_some_and(|g| g.traded) {
            (r.imports, r.exports) = (l.imports[good], l.ships(good));
            let world = self.world.as_ref();
            r.abroad = world.map(|w| eco_part(w.prices[good], l.rate, ECO_ONE));
        }
        if t.local[good].is_none() {
            let market = if good == ECO_POINTS {
                self.market_at(land)
            } else {
                self.market_of(land)
            };
            if let Some(m) = market {
                (r.buys, r.sells) = (m.buys[good], m.sells[good]);
            }
        }
        if l.market != land && r.abroad.is_some() {
            r.near = r.used() + r.exports - r.made() - r.imports;
        }
        r
    }
    /// Every kind of building that stands in a country, by position in the table.
    pub fn kind_reports(&self, land: &str) -> Vec<EcoKindReport> {
        let mut all: BTreeMap<usize, EcoKindReport> = BTreeMap::new();
        let cost = self.lands.get(land).map_or(1000, |l| l.cost);
        let points = self.mean_price(land, ECO_POINTS);
        for p in self.places_of(land) {
            for b in p
                .buildings
                .iter()
                .filter(|b| b.is_informal() || b.size >= 5)
            {
                let kind = usize::from(b.kind);
                let r = all.entry(kind).or_insert(EcoKindReport {
                    kind,
                    ..EcoKindReport::default()
                });
                r.places += 1;
                r.size += b.size;
                r.staff += b.staff;
                r.posts += b.posts();
                r.sales += b.sales;
                r.profit += b.profit;
                r.wages += b.wages();
                r.cash += b.cash;
                r.worth += eco_part(eco_part(b.level_cost(cost), b.size, 100), points, ECO_ONE);
                r.state += b.state * b.size;
            }
        }
        for r in all.values_mut() {
            r.state /= r.size.max(1);
        }
        all.into_values().collect()
    }
    /// What holds a building back, the worst first.
    pub fn brakes(&self, place: &EcoPlace, b: &EcoBuilding) -> Vec<EcoBrake> {
        let mut list = vec![];
        if b.is_informal() {
            return vec![];
        }
        let filled = eco_part(b.staff, 1000, b.posts().max(1));
        if filled < 950 {
            list.push((filled, EcoBrake::Staff(filled)));
        }
        if b.input < 950 {
            let cover = |g: usize| {
                let (buys, sells) = if let Some(s) = eco_table().local[g] {
                    (place.local_buys[s], place.local_sells[s])
                } else {
                    let m = self.market_of(&place.land);
                    m.map_or((0, 0), |m| (m.buys[g], m.sells[g]))
                };
                eco_part(sells, 1000, buys.max(1))
            };
            let scarcest = b.recipe().uses.iter().min_by_key(|u| cover(u.0));
            if let Some((g, _)) = scarcest {
                list.push((b.input, EcoBrake::Inputs(b.input, *g)));
            }
        }
        if b.sold < 950 && !b.info().public() {
            list.push((b.sold, EcoBrake::Buyers(b.sold)));
        }
        if b.info().needs_roads() && place.access() < 1000 {
            list.push((place.access(), EcoBrake::Roads(place.access())));
        }
        if b.profit < 0 && !b.info().public() {
            list.push((999, EcoBrake::Losses));
        }
        list.sort_by_key(|b| b.0);
        list.into_iter().map(|b| b.1).collect()
    }
    /// Every four weeks: keep the figures that the screens draw as lines.
    pub(super) fn keep_figures(&mut self) {
        let codes: Vec<String> = self.books.keys().cloned().collect();
        for code in codes {
            let prices = (0..ECO_PRICED).map(|g| self.mean_price(&code, g)).collect();
            let Some(l) = self.lands.get(&code) else {
                continue;
            };
            let f = &l.flows;
            let row = EcoPast {
                prices,
                gdp: f.gdp / ECO_MILLION,
                real: f.real / ECO_MILLION,
                taxes: f.taxes / ECO_MILLION,
                outlays: f.outlays / ECO_MILLION,
                level: l.price_level,
            };
            let past = &mut self.books.get_mut(&code).expect("a government").past;
            past.push(row);
            if past.len() > ECO_KEPT {
                past.remove(0);
            }
        }
        if let Some(w) = &self.world
            && !self.books.is_empty()
        {
            self.world_past.push(w.prices.clone());
            if self.world_past.len() > ECO_KEPT {
                self.world_past.remove(0);
            }
        }
    }
}
