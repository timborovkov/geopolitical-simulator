//! Agitators: named, invented people who give anger a voice. They rise from radical
//! social groups, lead movements, go to prison or abroad, find foreign friends, take
//! posts and grow old. Every name, calling and cause is authored fiction; nobody here
//! refers to a real person.
use super::society::Cause as C;
use super::views::{lower, total};
use super::*;

political_enum!(
    /// What an agitator did before politics found them.
    AgitatorCalling {
        Journalist => "Journalist", UnionOrganiser => "Union organiser", Preacher => "Preacher",
        RetiredGeneral => "Retired general", Poet => "Poet", StudentLeader => "Student leader",
        Broadcaster => "Radio broadcaster", Billionaire => "Billionaire", Lawyer => "Lawyer",
        FarmLeader => "Farm leader", Doctor => "Doctor", Mayor => "Former mayor",
    }
);
political_enum!(
    /// What makes one agitator different from the next.
    AgitatorTrait {
        Incendiary => "Incendiary", Conciliator => "Conciliator", Ambitious => "Ambitious",
        Incorruptible => "Incorruptible", Showman => "Showman", Strategist => "Strategist",
    }
);
political_enum!(
    /// Everything a government can do about one.
    Approach {
        Meet => "Meet them", CoOpt => "Offer a post", Debate => "Debate in public",
        Protect => "Give protection", Discredit => "Discredit", Arrest => "Arrest",
        Release => "Set free", Exile => "Send into exile", Recall => "Invite home",
        Shelter => "Offer refuge", HandOver => "Hand over", Fund => "Fund in secret",
    }
);

