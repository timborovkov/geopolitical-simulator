//! Goods, professions, needs, buildings and their methods, read once from
//! `data/economy-goods-buildings.json`. Every amount there is an authored game value.
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Goods with a price that homes, buildings or governments buy.
pub const ECO_GOODS: usize = 61;
/// Building points: made by construction sectors, sold like a good, never traded or consumed.
pub const ECO_POINTS: usize = 61;
/// What trade centres can handle, and what offices and bases deliver to their government.
pub const ECO_TRADE: usize = 62;
pub const ECO_AUTHORITY: usize = 63;
pub const ECO_ARMY: usize = 64;
pub const ECO_NAVY: usize = 65;
pub const ECO_AIR: usize = 66;
pub const ECO_ALL: usize = 67;
/// Everything with a price: the goods and building points.
pub const ECO_PRICED: usize = 62;
pub const ECO_JOBS: usize = 17;
pub const ECO_NEEDS: usize = 17;
/// Goods sold only where they are made.
pub const ECO_LOCAL: [&str; 5] = ["services", "transport", "housing", "health", "schooling"];
pub const ECO_LOCALS: usize = ECO_LOCAL.len();
/// Posts of one full level.
pub const ECO_POSTS: i64 = 5000;
/// Weeks in a year of the economy.
pub const ECO_WEEKS: i64 = 52;
/// Wealth levels between which the needs table interpolates.
const KNOTS: [i64; 8] = [0, 5, 10, 20, 35, 50, 65, 90];
const CAPACITY: [&str; 6] = ["construction", "trade", "authority", "army", "navy", "air"];

/// Positions in the list of professions.
pub mod eco_job {
    pub const CAPITALIST: usize = 0;
    pub const LANDOWNER: usize = 1;
    pub const MANAGER: usize = 2;
    pub const ENGINEER: usize = 3;
    pub const ACADEMIC: usize = 4;
    pub const CLERGY: usize = 5;
    pub const CIVIL: usize = 6;
    pub const OFFICER: usize = 7;
    pub const SHOPKEEPER: usize = 8;
    pub const CLERK: usize = 9;
    pub const OPERATOR: usize = 10;
    pub const LABOURER: usize = 11;
    pub const FARMER: usize = 12;
    pub const SOLDIER: usize = 13;
    pub const INFORMAL: usize = 14;
    pub const BOUND: usize = 15;
    pub const IDLE: usize = 16;
}

