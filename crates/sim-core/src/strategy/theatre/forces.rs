//! Formations, commanders, doctrine and stores.
use super::*;

/// Influence, days and steps of a doctrine course.
pub const DOCTRINE_COST: [(i32, u32); 4] = [(20, 90), (35, 150), (50, 210), (70, 270)];
/// Influence lost when a government starts over on another path.
pub const DOCTRINE_SWITCH: i32 = 30;
pub const REFIT_DAYS: u32 = 120;
pub const EXERCISE_DAYS: u32 = 180;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Commander {
    pub name: String,
    pub style: CommanderTrait,
    pub experience: i32,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Formation {
    pub id: u32,
    pub kind: FormationKind,
    pub name: String,
    pub commander: Commander,
    /// Relative share of its branch's national strength.
    pub weight: i32,
    pub organisation: i32,
    /// Front or campaign it is committed to.
    pub post: Option<u64>,
    /// Posted by order rather than by the general staff.
    #[serde(default)]
    pub pinned: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refit_until: Option<CampaignDay>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Course {
    pub path: Doctrine,
    pub started: CampaignDay,
    pub ready: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct HighCommand {
    pub formations: Vec<Formation>,
    /// Stores as a percentage of what the forces want in reserve.
    pub equipment: i32,
    pub fuel: i32,
    pub production: Production,
    pub doctrine: Option<Doctrine>,
    pub steps: i32,
    pub course: Option<Course>,
    /// How tired the public is of wars its own government chose.
    pub weariness: i32,
    pub exercised: Option<CampaignDay>,
    /// Officers appointed so far; the next name follows from it.
    pub officers: u32,
}

impl FormationKind {
    pub fn branch(self) -> Branch {
        match self {
            Self::Infantry | Self::Armoured | Self::Expeditionary | Self::Special => Branch::Army,
            Self::Carrier | Self::Escort | Self::Submarine => Branch::Navy,
            Self::Fighter | Self::Strike => Branch::Air,
        }
    }
    /// What the type is for, in one line.
    pub fn about(self) -> &'static str {
        match self {
            Self::Infantry => "Best at holding ground and garrison work.",
            Self::Armoured => {
                "Attacks strongly in open country, slow in mountains and jungle. Uses much fuel."
            }
            Self::Expeditionary => "Made for landings and campaigns abroad.",
            Self::Special => "Small and mobile, and effective in rough country.",
            Self::Carrier => "Commands the sea and supports landings.",
            Self::Escort => "Balanced: protects sea lanes and shipping.",
            Self::Submarine => "Hunts shipping. Tightens a blockade, weak in open battle.",
            Self::Fighter => "Wins control of the air, but does less for the troops below.",
            Self::Strike => "Hits ground targets, but needs control of the air.",
        }
    }
    pub fn siblings(self) -> &'static [Self] {
        match self.branch() {
            Branch::Army => &[
                Self::Infantry,
                Self::Armoured,
                Self::Expeditionary,
                Self::Special,
            ],
            Branch::Navy => &[Self::Carrier, Self::Escort, Self::Submarine],
            Branch::Air => &[Self::Fighter, Self::Strike],
        }
    }
    /// Percent of normal strength in a given place.
    pub(crate) fn suit(self, front: FrontKind, terrain: Terrain, pressing: bool) -> i32 {
        let rough = matches!(terrain, Terrain::Mountains | Terrain::Jungle);
        let open = matches!(terrain, Terrain::Plains | Terrain::Steppe | Terrain::Desert);
        match self {
            Self::Infantry => {
                if pressing {
                    97
                } else {
                    110
                }
            }
            Self::Armoured => match (rough, open) {
                (true, _) => 80,
                (_, true) => 118,
                _ => 95,
            },
            Self::Expeditionary => match front {
                FrontKind::Land => 94,
                _ => 122,
            },
            Self::Special => {
                if rough || front == FrontKind::Proxy {
                    125
                } else {
                    92
                }
            }
            Self::Carrier => {
                if front == FrontKind::Landing {
                    115
                } else {
                    105
                }
            }
            Self::Escort => 100,
            Self::Submarine => 75,
            Self::Fighter => 80,
            Self::Strike => 118,
        }
    }
    /// Weight in the contest for sea or sky.
    /// Troops its ships can land with their equipment, against the size of the fleet.
    /// Carrier groups come with landing ships; an ordinary navy has a few.
    pub(crate) fn lift(self) -> i64 {
        match self {
            Self::Carrier => 14,
            Self::Escort => 3,
            _ => 0,
        }
    }
    pub(crate) fn superiority(self) -> i64 {
        match self {
            Self::Carrier => 130,
            Self::Escort => 105,
            Self::Submarine => 80,
            Self::Fighter => 130,
            Self::Strike => 75,
            _ => 0,
        }
    }
}
impl CommanderTrait {
    pub fn about(self) -> &'static str {
        match self {
            Self::Bold => "+12% when attacking, 15% heavier losses.",
            Self::Careful => "+10% when holding, 20% lighter losses.",
            Self::Planner => "Plans attacks twice as fast.",
            Self::Quartermaster => "+12 supply where this commander serves.",
            Self::Inspiring => "Formation recovers organisation twice as fast.",
            Self::Specialist => "+15% in mountains and jungle.",
        }
    }
}
impl Production {
    /// Points of equipment and fuel put in store each week.
    pub(crate) fn weekly(self) -> i32 {
        match self {
            Self::Civilian => 1,
            Self::Standard => 2,
            Self::Priority => 4,
            Self::Total => 7,
        }
    }
    /// Yearly cost in basis points of GDP, and lasting public mood.
    pub(crate) fn burden(self) -> (i32, i32) {
        match self {
            Self::Civilian => (-6, 0),
            Self::Standard => (0, 0),
            Self::Priority => (35, -1),
            Self::Total => (110, -5),
        }
    }
}
impl Doctrine {
    pub fn about(self) -> &'static str {
        match self {
            Self::Firepower => {
                "Prepares attacks with heavy artillery: stronger attacks that use more equipment."
            }
            Self::Manoeuvre => {
                "Attacks quickly to surprise the enemy: quicker plans, bigger gains, more fuel."
            }
            Self::Depth => {
                "Gives up ground to wear the enemy down: strong defence, light losses, weak attacks."
            }
        }
    }
    pub fn steps(self) -> [&'static str; 4] {
        match self {
            Self::Firepower => [
                "Fire Plans",
                "Counter-battery",
                "Integrated Fires",
                "The Rolling Barrage",
            ],
            Self::Manoeuvre => [
                "Mobile Reserves",
                "Mission Command",
                "Deep Operations",
                "Tempo",
            ],
            Self::Depth => [
                "Prepared Lines",
                "Territorial Reserve",
                "Elastic Defence",
                "The Whole Nation",
            ],
        }
    }
    /// Percent of strength per step: pressing, holding, losses, stores used, planning.
    pub(crate) fn effect(self) -> [i32; 5] {
        match self {
            Self::Firepower => [4, 1, 0, 8, 0],
            Self::Manoeuvre => [3, 0, 0, 5, 10],
            Self::Depth => [-2, 5, -5, -3, 0],
        }
    }
    pub fn step_text(self) -> &'static str {
        match self {
            Self::Firepower => "+4% attack, +1% defence, 8% more stores used",
            Self::Manoeuvre => "+3% attack, planning 10% faster, 5% more stores used",
            Self::Depth => "+5% defence, −2% attack, 5% lighter losses, 3% fewer stores used",
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::strategy) struct Officers {
    pub given: [&'static str; 8],
    pub family: [&'static str; 12],
    pub family_first: bool,
}
/// Invented combinations of ordinary names. They stand for nobody.
pub(in crate::strategy) fn has_officers(code: &str) -> bool {
    officers(code).family != officers("").family
}
fn officers(code: &str) -> Officers {
    if let Some(kit) = power_kit(code) {
        return kit.forces.officers;
    }
    let (given, family, family_first) = match code {
        "GBR" => (
            [
                "Alastair", "Fiona", "Rupert", "Gareth", "Imogen", "Callum", "Hugh", "Nerys",
            ],
            [
                "Thornbury",
                "Penhallow",
                "Ashdown-Reed",
                "Macrae",
                "Wetherby",
                "Trevelyn",
                "Oakes",
                "Halloran",
                "Pryce",
                "Dunmore",
                "Lockhart",
                "Selby",
            ],
            false,
        ),
        "USA" => (
            [
                "Walter", "Denise", "Curtis", "Elena", "Raymond", "Marcus", "Joyce", "Travis",
            ],
            [
                "Holloway",
                "Brandt",
                "Castellane",
                "Whitlock",
                "Odom",
                "Verhoeven",
                "Pruitt",
                "Lindqvist",
                "Tolliver",
                "Marchetti",
                "Kessler",
                "Yarrow",
            ],
            false,
        ),
        "FRA" => (
            [
                "Etienne", "Solange", "Bastien", "Lucien", "Odile", "Gauthier", "Mathilde",
                "Armand",
            ],
            [
                "Delacourt",
                "Vauquelin",
                "Marchandeau",
                "Rochebrune",
                "Tessier",
                "Lavigne",
                "Castelnau",
                "Perrault",
                "Gontard",
                "Beaumanoir",
                "Sorel",
                "Fauchard",
            ],
            false,
        ),
        "DEU" => (
            [
                "Konrad", "Annelie", "Jochen", "Matthias", "Ulrike", "Holger", "Dietmar", "Sabine",
            ],
            [
                "Reuter",
                "Hallbach",
                "Steinmetz",
                "Kruse",
                "Lindenau",
                "Vogt",
                "Brockhaus",
                "Ehlers",
                "Marbach",
                "Thiele",
                "Wendland",
                "Osterkamp",
            ],
            false,
        ),
        "RUS" => (
            [
                "Arkady", "Viktor", "Galina", "Leonid", "Pavel", "Yegor", "Tamara", "Stepan",
            ],
            [
                "Voronin",
                "Belyakov",
                "Zimin",
                "Okhotin",
                "Ryabov",
                "Lazarenko",
                "Tikhonov",
                "Gromyshev",
                "Sorokin",
                "Drozdov",
                "Kalugin",
                "Morozenko",
            ],
            false,
        ),
        "CHN" => (
            [
                "Guoliang", "Weimin", "Jianhua", "Lihong", "Zhiyuan", "Haifeng", "Shulan",
                "Yongkang",
            ],
            [
                "Qiao", "Shen", "Luo", "Fang", "Dong", "Meng", "Tang", "Xue", "Cheng", "Gu", "Pan",
                "Yan",
            ],
            true,
        ),
        "IND" => (
            [
                "Arvind", "Meera", "Harish", "Vikrant", "Lakshmi", "Sanjay", "Rohit", "Devika",
            ],
            [
                "Rathore",
                "Menon",
                "Kulkarni",
                "Sandhu",
                "Chatterji",
                "Iyer",
                "Bhandari",
                "Deshmukh",
                "Nair",
                "Chauhan",
                "Mistry",
                "Gokhale",
            ],
            false,
        ),
        "JPN" => (
            [
                "Kenji", "Haruko", "Takumi", "Shinobu", "Noboru", "Masaru", "Emi", "Isamu",
            ],
            [
                "Kurosaki",
                "Hayashida",
                "Morinaga",
                "Shiraishi",
                "Okabe",
                "Tsukino",
                "Arakawa",
                "Minamoto",
                "Ogata",
                "Fujisawa",
                "Narita",
                "Kitagawa",
            ],
            true,
        ),
        "BRA" => (
            [
                "Renato", "Beatriz", "Otavio", "Helena", "Caio", "Murilo", "Lucia", "Anselmo",
            ],
            [
                "Tavares",
                "Figueira",
                "Monteiro",
                "Brandao",
                "Sampaio",
                "Valadares",
                "Nogueira",
                "Peixoto",
                "Rezende",
                "Quintela",
                "Aguiar",
                "Lacerda",
            ],
            false,
        ),
        "ZAF" => (
            [
                "Themba", "Pieter", "Nomsa", "Sipho", "Anneke", "Lwazi", "Johan", "Zanele",
            ],
            [
                "Mokoena",
                "Vermaak",
                "Dlamini",
                "Nkosi",
                "Pretorius",
                "Khumalo",
                "Steyn",
                "Mabaso",
                "Radebe",
                "Coetsee",
                "Zwane",
                "Hendricks",
            ],
            false,
        ),
        "SAU" => (
            [
                "Faisal", "Nasser", "Turki", "Khalid", "Majed", "Saad", "Yousef", "Badr",
            ],
            [
                "Al-Rumaih",
                "Al-Harthy",
                "Al-Qasim",
                "Al-Dossary",
                "Al-Zahir",
                "Al-Mutlaq",
                "Al-Shammar",
                "Al-Ghanem",
                "Al-Bassam",
                "Al-Najdi",
                "Al-Fahad",
                "Al-Subaie",
            ],
            false,
        ),
        "IRN" => (
            [
                "Dariush", "Behrouz", "Kaveh", "Mehran", "Siavash", "Farhad", "Rostam", "Arash",
            ],
            [
                "Tehranchi",
                "Golshan",
                "Farrokhi",
                "Zandpour",
                "Kermani",
                "Rostami",
                "Sohrabi",
                "Daneshvar",
                "Moradi",
                "Yazdani",
                "Shirazi",
                "Parsa",
            ],
            false,
        ),
        "CUB" => (
            [
                "Osvaldo", "Yadira", "Ramiro", "Leonel", "Mirta", "Evelio", "Nestor", "Caridad",
            ],
            [
                "Batista-Leal",
                "Quintana",
                "Valdivia",
                "Montero",
                "Arencibia",
                "Portal",
                "Cabrales",
                "Fonseca",
                "Ledesma",
                "Zayas",
                "Pedroso",
                "Varona",
            ],
            false,
        ),
        "PRK" => (
            [
                "Chol-su",
                "Yong-ho",
                "Myong-guk",
                "Sun-hui",
                "Kwang-il",
                "Tae-song",
                "Jong-min",
                "Hye-ran",
            ],
            [
                "Paek", "Ryang", "Ko", "Sim", "Rim", "Om", "Chae", "Hyon", "Tak", "Pyon", "So",
                "Ma",
            ],
            true,
        ),
        _ => (
            [
                "Aung", "Khin", "Htun", "Soe", "Win", "Thida", "Zaw", "Myint",
            ],
            [
                "Naing Oo",
                "Thant Lin",
                "Kyaw Hla",
                "Maung Shein",
                "Sandar Moe",
                "Ye Htut",
                "Nyunt Wai",
                "Lwin Aye",
                "Phone Tun",
                "Hlaing Bo",
                "Min Thu",
                "Zeya Kyi",
            ],
            false,
        ),
    };
    Officers {
        given,
        family,
        family_first,
    }
}
impl Commander {
    /// The `number`th officer a country appoints. Later appointments start greener.
    pub(crate) fn appoint(country: &CountryId, number: u32, experience: i32) -> Self {
        let pool = officers(&country.0);
        let draw = crate::stable_hash(format!("officer:{}:{number}", country.0).as_bytes());
        // Strides are coprime with the pool sizes, so names run out before they repeat.
        let family = pool.family[(number as usize * 5 + (country.0.len())) % 12];
        let given = pool.given[((draw >> 9) % 8) as usize];
        Self {
            name: if pool.family_first {
                format!("{family} {given}")
            } else {
                format!("{given} {family}")
            },
            style: CommanderTrait::ALL[((draw >> 23) % CommanderTrait::ALL.len() as u64) as usize],
            experience: (experience + ((draw >> 41) % 15) as i32).clamp(0, 100),
        }
    }
}
impl HighCommand {
    /// Opening order of battle for 1 January 2000: authored, not historical.
    pub(super) fn opening(p: &NationProfile) -> Self {
        use FormationKind as K;
        let code = p.country.0.as_str();
        let kit = power_kit(code).map(|k| &k.forces);
        let army: &[(K, i32)] = match code {
            "USA" => &[
                (K::Armoured, 35),
                (K::Expeditionary, 30),
                (K::Infantry, 25),
                (K::Special, 10),
            ],
            "RUS" => &[
                (K::Armoured, 35),
                (K::Infantry, 35),
                (K::Infantry, 22),
                (K::Special, 8),
            ],
            "CHN" => &[
                (K::Infantry, 36),
                (K::Infantry, 30),
                (K::Armoured, 24),
                (K::Expeditionary, 10),
            ],
            "IND" => &[(K::Infantry, 40), (K::Armoured, 32), (K::Special, 28)],
            "PRK" => &[(K::Infantry, 55), (K::Armoured, 25), (K::Special, 20)],
            "GBR" => &[(K::Expeditionary, 55), (K::Armoured, 45)],
            "FRA" => &[(K::Expeditionary, 50), (K::Armoured, 50)],
            "DEU" => &[(K::Armoured, 60), (K::Infantry, 40)],
            "IRN" => &[(K::Infantry, 65), (K::Special, 35)],
            "SAU" => &[(K::Armoured, 100)],
            "CUB" | "JPN" | "BRA" | "ZAF" | "MMR" => &[(K::Infantry, 100)],
            _ => kit.map_or(&[(K::Infantry, 100)], |k| k.army),
        };
        let navy: &[(K, i32)] = match code {
            "USA" => &[(K::Carrier, 60), (K::Submarine, 40)],
            "GBR" | "FRA" => &[(K::Carrier, 100)],
            "RUS" => &[(K::Submarine, 60), (K::Escort, 40)],
            "CHN" | "IND" | "JPN" => &[(K::Escort, 100)],
            "PRK" | "IRN" | "DEU" => &[(K::Submarine, 100)],
            _ => kit.map_or(&[(K::Escort, 100)], |k| k.navy),
        };
        let air: &[(K, i32)] = match code {
            "USA" | "RUS" | "CHN" => &[(K::Fighter, 50), (K::Strike, 50)],
            "GBR" | "FRA" | "SAU" | "IND" => &[(K::Strike, 100)],
            _ => kit.map_or(&[(K::Fighter, 100)], |k| k.air),
        };
        let mut formations = vec![];
        let mut counts = BTreeMap::new();
        let training = (30 + p.prestige / 3).min(60);
        for (kind, weight) in army.iter().chain(navy).chain(air) {
            let id = formations.len() as u32 + 1;
            let n = counts.entry(kind.branch()).or_insert(0);
            *n += 1;
            formations.push(Formation {
                id,
                kind: *kind,
                name: formation_name(kind.branch(), *n),
                commander: Commander::appoint(&p.country, id, training - 20),
                weight: *weight,
                organisation: 70,
                post: None,
                pinned: false,
                refit_until: None,
            });
        }
        let (doctrine, steps) = match code {
            "USA" => (Some(Doctrine::Manoeuvre), 2),
            "GBR" | "DEU" => (Some(Doctrine::Manoeuvre), 1),
            "RUS" => (Some(Doctrine::Firepower), 2),
            "FRA" | "SAU" => (Some(Doctrine::Firepower), 1),
            "PRK" => (Some(Doctrine::Depth), 2),
            "CHN" | "IRN" | "CUB" => (Some(Doctrine::Depth), 1),
            _ => kit.map_or((None, 0), |k| (k.doctrine, k.steps)),
        };
        Self {
            officers: formations.len() as u32,
            formations,
            equipment: 80,
            fuel: 80,
            production: Production::Standard,
            doctrine,
            steps,
            course: None,
            weariness: 0,
            exercised: None,
        }
    }
    pub fn formation(&self, id: u32) -> Option<&Formation> {
        self.formations.iter().find(|f| f.id == id)
    }
    /// Doctrine bonus of one kind; see [`Doctrine::effect`].
    pub(crate) fn taught(&self, index: usize) -> i32 {
        self.doctrine.map_or(0, |d| d.effect()[index] * self.steps)
    }
}
fn formation_name(branch: Branch, n: i32) -> String {
    let ordinal = ["1st", "2nd", "3rd", "4th", "5th"][(n - 1).clamp(0, 4) as usize];
    match branch {
        Branch::Army => format!("{ordinal} Army Group"),
        Branch::Navy => format!("{ordinal} Fleet"),
        Branch::Air => format!("{ordinal} Air Command"),
    }
}

impl World {
    /// Army points tied down in occupied and annexed states.
    pub fn garrison_points(&self, id: &CountryId) -> i32 {
        self.strategy.as_ref().map_or(0, |s| {
            s.theatre
                .held_by(id)
                .map(|(_, h)| h.garrison_points())
                .sum::<i32>()
                + self.ground_garrisons(id)
                + self.rebel_garrisons(id)
        })
    }
    /// Strength of every formation, in the order of [`HighCommand::formations`].
    /// The parts of a branch always add up to its free national strength.
    pub fn formation_strengths(&self, id: &CountryId) -> Vec<i32> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        let (Some(command), Some(nation)) = (state.theatre.commands.get(id), state.nations.get(id))
        else {
            return vec![];
        };
        let mut result = vec![0; command.formations.len()];
        for branch in Branch::ALL {
            let mut total = nation.force(*branch);
            if *branch == Branch::Army {
                total = (total - self.garrison_points(id)).max(0);
            }
            let members = || {
                command
                    .formations
                    .iter()
                    .enumerate()
                    .filter(|(_, f)| f.kind.branch() == *branch)
            };
            let weight: i32 = members().map(|(_, f)| f.weight).sum::<i32>().max(1);
            let (mut seen, mut given) = (0, 0);
            for (index, f) in members() {
                seen += f.weight;
                let share = total * seen / weight;
                result[index] = share - given;
                given = share;
            }
        }
        result
    }
    /// Courses end, refits finish and idle formations recover.
    pub(super) fn study_and_refit(&mut self, content: &Content, ids: &[CountryId]) {
        let day = self.day;
        let weekly = day.units().is_multiple_of(7);
        for id in ids {
            let ready = self.nation(id).readiness;
            let command = self.command_mut(id);
            if weekly {
                // A mobilised country drills harder than a sleepy one.
                let ceiling = (55 + ready * 45 / 100).min(100);
                for f in &mut command.formations {
                    let gain = match (f.post.is_some(), f.commander.style) {
                        (true, CommanderTrait::Inspiring) => 4,
                        (true, _) => 2,
                        (false, CommanderTrait::Inspiring) => 8,
                        (false, _) => 4,
                    };
                    if f.organisation < ceiling {
                        f.organisation = (f.organisation + gain).min(ceiling);
                    }
                }
            }
            for f in &mut command.formations {
                if f.refit_until.is_some_and(|d| d <= day) {
                    f.refit_until = None;
                }
            }
            if let Some(done) = command.course.take_if(|c| c.ready <= day) {
                if command.doctrine != Some(done.path) {
                    command.doctrine = Some(done.path);
                    command.steps = 0;
                }
                command.steps = (command.steps + 1).min(4);
                let step = done.path.steps()[command.steps as usize - 1];
                self.event(
                    id,
                    id == &self.player.clone(),
                    format!("Doctrine adopted: {step} ({}).", done.path.step_text()),
                );
            }
        }
        let _ = content;
    }
    /// Weekly deliveries of equipment and fuel, less what a blockade stops.
    pub(super) fn refill_stores(&mut self, ids: &[CountryId]) {
        for id in ids {
            let blockaded = self.blockaded(id).is_some();
            let (arms, fuel) = (self.arms_supply(id), self.fuel_supply(id));
            let round = |v: i32, roll: i32| v / 100 + i32::from(v % 100 > roll);
            let (a, b) = (
                self.roll(&format!("stores:arms:{}", id.0), 100),
                self.roll(&format!("stores:fuel:{}", id.0), 100),
            );
            let command = self.command_mut(id);
            let keep = if blockaded { 60 } else { 100 };
            let weekly = command.production.weekly();
            command.equipment = (command.equipment + round(weekly * arms * keep / 100, a)).min(100);
            command.fuel = (command.fuel + round(weekly * fuel * keep / 100, b)).min(100);
        }
    }
}