pub const MAX_AGITATORS: usize = 4;
/// Strength a network needs before money can reach an agitator.
pub const FUND_STRENGTH: i32 = 25;
const FUND_DAYS: u32 = 365;
const REFUGE_DAYS: u32 = 45;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    Home,
    Prison {
        until: CampaignDay,
    },
    /// Looking for a country that will take them.
    Transit {
        until: CampaignDay,
    },
    Abroad {
        host: CountryId,
        since: CampaignDay,
    },
    /// Took the government's offer.
    Office {
        until: CampaignDay,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Agitator {
    pub id: u64,
    pub name: String,
    pub calling: AgitatorCalling,
    pub quality: AgitatorTrait,
    pub cause: Cause,
    pub base: SocialGroup,
    pub popularity: i32,
    pub place: Place,
    pub since: CampaignDay,
    /// When age, health or boredom will end the career.
    pub retires: CampaignDay,
    pub movement: Option<u64>,
    /// A foreign government paying the printers.
    pub backer: Option<CountryId>,
    pub backed_until: Option<CampaignDay>,
    /// Whether their own country knows about the backer.
    pub exposed: bool,
    pub protected: bool,
    pub next_approach: CampaignDay,
    /// Name of the agitator they learned from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mentor: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SocietyOrder {
    Approach {
        home: CountryId,
        agitator: u64,
        approach: Approach,
    },
    /// Settle part of what a movement wants without giving up the law.
    Settle {
        movement: u64,
        ask: MovementAsk,
    },
    /// Encourage those who march against the movement.
    Rally {
        movement: u64,
    },
    Demand {
        answer: DemandAnswer,
    },
    /// Help the challenger inside an interest group.
    BackRival {
        group: GroupKind,
    },
}

pub(in crate::strategy) struct Names {
    pub country: &'static str,
    pub given: [&'static str; 10],
    pub family: [&'static str; 10],
}
/// Invented combinations. Any likeness to a real person is accidental.
static NAMES: [Names; 15] = [
    Names {
        country: "GBR",
        given: [
            "Maureen", "Alasdair", "Nerys", "Clive", "Imogen", "Barnaby", "Shirin", "Desmond",
            "Fenella", "Tobias",
        ],
        family: [
            "Thistlewood",
            "Pengelly",
            "Oduya",
            "Carrowmore",
            "Hebblethwaite",
            "Strathearn",
            "Llanwern",
            "Quillfeather",
            "Marchbanks",
            "Tarrant-Low",
        ],
    },
    Names {
        country: "USA",
        given: [
            "Loretta", "Virgil", "Marisol", "Duane", "Odessa", "Chester", "Winona", "Emmett",
            "Paloma", "Leland",
        ],
        family: [
            "Hollenbeck",
            "Castellaw",
            "Birdsong",
            "Vandermolen",
            "Tresvant",
            "Oakhurst",
            "Yellowhorse",
            "Pickering",
            "Montoya-Reyes",
            "Stallworth",
        ],
    },
    Names {
        country: "FRA",
        given: [
            "Solange", "Thibault", "Aïcha", "Ghislain", "Maëlle", "Fulbert", "Odile", "Yannick",
            "Clotilde", "Bastien",
        ],
        family: [
            "Vauquelin",
            "Tréguier",
            "Belkhodja",
            "Montferrand",
            "Larzillac",
            "Quenneville",
            "Desrosiers",
            "Kerbrat",
            "Fontarabie",
            "Malestroit",
        ],
    },
    Names {
        country: "DEU",
        given: [
            "Hannelore",
            "Eckart",
            "Gülay",
            "Detlef",
            "Roswitha",
            "Thilo",
            "Annegret",
            "Wendelin",
            "Mechthild",
            "Holger",
        ],
        family: [
            "Dornbusch",
            "Eisenlohr",
            "Karaburun",
            "Haverkamp",
            "Sperlich",
            "Mauersberg",
            "Tiedemann",
            "Vogelsang",
            "Reichwald",
            "Kaltenborn",
        ],
    },
    Names {
        country: "RUS",
        given: [
            "Timofey", "Nadezhda", "Ruslan", "Evdokia", "Matvey", "Lidia", "Kirill", "Alsu",
            "Yegor", "Vera",
        ],
        family: [
            "Shevtsenko",
            "Dolgikh",
            "Karpinchuk",
            "Sedykh",
            "Brovko",
            "Chernykh",
            "Lisichenko",
            "Poltavets",
            "Russkikh",
            "Zamulko",
        ],
    },
    Names {
        country: "CHN",
        given: [
            "Yulin", "Shaowen", "Meizhen", "Guodong", "Xinyi", "Baocheng", "Lanfang", "Zhiyuan",
            "Ruomei", "Tiesheng",
        ],
        family: [
            "Ouyang",
            "Shangguan",
            "Ji",
            "Miao",
            "Tong",
            "Qiu",
            "Bai",
            "Geng",
            "Xue",
            "Ruan",
        ],
    },
    Names {
        country: "IND",
        given: [
            "Lalitha",
            "Devendra",
            "Zubeida",
            "Harbhajan",
            "Malathi",
            "Prosenjit",
            "Sharada",
            "Iqbal",
            "Kamala",
            "Raghuveer",
        ],
        family: [
            "Bhattathiri",
            "Chaudhuri-Sen",
            "Deshbhratar",
            "Gillani",
            "Hosakere",
            "Jhunjhar",
            "Kondapalli",
            "Marandi",
            "Nambisan",
            "Waghmode",
        ],
    },
    Names {
        country: "JPN",
        given: [
            "Chiyoko",
            "Tatsuhiko",
            "Mizue",
            "Kanji",
            "Fumiko",
            "Shuzo",
            "Ayame",
            "Goro",
            "Sayoko",
            "Renjiro",
        ],
        family: [
            "Asahina",
            "Kurokami",
            "Minazuki",
            "Tobishima",
            "Yukimura",
            "Hatanaka",
            "Ishiguchi",
            "Onizawa",
            "Shirahama",
            "Umezaki",
        ],
    },
    Names {
        country: "BRA",
        given: [
            "Jurema",
            "Clodoaldo",
            "Iracema",
            "Benedito",
            "Zulmira",
            "Raimundo",
            "Dalva",
            "Ubirajara",
            "Marlene",
            "Teodoro",
        ],
        family: [
            "Carvalhais",
            "Piratininga",
            "Bragantino",
            "Sertão",
            "Quintanilha",
            "Vasconcelhos",
            "Itaparica",
            "Brandolim",
            "Curimatá",
            "Montenegrino",
        ],
    },
    Names {
        country: "ZAF",
        given: [
            "Nomvula",
            "Hendrik",
            "Thandeka",
            "Sipho",
            "Annelize",
            "Lungile",
            "Fatima",
            "Kagiso",
            "Marthinus",
            "Zanele",
        ],
        family: [
            "Mahlathini",
            "Rooikrans",
            "Ngcukana",
            "Vermaaken",
            "Petersen-Jacobs",
            "Moloketsi",
            "Dlangamandla",
            "Naidoosamy",
            "Khuzwako",
            "Tshabangwe",
        ],
    },
    Names {
        country: "SAU",
        given: [
            "Abdulmohsen",
            "Nouf",
            "Saad",
            "Maha",
            "Rakan",
            "Dalal",
            "Yazid",
            "Abeer",
            "Mutlaq",
            "Samar",
        ],
        family: [
            "al-Harqan",
            "al-Mishwat",
            "al-Dawsar",
            "al-Bishran",
            "al-Tuwaym",
            "al-Rumayh",
            "al-Sahlan",
            "al-Khuzaym",
            "al-Wabil",
            "al-Nasban",
        ],
    },
    Names {
        country: "IRN",
        given: [
            "Kaveh", "Forough", "Siavash", "Mandana", "Hooman", "Taraneh", "Bijan", "Laleh",
            "Ardeshir", "Soraya",
        ],
        family: [
            "Golpaygan",
            "Sarvestani",
            "Behbahanian",
            "Keshavarzi",
            "Nourbakhshi",
            "Alborzi",
            "Tafreshian",
            "Darvishpour",
            "Lavasani-Rad",
            "Khoshgoftar",
        ],
    },
    Names {
        country: "CUB",
        given: [
            "Maykel", "Idalmis", "Reinaldo", "Yamilé", "Orestes", "Belkis", "Lázaro", "Dulce",
            "Amaury", "Zenaida",
        ],
        family: [
            "Arrechavaleta",
            "Baracoa",
            "Camagüeyano",
            "Dorticelli",
            "Guanajay",
            "Llorente-Mas",
            "Mayarí",
            "Trinitario",
            "Yumurí",
            "Bejucal",
        ],
    },
    Names {
        country: "PRK",
        given: [
            "Il-nam", "Pok-sun", "Hak-su", "Kum-ran", "Won-gil", "Chun-hwa", "Se-bong", "Mi-ryong",
            "Dal-ho", "Yon-sil",
        ],
        family: [
            "Maeng", "Pang", "Tae", "Chi", "Om", "Song", "Yom", "Kuk", "Tan", "Min",
        ],
    },
    Names {
        country: "MMR",
        given: [
            "Pyae-Sone",
            "Htwe-Yin",
            "Saw-Lay",
            "Nan-Hnin",
            "Kyi-Phyu",
            "Zeya-Min",
            "Mya-Sandi",
            "Lin-Htut",
            "Naw-Paw",
            "Chit-Ko",
        ],
        family: [
            "Thaung-Nyein",
            "Kyaing-Tun",
            "Moe-Hein",
            "Yadanar-Lwin",
            "Than-Myat",
            "Wai-Zin",
            "Htoo-Aye",
            "Sandar-Kyi",
            "Tint-Oo",
            "Phone-Maw",
        ],
    },
];
pub(super) fn mix(key: &str) -> u64 {
    let h = crate::stable_hash(key.as_bytes());
    (h ^ (h >> 31)).wrapping_mul(0x9e37_79b9_7f4a_7c15)
}
pub(in crate::strategy) fn has_agitators(code: &str) -> bool {
    NAMES.iter().any(|n| n.country == code) || power_kit(code).is_some()
}
fn names(id: &CountryId) -> &'static Names {
    NAMES
        .iter()
        .chain(power_kits().iter().map(|k| &k.names))
        .find(|n| n.country == id.0)
        .unwrap_or(&NAMES[0])
}
/// Family names on file for a country. Given names stay apart: a leader and an agitator
/// may share one part of a name, never the whole.
pub(super) const FAMILY_NAMES: usize = 18;
pub(super) fn family_name(id: &CountryId, i: usize) -> &'static str {
    let (a, b) = (&opening(id).family, &names(id).family);
    let i = i % FAMILY_NAMES;
    a.get(i).unwrap_or_else(|| &b[i - a.len()])
}
fn invent_name(id: &CountryId, h: u64) -> String {
    // Rivals and agitators draw from every family name on file, as leaders do: with ten
    // names for some twenty people in public life the same ones kept coming back.
    engine::full_name(
        id,
        names(id).given[(h >> 40) as usize % 10],
        family_name(id, (h >> 50) as usize % FAMILY_NAMES),
    )
}
/// Whether two people share a name, or with `kin` any part of one.
pub(super) fn alike(a: &str, b: &str, kin: bool) -> bool {
    a == b || kin && a.split(' ').any(|x| b.split(' ').any(|y| x == y))
}
/// An invented name nobody else in public life carries, and no namesake if possible.
pub(super) fn fresh_name(id: &CountryId, h: u64, taken: impl Fn(&str, bool) -> bool) -> String {
    let mut h = h;
    let mut spare = None;
    for _ in 0..48 {
        let name = invent_name(id, h);
        if !taken(&name, true) {
            return name;
        }
        if spare.is_none() && !taken(&name, false) {
            spare = Some(name);
        }
        h = mix(&format!("again:{h}"));
    }
    spare.unwrap_or_else(|| invent_name(id, h))
}
impl AgitatorCalling {
    /// The social group this kind of person rises from.
    fn base(self) -> SocialGroup {
        use SocialGroup as G;
        match self {
            Self::Journalist | Self::Lawyer | Self::Doctor => G::Professionals,
            Self::UnionOrganiser => G::Workers,
            Self::Preacher => G::Believers,
            Self::RetiredGeneral => G::Veterans,
            Self::Poet => G::Minorities,
            Self::StudentLeader => G::Students,
            Self::Broadcaster => G::Clerks,
            Self::Billionaire => G::Owners,
            Self::FarmLeader => G::Farmers,
            Self::Mayor => G::Pensioners,
        }
    }
    /// Causes this kind of person takes up, most natural first.
    fn causes(self) -> &'static [Cause] {
        match self {
            Self::Journalist => &[C::CleanHands, C::Freedoms, C::Nature, C::Peace],
            Self::UnionOrganiser => &[C::Wages, C::Prices, C::Care],
            Self::Preacher => &[C::Faith, C::Peace, C::Prices, C::CleanHands],
            Self::RetiredGeneral => &[C::Order, C::Nation, C::Peace, C::CleanHands],
            Self::Poet => &[C::Belonging, C::Freedoms, C::Peace],
            Self::StudentLeader => &[C::Schooling, C::Freedoms, C::Nature, C::Peace],
            Self::Broadcaster => &[C::Nation, C::Prices, C::CleanHands, C::Order],
            Self::Billionaire => &[C::Enterprise, C::Nation, C::CleanHands],
            Self::Lawyer => &[C::Freedoms, C::CleanHands, C::Belonging],
            Self::FarmLeader => &[C::Land, C::Nature, C::Nation, C::Prices],
            Self::Doctor => &[C::Care, C::Nature, C::Prices],
            Self::Mayor => &[C::CleanHands, C::Care, C::Order, C::Belonging],
        }
    }
    pub fn text(self) -> &'static str {
        match self {
            Self::Journalist => "Has access to official documents and can expose misconduct.",
            Self::UnionOrganiser => "Can bring workers out on strike at short notice.",
            Self::Preacher => "Speaks to large congregations every week.",
            Self::RetiredGeneral => {
                "Still commands respect among former comrades and serving officers."
            }
            Self::Poet => "Writes poems that are widely quoted in protest.",
            Self::StudentLeader => "Organises protests and meetings at the universities.",
            Self::Broadcaster => "Reaches a large audience with a daily morning programme.",
            Self::Billionaire => "Can pay for rallies, advertising and transport.",
            Self::Lawyer => "Uses court cases to draw attention to injustice.",
            Self::FarmLeader => "Leads farmers who can block roads with their tractors.",
            Self::Doctor => "Is trusted by the public because of medical work.",
            Self::Mayor => "Is known for good local services and has loyal voters.",
        }
    }
}
impl AgitatorTrait {
    pub fn text(self) -> &'static str {
        match self {
            Self::Incendiary => "Movements they lead turn radical faster. Hard to talk to.",
            Self::Conciliator => "Movements they lead stay calmer. Easy to talk to.",
            Self::Ambitious => "Would accept a government post in return for silence.",
            Self::Incorruptible => "Cannot be bought and is hard to discredit.",
            Self::Showman => "More popular than the movement they lead. Dangerous in a debate.",
            Self::Strategist => "Builds a network that survives arrests.",
        }
    }
}
impl Approach {
    /// Days before anybody can try something else with the same person.
    fn rest(self) -> u32 {
        match self {
            Self::Meet | Self::Debate => 90,
            Self::Fund => 180,
            Self::Shelter => 10,
            _ => 120,
        }
    }
    fn failure(self) -> &'static str {
        match self {
            Self::Meet => "If it goes badly: +6 popularity for them",
            Self::CoOpt => "If they refuse in public: +8 popularity, −2 legitimacy",
            Self::Debate => "If you lose: +12 popularity, −4 legitimacy for six months",
            Self::Discredit => "If it is traced to you: +14 popularity and a loss of legitimacy",
            Self::Arrest => {
                "If they become a martyr: +15 popularity, +10 radicalism in their movement"
            }
            Self::Recall => "If they refuse: +4 popularity",
            Self::Shelter => "If they decline: nothing but the influence is lost",
            Self::Fund => "If it comes out: −15 opinion, and they lose 10 popularity",
            _ => "",
        }
    }
}
impl Agitator {
    /// Whether their voice is heard in the country at all.
    pub fn speaks(&self) -> bool {
        !matches!(self.place, Place::Office { .. })
    }
    pub fn at_home(&self) -> bool {
        self.place == Place::Home
    }
    pub fn away(&self) -> bool {
        matches!(self.place, Place::Abroad { .. } | Place::Transit { .. })
    }
    pub fn host(&self) -> Option<&CountryId> {
        match &self.place {
            Place::Abroad { host, .. } => Some(host),
            _ => None,
        }
    }
}
/// Popularity in words.
pub fn fame_word(popularity: i32) -> &'static str {
    match popularity {
        ..=14 => "Little known",
        15..=29 => "Known in the capital",
        30..=49 => "Known everywhere",
        50..=69 => "A household name",
        _ => "A national figure",
    }
}

