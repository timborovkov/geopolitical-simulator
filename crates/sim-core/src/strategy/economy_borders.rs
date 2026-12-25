//! Tariffs, trade agreements, customs unions, sanctions, embargoes, wars and blockades of the
//! campaign, as the economy meets them at its borders.
use super::*;

/// Thousandths of a tariff that customs really collect; smugglers and exemptions take the rest.
/// AUTHORED, as in the older rules.
const COLLECTED: i64 = 700;

/// Thousandths of trade that one percent dearer freight keeps away. AUTHORED.
const DETOURS: i64 = 3;

/// Ten-thousandths of the price that reach the Treasury, or that it really pays.
fn really(percent: i64) -> i64 {
    percent * 100 * if percent > 0 { COLLECTED } else { 1000 } / 1000
}
/// The coarse good of tariffs, embargoes and sanctions that a good of the economy belongs to.
pub fn eco_coarse_good(id: &str) -> Good {
    match id {
        "coal" => Good::Coal,
        "oil" | "fuel" => Good::Oil,
        "gas" => Good::Gas,
        "uranium" | "iron_ore" | "copper" | "bauxite" | "rare_metals" | "gold" | "phosphates"
        | "aluminium" => Good::Metals,
        "grain" | "meat" | "fish" | "produce" | "groceries" | "sugar" | "coffee" | "alcohol"
        | "tobacco" => Good::Grain,
        "chemicals" | "fertiliser" | "plastics" | "glass" | "cement" | "paper" | "rubber" => {
            Good::Chemicals
        }
        "steel" => Good::Steel,
        "machine_tools" | "engines" | "electrical" => Good::Machinery,
        "cars" => Good::Vehicles,
        "appliances" | "electronics" | "computers" | "chips" => Good::Electronics,
        "medicines" => Good::Pharma,
        "small_arms" | "ammunition" | "heavy_weapons" | "aircraft" | "ships" | "missiles" => {
            Good::Arms
        }
        "timber" | "clothes" | "furniture" | "household" | "fine_clothes" | "luxuries"
        | "fibres" => Good::Consumer,
        _ => Good::Services,
    }
}
/// The coarse good of every good of the economy, by position.
pub(super) fn coarse() -> &'static [Good] {
    static LIST: std::sync::OnceLock<Vec<Good>> = std::sync::OnceLock::new();
    LIST.get_or_init(|| {
        let goods = eco_table().goods.iter();
        goods.map(|g| eco_coarse_good(&g.id)).collect()
    })
}
impl OrgState {
    /// The market of a country: that of its customs union, or its own.
    pub fn eco_market_of(&self, code: &str) -> String {
        let union = self
            .list
            .iter()
            .find(|o| o.in_force() && o.binds(code, OrgArticle::CustomsUnion));
        union.map_or(code.into(), |o| match o.key.as_str() {
            "own" => format!("union-{}", o.id),
            key => key.into(),
        })
    }
}
/// Thousandths of a seller's part that a refusal still denies. Other sellers step in over a year
/// or so, later when the seller was a large one. AUTHORED.
fn embargo_bite(e: &Embargo, day: CampaignDay) -> i64 {
    let age = day.units().saturating_sub(e.since.units());
    let days = if e.replace_days == 0 {
        400
    } else {
        e.replace_days
    };
    1000 - i64::from(age.min(days)) * 600 / i64::from(days)
}
/// What two countries refuse to trade with each other, in thousandths by coarse good, as seller
/// and buyer.
type Refusals = BTreeMap<(String, String), [i64; GOODS]>;

