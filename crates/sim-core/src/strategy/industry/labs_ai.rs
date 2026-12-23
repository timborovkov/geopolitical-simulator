//! How governments the player does not run steer their laboratories: by national
//! character, by what their laws allow and by who their friends are.
use super::*;
use TechBranch as B;

/// What a country is proud of studying, and the far goal it plans towards.
pub(in crate::strategy) struct Character {
    id: &'static str,
    likes: &'static [TechBranch],
    /// First focus that the laws allow is taken.
    focus: &'static [ResearchFocus],
    goals: &'static [&'static str],
    projects: &'static [&'static str],
}
pub(in crate::strategy) const fn character_of(
    id: &'static str,
    likes: &'static [TechBranch],
    focus: &'static [ResearchFocus],
    goals: &'static [&'static str],
    projects: &'static [&'static str],
) -> Character {
    Character {
        id,
        likes,
        focus,
        goals,
        projects,
    }
}
use ResearchFocus as F;
/// AUTHORED GAME VALUES: broad tendencies, not forecasts.
#[rustfmt::skip]
const CHARACTERS: [Character; 15] = [
    character_of("BRA", &[B::Food, B::Energy], &[F::StateChampions, F::BorrowAndImprove], &["engineered_crops", "deepwater_fields", "earth_observation"], &["seed_vault", "great_port"]),
    character_of("CHN", &[B::Industry, B::Transport, B::Computing], &[F::BorrowAndImprove, F::StateChampions], &["industrial_robotics", "electric_vehicles", "heavy_lift", "autonomous_factories"], &["rail_network", "great_port", "space_station", "navigation_fleet"]),
    character_of("CUB", &[B::Medicine, B::Society], &[F::Universities], &["targeted_therapies", "messenger_vaccines", "ecological_farming"], &["vaccine_programme", "seed_vault"]),
    character_of("DEU", &[B::Industry, B::Energy], &[F::StateChampions, F::Universities], &["cheap_solar", "printed_parts", "green_hydrogen"], &["fusion_experiment", "power_spine", "great_collider"]),
    character_of("FRA", &[B::Energy, B::Transport, B::Society], &[F::GrandProjects, F::Universities], &["advanced_reactors", "automated_ports", "open_networks"], &["rail_network", "fusion_experiment", "great_collider", "navigation_fleet"]),
    character_of("GBR", &[B::Medicine, B::Society, B::Strategic], &[F::Universities, F::StartupTowns], &["genome_mapping", "gene_editing", "machine_learning"], &["great_collider", "science_city", "vaccine_programme"]),
    character_of("IND", &[B::Computing, B::Space, B::Food], &[F::StartupTowns, F::BorrowAndImprove], &["cloud_platforms", "precision_farming", "earth_observation"], &["seed_vault", "vaccine_programme", "supercomputer", "navigation_fleet"]),
    character_of("IRN", &[B::Energy, B::Strategic, B::Land], &[F::ClosedInstitutes, F::DefenceLaboratories], &["unmanned_aircraft", "missile_ships", "watched_networks"], &["closed_city", "desalination_works"]),
    character_of("JPN", &[B::Industry, B::Computing, B::Medicine], &[F::StateChampions, F::StartupTowns], &["industrial_robotics", "care_robotics", "electric_vehicles"], &["supercomputer", "rail_network", "space_station"]),
    character_of("MMR", &[B::Food, B::Society, B::Energy], &[F::BorrowAndImprove], &["mass_schooling", "trunk_routes", "drip_irrigation"], &["seed_vault", "desalination_works"]),
    character_of("PRK", &[B::Land, B::Strategic, B::Space], &[F::ClosedInstitutes, F::DefenceLaboratories], &["guided_weapons", "academy_cities", "mass_reserve", "offensive_cyber"], &["closed_city", "missile_shield"]),
    character_of("RUS", &[B::Space, B::Energy, B::Land], &[F::DefenceLaboratories, F::ClosedInstitutes], &["satellite_navigation", "hypersonic_weapons", "heavy_lift"], &["navigation_fleet", "space_station", "closed_city"]),
    character_of("SAU", &[B::Energy, B::Food], &[F::GrandProjects, F::BorrowAndImprove], &["deepwater_fields", "drip_irrigation", "vertical_farms"], &["desalination_works", "great_port", "motorway_ring"]),
    character_of("USA", &[B::Computing, B::Space, B::AirSea], &[F::StartupTowns, F::DefenceLaboratories], &["cloud_platforms", "reusable_rockets", "general_ai", "carrier_groups"], &["supercomputer", "missile_shield", "space_station", "moon_base"]),
    character_of("ZAF", &[B::Medicine, B::Society, B::Food], &[F::Universities, F::StateChampions], &["universal_vaccination", "cheap_solar", "ecological_farming"], &["vaccine_programme", "power_spine", "great_port"]),
];
pub(in crate::strategy) fn has_character(code: &str) -> bool {
    CHARACTERS.iter().any(|c| c.id == code) || power_kit(code).is_some()
}
fn character(id: &CountryId) -> &'static Character {
    CHARACTERS
        .iter()
        .chain(power_kits().iter().map(|k| &k.character))
        .find(|c| c.id == id.0)
        .unwrap_or(&CHARACTERS[0])
}
#[cfg(test)]
#[test]
fn characters_name_real_things() {
    let all = CHARACTERS
        .iter()
        .chain(power_kits().iter().map(|k| &k.character));
    for (c, p) in all.zip(industry_profiles()) {
        assert_eq!(c.id, p.id);
        assert!(c.goals.iter().all(|k| tech(k).is_some()), "{}", c.id);
        assert!(c.projects.iter().all(|k| project(k).is_some()), "{}", c.id);
    }
}

