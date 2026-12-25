//! Pipelines as they run: valves, wear, war damage, new lines and transit fees.
use super::*;
use crate::strategy::views::{name, target_name};

simple_enum!(PipelineStage {
    Planned => "Planned",
    Building => "Under construction",
    Open => "In use",
});
simple_enum!(PipelineValve {
    Open => "Open",
    Half => "Half open",
    Shut => "Shut",
});
impl PipelineValve {
    pub fn lets(self) -> i32 {
        match self {
            Self::Open => 1000,
            Self::Half => 500,
            Self::Shut => 0,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PipelineState {
    pub stage: PipelineStage,
    /// Days of work done, while it is being built.
    #[serde(default)]
    pub done: u32,
    #[serde(default)]
    pub paid: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub builder: Option<CountryId>,
    /// Thousandths of its capacity that arrive.
    pub flow: i32,
    /// Hands on a valve that is not fully open, by country code.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub valves: BTreeMap<String, PipelineValve>,
    /// Thousandths of the line out of use until it is repaired.
    #[serde(default)]
    pub damage: i32,
    /// A quarrel over fees holds back half the flow until this day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dispute: Option<CampaignDay>,
    /// How far customers have found other sellers, 0 through 650.
    #[serde(default)]
    pub adapted: i32,
    /// Opened during the campaign: its fees and deliveries come on top of 2000.
    #[serde(default)]
    pub fresh: bool,
}
/// What pipelines bring to, or carry from, one country.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PipeShare {
    /// Thousandths that normally go by pipe.
    pub usual: i32,
    /// Thousandths that should have arrived and did not.
    pub missing: i32,
}
impl RouteState {
    /// Known lines with their state, in table order.
    pub fn lines(&self) -> impl Iterator<Item = (&'static PipelineLine, &PipelineState)> {
        PIPELINES
            .iter()
            .filter_map(|l| Some((l, self.pipelines.get(l.id)?)))
    }
    pub(super) fn sumed_flow(&self) -> i32 {
        self.pipelines.get("sumed").map_or(0, |p| p.flow)
    }
    /// Pipeline imports and exports of one country and cargo.
    pub fn pipe_shares(&self, id: &CountryId, cargo: RouteCargo) -> (PipeShare, PipeShare) {
        let (mut fed, mut sent) = (PipeShare::default(), PipeShare::default());
        let mut spare = (0, 0);
        for (line, p) in self.lines().filter(|(l, _)| l.cargo == cargo) {
            if p.stage != PipelineStage::Open {
                continue;
            }
            let lack = (1000 - p.flow) * (1000 - p.adapted) / 1000;
            let brings = line.customer(&id.0);
            fed.usual += brings;
            fed.missing += brings * lack / 1000;
            let sends = if line.from == id.0 { line.sends } else { 0 };
            sent.usual += sends;
            // A lost customer is harder to replace than a lost supplier.
            sent.missing += sends * (1000 - p.flow) / 1000 * (1000 - p.adapted / 2) / 1000;
            if p.fresh {
                spare.0 += brings * p.flow / 1000 * 6 / 10;
                spare.1 += sends * p.flow / 1000 * 6 / 10;
            }
        }
        fed.usual = fed.usual.min(960);
        sent.usual = sent.usual.min(1000);
        // A second line carries what the first one cannot.
        fed.missing = (fed.missing - spare.0).clamp(0, 960);
        sent.missing = (sent.missing - spare.1).clamp(0, 960);
        (fed, sent)
    }
    pub(super) fn opening_pipelines() -> BTreeMap<String, PipelineState> {
        PIPELINES
            .iter()
            .map(|l| {
                let (stage, done, flow) = match l.opening {
                    PipelineOpening::Open => (PipelineStage::Open, l.days, 1000),
                    PipelineOpening::Building(p) => (PipelineStage::Building, l.days * p / 100, 0),
                    PipelineOpening::Idea => (PipelineStage::Planned, 0, 0),
                };
                (
                    l.id.to_string(),
                    PipelineState {
                        stage,
                        done,
                        paid: 0,
                        builder: None,
                        flow,
                        valves: BTreeMap::new(),
                        damage: 0,
                        dispute: None,
                        adapted: 0,
                        fresh: false,
                    },
                )
            })
            .collect()
    }
}
impl World {
    /// The government that can touch a valve in this country, if a power rules there.
    pub fn pipeline_hand(&self, code: &str) -> Option<CountryId> {
        let id = CountryId(code.into());
        if self.st().nations.contains_key(&id) {
            return Some(id);
        }
        if let Some((owner, _)) = self.holder_of(code) {
            return Some(owner);
        }
        let m = self.st().minors.get(code)?;
        let owner = m.sphere.clone()?;
        (m.influence.get(&owner).copied().unwrap_or(0) >= 80).then_some(owner)
    }
    /// Why a line carries less than it could, with the thousandths lost to each reason.
    pub fn pipeline_causes(&self, content: &Content, line: &str) -> Vec<(String, i32)> {
        let Some(p) = self.st().routes.pipelines.get(line) else {
            return vec![];
        };
        let mut out = vec![];
        for (code, v) in &p.valves {
            if *v != PipelineValve::Open {
                let who = target_name(content, code);
                let does = if *v == PipelineValve::Half {
                    "holds back half"
                } else {
                    "has shut the valve"
                };
                out.push((format!("{who} {does}"), 1000 - v.lets()));
            }
        }
        if p.damage > 0 {
            out.push(("Damaged, repairs under way".into(), p.damage));
        }
        if p.dispute.is_some_and(|d| d > self.day) {
            out.push(("Dispute over transit fees".into(), 500));
        }
        out
    }
    pub(super) fn pipelines_daily(&mut self, content: &Content) {
        let day = self.day;
        let mut opened = vec![];
        for line in PIPELINES {
            let lost = self
                .pipeline_causes(content, line.id)
                .iter()
                .fold(1000, |left, (_, v)| left * (1000 - v) / 1000);
            let Some(p) = self.st_mut().routes.pipelines.get_mut(line.id) else {
                continue;
            };
            match p.stage {
                PipelineStage::Planned => continue,
                PipelineStage::Building => {
                    p.done += 1;
                    if p.done >= line.days {
                        p.stage = PipelineStage::Open;
                        p.fresh = true;
                        p.adapted = 0;
                        opened.push(line);
                    }
                    continue;
                }
                PipelineStage::Open => {}
            }
            let gap = lost - p.flow;
            // Pressure falls within days and takes a month to build up again. A new
            // line fills slowly.
            p.flow += if gap < 0 {
                (gap / 8 - 1).max(gap)
            } else {
                (gap / 25 + 1).min(gap)
            };
            p.damage = (p.damage - 7).max(0);
            if p.dispute.is_some_and(|d| d <= day) {
                p.dispute = None;
            }
        }
        for line in opened {
            let text = format!("The {} pipeline is open.", line.name);
            let hands: Vec<CountryId> = line
                .hands()
                .map(|c| CountryId(c.into()))
                .filter(|c| self.st().nations.contains_key(c))
                .collect();
            let refs: Vec<&CountryId> = hands.iter().collect();
            self.world_news(&refs, &text);
            for a in &hands {
                for b in hands.iter().filter(|b| *b > a) {
                    self.st_mut().shift_opinion(a, b, 4);
                }
            }
        }
    }
    pub(super) fn pipelines_monthly(&mut self, content: &Content) {
        let rebels = self.rebel_provinces();
        for line in PIPELINES {
            let Some(p) = self.st().routes.pipelines.get(line.id).cloned() else {
                continue;
            };
            if p.stage != PipelineStage::Open {
                continue;
            }
            // Customers look elsewhere while a line stands idle, and come back slowly.
            let step = if p.flow < 700 { 22 } else { -12 };
            self.st_mut()
                .routes
                .pipelines
                .get_mut(line.id)
                .expect("line")
                .adapted = (p.adapted + step).clamp(0, 650);
            self.pay_transit(line, &p);
            if p.damage > 0 || p.dispute.is_some() {
                continue;
            }
            self.pipeline_trouble(content, line, &rebels);
        }
    }
    /// Fees above or below those the opening budgets already count.
    fn pay_transit(&mut self, line: &PipelineLine, p: &PipelineState) {
        if line.fee == 0 {
            return;
        }
        let before = if p.fresh { 0 } else { 1000 };
        let due = line.fee * i64::from(p.flow - before) / 1000 / 12;
        for code in line.through {
            let id = CountryId((*code).into());
            if self.st().nations.contains_key(&id) {
                if due > 0 {
                    self.strategy_receive(&id, due, "Pipeline transit fees");
                } else if due < 0 {
                    self.strategy_spend(&id, Account::External, -due, "Lost pipeline fees", false);
                }
            }
        }
    }
    /// War, rebellion and bad neighbours: rare, and never on every line at once.
    fn pipeline_trouble(
        &mut self,
        content: &Content,
        line: &'static PipelineLine,
        rebels: &BTreeMap<String, i32>,
    ) {
        let state = self.st();
        let supplier = CountryId(line.from.into());
        let mut danger = 0;
        for code in std::iter::once(&line.from).chain(line.through) {
            let id = CountryId((*code).into());
            if state.nations.contains_key(&id) {
                let ground = self.occupied_provinces();
                let fought = ground
                    .keys()
                    .any(|p| state.province_holder(p) == Some(code));
                let risen = rebels
                    .keys()
                    .any(|p| state.province_holder(p) == Some(code));
                danger += i32::from(fought) * 120 + i32::from(risen) * 45;
            } else if let Some(m) = state.minors.get(*code) {
                danger += (25 - m.stability).max(0) * 2;
            }
        }
        if self.roll(&format!("sabotage:{}", line.id), 1000) < danger {
            let harm = 400 + self.roll(&format!("harm:{}", line.id), 500);
            let p = self
                .st_mut()
                .routes
                .pipelines
                .get_mut(line.id)
                .expect("line");
            p.damage = harm;
            self.pipeline_news(
                None,
                line,
                &format!(
                    "The {} pipeline has been blown up. Repairs will take months.",
                    line.name
                ),
            );
            return;
        }
        // A quarrel over fees needs a power at each end and a cold relationship.
        for code in line.through {
            let id = CountryId((*code).into());
            if !self.st().nations.contains_key(&id) || !self.st().nations.contains_key(&supplier) {
                continue;
            }
            let cold = -self.st().opinion(&supplier, &id) - 25;
            if cold > 0
                && self.roll(&format!("fees:{}:{code}", line.id), 1000) < (cold / 3 + 2).min(18)
            {
                let days = 14 + self.roll(&format!("fee-days:{}", line.id), 40) as u32;
                let until = CampaignDay::new(self.day.units() + days);
                self.st_mut()
                    .routes
                    .pipelines
                    .get_mut(line.id)
                    .expect("line")
                    .dispute = Some(until);
                self.incident(&supplier, &id, "Dispute over transit fees", -6);
                let text = format!(
                    "{} and {} dispute transit fees. The {} pipeline runs at half capacity.",
                    name(content, &supplier),
                    name(content, &id),
                    line.name
                );
                self.pipeline_news(None, line, &text);
                return;
            }
        }
    }
    pub(super) fn pipeline_news(
        &mut self,
        by: Option<&CountryId>,
        line: &PipelineLine,
        text: &str,
    ) {
        let hands: Vec<CountryId> = line
            .hands()
            .map(|c| CountryId(c.into()))
            .filter(|c| self.st().nations.contains_key(c))
            .collect();
        let mut refs: Vec<&CountryId> = hands.iter().collect();
        refs.extend(by.filter(|b| !hands.contains(b)));
        self.world_news(&refs, text);
    }
    /// Thousandths of a country's oil and gas imports that another one could stop
    /// today, by valve or by closing a passage. Rivals weigh it in a crisis.
    pub fn energy_leverage(&self, who: &CountryId, over: &CountryId) -> i32 {
        let Some(state) = &self.strategy else {
            return 0;
        };
        let routes = &state.routes;
        let mut best = 0;
        for cargo in [RouteCargo::Gas, RouteCargo::Oil] {
            let piped: i32 = routes
                .lines()
                .filter(|(l, p)| l.cargo == cargo && p.stage == PipelineStage::Open)
                .filter(|(l, _)| {
                    std::iter::once(&l.from)
                        .chain(l.through)
                        .any(|c| self.pipeline_hand(c).as_ref() == Some(who))
                })
                .map(|(l, p)| l.customer(&over.0) * (1000 - p.adapted) / 1000)
                .sum();
            let by_sea: i32 = Strait::ALL
                .iter()
                .filter(|s| self.strait_keepers(**s).contains(who))
                .map(|s| {
                    routes
                        .ledgers
                        .get(over)
                        .map_or(0, |l| l.imports[cargo.index()][s.index()] / 2)
                })
                .max()
                .unwrap_or(0);
            best = best.max(piped.min(1000).max(by_sea));
        }
        best
    }
}
/// What a crisis over fuel and passage can ask for, and what giving way does.
impl World {
    pub(in crate::strategy) fn passage_denied(
        &self,
        id: &CountryId,
        by: &CountryId,
        strait: Strait,
    ) -> bool {
        let Some(s) = self.strait(strait) else {
            return false;
        };
        (s.closure.as_ref().is_some_and(|c| &c.by == by)
            || s.bars.iter().any(|b| &b.by == by && &b.against == id))
            && !s.passes.contains_key(id)
            && self.st().routes.reliance(id, strait) >= 60
    }
    pub(in crate::strategy) fn force_passage(
        &mut self,
        content: &Content,
        winner: &CountryId,
        by: &CountryId,
        strait: Strait,
        full: bool,
    ) {
        let until = CampaignDay::new(self.day.units() + 720);
        let s = &mut self.st_mut().routes.straits[strait.index()];
        s.bars.retain(|b| !(&b.by == by && &b.against == winner));
        if full && s.closure.as_ref().is_some_and(|c| &c.by == by) {
            s.closure = None;
        } else if s.closure.is_some() {
            s.passes.insert(winner.clone(), until);
        }
        let text = format!(
            "{} lets ships through {} again.",
            name(content, by),
            strait.the()
        );
        self.world_news(&[winner, by], &text);
    }
    /// Thousandths of a country's oil or gas that another one's valves hold back.
    pub fn fuel_held_back(&self, id: &CountryId, by: &CountryId) -> i32 {
        self.st()
            .routes
            .lines()
            .filter(|(l, p)| {
                self.valve_codes(by, l)
                    .iter()
                    .any(|c| p.valves.contains_key(*c))
            })
            .map(|(l, _)| l.customer(&id.0))
            .sum()
    }
    pub(in crate::strategy) fn force_valves(&mut self, id: &CountryId, by: &CountryId, full: bool) {
        for line in PIPELINES.iter().filter(|l| l.customer(&id.0) > 0) {
            for code in self.valve_codes(by, line) {
                let p = self.st_mut().routes.pipelines.get_mut(line.id);
                let Some(p) = p else { continue };
                if full {
                    p.valves.remove(code);
                } else if let Some(v) = p.valves.get_mut(code) {
                    *v = PipelineValve::Half;
                }
            }
        }
    }
}
