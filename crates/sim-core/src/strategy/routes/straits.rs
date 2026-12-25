//! The narrow places of world shipping: who holds the shores, which rules bind them,
//! and what makes a passage dangerous.
//!
//! Positions, shores and treaties are facts with sources in docs/energy-and-routes.md.
//! Every number about danger, delay or blame is an AUTHORED GAME VALUE.
use super::*;

simple_enum!(
    /// Narrow places that ships cannot easily avoid.
    Strait {
        Hormuz => "Strait of Hormuz",
        Suez => "Suez Canal",
        BabElMandeb => "Bab el-Mandeb",
        Malacca => "Strait of Malacca",
        Turkish => "Turkish Straits",
        Danish => "Danish Straits",
        Gibraltar => "Strait of Gibraltar",
        Panama => "Panama Canal",
        Taiwan => "Taiwan Strait",
        GoodHope => "Cape of Good Hope",
    }
);
pub const STRAITS: usize = 10;

#[derive(Clone, Copy, Debug)]
pub struct StraitInfo {
    /// Longitude and latitude in tenths of a degree.
    pub at: [i32; 2],
    /// Countries on its shores; the first ones control the passage.
    pub shores: &'static [&'static str],
    /// A canal inside one country: it charges tolls and can simply be shut.
    pub canal: bool,
    /// Ports inside the passage, with the thousandths of sea trade that use them.
    pub ports: &'static [(&'static str, i64)],
    /// The rule that keeps it open, and where it is written.
    pub law: &'static str,
    /// Way round in the words of a pilot.
    pub detour: &'static str,
    /// Danger on an ordinary day in the opening year, from pirates and crowding.
    pub usual: i32,
}
impl Strait {
    pub fn index(self) -> usize {
        self as usize
    }
    pub fn info(self) -> &'static StraitInfo {
        &STRAIT_INFO[self as usize]
    }
    /// The Cape is open ocean: storms pass, but no government can shut it.
    pub fn can_close(self) -> bool {
        self != Self::GoodHope
    }
    /// The name inside a sentence.
    pub fn the(self) -> String {
        match self {
            Self::BabElMandeb => self.label().into(),
            _ => format!("the {}", self.label()),
        }
    }
    /// A treaty made for this one passage, broken by closing it in peacetime.
    pub fn own_treaty(self) -> bool {
        matches!(
            self,
            Self::Suez | Self::Panama | Self::Turkish | Self::Danish
        )
    }
}
#[rustfmt::skip]
static STRAIT_INFO: [StraitInfo; STRAITS] = [
    StraitInfo { at: [564, 265], shores: &["IRN", "OMN", "ARE"], canal: false, ports: &[],
        law: "Law of the Sea Convention, articles 38 and 44: ships in transit may not be stopped. Iran signed it and never ratified.",
        detour: "No way round by sea. Only pipelines to the Red Sea and the Mediterranean avoid it.", usual: 20 },
    StraitInfo { at: [324, 305], shores: &["EGY"], canal: true, ports: &[],
        law: "Constantinople Convention of 1888, article 1: open in war as in peace to every ship of every flag.",
        detour: "Round the Cape of Good Hope, about two weeks longer.", usual: 10 },
    StraitInfo { at: [433, 126], shores: &["YEM", "DJI", "ERI"], canal: false, ports: &[],
        law: "Law of the Sea Convention, articles 38 and 44: ships in transit may not be stopped.",
        detour: "Round the Cape of Good Hope, about two weeks longer.", usual: 50 },
    StraitInfo { at: [1010, 28], shores: &["MYS", "IDN", "SGP"], canal: false, ports: &[],
        law: "Law of the Sea Convention, articles 38 and 44: ships in transit may not be stopped.",
        detour: "Through the Sunda or Lombok straits, about three days longer.", usual: 80 },
    StraitInfo { at: [285, 408], shores: &["TUR"], canal: false, ports: &[("TUR", 450)],
        law: "Montreux Convention of 1936: merchant ships pass freely in peace (article 2). At war, Turkey may refuse its enemies (article 5).",
        detour: "No way round for the Black Sea. Only pipelines avoid it.", usual: 25 },
    StraitInfo { at: [110, 558], shores: &["DNK", "SWE"], canal: false, ports: &[("DNK", 300), ("SWE", 200)],
        law: "Copenhagen Convention of 1857: free passage for merchant ships, without tolls.",
        detour: "No way round for large ships. The Kiel Canal takes small ones.", usual: 5 },
    StraitInfo { at: [-55, 360], shores: &["ESP", "MAR", "GBR"], canal: false, ports: &[],
        law: "Law of the Sea Convention, articles 38 and 44: ships in transit may not be stopped.",
        detour: "Through Suez and round the Cape, weeks longer.", usual: 5 },
    StraitInfo { at: [-797, 91], shores: &["PAN"], canal: true, ports: &[],
        law: "Neutrality Treaty of 1977, article 2: open to the ships of all nations in peace and in war. Panama has run the canal since 31 December 1999.",
        detour: "Round South America or through Suez, two weeks longer or more.", usual: 10 },
    StraitInfo { at: [1195, 244], shores: &["CHN", "TWN"], canal: false, ports: &[("TWN", 700), ("CHN", 250)],
        law: "The middle of the strait is high sea: ships of all nations may pass.",
        detour: "East of Taiwan, about a day longer. Ports on the strait have no way round.", usual: 15 },
    StraitInfo { at: [185, -350], shores: &["ZAF"], canal: false, ports: &[],
        law: "Open sea. No government can close it.",
        detour: "This is the way round for Suez.", usual: 5 },
];