impl World {
    pub(super) fn lab_order(&mut self, content: &Content, id: &CountryId, order: LabOrder) -> bool {
        self.industry_order(content, id, IndustryOrder::Lab(order))
    }
    pub(super) fn ai_laboratories(&mut self, content: &Content, id: &CountryId) {
        self.ai_science_budget(content, id);
        self.ai_focus(content, id);
        self.ai_controls(content, id);
        self.ai_plan(content, id);
        self.ai_research(content, id);
        self.ai_great_project(content, id);
        self.ai_joint_work(content, id);
        self.ai_licence(content, id);
    }
    /// Forks a government takes. Networks follow the system of rule; everything else
    /// follows wealth, neighbours and habit.
    fn ai_fork(&self, content: &Content, id: &CountryId, key: &str) -> bool {
        let open = !self.overrules_objections(content, id);
        let science = industry_profile(id).science;
        let hawk = self.assertiveness(content, id);
        let habit = power_kit(&id.0).map(|k| &k.habits);
        let seafarer = habit.map_or(
            matches!(id.0.as_str(), "USA" | "GBR" | "FRA" | "CHN" | "IND"),
            |h| h.carriers,
        );
        let rail = habit.map_or(
            !matches!(id.0.as_str(), "USA" | "SAU" | "BRA" | "ZAF"),
            |h| h.fast_trains,
        );
        match key {
            "open_networks" => open,
            "watched_networks" => !open,
            "professional_core" => science >= 45,
            "mass_reserve" => science < 45,
            "high_speed_rail" => rail,
            "smart_motorways" => !rail,
            "carrier_groups" => seafarer,
            "silent_submarines" => !seafarer,
            "offensive_cyber" => hawk >= 40,
            "hardened_state" => hawk < 40,
            "reusable_rockets" => tech(key)
                .and_then(|t| t.bond)
                .is_some_and(|b| self.climate_holds(id, b.climate)),
            "heavy_lift" => !self.ai_fork(content, id, "reusable_rockets"),
            "engineered_crops" => habit.map_or(
                !matches!(id.0.as_str(), "FRA" | "DEU" | "CUB" | "ZAF"),
                |h| h.engineered_crops,
            ),
            "ecological_farming" => !self.ai_fork(content, id, "engineered_crops"),
            "advanced_reactors" => habit.map_or(
                !matches!(id.0.as_str(), "DEU" | "JPN" | "SAU" | "BRA"),
                |h| h.new_reactors,
            ),
            "green_hydrogen" => !self.ai_fork(content, id, "advanced_reactors"),
            "personal_medicine" => tech("prevention_first")
                .and_then(|t| t.bond)
                .is_none_or(|b| !self.climate_holds(id, b.climate)),
            "prevention_first" => !self.ai_fork(content, id, "personal_medicine"),
            _ => true,
        }
    }
    fn branch_taste(&self, content: &Content, id: &CountryId, branch: TechBranch) -> i32 {
        let base = if character(id).likes.contains(&branch) {
            145
        } else {
            100
        };
        if branch.military() {
            base * (62 + self.assertiveness(content, id) * 3 / 4) / 100
        } else {
            base
        }
    }
    fn ai_science_budget(&mut self, content: &Content, id: &CountryId) {
        let rich = self.cash_reserve(content, id, 450) > 0;
        let poor = self.cash_reserve(content, id, 120) < 0;
        let now = self.st().industry.nations[id].research.budget;
        let want = match now {
            _ if poor => ScienceBudget::Ordinary,
            ScienceBudget::Ordinary if rich => ScienceBudget::Raised,
            ScienceBudget::Raised if rich && industry_profile(id).science >= 60 => {
                ScienceBudget::High
            }
            other => other,
        };
        if want != now {
            self.industry_order(content, id, IndustryOrder::FundResearch { level: want });
        }
    }
    fn ai_focus(&mut self, content: &Content, id: &CountryId) {
        let r = &self.st().industry.nations[id].research;
        // A first direction comes early; later ones only when the mood changes.
        let odds = if r.focus == F::Balanced { 14 } else { 1 };
        if self.nation(id).influence < 4500 || !self.ai_chance(id, "focus", odds) {
            return;
        }
        let now = r.focus;
        let options: Vec<ResearchFocus> = character(id)
            .focus
            .iter()
            .copied()
            .filter(|f| *f != now && f.climate().is_none_or(|c| self.climate_holds(id, c)))
            .collect();
        if let Some(focus) = options.first() {
            self.lab_order(content, id, LabOrder::SetFocus { focus: *focus });
        }
    }
    /// Now and then a government sets its laboratories a goal a few steps away.
    fn ai_plan(&mut self, content: &Content, id: &CountryId) {
        if !self.st().industry.nations[id].research.queue.is_empty()
            || !self.ai_chance(id, "plan", 12)
        {
            return;
        }
        let known = &self.st().industry.nations[id].research.known;
        let goal = character(id)
            .goals
            .iter()
            .filter_map(|k| tech(k))
            .filter(|t| !known.contains(t.key))
            .find(|t| {
                let path = tech_path(known, t);
                path.len() <= 5
                    && path.iter().all(|p| {
                        self.ai_fork(content, id, p.key)
                            && !matches!(self.tech_status(id, p), TechStatus::Closed(_))
                    })
            });
        if let Some(t) = goal {
            self.lab_order(content, id, LabOrder::Plan { tech: t.key.into() });
        }
    }
    fn ai_research(&mut self, content: &Content, id: &CountryId) {
        loop {
            let r = &self.st().industry.nations[id].research;
            if r.active.len() >= r.teams as usize {
                return;
            }
            let choice = TECHS
                .iter()
                .filter(|t| self.tech_status(id, t) == TechStatus::Available)
                .filter(|t| self.ai_fork(content, id, t.key))
                .max_by_key(|t| {
                    let worth = self.branch_taste(content, id, t.branch)
                        + t.effects
                            .iter()
                            .map(|e| match e {
                                TechEffect::Output(g, _) | TechEffect::Deposits(g, _)
                                    if industry_profile(id).taste.contains(g) =>
                                {
                                    40
                                }
                                TechEffect::Unlock(_) | TechEffect::Team => 50,
                                TechEffect::Method(_) => 25,
                                TechEffect::Nation(EffectKind::Research, _) => 30,
                                _ => 0,
                            })
                            .sum::<i32>()
                        + self.roll(&format!("lab:{}:{}", id.0, t.key), 30);
                    let cost = self.research_cost(id, t).0.max(1);
                    (i64::from(worth) * 10_000_000 / (cost + 60_000), t.key)
                })
                .map(|t| t.key.to_string());
            let Some(tech) = choice else {
                return;
            };
            if !self.industry_order(content, id, IndustryOrder::Research { tech }) {
                return;
            }
        }
    }
    fn ai_great_project(&mut self, content: &Content, id: &CountryId) {
        let r = &self.st().industry.nations[id].research;
        if r.projects.len() < r.project_limit()
            && self.st().wars_of(id).next().is_none()
            && self.cash_reserve(content, id, 420) > 0
            && self.ai_chance(id, "great", 5)
        {
            let ready = |p: &GreatProject| self.project_status(id, p) == ProjectStatus::Ready;
            let likes = character(id);
            let favourite = likes
                .projects
                .iter()
                .filter_map(|k| project(k))
                .find(|p| ready(p));
            let choice = favourite.or_else(|| {
                // Anything else has to be cheap or close to the heart.
                PROJECTS.iter().find(|p| {
                    ready(p)
                        && (p.yearly <= 9
                            || p.requires
                                .iter()
                                .filter_map(|k| tech(k))
                                .any(|t| likes.likes.contains(&t.branch)))
                })
            });
            if let Some(p) = choice {
                self.lab_order(
                    content,
                    id,
                    LabOrder::StartProject {
                        project: p.key.into(),
                    },
                );
            }
        }
        // Friends are asked to share the bill.
        let lonely = self.st().industry.nations[id]
            .research
            .projects
            .iter()
            .find(|r| {
                r.partner.is_none()
                    && r.done * 2 < r.need
                    && project(&r.project).is_some_and(|p| p.shared)
            })
            .map(|r| r.project.clone());
        if let Some(key) = lonely
            && self.ai_chance(id, "invite", 10)
        {
            let mut friends = self.ai_friends(id, 25);
            friends.truncate(4);
            for target in friends {
                let order = LabOrder::InvitePartner {
                    project: key.clone(),
                    target: target.clone(),
                };
                if self.ai_would_work(content, id, &target, &order) {
                    self.lab_order(content, id, order);
                    return;
                }
            }
        }
    }
    /// Powers this one gets on with, best friends first.
    fn ai_friends(&self, id: &CountryId, least: i32) -> Vec<CountryId> {
        let state = self.st();
        let mut out: Vec<(i32, CountryId)> = state
            .nations
            .keys()
            .filter(|c| *c != id)
            .map(|c| (state.opinion(id, c), c.clone()))
            .filter(|(o, _)| *o >= least)
            .collect();
        out.sort_by(|a, b| b.cmp(a));
        out.into_iter().map(|(_, c)| c).collect()
    }
    /// Legal, and the other side would say yes. The player gets at most two letters
    /// at a time and one from each government.
    fn ai_would_work(
        &self,
        content: &Content,
        id: &CountryId,
        target: &CountryId,
        order: &LabOrder,
    ) -> bool {
        let offers = &self.st().industry.labs.offers;
        let room =
            target != &self.player || offers.len() < 2 && !offers.iter().any(|o| &o.from == id);
        room && self.lab_terms(content, id, order).is_ok_and(|q| {
            target == &self.player || q.acceptance.as_ref().is_none_or(Acceptance::accepted)
        })
    }
    fn ai_joint_work(&mut self, content: &Content, id: &CountryId) {
        if self.nation(id).influence < 3000 || !self.ai_chance(id, "joint", 9) {
            return;
        }
        let mut friends = self.ai_friends(id, 15);
        friends.truncate(4);
        let mine: Vec<String> = self.st().industry.nations[id]
            .research
            .active
            .iter()
            .map(|a| a.tech.clone())
            .collect();
        for target in friends {
            for key in &mine {
                let order = LabOrder::ProposeJoint {
                    target: target.clone(),
                    tech: key.clone(),
                };
                if tech(key).is_some_and(|t| t.era >= 1)
                    && self.ai_fork(content, &target, key)
                    && self.ai_would_work(content, id, &target, &order)
                {
                    self.lab_order(content, id, order);
                    return;
                }
            }
        }
    }
    fn ai_licence(&mut self, content: &Content, id: &CountryId) {
        if self.nation(id).influence < 2500
            || self.cash_reserve(content, id, 300) <= 0
            || !self.ai_chance(id, "licence", 8)
        {
            return;
        }
        let mut sellers = self.ai_friends(id, 5);
        sellers.truncate(6);
        // What the teams are on is worth most; otherwise the dearest gap.
        let r = &self.st().industry.nations[id].research;
        let mut wanted: Vec<&'static Tech> =
            r.active.iter().filter_map(|a| tech(&a.tech)).collect();
        wanted.sort_by_key(|t| std::cmp::Reverse((t.cost(), t.key)));
        for t in wanted {
            if self.research_left(id, t) * 100 < self.research_cost(id, t).0 * 60 {
                continue;
            }
            for target in &sellers {
                let order = LabOrder::BuyLicence {
                    target: target.clone(),
                    tech: t.key.into(),
                };
                if self.ai_would_work(content, id, target, &order) {
                    self.lab_order(content, id, order);
                    return;
                }
            }
        }
    }
    fn ai_controls(&mut self, content: &Content, id: &CountryId) {
        let state = self.st();
        let mended = state
            .industry
            .labs
            .controls
            .iter()
            .find(|c| &c.owner == id && state.opinion(id, &c.target) > -10)
            .map(|c| c.target.clone());
        if let Some(target) = mended {
            self.lab_order(content, id, LabOrder::SetControl { target, on: false });
            return;
        }
        let held = state
            .industry
            .labs
            .controls
            .iter()
            .filter(|c| &c.owner == id)
            .count();
        let odds = 1 + self.assertiveness(content, id) / 20;
        if held >= 3 || self.nation(id).influence < 4000 || !self.ai_chance(id, "controls", odds) {
            return;
        }
        let state = self.st();
        // Only a government with something to hide closes its doors.
        let guarded = |c: &CountryId| {
            state.industry.nations[c]
                .research
                .known()
                .filter(|t| t.branch.guarded())
                .count()
        };
        let mine = guarded(id);
        let target = state
            .nations
            .keys()
            .filter(|c| {
                *c != id
                    && state.opinion(id, c) <= -45
                    && !state.industry.labs.controls(id, c)
                    && guarded(c) < mine
            })
            .min_by_key(|c| (state.opinion(id, c), (*c).clone()))
            .cloned();
        if let Some(target) = target {
            self.lab_order(content, id, LabOrder::SetControl { target, on: true });
        }
    }
}
