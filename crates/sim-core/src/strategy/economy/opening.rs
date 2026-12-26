//! The opening of 2000. From published accounts it works out what every country makes, with how
//! many hands and at what pay, so that all orders meet at base prices on the first day.
//!
//! This runs once. It uses fractions with plain arithmetic only, which gives the same result
//! on every platform; everything that is kept is a whole number.
use super::*;

/// What is known about a country. Thousandths are of GDP.
#[derive(Clone, Debug)]
pub struct EcoLandSeed {
    pub code: String,
    pub market: String,
    /// Million dollars.
    pub gdp: i64,
    /// Value added by farming, industry with mines and building, and services; they sum to 1000.
    pub sectors: [i64; 3],
    pub government: i64,
    pub investment: i64,
    /// Thousandths of it that only replace what wears out.
    pub wear: i64,
    pub military: i64,
    /// All spending on health and schools, and the part of the state in each, in thousandths of it.
    pub health: i64,
    pub free_health: i64,
    pub schools: i64,
    pub free_schools: i64,
    pub transfers: i64,
    /// Workers in the three sectors.
    pub workers: [i64; 3],
    /// Yearly trade by good, in millions.
    pub exports: Vec<i64>,
    pub imports: Vec<i64>,
    /// The part of both that passes inside a customs union; empty outside one.
    pub near: [Vec<i64>; 2],
    /// Exports less imports, and both together, of the national accounts, in millions.
    pub net: i64,
    pub turnover: i64,
    /// Yearly output by good at base prices, in millions, where it is published.
    pub output: BTreeMap<usize, i64>,
    /// Electricity by source in the order of the building types that make it.
    pub power: BTreeMap<usize, i64>,
    pub known: std::collections::BTreeSet<String>,
    pub places: Vec<EcoPlaceSeed>,
}
#[derive(Clone, Debug)]
pub struct EcoPlaceSeed {
    pub id: String,
    pub people: i64,
    /// Everybody working or looking for work, and those without work.
    pub labour: i64,
    pub idle: i64,
    pub schooling: i64,
    /// Output of the province against others of the country.
    pub economy: i64,
    /// Main goods the province is known for.
    pub known_for: Vec<usize>,
    pub coast: bool,
    pub infrastructure: i64,
}
/// Customs unions of 1 January 2000, by the key of their organisation, with the thousandths of the
/// members' trade that stays among them. From the WTO's *International Trade
/// Statistics 2001*, table I.9: exports to members as a share of all exports of the members in 2000.
pub const ECO_UNIONS: [(&str, &str, i64); 2] = [
    (
        "eu",
        "AUT BEL DEU DNK ESP FIN FRA GBR GRC IRL ITA LUX NLD PRT SWE",
        618,
    ),
    ("mercosur", "ARG BRA PRY URY", 209),
];
const YEAR: f64 = 52.0;
const M: f64 = 1_000_000.0;
/// Part of value added that pays for work, before the state.
const WAGE_PART: f64 = 0.62;
/// The part of taxes each kind brings in: wages, goods, dividends, payroll.
const TAX_MIX: [f64; 4] = [0.36, 0.34, 0.12, 0.18];

