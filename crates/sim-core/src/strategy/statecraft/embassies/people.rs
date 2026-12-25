//! Ambassadors: who can be sent, what they are good at, and what goes wrong.
//!
//! Every name is invented. The pools only make a delegation sound as if it came from
//! somewhere; no combination is meant to be anyone.
use super::*;

simple_enum!(
    /// The life an ambassador led before the posting.
    Calling {
        Career => "Career diplomat",
        Trader => "Trade negotiator",
        Confidant => "Friend of the leader",
        Spymaster => "Former spymaster",
        General => "Retired general",
        Scholar => "Scholar",
    }
);
/// What one calling changes in the embassy it leads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Talent {
    /// Points added to their answer on treaties and pacts.
    pub treaty: i32,
    /// Extra points on alliances and non-aggression pacts.
    pub defence: i32,
    /// Percent added to the income from a trade agreement.
    pub trade: i32,
    /// Monthly growth of an intelligence network in the host country.
    pub cover: i32,
    /// Where relations settle.
    pub warmth: i32,
    /// Points a month by which old grievances fade sooner.
    pub calm: i32,
    /// Chance each month, in percent, of learning what the cabinet intends.
    pub warning: i32,
    /// How often this embassy finds itself in the newspapers; 10 is ordinary.
    pub scandal: i32,
}
impl Calling {
    pub fn talent(self) -> Talent {
        let plain = Talent {
            warning: 55,
            scandal: 10,
            ..Default::default()
        };
        match self {
            Self::Career => Talent {
                treaty: 3,
                calm: 1,
                cover: -1,
                ..plain
            },
            Self::Trader => Talent {
                trade: 12,
                treaty: 1,
                warning: 25,
                ..plain
            },
            Self::Confidant => Talent {
                treaty: 6,
                scandal: 25,
                ..plain
            },
            Self::Spymaster => Talent {
                cover: 3,
                warning: 95,
                treaty: -4,
                scandal: 20,
                ..plain
            },
            Self::General => Talent {
                defence: 8,
                warning: 80,
                warmth: -3,
                ..plain
            },
            Self::Scholar => Talent {
                warmth: 4,
                cover: -2,
                warning: 35,
                scandal: 5,
                ..plain
            },
        }
    }
    pub fn strength(self) -> &'static str {
        match self {
            Self::Career => {
                "+3 to their answer on treaties, and old grievances fade a point a month sooner"
            }
            Self::Trader => {
                "+12% income from a trade agreement with them, +1 to their answer on treaties"
            }
            Self::Confidant => "Speaks for the top: +6 to their answer on treaties",
            Self::Spymaster => {
                "Your network there grows 3 faster a month; reports nearly everything"
            }
            Self::General => {
                "+8 to their answer on alliances and non-aggression pacts; an eye for war plans"
            }
            Self::Scholar => "Relations settle 4 points warmer; scandals are half as likely",
        }
    }
    pub fn weakness(self) -> &'static str {
        match self {
            Self::Career => "Will not hide agents: your network there grows 1 slower a month",
            Self::Trader => "Reads price lists, not cabinets: warnings are half as likely",
            Self::Confidant => {
                "Drinks and talks too freely: scandals are more than twice as likely"
            }
            Self::Spymaster => {
                "Regarded as dishonest: −4 on treaties, and scandals twice as likely"
            }
            Self::General => "Blunt and undiplomatic: relations settle 3 points colder",
            Self::Scholar => {
                "Inexperienced: your network there grows 2 slower a month and warnings are rarer"
            }
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Ambassador {
    pub name: String,
    pub calling: Calling,
    pub since: CampaignDay,
    /// The end of the posting.
    pub until: CampaignDay,
}
/// Somebody the ministry could send today.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub name: String,
    pub calling: Calling,
    /// "Party confidant", "Prince of the royal house": the calling as this regime has it.
    pub title: &'static str,
    /// Length of the posting.
    pub days: u32,
}
/// Days for which one list of candidates stands.
pub const LIST_DAYS: u32 = 90;

