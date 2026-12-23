//! What a government can know about others: estimates with their confidence, and the
//! state of a place for the map.
use super::*;

/// Size of an arsenal in the words a newspaper would use.
pub fn nuclear_size(strength: i32) -> &'static str {
    match strength {
        ..=0 => "None",
        1..=3 => "A handful",
        4..=11 => "Dozens",
        12..=39 => "Hundreds",
        _ => "Thousands",
    }
}
simple_enum!(
    NuclearRank {
        None => "No weapons", Civil => "Civil industry", Renounced => "Gave weapons up",
        Suspected => "Programme suspected", Proven => "Programme proven",
        Unconfirmed => "Weapons suspected", Armed => "Nuclear power",
    }
);
/// What one government believes about another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NuclearEstimate {
    pub code: String,
    pub rank: NuclearRank,
    pub size: &'static str,
    /// Strength between these two, when anything is known at all.
    pub low: i32,
    pub high: i32,
    /// Percent.
    pub confidence: i32,
    /// How sure they are of a programme, 0 through 100.
    pub suspicion: i32,
    pub stage: Option<ProgrammeStage>,
    pub declared: Option<NuclearDoctrine>,
    pub alert: NuclearAlert,
    pub inspectors: bool,
}
/// Marks for one country on the nuclear map.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NuclearPlace {
    pub rank: Option<NuclearRank>,
    pub protector: Option<CountryId>,
    pub host_of: Option<CountryId>,
    pub ruin: i32,
    pub fallout: i32,
    pub strikes: usize,
}

impl World {
    /// `viewer` sees itself exactly and everyone else through its service.
    pub fn nuclear_estimate(&self, viewer: &CountryId, target: &CountryId) -> NuclearEstimate {
        let n = self.nuclear_nation(target);
        let own = viewer == target;
        let total = n.total();
        let sure = if own {
            100
        } else {
            (self.coverage(viewer, target)
                + match n.policy.openness {
                    NuclearOpenness::Secret => 0,
                    NuclearOpenness::Guarded => 15,
                    NuclearOpenness::Open => 40,
                }
                + if n.policy.inspectors && n.armed() {
                    10
                } else {
                    0
                })
            .clamp(10, 95)
        };
        let seed =
            crate::stable_hash(format!("{}:{}:{}", self.seed, viewer.0, target.0).as_bytes());
        let lean = (seed >> 7) % 100;
        let wide = if own { 0 } else { total * (100 - sure) / 100 };
        // The truth lies somewhere inside the range, never in its middle by rule.
        let below = wide * lean as i32 / 100;
        let suspicion = if own {
            if n.programme.is_some() { 100 } else { 0 }
        } else {
            self.programme_suspicion(viewer, target)
        };
        let hidden = n.undeclared && !own && sure < 80;
        let rank = if n.armed() && !hidden {
            if n.undeclared {
                NuclearRank::Unconfirmed
            } else {
                NuclearRank::Armed
            }
        } else if hidden {
            if suspicion.max(sure) >= 40 {
                NuclearRank::Unconfirmed
            } else {
                NuclearRank::None
            }
        } else if suspicion >= EXPOSE_AT {
            NuclearRank::Proven
        } else if suspicion >= SUSPECT_AT {
            NuclearRank::Suspected
        } else if n.renounced {
            NuclearRank::Renounced
        } else if n.civil >= 20 {
            NuclearRank::Civil
        } else {
            NuclearRank::None
        };
        let shown = n.armed() && rank >= NuclearRank::Unconfirmed;
        NuclearEstimate {
            code: target.0.clone(),
            rank,
            size: if shown {
                nuclear_size(total)
            } else {
                "None known"
            },
            low: if shown { (total - below).max(1) } else { 0 },
            high: if shown { total + wide - below } else { 0 },
            confidence: sure,
            suspicion,
            stage: n
                .programme
                .as_ref()
                .filter(|_| own || suspicion >= EXPOSE_AT)
                .map(|p| p.stage),
            declared: (shown && !n.undeclared).then_some(n.declared),
            alert: if shown { n.alert } else { NuclearAlert::Calm },
            inspectors: n.policy.inspectors,
        }
    }
    /// The state of a power or smaller state, as `viewer` sees it.
    pub fn nuclear_place(&self, viewer: &CountryId, code: &str) -> NuclearPlace {
        let Some(state) = &self.strategy else {
            return NuclearPlace::default();
        };
        let s = &state.nuclear;
        let id = CountryId(code.into());
        let scar = s.scars.get(code).cloned().unwrap_or_default();
        let power = state.nations.contains_key(&id);
        NuclearPlace {
            rank: if power {
                Some(self.nuclear_estimate(viewer, &id).rank)
            } else {
                s.smaller.get(code).map(|a| {
                    if a.declared {
                        NuclearRank::Armed
                    } else {
                        NuclearRank::Unconfirmed
                    }
                })
            },
            protector: if power {
                self.nuclear_protector(&id).map(|(p, _)| p)
            } else {
                None
            },
            host_of: s
                .nations
                .iter()
                .find(|(_, n)| n.policy.hosts.iter().any(|h| h == code))
                .map(|(c, _)| c.clone()),
            ruin: scar.ruin,
            fallout: scar.fallout,
            strikes: s.strikes.iter().filter(|r| r.target.0 == code).count(),
        }
    }
    /// Powers with weapons that the world knows of.
    pub fn nuclear_powers(&self) -> Vec<CountryId> {
        self.strategy.as_ref().map_or(vec![], |s| {
            s.nuclear
                .nations
                .iter()
                .filter(|(_, n)| n.armed())
                .map(|(c, _)| c.clone())
                .collect()
        })
    }
}
