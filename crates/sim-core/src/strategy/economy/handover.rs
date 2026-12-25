//! Provinces that change hands take their buildings, their people and their part of the
//! country's trade with them.
use super::*;

/// Move a part, in millionths, out of one figure into another.
fn cut(from: &mut i64, to: &mut i64, part: i64) {
    let moved = eco_part(*from, part, 1_000_000);
    *from -= moved;
    *to += moved;
}
impl EcoLand {
    /// A country that begins with nothing but the ways of the one it comes from.
    fn heir(&self, code: &str) -> Self {
        Self {
            market: code.into(),
            treasury: 0,
            growth: EcoGrowth::default(),
            pays: 1000,
            pool: 0,
            invest: 0,
            sent_home: 0,
            arrived: 0,
            abroad: 0,
            exports: vec![0; ECO_GOODS],
            imports: vec![0; ECO_GOODS],
            duties: BTreeMap::new(),
            border: EcoBorder::default(),
            weather: EcoWeather::default(),
            stores: BTreeMap::new(),
            near: vec![],
            issued: 0,
            flows: EcoFlows::default(),
            last: EcoFlows::default(),
            queue: vec![],
            centres: 0,
            at_work: 0,
            elders: BTreeMap::new(),
            ..self.clone()
        }
    }
}
impl EcoState {
    /// Give a province to another country, new or old. People, buildings and savings stay
    /// where they are; the last province takes the purses of its country along.
    pub fn hand_over(&mut self, place: &str, to: &str) {
        let Ok(at) = self.places.binary_search_by(|p| p.id.as_str().cmp(place)) else {
            return;
        };
        let from = std::mem::replace(&mut self.places[at].land, to.into());
        if from == to {
            return;
        }
        let Some(mut old) = self.lands.remove(&from) else {
            return;
        };
        let mut new = self.lands.remove(to).unwrap_or_else(|| old.heir(to));
        if let Err(i) = self.markets.binary_search_by(|m| m.id.cmp(&new.market)) {
            let known = self.markets.iter().find(|m| m.id == old.market);
            let mut market = known.expect("the market of a country").clone();
            market.id.clone_from(&new.market);
            market.till = 0;
            self.markets.insert(i, market);
        }
        let last = !self.places.iter().any(|p| p.land == from);
        let part = if last {
            1_000_000
        } else {
            old.elders.get(place).copied().unwrap_or(0)
        };
        for (a, b) in old.flows.figures().into_iter().zip(new.flows.figures()) {
            cut(a, b, part);
        }
        let goods = old.exports.iter_mut().zip(&mut new.exports);
        for (a, b) in goods.chain(old.imports.iter_mut().zip(&mut new.imports)) {
            cut(a, b, part);
        }
        cut(&mut old.sent_home, &mut new.sent_home, part);
        cut(&mut old.invest, &mut new.invest, part);
        // Half of the savings for building stand behind sites and lenders of the province.
        cut(
            &mut old.pool,
            &mut new.pool,
            if last { part } else { part / 2 },
        );
        if last {
            cut(&mut old.treasury, &mut new.treasury, part);
            cut(&mut old.arrived, &mut new.arrived, part);
        }
        let (gone, kept) = std::mem::take(&mut old.queue)
            .into_iter()
            .partition(|q| q.place == place);
        old.queue = kept;
        new.queue.extend::<Vec<_>>(gone);
        self.lands.insert(from.clone(), old);
        self.lands.insert(to.into(), new);
        self.count_homes(&from);
        self.count_homes(to);
        self.count_centres();
    }
    /// Which part of a country's people live in each of its provinces, in millionths.
    pub fn count_homes(&mut self, land: &str) {
        let homes: Vec<(String, i64)> = self
            .places_of(land)
            .map(|p| (p.id.clone(), self.people.people(&p.id)))
            .collect();
        let all = homes.iter().map(|h| h.1).sum::<i64>().max(1);
        if let Some(l) = self.lands.get_mut(land) {
            l.elders = homes
                .into_iter()
                .map(|(id, n)| (id, eco_part(n, 1_000_000, all)))
                .collect();
        }
    }
    /// Take over how many people the campaign counts in a province, how many of them can work
    /// and how well they are schooled. Newcomers look for work first.
    pub fn count_people(&mut self, place: &str, people: i64, labour: i64, schooling: i64) {
        self.people.resize(place, people, labour, schooling);
        if let Ok(i) = self.places.binary_search_by(|p| p.id.as_str().cmp(place)) {
            self.places[i].schooling = schooling;
        }
    }
}
impl EcoPeople {
    pub(super) fn people(&self, place: &str) -> i64 {
        self.0.get(place).map_or(0, |h| h.people)
    }
    fn resize(&mut self, place: &str, people: i64, labour: i64, schooling: i64) {
        let Some(home) = self.0.get_mut(place) else {
            return;
        };
        home.people = people.max(1);
        home.schooling = schooling;
        let now = home.labour();
        if labour >= now {
            home.folk[eco_job::IDLE].workers += labour - now;
            return;
        }
        for f in &mut home.folk {
            f.workers = eco_part(f.workers, labour.max(0), now.max(1));
        }
    }
}
