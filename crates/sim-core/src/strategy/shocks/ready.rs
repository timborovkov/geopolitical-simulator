//! Protection built up before anything happens, what it costs, and the standing rules a
//! government keeps against epidemics and emissions.
use super::super::views::{bps, money_text};
use super::*;
use std::collections::BTreeSet;
use std::sync::OnceLock;

simple_enum!(
    /// One kind of protection, paid for every year and built up over many.
    Safeguard {
        Codes => "Building rules",
        Warning => "Warning systems",
        Dykes => "Dykes and drainage",
        Stores => "Food stores and irrigation",
        Rescue => "Disaster service",
        Clinics => "Epidemic control",
    }
);
pub const SAFEGUARDS: usize = 6;
pub const GUARD_LEVELS: u8 = 3;
/// Words for a level of protection.
pub const GUARD_WORDS: [&str; 4] = ["None", "Basic", "Good", "High"];
impl Safeguard {
    /// Yearly cost of each level in hundredths of a percent of output.
    pub fn cost(self) -> i32 {
        [2, 1, 4, 3, 2, 2][self as usize]
    }
    /// Years from nothing to full protection.
    pub fn years(self) -> i32 {
        [15, 3, 8, 4, 4, 4][self as usize]
    }
    pub fn about(self) -> &'static str {
        match self {
            Self::Codes => {
                "Houses, schools and bridges stand up to earthquakes and storms. Only new and rebuilt buildings follow the rules, so it takes long."
            }
            Self::Warning => {
                "Forecasts, sirens and evacuation plans. They save lives in storms, tsunamis, heat and eruptions, and few buildings."
            }
            Self::Dykes => "Keep rivers and the sea out.",
            Self::Stores => {
                "Grain in store and water for dry fields. Stores are used up in a drought and have to be refilled."
            }
            Self::Rescue => {
                "Trained people and equipment. They save lives in every disaster and speed up repairs."
            }
            Self::Clinics => {
                "Laboratories, reporting duties and contact tracing. They find an outbreak early and can stop a small one."
            }
        }
    }
    /// What people say when it was missing.
    pub(super) fn failed(self) -> &'static str {
        match self {
            Self::Codes => "Too many buildings fell that should have stood.",
            Self::Warning => "Nobody was warned in time.",
            Self::Dykes => "The dykes were too low or did not exist.",
            Self::Stores => "The stores were empty.",
            Self::Rescue => "Rescuers came late and without equipment.",
            Self::Clinics => "Nobody noticed the illness for weeks.",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Self::Codes => "buildings",
            Self::Warning => "bell",
            Self::Dykes => "waves",
            Self::Stores => "grains",
            Self::Rescue => "shield",
            Self::Clinics => "medic",
        }
    }
}
/// Protection and standing rules of one government.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Protection {
    /// What is paid for, 0 to 3.
    pub level: [u8; SAFEGUARDS],
    /// What stands, 0 to 1000.
    pub built: [i32; SAFEGUARDS],
    /// What the ordinary budget already paid for at the start.
    pub opening: [u8; SAFEGUARDS],
    /// Thousandths of the harvest missing today.
    #[serde(default, skip_serializing_if = "naught")]
    pub harvest: i32,
    #[serde(default)]
    pub curb: Curb,
    /// Months without a break under restrictions or a lockdown.
    #[serde(default, skip_serializing_if = "naught")]
    pub weary: i32,
    /// Carbon policy, 0 to 3, and emissions already avoided in thousandths.
    #[serde(default)]
    pub carbon: u8,
    #[serde(default, skip_serializing_if = "naught")]
    pub abated: i32,
    /// Vaccines and results are shared with every country.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shares: bool,
}
fn naught(v: &i32) -> bool {
    *v == 0
}
impl Protection {
    pub(super) fn sound(&self) -> bool {
        self.level
            .iter()
            .chain(&self.opening)
            .all(|v| *v <= GUARD_LEVELS)
            && self.built.iter().all(|v| (0..=1000).contains(v))
            && (0..=1000).contains(&self.harvest)
            && (0..=1000).contains(&self.abated)
            && self.carbon <= 3
            && self.weary >= 0
    }
    /// What a level leads to in the long run.
    fn goal(level: u8) -> i32 {
        i32::from(level) * 1000 / i32::from(GUARD_LEVELS)
    }
}
/// Orders about disasters, epidemics and the climate.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ShockOrder {
    /// Pay for more or less of one kind of protection.
    Protect {
        what: Safeguard,
        level: u8,
    },
    /// Send money and rescue teams to another country.
    SendRelief {
        disaster: u64,
    },
    /// Rules of daily life during an epidemic.
    SetCurb {
        curb: Curb,
    },
    /// Share vaccines and results with every country, or keep them.
    ShareVaccines {
        share: bool,
    },
    /// Tell the world about an outbreak that has been kept quiet.
    Disclose {
        outbreak: u64,
    },
    Carbon {
        level: u8,
    },
}
/// Protection a country opens with, worked out once for every country of the map.
fn opening_levels(code: &str) -> [u8; SAFEGUARDS] {
    static KNOWN: OnceLock<BTreeMap<&str, [u8; SAFEGUARDS]>> = OnceLock::new();
    let known = KNOWN.get_or_init(|| {
        let codes: BTreeSet<&str> = (province_profiles().iter())
            .map(|p| p.country.0.as_str())
            .collect();
        codes.into_iter().map(|c| (c, estimate_levels(c))).collect()
    });
    (known.get(code).copied()).unwrap_or_else(|| estimate_levels(code))
}
/// Authored estimates from income and risk, with a few countries known for one kind.
fn estimate_levels(code: &str) -> [u8; SAFEGUARDS] {
    let income = land_facts(code).map_or(5000, |f| f.income);
    let rich: i32 = match income {
        ..2500 => 0,
        2500..9000 => 1,
        9000..22_000 => 2,
        _ => 3,
    };
    let mut risk = [0; SAFEGUARDS];
    let places: Vec<&str> = (province_profiles().iter())
        .filter(|p| p.country.0 == code)
        .map(|p| p.id.as_str())
        .collect();
    let places = if places.is_empty() {
        vec![code]
    } else {
        places
    };
    for id in &places {
        let e = exposure_of(id);
        for hazard in Hazard::ALL {
            let r = &mut risk[main_safeguard(*hazard) as usize];
            *r = (*r).max(e.grade(*hazard));
        }
    }
    let mut out: [u8; SAFEGUARDS] = std::array::from_fn(|i| {
        let known = match Safeguard::ALL[i] {
            Safeguard::Rescue | Safeguard::Clinics => 0,
            _ => match risk[i] {
                0 | 1 => -1,
                2 | 3 => 0,
                _ => 1,
            },
        };
        (rich + known - i32::from(rich == 0 && known > 0)).clamp(0, 3) as u8
    });
    match code {
        "NLD" => out[Safeguard::Dykes as usize] = 3,
        "CUB" => {
            out[Safeguard::Warning as usize] = 3;
            out[Safeguard::Clinics as usize] = 3;
        }
        "IND" | "CHN" => out[Safeguard::Stores as usize] = 2,
        "BGD" => out[Safeguard::Warning as usize] = 1,
        _ => {}
    }
    out
}
impl World {
    /// Protection and standing rules of a government, from the opening table unless it
    /// has changed anything.
    pub fn protection(&self, id: &CountryId) -> Protection {
        self.st()
            .shocks
            .nations
            .get(id)
            .cloned()
            .unwrap_or_else(|| {
                let opening = opening_levels(&id.0);
                Protection {
                    level: opening,
                    built: opening.map(|v| Protection::goal(v) * 9 / 10),
                    opening,
                    harvest: 0,
                    curb: Curb::None,
                    weary: 0,
                    carbon: 0,
                    abated: 0,
                    shares: false,
                }
            })
    }
    pub(super) fn protection_mut(&mut self, id: &CountryId) -> &mut Protection {
        if !self.st().shocks.nations.contains_key(id) {
            let opened = self.protection(id);
            self.st_mut().shocks.nations.insert(id.clone(), opened);
        }
        self.st_mut()
            .shocks
            .nations
            .get_mut(id)
            .expect("just opened")
    }
    /// Percent of what is paid for that arrives: offices, officials and honesty.
    pub fn protection_grip(&self, id: &CountryId) -> i32 {
        let grip: i32 = self.state_grip(id).iter().map(|(_, v)| v).sum();
        if grip == 0 {
            80
        } else {
            (grip + 10).clamp(25, 100)
        }
    }
    /// Protection that works, 0 to 1000, in a full country or a smaller state.
    pub fn protection_of(&self, holder: &str, what: Safeguard) -> i32 {
        let id = CountryId(holder.into());
        if self.is_power(holder) {
            let built = match self.st().shocks.nations.get(&id) {
                Some(p) => p.built[what as usize],
                None => Protection::goal(opening_levels(holder)[what as usize]) * 9 / 10,
            };
            return built * self.protection_grip(&id) / 100;
        }
        let calm = self.st().minors.get(holder).map_or(50, |m| m.stability);
        Protection::goal(opening_levels(holder)[what as usize]) * 9 / 10
            * (calm + 25).clamp(25, 100)
            / 100
    }
    /// Yearly cost beyond what the budget paid at the start, in hundredths of a percent.
    pub fn protection_cost(&self, id: &CountryId) -> i32 {
        let p = self.protection(id);
        (Safeguard::ALL.iter())
            .map(|s| {
                let i = *s as usize;
                (i32::from(p.level[i]) - i32::from(p.opening[i])) * s.cost()
            })
            .sum()
    }
    /// What a level of one protection costs a year, whoever began to pay for it.
    pub fn guard_price(
        &self,
        content: &Content,
        id: &CountryId,
        what: Safeguard,
        level: u8,
    ) -> i64 {
        bps(content, id, i32::from(level) * what.cost())
    }
    pub(super) fn protection_monthly(&mut self, id: &CountryId) {
        if !self.st().shocks.nations.contains_key(id) {
            return;
        }
        let p = self.protection_mut(id);
        for s in Safeguard::ALL {
            let i = *s as usize;
            let goal = Protection::goal(p.level[i]);
            let step = 1000 / (s.years() * 12) + 1;
            // What exists wears out more slowly than it was built.
            p.built[i] += (goal - p.built[i]).clamp(-(step / 2).max(1), step);
        }
    }
    /// Everything that costs or earns income because of this system.
    pub(super) fn shock_bills(&mut self, id: &CountryId) {
        let protection = -self.protection_cost(id);
        let carbon = -CARBON_COST[usize::from(self.carbon_level(id))];
        let n = self.nation_mut(id);
        n.set_modifier(
            "Protection against disasters",
            EffectKind::Income,
            protection,
        );
        n.set_modifier("Carbon policy", EffectKind::Income, carbon);
    }
    pub(in crate::strategy) fn shock_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &ShockOrder,
    ) -> Result<Quote, String> {
        let mut q = Quote::default();
        let p = self.protection(actor);
        let yearly = |v: i32| {
            let sign = if v < 0 { "−" } else { "+" };
            format!("{sign}{} a year", money_text(bps(content, actor, v.abs())))
        };
        match order {
            ShockOrder::Protect { what, level } => {
                let now = p.level[*what as usize];
                if *level > GUARD_LEVELS {
                    return Err("Unknown level.".into());
                }
                if *level == now {
                    return Err("That level is already paid for.".into());
                }
                let steps = i32::from(*level) - i32::from(now);
                q.influence = if steps > 0 { 5 } else { 3 };
                if steps > 0 {
                    q.cash.0 = bps(content, actor, steps * what.cost()).max(1);
                }
                q.lines
                    .push(format!("Income {}", yearly(-steps * what.cost())));
                if steps > 0 {
                    let months = 12 * what.years() * steps / i32::from(GUARD_LEVELS);
                    q.lines.push(format!(
                        "{} grows over about {}",
                        what.label(),
                        if months < 24 {
                            format!("{months} months")
                        } else {
                            format!("{} years", months / 12)
                        }
                    ));
                    let grip = self.protection_grip(actor);
                    if grip < 90 {
                        q.lines.push(format!(
                            "Your officials deliver {grip}% of it; a stronger and more honest state would deliver more"
                        ));
                    }
                } else {
                    q.lines
                        .push(format!("{} wears out over the years", what.label()));
                }
            }
            ShockOrder::SendRelief { disaster } => {
                let d = (self.st().shocks.disaster(*disaster)).ok_or("That disaster is over.")?;
                self.relief_open(actor, d)?;
                q.cash.0 = self.relief_gift(content, actor, d);
                q.lines = self.relief_lines(content, actor, d);
            }
            ShockOrder::SetCurb { curb } => {
                if *curb == p.curb {
                    return Err("Those rules are already in force.".into());
                }
                q.influence = if *curb > p.curb { 5 } else { 0 };
                q.lines = self.curb_lines(content, actor, *curb);
            }
            ShockOrder::ShareVaccines { share } => {
                if *share == p.shares {
                    return Err("That is already the policy.".into());
                }
                q.lines.push(if *share {
                    "Vaccines are found a little sooner and reach poor countries faster".into()
                } else {
                    "Your own people come first; other governments resent it".into()
                });
            }
            ShockOrder::Disclose { outbreak } => {
                let o = (self.st().shocks.outbreak(*outbreak)).ok_or("That outbreak is over.")?;
                if !o.lands.get(&actor.0).is_some_and(|l| l.hidden) {
                    return Err("You are not hiding this outbreak.".into());
                }
                q.lines
                    .push("Other countries are warned and can help".into());
                q.lines
                    .push("−2 legitimacy: people learn that it was kept from them".into());
            }
            ShockOrder::Carbon { level } => {
                if *level > 3 {
                    return Err("Unknown level.".into());
                }
                if *level == p.carbon {
                    return Err("That is already the policy.".into());
                }
                if *level < self.carbon_floor(actor) {
                    return Err("The climate treaty binds you to at least the first level.".into());
                }
                q.influence = 10;
                let i = usize::from(*level);
                q.lines.push(format!(
                    "Income {}",
                    yearly(CARBON_COST[usize::from(p.carbon)] - CARBON_COST[i])
                ));
                q.lines.push(format!(
                    "Emissions fall by {}% over about fifteen years",
                    CARBON_CUT[i] / 10
                ));
                q.lines.push(if *level > p.carbon {
                    "Business resents it".into()
                } else {
                    "Business welcomes it".into()
                });
            }
        }
        Ok(q)
    }
    pub(in crate::strategy) fn shock_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &ShockOrder,
        quote: &Quote,
    ) -> Result<(), String> {
        match order {
            ShockOrder::Protect { what, level } => {
                if quote.cash.0 > 0 {
                    self.strategy_spend(id, Account::Firms, quote.cash.0, what.label(), true);
                }
                self.protection_mut(id).level[*what as usize] = *level;
                self.shock_bills(id);
                self.event(
                    id,
                    false,
                    format!(
                        "{}: the government now pays for {} protection.",
                        what.label(),
                        GUARD_WORDS[usize::from(*level)]
                            .to_lowercase()
                            .replace("none", "no")
                    ),
                );
            }
            ShockOrder::SendRelief { disaster } => {
                self.send_relief(content, id, *disaster, quote.cash.0);
            }
            ShockOrder::SetCurb { curb } => self.set_curb(id, *curb),
            ShockOrder::ShareVaccines { share } => {
                self.protection_mut(id).shares = *share;
                let others: Vec<CountryId> = self
                    .st()
                    .nations
                    .keys()
                    .filter(|c| *c != id)
                    .cloned()
                    .collect();
                for c in others {
                    self.st_mut()
                        .shift_opinion(id, &c, if *share { 2 } else { -3 });
                }
                let text = if *share {
                    "Vaccines and results are shared with every country."
                } else {
                    "Vaccines are kept for the own people first."
                };
                self.event(id, false, text);
            }
            ShockOrder::Disclose { outbreak } => self.disclose(content, id, *outbreak),
            ShockOrder::Carbon { level } => {
                let before = self.protection(id).carbon;
                self.protection_mut(id).carbon = *level;
                let steps = i32::from(*level) - i32::from(before);
                self.group_remember(
                    id,
                    MemoryTopic::Group(GroupKind::Business),
                    (-steps * 3).clamp(-7, 4),
                    540,
                    "Carbon policy",
                );
                self.shock_bills(id);
                self.event(
                    id,
                    false,
                    format!(
                        "Carbon policy: {}.",
                        CARBON_WORDS[usize::from(*level)].to_lowercase()
                    ),
                );
            }
        }
        Ok(())
    }
    /// Governments run by the computer protect themselves by risk, wealth and memory.
    pub(super) fn protection_ai(&mut self, content: &Content, id: &CountryId) {
        if !self.ai_chance(id, "protect", 8) {
            return;
        }
        let p = self.protection(id);
        let rich = self.cash_reserve(content, id, 150) > 0;
        let today = self.day.units();
        let hurt = (self.st().shocks.disasters.iter())
            .filter(|d| d.holder == id.0 && d.size >= 3 && today - d.day.units() < 1100)
            .max_by_key(|d| (d.size, d.id))
            .map(|d| (main_safeguard(d.hazard), d.size));
        let fever = (self.st().shocks.outbreaks.iter())
            .any(|o| o.lands.get(&id.0).is_some_and(|l| l.dead >= 500));
        let able = self.countries[id].administration;
        let wish = match hurt {
            Some((what, size))
                if self.ai_chance(id, "lesson", 25 + i32::from(size) * 10 + able / 4) =>
            {
                Some(what)
            }
            _ if fever && self.ai_chance(id, "lesson", 40 + able / 4) => Some(Safeguard::Clinics),
            _ => None,
        };
        let order = if let Some(what) = wish
            && rich
            && p.level[what as usize] < GUARD_LEVELS
        {
            (what, p.level[what as usize] + 1)
        } else if !rich && self.countries[id].arrears.0 > 0 && self.ai_chance(id, "thrift", 30) {
            // A government that cannot pay its bills cuts what nobody sees.
            let Some(what) = Safeguard::ALL
                .iter()
                .find(|s| p.level[**s as usize] > p.opening[**s as usize])
            else {
                return;
            };
            (*what, p.level[*what as usize] - 1)
        } else {
            return;
        };
        self.ai_order(
            content,
            id,
            StrategyAction::Shock(ShockOrder::Protect {
                what: order.0,
                level: order.1,
            }),
        );
    }
}
