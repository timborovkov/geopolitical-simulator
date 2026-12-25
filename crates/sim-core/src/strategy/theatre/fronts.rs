//! Fronts: where wars are fought, what decides each battle, and what it costs.
//! One report explains the odds, drives the battle and fills the panel.
use super::super::views::{name, target_name};
use super::*;

/// Most fronts one war can hold open at a time.
pub const MAX_FRONTS: usize = 4;
/// Planning a staff can bank before an attack, in percent.
pub const PLANNING_CAP: i32 = 30;
/// Sea control needed to impose a blockade.
pub const BLOCKADE_CONTROL: i32 = 25;
/// Command of the sea and of the air, whichever is less, that an invasion fleet needs.
const CROSSING_CONTROL: i32 = 50;
/// Days of the war's week on which its first, second, third and fourth front fight.
pub(super) const BATTLE_DAYS: [u32; MAX_FRONTS] = [0, 3, 5, 2];
pub(super) const BATTLE_KINDS: [&str; 6] = [
    "Battle of",
    "Fighting around",
    "Push through",
    "Siege of",
    "Clash at",
    "Struggle for",
];
/// The last four lie on the water and only name battles for a landing.
pub(super) const BATTLE_PLACES: [&str; 18] = [
    "the Northern Corridor",
    "the Old Causeway",
    "the Salt Flats",
    "Three Bridges",
    "the River Bend",
    "the Eastern Ridge",
    "the Quarry Line",
    "the Rail Junction",
    "the High Pass",
    "the Orchard Villages",
    "the Radar Hill",
    "the Dry Lake",
    "the Winter Road",
    "the Airfield Plain",
    "the Lighthouse Road",
    "the Harbour Approaches",
    "the Outer Straits",
    "the Southern Shoals",
];

