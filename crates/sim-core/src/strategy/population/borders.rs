//! Borders: what the law allows, and what guards can enforce.
//!
//! The law of entry and the law of leaving are politics. This module holds the service
//! that carries them out, turns both into a gate between two countries, and keeps count
//! of what closed doors cost.
use super::abroad::LandView;
use super::moves::Move;
use super::*;
use crate::demographics::PeoplePosting;

simple_enum!(
    /// How much a government spends on its border guard.
    GuardLevel {
        Token => "Token presence", Regular => "Regular patrols", Dense => "Dense patrols",
        Fortified => "Fences and watchtowers",
    }
);
impl GuardLevel {
    /// Basis points of the opening economy a year.
    pub fn cost(self) -> i32 {
        [1, 4, 11, 26][self as usize]
    }
    /// The quality a service of this size reaches in time, before corruption.
    pub fn reach(self) -> i32 {
        [15, 40, 65, 92][self as usize]
    }
}
simple_enum!(
    /// What happens to people who flee to a country.
    RefugeeRule {
        TurnAway => "Turn them back", Camps => "Camps near the border", Settle => "Let them settle",
    }
);
simple_enum!(
    /// What one country's citizens need to come here.
    VisaRule {
        Usual => "As the law says", Easy => "Easy visas", Barred => "Nobody from there",
    }
);
/// The border service of one country and its standing instructions.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct BorderService {
    pub level: GuardLevel,
    /// What the guards really achieve, 0 to 100. It follows the money within a few years.
    pub quality: i32,
    pub refugees: RefugeeRule,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub visas: BTreeMap<String, VisaRule>,
    /// People without papers expelled in thousandths a month, while a campaign runs.
    #[serde(default)]
    pub expelling: i32,
}
impl Default for BorderService {
    fn default() -> Self {
        Self {
            level: GuardLevel::Regular,
            quality: 35,
            refugees: RefugeeRule::Camps,
            visas: BTreeMap::new(),
            expelling: 0,
        }
    }
}
/// Thousandths of those who want to move that get through.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BorderGate {
    /// With a visa, or by right.
    pub legal: i64,
    /// Past the guards.
    pub hidden: i64,
    /// As people in flight who are taken in.
    pub refuge: i64,
    /// Thousandths by which those who move are better schooled than those who stay.
    pub picked: i64,
}
impl BorderGate {
    pub fn all(&self) -> i64 {
        self.legal + self.hidden + self.refuge
    }
}
/// What decides who gets through on one side of a border.
#[derive(Clone, Debug)]
pub(super) struct Door {
    /// Thousandths who may leave, and who are let in.
    pub exit: i64,
    pub entry: i64,
    pub skilled: bool,
    pub quality: i64,
    pub refugees: RefugeeRule,
    pub visas: BTreeMap<String, VisaRule>,
    /// Unions with free movement the country belongs to, one bit each.
    pub unions: u64,
}
/// Points of danger from which people run rather than move.
pub(super) const FLIGHT: i32 = 20;
/// How far the door between two countries is open, `far` kilometres apart.
pub(super) fn gate(a: &LandView, b: &LandView, far: i64) -> BorderGate {
    let (from, to) = (&a.door, &b.door);
    let entry = if from.unions & to.unions != 0 {
        1000
    } else {
        match to.visas.get(&a.code) {
            Some(VisaRule::Barred) => 0,
            Some(VisaRule::Easy) => (to.entry + 1000) / 2,
            _ => to.entry,
        }
    };
    let legal = from.exit * entry / 1000;
    // Who gets no visa may still try. Guards at home stop them where leaving is a crime,
    // guards abroad where arriving is; an ocean stops most of the others.
    let past_home = 1000 - (1000 - from.exit) * from.quality / 100;
    let past_there = 1000 - to.quality * 10;
    let reach = (900 - far / 6).clamp(120, 900);
    // Hardly anybody hides from the police to live no better than at home.
    let worth = if b.living >= a.living + 8 {
        2000
    } else {
        16_000
    };
    let mut hidden = (1000 - legal) * past_home / 1000 * past_there / 1000 * reach / worth;
    let mut refuge = 0;
    if a.danger - b.danger >= FLIGHT {
        let welcome = match to.refugees {
            RefugeeRule::TurnAway => 0,
            RefugeeRule::Camps => 600,
            RefugeeRule::Settle => 900,
        };
        refuge = (1000 - legal - hidden).max(0) * past_home / 1000 * welcome / 1000;
        hidden += (1000 - legal - hidden - refuge).max(0) * past_there / 1000 * past_home / 4000;
    }
    BorderGate {
        legal,
        hidden,
        refuge,
        picked: if to.skilled { 350 } else { 140 },
    }
}
/// The answer of a rule that is being phased in or out, from 0 to 1000.
pub(super) fn settling(p: &Polity, category: LawCategory, value: impl Fn(Statute) -> i64) -> i64 {
    let kept = i64::from(p.enforced(category));
    let now = value(p.law(category));
    let old = p.rollouts.get(&category).map_or(now, |r| value(r.old));
    (now * kept + old * (100 - kept)) / 100
}
impl World {
    pub(super) fn laws_of(&self, code: &str) -> Option<&Polity> {
        self.strategy
            .as_ref()?
            .politics
            .countries
            .get(&CountryId(code.into()))
    }
    /// Thousandths of applicants a country lets in under its general law.
    pub fn entry_openness(&self, code: &str) -> i64 {
        self.laws_of(code).map_or(420, |p| {
            settling(p, LawCategory::Migration, |law| match law {
                Statute::ClosedBorders => 90,
                Statute::GuestWorkers => 520,
                Statute::SkilledEntry => 330,
                _ => 900,
            })
        })
    }
    /// Thousandths of those who want to leave whom their own country lets go.
    pub fn exit_freedom(&self, code: &str) -> i64 {
        self.laws_of(code).map_or(1000, |p| {
            settling(p, LawCategory::Leaving, |law| match law {
                Statute::ExitPermits => 300,
                Statute::NoDeparture => 5,
                _ => 1000,
            })
        })
    }
    pub(super) fn door(&self, pop: &PopulationState, code: &str, unions: &[&Organisation]) -> Door {
        let b = pop.countries.get(code).map(|b| &b.borders);
        Door {
            exit: self.exit_freedom(code),
            entry: self.entry_openness(code),
            skilled: self
                .laws_of(code)
                .is_some_and(|p| p.has(Statute::SkilledEntry)),
            quality: b.map_or(35, |b| i64::from(b.quality.min(97))),
            refugees: b.map_or(RefugeeRule::Camps, |b| b.refugees),
            visas: b.map_or_else(BTreeMap::new, |b| b.visas.clone()),
            unions: unions
                .iter()
                .enumerate()
                .filter(|(_, o)| o.binds(code, OrgArticle::FreeMovement))
                .fold(0, |set, (i, _)| set | 1 << i),
        }
    }
    /// The service a country starts with: its law and its money decide.
    pub(super) fn opening_service(&self, code: &str) -> BorderService {
        let income = land_facts(code).map_or(5000, |f| f.income);
        let exit = self.exit_freedom(code);
        let level = if exit < 100 {
            GuardLevel::Fortified
        } else if exit < 900 || income > 25_000 {
            GuardLevel::Dense
        } else if income > 4_000 {
            GuardLevel::Regular
        } else {
            GuardLevel::Token
        };
        BorderService {
            level,
            quality: self.guard_target(code, level),
            refugees: RefugeeRule::Camps,
            visas: BTreeMap::new(),
            expelling: 0,
        }
    }
    /// The quality a border guard settles at: money first, then honest officers.
    pub fn guard_target(&self, code: &str, level: GuardLevel) -> i32 {
        let honest = self.laws_of(code).map_or_else(
            || {
                self.strategy
                    .as_ref()
                    .and_then(|s| s.minors.get(code))
                    .map_or(0, |m| (m.stability - 50) / 6)
            },
            |p| (p.legitimacy - 50) / 6,
        );
        (level.reach() + honest).clamp(5, 97)
    }
    /// Monthly: guards are paid, get better or worse, and expulsions go on.
    pub(super) fn border_month(
        &mut self,
        content: &Content,
        pop: &mut PopulationState,
        steps: &mut Vec<BTreeMap<CountryId, PeoplePosting>>,
    ) {
        let codes: Vec<String> = pop.countries.keys().cloned().collect();
        for code in codes {
            let id = CountryId(code.clone());
            let target = self.guard_target(&code, pop.countries[&code].borders.level);
            let people = land_people(pop, &code);
            let book = pop.countries.get_mut(&code).expect("listed");
            let b = &mut book.borders;
            // Recruits take years to train; neglect is quicker.
            let gap = target - b.quality;
            b.quality += if gap > 0 { 1 } else { gap.max(-2) };
            let cost = b.level.cost() - book.guard_paid;
            if self.st().politics.countries.contains_key(&id) {
                let settled = book.settled_income(people);
                self.nation_mut(&id)
                    .set_modifier("Border guard", EffectKind::Income, -cost);
                self.nation_mut(&id).set_modifier(
                    "People from abroad at work",
                    EffectKind::Income,
                    settled,
                );
            }
        }
        let moves = self.plan_expulsions(content, pop);
        if !moves.is_empty() {
            steps.push(self.carry_out(pop, moves));
        }
    }
    /// Take people without papers back to where most of their people live.
    fn plan_expulsions(&mut self, content: &Content, pop: &PopulationState) -> Vec<Move> {
        let mut moves = vec![];
        let mut bills: BTreeMap<String, i64> = BTreeMap::new();
        let mut hurt: BTreeMap<(String, String), i64> = BTreeMap::new();
        let active: BTreeMap<&String, i64> = pop
            .countries
            .iter()
            .filter(|(_, b)| b.borders.expelling > 0)
            .map(|(k, b)| {
                (
                    k,
                    i64::from(b.borders.expelling) * i64::from(b.borders.quality) / 100,
                )
            })
            .collect();
        if active.is_empty() {
            return moves;
        }
        let month = u64::from(self.day.units());
        for (id, p) in &pop.provinces {
            let Some(pace) = active.get(&p.counted_for) else {
                continue;
            };
            let place = stir(month, crate::stable_hash(id.as_bytes()));
            for (k, c) in p.communities.iter().enumerate() {
                if c.papers != PopPapers::Without {
                    continue;
                }
                let Some(home) = home_of(pop, c.people, &p.counted_for) else {
                    continue;
                };
                let n = whole(c.count(), (*pace, 1000), stir(place, 300 + k as u64));
                if n == 0 {
                    continue;
                }
                let origin = pop.provinces[&home].counted_for.clone();
                *bills.entry(p.counted_for.clone()).or_default() += n;
                *hurt.entry((p.counted_for.clone(), origin)).or_default() += n;
                moves.push(Move {
                    from: id.clone(),
                    community: k,
                    to: home,
                    count: n,
                    papers: PopPapers::Citizen,
                    picked: 0,
                    settled: false,
                });
            }
        }
        for (code, n) in bills {
            let id = CountryId(code);
            if self.countries.contains_key(&id) {
                // Some 6,000 dollars a head for finding, holding and flying out.
                let cost = (n * 6 / 1000).max(1);
                self.strategy_spend(&id, Account::Households, cost, "Expulsions", false);
            }
        }
        for ((code, origin), n) in hurt {
            let (x, y) = (CountryId(origin), CountryId(code));
            if n > 500 && self.st().nations.contains_key(&x) && self.st().nations.contains_key(&y) {
                self.st_mut().shift_opinion(&x, &y, -1);
            }
        }
        let _ = content;
        moves
    }
}
pub(super) fn land_people(pop: &PopulationState, code: &str) -> i64 {
    pop.provinces
        .values()
        .filter(|p| p.counted_for == code)
        .map(ProvincePeople::count)
        .sum()
}
/// The province abroad where most of a people live.
fn home_of(pop: &PopulationState, people: PeopleId, not: &str) -> Option<String> {
    let mut lands: BTreeMap<&str, (i64, i64, &String)> = BTreeMap::new();
    for (id, p) in pop.provinces.iter().filter(|(_, p)| p.counted_for != not) {
        let own: i64 = p
            .communities
            .iter()
            .filter(|c| c.people == people && c.papers == PopPapers::Citizen)
            .map(Community::count)
            .sum();
        if own > 0 {
            let e = lands.entry(p.counted_for.as_str()).or_insert((0, 0, id));
            e.0 += own;
            if own > e.1 {
                e.1 = own;
                e.2 = id;
            }
        }
    }
    lands
        .into_values()
        .max_by_key(|(n, _, id)| (*n, std::cmp::Reverse(*id)))
        .map(|(_, _, id)| id.clone())
}
