//! War by province: where each side of a front is trying to go, how much of the next
//! province it has, and what it holds.
//!
//! The front itself is still one number that battles move (see [`Front::progress`]).
//! This module turns every point of it into ground: first into land lost earlier, then
//! into the province the commander is aiming at. A complete breakthrough is worth about
//! six provinces in ten. How long one province takes depends on terrain, roads, cities
//! and distance. All of those numbers are AUTHORED GAME VALUES.
use super::super::views::name;
use super::*;
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// Thousandths of a province that make it whole.
const WHOLE: i64 = 1000;
/// Share of the enemy's provinces a complete breakthrough holds, in thousandths.
const REACH: i64 = 600;
/// Resistance at which armed attacks may throw a garrison out.
pub const PARTISAN_LEVEL: i32 = 70;

/// What the two staffs on one front are aiming at. Index 0 is the attackers' side.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct FrontAxis {
    /// The objective a government named. `None` leaves it to the staff.
    pub wish: [Option<String>; 2],
    /// The province being fought over now.
    pub target: [Option<String>; 2],
    /// Thousandths of that province already taken.
    pub ground: [i32; 2],
    /// Progress of the front already turned into ground.
    pub covered: i32,
}
/// A province of a power under enemy occupation.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct HeldGround {
    pub by: CountryId,
    pub war: u64,
    pub since: CampaignDay,
    /// 0 to 100. Rises under occupation and ties up soldiers.
    pub resistance: i32,
}
/// A government that lost a province at the table and has not forgotten it.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProvinceClaim {
    pub by: CountryId,
    pub since: CampaignDay,
}
/// One province a side could go for next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AxisChoice {
    pub province: String,
    /// Own land in enemy hands.
    pub freeing: bool,
    /// Time it takes, in percent of an ordinary province.
    pub time: i32,
    /// What makes it slower (positive) or faster (negative), in percent.
    pub reasons: Vec<(String, i32)>,
    /// How much the staff likes it.
    pub score: i32,
}
/// How far one side is with the province it is fighting for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AxisView {
    pub province: String,
    pub percent: i32,
    pub freeing: bool,
    /// Chosen by the government rather than by the staff.
    pub ordered: bool,
    /// Weeks left at the present pace, when the front moves the right way.
    pub weeks: Option<i32>,
}

/// Provinces that touch, from the bundled outlines. Islands are linked to the nearest
/// provinces, so every place can be reached.
pub fn province_neighbours(id: &str) -> &'static [&'static str] {
    #[derive(Deserialize)]
    struct Table {
        #[allow(dead_code)]
        note: String,
        borders: Vec<[String; 2]>,
    }
    static MAP: OnceLock<BTreeMap<&'static str, Vec<&'static str>>> = OnceLock::new();
    let map = MAP.get_or_init(|| {
        let text = include_str!("../../../../../data/province-borders.json");
        let table: Table = serde_json::from_str(text).expect("the bundled borders are valid");
        let mut map: BTreeMap<&'static str, BTreeSet<&'static str>> = BTreeMap::new();
        for [a, b] in &table.borders {
            if let (Some(a), Some(b)) = (province_profile(a), province_profile(b)) {
                map.entry(&a.id).or_default().insert(&b.id);
                map.entry(&b.id).or_default().insert(&a.id);
            }
        }
        for p in province_profiles() {
            if map.contains_key(p.id.as_str()) {
                continue;
            }
            let mut near: Vec<(i64, &'static str)> = province_profiles()
                .iter()
                .filter(|q| q.country == p.country && q.id != p.id)
                .map(|q| (province_distance(p.at, q.at), q.id.as_str()))
                .collect();
            near.sort_unstable();
            for (_, q) in near.into_iter().take(2) {
                map.entry(&p.id).or_default().insert(q);
                map.entry(q).or_default().insert(&p.id);
            }
        }
        map.into_iter()
            .map(|(id, near)| (id, near.into_iter().collect()))
            .collect()
    });
    map.get(id).map_or(&[], Vec::as_slice)
}
/// The province a government sits in. The first list names capitals that are not in the
/// richest province of their country.
pub fn seat_province(country: &CountryId) -> Option<&'static str> {
    const SEATS: [&str; 10] = [
        "DEU.berlin",
        "USA.chesapeake",
        "CHN.beijing_hebei",
        "IND.delhi",
        "BRA.goias_brasilia",
        "SAU.riyadh",
        "ITA.lazio",
        "TUR.ankara",
        "PAK.islamabad",
        "UKR.kyiv",
    ];
    static SEAT: std::sync::OnceLock<BTreeMap<&str, &str>> = std::sync::OnceLock::new();
    SEAT.get_or_init(|| {
        let mut seats: BTreeMap<&str, &ProvinceProfile> = BTreeMap::new();
        for p in province_profiles() {
            let named = |p: &ProvinceProfile| {
                SEATS.contains(&p.id.as_str()) || world_capital(&p.country.0) == Some(&p.id)
            };
            let rank = |p: &ProvinceProfile| (named(p), p.economy, std::cmp::Reverse(p.id.clone()));
            let best = seats.entry(&p.country.0).or_insert(p);
            if rank(p) > rank(best) {
                *best = p;
            }
        }
        seats.into_iter().map(|(c, p)| (c, p.id.as_str())).collect()
    })
    .get(country.0.as_str())
    .copied()
}
/// The kind of ground a province is, where it is not ordinary country.
pub fn province_terrain(id: &str) -> Terrain {
    match id {
        "CHN.tibet"
        | "CHN.yunnan_guizhou"
        | "CHN.sichuan"
        | "IND.kashmir"
        | "RUS.north_caucasus"
        | "USA.mountains"
        | "FRA.rhone_alpes"
        | "GBR.scotland"
        | "PRK.chagang"
        | "PRK.ryanggang"
        | "PRK.north_hamgyong"
        | "PRK.kangwon"
        | "JPN.highlands"
        | "JPN.tohoku"
        | "IRN.zagros"
        | "IRN.kurdistan"
        | "IRN.west_azerbaijan"
        | "IRN.east_azerbaijan"
        | "SAU.asir"
        | "MMR.chin"
        | "ITA.piedmont"
        | "ITA.alto_adige"
        | "ITA.abruzzo"
        | "TUR.trabzon"
        | "TUR.van"
        | "TUR.diyarbakir"
        | "PAK.frontier"
        | "PAK.tribal"
        | "PAK.azad_kashmir"
        | "PAK.northern_areas"
        | "UKR.carpathians"
        | "KOR.gangwon"
        | "KOR.north_chungcheong"
        | "CAN.british_columbia" => Terrain::Mountains,
        "IND.northeast" | "BRA.amazonas" | "BRA.para" | "FRA.overseas" | "MMR.kachin"
        | "MMR.shan" | "MMR.kayah" | "MMR.kayin" | "MMR.sagaing" | "MMR.tanintharyi"
        | "MMR.rakhine" => Terrain::Jungle,
        "CHN.xinjiang"
        | "CHN.northwest"
        | "IND.rajasthan"
        | "USA.southwest"
        | "SAU.riyadh"
        | "SAU.eastern"
        | "SAU.hail"
        | "SAU.tabuk"
        | "SAU.northern_borders"
        | "SAU.najran"
        | "SAU.qassim"
        | "SAU.madinah"
        | "IRN.kerman_yazd"
        | "IRN.sistan"
        | "ZAF.northern_cape"
        | "PAK.balochistan"
        | "EGY.sinai"
        | "EGY.western_desert"
        | "EGY.red_sea" => Terrain::Desert,
        "RUS.west_siberia" | "RUS.east_siberia" | "RUS.yakutia" | "RUS.tyumen" | "RUS.north"
        | "RUS.far_east" | "CHN.inner_mongolia" | "USA.plains" | "USA.alaska" | "UKR.black_sea"
        | "UKR.crimea" | "CAN.saskatchewan" | "CAN.yukon_nwt" | "CAN.nunavut" => Terrain::Steppe,
        _ => Terrain::Plains,
    }
}

