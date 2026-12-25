//! Monarchies: the reigning person, the line of succession, regencies and disputes.
//!
//! People are named by their role only. Opening ages are those of the reigning monarchs
//! and their first heirs on 1 January 2000, in whole years; everything later is drawn by
//! the campaign.
use super::world_crowns::WORLD_CROWNS;
use super::*;

/// Age from which an heir can reign.
pub const REGNAL_AGE: i32 = 18;
/// A dynasty and the people in line for its crown.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Crown {
    /// The reigning family.
    pub house: String,
    /// Year of birth of the reigning monarch.
    pub born: i32,
    pub since: CampaignDay,
    /// First in line first.
    pub heirs: Vec<Heir>,
    /// A regent governs in the monarch's name until this day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regency_until: Option<CampaignDay>,
    /// Respect for the reigning monarch, from 0 to 100.
    pub respect: i32,
    /// Two claims to one crown; settled on this day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disputed_until: Option<CampaignDay>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Heir {
    pub born: i32,
    /// How widely the claim is accepted, from 0 to 100.
    pub claim: i32,
}
pub(super) struct OpeningCrown {
    pub country: &'static str,
    pub house: &'static str,
    pub born: i32,
    pub respect: i32,
    pub heirs: &'static [(i32, i32)],
}
/// Birth years from the public biographies of the reigning families. Claims and respect
/// are authored game values.
const CROWNS: [OpeningCrown; 10] = [
    OpeningCrown {
        country: "GBR",
        house: "House of Windsor",
        born: 1926,
        respect: 68,
        heirs: &[(1948, 80), (1982, 90), (1984, 85)],
    },
    OpeningCrown {
        country: "CAN",
        house: "House of Windsor",
        born: 1926,
        respect: 58,
        heirs: &[(1948, 75), (1982, 85), (1984, 80)],
    },
    OpeningCrown {
        country: "JPN",
        house: "Imperial House",
        born: 1933,
        respect: 72,
        heirs: &[(1960, 95), (1965, 90)],
    },
    OpeningCrown {
        country: "SAU",
        house: "House of Saud",
        born: 1921,
        respect: 55,
        heirs: &[(1924, 80), (1928, 70)],
    },
    OpeningCrown {
        country: "AUS",
        house: "House of Windsor",
        born: 1926,
        respect: 52,
        heirs: &[(1948, 65), (1982, 80), (1984, 75)],
    },
    OpeningCrown {
        country: "ESP",
        house: "House of Bourbon",
        born: 1938,
        respect: 74,
        heirs: &[(1968, 88), (1963, 50)],
    },
    OpeningCrown {
        country: "THA",
        house: "House of Chakri",
        born: 1927,
        respect: 90,
        heirs: &[(1952, 60), (1955, 75)],
    },
    OpeningCrown {
        country: "NPL",
        house: "House of Shah",
        born: 1945,
        respect: 66,
        heirs: &[(1971, 82), (1978, 70)],
    },
    // The rulers of the states take turns; the next in turn stand for the line here.
    OpeningCrown {
        country: "MYS",
        house: "Conference of Rulers",
        born: 1926,
        respect: 64,
        heirs: &[(1943, 88), (1962, 85)],
    },
    OpeningCrown {
        country: "MAR",
        house: "Alaouite dynasty",
        born: 1963,
        respect: 70,
        heirs: &[(1970, 80)],
    },
];
pub(super) fn known_crown(id: &CountryId) -> Option<&'static OpeningCrown> {
    let mut all = CROWNS.iter().chain(WORLD_CROWNS);
    all.find(|c| c.country == id.0)
}
/// Whether a country of the tables had a monarch as head of state in 2000.
pub(super) fn table_monarchy(id: &CountryId) -> bool {
    WORLD_CROWNS.iter().any(|c| c.country == id.0)
}
impl Crown {
    pub(in crate::strategy) fn opening(id: &CountryId) -> Self {
        known_crown(id).map_or_else(
            || Self {
                house: "Reigning house".into(),
                born: 1945,
                since: CampaignDay::new(0),
                heirs: vec![
                    Heir {
                        born: 1972,
                        claim: 80,
                    },
                    Heir {
                        born: 1976,
                        claim: 65,
                    },
                ],
                regency_until: None,
                respect: 55,
                disputed_until: None,
            },
            |c| Self {
                house: c.house.into(),
                born: c.born,
                since: CampaignDay::new(0),
                heirs: c
                    .heirs
                    .iter()
                    .map(|(born, claim)| Heir {
                        born: *born,
                        claim: *claim,
                    })
                    .collect(),
                regency_until: None,
                respect: c.respect,
                disputed_until: None,
            },
        )
    }
    pub(super) fn valid(&self, day: CampaignDay) -> bool {
        !self.house.is_empty()
            && self.since <= day
            && self.heirs.len() <= 6
            && (0..=100).contains(&self.respect)
            && self.heirs.iter().all(|h| (0..=100).contains(&h.claim))
            && self.regency_until.is_none_or(|d| d > day)
            && self.disputed_until.is_none_or(|d| d > day)
    }
}
/// Yearly chance of death in thousandths, rounded from ordinary life tables around 2000.
fn mortality(age: i32) -> i32 {
    match age {
        ..=39 => 1,
        40..=54 => 4,
        55..=64 => 10,
        65..=74 => 25,
        75..=79 => 48,
        80..=84 => 80,
        85..=89 => 135,
        90..=94 => 210,
        _ => 320,
    }
}
impl World {
    pub fn crown(&self, id: &CountryId) -> Option<&Crown> {
        self.basic_law(id)?.crown.as_ref()
    }
    fn year(&self) -> i32 {
        2000 + (self.day.units() * 100 / 36_525) as i32
    }
    pub fn monarch_age(&self, id: &CountryId) -> Option<i32> {
        self.crown(id).map(|c| self.year() - c.born)
    }
    pub fn heir_age(&self, heir: &Heir) -> i32 {
        self.year() - heir.born
    }
    /// How safe the passing of the crown would be today, reason by reason.
    pub fn succession_reasons(&self, id: &CountryId) -> Reasons {
        let Some(c) = self.crown(id) else {
            return vec![];
        };
        let b = self.charter(id);
        let mut out: Reasons = vec![("An old custom".into(), 40)];
        let Some(first) = c.heirs.first() else {
            return vec![("Nobody is in line".into(), 5)];
        };
        out.push(("Claim of the first in line".into(), (first.claim - 50) / 2));
        if self.heir_age(first) < REGNAL_AGE {
            out.push(("The heir is a child".into(), -12));
        }
        if let Some(second) = c.heirs.get(1)
            && second.claim >= first.claim
            && b.has(Provision::RulingCrown)
        {
            out.push(("A rival with an equal claim".into(), -18));
        }
        out.push(("Respect for the crown".into(), (c.respect - 50) / 3));
        out.push((
            "Attachment to a monarchy".into(),
            (b.culture.value(CultureAxis::Crown) - 500) / 25,
        ));
        if b.has(Provision::ConstitutionalCrown) {
            out.push(("The law names the heir".into(), 25));
        }
        out.retain(|(_, v)| *v != 0);
        out
    }
    /// Give a new monarchy its dynasty, and take it from a former one.
    pub(in crate::strategy) fn refresh_crown(&mut self, id: &CountryId) {
        let day = self.day;
        let year = self.year();
        let crowned = self.charter(id).crowned();
        let known = known_crown(id).is_some();
        let draw = self.roll(&format!("dynasty:{}", id.0), 14);
        let b = self.charter_mut(id);
        if !crowned {
            b.crown = None;
        } else if b.crown.is_none() {
            let mut crown = Crown::opening(id);
            if !known {
                crown.house = "New dynasty".into();
                crown.born = year - 44 - draw;
                crown.heirs = vec![
                    Heir {
                        born: year - 15 - draw,
                        claim: 60,
                    },
                    Heir {
                        born: year - 12 - draw,
                        claim: 50,
                    },
                ];
            }
            crown.since = day;
            crown.respect = 45;
            b.crown = Some(crown);
        }
    }
    pub(in crate::strategy) fn crown_monthly(&mut self, content: &Content, id: &CountryId) {
        let Some(c) = self.crown(id).cloned() else {
            return;
        };
        let day = self.day;
        let age = self.year() - c.born;
        // Twelve draws a year, each with a twelfth of the yearly chance.
        if self.roll(&format!("monarch:{}", id.0), 12_000) < mortality(age) {
            self.pass_crown(content, id, "The monarch dies");
            return;
        }
        let gone: Vec<usize> = c
            .heirs
            .iter()
            .enumerate()
            .filter(|(i, h)| {
                self.roll(&format!("heir:{}:{i}", id.0), 12_000) < mortality(self.year() - h.born)
            })
            .map(|(i, _)| i)
            .collect();
        let birth = c.heirs.len() < 3 && self.roll(&format!("birth:{}", id.0), 100) < 2;
        let year = self.year();
        let approval = self.countries[id].approval;
        let ruling = self.charter(id).has(Provision::RulingCrown);
        let crown = self.charter_mut(id).crown.as_mut().expect("crown");
        for i in gone.into_iter().rev() {
            crown.heirs.remove(i);
        }
        if birth {
            crown.heirs.push(Heir {
                born: year,
                claim: 60,
            });
        }
        crown.regency_until.take_if(|d| *d <= day);
        // A ruling monarch is judged like a government, a ceremonial one hardly at all.
        let goal = if ruling { approval } else { 62 };
        if (day.units() / 30).is_multiple_of(3) {
            crown.respect = (crown.respect + (goal - crown.respect).signum()).clamp(0, 100);
        }
        if crown.disputed_until.take_if(|d| *d <= day).is_some() {
            self.settle_claims(id);
        }
    }
    /// The first in line takes the crown, with a regent for a child and a dispute if the
    /// claim is weak.
    pub(in crate::strategy) fn pass_crown(&mut self, content: &Content, id: &CountryId, why: &str) {
        let Some(c) = self.crown(id).cloned() else {
            return;
        };
        let safe: i32 = self
            .succession_reasons(id)
            .iter()
            .map(|(_, v)| v)
            .sum::<i32>()
            .clamp(5, 97);
        let day = self.day;
        let ruling = self.charter(id).has(Provision::RulingCrown);
        let place = super::super::views::name(content, id);
        let Some(next) = c.heirs.first() else {
            let year = self.year();
            let crown = self.charter_mut(id).crown.as_mut().expect("crown");
            crown.heirs.clear();
            crown.born = year - 40;
            crown.since = day;
            crown.respect = 35;
            let text = format!("{why} without an heir. A distant relative takes the crown.");
            self.group_remember(
                id,
                MemoryTopic::Legitimacy,
                -8,
                720,
                "An uncertain succession",
            );
            self.note_constitution(id, text.clone());
            self.record_politics(id, true, text);
            return;
        };
        let age = self.year() - next.born;
        let disputed = self.roll(&format!("succession:{}", id.0), 100) >= safe;
        let regency = (age < REGNAL_AGE)
            .then(|| CampaignDay::new(day.units() + (REGNAL_AGE - age) as u32 * 365));
        let crown = self.charter_mut(id).crown.as_mut().expect("crown");
        let heir = crown.heirs.remove(0);
        crown.born = heir.born;
        crown.since = day;
        crown.respect = (crown.respect * 2 / 3 + heir.claim / 4).clamp(10, 90);
        crown.regency_until = regency;
        crown.disputed_until = disputed.then(|| CampaignDay::new(day.units() + 120));
        let mut text = format!("{why}. The first in line, aged {age}, takes the crown.");
        if regency.is_some() {
            text += " A regent governs until the new monarch comes of age.";
        }
        if disputed {
            text += " A second claimant refuses to accept it.";
            self.group_remember(id, MemoryTopic::Legitimacy, -10, 540, "A disputed crown");
            if ruling {
                self.group_remember(id, MemoryTopic::Loyalty, -16, 540, "A disputed crown");
                self.group_remember(id, MemoryTopic::Unrest, 14, 365, "A disputed crown");
            }
        } else if ruling {
            let p = self.polity_mut(id);
            p.succession = (p.succession - 15).max(20);
        }
        self.note_constitution(id, text.clone());
        self.record_politics(id, true, text);
        self.world_politics(id, &format!("{place} has a new monarch."));
    }
    fn settle_claims(&mut self, id: &CountryId) {
        let p = self.polity(id);
        let odds = 45 + (p.loyalty - 50) / 2 + (p.legitimacy - 45) / 2;
        let holds = self.roll(&format!("claim:{}", id.0), 100) < odds.clamp(15, 92);
        let year = self.year();
        let text = if holds {
            "The rival claim to the crown collapses."
        } else {
            let crown = self.charter_mut(id).crown.as_mut().expect("crown");
            if crown.heirs.is_empty() {
                crown.born = year - 45;
            } else {
                crown.born = crown.heirs.remove(0).born;
            }
            crown.respect = (crown.respect - 15).max(5);
            crown.regency_until = None;
            self.group_remember(
                id,
                MemoryTopic::Loyalty,
                -10,
                540,
                "One monarch replaced another",
            );
            "The court turns to the rival claimant, who takes the crown."
        };
        self.note_constitution(id, text.into());
        self.record_politics(id, true, text.into());
    }
}