impl World {
    /// Everybody of note from one country, wherever they are now.
    pub fn agitators_of(&self, id: &CountryId) -> &[Agitator] {
        self.politics_of(id)
            .map_or(&[], |p| p.society.agitators.as_slice())
    }
    /// Foreign agitators this government shelters, pays, or could shelter now.
    pub fn agitators_abroad(&self, id: &CountryId) -> Vec<(CountryId, &Agitator)> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        state
            .politics
            .countries
            .iter()
            .filter(|(home, _)| *home != id)
            .flat_map(|(home, p)| p.society.agitators.iter().map(move |a| (home.clone(), a)))
            .filter(|(home, a)| {
                a.host() == Some(id)
                    || matches!(a.place, Place::Transit { .. })
                    || a.backer.as_ref() == Some(id)
                    || self
                        .network(id, home)
                        .is_some_and(|n| n.strength >= FUND_STRENGTH)
            })
            .collect()
    }
    fn agitator(&self, home: &CountryId, agitator: u64) -> Result<&Agitator, String> {
        self.agitators_of(home)
            .iter()
            .find(|a| a.id == agitator)
            .ok_or_else(|| "They have left public life.".into())
    }
    fn agitator_mut(&mut self, home: &CountryId, agitator: u64) -> &mut Agitator {
        self.polity_mut(home)
            .society
            .agitators
            .iter_mut()
            .find(|a| a.id == agitator)
            .expect("a quoted agitator")
    }
    pub(super) fn name_taken(&self, id: &CountryId, name: &str, kin: bool) -> bool {
        let p = self.polity(id);
        p.society
            .agitators
            .iter()
            .any(|a| alike(&a.name, name, kin))
            || p.society.rivals.iter().any(|r| alike(&r.name, name, kin))
            || p.groups.iter().any(|g| alike(&g.leader.name, name, kin))
            || p.records.iter().any(|r| r.text.contains(name))
            || p.parties.iter().any(|x| {
                alike(&x.chair, name, false)
                    || x.factions.iter().any(|f| alike(&f.leader, name, false))
            })
    }
    pub(in crate::strategy) fn press_free(&self, id: &CountryId) -> bool {
        matches!(
            self.law_in_force(id, LawCategory::Speech),
            Statute::FreePress | Statute::OpenRecords
        )
    }
    /// Why an approach would work, summing to its chance in percent.
    pub fn approach_reasons(
        &self,
        actor: &CountryId,
        home: &CountryId,
        a: &Agitator,
        approach: Approach,
    ) -> Reasons {
        use AgitatorTrait as T;
        let p = self.polity(actor);
        let free = self.press_free(home);
        let mut t: Reasons = vec![];
        let mut add = |label: &str, v: i32| {
            if v != 0 {
                t.push((label.to_string(), v));
            }
        };
        match approach {
            Approach::Meet => {
                add("Willing to talk", 60);
                add("Legitimacy", (p.legitimacy - 50) / 3);
                match a.quality {
                    T::Conciliator => add("A conciliator", 20),
                    T::Incendiary => add("An incendiary", -20),
                    _ => {}
                }
                if !free {
                    add("They fear an arrest", -12);
                }
            }
            Approach::CoOpt => {
                add("The offer of a post", 28);
                add("Legitimacy", (p.legitimacy - 45) / 2);
                match a.quality {
                    T::Ambitious => add("Ambitious", 28),
                    T::Incorruptible => add("Incorruptible", -30),
                    T::Conciliator => add("A conciliator", 10),
                    T::Incendiary => add("An incendiary", -12),
                    _ => {}
                }
                add("Their following is large", -a.popularity / 5);
                if a.movement.is_some() {
                    add("A movement is watching", -8);
                }
            }
            Approach::Debate => {
                add("An even contest", 50);
                add("Public approval", (self.countries[actor].approval - 50) / 2);
                add("Legitimacy", (p.legitimacy - 50) / 3);
                add("Their popularity", -(a.popularity - 20) / 3);
                if a.quality == T::Showman {
                    add("A skilled public speaker", -15);
                }
                if a.exposed && a.backer.is_some() {
                    add("Their foreign backer is known", 20);
                }
            }
            Approach::Discredit => {
                add("Police records about them", if free { 42 } else { 60 });
                match a.quality {
                    T::Incorruptible => add("Incorruptible", -20),
                    T::Showman | T::Ambitious => add("Mistakes in the past", 10),
                    _ => {}
                }
                if a.exposed && a.backer.is_some() {
                    add("Foreign money", 20);
                }
                add("Their popularity", -a.popularity / 6);
                if p.law(LawCategory::Policing) == Statute::SecretPolice {
                    add("Secret police", 8);
                }
            }
            Approach::Arrest => {
                add("Police know the address", if free { 48 } else { 66 });
                add("Their popularity", -a.popularity / 3);
                add("Policing and control", (p.order() / 3).clamp(0, 8));
                if a.quality == T::Strategist {
                    add("They planned for this", -10);
                }
                if a.exposed && a.backer.is_some() {
                    add("Foreign money", 12);
                }
            }
            Approach::Recall => {
                add("Homesickness", 45);
                add("Legitimacy", (p.legitimacy - 45) / 2);
                add(
                    if free {
                        "A free press"
                    } else {
                        "No free press"
                    },
                    if free { 20 } else { -20 },
                );
            }
            Approach::Shelter => {
                if matches!(a.place, Place::Transit { .. }) {
                    add("They have nowhere else to go", 85);
                } else {
                    add("Comfortable where they are", 40);
                }
                add(
                    if self.press_free(actor) {
                        "Free to publish here"
                    } else {
                        "Not free to publish here"
                    },
                    if self.press_free(actor) { 15 } else { -20 },
                );
            }
            Approach::Fund => {
                let strength = self.network(actor, home).map_or(0, |n| n.strength);
                add("Your network", 50 + (strength - FUND_STRENGTH) / 2);
                add(
                    "Their counter-intelligence",
                    -9 * self.counter_intelligence(home),
                );
                if a.away() {
                    add("Easier to reach abroad", 10);
                }
                if a.quality == T::Incorruptible {
                    add("Incorruptible", -20);
                }
            }
            Approach::Protect | Approach::Release | Approach::Exile | Approach::HandOver => {
                add("In your hands", 100);
            }
        }
        t
    }
    pub fn approach_odds(
        &self,
        actor: &CountryId,
        home: &CountryId,
        a: &Agitator,
        approach: Approach,
    ) -> i32 {
        let sum = total(&self.approach_reasons(actor, home, a, approach));
        if sum == 100 && approach.failure().is_empty() {
            100
        } else {
            sum.clamp(5, 95)
        }
    }
    /// Approaches worth showing for one agitator, legal today or not.
    pub fn approaches(&self, actor: &CountryId, home: &CountryId, a: &Agitator) -> Vec<Approach> {
        use Approach::*;
        if actor != home {
            let mut list = vec![];
            if a.host() == Some(actor) {
                list.push(HandOver);
            } else if a.away() {
                list.push(Shelter);
            }
            list.push(Fund);
            return list;
        }
        let elected = self.polity(actor).regime.competitive();
        match a.place {
            Place::Home if elected => vec![Meet, CoOpt, Debate, Protect, Discredit, Arrest],
            Place::Home => vec![Meet, CoOpt, Protect, Discredit, Arrest, Exile],
            Place::Prison { .. } if elected => vec![Release],
            Place::Prison { .. } => vec![Release, Exile],
            Place::Transit { .. } | Place::Abroad { .. } => vec![Recall, Discredit],
            Place::Office { .. } => vec![],
        }
    }
    fn prison_days(&self, id: &CountryId) -> u32 {
        if self.polity(id).regime.competitive() {
            150
        } else {
            900
        }
    }
    fn arrest_cost(&self, id: &CountryId) -> i32 {
        match self.law_in_force(id, LawCategory::Speech) {
            Statute::StatePress => 2,
            Statute::LicensedPress => 3,
            _ => 9,
        }
    }
    pub(super) fn society_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &SocietyOrder,
    ) -> Result<Quote, String> {
        match order {
            SocietyOrder::Approach {
                home,
                agitator,
                approach,
            } => self.approach_terms(content, actor, home, *agitator, *approach),
            SocietyOrder::Settle { movement, ask } => {
                self.settle_terms(content, actor, *movement, *ask)
            }
            SocietyOrder::Rally { movement } => self.rally_terms(actor, *movement),
            SocietyOrder::Demand { answer } => self.demand_terms(content, actor, *answer),
            SocietyOrder::BackRival { group } => {
                if let Some(day) = self.polity(actor).cooldowns.get("rival") {
                    return Err(format!(
                        "You have just meddled in one contest. Try again from {}.",
                        spelled(*day)
                    ));
                }
                let r = &self.polity(actor).society.rivals[*group as usize];
                let who = self.group_name(actor, *group);
                let next = r.strength + 25;
                let mut q = Quote {
                    influence: 12,
                    ..Default::default()
                };
                q.lines = vec![
                    if next >= 100 {
                        format!("{} takes over {who} at once", r.name)
                    } else {
                        format!("{} grows from {} to {next} of 100", r.name, r.strength)
                    },
                    format!("As leader: {}", lower(r.quality.label())),
                    format!("−4 approval for a year: {who} dislike outside help"),
                ];
                Ok(q)
            }
        }
    }
    fn approach_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        home: &CountryId,
        agitator: u64,
        approach: Approach,
    ) -> Result<Quote, String> {
        let a = self.agitator(home, agitator)?;
        let p = self
            .politics_of(actor)
            .ok_or("Domestic politics are not available in this campaign.")?;
        let elected = p.regime.competitive();
        let own = actor == home;
        if !self.approaches(actor, home, a).contains(&approach) {
            return Err(match (approach, own) {
                (Approach::Exile, true) if elected => {
                    "An elected government cannot banish its own citizens.".into()
                }
                (Approach::Debate, true) if !elected => {
                    "Nobody debates the government here. Meet them in private.".into()
                }
                _ => "That is not possible where they are now.".into(),
            });
        }
        let freeing = matches!(approach, Approach::Release | Approach::Shelter);
        if a.next_approach > self.day && !freeing {
            return Err(format!(
                "The last approach is still being talked about. Try again from {}.",
                spelled(a.next_approach)
            ));
        }
        let cash = |amount: i32| Money(super::super::views::bps(content, actor, amount).max(1));
        let place = |c: &CountryId| super::super::views::name(content, c);
        let mut q = Quote::default();
        let odds = self.approach_odds(actor, home, a, approach);
        if !approach.failure().is_empty() {
            q.lines.push(format!("{odds}% chance it works"));
        }
        let leads = a.movement.is_some();
        match approach {
            Approach::Meet => {
                q.influence = 8;
                q.lines.push(if leads {
                    "Works: −10 radicalism in their movement".into()
                } else {
                    "Works: −5 popularity, and they hold their fire".into()
                });
                q.lines
                    .push("You learn who pays them, if anybody does".into());
            }
            Approach::CoOpt => {
                q.influence = 15;
                q.cash = cash(1);
                q.lines
                    .push("Works: they take a post for two to four years".into());
                if leads {
                    q.lines
                        .push("Their movement loses 10 support and 15 radicalism".into());
                }
                q.lines.push(if elected {
                    "The people they spoke for will look for another voice".into()
                } else {
                    "+3 loyalty for a year".into()
                });
            }
            Approach::Debate => {
                if self.law_in_force(actor, LawCategory::Speech) == Statute::StatePress {
                    return Err("A debate needs somebody to report it.".into());
                }
                q.influence = 6;
                q.lines
                    .push("Win: −14 popularity, +4 legitimacy for six months".into());
            }
            Approach::Protect => {
                if a.protected {
                    return Err("They are already protected.".into());
                }
                q.influence = 5;
                q.lines = vec![
                    "Bodyguards and protection by the police".into(),
                    "+5 popularity, and −8 radicalism in their movement".into(),
                    format!(
                        "+4 approval for a year: {}",
                        self.group_name(actor, GroupKind::Civic)
                    ),
                    if elected {
                        "+2 legitimacy for a year".into()
                    } else {
                        "−4 loyalty for a year: the inner circle asks questions".into()
                    },
                ];
            }
            Approach::Discredit => {
                q.influence = 12;
                q.cash = cash(1);
                q.lines
                    .push("Works: a third of their popularity gone".into());
                q.lines.push(format!(
                    "Traced: −{} legitimacy for a year",
                    self.arrest_cost(actor)
                ));
            }
            Approach::Arrest => {
                q.influence = 8;
                q.lines.push(format!(
                    "Held in prison for {} days, whatever the public reaction",
                    self.prison_days(actor)
                ));
                q.lines.push(format!(
                    "−{} legitimacy for a year",
                    self.arrest_cost(actor)
                ));
                if a.protected {
                    q.lines
                        .push("You promised them protection: −4 legitimacy more".into());
                }
                if self.press_free(actor) {
                    q.lines.push(format!(
                        "−8 approval for a year: {}",
                        self.group_name(actor, GroupKind::Civic)
                    ));
                    q.lines.push("−2 opinion with every government".into());
                }
            }
            Approach::Release => {
                q.lines = vec![
                    "They walk free today".into(),
                    "+3 legitimacy for a year, +6 popularity for them".into(),
                ];
                if leads {
                    q.lines.push("−12 radicalism in their movement".into());
                }
                if !elected {
                    q.lines.push("−3 loyalty for a year".into());
                }
            }
            Approach::Exile => {
                q.influence = 10;
                q.lines = vec![
                    "They leave tonight and look for a country to take them".into(),
                    "Abroad they count for half at home, but can find a richer friend".into(),
                    format!("−{} legitimacy for a year", self.arrest_cost(actor) / 2 + 1),
                    "−1 opinion with every government".into(),
                ];
            }
            Approach::Recall => {
                q.influence = 8;
                q.lines
                    .push("Works: they come home, +4 legitimacy for a year".into());
            }
            Approach::Shelter => {
                q.influence = 12;
                q.lines.push(format!(
                    "Works: they settle here, −12 opinion with {}",
                    place(home)
                ));
                q.lines
                    .push("From here you can fund them more safely".into());
                if self.press_free(actor) {
                    q.lines.push(format!(
                        "+3 approval for a year: {}",
                        self.group_name(actor, GroupKind::Civic)
                    ));
                }
            }
            Approach::HandOver => {
                q.lines = vec![
                    format!("+14 opinion with {}", place(home)),
                    "−3 legitimacy for a year".into(),
                    format!(
                        "−8 approval for a year: {}",
                        self.group_name(actor, GroupKind::Civic)
                    ),
                ];
            }
            Approach::Fund => {
                if self.st().has_pact(actor, home, Pact::Alliance) {
                    return Err(format!("{} is your ally.", place(home)));
                }
                let strength = self.network(actor, home).map_or(0, |n| n.strength);
                let hosted = a.host() == Some(actor);
                if strength < FUND_STRENGTH && !hosted {
                    return Err(if strength == 0 {
                        format!("You need a network in {} first.", place(home))
                    } else {
                        format!(
                            "Your network in {} has strength {strength}; this needs {FUND_STRENGTH}.",
                            place(home)
                        )
                    });
                }
                if a.backer.is_some() {
                    return Err("Somebody already pays them.".into());
                }
                if matches!(a.place, Place::Office { .. } | Place::Prison { .. }) {
                    return Err("Money cannot reach them where they are.".into());
                }
                q.influence = 12;
                q.cash = cash(1);
                q.lines
                    .push("Works: +10 popularity, and a bigger following for a year".into());
                q.lines.push("Each month it may still come out".into());
            }
        }
        if !approach.failure().is_empty() {
            q.lines.push(match approach {
                Approach::Fund => format!("{} with {}", approach.failure(), place(home)).replace(
                    ", and they lose 10 popularity with",
                    ", they lose 10 popularity, all with",
                ),
                _ => approach.failure().into(),
            });
        }
        Ok(q)
    }
    /// Carry out one order; returns the line for the record.
    pub(super) fn society_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &SocietyOrder,
    ) -> Result<String, String> {
        Ok(match order {
            SocietyOrder::Approach {
                home,
                agitator,
                approach,
            } => self.apply_approach(content, id, home, *agitator, *approach)?,
            SocietyOrder::Settle { movement, ask } => self.settle_movement(id, *movement, *ask)?,
            SocietyOrder::Rally { movement } => self.rally_against(id, *movement)?,
            SocietyOrder::Demand { answer } => self.answer_demand(id, *answer),
            SocietyOrder::BackRival { group } => {
                self.set_politics_cooldown(id, "rival".into(), 240);
                self.group_remember(
                    id,
                    MemoryTopic::Group(*group),
                    -4,
                    365,
                    "Meddling in our affairs",
                );
                let r = &mut self.polity_mut(id).society.rivals[*group as usize];
                let name = r.name.clone();
                r.strength = (r.strength + 25).min(100);
                if r.strength >= 100 {
                    self.replace_leader(id, *group, "wins with your help and takes over");
                }
                format!("Quiet help reaches {name}.")
            }
        })
    }
    /// Change the movement somebody leads, if they lead one.
    pub(super) fn sway_movement(
        &mut self,
        home: &CountryId,
        movement: Option<u64>,
        support: i32,
        heat: i32,
    ) {
        if let Some(m) = self
            .polity_mut(home)
            .movements
            .iter_mut()
            .find(|m| Some(m.id) == movement)
        {
            m.support = (m.support + support).clamp(0, 100);
            m.radicalism = (m.radicalism + heat).clamp(0, 100);
        }
    }
    fn apply_approach(
        &mut self,
        content: &Content,
        actor: &CountryId,
        home: &CountryId,
        agitator: u64,
        approach: Approach,
    ) -> Result<String, String> {
        use MemoryTopic as Topic;
        let a = self.agitator(home, agitator)?.clone();
        let day = self.day;
        let after = |days: u32| CampaignDay::new(day.units() + days);
        let odds = self.approach_odds(actor, home, &a, approach);
        let works = odds >= 100
            || self.roll(
                &format!("approach:{}:{}:{}", actor.0, a.id, approach.label()),
                100,
            ) < odds;
        let elected = self.polity(actor).regime.competitive();
        let cost = self.arrest_cost(actor);
        let free = self.press_free(actor);
        let who = a.name.clone();
        let fame = |w: &mut Self, by: i32| {
            let x = w.agitator_mut(home, agitator);
            x.popularity = (x.popularity + by).clamp(0, 100);
        };
        self.agitator_mut(home, agitator).next_approach = after(approach.rest());
        Ok(match approach {
            Approach::Meet => {
                if works {
                    self.agitator_mut(home, agitator).exposed = a.backer.is_some();
                    if a.movement.is_some() {
                        self.sway_movement(home, a.movement, 0, -10);
                    } else {
                        fame(self, -5);
                    }
                    match &a.backer {
                        Some(b) => format!(
                            "{who} talks to you in private. You learn that {} pays for the campaign.",
                            super::super::views::name(content, b)
                        ),
                        None => format!(
                            "{who} talks to you in private. Both sides call the meeting useful."
                        ),
                    }
                } else {
                    fame(self, 6);
                    format!("{who} walks out of the meeting and criticises you in public.")
                }
            }
            Approach::CoOpt => {
                if works {
                    let days = 730 + self.roll(&format!("office:{}", a.id), 730) as u32;
                    let x = self.agitator_mut(home, agitator);
                    x.place = Place::Office { until: after(days) };
                    x.movement = None;
                    x.popularity /= 2;
                    self.sway_movement(home, a.movement, -10, -15);
                    if !elected {
                        self.group_remember(actor, Topic::Loyalty, 3, 365, "A critic won over");
                    }
                    format!("{who} accepts a post and loses some supporters.")
                } else {
                    fame(self, 8);
                    self.group_remember(actor, Topic::Legitimacy, -2, 180, "An offer refused");
                    format!("{who} makes your offer public at a rally.")
                }
            }
            Approach::Debate => {
                if works {
                    fame(self, -14);
                    self.group_remember(actor, Topic::Legitimacy, 4, 180, "Won the argument");
                    format!("The government wins the debate against {who}.")
                } else {
                    fame(self, 12);
                    self.group_remember(actor, Topic::Legitimacy, -4, 180, "Lost the argument");
                    format!("{who} wins the debate against the government.")
                }
            }
            Approach::Protect => {
                fame(self, 5);
                self.agitator_mut(home, agitator).protected = true;
                self.sway_movement(home, a.movement, 0, -8);
                self.group_remember(
                    actor,
                    Topic::Group(GroupKind::Civic),
                    4,
                    365,
                    "Protected a critic",
                );
                if elected {
                    self.group_remember(actor, Topic::Legitimacy, 2, 365, "Protected a critic");
                } else {
                    self.group_remember(actor, Topic::Loyalty, -4, 365, "Protected a critic");
                }
                format!("Police now guard the home of {who}.")
            }
            Approach::Discredit => {
                if works {
                    fame(self, -(a.popularity / 3).max(4));
                    format!("An old scandal about {who} fills the front pages for a week.")
                } else {
                    fame(self, 14);
                    self.group_remember(actor, Topic::Legitimacy, -cost, 365, "A smear exposed");
                    format!("The smear against {who} is traced to a ministry.")
                }
            }
            Approach::Arrest => {
                let until = after(self.prison_days(actor));
                self.agitator_mut(home, agitator).place = Place::Prison { until };
                let broken = if a.protected { 4 } else { 0 };
                self.agitator_mut(home, agitator).protected = false;
                self.group_remember(
                    actor,
                    Topic::Legitimacy,
                    -cost - broken,
                    365,
                    "A critic in prison",
                );
                if free {
                    self.group_remember(
                        actor,
                        Topic::Group(GroupKind::Civic),
                        -8,
                        365,
                        "A critic in prison",
                    );
                    self.world_opinion(actor, -2);
                }
                if works {
                    self.sway_movement(home, a.movement, -5, 0);
                    format!("{who} is arrested. There are no large protests.")
                } else {
                    fame(self, 15);
                    self.sway_movement(home, a.movement, 0, 10);
                    format!("{who} is arrested, and supporters protest in several cities.")
                }
            }
            Approach::Release => {
                self.agitator_mut(home, agitator).place = Place::Home;
                fame(self, 6);
                self.sway_movement(home, a.movement, 0, -12);
                self.group_remember(actor, Topic::Legitimacy, 3, 365, "Prisoners freed");
                if !elected {
                    self.group_remember(actor, Topic::Loyalty, -3, 365, "Prisoners freed");
                }
                format!("{who} is released from prison and greeted by supporters.")
            }
            Approach::Exile => {
                let x = self.agitator_mut(home, agitator);
                x.place = Place::Transit {
                    until: after(REFUGE_DAYS),
                };
                x.protected = false;
                x.next_approach = day;
                self.group_remember(
                    actor,
                    Topic::Legitimacy,
                    -(cost / 2 + 1),
                    365,
                    "A critic in exile",
                );
                self.world_opinion(actor, -1);
                self.seek_refuge(content, home, agitator);
                format!("{who} is forced to leave the country.")
            }
            Approach::Recall => {
                if works {
                    let x = self.agitator_mut(home, agitator);
                    x.place = Place::Home;
                    self.group_remember(actor, Topic::Legitimacy, 4, 365, "An exile comes home");
                    format!("{who} returns home under police protection.")
                } else {
                    fame(self, 4);
                    format!("{who} refuses the offer to return and criticises the government.")
                }
            }
            Approach::Shelter => {
                if works {
                    self.settle_abroad(content, home, agitator, actor);
                    format!("{who} is granted refuge.")
                } else {
                    format!("{who} thanks you but stays abroad.")
                }
            }
            Approach::HandOver => {
                let closed = !self.press_free(home);
                let until = after(self.prison_days(home));
                let x = self.agitator_mut(home, agitator);
                x.place = if closed {
                    Place::Prison { until }
                } else {
                    Place::Home
                };
                self.st_mut().shift_opinion(actor, home, 14);
                self.group_remember(actor, Topic::Legitimacy, -3, 365, "Handed over a guest");
                self.group_remember(
                    actor,
                    Topic::Group(GroupKind::Civic),
                    -8,
                    365,
                    "Handed over a guest",
                );
                self.record_politics(
                    home,
                    home == &self.player,
                    format!("{who} is sent back across the border."),
                );
                format!("{who} is handed over at the border.")
            }
            Approach::Fund => {
                if works {
                    fame(self, 10);
                    let x = self.agitator_mut(home, agitator);
                    x.backer = Some(actor.clone());
                    x.backed_until = Some(after(FUND_DAYS));
                    x.exposed = false;
                    format!("Money reaches {who} through a cultural foundation.")
                } else {
                    fame(self, -10);
                    self.expose_backer(content, home, &who, actor);
                    format!("A courier carrying money for {who} is caught.")
                }
            }
        })
    }
    fn expose_backer(
        &mut self,
        content: &Content,
        home: &CountryId,
        who: &str,
        backer: &CountryId,
    ) {
        self.st_mut().shift_opinion(home, backer, -15);
        self.remember(backer, home, "Paid our agitators", -8);
        let payer = super::super::views::name(content, backer);
        self.record_politics(
            home,
            home == &self.player,
            format!("Newspapers trace the money behind {who}: {payer}."),
        );
        if backer == &self.player {
            let place = super::super::views::name(content, home);
            self.event(
                backer,
                true,
                format!("{place} finds out that you were paying {who}: −15 opinion."),
            );
        }
    }
    /// Move somebody to a host and tell both governments.
    fn settle_abroad(
        &mut self,
        content: &Content,
        home: &CountryId,
        agitator: u64,
        host: &CountryId,
    ) {
        let since = self.day;
        let x = self.agitator_mut(home, agitator);
        x.place = Place::Abroad {
            host: host.clone(),
            since,
        };
        let who = x.name.clone();
        self.st_mut().shift_opinion(home, host, -12);
        if self.press_free(host) {
            self.group_remember(
                host,
                MemoryTopic::Group(GroupKind::Civic),
                3,
                365,
                "Refuge for a critic",
            );
        }
        let place = super::super::views::name(content, host);
        self.record_politics(
            home,
            home == &self.player,
            format!("{who} finds refuge in {place}: −12 opinion."),
        );
    }
    /// Pick a country willing to annoy the one they fled. The player is asked instead.
    fn seek_refuge(&mut self, content: &Content, home: &CountryId, agitator: u64) {
        let Some(host) = self.likely_host(home, agitator) else {
            return;
        };
        if host == self.player {
            let who = self
                .agitator(home, agitator)
                .map_or(String::new(), |a| a.name.clone());
            let place = super::super::views::name(content, home);
            self.event(
                &host,
                true,
                format!("{who}, driven out of {place}, asks you for refuge."),
            );
        }
    }
    fn likely_host(&self, home: &CountryId, agitator: u64) -> Option<CountryId> {
        self.countries
            .keys()
            .filter(|c| *c != home && !self.st().has_pact(home, c, Pact::Alliance))
            .max_by_key(|c| {
                let open = if self.press_free(c) { 35 } else { 0 };
                (
                    open - self.st().opinion(home, c)
                        + self.roll_fixed(&format!("host:{agitator}:{}", c.0), 40),
                    std::cmp::Reverse((*c).clone()),
                )
            })
            .cloned()
    }
    /// A draw that does not change from day to day.
    fn roll_fixed(&self, key: &str, n: u64) -> i32 {
        ((mix(&format!("{}:{key}", self.seed)) >> 33) % n) as i32
    }

    // ---- The passing of time ---------------------------------------------------

    /// How somebody's voice moves the movement they lead: support, then heat.
    pub(super) fn agitator_lift(&self, id: &CountryId, movement: u64) -> (i32, i32) {
        self.agitators_of(id)
            .iter()
            .filter(|a| a.movement == Some(movement) && a.speaks())
            .map(|a| {
                let mut lift = a.popularity / 10;
                let mut heat = match a.quality {
                    AgitatorTrait::Incendiary => 1,
                    AgitatorTrait::Conciliator => -2,
                    _ => 0,
                };
                match a.place {
                    Place::Home => {}
                    Place::Prison { .. } if a.quality == AgitatorTrait::Strategist => heat += 1,
                    Place::Prison { .. } => {
                        lift /= 2;
                        heat += 1;
                    }
                    _ => lift /= 2,
                }
                (lift, heat)
            })
            .fold((0, 0), |(a, b), (x, y)| ((a + x).min(7), (b + y).min(1)))
    }
    /// Outside help for whoever speaks loudest; follows a "Support a movement" operation.
    pub(in crate::strategy) fn agitators_funded(&mut self, owner: &CountryId, target: &CountryId) {
        let until = CampaignDay::new(self.day.units() + FUND_DAYS);
        let owner = owner.clone();
        if let Some(a) = self
            .polity_mut(target)
            .society
            .agitators
            .iter_mut()
            .filter(|a| a.speaks() && a.backer.is_none())
            .max_by_key(|a| (a.popularity, std::cmp::Reverse(a.id)))
        {
            a.popularity = (a.popularity + 4).min(100);
            a.backer = Some(owner);
            a.backed_until = Some(until);
            a.exposed = false;
        }
    }
    pub(super) fn step_agitators(&mut self, content: &Content, id: &CountryId) {
        self.free_after_revolution(id);
        let ids: Vec<u64> = self.agitators_of(id).iter().map(|a| a.id).collect();
        for a in ids {
            self.step_agitator(content, id, a);
        }
        self.raise_agitator(id);
        self.match_movements(id);
    }
    /// A new system of rule empties the cells and brings the exiles home.
    fn free_after_revolution(&mut self, id: &CountryId) {
        let regime = self.polity(id).regime.clone();
        let society = &mut self.polity_mut(id).society;
        if society.regime == regime {
            return;
        }
        society.regime = regime;
        let mut names = vec![];
        for a in &mut society.agitators {
            if !matches!(a.place, Place::Home | Place::Office { .. }) {
                a.place = Place::Home;
                a.popularity = (a.popularity + 8).min(100);
                names.push(a.name.clone());
            }
        }
        if !names.is_empty() {
            self.record_politics(
                id,
                true,
                format!("The old order is gone. Home again: {}.", names.join(", ")),
            );
        }
    }
    fn fame_target(&self, id: &CountryId, a: &Agitator) -> i32 {
        let p = self.polity(id);
        let mut v = 15 + p.society.stratum(a.base).radical * 2 / 3;
        v += p
            .society
            .currents
            .iter()
            .filter(|c| c.cause == a.cause)
            .map(|c| 2 * c.strength(self.day))
            .sum::<i32>();
        v += p
            .movements
            .iter()
            .filter(|m| Some(m.id) == a.movement)
            .map(|m| m.support / 2)
            .sum::<i32>();
        v += if a.quality == AgitatorTrait::Showman {
            8
        } else {
            0
        };
        v += if a.backer.is_some() { 8 } else { 0 };
        v += match p.law(LawCategory::Speech) {
            Statute::StatePress => -8,
            Statute::LicensedPress => -3,
            _ => 3,
        };
        match a.place {
            Place::Abroad { .. } | Place::Transit { .. } => v * 2 / 3,
            Place::Office { .. } => v / 3,
            _ => v,
        }
        .clamp(0, 85)
    }
    fn step_agitator(&mut self, content: &Content, id: &CountryId, agitator: u64) {
        let day = self.day;
        let Ok(a) = self.agitator(id, agitator).cloned() else {
            return;
        };
        let target = self.fame_target(id, &a);
        let gone = !self
            .polity(id)
            .movements
            .iter()
            .any(|m| Some(m.id) == a.movement);
        let x = self.agitator_mut(id, agitator);
        let gap = target - x.popularity;
        x.popularity += gap.signum() * (gap.abs() / 8 + 1).min(gap.abs());
        if gone {
            x.movement = None;
        }
        if x.backed_until.is_some_and(|d| d <= day) {
            x.backer = None;
            x.backed_until = None;
            x.exposed = false;
        }
        if a.retires <= day || a.popularity < 4 && day.units() > a.since.units() + 720 {
            self.retire(id, &a);
            return;
        }
        if let Some(b) = a.backer.clone().filter(|_| !a.exposed) {
            let watch = 2 + 2 * self.counter_intelligence(id);
            if self.roll(&format!("backer:{}", a.id), 100) < watch {
                let x = self.agitator_mut(id, agitator);
                x.exposed = true;
                x.popularity = (x.popularity - 10).max(0);
                self.expose_backer(content, id, &a.name, &b);
            }
        }
        match &a.place {
            Place::Prison { until } if *until <= day => {
                // Where nobody may print, some take the first train out.
                let leaves =
                    !self.press_free(id) && self.roll(&format!("leave:{}", a.id), 100) < 45;
                let x = self.agitator_mut(id, agitator);
                x.popularity = (x.popularity + 4).min(100);
                x.place = if leaves {
                    Place::Transit {
                        until: CampaignDay::new(day.units() + REFUGE_DAYS),
                    }
                } else {
                    Place::Home
                };
                let what = if leaves {
                    "leaves prison, and then the country."
                } else {
                    "leaves prison, unrepentant."
                };
                self.record_politics(id, false, format!("{} {what}", a.name));
            }
            Place::Transit { until } if *until <= day => {
                let mut host = self.likely_host(id, agitator);
                if host.as_ref() == Some(&self.player) {
                    // The player had the first say and let it pass.
                    host = self
                        .countries
                        .keys()
                        .filter(|c| *c != id && **c != self.player)
                        .min_by_key(|c| (self.st().opinion(id, c), (*c).clone()))
                        .cloned();
                }
                if let Some(host) = host {
                    self.settle_abroad(content, id, agitator, &host);
                }
            }
            Place::Abroad { since, .. } => {
                let years = (day.units() - since.units()) / 365;
                let welcome = self.press_free(id) || self.polity(id).legitimacy >= 70;
                if years >= 1
                    && self.roll(&format!("home:{}", a.id), 100) < if welcome { 12 } else { 1 }
                {
                    let x = self.agitator_mut(id, agitator);
                    x.place = Place::Home;
                    x.popularity = (x.popularity + 6).min(100);
                    self.record_politics(id, true, format!("{} comes home from exile.", a.name));
                }
            }
            Place::Office { until } if *until <= day => {
                let bitter = self.polity(id).legitimacy < 50;
                let x = self.agitator_mut(id, agitator);
                x.place = Place::Home;
                if bitter {
                    x.popularity = (x.popularity + 15).min(100);
                    self.group_remember(
                        id,
                        MemoryTopic::Legitimacy,
                        -3,
                        180,
                        "A resignation letter",
                    );
                    self.record_politics(
                        id,
                        true,
                        format!("{} resigns, and publishes the letter.", a.name),
                    );
                } else {
                    self.retire(id, &a);
                }
            }
            _ => {}
        }
    }
    /// Careers end. Some leave a pupil behind, and the cause starts again younger.
    fn retire(&mut self, id: &CountryId, a: &Agitator) {
        self.polity_mut(id)
            .society
            .agitators
            .retain(|x| x.id != a.id);
        let pupil = a.popularity >= 20 && self.roll(&format!("pupil:{}", a.id), 100) < 40;
        if !pupil {
            self.record_politics(id, false, format!("{} leaves public life.", a.name));
            return;
        }
        let calling = self.calling_for(id, a.base, a.cause, a.id);
        let mut next = self.invent_agitator(id, calling, a.cause);
        next.popularity = a.popularity / 2;
        next.movement = a.movement;
        next.mentor = Some(a.name.clone());
        let text = format!(
            "{} leaves public life. A pupil carries on: {}, {}.",
            a.name,
            next.name,
            lower(calling.label())
        );
        self.polity_mut(id).society.agitators.push(next);
        self.record_politics(id, false, text);
    }
    fn calling_for(
        &self,
        id: &CountryId,
        base: SocialGroup,
        cause: Cause,
        key: u64,
    ) -> AgitatorCalling {
        AgitatorCalling::ALL
            .iter()
            .copied()
            .filter(|c| c.causes().contains(&cause))
            .filter(|c| {
                // Nobody grows that rich where the state owns everything.
                *c != AgitatorCalling::Billionaire
                    || self.law_in_force(id, LawCategory::Economy) != Statute::CommandEconomy
            })
            .max_by_key(|c| {
                let kin = if c.base() == base { 18 } else { 0 };
                (
                    kin + self.roll(&format!("calling:{}:{key}:{}", id.0, c.label()), 30),
                    std::cmp::Reverse(*c),
                )
            })
            .unwrap_or(AgitatorCalling::Journalist)
    }
    fn invent_agitator(
        &mut self,
        id: &CountryId,
        calling: AgitatorCalling,
        cause: Cause,
    ) -> Agitator {
        let serial = self.st_mut().allocate();
        let day = self.day;
        let h = mix(&format!("agitator:{}:{}:{serial}", self.seed, id.0));
        let name = fresh_name(id, h, |n, kin| self.name_taken(id, n, kin));
        let years = 5 + (h >> 11) as u32 % 9;
        Agitator {
            id: serial,
            name,
            calling,
            quality: AgitatorTrait::ALL[(h >> 23) as usize % AgitatorTrait::ALL.len()],
            cause,
            base: calling.base(),
            popularity: 12 + ((h >> 31) % 8) as i32,
            place: Place::Home,
            since: day,
            retires: CampaignDay::new(day.units() + 365 * years),
            movement: None,
            backer: None,
            backed_until: None,
            exposed: false,
            protected: false,
            next_approach: day,
            mentor: None,
        }
    }
    /// Radicals find a voice now and then, more often when nobody else speaks for them.
    fn raise_agitator(&mut self, id: &CountryId) {
        let p = self.polity(id);
        let s = &p.society;
        let active = s.agitators.iter().filter(|a| a.speaks()).count();
        let crisis = p.stage >= UnrestStage::Strikes;
        if s.agitators.len() >= MAX_AGITATORS || active >= if crisis { 3 } else { 2 } {
            return;
        }
        let laws: Vec<Statute> = p.statutes().collect();
        let (_, radical) = s.temper(&laws);
        let chance = (1 + radical / 8 + 2 * s.currents.len() as i32 + 2 * i32::from(crisis)
            - 3 * active as i32)
            .clamp(0, 10);
        if self.roll(&format!("agitator:{}", id.0), 100) >= chance {
            return;
        }
        // The angriest group speaks first, about the cause of the day if there is one.
        let Some(base) = SocialGroup::ALL
            .iter()
            .copied()
            .filter(|g| !s.agitators.iter().any(|a| a.base == *g))
            .max_by_key(|g| {
                (
                    s.stratum(*g).radical + self.roll(&format!("voice:{}:{}", id.0, g.label()), 25),
                    std::cmp::Reverse(*g),
                )
            })
        else {
            return;
        };
        let cause = Cause::ALL
            .iter()
            .copied()
            .filter(|c| !s.agitators.iter().any(|a| a.cause == *c))
            .max_by_key(|c| {
                let place = c.felt_by().iter().position(|g| *g == base);
                let fit = place.map_or(0, |i| 24 - 5 * i as i32);
                let current = s.currents.iter().any(|x| x.cause == *c);
                (
                    fit + if current { 26 } else { 0 }
                        + self.roll(&format!("cause:{}:{}", id.0, c.label()), 24),
                    std::cmp::Reverse(*c),
                )
            })
            .unwrap_or(Cause::CleanHands);
        let calling = self.calling_for(id, base, cause, u64::from(self.day.units()));
        let a = self.invent_agitator(id, calling, cause);
        let text = format!(
            "A new voice: {}, {}. The cause: {}.",
            a.name,
            lower(a.calling.label()),
            lower(a.cause.label())
        );
        self.polity_mut(id).society.agitators.push(a);
        self.record_politics(id, false, text);
    }
    /// Join a movement that shares the cause, or start one when enough people listen.
    fn match_movements(&mut self, id: &CountryId) {
        let day = self.day;
        for a in self.agitators_of(id).to_vec() {
            if a.movement.is_some()
                || matches!(a.place, Place::Office { .. } | Place::Prison { .. })
            {
                continue;
            }
            let p = self.polity(id);
            let led =
                |m: &PopularMovement| p.society.agitators.iter().any(|x| x.movement == Some(m.id));
            let kin = p
                .movements
                .iter()
                .find(|m| !led(m) && a.cause.laws().contains(&m.law))
                .map(|m| (m.id, movement_title(m)));
            if let Some((m, title)) = kin {
                self.agitator_mut(id, a.id).movement = Some(m);
                self.record_politics(
                    id,
                    false,
                    format!("{} speaks for the movement: {}.", a.name, lower(&title)),
                );
                continue;
            }
            if !a.at_home()
                || a.popularity < 24
                || a.next_approach > day
                || p.movements.len() >= MAX_MOVEMENTS
                || p.transition.is_some()
                || p.upheaval.is_some()
                || self.roll(&format!("launch:{}", a.id), 100) >= 8
            {
                continue;
            }
            let law = a.cause.laws().iter().copied().find_map(|law| {
                let category = law.category();
                let free = p.law(category) != law
                    && p.law_open(law).is_ok()
                    && law.has_a_public(&p.regime, p.legitimacy)
                    && !p.cooldowns.contains_key(&engine::law_key(category))
                    && !p.cooldowns.contains_key(&movements::tired_key(category))
                    && !p.movements.iter().any(|m| m.law.category() == category)
                    && p.bill.as_ref().is_none_or(|b| b.law.category() != category);
                let leader = self
                    .law_leanings(id, law)
                    .into_iter()
                    .filter(|l| l.lean > 0)
                    .max_by_key(|l| (l.lean * l.clout, std::cmp::Reverse(l.group)))?;
                free.then_some((law, leader.group))
            });
            if let Some((law, leader)) = law {
                let support = (8 + a.popularity / 6).min(18);
                self.add_movement(id, law, false, leader, support);
                let movement = self.polity(id).movements.last().map(|m| m.id);
                self.agitator_mut(id, a.id).movement = movement;
            }
        }
    }
    pub(super) fn agitators_validate(&self, id: &CountryId) -> Result<(), String> {
        let s = &self.polity(id).society;
        let next = self.st().next_id;
        let known = |c: &CountryId| c != id && self.st().politics.countries.contains_key(c);
        if s.agitators.len() > MAX_AGITATORS
            || s.agitators.iter().any(|a| {
                a.name.is_empty()
                    || a.id >= next
                    || !(0..=100).contains(&a.popularity)
                    || a.since > self.day
                    || a.host().is_some_and(|h| !known(h))
                    || a.backer.as_ref().is_some_and(|b| !known(b))
                    || a.backer.is_some() != a.backed_until.is_some()
            })
        {
            return Err("agitators".into());
        }
        if s.lives.len() > 2 * MAX_MOVEMENTS + 2
            || s.lives
                .iter()
                .any(|l| l.since > self.day || !(0..=100).contains(&l.counter))
        {
            return Err("movements".into());
        }
        Ok(())
    }
}