impl World {
    /// Provinces of the powers that an enemy holds today.
    pub fn occupied_provinces(&self) -> BTreeMap<String, CountryId> {
        self.strategy.as_ref().map_or_else(BTreeMap::new, |s| {
            s.theatre
                .ground
                .iter()
                .map(|(id, h)| (id.clone(), h.by.clone()))
                .collect()
        })
    }
    /// Opening share of the country's output, as basis points of the holder's own GDP.
    fn province_worth(&self, content: &Content, province: &str, in_terms_of: &CountryId) -> i32 {
        let gdp = |id| super::super::views::gdp(content, id);
        province_profile(province).map_or(0, |p| {
            (i64::from(p.economy) * 10 * gdp(&p.country) / gdp(in_terms_of)).min(20_000) as i32
        })
    }
    /// Why a province takes more or less time than an ordinary one, in percent.
    fn ground_reasons(
        &self,
        front: &Front,
        side: usize,
        province: &str,
        depth: usize,
        bridgehead: bool,
    ) -> Vec<(String, i32)> {
        let (Some(profile), Some(now)) = (province_profile(province), self.st().province(province))
        else {
            return vec![];
        };
        let mut out: Vec<(String, i32)> = vec![];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                out.push((label.into(), v));
            }
        };
        let own = &front.sides[side];
        add(
            match province_terrain(province) {
                Terrain::Mountains => "Mountains",
                Terrain::Jungle => "Jungle",
                Terrain::Desert => "Desert",
                Terrain::Steppe => "Long distances",
                _ => "",
            },
            match province_terrain(province) {
                Terrain::Mountains => 35,
                Terrain::Jungle => 25,
                Terrain::Desert => 15,
                Terrain::Steppe => 10,
                _ => 0,
            },
        );
        let roads = ((50 - now.infrastructure) / 2).clamp(-15, 25);
        add(if roads > 0 { "Bad roads" } else { "Good roads" }, roads);
        let count = province_profiles()
            .iter()
            .filter(|p| p.country == profile.country)
            .count() as i32;
        add(
            "Large cities",
            ((profile.people * count / 10 - 130) / 5).clamp(0, 30),
        );
        if now.holder == own.0 {
            add("Your own people help you", -25);
            if let Some(h) = self.th().ground.get(province) {
                add("Resistance behind their lines", -h.resistance / 4);
            }
            return out;
        }
        if seat_province(&profile.country) == Some(province) {
            add("Seat of government", 80);
        }
        add("No love for the old capital", -profile.restive);
        if self.th().claims.get(province).is_some_and(|c| &c.by == own) {
            add("It used to be yours", -15);
        }
        if front.kind == FrontKind::Landing && !bridgehead {
            let gap = self
                .st()
                .provinces_of(&own.0)
                .filter_map(|(id, _)| province_profile(id))
                .map(|q| province_distance(q.at, profile.at))
                .min()
                .unwrap_or(0);
            add("Distance across the sea", (gap.isqrt() as i32 / 40).min(30));
        }
        add(
            "Far from your own railways",
            (depth.saturating_sub(1) as i32 * 10).min(40),
        );
        out
    }
    /// Every province one side could fight for next, best first.
    pub fn axis_choices(&self, front: &Front, side: usize) -> Vec<AxisChoice> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        if front.kind == FrontKind::Proxy {
            return vec![];
        }
        let Some(war) = state.war(front.war) else {
            return vec![];
        };
        let theatre = &state.theatre;
        let (own, foe) = (&front.sides[side], &front.sides[1 - side]);
        let ours = |id: &CountryId| war.side(id) == war.side(own);
        let wish = theatre
            .axes
            .get(&front.id)
            .and_then(|a| a.wish[side].as_deref());
        let mut out = vec![];
        let mut push = |id: &str, freeing: bool, depth: usize, bridgehead: bool, bonus: i32| {
            let Some(profile) = province_profile(id) else {
                return;
            };
            let reasons = self.ground_reasons(front, side, id, depth, bridgehead);
            let time = (88 + reasons.iter().map(|(_, v)| v).sum::<i32>()).clamp(40, 220);
            let claimed = theatre.claims.get(id).is_some_and(|c| &c.by == own);
            // Staffs clear the way before they knock at the palace gate.
            let seat = !freeing && seat_province(&profile.country) == Some(id);
            let score = (profile.economy / 4).min(40) - if seat { 25 } else { 0 }
                + if freeing { 120 } else { 0 }
                + if claimed { 40 } else { 0 }
                + bonus
                - time / 3;
            out.push(AxisChoice {
                province: id.into(),
                freeing,
                time,
                reasons,
                score,
            });
        };
        // Lost land comes first, wherever it is.
        for (id, h) in &theatre.ground {
            if h.war == war.id && !ours(&h.by) && state.province_holder(id) == Some(own.0.as_str())
            {
                let named = if wish == Some(id.as_str()) { 200 } else { 0 };
                push(id, true, 0, true, named);
            }
        }
        if front.kind == FrontKind::Landing && side == 1 {
            return out;
        }
        let theirs: BTreeSet<&str> = state
            .provinces_of(&foe.0)
            .map(|(id, _)| id)
            .filter(|id| province_profile(id).is_some())
            .collect();
        let taken: BTreeSet<&str> = theirs
            .iter()
            .copied()
            .filter(|id| theatre.ground.get(*id).is_some_and(|h| ours(&h.by)))
            .collect();
        if taken.len() as i64 * WHOLE >= (theirs.len() as i64 * REACH).max(WHOLE) {
            return out;
        }
        // Steps from the objective, through the enemy's country.
        let mut steps: BTreeMap<&str, i32> = BTreeMap::new();
        if let Some(goal) = wish.filter(|w| theirs.contains(w)) {
            let mut edge = vec![goal];
            let mut far = 0;
            steps.insert(goal, 0);
            while !edge.is_empty() {
                far += 1;
                let mut next = vec![];
                for id in edge {
                    for n in province_neighbours(id) {
                        if theirs.contains(n) && !steps.contains_key(n) {
                            steps.insert(n, far);
                            next.push(*n);
                        }
                    }
                }
                edge = next;
            }
        }
        let toward = |id: &str| match steps.get(id) {
            Some(0) => 200,
            Some(n) => (120 - 30 * n).max(0),
            None => 0,
        };
        // Depth from our own soil through what we already hold.
        let mut depth: BTreeMap<&str, usize> = BTreeMap::new();
        if front.kind == FrontKind::Land {
            let mut edge: Vec<&str> = state
                .provinces_of(&own.0)
                .map(|(id, _)| id)
                .filter(|id| !theatre.ground.contains_key(*id))
                .collect();
            let mut far = 0;
            while !edge.is_empty() {
                far += 1;
                let mut next = vec![];
                for id in edge {
                    for n in province_neighbours(id) {
                        if theirs.contains(n) && !depth.contains_key(n) {
                            depth.insert(n, far);
                            if taken.contains(n) {
                                next.push(*n);
                            }
                        }
                    }
                }
                edge = next;
            }
        } else {
            for id in &taken {
                for n in province_neighbours(id) {
                    if theirs.contains(n) {
                        depth.insert(n, 1);
                    }
                }
            }
        }
        let open = |id: &str| theirs.contains(id) && !theatre.ground.contains_key(id);
        let mut found = false;
        for (id, far) in depth.iter().filter(|(id, _)| open(id)) {
            found = true;
            push(id, false, *far, true, toward(id));
        }
        // The first step ashore, or a border the outlines do not know.
        if !found {
            let mine: Vec<[i32; 2]> = state
                .provinces_of(&own.0)
                .filter_map(|(id, _)| Some(province_profile(id)?.at))
                .collect();
            let mut near: Vec<(i64, &str)> = theirs
                .iter()
                .copied()
                .filter(|id| open(id) && (front.kind == FrontKind::Land || province_has_coast(id)))
                .filter_map(|id| {
                    let at = province_profile(id)?.at;
                    let gap = mine.iter().map(|m| province_distance(*m, at)).min();
                    Some((gap.unwrap_or(0), id))
                })
                .collect();
            near.sort_unstable();
            let most = if front.kind == FrontKind::Land { 3 } else { 12 };
            for (_, id) in near.into_iter().take(most) {
                let goal = toward(id);
                push(id, false, 1, front.kind == FrontKind::Land, goal);
            }
        }
        out.sort_by_key(|c| (-c.score, c.province.clone()));
        out
    }
    /// Provinces a government may name as the objective of its side of a front.
    pub(super) fn axis_objective_legal(
        &self,
        content: &Content,
        front: &Front,
        side: usize,
        province: &str,
    ) -> Result<bool, String> {
        let place = self.province_name(content, province);
        let holder = self
            .st()
            .province_holder(province)
            .filter(|_| province_profile(province).is_some())
            .ok_or("Unknown province.")?;
        let held = self.th().ground.get(province);
        let (own, foe) = (&front.sides[side], &front.sides[1 - side]);
        if holder == own.0 {
            return if held.is_some() {
                Ok(true)
            } else {
                Err(format!("{place} is already in your hands."))
            };
        }
        if holder != foe.0 {
            return Err(format!(
                "{place} does not belong to {}.",
                name(content, foe)
            ));
        }
        if held.is_some() {
            return Err(format!("{place} is already occupied."));
        }
        if front.kind == FrontKind::Landing && side == 1 {
            return Err("You are defending your coast here, not crossing the sea.".into());
        }
        Ok(false)
    }
    pub(super) fn set_axis_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        front: u64,
        province: Option<&str>,
        q: &mut Quote,
    ) -> Result<(), String> {
        let f = self.th().front(front).ok_or("That front is closed.")?;
        let (war, side) = self.war_side(actor, f.war)?;
        if &f.sides[side] != actor && !war.leads(actor) {
            return Err(format!(
                "{} commands on this front.",
                name(content, &f.sides[side])
            ));
        }
        if f.kind == FrontKind::Proxy {
            return Err("There are no provinces to take in somebody else's war.".into());
        }
        let axis = self.th().axes.get(&front);
        if axis.map_or(province.is_none(), |a| a.wish[side].as_deref() == province) {
            return Err("Those are already the orders.".into());
        }
        let Some(id) = province else {
            q.lines
                .push("The general staff picks the next province".into());
            return Ok(());
        };
        let freeing = self.axis_objective_legal(content, f, side, id)?;
        let place = self.province_name(content, id);
        q.lines.push(if freeing {
            format!("The army fights to free {place} first")
        } else {
            format!("The army works its way towards {place}")
        });
        if let Some(c) = self.axis_choices(f, side).iter().find(|c| c.province == id) {
            q.lines.push(match c.time {
                ..85 => format!("Falls sooner than most: {}% of the usual time", c.time),
                85..=115 => "Takes about the usual time".into(),
                _ => format!("A hard one: {}% of the usual time", c.time),
            });
            for (label, v) in &c.reasons {
                q.lines.push(format!(
                    "{label}: {}{}% time",
                    if *v < 0 { "−" } else { "+" },
                    v.abs()
                ));
            }
        } else {
            q.lines
                .push("Provinces on the way there have to fall first".into());
        }
        if let Some(a) = axis
            && a.ground[side] > 0
            && let Some(now) = a.target[side].as_deref().filter(|t| *t != id)
        {
            q.lines.push(format!(
                "Ground gained in {} may be given up",
                self.province_name(content, now)
            ));
        }
        Ok(())
    }
    pub(super) fn set_axis(
        &mut self,
        content: &Content,
        id: &CountryId,
        front: u64,
        province: Option<&str>,
    ) {
        let Some(f) = self.th().front(front).cloned() else {
            return;
        };
        let Ok((_, side)) = self.war_side(id, f.war) else {
            return;
        };
        let axis = self.th_mut().axes.entry(front).or_default();
        axis.wish[side] = province.map(Into::into);
        self.aim(&f, side, true);
        let text = province.map_or_else(
            || "the staff chooses the way".into(),
            |p| format!("towards {}", self.province_name(content, p)),
        );
        self.event(id, false, format!("{}: {text}.", f.name));
    }
    /// Where one side of a front stands with the province it is fighting for.
    pub fn axis_view(&self, content: &Content, front: u64, side: usize) -> Option<AxisView> {
        let theatre = &self.strategy.as_ref()?.theatre;
        let f = theatre.front(front)?;
        let axis = theatre.axes.get(&front)?;
        let province = axis.target[side].clone()?;
        let choice = self
            .axis_choices(f, side)
            .into_iter()
            .find(|c| c.province == province)?;
        let drift = self.front_report(content, front)?.drift * if side == 0 { 2 } else { -2 };
        let pace = i64::from(drift) * self.ground_pace(f, side) / i64::from(choice.time);
        Some(AxisView {
            percent: axis.ground[side] / 10,
            freeing: choice.freeing,
            ordered: axis.wish[side].as_deref() == Some(province.as_str()),
            weeks: (pace > 0)
                .then(|| ((WHOLE - i64::from(axis.ground[side]) + pace - 1) / pace) as i32),
            province,
        })
    }
    /// Supply lost to the road towards the next province and to partisans behind it.
    pub(super) fn road_ahead(&self, front: &Front, side: usize) -> (i32, i32) {
        let theatre = self.th();
        let own = &front.sides[side];
        let roads = theatre
            .axes
            .get(&front.id)
            .and_then(|a| a.target[side].as_deref())
            .and_then(|id| self.st().province(id))
            .filter(|p| p.holder != own.0)
            .map_or(0, |p| ((p.infrastructure - 50) / 5).clamp(-8, 0));
        let (mut sum, mut count) = (0, 0);
        for h in theatre.ground.values().filter(|h| &h.by == own) {
            sum += h.resistance;
            count += 1;
        }
        (roads, -(sum / count.max(1)) / 10)
    }
    /// Provinces either side of a table could talk about.
    pub(super) fn contested_provinces(&self, taker: &CountryId, giver: &CountryId) -> Vec<String> {
        let theatre = self.th();
        let mut out: BTreeSet<String> = theatre.ground.keys().cloned().collect();
        out.extend(theatre.claims.keys().cloned());
        out.extend(
            province_profiles()
                .iter()
                .filter(|p| &p.country == taker)
                .map(|p| p.id.clone()),
        );
        out.retain(|id| self.st().province_holder(id) == Some(giver.0.as_str()));
        out.into_iter().collect()
    }
    /// Provinces one of two governments still occupies after an armistice, with the
    /// government that would lose them in a final peace.
    pub(super) fn frozen_ground(&self, a: &CountryId, b: &CountryId) -> Vec<(String, CountryId)> {
        self.th()
            .ground
            .iter()
            .filter_map(|(id, h)| {
                let holder = self.st().province_holder(id)?;
                let pair = (holder == a.0 && &h.by == b) || (holder == b.0 && &h.by == a);
                pair.then(|| (id.clone(), CountryId(holder.into())))
            })
            .collect()
    }
    /// Percent-thousandths of an ordinary province won by one point of progress.
    fn ground_pace(&self, front: &Front, side: usize) -> i64 {
        let whose = |i: usize| {
            self.st()
                .provinces_of(&front.sides[i].0)
                .filter(|(id, _)| province_profile(id).is_some())
                .count() as i64
        };
        // Taking land back moves at the pace it was lost.
        let freeing = self.th().axes.get(&front.id).is_some_and(|a| {
            a.target[side]
                .as_deref()
                .is_some_and(|t| self.st().province_holder(t) == Some(front.sides[side].0.as_str()))
        });
        // Whole provinces × reach, for one percent of the way.
        (whose(if freeing { side } else { 1 - side }) * REACH).max(REACH)
    }
    /// Make sure a side has a province to fight for. A changed objective may move it.
    fn aim(&mut self, front: &Front, side: usize, rethink: bool) -> Option<AxisChoice> {
        let choices = self.axis_choices(front, side);
        let axis = self.th_mut().axes.entry(front.id).or_default();
        let now = axis.target[side].as_deref();
        let kept = choices
            .iter()
            .find(|c| Some(c.province.as_str()) == now && !rethink);
        // Land lost since is fought for before anything new.
        let kept = kept.filter(|c| c.freeing || !choices.iter().any(|x| x.freeing));
        let next = kept.or(choices.first()).cloned();
        let id = next.as_ref().map(|c| c.province.clone());
        if axis.target[side] != id {
            axis.target[side] = id;
            axis.ground[side] = 0;
        }
        next
    }
    /// Turn what the battles moved into ground, on every front of every war.
    pub(super) fn settle_ground(&mut self, content: &Content) {
        if self.th().fronts.is_empty() && self.th().ground.is_empty() && self.th().axes.is_empty() {
            return;
        }
        self.sort_ground(content);
        let fronts: Vec<Front> = self.th().fronts.clone();
        let mut changed = false;
        for f in fronts.iter().filter(|f| f.kind != FrontKind::Proxy) {
            for side in [0, 1] {
                let axis = self.th().axes.get(&f.id);
                if let Some(wish) = axis.and_then(|a| a.wish[side].clone())
                    && self.axis_objective_legal(content, f, side, &wish).is_err()
                {
                    self.th_mut().axes.get_mut(&f.id).expect("axis").wish[side] = None;
                }
                self.aim(f, side, false);
            }
            let axis = &self.th().axes[&f.id];
            let delta = f.progress - axis.covered;
            if delta == 0 {
                continue;
            }
            self.th_mut().axes.get_mut(&f.id).expect("axis").covered = f.progress;
            changed |= self.move_line(content, f, usize::from(delta < 0), delta.abs());
            for side in [0, 1] {
                self.aim(f, side, false);
            }
        }
        if changed {
            let ids: Vec<CountryId> = self.st().nations.keys().cloned().collect();
            for id in &ids {
                self.ground_accounts(content, id);
            }
        }
    }
    /// Spend points of progress for one side. Tells whether a province changed hands.
    fn move_line(&mut self, content: &Content, f: &Front, side: usize, points: i32) -> bool {
        let mut work = i64::from(points) * self.ground_pace(f, side);
        // First push back what the other side has of its next province.
        if let Some(theirs) = self.aim(f, 1 - side, false) {
            let axis = self.th_mut().axes.get_mut(&f.id).expect("axis");
            let time = i64::from(theirs.time);
            let back = (work / time).min(i64::from(axis.ground[1 - side]));
            axis.ground[1 - side] -= back as i32;
            work -= back * time;
        }
        let mut changed = false;
        // Nobody overruns more than this many provinces in one go.
        for _ in 0..40 {
            let Some(choice) = self.aim(f, side, false) else {
                break;
            };
            let time = i64::from(choice.time);
            let axis = self.th_mut().axes.get_mut(&f.id).expect("axis");
            let need = (WHOLE - i64::from(axis.ground[side])) * time;
            if work < need {
                axis.ground[side] += (work / time) as i32;
                break;
            }
            work -= need;
            axis.target[side] = None;
            axis.ground[side] = 0;
            if axis.wish[side].as_deref() == Some(choice.province.as_str()) {
                axis.wish[side] = None;
            }
            self.take_ground(content, f, side, &choice);
            changed = true;
        }
        changed
    }
    fn take_ground(&mut self, content: &Content, f: &Front, side: usize, choice: &AxisChoice) {
        let (own, foe) = (&f.sides[side], &f.sides[1 - side]);
        let place = self.province_name(content, &choice.province);
        let id = &choice.province;
        if choice.freeing {
            let old = self.th_mut().ground.remove(id);
            self.lift_province_mood(id, 10);
            let who = old.map_or_else(|| foe.clone(), |h| h.by);
            self.event(own, own == &self.player, format!("{place} is free again."));
            self.event(
                &who,
                false,
                format!("Our troops leave {place} to {}.", name(content, own)),
            );
            self.nation_mut(own).gain_prestige(1);
            return;
        }
        let start = self.ground_anger(id);
        let since = self.day;
        self.th_mut().ground.insert(
            id.clone(),
            HeldGround {
                by: own.clone(),
                war: f.war,
                since,
                resistance: start / 2,
            },
        );
        self.event(own, false, format!("Our troops take {place}."));
        let me = foe == &self.player;
        self.event(foe, me, format!("{place} falls to {}.", name(content, own)));
    }
    fn lift_province_mood(&mut self, id: &str, by: i32) {
        if let Some(p) = self.st_mut().provinces.provinces.get_mut(id) {
            p.mood = (p.mood + by).clamp(0, 100);
        }
    }
    /// Where resistance in a province settles under foreign soldiers, by cause.
    pub fn ground_anger_parts(&self, id: &str) -> Vec<(String, i32)> {
        let Some(p) = province_profile(id) else {
            return vec![];
        };
        let mut out = vec![("Foreign soldiers in the streets".to_string(), 55)];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                out.push((label.into(), v));
            }
        };
        add("No love for the old capital", -2 * p.restive);
        add("Broken country, good hiding places", {
            match province_terrain(id) {
                Terrain::Mountains | Terrain::Jungle => 12,
                Terrain::Desert | Terrain::Steppe => -6,
                _ => 0,
            }
        });
        if let Some(h) = self.th().ground.get(id) {
            if self.th().claims.get(id).is_some_and(|c| c.by == h.by) {
                add("Many here were your citizens", -30);
            }
            add(
                "Months of occupation",
                (self.day.units().saturating_sub(h.since.units()) / 60).min(20) as i32,
            );
        }
        out
    }
    fn ground_anger(&self, id: &str) -> i32 {
        self.ground_anger_parts(id)
            .iter()
            .map(|(_, v)| v)
            .sum::<i32>()
            .clamp(0, 100)
    }
    /// Army points an occupied province ties down.
    pub fn ground_garrison(&self, id: &str) -> i32 {
        let Some(h) = self.th().ground.get(id) else {
            return 0;
        };
        let people = province_profile(id).map_or(0, |p| p.people);
        1 + i32::from(people >= 80) + h.resistance / 45
    }
    pub(super) fn ground_garrisons(&self, id: &CountryId) -> i32 {
        self.th()
            .ground
            .iter()
            .filter(|(_, h)| &h.by == id)
            .map(|(p, _)| self.ground_garrison(p))
            .sum()
    }
    /// Percent of each industry that stands idle behind enemy lines.
    pub(in super::super) fn ground_idle(&self, id: &CountryId) -> [i64; GOODS] {
        let mut lost = [0_i64; GOODS];
        let state = self.st();
        if state.theatre.ground.is_empty() {
            return lost;
        }
        for province in state.theatre.ground.keys() {
            if let Some(p) = state.province(province).filter(|p| p.holder == id.0) {
                for (sum, v) in lost.iter_mut().zip(p.levels) {
                    *sum += i64::from(v);
                }
            }
        }
        if let Some(n) = state.industry.nations.get(id) {
            for (sum, all) in lost.iter_mut().zip(n.levels) {
                *sum = *sum * 70 / i64::from(all.max(1));
            }
        }
        lost
    }
    /// Drop occupations whose war is over and fronts that have closed. After an
    /// armistice both armies stay where they are.
    pub(in super::super) fn sort_ground(&mut self, content: &Content) {
        let state = self.st();
        let open: BTreeSet<u64> = state.theatre.fronts.iter().map(|f| f.id).collect();
        let mut free = vec![];
        let mut renewed = vec![];
        for (id, h) in &state.theatre.ground {
            let Some(holder) = state.province_holder(id) else {
                continue;
            };
            let holder = CountryId(holder.into());
            let war = state.wars.iter().find(|w| {
                w.side(&h.by).is_some()
                    && w.side(&holder).is_some()
                    && w.side(&h.by) != w.side(&holder)
            });
            match war {
                Some(w) if w.id != h.war => renewed.push((id.clone(), w.id)),
                Some(_) => {}
                None if self.frozen_between(&h.by, &holder).is_some() => {}
                None => free.push((id.clone(), h.by.clone(), holder)),
            }
        }
        let done = !free.is_empty();
        let theatre = self.th_mut();
        theatre.axes.retain(|id, _| open.contains(id));
        for (id, war) in renewed {
            theatre.ground.get_mut(&id).expect("held ground").war = war;
        }
        let mut home: BTreeMap<(CountryId, CountryId), Vec<String>> = BTreeMap::new();
        for (id, by, holder) in free {
            self.th_mut().ground.remove(&id);
            if holder != by {
                home.entry((holder, by))
                    .or_default()
                    .push(self.province_name(content, &id));
            }
        }
        for ((holder, by), places) in home {
            self.event(
                &holder,
                false,
                format!("{} leaves {}.", name(content, &by), places.join(", ")),
            );
        }
        if done {
            let ids: Vec<CountryId> = self.st().nations.keys().cloned().collect();
            for id in &ids {
                self.ground_accounts(content, id);
            }
        }
    }
    /// Resistance, partisans and the bill, once a month.
    pub(super) fn ground_monthly(&mut self, content: &Content, ids: &[CountryId]) {
        let held: Vec<(String, HeldGround)> = self
            .th()
            .ground
            .iter()
            .map(|(id, h)| (id.clone(), h.clone()))
            .collect();
        for (id, h) in held {
            let target = self.ground_anger(&id);
            let next = h.resistance + (target - h.resistance).clamp(-4, 6);
            if let Some(h) = self.th_mut().ground.get_mut(&id) {
                h.resistance = next;
            }
            if next < PARTISAN_LEVEL || self.roll(&format!("partisans:{id}"), 100) >= 5 {
                continue;
            }
            self.th_mut().ground.remove(&id);
            self.lift_province_mood(&id, 15);
            let place = self.province_name(content, &id);
            let holder = self.st().province_holder(&id).unwrap_or("").to_string();
            self.world_news(
                &[&h.by, &CountryId(holder)],
                &format!(
                    "Partisans drive the garrison of {} out of {place}.",
                    name(content, &h.by)
                ),
            );
        }
        for id in ids {
            self.ground_accounts(content, id);
        }
    }
    /// Money lost and won with provinces, as named modifiers.
    pub(in super::super) fn ground_accounts(&mut self, content: &Content, id: &CountryId) {
        let (mut lost, mut run) = (0, 0);
        for (province, h) in &self.th().ground {
            if self.st().province_holder(province) == Some(id.0.as_str()) {
                lost += self.province_worth(content, province, id) / 20;
            } else if &h.by == id {
                run += (self.province_worth(content, province, id) / 80).min(25)
                    - self.ground_garrison(province) * 2
                    - h.resistance / 15;
            }
        }
        let (mut gone, mut won) = (0, 0);
        for p in province_profiles() {
            let Some(now) = self.st().province(&p.id) else {
                continue;
            };
            if &p.country == id && now.holder != id.0 {
                gone += self.province_worth(content, &p.id, id) * 6 / 100;
            } else if &p.country != id && now.holder == id.0 {
                let taxed = if now.mood < 40 { 3 } else { 6 };
                won += self.province_worth(content, &p.id, id) * taxed / 100;
            }
        }
        let n = self.nation_mut(id);
        for (source, v) in [
            ("Provinces under enemy occupation", -lost.min(250)),
            ("Occupied provinces", run.clamp(-80, 80)),
            ("Lost provinces", -gone.min(400)),
            ("Provinces won", won.min(400)),
        ] {
            n.set_modifier(source, EffectKind::Income, v);
        }
    }

    // ---- At the peace table --------------------------------------------------------

    /// War score a province is worth, before the reasons of one war.
    pub fn province_price(province: &str) -> i32 {
        province_profile(province).map_or(99, |p| (14 + p.economy / 3 + p.people / 10).min(75))
    }
    /// Whether a government could sign a province away, and to whom.
    pub(in crate::strategy) fn cede_province_legal(
        &self,
        content: &Content,
        taker: &CountryId,
        giver: &CountryId,
        province: &str,
    ) -> Result<(), String> {
        let state = self.st();
        let place = self.province_name(content, province);
        let them = name(content, giver);
        let profile = province_profile(province).ok_or("Unknown province.")?;
        if state.province_holder(province) != Some(giver.0.as_str()) {
            return Err(format!("{place} is not theirs to give."));
        }
        let claimed = self.province_claimed(province, taker);
        let held = state.theatre.ground.get(province).is_some_and(|h| {
            &h.by == taker
                || state.wars_of(taker).any(|w| {
                    w.side(&h.by) == w.side(taker)
                        && w.side(giver).is_some_and(|s| w.side(taker) != Some(s))
                })
        });
        if !claimed && !held {
            return Err(format!("Your troops do not hold {place}."));
        }
        if self.wholly_occupied(giver, taker) {
            return self.annexation_legal(content, taker, giver, province);
        }
        if &profile.country == giver {
            if seat_province(giver) == Some(province) {
                return Err(format!("No government of {them} signs away its capital."));
            }
            let opening = province_profiles()
                .iter()
                .filter(|p| &p.country == giver)
                .count();
            let left = state
                .provinces_of(&giver.0)
                .filter(|(id, _)| province_profile(id).is_some_and(|p| &p.country == giver))
                .count();
            if (left - 1) * 3 < opening * 2 {
                return Err(format!("{them} would not survive losing more."));
            }
        }
        Ok(())
    }
    /// The province used to belong to this government, or does by an old claim.
    pub fn province_claimed(&self, province: &str, by: &CountryId) -> bool {
        self.th().claims.get(province).is_some_and(|c| &c.by == by)
            || province_profile(province).is_some_and(|p| &p.country == by)
                && self.st().province_holder(province) != Some(by.0.as_str())
    }
    /// Hand a province over for good, with its industry, its anger and a claim.
    pub(in super::super) fn cede_province(
        &mut self,
        content: &Content,
        taker: &CountryId,
        giver: &CountryId,
        province: &str,
    ) -> String {
        if self.st().province_holder(province) != Some(giver.0.as_str()) {
            return String::new();
        }
        if self.last_province_of_all(province) {
            return self.annex_nation(content, taker, giver, province);
        }
        let regained = self.province_claimed(province, taker);
        let economy = province_profile(province).map_or(0, |p| p.economy);
        self.th_mut().ground.remove(province);
        if self.transfer_province(province, &taker.0).is_err() {
            return String::new();
        }
        let place = self.province_name(content, province);
        let (us, them) = (name(content, taker), name(content, giver));
        self.lift_province_mood(province, if regained { 5 } else { -25 });
        let day = self.day;
        let home = province_profile(province).is_some_and(|p| &p.country == taker);
        let claims = &mut self.th_mut().claims;
        claims.remove(province);
        if !home {
            claims.insert(
                province.into(),
                ProvinceClaim {
                    by: giver.clone(),
                    since: day,
                },
            );
            self.hold_grievance(giver, taker, 20 + economy / 15, format!("Loss of {place}"));
            self.add_ground(
                content,
                giver,
                taker,
                GroundKind::LostProvince,
                Some(province),
                30,
            );
        }
        let infamy = (5 + economy / 9) / if regained { 3 } else { 1 };
        self.theatre_infamy(taker, infamy, &format!("Took {place} from {them}"));
        self.incident(taker, giver, &format!("Took {place}"), -15);
        for id in [taker, giver] {
            self.ground_accounts(content, id);
        }
        format!("{place} passes from {them} to {us}.")
    }
    /// Provinces that change hands when an enemy gives up completely: land the winner
    /// once lost and now holds again.
    pub(in super::super) fn reclaimed_ground(
        &self,
        content: &Content,
        winner: &CountryId,
        loser: &CountryId,
    ) -> Vec<Demand> {
        self.th()
            .ground
            .iter()
            .filter(|(id, h)| {
                &h.by == winner
                    && self.province_claimed(id, winner)
                    && self.cede_province_legal(content, winner, loser, id).is_ok()
            })
            .map(|(id, _)| Demand::CedeProvince {
                province: id.clone(),
            })
            .take(2)
            .collect()
    }
    /// Provinces an AI winner wants to keep: its own first, and others only when it is
    /// the grasping kind and the ground is on its border or never loved the old capital.
    pub(super) fn wanted_provinces(
        &self,
        content: &Content,
        war: &War,
        from: &CountryId,
    ) -> Vec<Demand> {
        let other = war.opponent(from);
        let grasping = self.assertiveness(content, from) >= 55 && war.score_for(from) >= 60;
        let mut wanted: Vec<(i32, String)> = self
            .th()
            .ground
            .keys()
            .filter(|id| self.cede_province_legal(content, from, other, id).is_ok())
            .filter_map(|id| {
                if self.province_claimed(id, from) {
                    return Some((-100, id.clone()));
                }
                let near = province_neighbours(id)
                    .iter()
                    .any(|n| self.st().province_holder(n) == Some(from.0.as_str()));
                let restive = province_profile(id).map_or(0, |p| p.restive);
                (grasping
                    && near
                    && (from == &self.player || restive >= 4 || self.wholly_occupied(other, from)))
                .then(|| (Self::province_price(id), id.clone()))
            })
            .collect();
        wanted.sort();
        wanted
            .into_iter()
            .take(1)
            .map(|(_, province)| Demand::CedeProvince { province })
            .collect()
    }
    /// Name an objective for a government the player does not run: land it lost before,
    /// or the best prize within reach.
    pub(super) fn ai_axis(
        &mut self,
        content: &Content,
        id: &CountryId,
        front: &Front,
        side: usize,
    ) {
        if front.kind == FrontKind::Proxy
            || self
                .th()
                .axes
                .get(&front.id)
                .is_some_and(|a| a.wish[side].is_some())
            || front.kind == FrontKind::Landing && side == 1
        {
            return;
        }
        let near: Vec<AxisChoice> = self.axis_choices(front, side);
        if near.iter().any(|c| c.freeing) {
            return;
        }
        let mut prizes: BTreeSet<&str> = near.iter().map(|c| c.province.as_str()).collect();
        for c in &near {
            prizes.extend(province_neighbours(&c.province));
        }
        let best = prizes
            .into_iter()
            .filter(|p| self.axis_objective_legal(content, front, side, p).is_ok())
            .filter_map(|p| {
                let profile = province_profile(p)?;
                let now = self.st().province(p)?;
                let hard = match province_terrain(p) {
                    Terrain::Mountains | Terrain::Jungle => 45,
                    Terrain::Desert | Terrain::Steppe => 20,
                    _ => 0,
                };
                let worth = i32::from(self.province_claimed(p, id)) * 200
                    + profile.economy
                    + now.infrastructure / 2
                    - hard
                    - if near.iter().any(|c| c.province == p) {
                        0
                    } else {
                        25
                    };
                Some((worth, std::cmp::Reverse(p.to_string())))
            })
            .max();
        if let Some((_, std::cmp::Reverse(p))) = best {
            self.ai_order(
                content,
                id,
                StrategyAction::Theatre(TheatreOrder::SetAxis {
                    front: front.id,
                    province: Some(p),
                }),
            );
        }
    }
    pub(super) fn axis_valid(&self) -> bool {
        let state = self.st();
        let known = |id: &CountryId| state.nations.contains_key(id);
        let place = |id: &String| province_profile(id).is_some();
        state.theatre.axes.values().all(|a| {
            a.wish.iter().flatten().all(place)
                && a.target.iter().flatten().all(place)
                && a.ground.iter().all(|g| (0..WHOLE as i32).contains(g))
                && (-100..=100).contains(&a.covered)
        }) && state
            .theatre
            .ground
            .iter()
            .all(|(id, h)| place(id) && known(&h.by) && (0..=100).contains(&h.resistance))
            && state
                .theatre
                .claims
                .iter()
                .all(|(id, c)| place(id) && known(&c.by))
    }
}
