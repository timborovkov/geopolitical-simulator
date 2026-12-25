//! How technologies reach buildings: which methods they open, how much more each kind of
//! business makes with them, and how knowledge spreads to those who do no research.
use super::*;

/// Technologies of the tree that open methods of buildings. AUTHORED.
const OPENS: [(&str, &str); 26] = [
    ("high_yield_seeds", "tractors"),
    ("precision_farming", "modern_farming"),
    ("trunk_routes", "heavy_plant"),
    ("precision_engineering", "precision_tools"),
    ("precision_engineering", "modern_steel"),
    ("precision_engineering", "refining"),
    ("precision_engineering", "modern_mining"),
    ("specialty_chemicals", "petrochemistry"),
    ("advanced_alloys", "electric_steel"),
    ("computer_aided_design", "computer_control"),
    ("lean_production", "automation"),
    ("industrial_robotics", "robotics"),
    ("modular_construction", "modern_building"),
    ("microelectronics", "personal_computers"),
    ("deep_submicron_chips", "fine_chips"),
    ("broadband_networks", "internet"),
    ("packet_networks", "mobile_phones"),
    ("container_logistics", "containers"),
    ("low_cost_aviation", "jet_engines"),
    ("combined_cycle", "turbines"),
    ("horizontal_drilling", "oil_recovery"),
    ("deepwater_fields", "deep_wells"),
    ("wind_farms", "wind"),
    ("grid_batteries", "cheap_renewables"),
    ("modern_pharmacology", "modern_medicine"),
    ("genome_mapping", "biotech"),
];
/// Governments that must master something before others can learn it from them.
const FEW: usize = 5;
/// Millionths that a promised percent brings. Half of ordinary progress is already in what people
/// learn every year in every country. AUTHORED.
const PERCENT: i64 = 5_000;

/// The technology that opens a method.
pub fn eco_tech_for(method: &str) -> Option<&'static Tech> {
    let key = OPENS.iter().find(|o| o.1 == method)?.0;
    tech(key)
}
/// The kinds of building that make a coarse good.
fn makers(good: Good) -> impl Iterator<Item = u8> {
    let t = eco_table();
    t.kinds.iter().enumerate().filter_map(move |(i, k)| {
        let makes = k.main < ECO_GOODS
            && t.goods[k.main].traded
            && eco_coarse_good(&t.goods[k.main].id) == good;
        makes.then_some(i as u8)
    })
}
/// The kinds of building that a national effort helps: 0 for industry, 1 for power, 2 for farms.
fn helped(group: usize, k: &EcoKind) -> bool {
    match group {
        0 => k.category == "industry",
        1 => k.category == "power",
        _ => k.category == "farm",
    }
}
impl World {
    /// Percent that programmes and other lasting efforts of a country add to its industry, its
    /// power stations and its farms.
    fn eco_efforts(&self, id: &CountryId) -> [i64; 3] {
        let c = &self.countries[id];
        let industry = self
            .st()
            .nations
            .get(id)
            .map_or(0, |n| n.modifier(EffectKind::Production));
        [
            industry.into(),
            (c.energy_capacity - c.opening_energy_capacity).into(),
            (c.food_capacity - c.opening_food_capacity).into(),
        ]
    }
    /// What a country knows and does on the first day is part of its opening.
    pub(super) fn open_research(&self, id: &CountryId, book: &mut EcoBook) {
        if let Some(n) = self.st().industry.nations.get(id) {
            book.learned = n.research.known.clone();
        }
        book.efforts = self.eco_efforts(id);
    }
    /// Once a month: bring what was learned since to the buildings.
    pub(super) fn follow_research(&self, economy: &mut EcoState) {
        if !economy.week.is_multiple_of(ECO_MONTH) {
            return;
        }
        let t = eco_table();
        for (id, n) in &self.st().industry.nations {
            let (Some(book), Some(land)) =
                (economy.books.get_mut(&id.0), economy.lands.get_mut(&id.0))
            else {
                continue;
            };
            // Who is far behind learns most of this from others already, year by year.
            let worth = PERCENT * (1000 - land.behind() * 7 / 10) / 1000;
            let new: Vec<String> = n
                .research
                .known
                .difference(&book.learned)
                .cloned()
                .collect();
            for key in new {
                for (_, method) in OPENS.iter().filter(|o| o.0 == key) {
                    land.known.insert((*method).into());
                }
                for effect in tech(&key).map_or(&[][..], |t| t.effects) {
                    match *effect {
                        TechEffect::Output(good, percent) => {
                            for kind in makers(good) {
                                *land.gains.entry(kind).or_insert(0) += i64::from(percent) * worth;
                            }
                        }
                        TechEffect::Saves(good, percent) => {
                            for (g, info) in t.goods.iter().enumerate() {
                                if info.traded && eco_coarse_good(&info.id) == good {
                                    *land.thrifts.entry(g as u8).or_insert(0) +=
                                        i64::from(percent) * worth;
                                }
                            }
                        }
                        TechEffect::Deposits(good, percent) => {
                            let found: Vec<&str> = makers(good)
                                .map(|k| &*t.kinds[usize::from(k)].limit)
                                .collect();
                            for p in economy.places.iter_mut().filter(|p| p.land == id.0) {
                                for (by, room) in &mut p.limits {
                                    if found.contains(&&**by) {
                                        *room += *room * i64::from(percent) / 100;
                                    }
                                }
                            }
                        }
                        TechEffect::BuildSpeed(percent) => {
                            land.cost = (land.cost * (100 - i64::from(percent) / 2) / 100).max(1);
                        }
                        TechEffect::Freight(percent) => {
                            let centre = t.kinds.iter().position(|k| k.main == ECO_TRADE);
                            if let Some(k) = centre {
                                *land.gains.entry(k as u8).or_insert(0) +=
                                    i64::from(percent) * worth;
                            }
                        }
                        _ => {}
                    }
                }
                book.learned.insert(key);
            }
            let now = self.eco_efforts(id);
            for (group, (now, before)) in now.iter().zip(&mut book.efforts).enumerate() {
                let change = now - std::mem::replace(before, *now);
                if change != 0 {
                    for (i, k) in t.kinds.iter().enumerate() {
                        if helped(group, k) {
                            *land.gains.entry(i as u8).or_insert(0) += change * worth;
                        }
                    }
                }
            }
        }
        if economy.week.is_multiple_of(ECO_YEAR) {
            Self::spread_knowledge(economy);
        }
    }
    /// Countries that can pay for it learn in time what several others have mastered.
    fn spread_knowledge(economy: &mut EcoState) {
        let incomes: BTreeMap<String, i64> = economy
            .lands
            .iter()
            .map(|(code, l)| {
                let heads = economy.people_in(code).max(1);
                (code.clone(), eco_part(l.flows.real, ECO_WEEKS, heads))
            })
            .collect();
        for (_, method) in OPENS {
            let masters = economy
                .lands
                .values()
                .filter(|l| l.known.contains(method))
                .count();
            if masters < FEW {
                continue;
            }
            // Dollars of output per head and year that it takes; less when it is common.
            let least = 30_000 / masters as i64 * FEW as i64 / 5;
            for (code, l) in &mut economy.lands {
                if incomes[code] >= least && !l.known.contains(method) {
                    l.known.insert(method.into());
                }
            }
        }
    }
}