fn whole(v: f64) -> i64 {
    (v + 0.5) as i64
}
/// What one country makes and uses in a year at base prices.
struct Plan {
    kinds: Vec<KindPlan>,
    homes: Vec<f64>,
    exports: Vec<f64>,
    imports: Vec<f64>,
    usage: Vec<f64>,
    taste: Vec<f64>,
    points: f64,
    wear: f64,
    cost: f64,
    /// Dollars a year of a labourer.
    wage: f64,
    taxes: [f64; 5],
    spend_public: f64,
    lift: [f64; 3],
    need_of: [f64; 3],
    cheap: [f64; 3],
    /// Value added by sector, published and as planned.
    fit: [[f64; 3]; 2],
    /// What homes would buy, and businesses use, of each good if nothing were fitted.
    base_homes: Vec<f64>,
}
#[derive(Clone)]
struct KindPlan {
    kind: usize,
    method: [u8; 3],
    /// Yearly output of its main good, or cost of an office.
    out: f64,
    workers: f64,
}
/// The main method that comes closest to the output per worker of a country.
fn best_method(
    k: &EcoKind,
    known: &std::collections::BTreeSet<String>,
    per_worker: f64,
) -> [u8; 3] {
    let mut best = 0;
    for (i, m) in k.methods[0].iter().enumerate() {
        let r = k.recipe([i as u8, 0, 0]);
        let promise = if k.public() {
            40_000.0 * i as f64
        } else {
            r.added as f64 / r.all_posts as f64
        };
        if (m.needs.is_empty() || known.contains(&m.needs))
            && promise <= per_worker * 1.7 * (k.capital as f64 / 20.0).clamp(1.0, 4.0)
        {
            best = i;
        }
    }
    // Works that use the newer main methods have the lines and robots that go with them.
    let automation = k.methods[2]
        .iter()
        .enumerate()
        .filter(|(i, m)| *i <= best && (m.needs.is_empty() || known.contains(&m.needs)))
        .map(|(i, _)| i)
        .max();
    [best as u8, 0, automation.unwrap_or(0) as u8]
}
fn plan(seed: &EcoLandSeed) -> Plan {
    let t = eco_table();
    let gdp = seed.gdp as f64 * M;
    let part = |v: i64| v as f64 / 1000.0 * gdp;
    let busy: f64 = seed.workers.iter().sum::<i64>().max(1) as f64;
    let people: f64 = seed.places.iter().map(|p| p.people).sum::<i64>().max(1) as f64;
    let exports: Vec<f64> = seed.exports.iter().map(|v| *v as f64 * M).collect();
    let imports: Vec<f64> = seed.imports.iter().map(|v| *v as f64 * M).collect();
    let invest = part(seed.investment);
    let own_points = invest * 0.15;
    let transfers = part(seed.transfers);
    let government = part(seed.government);
    // Offices wear out too.
    let taxes_all = government * 1.04 + transfers + own_points;
    let goods_tax = taxes_all * TAX_MIX[1];
    let added = gdp - goods_tax;
    let sector_added: Vec<f64> = seed
        .sectors
        .iter()
        .map(|s| *s as f64 / 1000.0 * added)
        .collect();
    let per_worker: Vec<f64> = (0..3)
        .map(|s| sector_added[s] / seed.workers[s].max(1) as f64)
        .collect();
    let mean = added / busy;
    // Offices and bases: what is left of public consumption after health and schools.
    let health = part(seed.health) * 0.8;
    let schools = part(seed.schools);
    let gifts =
        health * seed.free_health as f64 / 1000.0 + schools * seed.free_schools as f64 / 1000.0;
    let forces = part(seed.military).min(government * 0.5);
    let offices = (government - gifts - forces).max(government * 0.12);
    let mut kinds: Vec<KindPlan> = vec![];
    for (i, k) in t.kinds.iter().enumerate() {
        let method = if k.category == "subsistence" {
            [0; 3]
        } else {
            best_method(k, &seed.known, per_worker[k.sector()].max(mean * 0.6))
        };
        let out = match k.main {
            ECO_AUTHORITY => offices,
            ECO_ARMY => forces * 0.6,
            ECO_NAVY if seed.places.iter().any(|p| p.coast) => forces * 0.18,
            ECO_NAVY => 0.0,
            ECO_AIR => forces * 0.22,
            _ => 0.0,
        };
        kinds.push(KindPlan {
            kind: i,
            method,
            out,
            workers: 0.0,
        });
    }
    let recipe = |k: &KindPlan| t.kinds[k.kind].recipe(k.method);
    // A labourer's yearly pay if all work were paid the same; corrected below.
    let mut wage = added * WAGE_PART / busy / 1.25;
    // Smallholdings and odd jobs carry much of the work in poor countries.
    let poor = (1.0 - gdp / people / 9000.0).clamp(0.0, 1.0);
    let own_account = sector_added[0].min(added * 0.3) * 0.45 * poor * poor;
    let mut usage = vec![1.0; ECO_GOODS];
    let mut homes = vec![0.0; ECO_GOODS];
    let mut out = [0.0; ECO_ALL];
    let mut taste = vec![1.0; ECO_GOODS];
    // How homes, and how businesses, are drawn to the goods of each sector.
    let mut lift = [1.0_f64; 3];
    let mut need_of = [1.0_f64; 3];
    // Where farm goods are cheap, a dollar buys more than a dollar's worth of tonnes.
    let mut cheap = [1.0_f64; 3];
    let mut fit = [[0.0; 3]; 2];
    let mut cost = 1.0;
    let mut wear = 0.0;
    let head = {
        // The wealth at which an average person spends what homes spend.
        let net: f64 = exports.iter().sum::<f64>() - imports.iter().sum::<f64>();
        let homes_all = (added - (government - gifts) - invest - net).max(added * 0.3);
        let per_head = homes_all / people;
        let cost_at = |w: i64| t.needs.iter().map(|n| n.spend_at(w)).sum::<i64>() as f64 / 1000.0;
        (1..99)
            .map(|w| w * 100)
            .find(|w| cost_at(*w) >= per_head)
            .unwrap_or(9900)
    };
    let mut base_homes = vec![0.0; ECO_GOODS];
    for n in &t.needs {
        let all: i64 = n.goods.iter().map(|g| g.1).sum();
        for (g, w) in &n.goods {
            base_homes[*g] += n.spend_at(head) as f64 / 1000.0 * people * *w as f64 / all as f64;
        }
    }
    let centre = t.maker[ECO_TRADE];
    let points_like = ECO_ALL;
    for round in 0..120 {
        // What offices and bases use, given what they pay their people.
        let mut used = vec![0.0; ECO_PRICED];
        let mut fixed = vec![0.0; ECO_PRICED];
        for k in &kinds {
            let (info, r) = (&t.kinds[k.kind], recipe(k));
            if k.out <= 0.0 {
                continue;
            }
            if info.public() {
                let inputs: f64 = r.uses.iter().map(|(g, v)| *v as f64 * usage[*g]).sum();
                let level = inputs + r.pay as f64 * wage;
                for (g, v) in &r.uses {
                    used[*g] += k.out / level.max(1.0) * *v as f64 * usage[*g];
                }
            } else {
                let made: f64 = r.out.iter().map(|o| o.1).sum::<i64>() as f64;
                for (g, v) in &r.uses {
                    used[*g] += k.out / made * *v as f64 * usage[*g];
                }
            }
        }
        // Works that turn mostly one thing into another, as refineries do, must earn their keep.
        let mut most = vec![1.8_f64; ECO_GOODS];
        for k in kinds.iter().filter(|k| k.out > 0.0) {
            let r = recipe(k);
            let made: f64 = r.out.iter().map(|o| o.1).sum::<i64>() as f64;
            let main = r.uses.iter().max_by_key(|u| u.1);
            let Some((g, v)) = main.filter(|u| u.0 < ECO_GOODS && !t.kinds[k.kind].public()) else {
                continue;
            };
            let rest: f64 = (r.uses.iter().filter(|u| u.0 != *g))
                .map(|(o, w)| *w as f64 * usage[*o])
                .sum();
            let room = (made * WORTH_WORKING - rest) / *v as f64;
            most[*g] = most[*g].min(room.max(0.5));
        }
        fixed[ECO_POINTS] = invest;
        // Homes buy what is left of the budget.
        for g in 0..ECO_GOODS {
            let sector = t.kinds[t.maker[g]].sector();
            homes[g] = base_homes[g] * taste[g] * lift[sector];
        }
        let slot = |id: usize| {
            t.goods
                .iter()
                .position(|x| x.id == ECO_LOCAL[id])
                .unwrap_or(0)
        };
        homes[slot(3)] = 0.0;
        homes[slot(4)] = 0.0;
        let net: f64 = exports.iter().sum::<f64>() - imports.iter().sum::<f64>();
        let public_cost: f64 = kinds
            .iter()
            .filter(|k| t.kinds[k.kind].public())
            .map(|k| k.out)
            .sum();
        let budget = (added - public_cost - health - schools - invest - net).max(added * 0.15);
        let all: f64 = homes.iter().sum::<f64>().max(1.0);
        for h in &mut homes {
            *h *= budget / all;
        }
        homes[slot(3)] = health;
        homes[slot(4)] = schools;
        // The output that meets it, and how thriftily goods must be used where output is known.
        for g in 0..ECO_PRICED {
            let (e, i) = if g < ECO_GOODS {
                (exports[g], imports[g])
            } else {
                (0.0, 0.0)
            };
            let homes_now = if g < ECO_GOODS { homes[g] } else { 0.0 };
            let use_now = used[g] + homes_now;
            let mut need = use_now + fixed[g] + e - i;
            if g < ECO_GOODS {
                let traded = t.goods[g].traded;
                let sector = t.kinds[t.maker[g]].sector();
                let scale = cheap[sector];
                let least = (e * 1.03 - i).max(if traded && !eco_needs_nature(g) {
                    0.02 * (use_now + e)
                } else {
                    0.0
                });
                let goal = match seed.output.get(&g) {
                    Some(v) => Some((*v as f64 * M * scale).max(least)),
                    // Published lists leave out only those who grow or dig none.
                    None if eco_needs_nature(g) => Some(0.0),
                    None if need < least => Some(least),
                    None => None,
                };
                if let Some(goal) = goal {
                    let home = goal + i - e;
                    let by = 1.0 + ((home / use_now.max(1.0)).clamp(0.5, 2.0) - 1.0) * 0.4;
                    // Nobody uses far more of a thing than the methods have a place for, or so much
                    // of it that the work costs more than it brings in: then less of it is made
                    // than was published.
                    usage[g] = (usage[g] * by).clamp(0.1, most[g]);
                    taste[g] = (taste[g] * by).clamp(0.05, 6.0);
                    need = if by > 1.001 { need.max(least) } else { goal };
                } else if g != points_like {
                    usage[g] = need_of[sector];
                }
            }
            out[g] = need.max(0.0);
        }
        let near: i64 = seed.near.iter().flatten().sum();
        let volume = exports.iter().chain(&imports).sum::<f64>() - near as f64 * M;
        out[ECO_TRADE] = volume * ECO_FEE as f64 / ECO_ONE as f64;
        // Which buildings make it.
        let own = &t.kinds[t.kind("subsistence").expect("smallholdings")];
        let own_made: f64 = own.recipe([0; 3]).out.iter().map(|o| o.1).sum::<i64>() as f64;
        let mut own_part = own_account / own_made;
        for (g, v) in &own.recipe([0; 3]).out {
            own_part = own_part.min(out[*g] * 0.7 / *v as f64);
        }
        for (g, v) in &own.recipe([0; 3]).out {
            out[*g] -= own_part * *v as f64;
        }
        let volts: i64 = seed.power.values().sum::<i64>().max(1);
        for k in &mut kinds {
            let info = &t.kinds[k.kind];
            if info.public() {
                continue;
            }
            k.out = match info.id.as_str() {
                "subsistence" => own_part * own_made,
                "haulage" => out[info.main] * 0.88,
                "airport" => out[info.main] * 0.12,
                _ if info.category == "power" => {
                    out[info.main] * seed.power.get(&k.kind).copied().unwrap_or(0) as f64
                        / volts as f64
                }
                _ if k.kind == t.maker[info.main] => out[info.main],
                _ => 0.0,
            };
        }
        // Compare sectors with the published shares and shift what homes buy.
        let now = wage;
        let value = |k: &KindPlan| {
            let (info, r) = (&t.kinds[k.kind], recipe(k));
            if k.kind == centre {
                let made = r.out[0].1 as f64;
                let inputs: f64 = r.uses.iter().map(|(g, v)| *v as f64 * usage[*g]).sum();
                k.out * (1.0 - inputs / made)
            } else if info.public() {
                let inputs: f64 = r.uses.iter().map(|(g, v)| *v as f64 * usage[*g]).sum();
                let pay = r.pay as f64 * now;
                k.out * pay / (pay + inputs).max(1.0)
            } else {
                let made: f64 = r.out.iter().map(|o| o.1).sum::<i64>() as f64;
                let inputs: f64 = r.uses.iter().map(|(g, v)| *v as f64 * usage[*g]).sum();
                k.out * (1.0 - inputs / made)
            }
        };
        let mut made = [0.0; 3];
        for k in &kinds {
            made[t.kinds[k.kind].sector()] += value(k);
        }
        fit = [[sector_added[0], sector_added[1], sector_added[2]], made];
        for s in 0..3 {
            let by = (sector_added[s] / made[s].max(1.0)).clamp(0.6, 1.6);
            lift[s] = (lift[s] * (1.0 + (by - 1.0) * 0.4)).clamp(0.4, 2.5);
            need_of[s] = if s == 1 {
                1.0
            } else {
                (need_of[s] * (1.0 + (by - 1.0) * 0.3)).clamp(0.4, 1.3)
            };
        }
        let miss = |s: usize| (sector_added[s] / made[s].max(1.0)).clamp(0.6, 1.6);
        cheap[0] = (cheap[0] * (1.0 + (miss(0) - 1.0) * 0.4)).clamp(0.05, 4.0);
        // Mines and power stations follow only when homes alone cannot make up the difference.
        if (lift[1] < 0.42 && miss(1) < 1.0) || (lift[1] > 0.6 && cheap[1] < 1.0 && miss(1) > 1.0) {
            cheap[1] = (cheap[1] * (1.0 + (miss(1) - 1.0) * 0.3)).clamp(0.4, 1.0);
        }
        // Hands: published employment, spread by what each method needs.
        let mut hands = [0.0; 3];
        for k in &mut kinds {
            let (info, r) = (&t.kinds[k.kind], recipe(k));
            let posts = r.all_posts as f64;
            k.workers = if k.out <= 0.0 {
                0.0
            } else if info.public() {
                let inputs: f64 = r.uses.iter().map(|(g, v)| *v as f64 * usage[*g]).sum();
                k.out / (inputs + r.pay as f64 * wage) * posts
            } else {
                k.out / r.out.iter().map(|o| o.1).sum::<i64>() as f64 * posts
            };
            hands[info.sector()] += if info.public() { 0.0 } else { k.workers };
        }
        let offices: f64 = kinds
            .iter()
            .filter(|k| t.kinds[k.kind].public())
            .map(|k| k.workers)
            .sum();
        // People on their own account make about half of what a paid farm hand makes.
        let own_hands = kinds
            .iter()
            .find(|k| t.kinds[k.kind].category == "subsistence")
            .map_or(0.0, |k| {
                (k.out / (0.5 * per_worker[0]).max(1.0)).min(seed.workers[0] as f64 * 0.85)
            });
        let own_out = kinds
            .iter()
            .find(|k| t.kinds[k.kind].category == "subsistence")
            .map_or(0.0, |k| k.workers);
        hands[0] -= own_out;
        for k in &mut kinds {
            let info = &t.kinds[k.kind];
            let s = info.sector();
            if info.category == "subsistence" {
                k.workers = own_hands;
            } else if !info.public() {
                let there = seed.workers[s] as f64
                    - if s == 0 { own_hands } else { 0.0 }
                    - if s == 2 {
                        offices.min(seed.workers[2] as f64 * 0.7)
                    } else {
                        0.0
                    };
                k.workers *= there.max(1.0) / hands[s].max(1.0);
            }
        }
        // One wage for the country, less where a worker makes less than it.
        let mut paid = 0.0;
        for k in &kinds {
            let (info, r) = (&t.kinds[k.kind], recipe(k));
            if info.category != "subsistence" && k.workers > 0.0 {
                let units = r.pay as f64 / r.all_posts as f64 * k.workers;
                paid += if info.public() {
                    units * wage
                } else {
                    units * wage.min(0.8 * value(k) / units)
                };
            }
        }
        wage *= 1.0
            + ((added * WAGE_PART * (1.0 - own_account / added) / paid.max(1.0)).clamp(0.7, 1.4)
                - 1.0)
                * 0.4;
        // Wear and tear takes part of all building; the cost of building is set to match.
        wear = 0.0;
        for k in &kinds {
            let info = &t.kinds[k.kind];
            if info.category == "subsistence" {
                continue;
            }
            let worth = if info.public() {
                recipe(k).pay as f64 * 2000.0 / 5000.0 * k.workers
            } else {
                value(k)
            };
            wear += worth * info.capital as f64 / 10.0 / info.life as f64;
        }
        cost = (invest * seed.wear as f64 / 1000.0 / wear.max(1.0)).clamp(0.05, 3.0);
        wear *= cost;
        let _ = round;
    }
    let mut taxes = [0.0; 5];
    let paid: f64 = kinds
        .iter()
        .filter(|k| t.kinds[k.kind].category != "subsistence" && k.workers > 0.0)
        .map(|k| recipe(k).pay as f64 / recipe(k).all_posts as f64 * k.workers * wage)
        .sum::<f64>()
        .min(added * 0.8);
    taxes[0] = taxes_all * TAX_MIX[0] / paid;
    taxes[1] = goods_tax / (homes.iter().sum::<f64>() - gifts).max(1.0);
    taxes[3] = taxes_all * TAX_MIX[3] / paid;
    taxes[2] = taxes_all * TAX_MIX[2];
    Plan {
        kinds,
        homes,
        exports,
        imports,
        usage,
        taste,
        points: invest,
        wear,
        cost,
        wage,
        taxes,
        spend_public: taxes_all,
        lift,
        need_of,
        cheap,
        fit,
        base_homes,
    }
}
/// How much of a kind of work a province draws, against its size.
fn pull(k: &EcoKind, p: &EcoPlaceSeed, special: bool, coast: bool) -> f64 {
    let known = p.known_for.contains(&k.main);
    let base = match k.category.as_str() {
        "farm" | "subsistence" => p.labour as f64 * 1000.0 / p.economy.max(1) as f64,
        "military" | "government" => p.labour as f64,
        _ => p.labour as f64 * p.economy as f64 / 1000.0,
    };
    let base = if k.limit == "coast" && coast && !p.coast {
        0.0
    } else {
        base
    };
    let digs = k.limit.starts_with("deposit");
    match (known, special) {
        (true, _) => base * 5.0,
        (false, true) if digs => 0.0,
        _ => base,
    }
}
/// Works stand together: a country with few of a kind has them in few provinces, not a little of
/// everything everywhere. Provinces known for the goods come first, then size and a fixed
/// choice by name. AUTHORED, for published figures say nothing about it.
fn gather(info: &EcoKind, k: &KindPlan, rows: &[EcoPlaceSeed], pulls: &mut [f64]) {
    let works = matches!(info.category.as_str(), "industry" | "mine")
        || eco_needs_nature(info.main)
        || matches!(info.id.as_str(), "nuclear_power" | "software_house");
    if !works || rows.len() < 2 {
        return;
    }
    let posts = info.recipe(k.method).all_posts as f64;
    let sites = ((k.workers / posts / 1.5).ceil() as usize).clamp(1, rows.len());
    // Even large trades leave some provinces out.
    let sites = sites.min((rows.len() * 2).div_ceil(3));
    let luck = |p: &EcoPlaceSeed| -> f64 {
        let seed = p.id.bytes().chain(info.id.bytes());
        let mix = seed.fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
        0.4 + ((mix >> 32) % 1000) as f64 / 500.0
    };
    let mut order: Vec<usize> = (0..rows.len()).filter(|i| pulls[*i] > 0.0).collect();
    order.sort_by(|a, b| {
        let rank = |i: usize| pulls[i] * luck(&rows[i]);
        rank(*b).total_cmp(&rank(*a)).then(a.cmp(b))
    });
    for i in order.into_iter().skip(sites) {
        pulls[i] = 0.0;
    }
}
/// Bring customs records, which count differently in every country, in line with the balance of
/// each national account and with each other: the world buys what it sells of every good.
pub fn eco_level_seeds(seeds: &[EcoLandSeed]) -> Vec<EcoLandSeed> {
    let float = |v: &Vec<i64>| -> Vec<f64> { v.iter().map(|x| *x as f64).collect() };
    let sum = |v: &[f64]| v.iter().sum::<f64>();
    let mut e: Vec<Vec<f64>> = seeds.iter().map(|s| float(&s.exports)).collect();
    let mut i: Vec<Vec<f64>> = seeds.iter().map(|s| float(&s.imports)).collect();
    // Customs say which goods, national accounts how much: goods that only pass through a port
    // are left out there.
    let sizes: Vec<f64> = (0..seeds.len())
        .map(|c| match seeds[c].turnover {
            0 => sum(&e[c]) + sum(&i[c]),
            known => known as f64,
        })
        .collect();
    let off = seeds.iter().map(|s| s.net as f64).sum::<f64>() / sum(&sizes).max(1.0);
    for _ in 0..80 {
        for (c, seed) in seeds.iter().enumerate() {
            let most = sizes[c] * 0.9;
            let net = (seed.net as f64 - off * sizes[c]).clamp(-most, most);
            let (by_e, by_i) = (
                (sizes[c] + net) / 2.0 / sum(&e[c]).max(1.0),
                (sizes[c] - net) / 2.0 / sum(&i[c]).max(1.0),
            );
            e[c].iter_mut().for_each(|v| *v *= by_e);
            i[c].iter_mut().for_each(|v| *v *= by_i);
        }
        for g in 0..ECO_GOODS {
            let (a, b) = (
                e.iter().map(|v| v[g]).sum::<f64>(),
                i.iter().map(|v| v[g]).sum::<f64>(),
            );
            let mid = (a + b) / 2.0;
            if a > 0.0 && b > 0.0 {
                e.iter_mut().for_each(|v| v[g] *= mid / a);
                i.iter_mut().for_each(|v| v[g] *= mid / b);
            }
        }
    }
    let whole_row = |v: &Vec<f64>| v.iter().map(|x| whole(*x)).collect();
    let mut out = seeds.to_vec();
    for (c, s) in out.iter_mut().enumerate() {
        s.exports = whole_row(&e[c]);
        s.imports = whole_row(&i[c]);
    }
    for (market, members, inside) in ECO_UNIONS {
        let members: Vec<&str> = members.split(' ').collect();
        eco_join_seeds(&mut out, market, &members, inside);
    }
    out
}
/// What the plan of a country looks like, for whoever checks it.
pub fn eco_plan_report(seed: &EcoLandSeed) -> String {
    use std::fmt::Write as _;
    let (t, p) = (eco_table(), plan(seed));
    let mut s = String::new();
    let _ = writeln!(
        s,
        "lift {:.2?} need {:.2?} cheap {:.2?} fit {:?}",
        p.lift,
        p.need_of,
        p.cheap,
        p.fit.map(|r| r.map(|v| (v / 1e9) as i64))
    );
    let _ = writeln!(
        s,
        "wage {:.0} cost {:.3} wear {:.0}M points {:.0}M taxes {:.3?}",
        p.wage,
        p.cost,
        p.wear / M,
        p.points / M,
        p.taxes
    );
    for k in &p.kinds {
        let info = &t.kinds[k.kind];
        let g = info.main;
        let r = info.recipe(k.method);
        let made: f64 = r.out.iter().map(|o| o.1).sum::<i64>() as f64;
        let uses: f64 = r.uses.iter().map(|(g, v)| *v as f64 * p.usage[*g]).sum();
        let _ = write!(
            s,
            "{:18} out {:>9.0}M added {:.2} hands {:>10.0} {:?}",
            info.id,
            k.out / M,
            1.0 - uses / made,
            k.workers,
            k.method
        );
        if g < ECO_GOODS {
            let _ = write!(
                s,
                " homes {:>8.0} exp {:>7.0} ({}) imp {:>7.0} usage {:.2} taste {:.2} base {:.0} published {:?}",
                p.homes[g] / M,
                p.exports[g] / M,
                seed.exports[g],
                p.imports[g] / M,
                p.usage[g],
                p.taste[g],
                p.base_homes[g] / M,
                seed.output.get(&g)
            );
        }
        s.push('\n');
    }
    s
}
/// World totals by good: made, bought by homes with and without fitting, and the average factors.
pub fn eco_world_report(seeds: &[EcoLandSeed]) -> String {
    use std::fmt::Write as _;
    let t = eco_table();
    let seeds = eco_level_seeds(seeds);
    let plans: Vec<(i64, i64, Plan)> = seeds
        .iter()
        .map(|s| {
            let people: i64 = s.places.iter().map(|p| p.people).sum();
            (s.gdp * 1_000_000 / people.max(1), s.gdp, plan(s))
        })
        .collect();
    let mut s = String::new();
    for g in 0..ECO_GOODS {
        let _ = write!(s, "{:14}", t.goods[g].id);
        for rich in [true, false] {
            let (mut out, mut homes, mut base, mut b2b, mut raw) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for (_, _, p) in plans.iter().filter(|p| (p.0 > 8000) == rich) {
                for k in p.kinds.iter().filter(|k| k.out > 0.0) {
                    let (info, r) = (&t.kinds[k.kind], t.kinds[k.kind].recipe(k.method));
                    if info.main == g {
                        out += k.out;
                    }
                    let of = r.uses.iter().find(|u| u.0 == g).map_or(0.0, |u| u.1 as f64);
                    let level = if info.public() {
                        r.uses
                            .iter()
                            .map(|(g, v)| *v as f64 * p.usage[*g])
                            .sum::<f64>()
                            + r.pay as f64 * p.wage
                    } else {
                        r.out.iter().map(|o| o.1).sum::<i64>() as f64
                    };
                    raw += k.out / level * of;
                    b2b += k.out / level * of * p.usage[g];
                }
                homes += p.homes[g];
                base += p.base_homes[g];
            }
            let _ = write!(
                s,
                " | out {:>7.1} homes {:>7.1} of {:>7.1} b2b {:>7.1} of {:>7.1} ({:>5.2})",
                out / 1e9,
                homes / 1e9,
                base / 1e9,
                b2b / 1e9,
                raw / 1e9,
                b2b / raw.max(1.0)
            );
        }
        s.push('\n');
    }
    s
}
/// Share of what a business makes that its goods may cost on the first day.
const WORTH_WORKING: f64 = 0.97;
impl EcoState {
    pub fn opening(seeds: &[EcoLandSeed]) -> Self {
        let mut s = Self::default();
        let seeds = &eco_level_seeds(seeds);
        for seed in seeds {
            s.open_land(seed);
        }
        s.places.sort_by(|a, b| a.id.cmp(&b.id));
        let ids: std::collections::BTreeSet<String> = s
            .lands
            .iter()
            .flat_map(|(c, l)| [c.clone(), l.market.clone()])
            .collect();
        let empty = |id: String| EcoMarket {
            id,
            prices: vec![ECO_ONE; ECO_PRICED],
            buys: vec![0; ECO_PRICED],
            sells: vec![0; ECO_PRICED],
            till: 0,
        };
        s.markets = ids.into_iter().map(empty).collect();
        s.world = Some(empty("world".into()));
        s.level_trade();
        s.count_centres();
        s.settle();
        for round in 0..4 {
            s.reopen(seeds, round > 0);
        }
        s.build_week();
        s
    }
    /// Try a first week and open the books on what businesses really earn in it, after merchants,
    /// importers and builders have been paid.
    /// Later rounds also balance the budget: what a state would pile up, businesses put aside for
    /// building instead, and what homes lose by that comes back to them as pensions and help.
    fn reopen(&mut self, seeds: &[EcoLandSeed], balance: bool) {
        let mut trial = self.clone();
        trial.build_week();
        trial.run_week();
        for (p, tried) in self.places.iter_mut().zip(&trial.places) {
            for (b, t) in p.buildings.iter_mut().zip(&tried.buildings) {
                if b.info().public() || b.is_informal() {
                    continue;
                }
                // The books move an eighth of the way each week.
                b.profit += (t.profit - b.profit) * 8;
                b.sales += (t.sales - b.sales) * 8;
                // Where the work brings in less than it costs, people earn less from the first day,
                // or half the sugar estates of Cuba would close in the first year.
                let bill = b.wages();
                if b.profit < 0 && bill > 0 {
                    let cut = eco_part(-b.profit, 1000, bill).min(200);
                    b.wage -= b.wage * cut / 1000;
                    b.profit += bill - b.wages();
                }
                b.cash = b.reserve();
            }
        }
        for seed in seeds {
            let mut land = self.lands.remove(&seed.code).expect("a country");
            let mut places: Vec<EcoPlace> = vec![];
            for row in &seed.places {
                let at = self.places.iter().position(|p| p.id == row.id);
                places.push(self.places.swap_remove(at.expect("a place")));
            }
            let flows = &trial.lands[&seed.code].flows;
            let gap = (flows.revenue() - flows.outlays) as f64 / flows.dividends.max(1) as f64;
            let kept = balance.then(|| land.reinvest as f64 / ECO_ONE as f64 + gap);
            self.open_homes(seed, &plan(seed), &mut land, &mut places, Some(kept));
            self.lands.insert(seed.code.clone(), land);
            self.places.extend(places);
        }
        self.places.sort_by(|a, b| a.id.cmp(&b.id));
    }
    /// Try a first week, see what every counter lacks or has left, and let its makers work so much
    /// better or worse. After a few rounds the campaign opens with orders met.
    fn settle(&mut self) {
        let t = eco_table();
        for _ in 0..8 {
            let mut trial = self.clone();
            trial.build_week();
            trial.run_week();
            for (p, tried) in self.places.iter_mut().zip(&trial.places) {
                let shared = trial.market_of(&p.land).expect("a market");
                let home = trial.market_at(&p.land).expect("a market");
                for b in &mut p.buildings {
                    let main = b.info().main;
                    if main >= ECO_PRICED || b.is_informal() {
                        continue;
                    }
                    let (buys, sells) = match t.local[main] {
                        Some(slot) => (tried.local_buys[slot], tried.local_sells[slot]),
                        None => {
                            let m = if main == ECO_POINTS { home } else { shared };
                            (m.buys[main], m.sells[main])
                        }
                    };
                    let by = eco_part(buys, 1000, sells.max(1)).clamp(500, 2000);
                    b.skill = eco_part(b.skill, by, 1000).clamp(500, 60_000);
                    b.sales = eco_part(b.sales, by, 1000);
                }
            }
            // Published trade can bring in more of a thing than the methods have a use for. What
            // would find no buyer is neither imported nor dug up.
            for (code, l) in &mut self.lands {
                let market = trial.market_of(code).expect("a market");
                for (g, v) in l.imports.iter_mut().enumerate() {
                    if market.sells[g] > market.buys[g] {
                        *v = eco_part(*v, market.buys[g], market.sells[g]);
                    }
                }
            }
            self.level_trade();
        }
        self.count_centres();
    }
    /// The world buys what it sells: scale imports of each good to its exports.
    fn level_trade(&mut self) {
        for g in 0..ECO_GOODS {
            let e: i64 = self.lands.values().map(|l| l.exports[g]).sum();
            let i: i64 = self.lands.values().map(|l| l.imports[g]).sum();
            if e < i {
                for l in self.lands.values_mut() {
                    l.imports[g] = eco_part(l.imports[g], e, i);
                }
            } else if i < e {
                for l in self.lands.values_mut() {
                    l.exports[g] = eco_part(l.exports[g], i, e);
                }
            }
        }
    }
    fn open_land(&mut self, seed: &EcoLandSeed) {
        let t = eco_table();
        let plan = plan(seed);
        let rows = &seed.places;
        let coast = rows.iter().any(|p| p.coast);
        // Hands by kind and province: kinds keep their total, provinces their workforce.
        let mut hands: Vec<Vec<f64>> = plan
            .kinds
            .iter()
            .map(|k| {
                let info = &t.kinds[k.kind];
                let special = rows.iter().any(|p| p.known_for.contains(&info.main));
                let mut pulls: Vec<f64> =
                    rows.iter().map(|p| pull(info, p, special, coast)).collect();
                gather(info, k, rows, &mut pulls);
                let all: f64 = pulls.iter().sum::<f64>().max(1.0);
                pulls.iter().map(|v| v / all * k.workers).collect()
            })
            .collect();
        let busy: Vec<f64> = rows
            .iter()
            .map(|p| (p.labour - p.idle).max(1) as f64)
            .collect();
        let all_busy: f64 = busy.iter().sum();
        let all_hands: f64 = plan.kinds.iter().map(|k| k.workers).sum::<f64>().max(1.0);
        for _ in 0..40 {
            for p in 0..rows.len() {
                let now: f64 = hands.iter().map(|h| h[p]).sum::<f64>().max(1.0);
                let by = busy[p] / all_busy * all_hands / now;
                hands.iter_mut().for_each(|h| h[p] *= by);
            }
            for (h, k) in hands.iter_mut().zip(&plan.kinds) {
                let now: f64 = h.iter().sum::<f64>().max(1.0);
                h.iter_mut().for_each(|v| *v *= k.workers / now);
            }
        }
        // Better placed provinces make more with the same hands.
        let mut places: Vec<EcoPlace> = vec![];
        for (i, p) in rows.iter().enumerate() {
            let fit =
                busy[i] / all_busy * all_hands / hands.iter().map(|h| h[i]).sum::<f64>().max(1.0);
            let mut buildings = vec![];
            for (h, k) in hands.iter().zip(&plan.kinds) {
                let (info, workers) = (&t.kinds[k.kind], h[i] * fit);
                let r = info.recipe(k.method);
                let staff = whole(workers);
                if staff < 1 || k.out <= 0.0 {
                    continue;
                }
                let size = (staff * 100 + r.all_posts - 1) / r.all_posts;
                let best: f64 = h
                    .iter()
                    .zip(rows)
                    .map(|(v, q)| v * (0.4 + 0.6 * q.economy as f64 / 1000.0))
                    .sum::<f64>()
                    .max(1.0);
                // What this province makes of the national output.
                let own = k.out * h[i] * (0.4 + 0.6 * p.economy as f64 / 1000.0) / best;
                let made: f64 = r.out.iter().map(|o| o.1).sum::<i64>() as f64;
                let level = own / made / (staff as f64 / r.all_posts as f64);
                let skill = if info.public() {
                    1.0
                } else {
                    level * eco_scale(0) as f64
                        / eco_scale(if info.category == "subsistence" {
                            0
                        } else {
                            size
                        }) as f64
                };
                let units = r.pay as f64 / r.all_posts as f64 * staff as f64;
                let inputs: f64 = r.uses.iter().map(|(g, v)| *v as f64 * plan.usage[*g]).sum();
                let added = own * (1.0 - inputs / made);
                let wage = if info.public() {
                    plan.wage
                } else {
                    plan.wage.min(0.8 * added / units)
                };
                buildings.push(EcoBuilding {
                    kind: k.kind as u8,
                    method: k.method,
                    size,
                    staff,
                    wage: whole(wage / YEAR * 100.0).max(1),
                    skill: whole(skill * ECO_ONE as f64).max(1),
                    cash: 0,
                    input: 1000,
                    sold: 1000,
                    sales: whole(own / YEAR),
                    profit: 0,
                    state: 0,
                    abroad: 0,
                    taken: 0,
                    fixed: false,
                });
            }
            let mut place = EcoPlace {
                id: p.id.clone(),
                land: seed.code.clone(),
                buildings,
                local: [ECO_ONE; ECO_LOCALS],
                local_buys: [0; ECO_LOCALS],
                local_sells: [0; ECO_LOCALS],
                roads: 0,
                hands: 1000,
                spare: true,
                schooling: p.schooling,
                people: p.people,
                limits: BTreeMap::new(),
                idle: 0,
            };
            place.open_limits(p.coast, &p.known_for);
            place.open_roads(p.infrastructure);
            places.push(place);
        }
        let rate = |v: f64| whole(v * ECO_ONE as f64);
        let week = |v: f64| whole(v / YEAR);
        let inside = |side: usize| seed.near[side].iter().sum::<i64>();
        let far = |all: &[f64], side: usize| -> Vec<i64> {
            all.iter()
                .enumerate()
                .map(|(g, v)| v - seed.near[side].get(g).copied().unwrap_or(0) as f64 * M)
                .map(|v| week(v.max(0.0)))
                .collect()
        };
        let gdp = seed.gdp as f64 * M;
        let all_people: i64 = rows.iter().map(|p| p.people).sum::<i64>().max(1);
        let net: f64 = plan.exports.iter().sum::<f64>() - plan.imports.iter().sum::<f64>();
        // Foreign savings pay for most of what is built where the country buys more than it sells. What
        // is more than that is sent to homes, by relatives at work abroad and by donors.
        let built = (plan.points * 0.85 - plan.wear).max(0.0) * 0.7;
        let lent = (-net).min(built);
        let sent = (-net - lent).max(0.0);
        let mut land = EcoLand {
            market: seed.market.clone(),
            treasury: week(plan.spend_public) * 8,
            pool: 0,
            invest: 0,
            taxes: EcoTaxes {
                wages: rate(plan.taxes[0]),
                goods: rate(plan.taxes[1]),
                payroll: rate(plan.taxes[3]),
                dividends: 0,
                land: 0,
            },
            base_tax: rate(plan.taxes[1]),
            auto_taxes: true,
            transfers: seed.transfers * 10,
            pays: 1000,
            free_health: seed.free_health,
            free_schooling: seed.free_schools,
            usage: plan
                .usage
                .iter()
                .map(|v| whole(v * 1000.0).max(1))
                .collect(),
            tastes: plan
                .taste
                .iter()
                .map(|v| whole(v * 1000.0).max(1))
                .collect(),
            cost: whole(plan.cost * 1000.0).max(1),
            habits: vec![1000; ECO_NEEDS],
            works: seed.investment * 3 / 2,
            reinvest: 0,
            put_back: None,
            growth: EcoGrowth::default(),
            lending: (lent / gdp * M) as i64,
            sent_home: week(sent),
            arrived: week(sent),
            abroad: 0,
            rate: ECO_ONE,
            exports: far(&plan.exports, 0),
            imports: far(&plan.imports, 1),
            duties: BTreeMap::new(),
            duties_out: BTreeMap::new(),
            fee: ECO_FEE,
            border: EcoBorder::default(),
            usual: None,
            usual_real: 0,
            stance: 0,
            trade_gap: (0, 0),
            aid: 0,
            owed: 0,
            crowded: false,
            weather: EcoWeather::default(),
            stores: BTreeMap::new(),
            classes: vec![],
            near: vec![],
            issued: 0,
            money_weeks: 0,
            flows: EcoFlows {
                gdp: week(gdp),
                real: week(gdp),
                exports: far(&plan.exports, 0).iter().sum(),
                imports: far(&plan.imports, 1).iter().sum(),
                near: week((inside(0) - inside(1)) as f64 * M),
                homes: week(plan.homes.iter().sum()),
                taxes: week(plan.spend_public),
                outlays: week(plan.spend_public),
                tax_wages: week(plan.spend_public * TAX_MIX[0]),
                tax_goods: week(plan.spend_public * TAX_MIX[1]),
                tax_payroll: week(plan.spend_public * TAX_MIX[3]),
                ..EcoFlows::default()
            },
            last: EcoFlows::default(),
            price_level: ECO_ONE,
            queue: vec![],
            centres: 0,
            at_work: seed.workers.iter().sum(),
            elders: rows
                .iter()
                .map(|p| (p.id.clone(), eco_part(p.people, 1_000_000, all_people)))
                .collect(),
            officials: true,
            subsidies: Default::default(),
            offers: BTreeMap::new(),
            thrifts: BTreeMap::new(),
            known: seed.known.clone(),
        };
        // What stands wears out as fast as national accounts say.
        let wears: i64 = places
            .iter()
            .flat_map(|p| &p.buildings)
            .map(|b| eco_part(b.level_cost(land.cost), b.size, 100 * b.info().life))
            .sum();
        land.cost = whole(land.cost as f64 * plan.wear / wears.max(1) as f64).max(1);
        self.open_homes(seed, &plan, &mut land, &mut places, None);
        self.lands.insert(seed.code.clone(), land);
        self.places.extend(places);
    }
    /// Incomes, savings and habits that make homes order exactly what the plan sells them.
    fn open_homes(
        &mut self,
        seed: &EcoLandSeed,
        plan: &Plan,
        land: &mut EcoLand,
        places: &mut [EcoPlace],
        // After a trial week: the part of profits to put back, if that is known already.
        tried: Option<Option<f64>>,
    ) {
        land.taxes.wages = whole(plan.taxes[0] * ECO_ONE as f64);
        land.taxes.payroll = whole(plan.taxes[3] * ECO_ONE as f64);
        land.transfers = seed.transfers * 10;
        open_owners(&seed.code, land, places);
        // Profits first: they set the tax on dividends and the part that is put back.
        let (mut profits, mut state) = (0, 0);
        for p in places.iter_mut() {
            for b in p
                .buildings
                .iter_mut()
                .filter(|b| !b.info().public() && !b.is_informal())
            {
                if tried.is_some() {
                    profits += b.profit.max(0);
                    state += eco_part(b.profit.max(0), b.state, 1000);
                    continue;
                }
                let (k, r) = (b.info(), b.recipe());
                let made: i64 = r.out.iter().map(|o| o.1).sum();
                let inputs: i64 = r
                    .uses
                    .iter()
                    .map(|(g, v)| eco_part(*v, land.usage[*g], 1000))
                    .sum();
                let wear = eco_part(b.level_cost(land.cost), b.size, 100 * k.life * ECO_WEEKS);
                let wages = b.wages();
                let bought = eco_part(b.sales, inputs, made);
                let payroll = eco_part(wages, land.taxes.payroll, ECO_ONE);
                b.profit = b.sales - bought - wear - wages - payroll;
                b.cash = (bought + wear + wages + payroll) * ECO_RESERVE_WEEKS;
                profits += b.profit.max(0);
                state += eco_part(b.profit.max(0), b.state, 1000);
            }
        }
        // What the state earns as an owner takes the place of taxes: on dividends first, then on
        // pay, and what is still left goes to homes.
        let (profits, state) = (profits as f64, state as f64);
        let own = (profits - state).max(1.0);
        let private = (plan.points * 0.85 - plan.wear) / YEAR
            - land.lending as f64 / M * land.flows.gdp as f64;
        let due = plan.taxes[2] / YEAR;
        let (mut tax, mut put_back, mut spare) = (0.0, 0.3, 0.0);
        for _ in 0..8 {
            // Profits seldom stay as high as on the first day.
            let earned = state * (1.0 - put_back) * 0.8;
            let less = f64::min(earned, due * 0.8);
            spare = earned - less;
            tax = f64::min((due - less) / own, 0.6);
            put_back = tried
                .flatten()
                .unwrap_or_else(|| private / (own * (1.0 - tax) + state).max(1.0))
                .clamp(0.02, 0.85);
        }
        land.taxes.dividends = whole(tax * ECO_ONE as f64);
        land.reinvest = whole(put_back * ECO_ONE as f64);
        for (part, rate) in [
            (TAX_MIX[0], &mut land.taxes.wages),
            (TAX_MIX[3], &mut land.taxes.payroll),
        ] {
            let sum = plan.spend_public * part / YEAR;
            let less = spare.min(sum * 0.6);
            spare -= less;
            *rate = whole(*rate as f64 * (1.0 - less / sum.max(1.0)));
        }
        land.transfers += whole(spare / land.flows.gdp.max(1) as f64 * ECO_ONE as f64);
        land.pool = whole((plan.points * 0.85 - plan.wear).max(0.0) / YEAR) * ECO_POOL_WEEKS;
        land.invest = land.pool / ECO_POOL_WEEKS;
        // Homes must have what the plan lets them spend, or they would hoard or go hungry from the
        // first day. Gifts from the state make up the difference, and where homes have too much
        // the tax on pay does.
        let priced = |g: usize| {
            (1.0 + land.taxes.goods as f64 / ECO_ONE as f64) * (1000 - land.free(g)) as f64 / 1000.0
        };
        let want: f64 = (plan.homes.iter().enumerate())
            .map(|(g, v)| v * priced(g) / YEAR)
            .sum();
        let mut orders = open_incomes(seed, land, places);
        for _ in 0..4 {
            let homes = orders.iter().flat_map(|(_, h)| &h.folk);
            let have = homes.map(|f| f.income).sum::<i64>() as f64;
            let gdp = land.flows.gdp.max(1) as f64;
            let gifts = land.transfers as f64 / ECO_ONE as f64 * gdp;
            // Some gifts always remain: pensions and help for those without work.
            let more = (want - have).max(-gifts * 0.7);
            land.transfers += whole(more / gdp * ECO_ONE as f64);
            let paid: i64 = places
                .iter()
                .flat_map(|p| &p.buildings)
                .filter(|b| !b.is_informal())
                .map(EcoBuilding::wages)
                .sum();
            let left = (have + more - want).max(0.0);
            land.taxes.wages = (land.taxes.wages
                + whole(left / paid.max(1) as f64 * ECO_ONE as f64))
            .min(ECO_ONE * 6 / 10);
            orders = open_incomes(seed, land, places);
        }
        let homes = orders.iter().flat_map(|(_, h)| &h.folk);
        let savings: i64 = homes.map(|f| f.savings).sum();
        fit_habits(plan, land, &mut orders);
        // Money that is there keeps being enough for the output that is there.
        let cash: i64 = places
            .iter()
            .flat_map(|p| &p.buildings)
            .map(|b| b.cash)
            .sum();
        let money = cash + savings + land.pool + land.treasury;
        land.money_weeks = eco_part(money, 100, land.flows.gdp.max(1));
        self.people.0.extend(orders);
    }
}
/// What the people of each province earn and receive in the first week.
fn open_incomes(seed: &EcoLandSeed, land: &EcoLand, places: &[EcoPlace]) -> Vec<(String, EcoHome)> {
    let mut orders: Vec<(String, EcoHome)> = vec![];
    for (p, row) in places.iter().zip(&seed.places) {
        let mut home = EcoHome {
            people: row.people,
            schooling: row.schooling,
            resting: eco_part(row.idle, 600, row.labour.max(1)),
            ..EcoHome::default()
        };
        let mut pay = [0; ECO_JOBS];
        let mut gains = [0; ECO_JOBS];
        let mut heads = [0; ECO_JOBS];
        for b in &p.buildings {
            let r = b.recipe();
            if b.is_informal() {
                heads[eco_job::INFORMAL] += b.staff;
                gains[eco_job::INFORMAL] += b.sales;
                continue;
            }
            for (j, n) in heads.iter_mut().enumerate() {
                *n += eco_part(b.staff, r.posts[j], r.all_posts);
            }
            share_wages(r, b.wages(), &mut pay);
            if !b.info().public() {
                let own = eco_part(b.profit.max(0), 1000 - b.state, 1000);
                let net = eco_part(own, ECO_ONE - land.taxes.dividends, ECO_ONE);
                share_gains(
                    b.info(),
                    net - eco_part(net, land.reinvest, ECO_ONE),
                    &mut gains,
                );
            }
        }
        heads[eco_job::IDLE] = (row.labour - heads.iter().sum::<i64>()).max(row.idle / 2);
        // Owners who are not there leave their income to whoever runs the business.
        for j in 0..ECO_JOBS {
            if heads[j] == 0 {
                let to = people::heir(j, |j| heads[j] > 0).unwrap_or(j);
                let (paid, gained) = (std::mem::take(&mut pay[j]), std::mem::take(&mut gains[j]));
                pay[to] += paid;
                gains[to] += gained;
            }
        }
        let gift = eco_part(
            eco_part(land.flows.gdp, land.transfers, ECO_ONE),
            land.elders[&p.id],
            1_000_000,
        ) + eco_part(land.sent_home, land.elders[&p.id], 1_000_000);
        let weight = |j: usize| heads[j] * if j == eco_job::IDLE { 4 } else { 1 };
        let all: i64 = (0..ECO_JOBS).map(weight).sum::<i64>().max(1);
        for j in 0..ECO_JOBS {
            let income = pay[j] - eco_part(pay[j], land.taxes.wages, ECO_ONE)
                + gains[j]
                + eco_part(gift, weight(j), all);
            home.folk[j].workers = heads[j];
            home.folk[j].income = income;
            home.folk[j].savings = income * ECO_SAVED_WEEKS;
            home.folk[j].got = income;
        }
        orders.push((p.id.clone(), home));
    }
    orders
}
/// Set wealth from income, and habits and tastes from what the plan sells to homes.
fn fit_habits(plan: &Plan, land: &mut EcoLand, homes: &mut [(String, EcoHome)]) {
    let t = eco_table();
    let mut taste: Vec<f64> = plan.taste.clone();
    let mut habit = [1.0; ECO_NEEDS];
    let price = |g: usize| {
        (1.0 + land.taxes.goods as f64 / ECO_ONE as f64) * (1000 - land.free(g)) as f64 / 1000.0
    };
    for _ in 0..60 {
        let mut costs = [0.0; ECO_NEEDS];
        let mut shares: Vec<Vec<(usize, f64)>> = vec![];
        for (n, need) in t.needs.iter().enumerate() {
            let w: Vec<(usize, f64)> = need
                .goods
                .iter()
                .map(|(g, u)| (*g, *u as f64 * taste[*g] / price(*g).max(0.01)))
                .collect();
            let all: f64 = w.iter().map(|x| x.1).sum::<f64>().max(1e-9);
            let row: Vec<(usize, f64)> = w.into_iter().map(|(g, v)| (g, v / all)).collect();
            costs[n] = row.iter().map(|(g, s)| s * price(*g).max(0.01)).sum();
            shares.push(row);
        }
        let mut want = [0.0; ECO_NEEDS];
        for (_, home) in homes.iter_mut() {
            let labour = home.labour().max(1);
            let (people, folk) = (home.people, &mut home.folk);
            for f in folk.iter_mut().filter(|f| f.workers > 0) {
                let heads = (people as f64 * f.workers as f64 / labour as f64).max(1.0);
                let each = f.income.max(0) as f64 * YEAR / heads;
                let cost = |w: i64| -> f64 {
                    (0..ECO_NEEDS)
                        .map(|n| t.needs[n].spend_at(w) as f64 / 1000.0 * costs[n] * habit[n])
                        .sum()
                };
                let (mut a, mut b) = (0, 9900);
                while b - a > 1 {
                    let mid = (a + b) / 2;
                    if cost(mid) <= each { a = mid } else { b = mid }
                }
                f.wealth = a;
                for (n, w) in want.iter_mut().enumerate() {
                    *w += t.needs[n].spend_at(a) as f64 / 1000.0 * habit[n] * heads;
                }
            }
        }
        let habit_before = habit;
        let mut sold = vec![0.0; ECO_GOODS];
        for (n, row) in shares.iter().enumerate() {
            for (g, s) in row {
                sold[*g] += want[n] * s;
            }
        }
        let by: Vec<f64> = (0..ECO_GOODS)
            .map(|g| {
                if sold[g] > 0.0 {
                    (plan.homes[g] / sold[g]).clamp(0.2, 5.0)
                } else {
                    1.0
                }
            })
            .collect();
        for (n, row) in shares.iter().enumerate() {
            let f: f64 = row.iter().map(|(g, s)| s * by[*g]).sum();
            habit[n] = (habit[n] * (1.0 + (f - 1.0) * 0.7)).clamp(0.01, 60.0);
        }
        for (g, v) in taste.iter_mut().enumerate() {
            *v = (*v * (1.0 + (by[g] - 1.0) * 0.7)).clamp(0.001, 1000.0);
        }
        // Any level of wealth would do if habits were free to follow it. The basket of an average
        // country costs what the table of needs says, so that wealth means the same everywhere.
        let (mut plain, mut own) = (0.0, 0.0);
        for n in 0..ECO_NEEDS {
            plain += want[n] / habit_before[n] * costs[n];
            own += want[n] / habit_before[n] * habit[n] * costs[n];
        }
        for v in &mut habit {
            *v = (*v * plain / f64::max(own, 1e-9)).clamp(0.01, 60.0);
        }
    }
    land.habits = habit.iter().map(|v| whole(v * 1000.0).max(1)).collect();
    land.tastes = taste
        .iter()
        .map(|v| whole(v * 1000.0).clamp(1, 1_000_000))
        .collect();
}