simple_enum!(
    /// What a government on the shore does to the passage.
    StraitMeasure {
        Search => "Stop and search",
        Close => "Close to all ships",
        Mine => "Lay mines",
    }
);
impl StraitMeasure {
    /// Danger it adds for ships without a pass.
    pub fn danger(self) -> i32 {
        match self {
            Self::Search => 260,
            Self::Close => 820,
            Self::Mine => 500,
        }
    }
    /// Infamy of ordering it in peacetime.
    pub fn infamy(self) -> i32 {
        match self {
            Self::Search => 3,
            Self::Close => 14,
            Self::Mine => 20,
        }
    }
    pub fn about(self) -> &'static str {
        match self {
            Self::Search => "Navy boards every ship. Trade slows and insurance costs rise.",
            Self::Close => {
                "Only ships with your permission pass. Foreign ships also avoid your own ports."
            }
            Self::Mine => {
                "Closes the passage for your own ships too. Mines remain until they are swept."
            }
        }
    }
}
simple_enum!(
    /// How a captain would describe the passage today.
    StraitLevel { Open => "Open", Threatened => "Threatened", Closed => "Closed" }
);
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StraitClosure {
    pub by: CountryId,
    pub measure: StraitMeasure,
    pub since: CampaignDay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct StraitBar {
    pub by: CountryId,
    pub against: CountryId,
    pub since: CampaignDay,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct StraitState {
    /// Danger and obstruction, 0 through 1000. It follows its causes over weeks.
    pub grip: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closure: Option<StraitClosure>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bars: Vec<StraitBar>,
    /// Mines still in the water, 0 through 1000.
    #[serde(default)]
    pub mines: i32,
    /// Danger from pirates. It rises and falls slowly.
    #[serde(default)]
    pub piracy: i32,
    /// A wreck blocks the way until this day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wreck: Option<CampaignDay>,
    /// Paid leave to pass, with its last day.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub passes: BTreeMap<CountryId, CampaignDay>,
    /// Navies that escort their own ships.
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub escorts: std::collections::BTreeSet<CountryId>,
    /// Navies sweeping mines.
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub sweepers: std::collections::BTreeSet<CountryId>,
    /// The level last reported to the player.
    #[serde(default)]
    pub told: i32,
}
/// Grip at which captains call the passage threatened, and closed.
pub const STRAIT_THREATENED: i32 = 150;
pub const STRAIT_CLOSED: i32 = 600;
impl StraitState {
    pub fn level(&self) -> StraitLevel {
        match self.grip {
            STRAIT_CLOSED.. => StraitLevel::Closed,
            STRAIT_THREATENED.. => StraitLevel::Threatened,
            _ => StraitLevel::Open,
        }
    }
}

impl World {
    /// The government that decides about a passage today: the power on its shore, the
    /// one that occupies it, or the one a small shore state follows in everything.
    pub fn strait_keeper(&self, strait: Strait) -> Option<CountryId> {
        self.strait_keepers(strait).into_iter().next()
    }
    /// Every government able to shut a passage, the strongest claim first.
    pub fn strait_keepers(&self, strait: Strait) -> Vec<CountryId> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        if !strait.can_close() {
            return vec![];
        }
        let mut out: Vec<CountryId> = vec![];
        let shores = strait.info().shores;
        // One ally across the water is not enough to shut a passage between two shores.
        for code in shores.iter().take(if strait.info().canal { 1 } else { 3 }) {
            let id = CountryId((*code).into());
            let keeper = if state.nations.contains_key(&id) {
                Some(id)
            } else if let Some((owner, _)) = self.holder_of(code) {
                Some(owner)
            } else {
                state.minors.get(*code).and_then(|m| {
                    let owner = m.sphere.clone()?;
                    (m.influence.get(&owner).copied().unwrap_or(0) >= 80).then_some(owner)
                })
            };
            if let Some(k) = keeper
                && !out.contains(&k)
            {
                out.push(k);
            }
        }
        out
    }
    pub fn strait(&self, strait: Strait) -> Option<&StraitState> {
        self.strategy
            .as_ref()
            .and_then(|s| s.routes.straits.get(strait.index()))
    }
    /// Everything that endangers a passage today, with its number. The sum is where the
    /// danger is heading.
    pub fn strait_causes(&self, content: &Content, strait: Strait) -> Vec<(String, i32)> {
        use crate::strategy::views::{name, target_name};
        let (Some(state), Some(s)) = (&self.strategy, self.strait(strait)) else {
            return vec![];
        };
        let info = strait.info();
        let mut out = vec![];
        let mut add = |label: String, v: i32| {
            if v > 0 {
                out.push((label, v));
            }
        };
        add("Heavy traffic".into(), info.usual / 2);
        if let Some(c) = &s.closure {
            let who = name(content, &c.by);
            match c.measure {
                StraitMeasure::Search => {
                    add(
                        format!("{who} stops and searches ships"),
                        c.measure.danger(),
                    );
                }
                StraitMeasure::Close => {
                    add(format!("{who} has closed the passage"), c.measure.danger());
                }
                StraitMeasure::Mine => {
                    add(format!("{who} guards a minefield"), 260);
                }
            }
        }
        add("Mines in the water".into(), s.mines * 7 / 10);
        if s.wreck.is_some_and(|d| d > self.day) {
            add(
                "A wreck in the channel".into(),
                if info.canal { 700 } else { 160 },
            );
        }
        add("Pirates".into(), s.piracy);
        for (i, code) in info.shores.iter().enumerate() {
            let id = CountryId((*code).into());
            let place = target_name(content, code);
            let weight = if i == 0 { 1 } else { 2 };
            if state.nations.contains_key(&id) {
                if state.wars_of(&id).next().is_some() {
                    add(
                        format!("{place} is at war"),
                        self.shore_war(strait, &id) / weight,
                    );
                }
                if self
                    .rebel_provinces()
                    .keys()
                    .any(|p| state.province_holder(p) == Some(code))
                {
                    add(format!("Rebels hold land in {place}"), 60 / weight);
                }
            } else if let Some(m) = state.minors.get(*code) {
                add(
                    format!("Disorder in {place}"),
                    (28 - m.stability).max(0) * 5 / weight,
                );
            }
        }
        if strait == Strait::Taiwan
            && let Some(f) = state.statecraft.flashpoint(FlashpointId::Taiwan)
        {
            add(
                "Warships in the Taiwan dispute".into(),
                (f.heat - 55).max(0) * 9,
            );
        }
        if strait == Strait::Hormuz
            && let Some(f) = state.statecraft.flashpoint(FlashpointId::Gulf)
        {
            add("Warships in the Gulf".into(), (f.heat - 65).max(0) * 6);
        }
        out
    }
    /// Danger from a war on the shore: more when fleets meet there.
    fn shore_war(&self, strait: Strait, shore: &CountryId) -> i32 {
        let blockade = self.blockaded(shore).map_or(0, |(_, control)| control * 2);
        // A country with many coasts fights elsewhere.
        let near = match (strait, shore.0.as_str()) {
            (Strait::Gibraltar, "GBR" | "ESP") => 60,
            (Strait::Taiwan, "CHN") => 160,
            _ => 240,
        };
        near + blockade.clamp(0, 200)
    }
    /// Danger for the ships of one country: passes and escorts help, a ban does not.
    pub fn strait_grip_for(&self, strait: Strait, id: &CountryId) -> i32 {
        let Some(s) = self.strait(strait) else {
            return 0;
        };
        if s.bars.iter().any(|b| &b.against == id) {
            return s.grip.max(950);
        }
        let mut grip = s.grip;
        let decided = s.closure.as_ref().map_or(0, |c| match c.measure {
            StraitMeasure::Mine => 260,
            m => m.danger(),
        });
        if s.passes.get(id).is_some_and(|d| *d > self.day) {
            grip -= decided * 9 / 10;
        } else if s.closure.as_ref().is_some_and(|c| &c.by == id) {
            // Half of its own trade sails under foreign flags, which stay away.
            grip -= decided * 45 / 100;
        }
        if s.escorts.contains(id) {
            // Escorts keep pirates and gunboats off. They cannot open a canal.
            let help = if strait.info().canal { 15 } else { 45 };
            grip = grip * (100 - help) / 100;
        }
        grip.clamp(0, 1000)
    }
    pub(super) fn straits_daily(&mut self, content: &Content) {
        for strait in Strait::ALL {
            let i = strait.index();
            let causes = self.strait_causes(content, *strait);
            let target = causes.iter().map(|(_, v)| v).sum::<i32>().min(1000);
            let day = self.day;
            let keepers = self.strait_keepers(*strait);
            let at_sea = self.st().routes.straits[i].sweepers.len().min(4) as i32;
            let s = &mut self.st_mut().routes.straits[i];
            let gap = target - s.grip;
            // Three weeks until captains stay away; a month or more until they trust it.
            s.grip += if gap > 0 {
                (gap / 21 + 1).min(gap)
            } else {
                (gap / 32 - 1).max(gap)
            };
            s.mines = (s.mines - 1 - 7 * at_sea).max(0);
            if s.mines == 0 {
                s.sweepers.clear();
            }
            if s.wreck.is_some_and(|d| d <= day) {
                s.wreck = None;
            }
            s.passes.retain(|_, until| *until > day);
            // A government that lost the shore lost the say.
            if s.closure.as_ref().is_some_and(|c| !keepers.contains(&c.by)) {
                s.closure = None;
            }
            s.bars.retain(|b| keepers.contains(&b.by));
        }
        self.tell_straits(content);
    }
    /// News when a passage changes its state for everyone.
    fn tell_straits(&mut self, content: &Content) {
        for strait in Strait::ALL {
            let i = strait.index();
            let s = &self.st().routes.straits[i];
            let level = s.level() as i32;
            let told = s.told;
            // Fifty points of margin keep the news from flickering.
            let settled = match level {
                0 => s.grip < STRAIT_THREATENED - 30,
                1 if told == 2 => s.grip < STRAIT_CLOSED - 50,
                _ => true,
            };
            if level == told || !settled {
                continue;
            }
            self.st_mut().routes.straits[i].told = level;
            let why = self
                .strait_causes(content, *strait)
                .into_iter()
                .max_by_key(|(_, v)| *v)
                .map_or(String::new(), |(t, _)| format!(" {t}."));
            let place = strait.the();
            let text = match level {
                0 => format!("Ships pass {place} safely again."),
                1 if told == 2 => {
                    format!("The first ships are back in {place}. It is still dangerous.")
                }
                1 => format!("Shipping through {place} is threatened.{why}"),
                _ => format!("{} is closed to trade.{why}", capital_first(&place)),
            };
            let player = self.player.clone();
            let mine = self.st().routes.reliance(&player, *strait) >= 80;
            self.event(&player, mine && level > told, text);
        }
    }
    pub(super) fn straits_monthly(&mut self, content: &Content) {
        let mut wrecked = vec![];
        for strait in Strait::ALL.iter().filter(|s| s.can_close()) {
            let i = strait.index();
            let info = strait.info();
            // Pirates thrive where the shore states are weak.
            let calm: i32 = info
                .shores
                .iter()
                .map(|c| self.st().minors.get(*c).map_or(55, |m| m.stability))
                .min()
                .unwrap_or(55);
            let escorts = self.st().routes.straits[i].escorts.len() as i32;
            let goal = (info.usual + (35 - calm).max(0) * 5 - escorts * 40).clamp(0, 260);
            let gust = self.roll(&format!("pirates:{}", strait.label()), 31) - 15;
            let wreck = self.roll(&format!("wreck:{}", strait.label()), 1000)
                < if info.canal { 3 } else { 1 };
            let days = 8 + self.roll(&format!("wreck-days:{}", strait.label()), 30) as u32;
            let until = CampaignDay::new(self.day.units() + days);
            let s = &mut self.st_mut().routes.straits[i];
            s.piracy = (s.piracy + (goal - s.piracy) / 8 + gust * info.usual / 80).clamp(0, 300);
            if wreck && s.wreck.is_none() {
                s.wreck = Some(until);
                wrecked.push(*strait);
            }
        }
        for strait in wrecked {
            let player = self.player.clone();
            self.event(
                &player,
                false,
                format!(
                    "A large ship has run aground in {}. Tugs are on the way.",
                    strait.the()
                ),
            );
        }
        self.strait_costs(content);
    }
    /// Escorts, minesweepers and lost tolls are paid every month.
    fn strait_costs(&mut self, content: &Content) {
        for strait in Strait::ALL {
            let s = self.st().routes.straits[strait.index()].clone();
            for id in &s.escorts {
                let cost = self.escort_cost(content, id);
                self.strategy_spend(id, Account::External, cost, "Escorts for shipping", false);
            }
            for id in &s.sweepers {
                let cost = self.escort_cost(content, id);
                self.strategy_spend(id, Account::External, cost, "Clearing mines", false);
            }
            if strait.info().canal && s.grip >= STRAIT_THREATENED {
                let owner = CountryId(strait.info().shores[0].into());
                if self.st().nations.contains_key(&owner) {
                    let lost = self.canal_tolls(content, *strait) / 12 * i64::from(s.grip) / 1000;
                    self.strategy_spend(&owner, Account::External, lost, "Lost canal tolls", false);
                }
            }
            // Closing a sea lane is a grievance for as long as it lasts.
            for by in s
                .closure
                .iter()
                .map(|c| &c.by)
                .chain(s.bars.iter().map(|b| &b.by))
            {
                let hurt: Vec<CountryId> = self
                    .st()
                    .nations
                    .keys()
                    .filter(|id| {
                        *id != by
                            && self.st().routes.reliance(id, *strait) >= 60
                            && (s.closure.is_some() || s.bars.iter().any(|b| &b.against == *id))
                            && !s.passes.contains_key(*id)
                    })
                    .cloned()
                    .collect();
                for id in hurt {
                    self.st_mut().shift_opinion(by, &id, -2);
                }
            }
        }
    }
    /// A month of warships at sea, in millions.
    pub(super) fn escort_cost(&self, content: &Content, id: &CountryId) -> i64 {
        self.money_of(content, id, 4)
    }
    /// A year of canal tolls for the country that owns it, in millions.
    pub fn canal_tolls(&self, content: &Content, strait: Strait) -> i64 {
        let owner = CountryId(strait.info().shores[0].into());
        if !strait.info().canal || !self.st().nations.contains_key(&owner) {
            return 0;
        }
        self.money_of(content, &owner, 1_500)
    }
}
pub(super) fn capital_first(text: &str) -> String {
    let mut c = text.chars();
    c.next().map_or(String::new(), |f| {
        f.to_uppercase().collect::<String>() + c.as_str()
    })
}
