//! Great projects: several technologies, a yearly bill and years of work. Friendly
//! powers can share some of them. Costs, times and effects are AUTHORED GAME VALUES.
use super::*;
use EffectKind as K;
use TechEffect::*;

#[derive(Clone, Copy, Debug)]
pub struct GreatProject {
    pub key: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub text: &'static str,
    pub requires: &'static [&'static str],
    /// Basis points of GDP a year while the work goes on.
    pub yearly: i32,
    pub days: u32,
    /// A friendly power can join, share the bill and the result.
    pub shared: bool,
    /// Technology that becomes a quarter cheaper to research.
    pub helps: Option<&'static str>,
    pub effects: &'static [TechEffect],
}
/// Percent off the technology a finished project prepares.
pub const PROJECT_HELP: i32 = 25;
/// Percent of the yearly cost each of two partners pays.
pub const PARTNER_SHARE: i32 = 60;

#[allow(clippy::too_many_arguments)]
const fn p(
    key: &'static str,
    name: &'static str,
    icon: &'static str,
    text: &'static str,
    requires: &'static [&'static str],
    yearly: i32,
    years: u32,
    shared: bool,
    helps: Option<&'static str>,
    effects: &'static [TechEffect],
) -> GreatProject {
    GreatProject {
        key,
        name,
        icon,
        text,
        requires,
        yearly,
        days: years * 365,
        shared,
        helps,
        effects,
    }
}
#[rustfmt::skip]
pub static PROJECTS: [GreatProject; 18] = [
    p("seed_vault", "National Seed Vault", "plant", "A cold room, a thick door and every harvest there ever was.", &["cold_chains", "genome_mapping"], 3, 2, true, Some("engineered_crops"), &[Output(Good::Grain, 2), Nation(K::EnvoyEffect, 3)]),
    p("vaccine_programme", "National Vaccine Programme", "first_aid", "Cold boxes, patient nurses and a schedule for everyone.", &["universal_vaccination", "genome_mapping"], 6, 3, false, Some("messenger_vaccines"), &[Nation(K::PublicMood, 1), Output(Good::Pharma, 3)]),
    p("desalination_works", "Great Desalination Works", "drop", "The sea, minus the salt, delivered to the fields.", &["drip_irrigation", "combined_cycle"], 8, 4, false, None, &[Output(Good::Grain, 4), Nation(K::PublicMood, 1)]),
    p("great_port", "Great Port", "anchor", "Deep enough for any ship and dull enough to be on time.", &["container_logistics", "computer_aided_design"], 9, 4, false, None, &[Freight(12), Output(Good::Consumer, 3)]),
    p("rail_network", "National High-Speed Network", "train", "Every large city within three hours of every other.", &["high_speed_rail", "computer_aided_design"], 14, 6, false, None, &[Nation(K::Production, 2), Saves(Good::Oil, 4), CleanAir(3), Prestige(2)]),
    p("motorway_ring", "Continental Motorway Ring", "path", "Four thousand kilometres and, eventually, a place to eat.", &["smart_motorways", "computer_aided_design"], 12, 5, false, None, &[Nation(K::Production, 2), Output(Good::Vehicles, 4)]),
    p("science_city", "University City", "graduation", "Lecture halls, cheap rent and very good arguments.", &["open_universities", "lifelong_learning"], 7, 4, false, None, &[Nation(K::Research, 4), Prestige(2)]),
    p("closed_city", "Closed Science City", "castle_turret", "It is not on the map, but the laboratories are excellent.", &["academy_cities", "strong_encryption"], 7, 4, false, None, &[Nation(K::Research, 3), Secrecy(20), Nation(K::Covert, 4)]),
    p("supercomputer", "National Supercomputer", "cpu", "It fills a hall, drinks a river and predicts tomorrow's rain.", &["many_core_processors", "smart_grids"], 8, 3, true, Some("machine_learning"), &[Nation(K::Research, 3), Prestige(2)]),
    p("power_spine", "Continental Power Grid", "lightning", "Wind from the north lights kitchens in the south.", &["smart_grids", "wind_farms"], 11, 5, true, Some("grid_batteries"), &[Nation(K::Production, 1), Saves(Good::Coal, 6), Saves(Good::Gas, 6)]),
    p("great_collider", "Great Collider", "atom", "Two very small things, thrown together at enormous cost.", &["many_core_processors", "open_universities"], 9, 6, true, Some("quantum_computing"), &[Nation(K::Research, 4), Prestige(4)]),
    p("navigation_fleet", "Navigation Constellation", "compass", "Thirty satellites, so that nobody else can switch yours off.", &["satellite_navigation", "cyber_defence"], 10, 4, true, Some("self_driving_freight"), &[Nation(K::Combat, 1), Output(Good::Services, 2), Nation(K::InfluenceGain, 4), Prestige(2)]),
    p("space_station", "Space Station", "rocket_launch", "Six people, one kitchen and a view that ends arguments.", &["satellite_navigation", "industrial_robotics"], 15, 6, true, Some("orbital_workshops"), &[Nation(K::Research, 3), Nation(K::InfluenceGain, 5), Prestige(8)]),
    p("fusion_experiment", "Great Fusion Experiment", "fire", "Thirty years away, and this time with a building.", &["smart_grids", "advanced_alloys"], 9, 7, true, Some("fusion_power"), &[Nation(K::Research, 2), Prestige(4)]),
    p("missile_shield", "National Missile Shield", "shield_star", "A roof over the whole country. It leaks a little.", &["virtual_test_range", "missile_defence"], 16, 6, false, Some("orbital_warning"), &[Nation(K::Combat, 3), Nation(K::PublicMood, 1)]),
    p("sea_wall", "Great Sea Defences", "waves", "The tide is asked, politely and in concrete, to stay out.", &["earth_observation", "modular_construction"], 10, 6, false, Some("climate_proof_harvests"), &[Nation(K::PublicMood, 1), BuildSpeed(4), Prestige(2)]),
    p("moon_base", "Moon Base", "flag", "No air, no water, and already a dispute about parking.", &["orbital_workshops", "general_ai"], 20, 8, true, Some("asteroid_prospecting"), &[Nation(K::Research, 4), Nation(K::InfluenceGain, 6), Prestige(12)]),
    p("fusion_plant", "First Fusion Plant", "atom", "The small star goes on the grid and nobody notices.", &["fusion_power", "deep_geothermal"], 18, 7, true, None, &[Nation(K::Production, 3), Saves(Good::Coal, 10), Saves(Good::Gas, 10), Prestige(8)]),
];
pub fn project(key: &str) -> Option<&'static GreatProject> {
    PROJECTS.iter().find(|p| p.key == key)
}
/// Work under way, kept with the government that leads it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProjectRun {
    pub project: String,
    /// Hundredths of a day done and needed.
    pub done: i64,
    pub need: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub partner: Option<CountryId>,
}
impl ProjectRun {
    /// Percent of the yearly bill the leading government carries.
    pub fn share(&self) -> i32 {
        if self.partner.is_some() {
            PARTNER_SHARE
        } else {
            100
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectStatus {
    Built(CampaignDay),
    /// Leading government of the running project.
    Running(CountryId),
    Ready,
    Locked(String),
}
fn bill(p: &GreatProject) -> String {
    format!("Building: {}", p.name)
}

impl World {
    pub fn project_status(&self, id: &CountryId, p: &GreatProject) -> ProjectStatus {
        let Some(n) = self.national_industry(id) else {
            return ProjectStatus::Locked("Not available.".into());
        };
        if let Some(day) = n.research.built.get(p.key) {
            return ProjectStatus::Built(*day);
        }
        if let Some((lead, _)) = self.project_run(id, p.key) {
            return ProjectStatus::Running(lead.clone());
        }
        let missing: Vec<&str> = p
            .requires
            .iter()
            .filter(|k| !n.research.known.contains(**k))
            .filter_map(|k| tech(k))
            .map(|t| t.name)
            .collect();
        if missing.is_empty() {
            ProjectStatus::Ready
        } else {
            ProjectStatus::Locked(format!("Needs {} first.", missing.join(" and ")))
        }
    }
    /// The run of a project this government leads or shares, with its leader.
    pub fn project_run(&self, id: &CountryId, key: &str) -> Option<(&CountryId, &ProjectRun)> {
        self.strategy
            .as_ref()?
            .industry
            .nations
            .iter()
            .find_map(|(lead, n)| {
                n.research
                    .projects
                    .iter()
                    .find(|r| r.project == key && (lead == id || r.partner.as_ref() == Some(id)))
                    .map(|r| (lead, r))
            })
    }
    /// Hundredths of a day of work done each day; nothing moves while the Treasury is empty.
    pub fn project_pace(&self, lead: &CountryId) -> i64 {
        let Some(n) = self.national_industry(lead) else {
            return 0;
        };
        if self.countries[lead].available_cash().0 <= 0 {
            0
        } else if n.research.focus == ResearchFocus::GrandProjects {
            130
        } else {
            100
        }
    }
    pub(super) fn project_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        p: &GreatProject,
        q: &mut Quote,
    ) -> Result<(), String> {
        match self.project_status(actor, p) {
            ProjectStatus::Built(_) => return Err("Already built.".into()),
            ProjectStatus::Running(_) => return Err("Already under way.".into()),
            ProjectStatus::Locked(why) => return Err(why),
            ProjectStatus::Ready => {}
        }
        let r = &self.st().industry.nations[actor].research;
        let most = r.project_limit();
        if r.projects.len() >= most {
            return Err(if most == 1 {
                "One great project at a time. A focus on grand projects allows two.".into()
            } else {
                "Two great projects are as many as you can lead.".into()
            });
        }
        if self.countries[actor].available_cash().0 <= bps(content, actor, p.yearly) {
            return Err(format!(
                "Keep a year's cost in the Treasury before you begin: {}.",
                money_text(bps(content, actor, p.yearly))
            ));
        }
        let pace = self.project_pace(actor).max(1);
        q.days = Some((i64::from(p.days) * 100 / pace) as u32);
        q.lines.push(format!(
            "Costs {} a year until it is finished",
            money_text(bps(content, actor, p.yearly))
        ));
        for e in p.effects {
            q.lines
                .push(format!("Then {}", tech_effect_text(content, actor, e)));
        }
        if let Some(t) = p.helps.and_then(tech) {
            q.lines
                .push(format!("{} becomes {PROJECT_HELP}% cheaper", t.name));
        }
        if !self.st().industry.labs.first_built.contains_key(p.key) {
            q.lines.push("First in the world: +3 prestige".into());
        }
        if p.shared {
            q.lines
                .push("A friendly power can join later and share the bill".into());
        }
        Ok(())
    }
    pub(super) fn begin_project(&mut self, id: &CountryId, p: &'static GreatProject) {
        self.nation_mut(id)
            .set_modifier(&bill(p), K::Income, -p.yearly);
        self.research_mut(id).projects.push(ProjectRun {
            project: p.key.into(),
            done: 0,
            need: i64::from(p.days) * 100,
            partner: None,
        });
    }
    pub(super) fn stop_project(&mut self, lead: &CountryId, key: &str) {
        let Some(p) = project(key) else {
            return;
        };
        let r = self.research_mut(lead);
        let Some(at) = r.projects.iter().position(|r| r.project == key) else {
            return;
        };
        let run = r.projects.remove(at);
        for id in run.partner.iter().chain([lead]) {
            self.nation_mut(id).set_modifier(&bill(p), K::Income, 0);
        }
    }
    /// A partner shares the bill from today and the result at the end.
    pub(super) fn join_project(&mut self, lead: &CountryId, partner: &CountryId, key: &str) {
        let Some(p) = project(key) else {
            return;
        };
        let Some(run) = self
            .research_mut(lead)
            .projects
            .iter_mut()
            .find(|r| r.project == key)
        else {
            return;
        };
        run.partner = Some(partner.clone());
        // Two sets of laboratories finish the rest a fifth sooner.
        run.need -= (run.need - run.done) / 5;
        for id in [lead, partner] {
            self.nation_mut(id).set_modifier(
                &bill(p),
                K::Income,
                -(p.yearly * PARTNER_SHARE / 100).max(1),
            );
        }
    }
    fn leave_project(&mut self, lead: &CountryId, key: &str) {
        let Some(p) = project(key) else {
            return;
        };
        if let Some(run) = self
            .research_mut(lead)
            .projects
            .iter_mut()
            .find(|r| r.project == key)
            && let Some(partner) = run.partner.take()
        {
            self.nation_mut(&partner)
                .set_modifier(&bill(p), K::Income, 0);
            self.nation_mut(lead)
                .set_modifier(&bill(p), K::Income, -p.yearly);
        }
    }
    pub(super) fn step_projects(&mut self, content: &Content, ids: &[CountryId]) {
        for id in ids {
            if self.st().industry.nations[id].research.projects.is_empty() {
                continue;
            }
            let pace = self.project_pace(id);
            let mut finished = vec![];
            let mut quarrels = vec![];
            for run in &self.st().industry.nations[id].research.projects {
                if let Some(other) = &run.partner
                    && (self.st().opinion(id, other) < -25 || self.st().at_war(id, other))
                {
                    quarrels.push((run.project.clone(), other.clone()));
                }
            }
            for (key, other) in quarrels {
                self.leave_project(id, &key);
                let title = project(&key).map_or("", |p| p.name);
                let text = format!(
                    "{} and {} no longer build the {title} together.",
                    name(content, id),
                    name(content, &other)
                );
                self.world_news(&[id, &other], &text);
            }
            for run in &mut self.research_mut(id).projects {
                run.done += pace;
                if run.done >= run.need {
                    finished.push(run.clone());
                }
            }
            for run in finished {
                self.finish_project(content, id, &run);
            }
        }
    }
    fn finish_project(&mut self, content: &Content, lead: &CountryId, run: &ProjectRun) {
        let Some(p) = project(&run.project) else {
            return;
        };
        self.stop_project(lead, p.key);
        let day = self.day;
        let labs = &mut self.st_mut().industry.labs;
        let first = !labs.first_built.contains_key(p.key);
        if first {
            labs.first_built.insert(p.key.into(), lead.clone());
        }
        let partner = run.partner.as_ref();
        for id in partner.into_iter().chain([lead]) {
            self.research_mut(id).built.insert(p.key.into(), day);
            self.grant_effects(id, p.name, p.effects);
            if first {
                self.nation_mut(id).gain_prestige(3);
            }
        }
        let who = match partner {
            Some(other) => {
                self.st_mut().shift_opinion(lead, other, 8);
                format!("{} and {}", name(content, lead), name(content, other))
            }
            None => name(content, lead),
        };
        let text = if partner.is_some() {
            format!("{who} complete the {} together.", p.name)
        } else {
            format!("{who} completes its {}.", p.name)
        };
        if first || partner.is_some() || lead == &self.player {
            let involved: Vec<&CountryId> = partner.into_iter().chain([lead]).collect();
            self.world_news(&involved, &text);
        }
    }
}
