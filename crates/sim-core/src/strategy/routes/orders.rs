//! Orders about passages, pipelines and power stations.
use super::*;
use crate::strategy::views::{money_text, name, target_name};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RouteOrder {
    /// Obstruct a passage on your shore for everybody.
    Obstruct {
        strait: Strait,
        measure: StraitMeasure,
    },
    Reopen {
        strait: Strait,
    },
    /// Refuse the ships of one country, or let them through again.
    Bar {
        strait: Strait,
        target: CountryId,
        on: bool,
    },
    /// Send warships along with your own ships, or call them home.
    Escort {
        strait: Strait,
        on: bool,
    },
    /// Sweep mines, or stop.
    Sweep {
        strait: Strait,
        on: bool,
    },
    /// Pay the government on the shore for a year of free passage.
    Bargain {
        strait: Strait,
    },
    LayPipeline {
        line: String,
    },
    DropPipeline {
        line: String,
    },
    Valve {
        line: String,
        setting: PipelineValve,
    },
    /// Pay to end a quarrel over fees.
    SettleFees {
        line: String,
    },
    /// Pay for faster repairs.
    Repair {
        line: String,
    },
    BuildPlant {
        source: PowerSource,
        province: String,
    },
    ScrapPlant {
        plant: u64,
    },
    Ration {
        priority: PowerPriority,
    },
}
/// Days a bargain over passage lasts.
pub const PASS_DAYS: u32 = 360;
/// Naval strength needed to escort ships and to sweep mines.
pub const ESCORT_NAVY: i32 = 12;

