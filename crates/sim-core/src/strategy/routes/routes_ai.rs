//! What other governments do about routes and power. Most months: nothing. They build
//! before the lights go out, protect ships they depend on, and only shut a passage or a
//! valve in a real quarrel.
use super::*;

impl World {
    pub(in crate::strategy) fn routes_ai(&mut self, content: &Content, id: &CountryId) {
        if self.st().routes.is_empty() {
            return;
        }
        self.ai_shore(content, id);
        self.ai_shipping(content, id);
        self.ai_valves(content, id);
        self.ai_power(content, id);
        if self.ai_chance(id, "routes:pipeline", 5) {
            self.ai_pipeline(content, id);
        }
    }
    fn route_order(&mut self, content: &Content, id: &CountryId, order: RouteOrder) -> bool {
        self.ai_order(content, id, StrategyAction::Route(order))
    }
    /// Passages on their own shore: a weapon of last resort, given up when the war ends.
    fn ai_shore(&mut self, content: &Content, id: &CountryId) {
        for strait in Strait::ALL {
            let i = strait.index();
            let s = self.st().routes.straits[i].clone();
            let foes: Vec<CountryId> = self
                .st()
                .nations
                .keys()
                .filter(|o| self.st().at_war(id, o))
                .cloned()
                .collect();
            if let Some(c) = &s.closure
                && &c.by == id
            {
                let months = (self.day.units() - c.since.units()) / 30;
                // Peace, or a long war that the closure did not decide.
                let tired = months >= 8 && self.ai_chance(id, "routes:tired", 12);
                if (foes.is_empty() && self.ai_chance(id, "routes:reopen", 45)) || tired {
                    self.route_order(content, id, RouteOrder::Reopen { strait: *strait });
                }
                continue;
            }
            for b in s.bars.iter().filter(|b| &b.by == id) {
                if !foes.contains(&b.against) && self.ai_chance(id, "routes:unbar", 30) {
                    let order = RouteOrder::Bar {
                        strait: *strait,
                        target: b.against.clone(),
                        on: false,
                    };
                    self.route_order(content, id, order);
                    break;
                }
            }
            if foes.is_empty() || s.closure.is_some() || !self.strait_keepers(*strait).contains(id)
            {
                continue;
            }
            let hurt = |foe: &CountryId| self.st().routes.reliance(foe, *strait);
            let Some((worst, foe)) = foes.iter().map(|f| (hurt(f), f.clone())).max() else {
                continue;
            };
            let barred = s.bars.iter().any(|b| &b.by == id && b.against == foe);
            if worst >= 60 && !barred && self.ai_chance(id, "routes:bar", 35) {
                let order = RouteOrder::Bar {
                    strait: *strait,
                    target: foe,
                    on: true,
                };
                self.route_order(content, id, order);
                continue;
            }
            // Shutting it for all hurts neutral friends: only when the war goes badly.
            let losing = self.st().wars_of(id).any(|w| {
                let score = if w.side(id) == Some(true) {
                    w.score
                } else {
                    -w.score
                };
                score <= -25
            });
            let friends = self
                .strait_victims(id, *strait)
                .iter()
                .filter(|(v, _)| self.st().has_pact(id, v, Pact::Alliance))
                .count() as i32;
            let own = self.st().routes.reliance(id, *strait) / 60;
            let nerve = self.assertiveness(content, id) / 8;
            if losing
                && self.ai_chance(
                    id,
                    "routes:close",
                    (6 + nerve - own - 4 * friends).clamp(0, 14),
                )
            {
                let mine = self.ai_chance(id, "routes:mine", 35);
                let measure = if mine && !strait.info().canal {
                    StraitMeasure::Mine
                } else {
                    StraitMeasure::Close
                };
                self.route_order(
                    content,
                    id,
                    RouteOrder::Obstruct {
                        strait: *strait,
                        measure,
                    },
                );
            }
        }
    }
    /// Ships of their own on dangerous water.
    fn ai_shipping(&mut self, content: &Content, id: &CountryId) {
        for strait in Strait::ALL {
            let s = &self.st().routes.straits[strait.index()];
            let lean = self.st().routes.reliance(id, *strait);
            let (grip, mines) = (s.grip, s.mines);
            let (escorting, sweeping) = (s.escorts.contains(id), s.sweepers.contains(id));
            let held = (s.closure.as_ref().is_some_and(|c| &c.by != id)
                || s.bars.iter().any(|b| &b.against == id))
                && !s.passes.contains_key(id);
            let on = true;
            if escorting && grip < 90 {
                self.route_order(
                    content,
                    id,
                    RouteOrder::Escort {
                        strait: *strait,
                        on: false,
                    },
                );
            } else if !escorting
                && lean >= 110
                && grip >= 200
                && self.cash_reserve(content, id, 200) > 0
                && self.ai_chance(id, "routes:escort", 35)
            {
                self.route_order(
                    content,
                    id,
                    RouteOrder::Escort {
                        strait: *strait,
                        on,
                    },
                );
            }
            if !sweeping && mines > 0 && lean >= 110 && self.ai_chance(id, "routes:sweep", 40) {
                self.route_order(
                    content,
                    id,
                    RouteOrder::Sweep {
                        strait: *strait,
                        on,
                    },
                );
            }
            if held && lean >= 90 && self.ai_chance(id, "routes:bargain", 25) {
                let order = RouteOrder::Bargain { strait: *strait };
                let agreed = self
                    .strategy_quote(content, id, &StrategyAction::Route(order.clone()))
                    .is_ok_and(|q| q.acceptance.is_none_or(|a| a.accepted()));
                if agreed {
                    self.route_order(content, id, order);
                }
            }
        }
    }
    /// Fuel as a weapon: against enemies at once, against others almost never.
    fn ai_valves(&mut self, content: &Content, id: &CountryId) {
        for line in PIPELINES {
            let Some(p) = self.st().routes.pipelines.get(line.id) else {
                continue;
            };
            if p.stage != PipelineStage::Open || !line.touches(&id.0) {
                continue;
            }
            let (damage, quarrel) = (p.damage, p.dispute.is_some());
            let codes = self.valve_codes(id, line);
            let shut = codes.iter().any(|c| p.valves.contains_key(*c));
            let customers: Vec<(CountryId, i32)> = line
                .to
                .iter()
                .map(|(c, v)| (CountryId((*c).into()), *v))
                .filter(|(c, _)| c != id && self.st().nations.contains_key(c))
                .collect();
            let enemy = customers
                .iter()
                .filter(|(c, _)| self.st().at_war(id, c))
                .map(|(_, v)| *v)
                .max();
            let coldest = customers
                .iter()
                .map(|(c, _)| self.st().opinion(id, c))
                .min()
                .unwrap_or(0);
            if damage >= 300
                && self.cash_reserve(content, id, 150) > 0
                && self.ai_chance(id, "routes:repair", 50)
            {
                self.route_order(
                    content,
                    id,
                    RouteOrder::Repair {
                        line: line.id.into(),
                    },
                );
            }
            if quarrel && self.ai_chance(id, "routes:settle", 40) {
                self.route_order(
                    content,
                    id,
                    RouteOrder::SettleFees {
                        line: line.id.into(),
                    },
                );
            }
            let set = |setting| RouteOrder::Valve {
                line: line.id.into(),
                setting,
            };
            if shut {
                if enemy.is_none() && self.ai_chance(id, "routes:valve-open", 45) {
                    self.route_order(content, id, set(PipelineValve::Open));
                }
            } else if codes.is_empty() {
            } else if enemy.is_some_and(|v| v >= 150) {
                if self.ai_chance(id, "routes:valve-war", 40) {
                    self.route_order(content, id, set(PipelineValve::Shut));
                }
            } else if coldest <= -60
                && self.assertiveness(content, id) >= 40
                && self.ai_chance(id, "routes:valve-squeeze", 2)
            {
                self.route_order(content, id, set(PipelineValve::Half));
            }
        }
    }
    /// One pipeline worth its price, if everybody on the way agrees.
    fn ai_pipeline(&mut self, content: &Content, id: &CountryId) {
        if self.st().wars_of(id).next().is_some() {
            return;
        }
        let mut ideas: Vec<(i32, &'static str)> = vec![];
        for (line, p) in self.st().routes.lines() {
            // The one who gains most pays: the seller, or a buyer who hangs on one route.
            if p.stage != PipelineStage::Planned || line.crosses(&id.0) || !line.touches(&id.0) {
                continue;
            }
            let gain = if line.from == id.0 {
                line.sends / 2 + line.normal / 2
            } else {
                line.customer(&id.0) / 2
            };
            let price = (line.cost * 10_000 / crate::strategy::views::gdp(content, id)) as i32;
            let value = gain - price * 2 + self.roll(&format!("routes:{}:{}", id.0, line.id), 80);
            if value > 40 && self.cash_reserve(content, id, 200) > line.cost {
                ideas.push((value, line.id));
            }
        }
        ideas.sort_by(|a, b| b.cmp(a));
        for (_, line) in ideas.into_iter().take(2) {
            let order = RouteOrder::LayPipeline { line: line.into() };
            let agreed = self
                .strategy_quote(content, id, &StrategyAction::Route(order.clone()))
                .is_ok_and(|q| q.acceptance.is_none_or(|a| a.accepted()));
            if agreed && self.route_order(content, id, order) {
                return;
            }
        }
    }
    /// Build for the demand of five years from now.
    fn ai_power(&mut self, content: &Content, id: &CountryId) {
        let Some(report) = self.power_report(id) else {
            return;
        };
        let grid = &self.st().routes.grids[id];
        let coming: i32 = grid.plants.iter().map(|p| p.source.size()).sum();
        let wanted = self.power_demand(id, 5 * 365);
        let short = wanted - report.supply() - coming;
        let excess = grid.excess();
        let priority = grid.priority;
        // Votes matter where people vote; elsewhere the factories come first.
        let rule = if excess < 40 {
            PowerPriority::Share
        } else if self
            .governing_regime(content, id)
            .is_ok_and(|r| r.competitive())
        {
            PowerPriority::Homes
        } else {
            PowerPriority::Industry
        };
        if priority != rule && self.ai_chance(id, "routes:ration", 25) {
            self.route_order(content, id, RouteOrder::Ration { priority: rule });
        }
        if short < 2500 || !self.ai_chance(id, "routes:plant", if excess > 20 { 45 } else { 22 }) {
            return;
        }
        let floor = if excess > 20 { 120 } else { 260 };
        let n = &self.st().industry.nations[id];
        let grid = &self.st().routes.grids[id];
        let mut choices: Vec<(i32, PowerSource)> = PowerSource::ALL
            .iter()
            .filter(|s| self.plant_refusal(id, **s).is_ok())
            .filter(|s| self.cash_reserve(content, id, floor) > self.plant_cost(content, id, **s))
            .map(|s| {
                // Habit, a fuel of one's own, and today's price of it.
                let habit = grid.opening[s.index()] / 1500;
                let fuel = s.fuel().map_or(25, |g| {
                    let k = g.index();
                    let own = (n.made[k] * 30 / n.need[k].max(1)).min(30) as i32;
                    own - (self.st().industry.prices[k] - 10_000) / 250
                });
                let taste = match s {
                    PowerSource::Oil => -35,
                    PowerSource::Gas => 12,
                    PowerSource::Nuclear => -15,
                    PowerSource::Renewable if n.research.known.contains("cheap_solar") => 25,
                    _ => 0,
                };
                let luck = self.roll(&format!("plant:{}:{}", id.0, s.label()), 25);
                (habit + fuel + taste + luck, *s)
            })
            .collect();
        choices.sort_by(|a, b| b.cmp(a));
        let Some((_, source)) = choices.first().copied() else {
            return;
        };
        if let Some((province, _)) = self.plant_sites(content, id, source).into_iter().next() {
            self.route_order(content, id, RouteOrder::BuildPlant { source, province });
        }
    }
}
