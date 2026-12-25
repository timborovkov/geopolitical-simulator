//! Disasters: when they come, how large they are, and the record of each.
use super::super::views::{bps, target_name};
use super::*;

/// Force and other fine shares are counted in ten-thousandths.
const FINE: i64 = 10_000;
/// Records kept, and days that a large disaster stays on the list.
const RECORDS: usize = 90;
const REMEMBERED: u32 = 3 * 365;

/// One disaster in one country. A strike that crosses a border leaves one record in each.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Disaster {
    pub id: u64,
    pub hazard: Hazard,
    pub day: CampaignDay,
    /// The government or smaller state that has to answer.
    pub holder: String,
    /// The province hit hardest, and how many were hit in all.
    pub province: String,
    pub places: u8,
    /// 1 minor to 5 catastrophic.
    pub size: u8,
    pub dead: i64,
    pub homeless: i64,
    /// Damage in millions. For a drought: thousandths of the harvest missing at worst.
    pub loss: i64,
    /// Protection against the main danger when it came, in thousandths.
    pub ready: i32,
    /// Droughts run on until this is set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub over: Option<CampaignDay>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<ReliefAnswer>,
    /// The day on which the government asked other countries for help.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appeal: Option<CampaignDay>,
    /// Who sent help.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub helpers: Vec<CountryId>,
    /// The true damage is being kept from the public.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
}
impl Disaster {
    pub fn size_word(&self) -> &'static str {
        ["Minor", "Moderate", "Serious", "Severe", "Catastrophic"]
            [usize::from(self.size.clamp(1, 5)) - 1]
    }
}
impl Disaster {
    /// Large enough for newspapers on the other side of the world.
    pub fn newsworthy(&self) -> bool {
        if self.hazard == Hazard::Drought {
            self.dead >= 10_000 || self.loss >= 250 && self.places > 2
        } else {
            self.dead >= 2500 || self.loss >= 8000
        }
    }
}
/// What a hazard does to the part of a province that it hits hard.
struct Blow {
    /// Smallest and largest force.
    least: i64,
    most: i64,
    /// Deaths per million people hit where nothing protects them.
    deadly: i64,
    /// Percent of those hit who lose their homes.
    homes: i64,
    /// Percent of the force that stops industry.
    wreck: i64,
    /// Percent of deaths, then of damage, that full protection prevents.
    saves: &'static [(Safeguard, i64, i64)],
}
fn blow(hazard: Hazard) -> Blow {
    use Safeguard as S;
    let b = |least, most, deadly, homes, wreck, saves| Blow {
        least,
        most,
        deadly,
        homes,
        wreck,
        saves,
    };
    match hazard {
        Hazard::Quake => b(
            4,
            2500,
            65_000,
            40,
            100,
            &[(S::Codes, 85, 65), (S::Rescue, 25, 0)],
        ),
        Hazard::Wave => b(
            5,
            1500,
            60_000,
            50,
            80,
            &[(S::Warning, 75, 0), (S::Dykes, 35, 40), (S::Rescue, 20, 0)],
        ),
        Hazard::Storm => b(
            4,
            1800,
            16_000,
            35,
            60,
            &[(S::Warning, 75, 10), (S::Codes, 40, 50), (S::Rescue, 20, 0)],
        ),
        Hazard::Flood => b(
            5,
            2000,
            3000,
            40,
            45,
            &[(S::Dykes, 65, 70), (S::Warning, 50, 5), (S::Rescue, 20, 0)],
        ),
        Hazard::Heat | Hazard::Drought => b(
            30,
            2500,
            220,
            0,
            1,
            &[(S::Warning, 50, 0), (S::Clinics, 30, 0)],
        ),
        Hazard::Fire => b(
            2,
            400,
            500,
            10,
            40,
            &[(S::Rescue, 60, 50), (S::Warning, 40, 0)],
        ),
        Hazard::Volcano => b(
            4,
            1500,
            15_000,
            60,
            60,
            &[(S::Warning, 80, 5), (S::Rescue, 25, 0)],
        ),
    }
}
/// The protection that counts most against a hazard.
pub fn main_safeguard(hazard: Hazard) -> Safeguard {
    if hazard == Hazard::Drought {
        return Safeguard::Stores;
    }
    blow(hazard).saves[0].0
}
impl World {
    /// What one kind of protection does for a country: the danger it helps most against
    /// there, and the percent of deaths (or of the lost harvest, or of infections from
    /// known patients) that it prevents today and with everything built and delivered.
    pub fn guard_effect(&self, holder: &str, what: Safeguard) -> (Option<Hazard>, [i32; 2]) {
        let built = i64::from(self.protection_of(holder, what));
        let of = |full: i64| [(full * built / 1000) as i32, full as i32];
        match what {
            Safeguard::Stores => return (Some(Hazard::Drought), of(70)),
            Safeguard::Clinics => return (None, of(super::fever_run::TRACED)),
            _ => {}
        }
        let mut best = (0, Hazard::Quake, 0);
        for h in Hazard::ALL.iter().filter(|h| **h != Hazard::Drought) {
            let b = blow(*h);
            let Some((_, lives, _)) = b.saves.iter().find(|(s, ..)| *s == what) else {
                continue;
            };
            // Deaths to expect here, seen from far off: risk by people by force.
            let risk: i64 = (self.st().provinces_of(holder))
                .map(|(id, _)| i64::from(exposure_of(id).grade(*h)).pow(2) * self.shock_people(id))
                .sum::<i64>()
                / 1000;
            let weight = risk * b.deadly / 1000 * lives;
            if weight > best.0 {
                best = (weight, *h, *lives);
            }
        }
        ((best.0 > 0).then_some(best.1), of(best.2))
    }
}
/// How exposed ordinary people are at this income a head, in thousandths.
pub(super) fn poverty(income: i64) -> i64 {
    6_000_000 / (6000 + income.max(300))
}
pub(super) fn income_of(place: &str) -> i64 {
    let land = province_profile(place).map_or(place, |p| p.country.0.as_str());
    land_facts(land).map_or(5000, |f| f.income)
}
impl World {
    pub(super) fn shock_people(&self, province: &str) -> i64 {
        if let Some(p) = self.st().province_people(province) {
            return p.count();
        }
        province_profile(province).map_or_else(
            || land_facts(province).map_or(1_000_000, |l| l.people),
            |p| {
                land_facts(&p.country.0).map_or(5_000_000, |l| l.people) * i64::from(p.people)
                    / 1000
            },
        )
    }
    /// Output of a country a year in millions, at the start.
    fn shock_output(&self, content: &Content, holder: &str) -> i64 {
        let id = CountryId(holder.into());
        if self.is_power(holder) {
            bps(content, &id, 10_000)
        } else {
            land_facts(holder).map_or(1000, |l| l.people * l.income / 2_000_000)
        }
    }
    /// Share of a province in the output of whoever holds it, in thousandths.
    pub(super) fn shock_share(&self, province: &str) -> i64 {
        province_profile(province).map_or(1000, |p| p.economy.into())
    }
    /// Each province is looked at once in thirty days, on a day of its own.
    pub(super) fn strikes_daily(&mut self, content: &Content) {
        let day = self.day.units() as usize;
        let month = self.shock_month();
        let warmth = self.warming_permille();
        let due: Vec<String> = (self.st().provinces.provinces.keys())
            .enumerate()
            .filter(|(i, _)| (i * 7 + day).is_multiple_of(30))
            .map(|(_, id)| id.clone())
            .collect();
        for province in due {
            let e = exposure_of(&province);
            let mut dice = self.dice(&province);
            let spell = i64::from(self.wet_spell(e.at));
            for hazard in Hazard::ALL {
                let yearly = e.yearly(*hazard);
                let season = e.season(*hazard, month);
                if yearly == 0 || season == 0 {
                    continue;
                }
                // Weather of the last months, then a warmer world.
                let weather = match hazard {
                    Hazard::Flood => 100 + spell * if spell > 0 { 2 } else { 1 },
                    Hazard::Heat => 100 - spell / 2,
                    Hazard::Fire => 100 - spell * 3 / 2,
                    _ => 100,
                }
                .max(10);
                let warmer = 1000 + warmth * warming_pull(*hazard) / 100;
                let odds = yearly / 12 * season / 100 * weather / 100 * warmer / 1000;
                if !dice.chance(odds) {
                    continue;
                }
                let force = strike_force(*hazard, &mut dice);
                self.disaster_strikes(content, *hazard, &province, force);
            }
        }
    }
    /// The provinces a strike reaches beyond the first, with the force that arrives.
    fn strike_reach(&self, hazard: Hazard, province: &str, force: i64) -> Vec<(String, i64)> {
        // Kilometres, share of the force in percent, number of provinces, coasts only.
        let (far, share, most, coasts) = match hazard {
            Hazard::Quake if force >= 200 => (450, 25, 4, false),
            Hazard::Quake if force >= 40 => (250, 20, 2, false),
            Hazard::Wave => (4000, 45, 12, true),
            Hazard::Storm if force >= 30 => (700, 45, 2, false),
            Hazard::Flood if force >= 60 => (450, 45, 3, false),
            Hazard::Heat if force >= 150 => (900, 70, 6, false),
            _ => return vec![],
        };
        let at = shock_place(province);
        let mut near: Vec<(i64, &String)> = (self.st().provinces.provinces.keys())
            .filter(|id| *id != province)
            .map(|id| (province_distance(at, shock_place(id)), id))
            .filter(|(d, id)| d.isqrt() * 111 / 10 <= far && (!coasts || province_has_coast(id)))
            .collect();
        near.sort_unstable();
        near.truncate(most);
        near.into_iter()
            .map(|(d, id)| {
                let km = d.isqrt() * 111 / 10;
                (
                    id.clone(),
                    force * share / 100 * (far * 5 / 4 - km) / (far * 5 / 4),
                )
            })
            .filter(|(_, f)| *f >= 3)
            .collect()
    }
    /// A disaster of a given force, in ten-thousandths of the province hit hard.
    pub(super) fn disaster_strikes(
        &mut self,
        content: &Content,
        hazard: Hazard,
        province: &str,
        force: i64,
    ) {
        let mut places = vec![(province.to_string(), force)];
        places.extend(self.strike_reach(hazard, province, force));
        let mut by_land: BTreeMap<String, Vec<(String, i64)>> = BTreeMap::new();
        for (id, f) in places {
            if let Some(holder) = self.st().province_holder(&id).map(str::to_owned) {
                by_land.entry(holder).or_default().push((id, f));
            }
        }
        for (holder, mut places) in by_land {
            places.sort_by_key(|p| std::cmp::Reverse(p.1));
            self.land_struck(content, hazard, &holder, &places);
        }
        // The sea floor moves with a very strong earthquake off a coast.
        if hazard == Hazard::Quake && force >= 60 && province_has_coast(province) {
            let mut dice = self.dice(&format!("wave:{province}"));
            if dice.next(100) < 35 {
                let wave = strike_force(Hazard::Wave, &mut dice).max(force / 6);
                self.disaster_strikes(content, Hazard::Wave, province, wave);
            }
        }
    }
    fn land_struck(
        &mut self,
        content: &Content,
        hazard: Hazard,
        holder: &str,
        places: &[(String, i64)],
    ) {
        let b = blow(hazard);
        let guard: Vec<(i64, i64, i64)> = (b.saves.iter())
            .map(|(s, lives, goods)| (self.protection_of(holder, *s).into(), *lives, *goods))
            .collect();
        let left = |pick: fn(&(i64, i64, i64)) -> i64| {
            guard
                .iter()
                .fold(1000, |v, g| v * (100_000 - g.0 * pick(g)) / 100_000)
        };
        let (deadly, damage) = (left(|g| g.1), left(|g| g.2));
        let mut dice = self.dice(&format!("toll:{}:{}", hazard.label(), places[0].0));
        let output = self.shock_output(content, holder);
        let (mut dead, mut homeless, mut loss) = (0, 0, 0);
        for (province, force) in places {
            let people = self.shock_people(province);
            let poor = poverty(income_of(province));
            let hit = people * force / FINE;
            let killed = hit * b.deadly / 1000 * poor / 1000 * deadly / 1_000_000;
            // Deaths scatter widely, and no single day takes more than a fortieth of a
            // province.
            let killed = dice.about(killed, 40, 170).min(people / 40);
            let lost = hit * b.homes / 100 * damage / 1000 * (400 + poor * 6 / 10) / 1000;
            let wreck = force * b.wreck / 100 * damage / 1000 * (600 + poor * 4 / 10) / 1000;
            self.harm_people(province, killed, lost);
            self.harm_output(province, (wreck / 10) as i32);
            self.harm_roads(province, (wreck / 90) as i32);
            self.harm_cities(province, (wreck / 45) as i32);
            dead += killed;
            homeless += lost;
            // Buildings and equipment are worth about three years of output.
            loss += output * self.shock_share(province) / 1000 * wreck / FINE * 3;
        }
        let share = loss * 10_000 / output.max(1);
        let size = [(10, 2), (120, 10), (2000, 60), (20_000, 300)]
            .iter()
            .filter(|(d, l)| dead >= *d || share >= *l)
            .count() as u8
            + 1;
        let id = self.st_mut().allocate();
        let ready = self.protection_of(holder, main_safeguard(hazard));
        let day = self.day;
        self.st_mut().shocks.disasters.push(Disaster {
            id,
            hazard,
            day,
            holder: holder.into(),
            province: places[0].0.clone(),
            places: places.len().min(200) as u8,
            size,
            dead,
            homeless,
            loss,
            ready,
            over: Some(day),
            answer: None,
            appeal: None,
            helpers: vec![],
            hidden: false,
        });
        if size >= 3 {
            self.disaster_felt(content, id);
        }
        if size >= 4 && hazard != Hazard::Heat {
            self.fever_after(content, &places[0].0);
        }
    }
    /// Where it happened: "Kansai" at home, "Kansai (Japan)" abroad.
    pub fn disaster_place(&self, content: &Content, d: &Disaster) -> String {
        let place = self.province_name(content, &d.province);
        if province_profile(&d.province).is_some() && d.holder != self.player.0 {
            format!("{place} ({})", target_name(content, &d.holder))
        } else {
            place
        }
    }