#[derive(Clone, Debug, Deserialize)]
pub struct EcoGoodInfo {
    pub id: String,
    pub name: String,
    /// `staple`, `industrial`, `luxury`, `military` or `local`.
    pub group: String,
    pub unit: String,
    /// Dollars of 2000 for one unit.
    pub price: i64,
    pub traded: bool,
}
#[derive(Clone, Debug, Deserialize)]
pub struct EcoJobInfo {
    pub id: String,
    pub name: String,
    pub kind: String,
    /// Thousandths of schooling a worker needs.
    pub schooling: i64,
    /// Pay for the same time; a labourer gets 800.
    pub pay: i64,
}
#[derive(Clone, Debug, Deserialize)]
struct RawMethod {
    group: String,
    name: String,
    out: BTreeMap<String, i64>,
    uses: BTreeMap<String, i64>,
    posts: BTreeMap<String, i64>,
    needs: String,
}
#[derive(Clone, Debug, Deserialize)]
struct RawBuilding {
    id: String,
    name: String,
    category: String,
    limit: String,
    capital: i64,
    life: i64,
    methods: Vec<RawMethod>,
}
#[derive(Clone, Debug, Deserialize)]
struct RawNeed {
    name: String,
    spend: Vec<i64>,
    goods: BTreeMap<String, i64>,
}
#[derive(Deserialize)]
struct RawTable {
    goods: Vec<EcoGoodInfo>,
    professions: Vec<EcoJobInfo>,
    buildings: Vec<RawBuilding>,
    needs: Vec<RawNeed>,
}
/// One line a building can choose in one of its three groups.
#[derive(Clone, Debug)]
pub struct EcoMethod {
    pub name: String,
    /// The technology it waits for; empty when anyone can use it.
    pub needs: String,
}
/// A full choice of methods, added up. Amounts are dollars at base prices a year for one level.
#[derive(Clone, Debug, Default)]
pub struct EcoRecipe {
    pub out: Vec<(usize, i64)>,
    pub uses: Vec<(usize, i64)>,
    pub posts: [i64; ECO_JOBS],
    pub all_posts: i64,
    /// Output less inputs at base prices.
    pub added: i64,
    /// Sum of posts times the pay of their profession, in units of a labourer's 800.
    pub pay: i64,
}
#[derive(Clone, Debug)]
pub struct EcoKind {
    pub id: String,
    pub name: String,
    pub category: String,
    /// Empty, `arable`, `forest`, `coast`, `river`, `deposit:good` and so on.
    pub limit: String,
    /// Building cost in tenths of a yearly value added, and years until it is worn out.
    pub capital: i64,
    pub life: i64,
    /// Main methods, second lines and automation.
    pub methods: [Vec<EcoMethod>; 3],
    pub recipes: Vec<EcoRecipe>,
    /// The good it exists for.
    pub main: usize,
}
impl EcoKind {
    pub fn recipe(&self, method: [u8; 3]) -> &EcoRecipe {
        let len = |i: usize| self.methods[i].len().max(1);
        let at = |i: usize| usize::from(method[i]).min(len(i) - 1);
        &self.recipes[(at(0) * len(1) + at(1)) * len(2) + at(2)]
    }
    /// Paid and staffed by the government whatever it earns: offices and bases.
    pub fn public(&self) -> bool {
        self.main >= ECO_AUTHORITY
    }
    /// Offices, schools and hospitals.
    pub fn serves(&self) -> bool {
        self.main == ECO_AUTHORITY || matches!(self.id.as_str(), "school" | "hospital")
    }
    pub fn local(&self) -> bool {
        eco_table().local[self.main].is_some()
    }
    /// 0 for farming, 1 for industry with mines, power and building, 2 for services.
    pub fn sector(&self) -> usize {
        match self.category.as_str() {
            "farm" | "subsistence" => 0,
            "mine" | "power" | "industry" => 1,
            _ if self.main == ECO_POINTS => 1,
            _ => 2,
        }
    }
}
#[derive(Clone, Debug)]
pub struct EcoNeed {
    pub name: String,
    /// Goods that can meet it with their usual share in hundredths.
    pub goods: Vec<(usize, i64)>,
    /// Dollars a year for one person at each knot of wealth.
    spend: [i64; 8],
}
impl EcoNeed {
    /// Thousandths of a dollar a year for one person at a wealth given in hundredths.
    pub fn spend_at(&self, wealth: i64) -> i64 {
        let w = wealth.clamp(0, 9900);
        let k = (1..KNOTS.len() - 1)
            .find(|k| w < KNOTS[*k] * 100)
            .unwrap_or(KNOTS.len() - 1);
        let (a, b) = (KNOTS[k - 1] * 100, KNOTS[k] * 100);
        self.spend[k - 1] * 1000 + (self.spend[k] - self.spend[k - 1]) * 1000 * (w - a) / (b - a)
    }
}
#[derive(Debug)]
pub struct EcoTable {
    pub goods: Vec<EcoGoodInfo>,
    pub jobs: Vec<EcoJobInfo>,
    pub kinds: Vec<EcoKind>,
    pub needs: Vec<EcoNeed>,
    /// Slot of a good among the local ones.
    pub local: [Option<usize>; ECO_ALL],
    /// The building type that makes most of a good.
    pub maker: [usize; ECO_ALL],
}
impl EcoTable {
    pub fn good(&self, id: &str) -> Option<usize> {
        self.goods
            .iter()
            .position(|g| g.id == id)
            .or_else(|| Some(ECO_GOODS + CAPACITY.iter().position(|c| *c == id)?))
    }
    pub fn kind(&self, id: &str) -> Option<usize> {
        self.kinds.iter().position(|k| k.id == id)
    }
}
fn amounts(t: &[EcoGoodInfo], raw: &BTreeMap<String, i64>) -> [i64; ECO_ALL] {
    let mut all = [0; ECO_ALL];
    for (id, v) in raw {
        let g = t.iter().position(|g| &g.id == id).unwrap_or_else(|| {
            ECO_GOODS
                + CAPACITY
                    .iter()
                    .position(|c| c == id)
                    .unwrap_or_else(|| panic!("unknown good {id}"))
        });
        all[g] += v * 100_000;
    }
    all
}
fn listed(all: &[i64; ECO_ALL]) -> Vec<(usize, i64)> {
    all.iter()
        .copied()
        .enumerate()
        .filter(|(_, v)| *v > 0)
        .collect()
}
fn kind(raw: &RawBuilding, goods: &[EcoGoodInfo], jobs: &[EcoJobInfo]) -> EcoKind {
    let group = |name: &str| -> Vec<&RawMethod> {
        raw.methods.iter().filter(|m| m.group == name).collect()
    };
    let groups = [group("base"), group("side"), group("automation")];
    let total = |m: &RawMethod| m.out.values().sum::<i64>().max(1);
    // Second lines and automation were written for the middle method and scale with the main one.
    let middle = total(groups[0][groups[0].len() / 2]);
    let mut recipes = vec![];
    for base in &groups[0] {
        for s in 0..groups[1].len().max(1) {
            for a in 0..groups[2].len().max(1) {
                let mut out = amounts(goods, &base.out);
                let mut uses = amounts(goods, &base.uses);
                let mut posts = [0; ECO_JOBS];
                let extra = [groups[1].get(s), groups[2].get(a)];
                for m in extra.into_iter().flatten() {
                    for (o, v) in out.iter_mut().zip(amounts(goods, &m.out)) {
                        *o += v * total(base) / middle;
                    }
                    for (u, v) in uses.iter_mut().zip(amounts(goods, &m.uses)) {
                        *u = (*u + v * total(base) / middle).max(0);
                    }
                }
                for (j, job) in jobs.iter().enumerate() {
                    let of = |m: &RawMethod| m.posts.get(&job.id).copied().unwrap_or(0);
                    posts[j] =
                        (of(base) + extra.into_iter().flatten().map(|m| of(m)).sum::<i64>()).max(0);
                }
                recipes.push(EcoRecipe {
                    added: out.iter().sum::<i64>() - uses.iter().sum::<i64>(),
                    out: listed(&out),
                    uses: listed(&uses),
                    posts,
                    all_posts: posts.iter().sum::<i64>().max(1),
                    pay: posts.iter().zip(jobs).map(|(n, j)| n * j.pay).sum::<i64>() / 800,
                });
            }
        }
    }
    let main = recipes[0]
        .out
        .iter()
        .max_by_key(|(_, v)| *v)
        .map_or(0, |(g, _)| *g);
    EcoKind {
        id: raw.id.clone(),
        name: raw.name.clone(),
        category: raw.category.clone(),
        limit: raw.limit.clone(),
        capital: raw.capital,
        life: raw.life.max(1),
        methods: groups.map(|g| {
            g.iter()
                .map(|m| EcoMethod {
                    name: m.name.clone(),
                    needs: m.needs.clone(),
                })
                .collect()
        }),
        recipes,
        main,
    }
}
/// The table, read on first use.
pub fn eco_table() -> &'static EcoTable {
    static TABLE: OnceLock<EcoTable> = OnceLock::new();
    TABLE.get_or_init(|| {
        let text = include_str!("../../../../../data/economy-goods-buildings.json");
        let raw: RawTable = serde_json::from_str(text).expect("the bundled economy table is valid");
        assert_eq!(raw.goods.len(), ECO_GOODS);
        assert_eq!(raw.professions.len(), ECO_JOBS);
        assert_eq!(raw.needs.len(), ECO_NEEDS);
        let mut local = [None; ECO_ALL];
        for (slot, id) in ECO_LOCAL.iter().enumerate() {
            let g = raw.goods.iter().position(|g| &g.id == id);
            local[g.expect("a local good")] = Some(slot);
        }
        let kinds: Vec<EcoKind> = raw
            .buildings
            .iter()
            .map(|b| kind(b, &raw.goods, &raw.professions))
            .collect();
        let mut maker = [usize::MAX; ECO_ALL];
        for (i, k) in kinds.iter().enumerate() {
            if maker[k.main] == usize::MAX && k.category != "subsistence" {
                maker[k.main] = i;
            }
        }
        let needs = raw
            .needs
            .iter()
            .map(|n| EcoNeed {
                name: n.name.clone(),
                goods: listed(&amounts(&raw.goods, &n.goods))
                    .into_iter()
                    .map(|(g, v)| (g, v / 100_000))
                    .collect(),
                spend: std::array::from_fn(|i| if i == 0 { 0 } else { n.spend[i - 1] }),
            })
            .collect();
        EcoTable {
            goods: raw.goods,
            jobs: raw.professions,
            kinds,
            needs,
            local,
            maker,
        }
    })
}
/// `a * b / c` without overflow, rounded towards zero.
pub fn eco_part(a: i64, b: i64, c: i64) -> i64 {
    match a.checked_mul(b) {
        Some(v) => v / c.max(1),
        None => (i128::from(a) * i128::from(b) / i128::from(c.max(1))) as i64,
    }
}
