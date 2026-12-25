//! What a technology is: branches, eras, effects, and what laws can add to it.
//! The tree itself is in `tree.rs`.
//!
//! Names, costs, dates and effects are AUTHORED GAME VALUES. Later eras are
//! speculative; earlier ones follow the general order in which such things spread.
use super::*;

simple_enum!(
    TechBranch { Industry => "Industry", Transport => "Transport", Computing => "Computing",
        Energy => "Energy", Food => "Farming", Medicine => "Medicine", Society => "Society",
        Space => "Space", Land => "Land forces", AirSea => "Air and sea",
        Strategic => "Strategic" }
);
impl TechBranch {
    /// Knowledge that governments prefer not to share with rivals.
    pub fn guarded(self) -> bool {
        self.military() || matches!(self, Self::Computing | Self::Space)
    }
    pub fn military(self) -> bool {
        matches!(self, Self::Land | Self::AirSea | Self::Strategic)
    }
}
/// Year from which each era can be researched without a premium.
pub const ERA_YEARS: [u32; 6] = [1995, 2000, 2007, 2015, 2024, 2034];
/// Research points for one technology of each era. Steep towards the end, so that
/// even the largest laboratories still have work in the 2040s.
const ERA_COST: [i32; 6] = [200, 640, 1250, 2600, 7200, 19000];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TechEffect {
    /// Percent more output from one industry.
    Output(Good, i32),
    /// Opens methods of work to buildings, by what they wait for in the table of buildings.
    Opens(&'static str),
    /// Percent more usable deposits.
    Deposits(Good, i32),
    /// Percent less of a good needed at home.
    Saves(Good, i32),
    /// Percent faster construction.
    BuildSpeed(i32),
    /// One more research team, and so one more project at a time.
    Team,
    /// Percent less industrial smoke.
    CleanAir(i32),
    /// Percent less freight and paperwork on foreign trade.
    Freight(i32),
    /// Percent more strength for one branch of the forces.
    Force(Branch, i32),
    /// Percent more from stolen technology.
    Spying(i32),
    /// Percent less for foreign thieves.
    Secrecy(i32),
    /// Percent less work on what others already know.
    Learning(i32),
    /// One-off standing on completion.
    Prestige(i32),
    /// A lasting national modifier.
    Nation(EffectKind, i32),
}
/// Laws or a system of rule that a technology or programme fits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Climate {
    Laws(&'static [Statute]),
    /// Governments that face elections, or that do not.
    Elected(bool),
}
impl Climate {
    /// "With Free market or Social market"
    pub fn text(self) -> String {
        match self {
            Self::Laws(laws) => {
                let names: Vec<&str> = laws.iter().map(|l| l.label()).collect();
                match names.split_last() {
                    Some((last, [])) => format!("With {}", last.to_lowercase()),
                    Some((last, rest)) => format!(
                        "With {} or {}",
                        rest.join(", ").to_lowercase(),
                        last.to_lowercase()
                    ),
                    None => String::new(),
                }
            }
            Self::Elected(true) => "Under an elected government".into(),
            Self::Elected(false) => "Without contested elections".into(),
        }
    }
}
/// What a technology gives on top while a law or system of rule is in force. It is
/// also cheaper to research there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bond {
    pub climate: Climate,
    pub effect: (EffectKind, i32),
}
/// Percent off the research where the laws already suit it.
pub const BOND_DISCOUNT: i32 = 12;

#[derive(Clone, Copy, Debug)]
pub struct Tech {
    pub key: &'static str,
    pub name: &'static str,
    pub branch: TechBranch,
    pub era: usize,
    /// Column in the tree, 0 to 3.
    pub lane: usize,
    pub icon: &'static str,
    pub text: &'static str,
    pub requires: &'static [&'static str],
    /// Choosing one closes the other.
    pub excludes: Option<&'static str>,
    pub bond: Option<Bond>,
    pub effects: &'static [TechEffect],
}
impl Tech {
    pub fn cost(&self) -> i32 {
        ERA_COST[self.era]
    }
    pub fn year(&self) -> u32 {
        ERA_YEARS[self.era]
    }
    /// Name under which the extra from the laws appears in breakdowns.
    pub(super) fn bond_source(&self) -> String {
        format!("{} and the law", self.name)
    }
}
pub fn tech(key: &str) -> Option<&'static Tech> {
    static INDEX: std::sync::LazyLock<BTreeMap<&'static str, &'static Tech>> =
        std::sync::LazyLock::new(|| TECHS.iter().map(|t| (t.key, t)).collect());
    INDEX.get(key).copied()
}
/// Everything still missing before a technology can be studied, and the technology
/// itself, in an order that works.
pub fn tech_path(known: &std::collections::BTreeSet<String>, goal: &Tech) -> Vec<&'static Tech> {
    fn visit(known: &std::collections::BTreeSet<String>, key: &str, path: &mut Vec<&'static Tech>) {
        let Some(t) = tech(key) else {
            return;
        };
        if known.contains(key) || path.iter().any(|p| p.key == key) {
            return;
        }
        for r in t.requires {
            visit(known, r, path);
        }
        path.push(t);
    }
    let mut path = vec![];
    visit(known, goal.key, &mut path);
    // Cheap foundations first; an era never needs anything from a later one.
    path.sort_by_key(|t| t.era);
    path
}