/// Index 0 is always the side that started the war, index 1 the defending side.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Front {
    pub id: u64,
    pub war: u64,
    pub kind: FrontKind,
    pub name: String,
    /// Governments whose ground or landing this is.
    pub sides: [CountryId; 2],
    /// Regional state of a proxy theatre, otherwise the defending country.
    pub place: String,
    pub primary: bool,
    pub terrain: Terrain,
    /// −100 (attackers thrown back) to 100 (broken through).
    pub progress: i32,
    pub orders: [Option<FrontOrder>; 2],
    pub planning: [i32; 2],
    /// Latest last.
    pub actions: Vec<Engagement>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Engagement {
    pub day: CampaignDay,
    pub name: String,
    /// Ground gained by the attackers.
    pub change: i32,
    /// The attackers' chance beforehand, in percent.
    pub odds: i32,
    pub losses: [i64; 2],
    /// What tipped it, positive for the attackers.
    pub reasons: Vec<(String, i32)>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct WarRoom {
    /// Step on the nuclear ladder; zero when no such powers face each other.
    pub ladder: i32,
    pub ladder_since: Option<CampaignDay>,
    pub defiant: [bool; 2],
    pub blockade: [bool; 2],
    /// Positive when the attackers command the sea.
    pub sea_control: i32,
    /// Movement of the war score since the last weekly review.
    pub week: i32,
}
/// Everything that decides how strong one side is on one front.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SideReport {
    pub power: i32,
    pub army: i32,
    pub navy: i32,
    pub air: i32,
    pub order: Option<FrontOrder>,
    pub planning: i32,
    pub supply: i32,
    pub supply_reasons: Vec<(String, i32)>,
    /// Percent changes applied to raw strength.
    pub factors: Vec<(String, i32)>,
    pub organisation: i32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrontReport {
    pub sides: [SideReport; 2],
    /// Chance in percent that the attackers gain ground next time.
    pub odds: i32,
    /// Average gain expected by the attackers.
    pub drift: i32,
    /// −100 to 100 from the attackers' point of view.
    pub air: i32,
    pub sea: i32,
    pub season: Option<&'static str>,
}
impl FrontReport {
    /// Chance of gaining ground for one side.
    pub fn odds_for(&self, attackers: bool) -> i32 {
        if attackers {
            self.odds
        } else {
            100 - self.odds
        }
    }
    /// The largest differences between the two sides, positive for the attackers.
    pub fn reasons(&self) -> Vec<(String, i32)> {
        let mut found: Vec<(String, i32)> = vec![];
        let points = |s: &SideReport| s.army + s.air + s.navy / 2;
        let (a, d) = (points(&self.sides[0]).max(1), points(&self.sides[1]).max(1));
        found.push(("Numbers".into(), 60 * (a - d) / (a + d)));
        for (sign, side) in [(1, &self.sides[0]), (-1, &self.sides[1])] {
            for (label, value) in &side.factors {
                if let Some(entry) = found.iter_mut().find(|(l, _)| l == label) {
                    entry.1 += sign * value;
                } else {
                    found.push((label.clone(), sign * value));
                }
            }
        }
        found.retain(|(_, v)| v.abs() >= 3);
        found.sort_by_key(|(label, v)| (-v.abs(), label.clone()));
        found
    }
}
impl FrontOrder {
    pub fn about(self) -> &'static str {
        match self {
            Self::FallBack => {
                "Give ground to save the army. Light losses, some retreat every battle."
            }
            Self::Hold => "Dig in. +15% strength against attack; plans build up.",
            Self::Probe => "Test the line. Small gains, small costs, slow planning.",
            Self::Push => "Attack. +12% strength, uses plans, supplies and men.",
            Self::AllOut => "Everything at once. +35% strength, fast gains, very heavy costs.",
        }
    }
    pub fn pressing(self) -> bool {
        self >= Self::Probe
    }
    pub(super) fn strength(self) -> i32 {
        match self {
            Self::FallBack => -20,
            Self::Hold => 15,
            Self::Probe => 0,
            Self::Push => 12,
            Self::AllOut => 35,
        }
    }
    /// Percent of a victory turned into ground.
    pub(super) fn reach(self) -> i32 {
        match self {
            Self::FallBack => 0,
            Self::Hold => 35,
            Self::Probe => 80,
            Self::Push => 105,
            Self::AllOut => 135,
        }
    }
    pub(super) fn losses(self) -> i64 {
        match self {
            Self::FallBack => 45,
            Self::Hold => 75,
            Self::Probe => 90,
            Self::Push => 120,
            Self::AllOut => 175,
        }
    }
    pub(super) fn wear(self) -> i32 {
        match self {
            Self::FallBack => 2,
            Self::Hold => 3,
            Self::Probe => 4,
            Self::Push => 7,
            Self::AllOut => 13,
        }
    }
    /// Points of equipment and fuel used in a battle.
    pub(super) fn stores(self) -> i32 {
        match self {
            Self::FallBack | Self::Hold => 2,
            Self::Probe => 3,
            Self::Push => 6,
            Self::AllOut => 11,
        }
    }
    pub fn of_stance(stance: Stance) -> Self {
        match stance {
            Stance::Defensive => Self::Hold,
            Stance::Balanced => Self::Probe,
            Stance::Offensive => Self::Push,
        }
    }
}
/// Calendar month, 1 to 12.
fn month(day: CampaignDay) -> u32 {
    let of_year = (day.units() * 4 % 1461) / 4;
    (of_year * 12 / 366 + 1).min(12)
}
fn border(a: &str, b: &str) -> (Terrain, &'static str) {
    let key = if a < b { (a, b) } else { (b, a) };
    match key {
        ("DEU", "FRA") => (Terrain::Plains, "The Rhine front"),
        ("CHN", "RUS") => (Terrain::Steppe, "The Amur front"),
        ("CHN", "IND") => (Terrain::Mountains, "The Himalayan front"),
        ("CHN", "PRK") => (Terrain::Mountains, "The Yalu front"),
        ("CHN", "MMR") => (Terrain::Jungle, "The Yunnan front"),
        ("IND", "MMR") => (Terrain::Jungle, "The Naga Hills front"),
        ("ERI", "ETH") => (Terrain::Mountains, "The Mereb front"),
        ("COD", "RWA") | ("BDI", "COD") => (Terrain::Jungle, "The Kivu front"),
        ("COD", "UGA") => (Terrain::Jungle, "The Ituri front"),
        ("PRK", "RUS") => (Terrain::Mountains, "The Tumen front"),
        _ => power_kits()
            .iter()
            .flat_map(|k| k.forces.fronts.iter().map(move |f| (k.code, f)))
            .find(|(code, f)| (*code, f.0) == (a, b) || (*code, f.0) == (b, a))
            .map_or((Terrain::Plains, "The border front"), |(_, f)| (f.1, f.2)),
    }
}
impl Front {
    /// Weather that hampers whoever attacks.
    pub fn season(&self, day: CampaignDay) -> Option<&'static str> {
        let m = month(day);
        let cold = |c: &CountryId| {
            ["RUS", "PRK", "DEU", "FRA", "CHN", "JPN", "GBR", "USA"].contains(&c.0.as_str())
                || power_kit(&c.0).is_some_and(|k| k.forces.winter)
        };
        // It rains all year in the Congo basin.
        if self.place != "COD" && self.terrain == Terrain::Jungle
            || self.place == "IND"
            || self.place == "MMR"
        {
            (6..=9).contains(&m).then_some("Monsoon")
        } else {
            (matches!(m, 12 | 1 | 2)
                && self.kind != FrontKind::Proxy
                && self
                    .sides
                    .iter()
                    .all(|c| cold(c) || self.kind == FrontKind::Landing)
                && cold(&self.sides[1]))
            .then_some("Winter")
        }
    }
    pub fn side_of(&self, war: &War, id: &CountryId) -> Option<usize> {
        war.side(id).map(|attacking| usize::from(!attacking))
    }
}
impl Terrain {
    /// Percent lost by a side that attacks across it.
    pub fn penalty(self) -> i32 {
        match self {
            Self::Plains => 0,
            Self::Steppe => 4,
            Self::Desert => 6,
            Self::Coast => 14,
            Self::Jungle => 14,
            Self::Mountains => 18,
        }
    }
}

