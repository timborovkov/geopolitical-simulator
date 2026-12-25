//! Energy and trade routes: narrow seas, pipelines and the power supply at home.
//!
//! The market of [`super::industry`] stays the authority on prices and deliveries. This
//! module tells it how much of each cargo reaches a country, what detours add to
//! freight, and how much industry the power stations can run. Every effect builds up
//! over weeks or months. Numbers are AUTHORED GAME VALUES; facts have their sources in
//! docs/energy-and-routes.md.
use super::*;

mod grid;
mod lines;
mod network;
mod orders;
mod pipelines;
mod plants;
mod routes_ai;
mod straits;
mod views;
pub use grid::*;
pub use lines::*;
pub use network::*;
pub use orders::*;
pub use pipelines::*;
pub use plants::*;
pub use straits::*;
pub use views::*;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct RouteState {
    /// One entry for each [`Strait`], in order. Empty before the first day.
    pub straits: Vec<StraitState>,
    pub pipelines: BTreeMap<String, PipelineState>,
    pub ledgers: BTreeMap<CountryId, RouteLedger>,
    /// Thousandths of the smaller states' sales that cannot leave port, by cargo.
    pub stranded: [i32; CARGOES],
    pub grids: BTreeMap<CountryId, EnergyGrid>,
}
impl RouteState {
    pub fn is_empty(&self) -> bool {
        self.straits.is_empty()
    }
    /// How much a country leans on a passage, in thousandths.
    pub fn reliance(&self, id: &CountryId, strait: Strait) -> i32 {
        self.ledgers.get(id).map_or(0, |l| l.reliance(strait))
    }
}
/// What the market needs to know about one country's routes and power stations.
#[derive(Clone, Copy, Debug)]
pub(in crate::strategy) struct RouteEffects {
    /// Thousandths of deliveries and of sales that get through, by good.
    pub inward: [i64; GOODS],
    pub outward: [i64; GOODS],
    /// Percent added to freight.
    pub freight: i32,
    /// Thousandths of normal output the power supply allows.
    pub power: i64,
    /// Yearly need for fuel above or below the ordinary, in millions.
    pub fuel: [i64; GOODS],
}
impl World {
    /// Thousandths of deliveries and of sales that get past straits and through pipelines, by good.
    pub(in crate::strategy) fn route_lanes(&self, id: &CountryId) -> ([i64; GOODS], [i64; GOODS]) {
        let ledger = self.st().routes.ledgers.get(id);
        let by_good = |pick: fn(&RouteLedger) -> &[i32; CARGOES]| {
            std::array::from_fn(|k| match (RouteCargo::of(Good::ALL[k]), ledger) {
                (Some(cargo), Some(l)) => i64::from(pick(l)[cargo.index()]),
                _ => 1000,
            })
        };
        (by_good(|l| &l.arrives), by_good(|l| &l.leaves))
    }
    pub(in crate::strategy) fn route_effects(
        &self,
        content: &Content,
        id: &CountryId,
    ) -> RouteEffects {
        let routes = &self.st().routes;
        let (inward, outward) = self.route_lanes(id);
        RouteEffects {
            inward,
            outward,
            freight: routes.ledgers.get(id).map_or(0, |l| l.freight),
            power: routes
                .grids
                .get(id)
                .map_or(1000, EnergyGrid::industry_power),
            fuel: self.grid_fuel(content, id),
        }
    }
    /// Thousandths of the smaller states' output of each good kept off the market.
    pub(in crate::strategy) fn route_shortfall(&self) -> [i64; GOODS] {
        let stranded = &self.st().routes.stranded;
        std::array::from_fn(|k| {
            RouteCargo::of(Good::ALL[k]).map_or(0, |c| i64::from(stranded[c.index()]))
        })
    }
    /// The opening tables, for a new campaign or one saved before routes existed.
    pub(crate) fn open_routes(&mut self, content: &Content) {
        if self.strategy.is_none() {
            return;
        }
        let ids: Vec<CountryId> = self.st().nations.keys().cloned().collect();
        let straits = Strait::ALL
            .iter()
            .map(|s| StraitState {
                piracy: s.info().usual,
                grip: s.info().usual,
                ..StraitState::default()
            })
            .collect();
        self.st_mut().routes = RouteState {
            straits,
            pipelines: RouteState::opening_pipelines(),
            ..RouteState::default()
        };
        self.open_grids(&ids);
        self.refresh_routes(content);
    }
    fn refresh_routes(&mut self, content: &Content) {
        let net = self.route_net(content);
        let ids: Vec<CountryId> = self.st().nations.keys().cloned().collect();
        let ledgers = ids
            .iter()
            .map(|id| (id.clone(), self.route_ledger(content, &net, id)))
            .collect();
        let stranded = self.route_stranded(&net);
        let routes = &mut self.st_mut().routes;
        routes.ledgers = ledgers;
        routes.stranded = stranded;
    }
    pub(super) fn routes_daily(&mut self, content: &Content) {
        if self.st().routes.is_empty() {
            self.open_routes(content);
        }
        self.straits_daily(content);
        self.pipelines_daily(content);
        self.grids_daily(content);
        if self.day.units().is_multiple_of(7) {
            self.refresh_routes(content);
        }
    }
    pub(super) fn routes_monthly(&mut self, content: &Content) {
        if self.st().routes.is_empty() {
            return;
        }
        self.straits_monthly(content);
        self.pipelines_monthly(content);
        self.grids_monthly();
    }
    pub(super) fn routes_validate(&self) -> Result<(), String> {
        let state = self.st();
        let r = &state.routes;
        if r.is_empty() {
            return Ok(());
        }
        let fail = |what: &str| Err(format!("Invalid routes: {what}"));
        let known = |id: &CountryId| state.nations.contains_key(id);
        let share = |v: &i32| (0..=1000).contains(v);
        if r.straits.len() != STRAITS {
            return fail("straits");
        }
        for (s, info) in r.straits.iter().zip(Strait::ALL) {
            if !share(&s.grip)
                || !share(&s.mines)
                || !share(&s.piracy)
                || s.closure
                    .as_ref()
                    .is_some_and(|c| !known(&c.by) || !info.can_close())
                || s.bars.iter().any(|b| !known(&b.by) || !known(&b.against))
                || !s
                    .passes
                    .keys()
                    .chain(&s.escorts)
                    .chain(&s.sweepers)
                    .all(known)
            {
                return fail(info.label());
            }
        }
        for (id, p) in &r.pipelines {
            let Some(line) = pipeline_line(id) else {
                return fail(id);
            };
            if !share(&p.flow)
                || !share(&p.damage)
                || !(0..=650).contains(&p.adapted)
                || p.done > line.days
                || p.paid < 0
                || p.builder.as_ref().is_some_and(|b| !known(b))
                || !p.valves.keys().all(|c| line.touches(c))
            {
                return fail(id);
            }
        }
        for (id, l) in &r.ledgers {
            let rows = l.imports.iter().chain(&l.exports).flatten();
            if !known(id)
                || !rows
                    .chain(&l.arrives)
                    .chain(&l.leaves)
                    .chain(&l.piped)
                    .all(share)
                || !(0..=60).contains(&l.freight)
            {
                return fail(&id.0);
            }
        }
        if !r.stranded.iter().all(share) {
            return fail("stranded cargo");
        }
        self.grids_validate()
    }
}
