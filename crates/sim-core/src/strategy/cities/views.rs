//! Read-only views of cities for maps, panels and tooltips.
use super::*;

/// Everything a client needs to draw or describe one city.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CityView {
    pub province: &'static str,
    pub profile: &'static CityProfile,
    pub look: CityLook,
    pub name: String,
    pub holder: String,
    pub people: i64,
    pub rank: CityRank,
    /// Buildings in ruins, 0 through 100.
    pub ruin: i32,
    /// Armies are fighting over the province.
    pub fighting: bool,
    pub occupied: bool,
    /// Seat of the government that rules here.
    pub capital: bool,
    /// Roads, power and telephones, 0 through 100.
    pub infrastructure: i32,
    /// Finished stages of a new port.
    pub port: i32,
    /// Levels of industry that stand here, largest first.
    pub industry: Vec<(Good, i32)>,
    /// What is being built here, with percent done.
    pub building: Vec<(String, i32)>,
}
impl CityView {
    pub fn kind(&self) -> CityKind {
        self.profile.kind
    }
    pub fn opened(&self) -> i64 {
        i64::from(self.profile.people) * 1000
    }
}
fn same_place(a: &str, b: &str) -> bool {
    let first = |s: &str| s.split([',', ' ']).next().unwrap_or("").to_lowercase();
    !a.is_empty() && first(a) == first(b)
}
impl World {
    /// The named cities of one province.
    pub fn city_views(&self, content: &Content, province: &str) -> Vec<CityView> {
        let (Some(state), Some(group)) = (&self.strategy, city_group(province)) else {
            return vec![];
        };
        let Some(p) = state.province(province) else {
            return vec![];
        };
        // Smaller states run their own companies: what the place is known for stands in.
        let levels = |good: Good| match province_profile(province) {
            Some(_) => p.levels[good.index()],
            None => i32::from(matches!(good, Good::Consumer | Good::Machinery)),
        };
        let seat = content
            .country(&CountryId(p.holder.clone()))
            .map_or("", |c| c.capital.as_str());
        let here = |name: &str| same_place(name, seat);
        // What is being built here, with the part that is done.
        let queue = state.economy.lands.get(&p.holder).map(|l| &l.queue);
        let mut sites: BTreeMap<u8, (i64, i64)> = BTreeMap::new();
        for q in queue.into_iter().flatten() {
            if q.place == province && !q.renews {
                let sum = sites.entry(q.kind).or_default();
                *sum = (sum.0 + q.done, sum.1 + q.points);
            }
        }
        let home = |k: &EcoKind| {
            let traded = k.main < ECO_GOODS && eco_table().goods[k.main].traded;
            let good = traded.then(|| eco_coarse_good(&eco_table().goods[k.main].id));
            good.map_or(CityKind::Main, |g| group.home_of(g))
        };
        group
            .hubs
            .iter()
            .map(|city| {
                let kind = city.kind;
                let mut industry: Vec<(Good, i32)> = Good::ALL
                    .iter()
                    .filter(|g| group.home_of(**g) == kind)
                    .map(|g| (*g, levels(*g)))
                    .filter(|(_, v)| *v > 0)
                    .collect();
                industry.sort_by_key(|(g, v)| (-v, *g));
                let mut building: Vec<(String, i32)> = sites
                    .iter()
                    .map(|(kind, v)| (&eco_table().kinds[usize::from(*kind)], v))
                    .filter(|(k, _)| home(k) == kind)
                    .map(|(k, v)| (k.name.clone(), eco_part(v.0, 100, v.1.max(1)) as i32))
                    .collect();
                building.extend(
                    state
                        .provinces
                        .projects
                        .iter()
                        .filter(|w| w.province == province)
                        .filter(|w| {
                            let at = match w.work {
                                ProvinceWork::Port if group.has(CityKind::Port) => CityKind::Port,
                                ProvinceWork::Grid if group.has(CityKind::Works) => CityKind::Works,
                                _ => CityKind::Main,
                            };
                            at == kind
                        })
                        .map(|w| (w.work.label().to_string(), w.percent())),
                );
                CityView {
                    province: &group.province,
                    profile: city,
                    look: group.look,
                    name: self.city_name(province, kind).to_owned(),
                    holder: p.holder.clone(),
                    people: self.city_people(content, province, kind),
                    rank: self.city_rank(province, kind),
                    ruin: self.city_ruin(province, kind),
                    fighting: self.city_front(province),
                    occupied: state.theatre.ground.contains_key(province),
                    capital: here(&city.name) && !city.name.starts_with("Port of"),
                    infrastructure: p.infrastructure,
                    port: p.stages[ProvinceWork::Port as usize],
                    industry,
                    building,
                }
            })
            .collect()
    }
    /// The cities of every province in this campaign, in the order of the table.
    pub fn all_cities(&self, content: &Content) -> Vec<CityView> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        city_groups()
            .iter()
            .filter(|g| state.province(&g.province).is_some())
            .flat_map(|g| self.city_views(content, &g.province))
            .collect()
    }
}
