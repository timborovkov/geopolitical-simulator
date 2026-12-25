//! Epidemics: what a disease is like, whom it has reached, and the rules of daily life
//! that slow it. Every disease comes from nature and from the campaign seed.
use super::super::views::{bps, money_text};
use super::*;

/// Everybody, on the scale in which the sick are counted: thousand-millionths.
pub const EVERYBODY: i64 = 1_000_000_000;
simple_enum!(
    /// How a disease passes from one person to the next.
    Spreads { Air => "Through the air", Water => "Through dirty water", Touch => "Through close contact" }
);
simple_enum!(
    /// Rules of daily life during an epidemic.
    Curb {
        None => "No rules",
        Advice => "Advice and testing",
        Restrict => "Restrictions",
        Lockdown => "Lockdown",
    }
);
#[allow(clippy::derivable_impls)] // The macro that lists the rules has no place for it.
impl Default for Curb {
    fn default() -> Self {
        Self::None
    }
}
impl Curb {
    /// Percent of contacts that remain.
    pub(super) fn contacts(self) -> i64 {
        [100, 86, 64, 40][self as usize]
    }
    /// Percent of travellers from abroad who still come.
    pub(super) fn doors(self) -> i64 {
        [100, 90, 35, 12][self as usize]
    }
    /// Income in hundredths of a percent of output a year, and percent of production.
    pub(super) fn price(self) -> (i32, i32) {
        [(0, 0), (-3, 0), (-45, -3), (-140, -9)][self as usize]
    }
    /// Public mood.
    fn mood(self) -> i32 {
        [0, 0, -2, -5][self as usize]
    }
    pub fn about(self) -> &'static str {
        match self {
            Self::None => "Life goes on as usual.",
            Self::Advice => "Testing, masks and staying at home when ill.",
            Self::Restrict => {
                "Large meetings are banned, some schools and all borders have controls."
            }
            Self::Lockdown => "People stay at home, and only necessary work goes on.",
        }
    }
}
/// The state of a disease in one province, in thousand-millionths of its people.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Sickness {
    /// Caught it this week.
    pub now: i64,
    /// Have had it and are immune.
    pub had: i64,
}
/// The epidemic in one country.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct FeverLand {
    pub since: CampaignDay,
    pub dead: i64,
    /// Deaths in the last week.
    #[serde(default, skip_serializing_if = "none")]
    pub week: i64,
    /// The government knows about it.
    #[serde(default)]
    pub known: bool,
    /// The government knows and tells nobody.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    /// Thousandths of the people who have been vaccinated.
    #[serde(default, skip_serializing_if = "still")]
    pub jabs: i32,
    /// Largest number of people ill in one week, per million.
    #[serde(default, skip_serializing_if = "still")]
    pub peak: i32,
    /// The government has been asked what to do about full hospitals.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub asked: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Outbreak {
    pub id: u64,
    pub name: String,
    pub way: Spreads,
    /// People that one patient infects where nobody is immune, in hundredths.
    pub catching: i64,
    /// Deaths per million patients at average care.
    pub deadly: i64,
    pub home: String,
    pub began: CampaignDay,
    /// The day the world was told.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub told: Option<CampaignDay>,
    /// Progress towards a vaccine, 0 to 1000.
    #[serde(default, skip_serializing_if = "still")]
    pub vaccine: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub over: Option<CampaignDay>,
    /// Provinces the disease has reached.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sick: BTreeMap<String, Sickness>,
    /// Countries it has reached, by the code of whoever governs them.
    pub lands: BTreeMap<String, FeverLand>,
}
impl Outbreak {
    pub fn dead(&self) -> i64 {
        self.lands.values().map(|l| l.dead).sum()
    }
    /// Countries where it spread among the people, not only among a few travellers.
    pub fn struck(&self) -> usize {
        self.lands.values().filter(|l| l.peak >= 20).count()
    }
    /// Countries it has reached and that know of it.
    pub fn known_in(&self) -> usize {
        self.lands.values().filter(|l| l.known).count()
    }
    /// A word for its reach.
    pub fn reach(&self) -> &'static str {
        match self.struck() {
            0 | 1 => "Outbreak",
            2..=14 => "Epidemic",
            _ => "Pandemic",
        }
    }
    pub fn catching_word(&self) -> &'static str {
        match self.catching {
            ..=110 => "Spreads slowly",
            111..=180 => "Spreads steadily",
            181..=280 => "Spreads fast",
            _ => "Spreads very fast",
        }
    }
    pub fn deadly_word(&self) -> &'static str {
        match self.deadly {
            ..=1000 => "Rarely fatal",
            1001..=10_000 => "Dangerous to the old and weak",
            10_001..=100_000 => "Often fatal",
            _ => "Kills many of those who catch it",
        }
    }
}
/// A name after the place and the kind of illness; no real disease is meant.
pub(super) fn fever_name(place: &str, way: Spreads, n: u64) -> String {
    let kind = match way {
        Spreads::Air => ["fever", "influenza", "lung fever"],
        Spreads::Water => ["cholera", "dysentery", "typhoid"],
        Spreads::Touch => ["fever", "pox", "blood fever"],
    };
    format!("{place} {}", kind[(n % 3) as usize])
}
impl World {
    /// What a set of rules does, for the person who signs them.
    pub(super) fn curb_lines(&self, content: &Content, id: &CountryId, curb: Curb) -> Vec<String> {
        let mut out = vec![curb.about().to_string()];
        out.push(format!(
            "People meet {}% less",
            100 - (curb.contacts() + self.curb_leak(id, curb))
        ));
        let (income, production) = curb.price();
        if income != 0 {
            out.push(format!(
                "Income −{} a year, production −{}%",
                money_text(bps(content, id, -income)),
                -production
            ));
        }
        if curb >= Curb::Restrict {
            out.push("Patience runs out after about five months".into());
        }
        out
    }
    /// Percent of contacts that go on in spite of the rules.
    pub(super) fn curb_leak(&self, id: &CountryId, curb: Curb) -> i64 {
        let obeyed = i64::from(self.protection_grip(id));
        let weary = i64::from((self.protection(id).weary - 4).clamp(0, 12)) * 2;
        ((100 - curb.contacts()) * (100 - obeyed) / 200 + weary).min(100 - curb.contacts())
    }
    pub(super) fn set_curb(&mut self, id: &CountryId, curb: Curb) {
        let p = self.protection_mut(id);
        p.curb = curb;
        if curb < Curb::Restrict {
            p.weary = 0;
        }
        self.curb_bills(id);
        self.event(
            id,
            false,
            format!(
                "Rules against the epidemic: {}.",
                curb.label().to_lowercase()
            ),
        );
    }
    /// What rules and sickness cost while they last.
    pub(super) fn curb_bills(&mut self, id: &CountryId) {
        let Some(p) = self.st().shocks.nations.get(id) else {
            return;
        };
        let (curb, weary) = (p.curb, p.weary);
        // People ill or caring for others, and trade that avoids a country with an
        // outbreak it has reported.
        let (mut ill, mut shunned) = (0, 0);
        for o in self
            .st()
            .shocks
            .outbreaks
            .iter()
            .filter(|o| o.over.is_none())
        {
            let Some(l) = o.lands.get(&id.0).filter(|l| l.known) else {
                continue;
            };
            ill += self.sick_share(o, &id.0) / 1_000_000;
            if !l.hidden && l.week > 0 && o.lands.len() < 15 {
                shunned += if o.deadly >= 3000 { 12 } else { 5 };
            }
        }
        let (income, production) = curb.price();
        let sick = (ill / 8).min(12) as i32;
        let worn = if curb >= Curb::Restrict {
            (weary - 4).clamp(0, 10)
        } else {
            0
        };
        let n = self.nation_mut(id);
        let source = "Epidemic";
        n.set_modifier(
            source,
            EffectKind::Income,
            income - sick * 6 - shunned.min(30),
        );
        n.set_modifier(source, EffectKind::Production, production - sick);
        n.set_modifier(source, EffectKind::PublicMood, curb.mood() - worn);
    }
    /// Thousand-millionths of a country's people who caught a disease this week.
    pub fn sick_share(&self, o: &Outbreak, holder: &str) -> i64 {
        let (mut ill, mut all) = (0_i128, 0_i128);
        for (id, _) in self.st().provinces_of(holder) {
            let people = i128::from(self.shock_people(id));
            all += people;
            if let Some(s) = o.sick.get(id) {
                ill += people * i128::from(s.now);
            }
        }
        (ill / all.max(1)) as i64
    }
}