pub(crate) struct Muster {
    /// Thousandths of a point after type, organisation and command.
    pub fit: [i64; 3],
    pub points: [i32; 3],
    pub suit: i64,
    pub command: i64,
    organisation: i64,
    /// Troops the ships here can put ashore, in the units of `fit`.
    lift: i64,
    sea: i64,
    sky: i64,
    /// Percent added by technology, averaged over the points here.
    science: i64,
}

impl World {
    /// Orders a side is following on a front today.
    pub fn front_order(&self, war: &War, front: &Front, side: usize) -> FrontOrder {
        let leader = [&war.attacker, &war.defender][side];
        if front.primary && war.offensives.contains(leader) {
            return FrontOrder::AllOut;
        }
        front.orders[side].unwrap_or_else(|| {
            FrontOrder::of_stance(
                self.st()
                    .nations
                    .get(&front.sides[side])
                    .map_or(Stance::Balanced, |n| n.stance),
            )
        })
    }
    /// The formations a country has on a front; every one of them when `all`.
    pub(super) fn muster(
        &self,
        id: &CountryId,
        front: &Front,
        pressing: bool,
        all: bool,
    ) -> Muster {
        self.muster_of(id, front, pressing, &|f| all || f.post == Some(front.id))
    }
    pub(crate) fn muster_of(
        &self,
        id: &CountryId,
        front: &Front,
        pressing: bool,
        pick: &dyn Fn(&Formation) -> bool,
    ) -> Muster {
        let command = self.command_of(id);
        let strengths = self.formation_strengths(id);
        let science = self.branch_technology(id);
        let mut m = Muster {
            science: 0,
            fit: [0; 3],
            points: [0; 3],
            suit: 0,
            command: 0,
            organisation: 0,
            lift: 0,
            sea: 0,
            sky: 0,
        };
        let rough = matches!(front.terrain, Terrain::Mountains | Terrain::Jungle);
        let mut total = 0;
        for (f, points) in command.formations.iter().zip(strengths) {
            if !pick(f) {
                continue;
            }
            let refit = if f.refit_until.is_some() { 70 } else { 100 };
            let suit = i64::from(f.kind.suit(front.kind, front.terrain, pressing) * refit / 100);
            let style = match f.commander.style {
                CommanderTrait::Bold if pressing => 12,
                CommanderTrait::Careful if !pressing => 10,
                CommanderTrait::Specialist if rough => 15,
                _ => 0,
            };
            let lead = i64::from(100 + f.commander.experience / 5 + style);
            let organised = i64::from(60 + f.organisation * 40 / 100);
            let p = i64::from(points);
            let slot = f.kind.branch() as usize;
            let modern = i64::from(100 + science[slot]);
            m.science += p * i64::from(science[slot]);
            m.fit[slot] += p * suit * lead * organised / 1000 * modern / 100;
            m.lift += p * f.kind.lift() * lead * organised / 10 * modern / 100;
            m.points[slot] += points;
            m.suit += p * suit;
            m.command += p * lead;
            m.organisation += p * i64::from(f.organisation);
            total += p;
            let contest = p * f.kind.superiority() * organised / 100 * modern / 100;
            match f.kind.branch() {
                Branch::Navy => m.sea += contest,
                Branch::Air => m.sky += contest,
                Branch::Army => {}
            }
        }
        for v in [
            &mut m.suit,
            &mut m.command,
            &mut m.organisation,
            &mut m.science,
        ] {
            *v /= total.max(1);
        }
        m
    }
    pub(super) fn members(war: &War, side: usize) -> (&[CountryId], &CountryId) {
        if side == 0 {
            (&war.attackers, &war.attacker)
        } else {
            (&war.defenders, &war.defender)
        }
    }
    /// Naval balance over the whole war, −100 to 100 for the attackers.
    pub(crate) fn naval_balance(&self, war: &War) -> i32 {
        let side = |side: usize| -> i64 {
            let (members, leader) = Self::members(war, side);
            members
                .iter()
                .map(|id| {
                    let command = self.command_of(id);
                    let sum: i64 = command
                        .formations
                        .iter()
                        .zip(self.formation_strengths(id))
                        .filter(|(f, _)| f.kind.branch() == Branch::Navy)
                        .map(|(f, p)| {
                            i64::from(p) * f.kind.superiority() * i64::from(60 + f.organisation)
                        })
                        .sum();
                    let modern = i64::from(100 + self.branch_technology(id)[Branch::Navy as usize]);
                    sum * modern / 100
                        * if id == leader { 10 } else { 6 }
                        * i64::from(self.nation(id).readiness)
                })
                .sum()
        };
        let (a, d) = (side(0), side(1));
        if a + d == 0 {
            0
        } else {
            (100 * (a - d) / (a + d)) as i32
        }
    }
    pub(super) fn supply_at(
        &self,
        war: &War,
        front: &Front,
        side: usize,
        sea: i32,
        all: bool,
    ) -> (i32, Vec<(String, i32)>) {
        let id = &front.sides[side];
        let command = self.command_of(id);
        let mut reasons: Vec<(String, i32)> = vec![];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                reasons.push((label.into(), v));
            }
        };
        add("Equipment stores", -(100 - command.equipment) * 4 / 10);
        add("Fuel stores", -(100 - command.fuel) * 3 / 10);
        let own_sea = if side == 0 { sea } else { -sea };
        let advance = if side == 0 {
            front.progress
        } else {
            -front.progress
        };
        match (front.kind, side) {
            (FrontKind::Landing, 0) => {
                add("Everything comes by sea", -10);
                add("Enemy at sea", own_sea.min(0) / 3);
            }
            (FrontKind::Proxy, _) => {
                add("A long way from home", -8);
                add("Enemy at sea", own_sea.min(0) / 4);
            }
            _ => {}
        }
        add("Stretched supply lines", -advance.max(0) / 6);
        if !all && front.kind != FrontKind::Proxy {
            let (roads, partisans) = self.road_ahead(front, side);
            add("Bad roads ahead", roads);
            add("Partisans behind the lines", partisans);
        }
        if front.season(self.day).is_some() {
            add("Weather", -6);
        }
        if let Some((_, control)) = self.blockaded_in(war, id) {
            add("Blockaded ports", -8 - control / 8);
        }
        if command.formations.iter().any(|f| {
            (all || f.post == Some(front.id)) && f.commander.style == CommanderTrait::Quartermaster
        }) {
            add("Quartermaster in charge", 12);
        }
        let total = (100 + reasons.iter().map(|(_, v)| v).sum::<i32>()).clamp(10, 100);
        (total, reasons)
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn side_report(
        &self,
        war: &War,
        front: &Front,
        side: usize,
        sea: i32,
        air: i32,
        order: FrontOrder,
        season: bool,
        all: bool,
        near: bool,
    ) -> SideReport {
        let (members, leader) = Self::members(war, side);
        let pressing = order.pressing();
        let own = if side == 0 { 1 } else { -1 };
        let mut raw = 0_i64;
        let mut report = SideReport {
            order: Some(order),
            planning: front.planning[side],
            ..SideReport::default()
        };
        let principal = &front.sides[side];
        for id in members {
            let m = self.muster(id, front, pressing, all);
            if m.points.iter().all(|p| *p == 0) {
                continue;
            }
            for (slot, total) in [&mut report.army, &mut report.navy, &mut report.air]
                .into_iter()
                .enumerate()
            {
                *total += m.points[slot];
            }
            let [army, navy, sky] = m.fit;
            let base = match (front.kind, side) {
                (FrontKind::Land, _) => army * 10 + sky * 8 + navy * 3,
                (FrontKind::Landing, 1) => army * 10 + sky * 8 + navy * 4,
                // Guns and aircraft cover a landing; only soldiers ashore can win it.
                (FrontKind::Landing, _) => {
                    let ashore = (army * 10).min(m.lift);
                    ashore + (sky * 6 + navy * 5).min(ashore * 2)
                }
                (FrontKind::Proxy, _) if near => army * 10 + sky * 7 + navy * 3,
                (FrontKind::Proxy, _) => (army * 10).min(navy * 12) + sky * 6 + navy * 4,
            };
            let n = self.nation(id);
            let command = self.command_of(id);
            let combat = (100 + n.modifier(EffectKind::Combat)).max(50);
            let taught = 100 + command.taught(usize::from(!pressing));
            raw +=
                base * if id == leader || id == principal {
                    10
                } else {
                    6
                } * i64::from(n.readiness.max(20))
                    * i64::from(combat)
                    / 100
                    * i64::from(100 - n.exhaustion / 3)
                    / 100
                    * i64::from(taught)
                    / 100;
            if id == principal {
                report.organisation = m.organisation as i32;
                let f = &mut report.factors;
                f.push(("Readiness".into(), n.readiness.max(20) - 100));
                f.push(("Fighting quality".into(), combat - 100));
                f.push(("Technology".into(), m.science as i32));
                f.push(("War exhaustion".into(), -(n.exhaustion / 3)));
                f.push(("Doctrine".into(), taught - 100));
                f.push(("Troops for the ground".into(), m.suit as i32 - 100));
                f.push(("Commanders".into(), m.command as i32 - 100));
                f.push((
                    "Organisation".into(),
                    60 + m.organisation as i32 * 40 / 100 - 100,
                ));
            }
        }
        (report.supply, report.supply_reasons) = self.supply_at(war, front, side, sea, all);
        let mut factors = vec![("Orders".to_string(), order.strength())];
        if pressing {
            let plan = report.planning / if order == FrontOrder::Probe { 2 } else { 1 };
            factors.push(("Planning".into(), plan));
            let share = if order == FrontOrder::Probe { 2 } else { 1 };
            factors.push(("Terrain".into(), -front.terrain.penalty() / share));
            if season {
                factors.push(("Weather".into(), -12 / share));
            }
        }
        factors.push(("Air superiority".into(), own * air * 15 / 100));
        if front.kind != FrontKind::Land {
            factors.push(("Command of the sea".into(), own * sea * 15 / 100));
        }
        if (front.kind, side) == (FrontKind::Landing, 0) {
            let short = (CROSSING_CONTROL - sea.min(air)).clamp(0, 80);
            factors.push(("Crossing without command of sea and air".into(), -short));
        }
        factors.push(("Supply".into(), report.supply / 2 - 50));
        let home = match front.kind {
            FrontKind::Land => {
                if side == 1 {
                    front.progress > -20
                } else {
                    front.progress < -20
                }
            }
            FrontKind::Landing => side == 1,
            FrontKind::Proxy => false,
        };
        if home && (principal == leader || front.kind == FrontKind::Land) {
            factors.push(("Fighting for home".into(), 20));
        }
        for (_, v) in &factors {
            raw = raw * i64::from(100 + v) / 100;
        }
        report.factors.extend(factors);
        report.factors.retain(|(_, v)| *v != 0);
        // Thousandths × ten branch points × ten lead shares × one hundred readiness.
        report.power = (raw / 10_000_000).max(1) as i32;
        report
    }
    pub(crate) fn report_on(
        &self,
        content: &Content,
        war: &War,
        front: &Front,
        all: bool,
    ) -> FrontReport {
        let sea = match self.th().rooms.get(&war.id) {
            Some(room) if !all => room.sea_control,
            _ => self.naval_balance(war),
        };
        let sky = |side: usize| -> i64 {
            let (members, leader) = Self::members(war, side);
            members
                .iter()
                .map(|id| {
                    self.muster(id, front, true, all).sky
                        * if id == leader || id == &front.sides[side] {
                            10
                        } else {
                            6
                        }
                        * i64::from(self.nation(id).readiness.max(20))
                })
                .sum()
        };
        let (a, d) = (sky(0), sky(1));
        let air = if a + d == 0 {
            0
        } else {
            (100 * (a - d) / (a + d)) as i32
        };
        let season = front.season(self.day);
        let near = |side: usize| {
            front.kind == FrontKind::Proxy && by_land(&front.sides[side], &front.place)
        };
        let _ = content;
        let sides = [0, 1].map(|side| {
            let order = self.front_order(war, front, side);
            self.side_report(
                war,
                front,
                side,
                sea,
                air,
                order,
                season.is_some(),
                all,
                near(side),
            )
        });
        let ratio = edge(sides[0].power, sides[1].power);
        let orders = [0, 1].map(|i| sides[i].order.expect("order"));
        let total: i32 = (-LUCK..=LUCK)
            .map(|luck| movement(ratio + luck, orders))
            .sum();
        FrontReport {
            odds: ((ratio + LUCK) * 100 / (2 * LUCK + 1)).clamp(2, 98),
            drift: total / (2 * LUCK + 1),
            sides,
            air,
            sea,
            season,
        }
    }
    /// Strength, odds and reasons on a front, exactly as the next battle will use them.
    pub fn front_report(&self, content: &Content, id: u64) -> Option<FrontReport> {
        let state = self.strategy.as_ref()?;
        let front = state.theatre.front(id)?;
        let war = state.war(front.war)?;
        Some(self.report_on(content, war, front, false))
    }
    /// The front a new war would open on, with everyone's full strength committed.
    pub(crate) fn imagined_front(
        &self,
        content: &Content,
        war: &War,
    ) -> Option<(Front, FrontReport)> {
        let mut front = self.plan_fronts(content, war).into_iter().next()?;
        front.orders = [Some(FrontOrder::Push), Some(FrontOrder::Hold)];
        let report = self.report_on(content, war, &front, true);
        Some((front, report))
    }

    /// Where these belligerents can get at each other. The first entry is the main front.
    pub(super) fn plan_fronts(&self, content: &Content, war: &War) -> Vec<Front> {
        let rules = content.strategy.as_ref().expect("strategy rules");
        let land = |a: &CountryId, d: &CountryId, primary| {
            let (terrain, title) = border(&a.0, &d.0);
            Front {
                id: 0,
                war: war.id,
                kind: FrontKind::Land,
                name: title.into(),
                sides: [a.clone(), d.clone()],
                place: d.0.clone(),
                primary,
                terrain,
                progress: 0,
                orders: [None, None],
                planning: [0, 0],
                actions: vec![],
            }
        };
        let (a, d) = (&war.attacker, &war.defender);
        let mut plan = vec![];
        if rules.adjacent(a, d) {
            plan.push(land(a, d, true));
        } else {
            plan.push(Front {
                kind: FrontKind::Landing,
                name: format!("Landings in {}", name(content, d)),
                terrain: Terrain::Coast,
                ..land(a, d, true)
            });
        }
        for x in &war.attackers {
            for y in &war.defenders {
                if (x, y) != (a, d) && rules.adjacent(x, y) && plan.len() < MAX_FRONTS - 1 {
                    plan.push(land(x, y, false));
                }
            }
        }
        let far = |c: &CountryId| World::projection(self.nation(c)) >= 15;
        if !rules.adjacent(a, d) && far(a) && far(d) {
            let shared = self
                .st()
                .minors
                .iter()
                .filter(|(code, _)| !self.th().holdings.contains_key(*code))
                .filter_map(|(code, m)| {
                    let share = |c| m.influence.get(c).copied().unwrap_or(0);
                    let least = share(a).min(share(d));
                    (least >= 8).then(|| {
                        let weight = rules.minor(code).map_or(1, |p| p.weight);
                        (least * (weight + 3), code)
                    })
                })
                .max();
            if let Some((_, code)) = shared {
                let terrain = match rules.minor(code).map_or("", |m| m.region.as_str()) {
                    "middle_east" | "north_africa" => Terrain::Desert,
                    "southeast_asia" | "africa" | "latin_america" | "caribbean" => Terrain::Jungle,
                    "eurasia" => Terrain::Steppe,
                    _ => Terrain::Plains,
                };
                plan.push(Front {
                    kind: FrontKind::Proxy,
                    name: format!("Proxy war in {}", target_name(content, code)),
                    place: code.clone(),
                    terrain,
                    ..land(a, d, false)
                });
            }
        }
        plan
    }
    /// Open any front the present belligerents make possible, and post the armies.
    pub(crate) fn open_fronts(&mut self, content: &Content, id: u64) {
        let Some(war) = self.st().war(id).cloned() else {
            return;
        };
        let day = self.day;
        self.th_mut().rooms.entry(id).or_insert_with(|| WarRoom {
            ladder_since: Some(day),
            ..WarRoom::default()
        });
        let mut opened = false;
        for mut front in self.plan_fronts(content, &war) {
            let fronts = &self.th().fronts;
            let same = |f: &&Front| f.war == id;
            if fronts.iter().filter(same).count() >= MAX_FRONTS
                || fronts.iter().filter(same).any(|f| {
                    f.kind == front.kind && (f.kind == FrontKind::Proxy || f.sides == front.sides)
                })
            {
                continue;
            }
            front.id = self.st_mut().allocate();
            self.th_mut().fronts.push(front);
            opened = true;
        }
        if opened {
            let control = self.naval_balance(&war);
            self.th_mut()
                .rooms
                .get_mut(&id)
                .expect("war room")
                .sea_control = control / 2;
            let campaigns: Vec<u64> = self.th().campaigns.iter().map(|c| c.id).collect();
            for member in war.attackers.iter().chain(&war.defenders) {
                for f in &mut self.command_mut(member).formations {
                    // A campaign abroad keeps the troops it was given.
                    if !f.pinned && f.post.is_none_or(|p| !campaigns.contains(&p)) {
                        f.post = None;
                    }
                }
            }
        }
        self.post_formations();
    }
    /// Send every formation without orders where it is needed, and bring the rest home.
    pub(crate) fn post_formations(&mut self) {
        let state = self.st();
        let mut moves: Vec<(CountryId, usize, Option<u64>)> = vec![];
        for (id, command) in &state.theatre.commands {
            let mut fronts: Vec<(u64, i64)> = vec![];
            for war in state.wars_of(id) {
                for f in state.theatre.fronts_of(war.id) {
                    let mine = f.sides.contains(id);
                    // Helpers also stand where only their partner has a border.
                    let partner = f.kind == FrontKind::Land && f.sides.contains(war.leader_of(id));
                    let pull = match (f.primary, mine) {
                        (true, true) => 6,
                        (false, true) if f.kind == FrontKind::Proxy => 2,
                        (false, true) => 4,
                        (true, false) => 3,
                        (false, false) if partner => 2,
                        _ => 0,
                    };
                    if pull > 0 {
                        fronts.push((f.id, pull));
                    }
                }
            }
            let valid = |post: u64| {
                fronts.iter().any(|(f, _)| *f == post)
                    || state
                        .theatre
                        .campaigns
                        .iter()
                        .any(|c| c.id == post && &c.actor == id)
            };
            let kept: Vec<Option<u64>> = command
                .formations
                .iter()
                .map(|f| f.post.filter(|p| valid(*p)))
                .collect();
            let idle = |i: usize| kept[i].is_none();
            if (0..kept.len()).all(|i| kept[i] == command.formations[i].post)
                && (fronts.is_empty() || !(0..kept.len()).any(idle))
            {
                continue;
            }
            let strengths = self.formation_strengths(id);
            let mut load: BTreeMap<(Branch, u64), i64> = BTreeMap::new();
            for (i, f) in command.formations.iter().enumerate() {
                if let Some(post) = kept[i] {
                    *load.entry((f.kind.branch(), post)).or_default() += i64::from(strengths[i]);
                }
            }
            for (i, f) in command.formations.iter().enumerate() {
                let post = kept[i].or_else(|| {
                    let branch = f.kind.branch();
                    let points = i64::from(strengths[i].max(1));
                    let best = fronts
                        .iter()
                        .min_by_key(|(front, pull)| {
                            let held = load.get(&(branch, *front)).copied().unwrap_or(0);
                            ((held * 2 + points) * 60 / pull, *front)
                        })
                        .map(|(front, _)| *front)?;
                    *load.entry((branch, best)).or_default() += points;
                    Some(best)
                });
                if post != f.post {
                    moves.push((id.clone(), i, post));
                }
            }
        }
        for (id, i, post) in moves {
            let f = &mut self.command_mut(&id).formations[i];
            f.post = post;
            f.pinned &= post.is_some();
        }
    }
}
