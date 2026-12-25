//! Living marks: small plates that show what is happening where. Every mark follows from
//! the simulation, is explained on hover and opens the panel that deals with it.
//!
//! Another system adds its marks with one function in [`SOURCES`]; placement, crowding,
//! hover, clicks and motion are taken care of here.
use super::Layer;
use crate::{
    Tab,
    grand::{lens::Lens, nation_color, theatre::OURS},
    material, theme,
};
use eframe::egui::{self, Align2, Color32, Pos2, Rect, Stroke, StrokeKind, Vec2};
use sim_core::{
    Content, CountryId, CrisisPhase, FlashpointId, NuclearRank, Shock, StrategyState, Ties,
    UnrestStage, World,
};

/// Position and name of a settlement.
pub(super) type Town = ([f32; 2], String);
/// What a source of marks can read.
pub(super) struct Scene<'a> {
    pub content: &'a Content,
    pub world: &'a World,
    pub state: &'a StrategyState,
    pub layer: Layer,
    /// Points per degree.
    pub scale: f32,
    /// Capital of a government, or the middle of a state without one.
    pub seat: &'a dyn Fn(&str) -> Option<[f32; 2]>,
    /// Large towns of a country other than its capital, largest first.
    pub towns: &'a dyn Fn(&str) -> Vec<Town>,
    /// The middle of the largest state in a region.
    pub region: &'a dyn Fn(&str) -> Option<[f32; 2]>,
}
impl Scene<'_> {
    pub fn name(&self, code: &str) -> String {
        self.content
            .country(&CountryId(code.into()))
            .map(|c| c.name.clone())
            .or_else(|| {
                let rules = self.content.strategy.as_ref()?;
                rules.minor(code).map(|m| m.name.clone())
            })
            .unwrap_or_else(|| code.into())
    }
    fn lens(&self, lens: Lens) -> bool {
        self.layer == Layer::Lens(lens)
    }
}
/// One thing worth knowing about one place.
pub(super) struct Mark {
    /// Longitude and latitude.
    pub at: [f32; 2],
    /// Marks with the same key share one row.
    pub key: String,
    pub icon: &'static str,
    pub tone: Color32,
    pub title: String,
    pub text: String,
    /// 100 is a coup; above 80 the mark pulses and always finds room.
    pub weight: i32,
    /// Smallest scale, in points per degree, at which the mark appears.
    pub from: f32,
    /// Share of work done, drawn along the lower edge.
    pub progress: Option<f32>,
    /// A strength printed beside the sign.
    pub count: Option<i32>,
    /// Government and panel a click opens.
    pub code: String,
    pub tab: Tab,
}
impl Mark {
    /// Its name, for the few marks that carry one on the map.
    fn caption(&self) -> Option<&str> {
        self.key.ends_with(NAMED).then_some(self.title.as_str())
    }
    fn width(&self) -> f32 {
        if let Some(name) = self.caption() {
            PLATE + 7.0 * name.chars().count() as f32 + 4.0
        } else if self.count.is_some() {
            PLATE * 2.1
        } else {
            PLATE
        }
    }
}
/// Everything that puts marks on the map, one line per system.
const SOURCES: &[fn(&Scene, &mut Vec<Mark>)] = &[
    unrest,
    crises,
    flashpoints,
    sanctions,
    projects,
    works,
    passages,
    plants,
    connections,
    uprisings,
    markets,
    envoys,
    embassies,
    forces,
    weapons,
];
/// The world fits on screen at about 5 points per degree, Europe at 25.
const WORLD: f32 = 0.0;
const CONTINENT: f32 = 11.0;
const REGION: f32 = 20.0;
const COUNTRY: f32 = 34.0;

const PLATE: f32 = 24.0;
const GAP: f32 = 2.0;
/// End of the key of a mark that shows its name.
const NAMED: &str = ":named";
/// Marks at least this heavy pulse and are never left out.
const URGENT: i32 = 80;

