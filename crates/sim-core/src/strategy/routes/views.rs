//! Read-only summaries of routes and power for clients.
use super::*;
use crate::strategy::views::{name, target_name};

/// How one country stands towards one passage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StraitView {
    pub strait: Strait,
    pub level: StraitLevel,
    pub grip: i32,
    /// Danger for this country's own ships.
    pub own_grip: i32,
    /// Where the danger is heading.
    pub target: i32,
    pub causes: Vec<(String, i32)>,
    pub keepers: Vec<CountryId>,
    /// Thousandths of imports and exports by [`RouteCargo`].
    pub imports: [i32; CARGOES],
    pub exports: [i32; CARGOES],
    pub reliance: i32,
}
simple_enum!(RouteAlertKind {
    Passage => "Shipping",
    Pipeline => "Pipeline",
    Power => "Power supply",
});
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RouteAlert {
    pub kind: RouteAlertKind,
    pub title: String,
    pub text: String,
    pub grave: bool,
    pub strait: Option<Strait>,
    pub line: Option<&'static str>,
}
/// Where a cargo comes from: one supplier and the way it takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnergySource {
    pub label: String,
    /// Thousandths of the imports of this cargo.
    pub share: i32,
    pub line: Option<&'static str>,
    /// Thousandths of it that arrive today.
    pub arrives: i32,
}
impl World {
    pub fn strait_view(
        &self,
        content: &Content,
        id: &CountryId,
        strait: Strait,
    ) -> Option<StraitView> {
        let s = self.strait(strait)?;
        let causes = self.strait_causes(content, strait);
        let i = strait.index();
        let ledger = self.st().routes.ledgers.get(id)?;
        Some(StraitView {
            strait,
            level: s.level(),
            grip: s.grip,
            own_grip: self.strait_grip_for(strait, id),
            target: causes.iter().map(|(_, v)| v).sum::<i32>().min(1000),
            causes,
            keepers: self.strait_keepers(strait),
            imports: std::array::from_fn(|k| ledger.imports[k][i]),
            exports: std::array::from_fn(|k| ledger.exports[k][i]),
            reliance: ledger.reliance(strait),
        })
    }
    /// Oil or gas from abroad by pipeline, then by sea through the narrowest passage.
    pub fn energy_sources(
        &self,
        content: &Content,
        id: &CountryId,
        cargo: RouteCargo,
    ) -> Vec<EnergySource> {
        let routes = &self.st().routes;
        let Some(ledger) = routes.ledgers.get(id) else {
            return vec![];
        };
        let mut out: Vec<EnergySource> = routes
            .lines()
            .filter(|(l, p)| {
                l.cargo == cargo && p.stage == PipelineStage::Open && l.customer(&id.0) > 0
            })
            .map(|(l, p)| EnergySource {
                label: format!("{}, {}", target_name(content, l.from), l.name),
                share: l.customer(&id.0),
                line: Some(l.id),
                arrives: p.flow,
            })
            .collect();
        let whole: i32 = out.iter().map(|s| s.share).sum();
        if whole > 960 {
            for s in &mut out {
                s.share = s.share * 960 / whole;
            }
        }
        let piped: i32 = out.iter().map(|s| s.share).sum();
        let sea = 1000 - piped;
        // Each passage is a slice of the sea trade; the widest slices first.
        let mut slices: Vec<(i32, Strait)> = Strait::ALL
            .iter()
            .map(|s| (ledger.imports[cargo.index()][s.index()], *s))
            .filter(|(v, _)| *v >= 15)
            .collect();
        slices.sort_by(|a, b| b.cmp(a));
        if let Some((v, s)) = slices.first() {
            out.push(EnergySource {
                label: format!("By sea through {}", s.the()),
                share: *v,
                line: None,
                arrives: {
                    let shut = (self.strait_grip_for(*s, id) - 100).max(0) * 10 / 9;
                    // Where there is a way round, most of it comes late rather than never.
                    match s {
                        Strait::Hormuz | Strait::Turkish | Strait::Danish => 1000 - shut,
                        _ => 1000 - shut * 26 / 100,
                    }
                },
            });
            if sea > *v {
                out.push(EnergySource {
                    label: "By sea, other ways".into(),
                    share: sea - v,
                    line: None,
                    arrives: 1000,
                });
            }
        } else if sea > 0 {
            out.push(EnergySource {
                label: "By sea, open ocean".into(),
                share: sea,
                line: None,
                arrives: 1000,
            });
        }
        out
    }
    /// Things about routes and power a government should act on, the gravest first.
    pub fn route_alerts(&self, content: &Content, id: &CountryId) -> Vec<RouteAlert> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        let routes = &state.routes;
        let mut out = vec![];
        for strait in Strait::ALL {
            let Some(v) = self.strait_view(content, id, *strait) else {
                continue;
            };
            let danger = v.own_grip.max(v.target.min(v.own_grip + 200));
            // Nobody needs to be told what he does himself.
            let closed_by_us = |s: &StraitState| s.closure.as_ref().is_some_and(|c| &c.by == id);
            if self.strait(*strait).is_some_and(closed_by_us) {
                continue;
            }
            if v.reliance < 80 || danger < STRAIT_THREATENED {
                continue;
            }
            let why = v
                .causes
                .iter()
                .max_by_key(|(_, n)| *n)
                .map_or(String::new(), |(t, _)| t.clone());
            out.push(RouteAlert {
                kind: RouteAlertKind::Passage,
                title: format!("{} {}", strait.label(), v.level.label().to_lowercase()),
                text: format!("{why}. {}% of your trade passes here.", f1(v.reliance)),
                grave: v.own_grip >= STRAIT_CLOSED,
                strait: Some(*strait),
                line: None,
            });
        }
        for (line, p) in routes.lines() {
            let mine = line
                .customer(&id.0)
                .max(if line.from == id.0 { line.sends } else { 0 });
            if p.stage != PipelineStage::Open || mine < 80 || p.flow >= 850 {
                continue;
            }
            let why = self
                .pipeline_causes(content, line.id)
                .into_iter()
                .next()
                .map_or_else(|| "Pressure is building up again".into(), |(t, _)| t);
            out.push(RouteAlert {
                kind: RouteAlertKind::Pipeline,
                title: format!("{}: {}% flow", line.name, f1(p.flow)),
                text: format!("{why}."),
                grave: p.flow < 400,
                strait: None,
                line: Some(line.id),
            });
        }
        if let Some(g) = routes.grids.get(id) {
            let excess = g.excess();
            if excess >= 15 {
                out.push(RouteAlert {
                    kind: RouteAlertKind::Power,
                    title: "Power cuts".into(),
                    text: format!("{}% of demand goes unmet.", f1(g.shortage)),
                    grave: excess >= 60,
                    strait: None,
                    line: None,
                });
            } else if let Some(years) = self.power_runs_out(id) {
                out.push(RouteAlert {
                    kind: RouteAlertKind::Power,
                    title: "Power supply runs short".into(),
                    text: format!(
                        "Demand passes supply in about {years} {}.",
                        if years == 1 { "year" } else { "years" }
                    ),
                    grave: false,
                    strait: None,
                    line: None,
                });
            }
        }
        out.sort_by_key(|a| !a.grave);
        out
    }
    /// Years until demand passes what stations now standing or being built can make, if
    /// that is within three.
    pub fn power_runs_out(&self, id: &CountryId) -> Option<u32> {
        let report = self.power_report(id)?;
        let grid = self.st().routes.grids.get(id)?;
        let now = self.power_demand(id, 0);
        let used_to = i64::from(grid.usual);
        (1..=3).find(|years| {
            let ahead = years * 365;
            let coming: i32 = grid
                .plants
                .iter()
                .filter(|p| p.days - p.done <= ahead)
                .map(|p| p.source.size())
                .sum();
            let demand = self.power_demand(id, ahead);
            // Utilities follow two thirds of the growth by themselves.
            let supply = report.supply() + coming + (demand - now) * 68 / 100;
            i64::from(demand) * (1000 - used_to - 10) / 1000 > i64::from(supply)
        })
    }
    /// The reasons behind extra freight and missing cargo, passage by passage, in
    /// thousandths of the imports of a cargo.
    pub fn route_losses(&self, id: &CountryId, cargo: RouteCargo) -> Vec<(String, i32)> {
        let Some(l) = self.st().routes.ledgers.get(id) else {
            return vec![];
        };
        let k = cargo.index();
        let mut out = vec![];
        if l.piped[k] > 0 {
            out.push(("Pipelines not flowing".to_string(), l.piped[k]));
        }
        let at_sea = 1000 - l.arrives[k] - l.piped[k];
        if at_sea > 0 {
            let worst = Strait::ALL
                .iter()
                .max_by_key(|s| l.imports[k][s.index()] * self.strait_grip_for(**s, id))
                .expect("strait");
            out.push((worst.label().to_string(), at_sea));
        }
        out
    }
    /// Who holds a passage, in words.
    pub fn strait_keeper_text(&self, content: &Content, strait: Strait) -> String {
        let who = self.strait_keepers(strait);
        if who.is_empty() {
            let shores: Vec<String> = strait
                .info()
                .shores
                .iter()
                .map(|c| target_name(content, c))
                .collect();
            return shores.join(", ");
        }
        who.iter()
            .map(|c| name(content, c))
            .collect::<Vec<_>>()
            .join(", ")
    }
}