/// Given names, family names, and whether the family name comes first.
pub(in crate::strategy) type Pool = ([&'static str; 6], [&'static str; 6], bool);
pub(in crate::strategy) fn has_envoys(code: &str) -> bool {
    pool(code) != pool("")
}
fn pool(code: &str) -> Pool {
    if let Some(kit) = power_kit(code) {
        return kit.envoys;
    }
    match code {
        "GBR" => (
            ["Rosalind", "Adrian", "Judith", "Piers", "Harriet", "Colin"],
            [
                "Ashcombe",
                "Thornbury",
                "Hallworth",
                "Lisle",
                "Penrose-Bell",
                "Wickstead",
            ],
            false,
        ),
        "USA" => (
            ["Marcia", "Dale", "Lorraine", "Vernon", "Ruth", "Glenn"],
            [
                "Whitlow",
                "Harkness",
                "Ostrow",
                "Tillery",
                "Brannock",
                "Delafield",
            ],
            false,
        ),
        "FRA" => (
            [
                "Solange", "Thierry", "Odile", "Bertrand", "Mireille", "Gaspard",
            ],
            [
                "Valmorin",
                "Courtenelle",
                "Dessaigne",
                "Rivoire",
                "Lanthier",
                "Brissaud",
            ],
            false,
        ),
        "DEU" => (
            [
                "Dietlinde",
                "Volker",
                "Renate",
                "Ulrich",
                "Sabine",
                "Hartmut",
            ],
            [
                "Eichhofer",
                "Brennecke",
                "Lohmeier",
                "Steinwald",
                "Vossberg",
                "Tiedemann",
            ],
            false,
        ),
        "RUS" => (
            ["Larisa", "Gennady", "Tamara", "Oleg", "Nina", "Arkady"],
            [
                "Sedykh",
                "Malenko",
                "Voronenko",
                "Gladkikh",
                "Rudykh",
                "Zimenko",
            ],
            false,
        ),
        "CHN" => (
            ["Weiguo", "Yulan", "Jianhua", "Suqin", "Ruiming", "Haolin"],
            ["Shen", "Qiao", "Fang", "Tao", "Meng", "Ruan"],
            true,
        ),
        "IND" => (
            ["Sudha", "Arvind", "Meenakshi", "Raghav", "Leela", "Prakash"],
            [
                "Deshmane",
                "Chitnavis",
                "Sengar",
                "Baruah",
                "Kamath",
                "Tandekar",
            ],
            false,
        ),
        "JPN" => (
            ["Noriko", "Takeshi", "Michiko", "Haruo", "Yasue", "Kenji"],
            [
                "Amemori",
                "Kuronuma",
                "Shiraoka",
                "Tachikawa",
                "Hinata",
                "Okuzawa",
            ],
            false,
        ),
        "BRA" => (
            ["Célia", "Otávio", "Regina", "Murilo", "Lúcia", "Renato"],
            [
                "Alencastro",
                "Prates",
                "Monteclaro",
                "Siqueira",
                "Figueirol",
                "Barcelar",
            ],
            false,
        ),
        "ZAF" => (
            ["Nomsa", "Pieter", "Thandeka", "Sipho", "Ayesha", "Johan"],
            [
                "Mahlaba",
                "Petersen",
                "Khuzwayo",
                "Dlomo",
                "Van Staden",
                "Nkabinde",
            ],
            false,
        ),
        "SAU" => (
            ["Khalid", "Nasser", "Saleh", "Majed", "Fahad", "Ibrahim"],
            [
                "Al-Rashdan",
                "Al-Sahli",
                "Al-Humaid",
                "Al-Jubran",
                "Al-Harthi",
                "Al-Dosary",
            ],
            false,
        ),
        "IRN" => (
            ["Behrouz", "Shirin", "Farhad", "Kamran", "Mahin", "Davoud"],
            [
                "Rostamzad",
                "Golshani",
                "Khorami",
                "Tabrizian",
                "Daneshfar",
                "Ardakan",
            ],
            false,
        ),
        "CUB" => (
            [
                "Marisol", "Rolando", "Yolanda", "Orestes", "Idania", "Leandro",
            ],
            [
                "Quintela",
                "Arrebola",
                "Fonticoba",
                "Valdespin",
                "Carballo",
                "Montejo",
            ],
            false,
        ),
        "PRK" => (
            [
                "Yong Su",
                "Kum Chol",
                "Myong Hui",
                "Song Nam",
                "Kwang Ok",
                "Un Suk",
            ],
            ["Ryom", "Paek", "Om", "Tong", "Ok", "Ma"],
            true,
        ),
        _ => (
            ["Thurein", "Pwint", "Lin Htet", "Mya Nu", "Shein", "Wai Yan"],
            ["Myat", "Hnin", "Zeya", "Yadana", "Soe", "Kyaw"],
            true,
        ),
    }
}
/// An invented name for a delegate of this country.
pub(in crate::strategy::statecraft) fn invented_name(code: &str, key: &str) -> String {
    let (given, family, family_first) = pool(code);
    let h = crate::stable_hash(format!("delegate:{code}:{key}").as_bytes());
    let mixed = (h ^ (h >> 31)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let g = given[(mixed >> 40) as usize % given.len()];
    let f = family[(mixed >> 20) as usize % family.len()];
    if family_first {
        format!("{f} {g}")
    } else {
        format!("{g} {f}")
    }
}
/// Whoever already held the post on 1 January 2000. The campaign seed plays no part,
/// so every new campaign opens with the same diplomatic list.
pub(super) fn opening_ambassador(
    owner: &CountryId,
    host: &CountryId,
    start: CampaignDay,
) -> Ambassador {
    let key = format!("{}:{}", owner.0, host.0);
    let h = crate::stable_hash(format!("opening:{key}").as_bytes());
    let mixed = (h ^ (h >> 29)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let calling = match (mixed >> 33) % 10 {
        0..=4 => Calling::Career,
        5 | 6 => Calling::Trader,
        7 => Calling::Confidant,
        8 => Calling::General,
        _ => Calling::Scholar,
    };
    // Postings end spread over the first four years.
    let left = 210 + (mixed >> 12) % 1200;
    Ambassador {
        name: invented_name(&owner.0, &key),
        calling,
        since: start,
        until: CampaignDay::new(start.units() + left as u32),
    }
}
/// The calling as people in this kind of state would name it.
pub fn calling_title(regime: Option<&Regime>, calling: Calling) -> &'static str {
    match (calling, regime) {
        (Calling::Confidant, Some(Regime::SingleParty)) => "Trusted party comrade",
        (Calling::Confidant, Some(Regime::AbsoluteMonarchy)) => "Prince of the royal house",
        (Calling::Confidant, Some(Regime::Theocracy)) => "Cleric close to the leadership",
        (Calling::Confidant, Some(Regime::Military)) => "Old comrade in arms",
        (Calling::General, Some(Regime::Military)) => "Serving general",
        (Calling::Scholar, Some(Regime::Theocracy)) => "Religious scholar",
        _ => calling.label(),
    }
}
impl World {
    /// Three people the ministry could send. The list changes every quarter.
    pub fn ambassador_candidates(
        &self,
        content: &Content,
        owner: &CountryId,
        host: &CountryId,
    ) -> Vec<Candidate> {
        let list = self.day.units() / LIST_DAYS;
        let key = |c: Calling| format!("{}:{}:{list}:{c:?}", owner.0, host.0);
        let mut callings: Vec<Calling> = Calling::ALL.to_vec();
        callings.sort_by_key(|c| (self.fixed_draw(&format!("candidate:{}", key(*c)), 1000), *c));
        let regime = self.governing_regime(content, owner).ok();
        callings
            .into_iter()
            .take(3)
            .map(|calling| Candidate {
                name: invented_name(&owner.0, &format!("{}:{}", self.seed, key(calling))),
                calling,
                title: calling_title(regime, calling),
                days: 720 + 180 * self.fixed_draw(&format!("term:{}", key(calling)), 5) as u32,
            })
            .collect()
    }
}