fn unrest(s: &Scene, out: &mut Vec<Mark>) {
    for (id, polity) in &s.state.politics.countries {
        let (weight, from, icon, tone) = match polity.stage {
            UnrestStage::Calm => continue,
            UnrestStage::Protests => (34, REGION, "megaphone", theme::WARN),
            UnrestStage::Strikes => (52, CONTINENT, "users_three", theme::WARN),
            UnrestStage::Crisis => (84, WORLD, "fist", theme::BAD),
            UnrestStage::Uprising => (100, WORLD, "fire", theme::BAD),
        };
        let Some(at) = (s.seat)(&id.0) else { continue };
        let loudest = polity.movements.iter().max_by_key(|m| m.support);
        let demand = loudest.map_or(String::new(), |m| {
            format!(
                " {} {} {}.",
                m.leader.label(),
                if m.defending { "defend" } else { "want" },
                m.law.label()
            )
        });
        let what = polity
            .upheaval
            .as_ref()
            .map_or(polity.stage.label(), |u| u.kind.label());
        out.push(Mark {
            at,
            key: id.0.clone(),
            icon,
            tone,
            title: format!("{}: {}", s.name(&id.0), what.to_lowercase()),
            text: format!("Unrest stands at {}.{demand}", polity.unrest),
            weight,
            from: if s.lens(Lens::Unrest) { WORLD } else { from },
            progress: None,
            count: None,
            code: id.0.clone(),
            tab: if *id == s.world.player {
                Tab::Factions
            } else {
                Tab::Diplomacy
            },
        });
    }
}
fn crises(s: &Scene, out: &mut Vec<Mark>) {
    for c in &s.state.statecraft.crises {
        let place = c.demand.place().unwrap_or(&c.target.0);
        let Some(at) = (s.seat)(place) else { continue };
        let brink = c.phase == CrisisPhase::Brink;
        out.push(Mark {
            at,
            key: place.into(),
            icon: "warning",
            tone: if brink { theme::BAD } else { theme::WARN },
            title: format!(
                "Crisis: {} and {}",
                s.name(&c.claimant.0),
                s.name(&c.target.0)
            ),
            text: format!(
                "{}'s demand: “{}”. {}, escalation {} of 100.",
                s.name(&c.claimant.0),
                c.demand.label(),
                c.phase.label(),
                c.escalation
            ),
            weight: if brink { 96 } else { 86 },
            from: WORLD,
            count: None,
            progress: Some(c.escalation as f32 / 100.0),
            code: c.target.0.clone(),
            tab: Tab::Council,
        });
    }
}
/// Suspected programmes, as the player's own service sees them. Known powers and what
/// they have are marked on the nuclear map only.
fn weapons(s: &Scene, out: &mut Vec<Mark>) {
    let me = &s.world.player;
    for id in s.state.nations.keys() {
        let known = s.world.nuclear_estimate(me, id);
        let (weight, from, tone) = match known.rank {
            NuclearRank::Armed if s.lens(Lens::Nuclear) => (22, WORLD, theme::MUTED),
            NuclearRank::Unconfirmed | NuclearRank::Suspected => (44, CONTINENT, theme::WARN),
            NuclearRank::Proven => (66, WORLD, theme::BAD),
            _ => continue,
        };
        let Some(at) = (s.seat)(&id.0) else { continue };
        let stage = known.stage.map_or(String::new(), |p| {
            format!(" Stage: {}.", p.label().to_lowercase())
        });
        let size = if known.high > 0 {
            format!(" Arsenal: {}.", known.size.to_lowercase())
        } else {
            String::new()
        };
        out.push(Mark {
            at,
            key: id.0.clone(),
            icon: "radioactive",
            tone,
            title: format!("{}: {}", s.name(&id.0), known.rank.label().to_lowercase()),
            text: if size.is_empty() && stage.is_empty() {
                format!(
                    "Your service is {}% sure.",
                    known.suspicion.max(known.confidence)
                )
            } else {
                format!("{size}{stage}").trim().into()
            },
            weight,
            from: if s.lens(Lens::Nuclear) { WORLD } else { from },
            progress: None,
            count: None,
            code: id.0.clone(),
            tab: Tab::Military,
        });
    }
}
/// Where the mark of a long dispute stands: near its middle, on nobody's capital.
fn dispute(id: FlashpointId) -> [f32; 2] {
    match id {
        FlashpointId::Korea => [127.2, 38.2],
        FlashpointId::Taiwan => [119.6, 24.2],
        FlashpointId::Kashmir => [75.4, 34.5],
        FlashpointId::Gulf => [51.6, 27.0],
        FlashpointId::Levant => [35.8, 32.6],
        FlashpointId::Balkans => [20.6, 42.9],
        FlashpointId::Horn => [39.0, 14.7],
        FlashpointId::SouthChinaSea => [113.6, 11.8],
        FlashpointId::Caucasus => [44.6, 40.9],
        FlashpointId::GreatLakes => [28.8, -2.0],
        FlashpointId::Andes => [-73.6, 5.6],
    }
}
fn flashpoints(s: &Scene, out: &mut Vec<Mark>) {
    let all = s.lens(Lens::Flashpoints);
    for f in &s.state.statecraft.flashpoints {
        if f.is_settled() && !all {
            continue;
        }
        let info = f.id.info();
        let (from, tone) = match f.heat {
            70.. => (WORLD, theme::BAD),
            55.. => (8.0, theme::WARN),
            40.. => (CONTINENT, theme::WARN),
            _ => (REGION, theme::MUTED),
        };
        out.push(Mark {
            at: dispute(f.id),
            key: info.name.into(),
            icon: if f.is_settled() { "peace" } else { info.icon },
            tone: if f.is_settled() { theme::GOOD } else { tone },
            title: format!("Flashpoint: {}", info.name),
            text: if f.is_settled() {
                "Settled for now.".into()
            } else {
                format!("Heat {} of 100. {}", f.heat, info.text)
            },
            weight: if f.heat >= 75 { 82 } else { 20 + f.heat / 2 },
            from: if all { WORLD } else { from },
            count: None,
            progress: Some(f.heat as f32 / 100.0),
            code: info.places[0].0.into(),
            tab: Tab::Council,
        });
    }
}
fn sanctions(s: &Scene, out: &mut Vec<Mark>) {
    let Some(trade) = s.world.trade_state() else {
        return;
    };
    let mut targets: Vec<&CountryId> = trade.sanctions.iter().map(|c| &c.target).collect();
    targets.sort();
    targets.dedup();
    for target in targets {
        let Some(at) = (s.seat)(&target.0) else {
            continue;
        };
        let by: Vec<String> = trade
            .sanctions
            .iter()
            .filter(|c| &c.target == target)
            .map(|c| {
                let stage = s.world.sanctions_stage(s.content, c);
                format!("{} ({})", s.name(&c.by.0), lower(&stage))
            })
            .collect();
        out.push(Mark {
            at,
            key: target.0.clone(),
            icon: "prohibit",
            tone: theme::WARN,
            title: format!("Sanctions on {}", s.name(&target.0)),
            text: format!("Imposed by {}.", by.join(", ")),
            weight: 40,
            from: CONTINENT,
            progress: None,
            count: None,
            code: target.0.clone(),
            tab: Tab::Diplomacy,
        });
    }
}
fn lower(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map_or(String::new(), |c| c.to_lowercase().chain(chars).collect())
}
/// Great projects the player leads or shares. Those of others stay their own business.
fn projects(s: &Scene, out: &mut Vec<Mark>) {
    let me = &s.world.player;
    for (lead, n) in &s.state.industry.nations {
        for run in &n.research.projects {
            if lead != me && run.partner.as_ref() != Some(me) {
                continue;
            }
            let (Some(project), Some(at)) = (sim_core::project(&run.project), (s.seat)(&lead.0))
            else {
                continue;
            };
            let share = run.done as f32 / run.need.max(1) as f32;
            let partner = run.partner.as_ref().map_or(String::new(), |p| {
                let other = if p == me { lead } else { p };
                format!(" Built together with {}.", s.name(&other.0))
            });
            out.push(Mark {
                at,
                key: lead.0.clone(),
                icon: project.icon,
                tone: theme::SCIENCE,
                title: project.name.into(),
                text: format!("Great project, {:.0}% built.{partner}", share * 100.0),
                weight: 48,
                from: CONTINENT,
                count: None,
                progress: Some(share),
                code: me.0.clone(),
                tab: Tab::Research,
            });
        }
    }
}
/// Middle of a province, or the seat of a smaller state.
fn ground(s: &Scene, province: &str) -> Option<[f32; 2]> {
    match sim_core::province_profile(province) {
        Some(p) => Some(p.at.map(|v| v as f32 / 10.0)),
        None => (s.seat)(province),
    }
}
/// The player's building sites stand in the province where they are.
fn works(s: &Scene, out: &mut Vec<Mark>) {
    let from = if s.lens(Lens::Industry) || s.lens(Lens::Factories) {
        CONTINENT
    } else {
        COUNTRY
    };
    let me = &s.world.player;
    let Some(n) = s.state.industry.nations.get(me).filter(|_| s.scale >= from) else {
        return;
    };
    // Crews in training and modernised plants have no single place.
    for site in crate::grand::economy::ordered(s.world) {
        let Some(at) = ground(s, &site.place) else {
            continue;
        };
        out.push(Mark {
            at,
            key: format!("site:{}:{}", site.place, site.title),
            icon: "hard_hat",
            tone: theme::ECONOMY,
            text: match site.days {
                Some(days) => format!("{:.0}% built, about {days} days left.", site.done * 100.0),
                None => "Waiting for money.".into(),
            },
            title: site.title,
            weight: 24,
            from,
            count: None,
            progress: Some(site.done),
            code: site.place,
            tab: Tab::Provinces,
        });
    }
    let mut towns = (s.towns)(&me.0).into_iter();
    for work in &n.works {
        let site = s.state.provinces.sites.get(&work.id);
        let place = site.map(|x| s.world.province_name(s.content, &x.province));
        let (at, key, place, code, tab) = match (site, place) {
            (Some(x), Some(name)) => {
                let Some(at) = ground(s, &x.province) else {
                    continue;
                };
                let key = format!("works:{}", x.province);
                (
                    at,
                    key,
                    format!("In {name}."),
                    x.province.clone(),
                    Tab::Provinces,
                )
            }
            _ => {
                let Some((at, town)) = towns.next() else {
                    continue;
                };
                let key = format!("works:{town}");
                let place = format!("Shown near {town} as a symbol.");
                (at, key, place, me.0.clone(), Tab::Industry)
            }
        };
        let share = work.done as f32 / work.days.max(1) as f32;
        out.push(Mark {
            at,
            key,
            icon: "hard_hat",
            tone: theme::ECONOMY,
            title: work.kind.title(),
            text: if work.done == 0 {
                format!("Waiting for a crew. {place}")
            } else {
                format!(
                    "{:.0}% built, {} days of work left. {place}",
                    share * 100.0,
                    work.days.saturating_sub(work.done)
                )
            },
            weight: 24,
            from,
            count: None,
            progress: Some(share),
            code,
            tab,
        });
    }
}
/// Roads, ports and grids the player pays for or hosts.
fn connections(s: &Scene, out: &mut Vec<Mark>) {
    let me = &s.world.player;
    for w in &s.state.provinces.projects {
        let hosted = s.state.province_holder(&w.province) == Some(me.0.as_str());
        if &w.payer != me && !hosted {
            continue;
        }
        let Some(at) = ground(s, &w.province) else {
            continue;
        };
        let powers = sim_core::province_profile(&w.province).is_some();
        let stuck = w.trouble.filter(|_| &w.payer == me);
        let payer = if &w.payer == me {
            String::new()
        } else {
            format!(" Paid by {}.", s.name(&w.payer.0))
        };
        out.push(Mark {
            at,
            key: format!("works:{}", w.province),
            icon: crate::grand::provinces::work_icon(w.work),
            tone: if stuck.is_some() {
                theme::WARN
            } else {
                theme::ECONOMY
            },
            title: format!(
                "{} in {}",
                w.work.label(),
                s.world.province_name(s.content, &w.province)
            ),
            text: match stuck {
                Some((kind, _)) => format!("Work has stopped: {}.{payer}", lower(kind.label())),
                None => format!(
                    "{}% built, {} days of work left.{payer}",
                    w.percent(),
                    w.days.saturating_sub(w.done)
                ),
            },
            weight: if stuck.is_some() { 52 } else { 26 },
            from: if stuck.is_some() || s.lens(Lens::Roads) {
                CONTINENT
            } else {
                COUNTRY
            },
            count: None,
            progress: Some(w.done as f32 / w.days.max(1) as f32),
            code: w.province.clone(),
            tab: if powers {
                Tab::Provinces
            } else {
                Tab::Influence
            },
        });
    }
}
/// Narrow seas: always shown in their own map mode, elsewhere only when in trouble.
fn passages(s: &Scene, out: &mut Vec<Mark>) {
    let me = &s.world.player;
    for strait in sim_core::Strait::ALL {
        let Some(v) = s.world.strait_view(s.content, me, *strait) else {
            continue;
        };
        let lens = s.lens(Lens::Routes);
        let grip = v.grip.max(v.own_grip);
        let calm = grip < sim_core::STRAIT_THREATENED;
        if calm && !lens {
            continue;
        }
        let closed = grip >= sim_core::STRAIT_CLOSED;
        let mut text = format!(
            "{} {}% of your trade passes here.",
            match (calm, closed) {
                (true, _) => "Ships pass freely.",
                (_, true) => "Almost no ships pass.",
                _ => "Ships are delayed and insurance costs rise.",
            },
            (v.reliance + 5) / 10
        );
        for (why, n) in v.causes.iter().take(4) {
            text += &format!("\n{why}: +{}% danger", (n + 5) / 10);
        }
        out.push(Mark {
            at: strait.info().at.map(|x| x as f32 / 10.0),
            key: format!(
                "strait:{}{}",
                strait.index(),
                if lens && s.scale >= CONTINENT {
                    NAMED
                } else {
                    ""
                }
            ),
            icon: if strait.info().canal {
                "boat"
            } else {
                "anchor"
            },
            tone: super::routes::danger_color(grip),
            title: strait.label().into(),
            text,
            weight: match (closed, calm) {
                (true, _) if v.reliance >= 80 => 82,
                (true, _) => 70,
                (_, false) => 58,
                _ => 44,
            },
            from: if lens || closed { WORLD } else { CONTINENT },
            count: None,
            progress: None,
            code: format!("route:{}", strait.index()),
            tab: Tab::Industry,
        });
    }
}
/// The player's power stations under construction.
fn plants(s: &Scene, out: &mut Vec<Mark>) {
    let from = if s.lens(Lens::Industry) || s.lens(Lens::Routes) || s.lens(Lens::Roads) {
        CONTINENT
    } else {
        COUNTRY
    };
    let Some(grid) = s.state.routes.grids.get(&s.world.player) else {
        return;
    };
    for p in &grid.plants {
        let Some(at) = ground(s, &p.province) else {
            continue;
        };
        out.push(Mark {
            at,
            key: format!("works:{}", p.province),
            icon: crate::grand::energy::source_icon(p.source),
            tone: theme::ECONOMY,
            title: format!(
                "Power station in {}",
                s.world.province_name(s.content, &p.province)
            ),
            text: format!(
                "{}, {}% built, {} days of work left.",
                p.source.label(),
                p.percent(),
                p.days.saturating_sub(p.done)
            ),
            weight: 30,
            from,
            count: None,
            progress: Some(p.done as f32 / p.days.max(1) as f32),
            code: "power".into(),
            tab: Tab::Industry,
        });
    }
}
/// Uprisings that have reached the streets.
fn uprisings(s: &Scene, out: &mut Vec<Mark>) {
    use sim_core::RebelStage;
    let me = &s.world.player;
    for r in &s.state.rebels.risings {
        let own = r.country == me.0;
        if r.stage < RebelStage::Protest && !own {
            continue;
        }
        let Some(at) = ground(s, &r.home) else {
            continue;
        };
        let powers = sim_core::province_profile(&r.home).is_some();
        let armed = r.armed();
        out.push(Mark {
            at,
            key: format!("rising:{}", r.id),
            icon: match r.stage {
                RebelStage::Discontent | RebelStage::Protest => "megaphone",
                RebelStage::CivilWar => "sword",
                _ => "fist",
            },
            tone: if armed {
                crate::grand::rebellion::REBEL
            } else {
                theme::WARN
            },
            title: s.world.rising_name(s.content, r),
            text: if armed {
                format!("Rebel strength {} of 100.", r.strength)
            } else {
                "Nobody has taken up arms yet.".into()
            },
            weight: match (own, r.stage) {
                (true, _) => 54,
                (_, RebelStage::CivilWar) => 48,
                _ => 28,
            },
            from: if own || r.stage >= RebelStage::Rebellion || s.lens(Lens::Uprisings) {
                CONTINENT
            } else {
                COUNTRY
            },
            count: None,
            progress: armed.then(|| r.strength as f32 / 100.0),
            code: r.home.clone(),
            tab: if powers {
                Tab::Provinces
            } else {
                Tab::Influence
            },
        });
    }
}
fn markets(s: &Scene, out: &mut Vec<Mark>) {
    for e in &s.state.industry.events {
        let Some(region) = &e.region else { continue };
        let Some(at) = (s.region)(region) else {
            continue;
        };
        let (icon, good) = match e.shock {
            Shock::OilSqueeze => ("drop", false),
            Shock::GasSqueeze => ("gas_pump", false),
            Shock::HarvestFailure => ("grains", false),
            Shock::BumperHarvest => ("grains", true),
            Shock::MineClosures => ("mountains", false),
            Shock::ChipShortage => ("cpu", false),
            _ => ("trend_down", false),
        };
        let label = s
            .content
            .strategy
            .as_ref()
            .and_then(|r| r.regions.get(region))
            .map_or(region.as_str(), String::as_str);
        let begun = s.world.day >= e.starts;
        let when = if begun {
            format!("until about {}", crate::grand::short_date(e.ends))
        } else {
            format!("expected around {}", crate::grand::short_date(e.starts))
        };
        out.push(Mark {
            at,
            key: format!("market:{region}"),
            icon,
            tone: if good { theme::GOOD } else { theme::WARN },
            title: format!("{} in {label}", e.shock.label()),
            text: format!("{}. {}", capital(&when), e.shock.advice()),
            weight: if begun { 62 } else { 46 },
            from: 8.0,
            count: None,
            progress: begun.then(|| e.bite(s.world.day) as f32 / 1000.0),
            code: s.world.player.0.clone(),
            tab: Tab::Industry,
        });
    }
}
fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map_or(String::new(), |c| c.to_uppercase().chain(chars).collect())
}
fn desk(s: &Scene, code: &str) -> Tab {
    if s.content.country(&CountryId(code.into())).is_some() {
        Tab::Diplomacy
    } else {
        Tab::Influence
    }
}
fn envoys(s: &Scene, out: &mut Vec<Mark>) {
    let Some(n) = s.state.nations.get(&s.world.player) else {
        return;
    };
    for envoy in &n.envoys {
        let Some(at) = (s.seat)(&envoy.target) else {
            continue;
        };
        out.push(Mark {
            at,
            key: envoy.target.clone(),
            icon: "envelope",
            tone: OURS,
            title: format!("Your envoy in {}", s.name(&envoy.target)),
            text: format!("At work since {}.", crate::grand::short_date(envoy.since)),
            weight: 44,
            from: CONTINENT,
            progress: None,
            count: None,
            code: envoy.target.clone(),
            tab: desk(s, &envoy.target),
        });
    }
}
/// The player's posts abroad, and only trouble or broken ties outside their own mode.
fn embassies(s: &Scene, out: &mut Vec<Mark>) {
    let me = &s.world.player;
    let posts = &s.state.statecraft.embassies;
    for t in posts.troubles.iter().filter(|t| t.involves(me)) {
        let Some(at) = (s.seat)(&t.host.0) else {
            continue;
        };
        out.push(Mark {
            at,
            key: t.host.0.clone(),
            icon: "siren",
            tone: theme::WARN,
            title: "An embassy needs an answer".into(),
            text: format!(
                "{} and {}. Answer before {}.",
                s.name(&t.owner.0),
                s.name(&t.host.0),
                crate::grand::short_date(t.expires)
            ),
            weight: 70,
            from: WORLD,
            progress: None,
            count: None,
            code: t.other(me).0.clone(),
            tab: Tab::Diplomacy,
        });
    }
    let own = s.lens(Lens::Embassies);
    if s.scale < if own { CONTINENT } else { REGION } {
        return;
    }
    let mut post = |code: &str, icon, tone, title: String, text: String, from| {
        if let Some(at) = (s.seat)(code) {
            out.push(Mark {
                at,
                key: code.into(),
                icon,
                tone,
                title,
                text,
                weight: 14,
                from: if own { CONTINENT } else { from },
                progress: None,
                count: None,
                code: code.into(),
                tab: desk(s, code),
            });
        }
    };
    for id in s.state.nations.keys().filter(|id| *id != me) {
        let ties = posts.level(me, id);
        let (icon, tone, from) = match ties {
            Ties::Severed => ("x_circle", theme::BAD, REGION),
            Ties::Interests | Ties::Charge => ("suitcase", theme::WARN, COUNTRY),
            _ => ("suitcase", OURS, COUNTRY),
        };
        let title = format!("{}: {}", s.name(&id.0), lower(ties.label()));
        post(&id.0, icon, tone, title, ties.about().into(), from);
    }
    for e in posts.regional.iter().filter(|e| &e.owner == me) {
        let title = format!("Your embassy in {}", s.name(&e.state));
        let text = format!("Open since {}.", crate::grand::short_date(e.since));
        post(&e.state, "suitcase", OURS, title, text, COUNTRY);
    }
}
/// Standing armies, in the war mode only. Forces on a front are drawn by the front itself.
fn forces(s: &Scene, out: &mut Vec<Mark>) {
    if !s.lens(Lens::Front) {
        return;
    }
    for (id, n) in &s.state.nations {
        let Some(at) = (s.seat)(&id.0) else { continue };
        let total = n.army + n.navy + n.air;
        out.push(Mark {
            at,
            key: id.0.clone(),
            icon: "shield",
            tone: nation_color(s.content, id),
            title: format!("Forces of {}: {total}", s.name(&id.0)),
            text: format!(
                "Army {}, navy {}, air force {}. {}.",
                n.army,
                n.navy,
                n.air,
                n.mobilisation.label()
            ),
            weight: 40 + total / 20,
            from: WORLD,
            count: Some(total),
            progress: Some(n.readiness as f32 / 100.0),
            code: id.0.clone(),
            tab: if *id == s.world.player {
                Tab::Military
            } else {
                Tab::Diplomacy
            },
        });
    }
}