    // ---- Droughts -----------------------------------------------------------------

    /// Thousandths of the harvest missing in one place this month, before stores help.
    pub(super) fn dryness(&self, e: &Exposure) -> i32 {
        if e.rain < 30 {
            // Desert farms live on rivers and wells.
            return 0;
        }
        let spell = i64::from(self.wet_spell(e.at));
        let warmer = self.warming_permille();
        // Percent of the year's rain that is missing.
        let missing = -spell * i64::from(e.swing.min(38)) / 40 + warmer / 200;
        ((missing - 30) * 12).clamp(0, 450) as i32
    }
    pub(super) fn droughts_monthly(&mut self, content: &Content) {
        let mut lands: BTreeMap<String, (i64, i64, String, i32, u8)> = BTreeMap::new();
        let ids: Vec<(String, String)> = (self.st().provinces.provinces.iter())
            .map(|(id, p)| (id.clone(), p.holder.clone()))
            .collect();
        for (id, holder) in ids {
            let dry = self.dryness(&exposure_of(&id));
            if dry > 0 || self.st().shocks.wounds.contains_key(&id) {
                self.st_mut().shocks.wound_mut(&id).dry = dry;
            }
            // Farms follow the people, and more so where grain is grown.
            let grain = province_profile(&id).is_some_and(|p| p.special(Good::Grain));
            let weight = province_profile(&id).map_or(1000, |p| i64::from(p.people))
                * if grain { 3 } else { 1 };
            let row = lands.entry(holder).or_insert((0, 0, id.clone(), 0, 0));
            row.0 += weight * i64::from(dry);
            row.1 += weight;
            if dry > row.3 {
                (row.2, row.3) = (id, dry);
            }
            row.4 = row.4.saturating_add(u8::from(dry >= 60));
        }
        for (holder, (sum, all, worst, _, places)) in lands {
            let loss = (sum / all.max(1)) as i32;
            self.land_dries(content, &holder, loss, &worst, places);
        }
    }
    pub(super) fn land_dries(
        &mut self,
        content: &Content,
        holder: &str,
        loss: i32,
        worst: &str,
        places: u8,
    ) {
        let day = self.day;
        let running = (self.st().shocks.disasters.iter())
            .position(|d| d.hazard == Hazard::Drought && d.holder == holder && d.over.is_none());
        let stores = self.protection_of(holder, Safeguard::Stores);
        let covered = loss * stores * 7 / 10_000;
        let mut felt = loss - covered;
        if self.is_power(holder) {
            // Grain from abroad: every helper brings a twelfth of what is missing.
            let helpers = running.map_or(0, |at| self.st().shocks.disasters[at].helpers.len());
            felt -= felt * (helpers as i32).min(6) / 12;
        }
        self.harm_harvest(holder, felt, covered);
        let hungry = self.hunger_deaths(holder, felt);
        match running {
            Some(at) => {
                let ends = loss < 30;
                let d = &mut self.st_mut().shocks.disasters[at];
                d.dead += hungry;
                d.loss = d.loss.max(felt.into());
                d.places = d.places.max(places);
                let size = drought_size(d.loss, d.dead);
                let worse = size > d.size;
                d.size = d.size.max(size);
                if ends {
                    d.over = Some(day);
                }
                let id = d.id;
                if ends {
                    self.drought_ends(content, id);
                } else if worse && size >= 3 {
                    self.disaster_felt(content, id);
                }
            }
            None if loss >= 60 => {
                let id = self.st_mut().allocate();
                self.st_mut().shocks.disasters.push(Disaster {
                    id,
                    hazard: Hazard::Drought,
                    day,
                    holder: holder.into(),
                    province: worst.into(),
                    places,
                    size: drought_size(felt.into(), hungry),
                    dead: hungry,
                    homeless: 0,
                    loss: felt.into(),
                    ready: stores,
                    over: None,
                    answer: None,
                    appeal: None,
                    helpers: vec![],
                    hidden: false,
                });
                if drought_size(felt.into(), hungry) >= 3 {
                    self.disaster_felt(content, id);
                }
            }
            None => {}
        }
    }
    /// Deaths of hunger in a month that a drought answers for. Shops may be full while
    /// farmers who lost their crop cannot buy: that part depends on poverty and on whether
    /// the state reaches them. Where food runs short in the whole country, the population
    /// system counts the dead, and the drought gets its part of them.
    fn hunger_deaths(&mut self, holder: &str, felt: i32) -> i64 {
        let id = CountryId(holder.into());
        let mut dead = 0;
        let weak = if self.is_power(holder) {
            let died = (self.st().population.countries.get(holder)).map_or(0, |b| b.hungry);
            let short =
                (self.countries.get(&id)).map_or(0, |c| i64::from(100 - c.report.food_coverage));
            dead = died * i64::from(felt / 10).min(short) / short.max(1);
            80 - self.protection_grip(&id)
        } else {
            match self.st().minors.get(holder) {
                Some(m) => 55 - m.stability,
                None => return 0,
            }
        };
        let poor = (poverty(income_of(holder)) - 450).max(0);
        if felt < 80 || poor == 0 {
            return dead;
        }
        let helped = (self.st().shocks.disasters.iter())
            .filter(|d| d.over.is_none() && d.holder == holder)
            .map(|d| d.helpers.len() as i64)
            .sum::<i64>();
        // Villages die where it is dry.
        let places: Vec<(String, i64)> = (self.st().provinces_of(holder))
            .map(|(place, _)| {
                let dry = i64::from(self.st().shocks.wound(place).dry);
                (
                    place.to_string(),
                    self.shock_people(place) / 100 * (dry + 1),
                )
            })
            .collect();
        let people: i64 = places.iter().map(|(p, _)| self.shock_people(p)).sum();
        let own = people / 100_000 * i64::from(felt - 70) * i64::from(weak.clamp(0, 45)) * poor
            / 10_000
            / 14
            / (1 + helped);
        let own = own.min(people / 400);
        let all: i64 = places.iter().map(|(_, w)| w).sum::<i64>().max(1);
        for (place, weight) in places {
            let part = i128::from(own) * i128::from(weight) / i128::from(all);
            self.harm_people(&place, part as i64, 0);
        }
        dead + own
    }
    /// Thousandths of the world's harvest that droughts have taken this month.
    pub fn world_harvest_lost(&self) -> i32 {
        let state = self.st();
        let (mut lost, mut all) = (0, 0);
        for id in state.provinces.provinces.keys() {
            let people = self.shock_people(id) / 1000;
            lost += people * i64::from(state.shocks.wound(id).dry);
            all += people;
        }
        (lost / all.max(1)) as i32
    }
    /// Small and old records make room; droughts still running always stay.
    pub(super) fn forget_disasters(&mut self) {
        let today = self.day.units();
        let player = self.player.0.clone();
        // A card on the desk needs the record it is about.
        let asked = self.disasters_asked();
        let list = &mut self.st_mut().shocks.disasters;
        list.retain(|d| {
            let age = today - d.over.unwrap_or(d.day).units();
            let worth = match d.size {
                1 => 60,
                2 => 180,
                3 => 540,
                _ => REMEMBERED,
            } * if d.holder == player { 2 } else { 1 };
            d.over.is_none() || age < worth || asked.contains(&d.id)
        });
        while list.len() > RECORDS {
            let least = (list.iter().enumerate())
                .filter(|(_, d)| d.over.is_some() && !asked.contains(&d.id))
                .min_by_key(|(_, d)| (d.size + u8::from(d.holder == player), d.day.units()))
                .map(|(i, _)| i);
            match least {
                Some(i) => list.remove(i),
                None => break,
            };
        }
    }
}
fn drought_size(loss: i64, dead: i64) -> u8 {
    let by_harvest = [90, 160, 260, 360].iter().filter(|v| loss >= **v).count();
    let by_deaths = [1000, 5000, 50_000, 300_000]
        .iter()
        .filter(|v| dead >= **v)
        .count();
    by_harvest.max(by_deaths) as u8 + 1
}
/// Small events are common and large ones rare: twice the force is half as frequent.
fn strike_force(hazard: Hazard, dice: &mut Dice) -> i64 {
    let b = blow(hazard);
    let u = dice.next(1_000_000) as i64 + 1;
    let force = b.least * 1_000_000 / u;
    if force > b.most {
        dice.about(b.most, 55, 100)
    } else {
        force
    }
}
/// Percent more events for each degree of warming.
fn warming_pull(hazard: Hazard) -> i64 {
    match hazard {
        Hazard::Heat => 120,
        Hazard::Fire => 60,
        Hazard::Drought => 40,
        Hazard::Flood => 25,
        Hazard::Storm => 12,
        Hazard::Quake | Hazard::Wave | Hazard::Volcano => 0,
    }
}