impl World {
    /// Bring the state of the world's trade policy to the borders of the economy.
    pub(super) fn set_borders(&self, economy: &mut EcoState) {
        let s = self.st();
        if s.statecraft.orgs.opened {
            for code in economy.lands.keys().cloned().collect::<Vec<_>>() {
                let market = s.statecraft.orgs.eco_market_of(&code);
                economy.join_market(&code, &market);
            }
        }
        let refusals = self.refusals();
        let duties = self.duties(economy);
        // Everybody's part of what the world sells and buys.
        let all = |pick: fn(&EcoLand) -> &Vec<i64>| -> Vec<i64> {
            (0..ECO_GOODS)
                .map(|g| economy.lands.values().map(|l| pick(l)[g]).sum())
                .collect()
        };
        let (sold, bought) = (all(|l| &l.exports), all(|l| &l.imports));
        // What contracts deliver whatever happens to the rest, by seller and by buyer.
        let mut promised: BTreeMap<(String, Good), [i64; 2]> = BTreeMap::new();
        for (seller, buyer, good, volume) in self.contracted_deliveries() {
            promised.entry((seller.0, good)).or_default()[0] += volume;
            promised.entry((buyer.0, good)).or_default()[1] += volume;
        }
        // Thousandths of a flow that contracts do not cover.
        let uncovered = |code: &str, good: Good, side: usize| {
            let volume = promised.get(&(code.into(), good)).map_or(0, |v| v[side]);
            let n = s.industry.nations.get(&CountryId(code.into()));
            let flow = n.map_or(0, |n| [&n.exported, &n.imported][side][good.index()]);
            1000 - eco_part(volume, 1000, flow.max(1)).min(1000)
        };
        let stranded = self.route_shortfall();
        let mut borders = BTreeMap::new();
        let mut opening = BTreeMap::new();
        for (code, l) in &economy.lands {
            let mut b = EcoBorder {
                blocked: self
                    .blockaded(&CountryId(code.clone()))
                    .map_or(0, |(_, control)| i64::from(control.clamp(0, 100)) * 6),
                ..EcoBorder::default()
            };
            let mut closed = (vec![0; ECO_GOODS], vec![0; ECO_GOODS]);
            for ((seller, buyer), row) in &refusals {
                let (other, list, all, pick): (_, _, _, fn(&EcoLand) -> &Vec<i64>) =
                    if buyer == code {
                        (seller, &mut closed.0, &sold, |l| &l.exports)
                    } else if seller == code {
                        (buyer, &mut closed.1, &bought, |l| &l.imports)
                    } else {
                        continue;
                    };
                let Some(other) = economy.lands.get(other).filter(|o| o.market != l.market) else {
                    continue;
                };
                for g in 0..ECO_GOODS {
                    let part = eco_part(pick(other)[g], 1000, all[g].max(1));
                    list[g] += row[coarse()[g].index()] * part / 1000;
                }
            }
            // The trade of 1999 already did without whoever refused to trade then. Only what has
            // changed since counts, for better when a refusal ends.
            let usual = l.usual.clone().unwrap_or_else(|| {
                let list = |v: &[i64]| {
                    let some = v.iter().enumerate().filter(|(_, v)| **v > 0);
                    some.map(|(g, v)| (g as u8, (*v).min(1000))).collect()
                };
                [list(&closed.0), list(&closed.1)]
            });
            for (list, usual) in [(&mut closed.0, &usual[0]), (&mut closed.1, &usual[1])] {
                for (g, v) in usual {
                    list[*g as usize] -= v;
                }
            }
            opening.insert(code.clone(), usual);
            // What the government lets out of the country.
            if let Some(n) = s.industry.nations.get(&CountryId(code.clone())) {
                let shut = |g: &usize| {
                    let good = coarse()[*g];
                    let control = n.controls[good.index()];
                    let shut = 1000 - control.percent() * 10;
                    // A quota leaves room for what was promised, a ban does not.
                    match control {
                        ExportControl::Quota => shut * uncovered(code, good, 0) / 1000,
                        _ => shut,
                    }
                };
                let some = (0..ECO_GOODS).filter(|g| shut(g) > 0);
                b.kept = some.map(|g| (g as u8, shut(&g))).collect();
            }
            // Straits, sea lanes and pipelines that are shut keep part of the rest away.
            let id = CountryId(code.clone());
            let mut lanes = self.route_lanes(&id);
            if let Some(l) = s.routes.ledgers.get(&id) {
                // Detours and insurance make every cargo dearer.
                b.blocked = b.blocked.max(i64::from(l.freight) * DETOURS);
            } else {
                lanes.1 = stranded.map(|v| 1000 - v);
            }
            for good in Good::ALL {
                let k = good.index();
                for (side, lane) in [(1, &mut lanes.0[k]), (0, &mut lanes.1[k])] {
                    *lane = 1000 - (1000 - *lane) * uncovered(code, *good, side) / 1000;
                }
            }
            // Buyers find dearer goods elsewhere; what sellers cannot ship stays in port.
            for (g, v) in closed.0.iter_mut().enumerate() {
                let through = lanes.0[coarse()[g].index()].clamp(0, 1000);
                *v = 1000 - (1000 - (*v).min(1000)) * through / 1000;
                let left = 1000 - lanes.1[coarse()[g].index()].clamp(0, 1000);
                if left > 0 {
                    b.stuck.insert(g as u8, left);
                }
            }
            for (list, into) in [(closed.0, &mut b.no_sellers), (closed.1, &mut b.no_buyers)] {
                let some = list.into_iter().enumerate().filter(|(_, v)| *v != 0);
                into.extend(some.map(|(g, v)| (g as u8, v.min(1000))));
            }
            borders.insert(code.clone(), b);
        }
        for (code, l) in &mut economy.lands {
            l.border = borders.remove(code).unwrap_or_default();
            l.usual = opening.remove(code);
            l.duties = duties.get(&l.market).cloned().unwrap_or_default();
            let own = economy.books.get(code).filter(|_| l.market == *code);
            let leaving = own
                .iter()
                .flat_map(|b| &b.border)
                .filter(|(_, v)| v[1] != 0);
            l.duties_out = leaving.map(|(g, v)| (*g, really(v[1].into()))).collect();
        }
    }
    fn refusals(&self) -> Refusals {
        let s = self.st();
        let mut out = Refusals::new();
        let mut add = |seller: &CountryId, buyer: &CountryId, good: Good, much: i64| {
            let pair = (seller.0.clone(), buyer.0.clone());
            let row = out.entry(pair).or_insert([0; GOODS]);
            row[good.index()] = row[good.index()].max(much);
        };
        for c in &s.trade.sanctions {
            for good in Good::ALL {
                let much = s.trade.denial(&c.by, &c.target, *good);
                if much > 0 {
                    add(&c.by, &c.target, *good, much);
                    add(&c.target, &c.by, *good, much);
                }
            }
        }
        for (id, n) in &s.industry.nations {
            for e in &n.embargoes {
                add(id, &e.target, e.good, embargo_bite(e, self.day));
            }
        }
        for w in &s.wars {
            for a in self.countries.keys() {
                for b in self.countries.keys().filter(|b| w.opposes(a, b)) {
                    for good in Good::ALL {
                        add(a, b, *good, 1000);
                    }
                }
            }
        }
        out
    }
    /// The duties of every market. A customs union has one tariff at its outer border: the mean
    /// of what its governments set, by the size of their imports. Partners in free trade pay
    /// nothing, so the duty falls with their part of the world's exports.
    fn duties(&self, economy: &EcoState) -> BTreeMap<String, BTreeMap<u8, i64>> {
        let s = self.st();
        let mut sums: BTreeMap<String, Vec<(i64, i64)>> = BTreeMap::new();
        for (code, l) in &economy.lands {
            let id = CountryId(code.clone());
            let row = sums
                .entry(l.market.clone())
                .or_insert(vec![(0, 0); ECO_GOODS]);
            let Some(n) = s.industry.nations.get(&id) else {
                continue;
            };
            // A member of a union has no duties of its own.
            let own = economy.books.get(code).filter(|_| l.market == *code);
            let taxed = own.is_some_and(|b| b.border.values().any(|v| v[0] != 0));
            let free: Vec<&EcoLand> = if taxed || n.tariffs.iter().any(|t| *t > 0) {
                let partners = self.free_partners(&id);
                let lands = partners.iter().filter_map(|o| economy.lands.get(*o));
                lands.filter(|o| o.market != l.market).collect()
            } else {
                vec![]
            };
            for (g, sum) in row.iter_mut().enumerate() {
                let size = l.imports[g] + 1;
                sum.1 += size;
                let set = own.and_then(|b| b.border.get(&(g as u8)));
                let percent = set.map_or(n.tariffs[coarse()[g].index()], |b| b[0]);
                let percent = i64::from(percent);
                if percent != 0 {
                    let all: i64 = economy.lands.values().map(|o| o.exports[g]).sum();
                    let part: i64 = free.iter().map(|o| o.exports[g]).sum();
                    let pay = 1000 - eco_part(part, 1000, all.max(1));
                    sum.0 += size * really(percent) * pay / 1000;
                }
            }
        }
        sums.into_iter()
            .map(|(market, row)| {
                let duty = row.iter().enumerate().filter(|(_, s)| s.0 != 0);
                let duty = duty.map(|(g, s)| (g as u8, s.0 / s.1.max(1)));
                (market, duty.collect())
            })
            .collect()
    }
    /// Everybody with whom a country trades without duties, by a zone or a treaty.
    fn free_partners(&self, id: &CountryId) -> std::collections::BTreeSet<&str> {
        let sc = &self.st().statecraft;
        let free = TreatyArticle::Trade(TradeArticle::FreeTrade);
        let zones = sc.orgs.free_trade_areas();
        let mut out: std::collections::BTreeSet<&str> =
            zones.filter(|z| z.contains(&*id.0)).flatten().collect();
        let treaties = sc.treaties.iter().filter(|t| t.binds(id));
        for t in treaties.filter(|t| t.a_gives.contains(&free) || t.b_gives.contains(&free)) {
            out.extend([&*t.a.0, &*t.b.0]);
        }
        out
    }
}
