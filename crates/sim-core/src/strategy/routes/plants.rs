//! Power stations: years of building in one province, then power for the whole country.
use super::*;

/// Stations one government can build at the same time.
pub const POWER_PLANTS: usize = 2;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EnergyPlant {
    pub id: u64,
    pub source: PowerSource,
    pub province: String,
    pub done: u32,
    pub days: u32,
    pub paid: i64,
}
impl EnergyPlant {
    pub fn percent(&self) -> i32 {
        (self.done * 100 / self.days.max(1)) as i32
    }
}
impl PowerSource {
    /// Units one station adds, of [`POWER_UNITS`].
    pub fn size(self) -> i32 {
        match self {
            Self::Nuclear => 8000,
            Self::Renewable => 2500,
            _ => 4000,
        }
    }
    /// Days of building in an ordinary province.
    pub fn days(self) -> i64 {
        match self {
            Self::Coal => 1300,
            Self::Oil => 750,
            Self::Gas => 800,
            Self::Nuclear => 2500,
            Self::Hydro => 2100,
            Self::Renewable => 600,
        }
    }
    /// Tenths of a basis point of the economy.
    fn cost(self) -> i64 {
        match self {
            Self::Coal => 180,
            Self::Oil => 115,
            Self::Gas => 115,
            Self::Nuclear => 600,
            Self::Hydro => 285,
            Self::Renewable => 180,
        }
    }
    pub fn about(self) -> &'static str {
        match self {
            Self::Coal => {
                "Low running costs with domestic coal. Smoke lowers mood in the province."
            }
            Self::Oil => "Short construction time. Oil is the most expensive fuel.",
            Self::Gas => "Short construction time. Output depends on a steady gas supply.",
            Self::Nuclear => "Long and expensive construction. Needs no coal, oil or gas.",
            Self::Hydro => "Long construction. No fuel costs. Output falls in dry years.",
            Self::Renewable => {
                "Small units, short construction, no fuel costs. Solar research lowers the price."
            }
        }
    }
}
impl World {
    pub fn plant_cost(&self, content: &Content, id: &CountryId, source: PowerSource) -> i64 {
        let known = &self.st().industry.nations[id].research.known;
        let mut cost = source.cost();
        if source == PowerSource::Renewable && known.contains("cheap_solar") {
            cost = cost * 55 / 100;
        }
        if source == PowerSource::Nuclear && known.contains("advanced_reactors") {
            cost = cost * 80 / 100;
        }
        self.money_of(content, id, cost)
    }
    pub(super) fn plant_days(
        &self,
        content: &Content,
        id: &CountryId,
        source: PowerSource,
        province: &str,
    ) -> u32 {
        let speed = i64::from(self.build_speed(content, id));
        let lines = self
            .st()
            .province(province)
            .map_or(0, |p| i64::from(p.stages[ProvinceWork::Grid as usize]));
        (source.days() * 100 / (100 + speed + 8 * lines).max(50)).max(365) as u32
    }
    /// Why this kind of station cannot be built at all, if it cannot.
    pub fn plant_refusal(&self, id: &CountryId, source: PowerSource) -> Result<(), String> {
        let state = self.st();
        let grid = state
            .routes
            .grids
            .get(id)
            .ok_or("Power supply data arrive tomorrow.")?;
        let known = &state.industry.nations[id].research.known;
        let i = source.index();
        match source {
            PowerSource::Nuclear
                if grid.built[i] == 0
                    && state.nuclear.nations.get(id).is_none_or(|n| n.civil < 10) =>
            {
                return Err("Requires a civil nuclear industry.".into());
            }
            PowerSource::Hydro if grid.opening[i] < 1500 => {
                return Err("No river in your country is large enough for a dam.".into());
            }
            PowerSource::Hydro if grid.built[i] > grid.opening[i] * 9 / 5 => {
                return Err("All suitable rivers are already dammed.".into());
            }
            PowerSource::Renewable if !known.contains("wind_farms") => {
                return Err("Requires wind farm research.".into());
            }
            _ => {}
        }
        if grid.plants.len() >= POWER_PLANTS {
            return Err(format!(
                "{POWER_PLANTS} stations at a time. Finish one first."
            ));
        }
        Ok(())
    }
    pub(super) fn plant_site(
        &self,
        content: &Content,
        id: &CountryId,
        province: &str,
    ) -> Result<String, String> {
        let state = self.st();
        let place = self.province_name(content, province);
        if province_profile(province).is_none()
            || state.province_holder(province) != Some(id.0.as_str())
        {
            return Err(format!("{place} is not a province of yours."));
        }
        if self.occupied_provinces().contains_key(province) {
            return Err(format!("{place} is under enemy occupation."));
        }
        if self.rebel_provinces().contains_key(province) {
            return Err(format!("{place} is in rebel hands."));
        }
        if state.routes.grids[id]
            .plants
            .iter()
            .any(|p| p.province == province)
        {
            return Err(format!("{place} is already building a power station."));
        }
        Ok(place)
    }
    /// Provinces a station can stand in, the quickest to build first.
    pub fn plant_sites(
        &self,
        content: &Content,
        id: &CountryId,
        source: PowerSource,
    ) -> Vec<(String, u32)> {
        let mut out: Vec<(String, u32)> = self
            .st()
            .provinces_of(&id.0)
            .filter(|(p, _)| self.plant_site(content, id, p).is_ok())
            .map(|(p, _)| (p.to_string(), self.plant_days(content, id, source, p)))
            .collect();
        // The quickest first, then where most power is used.
        out.sort_by_cached_key(|(p, days)| {
            let size = province_profile(p).map_or(0, |i| i.economy);
            (*days, -size, p.clone())
        });
        out
    }
    pub(super) fn step_plants(&mut self, content: &Content) {
        let mut finished = vec![];
        let (occupied, rebels) = (self.occupied_provinces(), self.rebel_provinces());
        for (id, g) in &mut self.st_mut().routes.grids {
            for p in &mut g.plants {
                // Nobody builds under fire.
                if !occupied.contains_key(&p.province) && !rebels.contains_key(&p.province) {
                    p.done += 1;
                }
                if p.done >= p.days {
                    finished.push((id.clone(), p.clone()));
                }
            }
            g.plants.retain(|p| p.done < p.days);
        }
        for (id, plant) in finished {
            let state = self.st_mut();
            let g = state.routes.grids.get_mut(&id).expect("grid");
            g.built[plant.source.index()] += plant.source.size();
            if let Some(p) = state.provinces.provinces.get_mut(&plant.province) {
                p.infrastructure = (p.infrastructure + 1).min(100);
                let smoke = matches!(plant.source, PowerSource::Coal | PowerSource::Nuclear);
                p.mood = (p.mood + if smoke { -3 } else { 2 }).clamp(0, 100);
            }
            let text = format!(
                "A new power station opens in {}: {} power, +{}% supply.",
                self.province_name(content, &plant.province),
                plant.source.label().to_lowercase(),
                f1(plant.source.size() / 100)
            );
            self.event(&id, false, text);
        }
    }
}
/// Tenths as people write them: 40 is "4", 25 is "2.5".
pub(super) fn f1(tenths: i32) -> String {
    if tenths % 10 == 0 {
        format!("{}", tenths / 10)
    } else {
        format!("{}.{}", tenths / 10, tenths % 10)
    }
}