/// A mark that found its place on screen.
pub(super) struct Placed {
    pub rect: Rect,
    pub mark: Mark,
}
impl Placed {
    pub fn urgent(&self) -> bool {
        self.mark.weight >= URGENT
    }
}
/// The troubles of the moment, worst first, for the key that visits them in turn.
pub(super) fn troubles(scene: &Scene) -> Vec<Mark> {
    let mut marks = Vec::new();
    for source in SOURCES {
        source(scene, &mut marks);
    }
    marks.retain(|m| m.weight >= 46 && m.tab != Tab::Research);
    marks.sort_by_key(|m| -m.weight);
    marks
}
/// Marks of the current moment that belong on this zoom level.
pub(super) fn gather(scene: &Scene) -> Vec<Mark> {
    let mut marks = Vec::new();
    for source in SOURCES {
        source(scene, &mut marks);
    }
    marks.retain(|m| scene.scale >= m.from);
    marks
}
/// Place marks in rows beside their anchors, the heaviest first, clear of what is taken.
pub(super) fn arrange(
    marks: Vec<Mark>,
    scale: f32,
    view: Rect,
    project: &dyn Fn([f32; 2]) -> Pos2,
    // Lettering gives way to marks that matter; other marks and fronts never do.
    names: &[Rect],
    taken: &mut Vec<Rect>,
) -> Vec<Placed> {
    let mut rows: Vec<(i32, Vec<Mark>)> = Vec::new();
    {
        let mut at = std::collections::BTreeMap::new();
        for mark in marks {
            let row = *at.entry(mark.key.clone()).or_insert_with(|| {
                rows.push((0, vec![]));
                rows.len() - 1
            });
            rows[row].0 = rows[row].0.max(mark.weight);
            rows[row].1.push(mark);
        }
    }
    rows.sort_by_key(|(weight, _)| -weight);
    let room = match scale {
        s if s < CONTINENT => 1,
        s if s < REGION => 2,
        s if s < COUNTRY => 4,
        _ => 7,
    };
    let mut out = Vec::new();
    for (weight, mut row) in rows {
        row.sort_by_key(|m| -m.weight);
        row.truncate(room);
        let anchor = project(row[0].at);
        if !view.expand(60.0).contains(anchor) {
            continue;
        }
        let width: f32 = row.iter().map(|m| m.width() + GAP).sum();
        let size = Vec2::new(width - GAP, PLATE);
        let lift = PLATE * 0.5 + 11.0;
        let side = size.x * 0.5 + 12.0;
        let options = [
            Vec2::new(0.0, -lift),
            Vec2::new(0.0, lift + 14.0),
            Vec2::new(-side, 0.0),
            Vec2::new(side, 0.0),
            Vec2::new(0.0, -lift - 26.0),
        ];
        let free = |r: &Rect| !taken.iter().any(|t| t.intersects(r.expand(1.0)));
        let open = |r: &Rect| free(r) && !names.iter().any(|t| t.intersects(*r));
        let spots = options.map(|shift| Rect::from_center_size(anchor + shift, size));
        let spot = spots
            .into_iter()
            .find(open)
            .or_else(|| spots.into_iter().find(|r| weight >= 40 && free(r)))
            .or_else(|| {
                (weight >= URGENT)
                    .then(|| Rect::from_center_size(anchor + Vec2::new(0.0, -lift), size))
            });
        let Some(spot) = spot else { continue };
        taken.push(spot);
        let mut corner = spot.min;
        for mark in row {
            out.push(Placed {
                rect: Rect::from_min_size(corner, Vec2::new(mark.width(), PLATE)),
                mark,
            });
            corner.x = out.last().map_or(corner.x, |p| p.rect.right() + GAP);
        }
    }
    out
}
/// Draw arranged marks. Returns the one under the pointer.
pub(super) fn paint(
    painter: &egui::Painter,
    placed: &[Placed],
    pointer: Option<Pos2>,
    project: &dyn Fn([f32; 2]) -> Pos2,
    // `None` keeps everything still.
    time: Option<f32>,
) -> Option<usize> {
    let under = pointer.and_then(|p| placed.iter().position(|m| m.rect.contains(p)));
    let mut stems = std::collections::BTreeSet::new();
    for (i, Placed { rect, mark }) in placed.iter().enumerate() {
        let hot = under == Some(i);
        if stems.insert(&mark.key) {
            // A short stem ties the row to its place.
            let foot = project(mark.at);
            let from = Pos2::new(
                rect.center().x.clamp(foot.x - 6.0, foot.x + 6.0),
                rect.bottom(),
            );
            if foot.y > rect.bottom() + 5.0 {
                painter.line_segment([from, foot], Stroke::new(2.6_f32, material::SEAM));
                painter.line_segment([from, foot], Stroke::new(1.0_f32, mark.tone));
            }
        }
        if mark.weight >= URGENT
            && let Some(time) = time
        {
            let t = (time * 0.42).fract();
            painter.rect_stroke(
                rect.expand(1.0 + 9.0 * t),
                0.0,
                Stroke::new(1.6_f32, mark.tone.gamma_multiply((1.0 - t) * 0.8)),
                StrokeKind::Middle,
            );
        }
        painter.rect_filled(
            rect.translate(Vec2::new(0.0, 2.5)).expand(0.5),
            0.0,
            Color32::from_black_alpha(110),
        );
        let (top, bottom) = if hot {
            material::RAISED
        } else {
            (material::PLATE.0, material::BODY.1)
        };
        theme::wash(painter, *rect, top, bottom);
        material::bevel(painter, *rect, if hot { 80 } else { 34 });
        painter.rect_stroke(
            *rect,
            0.0,
            Stroke::new(
                1.0_f32,
                mark.tone.gamma_multiply(if hot { 1.0 } else { 0.55 }),
            ),
            StrokeKind::Inside,
        );
        let track = Rect::from_min_max(
            Pos2::new(rect.left() + 1.0, rect.bottom() - 4.0),
            rect.right_bottom() - Vec2::splat(1.0),
        );
        painter.rect_filled(track, 0.0, theme::INK);
        let mut fill = track;
        fill.set_width(track.width() * mark.progress.unwrap_or(1.0).clamp(0.0, 1.0));
        painter.rect_filled(fill, 0.0, mark.tone);
        painter.text(
            rect.left_center() + Vec2::new(PLATE * 0.5, -1.5),
            Align2::CENTER_CENTER,
            theme::icon(mark.icon),
            theme::icon_font(14.5),
            if mark.weight >= URGENT || hot {
                mark.tone.lerp_to_gamma(Color32::WHITE, 0.25)
            } else {
                theme::PARCHMENT
            },
        );
        if let Some(name) = mark.caption() {
            painter.text(
                rect.left_center() + Vec2::new(PLATE + 1.0, -1.5),
                Align2::LEFT_CENTER,
                name,
                theme::bold(13.0),
                theme::PARCHMENT,
            );
        } else if let Some(count) = mark.count {
            painter.text(
                rect.right_center() - Vec2::new(5.0, 1.5),
                Align2::RIGHT_CENTER,
                count.to_string(),
                theme::bold(13.0),
                theme::PARCHMENT,
            );
        }
    }
    under
}
/// The short explanation shown while the pointer rests on a mark.
pub(super) fn explain(ui: &mut egui::Ui, mark: &Mark) {
    ui.horizontal(|ui| {
        ui.label(theme::icon_text(mark.icon, 15.0, mark.tone));
        ui.label(
            egui::RichText::new(&mark.title)
                .font(theme::bold(14.5))
                .color(theme::BRASS_BRIGHT),
        );
    });
    ui.label(
        egui::RichText::new(&mark.text)
            .font(theme::body(13.0))
            .color(theme::PARCHMENT),
    );
    ui.label(
        egui::RichText::new("Click to open")
            .font(theme::body(12.0))
            .color(theme::MUTED),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(key: &str, weight: i32, at: [f32; 2]) -> Mark {
        Mark {
            at,
            key: key.into(),
            icon: "warning",
            tone: theme::WARN,
            title: key.into(),
            text: String::new(),
            weight,
            from: 0.0,
            progress: None,
            count: None,
            code: "GBR".into(),
            tab: Tab::Council,
        }
    }
    #[test]
    fn marks_never_overlap_and_only_urgent_ones_force_their_way() {
        let view = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 800.0));
        let project = |p: [f32; 2]| Pos2::new(p[0], p[1]);
        let mut taken = vec![];
        let marks = (0..40)
            .map(|i| mark(&format!("m{i}"), i, [400.0 + i as f32 * 3.0, 400.0]))
            .collect();
        let placed = arrange(marks, 60.0, view, &project, &[], &mut taken);
        assert!(placed.len() > 3 && placed.len() < 40);
        for (i, a) in placed.iter().enumerate() {
            assert!(placed[..i].iter().all(|b| !a.rect.intersects(b.rect)));
        }
        // A full screen leaves room for nothing but the urgent mark.
        let mut full = vec![view];
        let marks = vec![
            mark("quiet", 40, [500.0, 400.0]),
            mark("coup", 100, [300.0, 300.0]),
        ];
        let placed = arrange(marks, 60.0, view, &project, &[], &mut full);
        assert_eq!(placed.len(), 1);
        assert_eq!(placed[0].mark.key, "coup");
    }
    #[test]
    fn far_views_keep_one_mark_for_each_place() {
        let view = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 800.0));
        let project = |p: [f32; 2]| Pos2::new(p[0], p[1]);
        let row = || {
            (0..5)
                .map(|i| mark("GBR", i * 10, [500.0, 400.0]))
                .collect()
        };
        let far = arrange(row(), 6.0, view, &project, &[], &mut vec![]);
        assert_eq!(far.len(), 1);
        assert_eq!(far[0].mark.weight, 40);
        assert_eq!(
            arrange(row(), 60.0, view, &project, &[], &mut vec![]).len(),
            5
        );
    }
    #[test]
    fn marks_come_from_the_world_and_foreign_projects_stay_private() {
        let content = Content::grand_strategy_bundled().unwrap();
        let mut world = World::new(&content, CountryId("GBR".into()), 17).unwrap();
        let usa = CountryId("USA".into());
        let run = sim_core::ProjectRun {
            project: "closed_city".into(),
            done: 10,
            need: 100,
            partner: None,
        };
        let state = &mut **world.strategy.as_mut().unwrap();
        for id in [&usa, &CountryId("GBR".into())] {
            let nation = state.industry.nations.get_mut(id).unwrap();
            nation.research.projects.push(run.clone());
        }
        state.politics.countries.get_mut(&usa).unwrap().stage = UnrestStage::Strikes;
        let before = world.hash();
        let seat = |_: &str| Some([0.0, 0.0]);
        let scene = Scene {
            content: &content,
            world: &world,
            state: world.strategy.as_ref().unwrap(),
            layer: Layer::Countries,
            scale: 90.0,
            seat: &seat,
            towns: &|_| vec![],
            region: &|_| None,
        };
        let marks = gather(&scene);
        let projects: Vec<_> = marks.iter().filter(|m| m.tab == Tab::Research).collect();
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].key, "GBR");
        assert!(marks.iter().any(|m| m.title.ends_with(": strikes")));
        assert!(marks.iter().any(|m| m.title.starts_with("Flashpoint")));
        // Every icon exists and every mark explains itself.
        for m in &marks {
            assert_ne!(
                theme::icon(m.icon),
                theme::icon("no such icon"),
                "{}",
                m.icon
            );
            assert!(!m.title.is_empty() && !m.text.is_empty());
        }
        assert_eq!(world.hash(), before);
    }
}