impl World {
    fn line_of(&self, id: &str) -> Result<(&'static PipelineLine, &PipelineState), String> {
        let line = pipeline_line(id).ok_or("Unknown pipeline.")?;
        let state = self
            .st()
            .routes
            .pipelines
            .get(id)
            .ok_or("Unknown pipeline.")?;
        Ok((line, state))
    }
    /// Other powers that a closed passage would hurt, the worst hit first.
    pub fn strait_victims(&self, by: &CountryId, strait: Strait) -> Vec<(CountryId, i32)> {
        let mut out: Vec<(CountryId, i32)> = self
            .st()
            .routes
            .ledgers
            .iter()
            .filter(|(id, _)| *id != by)
            .map(|(id, l)| (id.clone(), l.reliance(strait)))
            .filter(|(_, v)| *v >= 40)
            .collect();
        out.sort_by(|a, b| (b.1, &a.0).cmp(&(a.1, &b.0)));
        out
    }
    /// Infamy of a measure today, with its reasons.
    pub fn obstruction_infamy(
        &self,
        id: &CountryId,
        strait: Strait,
        measure: StraitMeasure,
    ) -> Vec<(String, i32)> {
        let base = measure.infamy();
        let mut out = vec![(measure.label().to_string(), base)];
        let mut sum = base;
        if strait.own_treaty() && measure != StraitMeasure::Search {
            out.push(("Breaks the treaty of the passage".into(), 5));
            sum += 5;
        }
        if self.st().wars_of(id).next().is_some() {
            out.push(("You are at war".into(), -(sum / 2)));
        }
        out
    }
    fn keeps(&self, content: &Content, id: &CountryId, strait: Strait) -> Result<(), String> {
        if !strait.can_close() {
            return Err("Open ocean. Nobody can close it.".into());
        }
        if !self.strait_keepers(strait).contains(id) {
            let shores: Vec<String> = strait
                .info()
                .shores
                .iter()
                .map(|c| target_name(content, c))
                .collect();
            return Err(format!(
                "Only governments on its shores can: {}.",
                shores.join(", ")
            ));
        }
        Ok(())
    }
    /// What another government on the line thinks of a new pipeline.
    pub fn pipeline_opinion(
        &self,
        content: &Content,
        id: &CountryId,
        line: &PipelineLine,
        code: &str,
    ) -> Acceptance {
        let state = self.st();
        let mut a = Acceptance::default();
        let other = CountryId(code.into());
        a.add(
            "Work, fees and fuel",
            if line.crosses(code) { 14 } else { 18 },
        );
        if state.nations.contains_key(&other) {
            a.add("What they think of you", state.opinion(id, &other) / 4);
            a.add("Their trust in you", self.trust(&other, id) / 5);
            if state.at_war(id, &other) {
                a.add("You are at war", -200);
            }
            if state.has_pact(id, &other, Pact::Sanctions) {
                a.add("Sanctions between you", -30);
            }
            a.add("Fear of your infamy", -(self.infamy(id) / 5));
            // Customers do not like to hang on one supplier.
            let supplier = CountryId(line.from.into());
            let hold = self.energy_leverage(&supplier, &other);
            if line.customer(code) > 0 && supplier != other {
                a.add("Already leaning on this supplier", -(hold / 60));
                if state.nations.contains_key(&supplier) && supplier != *id {
                    a.add(
                        "What they think of the supplier",
                        state.opinion(&other, &supplier) / 5,
                    );
                }
            }
        } else if let Some(m) = state.minors.get(code) {
            a.add(
                "Your influence there",
                m.influence.get(id).copied().unwrap_or(0) / 3,
            );
            if let Some(owner) = m.sphere.as_ref().filter(|o| *o != id) {
                a.add(
                    format!("{} has the say there", name(content, owner)),
                    state.opinion(id, owner) / 3 - 10,
                );
            }
            a.add("Too unsettled to build in", (m.stability - 30).min(0));
        }
        a
    }
    fn pipeline_parties(&self, id: &CountryId, line: &PipelineLine) -> Vec<&'static str> {
        line.hands()
            .filter(|c| *c != id.0 && self.pipeline_hand(c).as_ref() != Some(id))
            .filter(|c| line.from == *c || line.crosses(c) || line.customer(c) >= 200)
            .collect()
    }
    pub(in crate::strategy) fn route_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &RouteOrder,
    ) -> Result<Quote, String> {
        let state = self.st();
        let mut q = Quote::default();
        if state.routes.is_empty() {
            return Err("Wait a day: the harbour offices are still opening.".into());
        }
        let navy = |why: &str| {
            let n = self.nation(actor).navy;
            if n < ESCORT_NAVY {
                Err(format!(
                    "You need {ESCORT_NAVY} naval strength to {why}. You have {n}."
                ))
            } else {
                Ok(())
            }
        };
        match order {
            RouteOrder::Obstruct { strait, measure } => {
                self.keeps(content, actor, *strait)?;
                let s = &state.routes.straits[strait.index()];
                if s.closure
                    .as_ref()
                    .is_some_and(|c| c.measure == *measure && &c.by == actor)
                {
                    return Err("That is what you are doing already.".into());
                }
                if let Some(c) = s.closure.as_ref().filter(|c| &c.by != actor) {
                    return Err(format!("{} already obstructs it.", name(content, &c.by)));
                }
                if *measure == StraitMeasure::Mine {
                    if strait.info().canal {
                        return Err("Mines would wreck your own canal. Close it instead.".into());
                    }
                    if self.nation(actor).navy < 4 {
                        return Err("You have no ships to lay mines with.".into());
                    }
                }
                q.influence = if *measure == StraitMeasure::Search {
                    10
                } else {
                    20
                };
                q.lines.push(measure.about().into());
                for (why, v) in self.obstruction_infamy(actor, *strait, *measure) {
                    q.lines.push(format!(
                        "{}{} infamy: {why}",
                        if v < 0 { "−" } else { "+" },
                        v.abs()
                    ));
                }
                let victims = self.strait_victims(actor, *strait);
                for (id, share) in victims.iter().take(4) {
                    q.lines.push(format!(
                        "{} leans on it: {}%",
                        name(content, id),
                        f1(*share)
                    ));
                }
                if *measure != StraitMeasure::Search && !victims.is_empty() {
                    q.lines
                        .push("Everyone who leans on it gains a reason for war against you".into());
                }
                let own = state.routes.reliance(actor, *strait);
                if own >= 40 && *measure == StraitMeasure::Mine {
                    q.lines
                        .push(format!("Your own trade leans on it too: {}%", f1(own)));
                }
                if strait.info().canal {
                    q.lines.push(format!(
                        "You lose tolls worth {} a year",
                        money_text(self.canal_tolls(content, *strait))
                    ));
                }
                q.lines.push(strait.info().law.into());
            }
            RouteOrder::Reopen { strait } => {
                let s = &state.routes.straits[strait.index()];
                if s.closure.as_ref().is_none_or(|c| &c.by != actor) {
                    return Err("You are not obstructing this passage.".into());
                }
                q.lines.push("Ships return over a month or two".into());
                if s.mines > 0 {
                    q.lines
                        .push("The mines stay until somebody sweeps them".into());
                }
            }
            RouteOrder::Bar { strait, target, on } => {
                self.keeps(content, actor, *strait)?;
                if target == actor || !state.nations.contains_key(target) {
                    return Err("Choose another power.".into());
                }
                let barred = state.routes.straits[strait.index()]
                    .bars
                    .iter()
                    .any(|b| &b.by == actor && &b.against == target);
                if barred == *on {
                    return Err(if *on {
                        "Their ships are already refused."
                    } else {
                        "Their ships already pass."
                    }
                    .into());
                }
                let them = name(content, target);
                if *on {
                    q.influence = 10;
                    let share = state.routes.reliance(target, *strait);
                    q.lines
                        .push(format!("{them} leans on this passage: {}%", f1(share)));
                    if state.at_war(actor, target) && !strait.info().canal {
                        q.lines
                            .push("Allowed against an enemy in war: no infamy".into());
                    } else {
                        q.lines.push(format!(
                            "+{} infamy",
                            self.bar_infamy(actor, target, *strait)
                        ));
                        q.lines
                            .push(format!("−15 opinion, and {them} gains a reason for war"));
                    }
                    q.lines.push(strait.info().law.into());
                } else {
                    q.lines
                        .push(format!("Ships of {them} pass again. +4 opinion"));
                }
            }
            RouteOrder::Escort { strait, on } => {
                let s = &state.routes.straits[strait.index()];
                if s.escorts.contains(actor) == *on {
                    return Err(if *on {
                        "Your warships are already there."
                    } else {
                        "You have no escorts there."
                    }
                    .into());
                }
                if *on {
                    navy("escort merchant ships")?;
                    if s.grip < 60 {
                        return Err("The passage is safe. Your ships need no escort.".into());
                    }
                    if s.escorts.len() + s.sweepers.len() >= 8 {
                        return Err("There are too many warships in these waters already.".into());
                    }
                    let help = if strait.info().canal { 15 } else { 45 };
                    q.lines.push(format!("Danger for your ships −{help}%"));
                    q.lines.push(format!(
                        "Costs {} a month",
                        money_text(self.escort_cost(content, actor))
                    ));
                    if let Some(c) = s.closure.as_ref().filter(|c| &c.by != actor) {
                        q.lines.push(format!(
                            "{} will take it badly: −8 opinion",
                            name(content, &c.by)
                        ));
                    }
                } else {
                    q.lines
                        .push("The warships come home and the costs end".into());
                }
            }
            RouteOrder::Sweep { strait, on } => {
                let s = &state.routes.straits[strait.index()];
                if s.sweepers.contains(actor) == *on {
                    return Err(if *on {
                        "Your minesweepers are already at work."
                    } else {
                        "You have no minesweepers there."
                    }
                    .into());
                }
                if *on {
                    navy("sweep mines")?;
                    if s.mines == 0 {
                        return Err("There are no mines here.".into());
                    }
                    if s.closure.as_ref().is_some_and(|c| {
                        c.measure == StraitMeasure::Mine
                            && !state.at_war(actor, &c.by)
                            && &c.by != actor
                    }) {
                        return Err(
                            "The minefield is guarded. Clearing it now would mean war.".into()
                        );
                    }
                    let days = s.mines / (8 + 7 * s.sweepers.len() as i32) + 1;
                    q.days = Some(days as u32);
                    q.lines.push(format!(
                        "Costs {} a month",
                        money_text(self.escort_cost(content, actor))
                    ));
                } else {
                    q.lines.push("The minesweepers come home".into());
                }
            }
            RouteOrder::Bargain { strait } => {
                let s = &state.routes.straits[strait.index()];
                let keeper = s
                    .closure
                    .as_ref()
                    .map(|c| c.by.clone())
                    .or_else(|| {
                        s.bars
                            .iter()
                            .find(|b| &b.against == actor)
                            .map(|b| b.by.clone())
                    })
                    .ok_or("Nobody is holding your ships up.")?;
                if &keeper == actor {
                    return Err("You are the one who closed it.".into());
                }
                if s.passes.contains_key(actor) {
                    return Err("Your ships already have leave to pass.".into());
                }
                if state.at_war(actor, &keeper) {
                    return Err(format!("You are at war with {}.", name(content, &keeper)));
                }
                q.influence = 15;
                // A fee the one who holds the passage finds handsome, not a ransom.
                let fee = self
                    .money_of(content, actor, 90)
                    .min(self.money_of(content, &keeper, 200));
                q.cash = Money(fee);
                q.days = None;
                q.lines.push(format!(
                    "Free passage for {PASS_DAYS} days, except past mines and wrecks"
                ));
                q.lines
                    .push(format!("The money goes to {}", name(content, &keeper)));
                let mut a = Acceptance::default();
                a.add("Your payment", 14);
                a.add("What they think of you", state.opinion(actor, &keeper) / 3);
                a.add("Their trust in you", self.trust(&keeper, actor) / 6);
                if state.has_pact(actor, &keeper, Pact::Sanctions) {
                    a.add("Sanctions between you", -20);
                }
                if s.bars.iter().any(|b| &b.against == actor) {
                    a.add("They closed it to hurt you", -18);
                }
                if state.has_pact(actor, &keeper, Pact::Alliance) {
                    a.add("You are allies", 25);
                }
                q.acceptance = Some(a);
            }
            RouteOrder::LayPipeline { line } => {
                let (line, p) = self.line_of(line)?;
                match p.stage {
                    PipelineStage::Open => return Err("It is already in use.".into()),
                    PipelineStage::Building => {
                        return Err("It is already under construction.".into());
                    }
                    PipelineStage::Planned => {}
                }
                if !line.touches(&actor.0) {
                    return Err("The line does not touch your country.".into());
                }
                if state
                    .routes
                    .lines()
                    .filter(|(_, p)| {
                        p.stage == PipelineStage::Building && p.builder.as_ref() == Some(actor)
                    })
                    .count()
                    >= 2
                {
                    return Err("Two pipelines at a time. Finish one first.".into());
                }
                q.influence = 25;
                q.cash = Money(line.cost);
                q.days = Some(line.days);
                q.lines.push(format!("Carries {}", line.capacity));
                if line.from == actor.0 && line.sends > 0 {
                    q.lines.push(format!(
                        "A way out for {}% of your {} exports",
                        f1(line.sends),
                        line.cargo.label().to_lowercase()
                    ));
                }
                if line.customer(&actor.0) > 0 {
                    q.lines.push(format!(
                        "Brings {}% of your {} imports",
                        f1(line.customer(&actor.0)),
                        line.cargo.label().to_lowercase()
                    ));
                }
                if line.port.is_some() && line.from == actor.0 {
                    q.lines
                        .push("Oil reaches the sea past a narrow passage".into());
                }
                if line.crosses(&actor.0) {
                    q.lines.push(format!(
                        "Transit fees of {} a year, and a hand on the valve",
                        money_text(line.fee)
                    ));
                }
                // Everyone on the line must agree; the least willing decides.
                let worst = self
                    .pipeline_parties(actor, line)
                    .into_iter()
                    .map(|code| (self.pipeline_opinion(content, actor, line, code), code))
                    .min_by_key(|(a, code)| (a.score(), *code));
                if let Some((a, code)) = worst {
                    q.lines.push(format!(
                        "Hardest to convince: {}",
                        target_name(content, code)
                    ));
                    q.acceptance = Some(a);
                }
            }
            RouteOrder::DropPipeline { line } => {
                let (line, p) = self.line_of(line)?;
                if p.stage != PipelineStage::Building || p.builder.as_ref() != Some(actor) {
                    return Err("You are not building this line.".into());
                }
                q.lines.push(format!(
                    "{} returns to the Treasury",
                    money_text(Self::pipeline_refund(line, p))
                ));
                q.lines.push("−5 opinion with everyone who signed".into());
            }
            RouteOrder::Valve { line, setting } => {
                let (line, p) = self.line_of(line)?;
                if p.stage != PipelineStage::Open {
                    return Err("Nothing flows through it yet.".into());
                }
                let mine = self.valve_codes(actor, line);
                if mine.is_empty() {
                    return Err("Your country neither fills nor crosses this line.".into());
                }
                let now = mine
                    .iter()
                    .filter_map(|c| p.valves.get(*c))
                    .min_by_key(|v| v.lets())
                    .copied()
                    .unwrap_or(PipelineValve::Open);
                if now == *setting {
                    return Err("It is set that way already.".into());
                }
                if setting.lets() < now.lets() {
                    q.influence = 10;
                    let infamy = self.valve_infamy(actor, line, *setting);
                    if infamy > 0 {
                        q.lines
                            .push(format!("+{infamy} infamy: fuel used as a weapon"));
                    }
                    for (code, share) in line.to.iter().filter(|(c, _)| *c != actor.0).take(5) {
                        if state.nations.contains_key(&CountryId((*code).into())) {
                            q.lines.push(format!(
                                "{} gets {}% of its {} this way: −{} opinion",
                                target_name(content, code),
                                f1(*share),
                                line.cargo.label().to_lowercase(),
                                Self::valve_anger(*setting, *share)
                            ));
                        }
                    }
                    q.lines
                        .push("Customers find other sellers over the next two years".into());
                    if line.from == actor.0 {
                        q.lines.push(format!(
                            "You sell up to {}% less {}",
                            f1(line.sends),
                            line.cargo.label().to_lowercase()
                        ));
                    } else if line.fee > 0 {
                        q.lines.push(format!(
                            "You lose fees of {} a year",
                            money_text(line.fee * i64::from(1000 - setting.lets()) / 1000)
                        ));
                    }
                } else {
                    q.lines
                        .push("Pressure builds up again within a month".into());
                }
            }
            RouteOrder::SettleFees { line } => {
                let (line, p) = self.line_of(line)?;
                if p.dispute.is_none_or(|d| d <= self.day) {
                    return Err("Nobody is quarrelling over fees here.".into());
                }
                if !line.touches(&actor.0) {
                    return Err("The line does not touch your country.".into());
                }
                q.influence = 8;
                q.cash = Money((line.fee / 6).max(5));
                q.lines
                    .push("Both sides sign, and the flow recovers within weeks".into());
            }
            RouteOrder::Repair { line } => {
                let (line, p) = self.line_of(line)?;
                if p.damage < 50 {
                    return Err("There is nothing left to repair.".into());
                }
                if !line.touches(&actor.0) {
                    return Err("The line does not touch your country.".into());
                }
                q.cash = Money((line.cost * i64::from(p.damage) / 1000 / 10).max(5));
                q.lines.push("Extra crews halve the damage at once".into());
            }
            RouteOrder::BuildPlant { source, province } => {
                self.plant_refusal(actor, *source)?;
                self.plant_site(content, actor, province)?;
                q.cash = Money(self.plant_cost(content, actor, *source));
                q.days = Some(self.plant_days(content, actor, *source, province));
                q.lines.push(format!(
                    "+{}% of the power used in 2000",
                    f1(source.size() / 100)
                ));
                q.lines.push(source.about().into());
                if let Some(g) = source.fuel() {
                    let n = &state.industry.nations[actor];
                    let k = g.index();
                    let abroad = (n.imported[k] * 100 / n.need[k].max(1)).clamp(0, 100);
                    q.lines
                        .push(format!("{abroad}% of your {} comes from abroad", g.lower()));
                }
                q.lines.push(match source {
                    PowerSource::Coal | PowerSource::Nuclear => "−3 mood in the province".into(),
                    _ => "+2 mood in the province".into(),
                });
            }
            RouteOrder::ScrapPlant { plant } => {
                let p = state
                    .routes
                    .grids
                    .get(actor)
                    .and_then(|g| g.plants.iter().find(|p| p.id == *plant))
                    .ok_or("That station is no longer being built.")?;
                q.lines.push(format!(
                    "{} returns to the Treasury",
                    money_text(Self::plant_refund(p))
                ));
            }
            RouteOrder::Ration { priority } => {
                let grid = state
                    .routes
                    .grids
                    .get(actor)
                    .ok_or("No power supply to plan yet.")?;
                if grid.priority == *priority {
                    return Err("That is the rule today.".into());
                }
                q.influence = 5;
                q.lines.push(priority.about().into());
                let mut after = grid.clone();
                after.priority = *priority;
                q.lines.push(format!(
                    "Industry runs at {}% instead of {}%",
                    f1(after.industry_power() as i32),
                    f1(grid.industry_power() as i32)
                ));
                q.lines.push(format!(
                    "Public mood {} instead of {}",
                    signed_text(after.mood()),
                    signed_text(grid.mood())
                ));
            }
        }
        Ok(q)
    }
    fn plant_refund(p: &EnergyPlant) -> i64 {
        p.paid * i64::from(p.days - p.done) / i64::from(p.days.max(1)) / 2
    }
    fn pipeline_refund(line: &PipelineLine, p: &PipelineState) -> i64 {
        p.paid * i64::from(line.days.saturating_sub(p.done)) / i64::from(line.days.max(1)) / 2
    }
    fn bar_infamy(&self, id: &CountryId, target: &CountryId, strait: Strait) -> i32 {
        let war = self.st().at_war(id, target);
        match (war, strait.info().canal) {
            (true, false) => 0,
            // The canal treaties hold even in war.
            (true, true) => 3,
            _ => 5 + if strait.own_treaty() { 3 } else { 0 },
        }
    }
    /// Countries on the line whose valve this government holds.
    pub fn valve_codes(&self, id: &CountryId, line: &PipelineLine) -> Vec<&'static str> {
        std::iter::once(line.from)
            .chain(line.through.iter().copied())
            .filter(|c| self.pipeline_hand(c).as_ref() == Some(id))
            .collect()
    }
    fn valve_infamy(&self, id: &CountryId, line: &PipelineLine, setting: PipelineValve) -> i32 {
        let state = self.st();
        // Nobody blames a government for not feeding its enemy.
        let hurt = line
            .to
            .iter()
            .any(|(c, v)| *v >= 100 && *c != id.0 && !state.at_war(id, &CountryId((*c).into())));
        match setting {
            PipelineValve::Shut if hurt => 5,
            PipelineValve::Half if hurt => 2,
            _ => 0,
        }
    }
    fn valve_anger(setting: PipelineValve, share: i32) -> i32 {
        let whole = 6 + share / 50;
        if setting == PipelineValve::Shut {
            whole
        } else {
            whole / 2
        }
    }
    pub(in crate::strategy) fn route_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &RouteOrder,
        quote: &Quote,
    ) -> Result<(), String> {
        let me = name(content, id);
        let day = self.day;
        let until = CampaignDay::new(day.units() + PASS_DAYS);
        match order {
            RouteOrder::Obstruct { strait, measure } => {
                let infamy: i32 = self
                    .obstruction_infamy(id, *strait, *measure)
                    .iter()
                    .map(|(_, v)| v)
                    .sum();
                let s = &mut self.st_mut().routes.straits[strait.index()];
                s.closure = Some(StraitClosure {
                    by: id.clone(),
                    measure: *measure,
                    since: day,
                });
                if *measure == StraitMeasure::Mine {
                    s.mines = 1000;
                }
                let place = strait.the();
                let what = match measure {
                    StraitMeasure::Search => format!("stops and searches ships in {place}"),
                    StraitMeasure::Close => format!("closes {place} to all shipping"),
                    StraitMeasure::Mine => format!("lays mines in {place}"),
                };
                self.add_infamy(
                    id,
                    infamy,
                    &format!("{}: {}", strait.label(), measure.label().to_lowercase()),
                );
                let grave = *measure != StraitMeasure::Search;
                self.shift_tension(if grave { 8 } else { 2 });
                for (victim, share) in self.strait_victims(id, *strait) {
                    let anger = if grave {
                        8 + share / 40
                    } else {
                        3 + share / 120
                    };
                    self.incident(
                        id,
                        &victim,
                        &format!("{}: ships held up", strait.label()),
                        -anger,
                    );
                    if grave {
                        self.shift_trust(&victim, id, -10);
                        if share >= 80 {
                            let weight = 14 + share / 40;
                            self.add_ground(
                                content,
                                &victim,
                                id,
                                GroundKind::ClosedStrait,
                                None,
                                weight,
                            );
                        }
                    }
                }
                if grave && strait.own_treaty() {
                    self.shift_world_trust(id, id, -5);
                }
                self.world_news(&[id], &format!("{me} {what}."));
            }
            RouteOrder::Reopen { strait } => {
                self.st_mut().routes.straits[strait.index()].closure = None;
                for (victim, _) in self.strait_victims(id, *strait) {
                    self.st_mut().shift_opinion(id, &victim, 4);
                }
                self.shift_tension(-3);
                self.world_news(&[id], &format!("{me} opens {} again.", strait.the()));
            }
            RouteOrder::Bar { strait, target, on } => {
                let them = name(content, target);
                if *on {
                    let infamy = self.bar_infamy(id, target, *strait);
                    self.st_mut().routes.straits[strait.index()]
                        .bars
                        .push(StraitBar {
                            by: id.clone(),
                            against: target.clone(),
                            since: day,
                        });
                    self.add_infamy(id, infamy, &format!("Refused {them} passage"));
                    self.incident(
                        id,
                        target,
                        &format!("{}: ships refused", strait.label()),
                        -15,
                    );
                    self.shift_trust(target, id, -10);
                    self.add_ground(content, target, id, GroundKind::ClosedStrait, None, 18);
                    self.shift_tension(2);
                    self.world_news(
                        &[id, target],
                        &format!(
                            "{me} refuses ships of {them} passage through {}.",
                            strait.the()
                        ),
                    );
                } else {
                    self.st_mut().routes.straits[strait.index()]
                        .bars
                        .retain(|b| !(&b.by == id && &b.against == target));
                    self.st_mut().shift_opinion(id, target, 4);
                    self.world_news(
                        &[id, target],
                        &format!("Ships of {them} pass {} again.", strait.the()),
                    );
                }
            }
            RouteOrder::Escort { strait, on } => {
                let s = &mut self.st_mut().routes.straits[strait.index()];
                if *on {
                    s.escorts.insert(id.clone());
                    let closer = s.closure.as_ref().map(|c| c.by.clone()).filter(|c| c != id);
                    if let Some(c) = closer {
                        self.incident(id, &c, "Warships on their doorstep", -8);
                    }
                    self.event(
                        id,
                        false,
                        format!("Your warships escort shipping through {}.", strait.the()),
                    );
                } else {
                    s.escorts.remove(id);
                    self.event(id, false, format!("Your warships leave {}.", strait.the()));
                }
            }
            RouteOrder::Sweep { strait, on } => {
                let s = &mut self.st_mut().routes.straits[strait.index()];
                if *on {
                    s.sweepers.insert(id.clone());
                    self.event(
                        id,
                        false,
                        format!("Your minesweepers begin work in {}.", strait.the()),
                    );
                } else {
                    s.sweepers.remove(id);
                    self.event(
                        id,
                        false,
                        format!("Your minesweepers leave {}.", strait.the()),
                    );
                }
            }
            RouteOrder::Bargain { strait } => {
                let s = &self.st().routes.straits[strait.index()];
                let Some(keeper) = s.closure.as_ref().map(|c| c.by.clone()).or_else(|| {
                    s.bars
                        .iter()
                        .find(|b| &b.against == id)
                        .map(|b| b.by.clone())
                }) else {
                    return Err("Nobody is holding your ships up.".into());
                };
                let them = name(content, &keeper);
                if quote.acceptance.as_ref().is_some_and(|a| !a.accepted()) {
                    self.event(
                        id,
                        false,
                        format!("{them} refuses to let your ships through {}.", strait.the()),
                    );
                    return Ok(());
                }
                let paid = self.strategy_spend(
                    id,
                    Account::External,
                    quote.cash.0,
                    "Passage money",
                    false,
                );
                self.strategy_receive(&keeper, paid, "Passage money");
                let s = &mut self.st_mut().routes.straits[strait.index()];
                s.passes.insert(id.clone(), until);
                s.bars.retain(|b| &b.against != id);
                self.event(
                    id,
                    false,
                    format!(
                        "{them} lets your ships through {} for a year.",
                        strait.the()
                    ),
                );
                self.event(
                    &keeper,
                    false,
                    format!("{me} pays for passage through {}.", strait.the()),
                );
            }
            RouteOrder::LayPipeline { line } => {
                let line = pipeline_line(line).ok_or("Unknown pipeline.")?;
                if quote.acceptance.as_ref().is_some_and(|a| !a.accepted()) {
                    self.event(
                        id,
                        false,
                        format!("No agreement on the {} pipeline.", line.name),
                    );
                    return Ok(());
                }
                let paid = self.strategy_spend(
                    id,
                    Account::Firms,
                    quote.cash.0,
                    "Pipeline construction",
                    true,
                );
                let p = self
                    .st_mut()
                    .routes
                    .pipelines
                    .get_mut(line.id)
                    .expect("line");
                p.stage = PipelineStage::Building;
                p.done = 0;
                p.paid = paid;
                p.builder = Some(id.clone());
                self.pipeline_news(
                    Some(id),
                    line,
                    &format!("Work begins on the {} pipeline.", line.name),
                );
            }
            RouteOrder::DropPipeline { line } => {
                let (line, p) = self.line_of(line)?;
                let refund = Self::pipeline_refund(line, p);
                let parties = self.pipeline_parties(id, line);
                self.strategy_receive(id, refund, "Cancelled construction");
                let p = self
                    .st_mut()
                    .routes
                    .pipelines
                    .get_mut(line.id)
                    .expect("line");
                (p.stage, p.done, p.paid, p.builder) = (PipelineStage::Planned, 0, 0, None);
                for code in parties {
                    let other = CountryId(code.into());
                    if self.st().nations.contains_key(&other) {
                        self.st_mut().shift_opinion(id, &other, -5);
                    }
                }
                self.pipeline_news(
                    Some(id),
                    line,
                    &format!("{me} gives up the {} pipeline.", line.name),
                );
            }
            RouteOrder::Valve { line, setting } => {
                let (line, p) = self.line_of(line)?;
                let codes = self.valve_codes(id, line);
                let now = codes
                    .iter()
                    .filter_map(|c| p.valves.get(*c))
                    .map(|v| v.lets())
                    .min()
                    .unwrap_or(1000);
                let tighter = setting.lets() < now;
                let infamy = self.valve_infamy(id, line, *setting);
                let p = self
                    .st_mut()
                    .routes
                    .pipelines
                    .get_mut(line.id)
                    .expect("line");
                for c in codes {
                    if *setting == PipelineValve::Open {
                        p.valves.remove(c);
                    } else {
                        p.valves.insert(c.to_string(), *setting);
                    }
                }
                if !tighter {
                    self.pipeline_news(
                        Some(id),
                        line,
                        &format!("{me} opens the valve of the {} pipeline.", line.name),
                    );
                    return Ok(());
                }
                self.add_infamy(id, infamy, &format!("Cut the {} pipeline", line.name));
                for (code, share) in line.to {
                    let customer = CountryId((*code).into());
                    if &customer != id && self.st().nations.contains_key(&customer) {
                        self.incident(
                            id,
                            &customer,
                            "Fuel deliveries cut",
                            -Self::valve_anger(*setting, *share),
                        );
                        self.shift_trust(&customer, id, -(5 + share / 60));
                    } else if let Some(m) = self.st_mut().minors.get_mut(*code) {
                        m.stability = (m.stability - share / 400).max(0);
                        if let Some(v) = m.influence.get_mut(id) {
                            *v = (*v - share / 200).max(0);
                        }
                    }
                }
                // Supplier and transit country blame each other.
                let ends: Vec<CountryId> = std::iter::once(&line.from)
                    .chain(line.through)
                    .map(|c| CountryId((*c).into()))
                    .filter(|c| c != id && self.st().nations.contains_key(c))
                    .collect();
                for other in ends {
                    self.incident(id, &other, "A shut valve", -8);
                }
                self.shift_world_trust(id, id, -1);
                self.pipeline_news(
                    Some(id),
                    line,
                    &format!(
                        "{me} {} the {} pipeline.",
                        if *setting == PipelineValve::Shut {
                            "shuts"
                        } else {
                            "throttles"
                        },
                        line.name
                    ),
                );
            }
            RouteOrder::SettleFees { line } => {
                let line = pipeline_line(line).ok_or("Unknown pipeline.")?;
                self.strategy_spend(
                    id,
                    Account::External,
                    quote.cash.0,
                    "Pipeline fees settled",
                    false,
                );
                self.st_mut()
                    .routes
                    .pipelines
                    .get_mut(line.id)
                    .expect("line")
                    .dispute = None;
                self.pipeline_news(
                    Some(id),
                    line,
                    &format!("The quarrel over the {} pipeline is settled.", line.name),
                );
            }
            RouteOrder::Repair { line } => {
                self.strategy_spend(id, Account::Firms, quote.cash.0, "Pipeline repairs", true);
                let p = self
                    .st_mut()
                    .routes
                    .pipelines
                    .get_mut(line)
                    .ok_or("Unknown pipeline.")?;
                p.damage /= 2;
                let line = pipeline_line(line).ok_or("Unknown pipeline.")?;
                self.event(
                    id,
                    false,
                    format!("Repair crews set out for the {} pipeline.", line.name),
                );
            }
            RouteOrder::BuildPlant { source, province } => {
                let paid =
                    self.strategy_spend(id, Account::Firms, quote.cash.0, "Power stations", true);
                let plant = EnergyPlant {
                    id: self.st_mut().allocate(),
                    source: *source,
                    province: province.clone(),
                    done: 0,
                    days: quote.days.unwrap_or(1000),
                    paid,
                };
                self.st_mut()
                    .routes
                    .grids
                    .get_mut(id)
                    .expect("grid")
                    .plants
                    .push(plant);
                let place = self.province_name(content, province);
                self.event(
                    id,
                    false,
                    format!("Work begins on a power station in {place}."),
                );
            }
            RouteOrder::ScrapPlant { plant } => {
                let g = self
                    .st_mut()
                    .routes
                    .grids
                    .get_mut(id)
                    .ok_or("No power supply.")?;
                let at = g
                    .plants
                    .iter()
                    .position(|p| p.id == *plant)
                    .ok_or("That station is no longer being built.")?;
                let gone = g.plants.remove(at);
                self.strategy_receive(id, Self::plant_refund(&gone), "Cancelled construction");
                let place = self.province_name(content, &gone.province);
                self.event(
                    id,
                    false,
                    format!("Work on the power station in {place} stops."),
                );
            }
            RouteOrder::Ration { priority } => {
                self.st_mut()
                    .routes
                    .grids
                    .get_mut(id)
                    .ok_or("No power supply.")?
                    .priority = *priority;
                self.event(
                    id,
                    false,
                    format!("When power is short: {}.", priority.label().to_lowercase()),
                );
            }
        }
        Ok(())
    }
}
fn signed_text(v: i32) -> String {
    if v < 0 {
        format!("−{}", -v)
    } else {
        format!("+{v}")
    }
}
