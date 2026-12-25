//! Orders to the economy: what the state builds, how firms work, who owns them, whose losses it
//! pays and what it takes or gives at the border.
use super::*;
use crate::strategy::views::{Quote, money_text};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EcoOrder {
    /// Put new levels of a building on the queue of the state.
    Build {
        place: String,
        kind: String,
        levels: i32,
    },
    /// Take a site off the queue; what is built so far is lost.
    Cancel {
        project: u64,
    },
    /// Move a site to the front of the queue.
    First {
        project: u64,
    },
    /// Choose a method for every building of a kind: group 0 for the main one, 1 for the second
    /// line and 2 for automation. Without a method firms choose for themselves again.
    Method {
        kind: String,
        group: u8,
        method: Option<u8>,
    },
    /// Pay the losses of a kind of building, or stop doing so.
    Subsidise {
        kind: String,
        on: bool,
    },
    /// Buy a business from its owners, or sell it to investors.
    Nationalise {
        place: String,
        kind: String,
    },
    Privatise {
        place: String,
        kind: String,
    },
    /// Spending on construction, in percent of what it was on 1 January 2000.
    Works {
        percent: i32,
    },
    /// Whether officials choose sites with the money that orders leave over.
    Officials {
        on: bool,
    },
    /// Duties on a good that arrives and that leaves, in percent; negative pays for the trade.
    Border {
        good: String,
        import: i32,
        export: i32,
    },
}
/// Sites that a government can have on order at once.
pub const ECO_ORDERS_MOST: usize = 40;
/// Highest spending on construction, in percent of the opening.
pub const ECO_WORKS_MOST: i32 = 300;
/// Highest subsidy and highest duty at the border, in percent.
pub const ECO_BORDER_RANGE: (i32, i32) = (-25, 100);
/// Influence that taking a business from its owners costs.
const TAKING: i32 = 5;

/// Ten-thousandths as a percentage with one digit.
fn percent(v: i64) -> String {
    let sign = if v < 0 { "−" } else { "" };
    format!("{sign}{}.{}%", v.abs() / 100, v.abs() % 100 / 10)
}
/// Dollars in words, also below a million.
pub fn eco_money(dollars: i64) -> String {
    if dollars.abs() >= ECO_MILLION {
        money_text(dollars / ECO_MILLION)
    } else if dollars.abs() >= 1000 {
        format!("${} thousand", dollars / 1000)
    } else {
        format!("${dollars}")
    }
}
fn kind_of(id: &str) -> Result<usize, String> {
    eco_table().kind(id).ok_or("Unknown building.".into())
}
impl World {
    fn eco_place(&self, actor: &CountryId, id: &str) -> Result<&EcoPlace, String> {
        let p = self.st().economy.place(id).ok_or("Unknown province.")?;
        if p.land != actor.0 {
            return Err("That province belongs to another country.".into());
        }
        Ok(p)
    }
    fn eco_has_law(&self, id: &CountryId, law: Statute) -> bool {
        self.polity(id).statutes().any(|s| s == law)
    }
    pub(in crate::strategy) fn economy_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &EcoOrder,
    ) -> Result<Quote, String> {
        let e = &self.st().economy;
        let land = e
            .lands
            .get(&actor.0)
            .ok_or("This country has no economy of its own.")?;
        let t = eco_table();
        let mut q = Quote::default();
        match order {
            EcoOrder::Build {
                place,
                kind,
                levels,
            } => {
                let p = self.eco_place(actor, place)?;
                let kind = kind_of(kind)?;
                let k = &t.kinds[kind];
                let size = i64::from(*levels) * 100;
                if !(100..=ECO_ORDER_MOST).contains(&size) {
                    return Err(format!("Order 1 to {} levels.", ECO_ORDER_MOST / 100));
                }
                if k.category == "subsistence" {
                    return Err("People look for this work themselves.".into());
                }
                if land.queue.iter().filter(|q| q.ordered).count() >= ECO_ORDERS_MOST {
                    return Err(format!("{ECO_ORDERS_MOST} sites are on order already."));
                }
                let first = &k.methods[0][0];
                if !first.needs.is_empty() && !land.known.contains(&first.needs) {
                    return Err(format!("Nobody here knows how to run {}.", low(&k.name)));
                }
                let room = p.room_for(k, &land.queue);
                if room < size {
                    return Err(match k.limit.as_str() {
                        "coast" if room == 0 && !p.limits.contains_key("coast") => {
                            "This province has no coast.".into()
                        }
                        "arable" if room == 0 && eco_needs_nature(k.main) => {
                            "The crop does not grow in this province.".into()
                        }
                        "arable" => format!("Farmland for {} more levels is left.", room / 100),
                        by if by.starts_with("deposit") && room == 0 => {
                            "No more of the deposit is known here.".into()
                        }
                        _ => format!("There is room for {} more levels.", room / 100),
                    });
                }
                if self.occupied_provinces().contains_key(place) {
                    return Err("The province is under enemy occupation.".into());
                }
                if self.rebel_provinces().contains_key(place) {
                    return Err("The province is in rebel hands.".into());
                }
                let like = p
                    .building(kind)
                    .filter(|b| b.size > 1)
                    .cloned()
                    .unwrap_or_else(|| e.new_building(p, kind));
                let f = e.forecast(p, &like);
                let n = i64::from(*levels);
                let budget = land.weekly_budget(false).max(1);
                let cost = f.cost * n;
                let before: i64 = land
                    .queue
                    .iter()
                    .filter(|q| q.ordered)
                    .map(|q| eco_part(q.points - q.done, e.price_in(p, ECO_POINTS), ECO_ONE))
                    .sum();
                let weeks = ((before + cost) / budget + 1).max(ECO_FASTEST);
                q.days = Some((weeks * 7).min(36_500) as u32);
                q.lines.push(format!(
                    "Costs about {}, paid from the construction budget as the work goes on",
                    eco_money(cost)
                ));
                q.lines.push(format!("{} posts", grouped(f.posts * n)));
                if !k.public() {
                    let yearly = f.profit * ECO_WEEKS * n;
                    q.lines.push(format!(
                        "At today's prices earns {} a year, {} of its cost",
                        eco_money(yearly),
                        percent(f.yearly_return())
                    ));
                }
                if p.hands < 700 {
                    q.lines.push(format!(
                        "Workers are scarce here: {}% of open posts found somebody last week",
                        p.hands / 10
                    ));
                }
                if k.needs_roads() && p.access_after(size) < 1000 {
                    q.lines.push(format!(
                        "Roads and railways are full: goods from here would reach the market at {}%",
                        p.access_after(size) / 10
                    ));
                }
                if budget <= 1 {
                    q.lines
                        .push("The construction budget is empty; work waits".into());
                }
            }
            EcoOrder::Cancel { project } | EcoOrder::First { project } => {
                let site = land
                    .queue
                    .iter()
                    .find(|q| q.id == *project)
                    .ok_or("That site is not on the list.")?;
                if site.private {
                    return Err("Private investors decide about their own sites.".into());
                }
                if matches!(order, EcoOrder::Cancel { .. }) {
                    q.lines.push(format!(
                        "{}% is built and will be lost",
                        eco_part(site.done, 100, site.points.max(1))
                    ));
                } else {
                    let ahead = land.queue.iter().find(|q| q.ordered);
                    if ahead.is_some_and(|q| q.id == *project) {
                        return Err("It is the first on the list already.".into());
                    }
                    q.lines.push("Gets money before all other sites".into());
                }
            }
            EcoOrder::Method {
                kind,
                group,
                method,
            } => {
                let at = kind_of(kind)?;
                let k = &t.kinds[at];
                let list = k
                    .methods
                    .get(usize::from(*group))
                    .filter(|l| !l.is_empty())
                    .ok_or("This building has no such choice.")?;
                let Some(m) = method else {
                    q.lines
                        .push("Firms choose their methods by price again".into());
                    return Ok(q);
                };
                let info = list.get(usize::from(*m)).ok_or("Unknown method.")?;
                if !info.needs.is_empty() && !land.known.contains(&info.needs) {
                    return Err(match eco_tech_for(&info.needs) {
                        Some(t) => format!("Research {} first.", t.name),
                        None => "Nobody here knows how to do this yet.".into(),
                    });
                }
                let (mut posts, mut profit, mut some, mut all) = (0, 0, false, true);
                let mut cost = 0;
                for p in e.places_of(&actor.0) {
                    let Some(b) = p.building(at).filter(|b| b.staff > 0) else {
                        continue;
                    };
                    some = true;
                    all &= b.method[usize::from(*group)] == *m && b.fixed;
                    let mut other = b.clone();
                    other.method[usize::from(*group)] = *m;
                    if b.method != other.method {
                        cost += e.refit_cost(p, b);
                    }
                    let (now, then) = (e.forecast(p, b), e.forecast(p, &other));
                    posts += eco_part(then.posts - now.posts, b.size, 100);
                    profit += eco_part(then.profit - now.profit, b.size, 100);
                }
                if !some {
                    return Err(format!("There are no {} in the country.", low(&k.name)));
                }
                if all {
                    return Err("They work this way already.".into());
                }
                q.lines.push(format!(
                    "Costs {} from the building budget",
                    eco_money(cost)
                ));
                if *group > 0 {
                    q.lines.push(format!("{} posts", signed(posts)));
                    q.lines.push(format!(
                        "Profit at today's prices changes by {} a year",
                        eco_money(profit * ECO_WEEKS)
                    ));
                } else {
                    q.lines.push(
                        "Output stays the same at first; better tools then raise it further"
                            .into(),
                    );
                }
            }
            EcoOrder::Subsidise { kind, on } => {
                let at = kind_of(kind)?;
                let k = &t.kinds[at];
                if k.public() || k.category == "subsistence" {
                    return Err("The state pays for these already, or nobody does.".into());
                }
                if *on == land.subsidies.contains(&(at as u8)) {
                    return Err("Nothing would change.".into());
                }
                if *on && self.eco_has_law(actor, Statute::FreeMarket) {
                    return Err("The law of a free market allows no subsidies.".into());
                }
                let losses: i64 = e
                    .places_of(&actor.0)
                    .filter_map(|p| p.building(at))
                    .map(|b| b.profit.min(0))
                    .sum();
                q.lines.push(format!(
                    "Their losses now: {} a year",
                    eco_money(-losses * ECO_WEEKS)
                ));
                q.lines.push(if *on {
                    "The Treasury pays losses once their cash is gone; nobody is dismissed".into()
                } else {
                    "Those that lose money will dismiss people and shrink".into()
                });
            }
            EcoOrder::Nationalise { place, kind } | EcoOrder::Privatise { place, kind } => {
                let p = self.eco_place(actor, place)?;
                let at = kind_of(kind)?;
                let k = &t.kinds[at];
                let b = p
                    .building(at)
                    .filter(|b| b.size > 0)
                    .ok_or("There is no such business here.")?;
                if k.public() || k.category == "subsistence" {
                    return Err("This cannot be bought or sold.".into());
                }
                let worth = e.worth_of(place, at);
                if matches!(order, EcoOrder::Nationalise { .. }) {
                    if b.state >= 1000 {
                        return Err("It belongs to the state already.".into());
                    }
                    if self.eco_has_law(actor, Statute::FreeMarket) {
                        return Err(
                            "The law of a free market leaves businesses to their owners.".into(),
                        );
                    }
                    q.influence = TAKING;
                    q.cash = Money((worth * (1000 - b.state) / 1000 / ECO_MILLION).max(1));
                    q.lines.push(
                        "The owners get what it is worth; its profits go to the state".into(),
                    );
                    q.lines.push("−2 elite support".into());
                } else {
                    if b.state == 0 {
                        return Err("The state owns nothing of it.".into());
                    }
                    if self.eco_has_law(actor, Statute::CommandEconomy) {
                        return Err("A command economy has no private owners.".into());
                    }
                    let price = worth * b.state / 1000;
                    if price > land.pool.max(0) / 2 {
                        return Err(format!(
                            "Investors have {} to spend and it is worth {}.",
                            eco_money(land.pool.max(0) / 2),
                            eco_money(price)
                        ));
                    }
                    q.lines.push(format!(
                        "Investors pay {}; its profits go to them",
                        eco_money(price)
                    ));
                }
                q.lines.push(format!(
                    "Profit now: {} a year",
                    eco_money(b.profit * ECO_WEEKS)
                ));
            }
            EcoOrder::Works { percent } => {
                if !(0..=ECO_WORKS_MOST).contains(percent) {
                    return Err(format!("Choose 0 to {ECO_WORKS_MOST} percent."));
                }
                let book = e.books.get(&actor.0).ok_or("Unknown government.")?;
                let works = book.first_works * i64::from(*percent) / 100;
                if works == land.works {
                    return Err("That is what is spent now.".into());
                }
                let year = |works: i64| eco_part(land.flows.gdp * ECO_WEEKS, works, ECO_ONE);
                q.lines.push(format!(
                    "Construction by the state: {} a year, now {}",
                    eco_money(year(works)),
                    eco_money(year(land.works))
                ));
            }
            EcoOrder::Officials { on } => {
                if *on == land.officials {
                    return Err("Nothing would change.".into());
                }
                q.lines.push(if *on {
                    "Officials add schools, hospitals, roads and power where they are full".into()
                } else {
                    "Only what you order is built; the rest of the budget is not spent".into()
                });
            }
            EcoOrder::Border {
                good,
                import,
                export,
            } => {
                let g = t.good(good).ok_or("Unknown good.")?;
                if !t.goods[g].traded {
                    return Err("This good does not travel.".into());
                }
                if land.market != actor.0 {
                    return Err("The customs union sets the duties of its members.".into());
                }
                let (least, most) = ECO_BORDER_RANGE;
                if [import, export]
                    .iter()
                    .any(|v| !(least..=most).contains(*v))
                {
                    return Err(format!("Choose {least} to {most} percent."));
                }
                let now = e.books.get(&actor.0).and_then(|b| b.border.get(&(g as u8)));
                if now == Some(&[*import, *export]) {
                    return Err("Nothing would change.".into());
                }
                for (what, rate, flow) in [
                    ("Imports", import, land.imports[g]),
                    ("Exports", export, land.exports[g]),
                ] {
                    let year = eco_part(flow, self.eco_price(&actor.0, g), ECO_ONE) * ECO_WEEKS;
                    let sum = eco_money((year * i64::from(rate.abs()) / 100).max(0));
                    q.lines.push(match rate.signum() {
                        1 => format!("{what}: a duty of {rate}%, at most {sum} a year"),
                        -1 => format!("{what}: {}% paid by the Treasury, {sum} a year", -rate),
                        _ => format!("{what}: free"),
                    });
                }
            }
        }
        let _ = content;
        Ok(q)
    }
    /// The price of a good in the market of a country, in ten-thousandths of its base price.
    pub fn eco_price(&self, land: &str, good: usize) -> i64 {
        self.st().economy.mean_price(land, good)
    }
    pub(in crate::strategy) fn economy_apply(
        &mut self,
        id: &CountryId,
        order: &EcoOrder,
        quote: &Quote,
    ) -> Result<(), String> {
        let t = eco_table();
        let code = id.0.as_str();
        let name = |kind: usize| low(&t.kinds[kind].name);
        let report = match order {
            EcoOrder::Build {
                place,
                kind,
                levels,
            } => {
                let e = &mut self.st_mut().economy;
                let kind = kind_of(kind)?;
                e.order_site(place, kind, i64::from(*levels) * 100);
                format!("Ordered: {} (+{levels})", name(kind))
            }
            EcoOrder::Cancel { project } => {
                if let Some(l) = self.st_mut().economy.lands.get_mut(code) {
                    l.queue.retain(|q| q.id != *project);
                }
                "A building site is given up".into()
            }
            EcoOrder::First { project } => {
                if let Some(l) = self.st_mut().economy.lands.get_mut(code)
                    && let Some(i) = l.queue.iter().position(|q| q.id == *project)
                {
                    let mut site = l.queue.remove(i);
                    site.ordered = true;
                    l.queue.insert(0, site);
                }
                "A building site comes first now".into()
            }
            EcoOrder::Method {
                kind,
                group,
                method,
            } => {
                let kind = kind_of(kind)?;
                let e = &mut self.st_mut().economy;
                match method {
                    Some(m) => {
                        let group = usize::from(*group);
                        e.order_method(code, kind, group, *m);
                        let way = &t.kinds[kind].methods[group][usize::from(*m)].name;
                        format!("New method for {}: {}", name(kind), low(way))
                    }
                    None => {
                        let places = e.places.iter_mut().filter(|p| p.land == code);
                        for b in places.flat_map(|p| &mut p.buildings) {
                            if usize::from(b.kind) == kind {
                                b.fixed = false;
                            }
                        }
                        format!("Free to choose their methods: {}", name(kind))
                    }
                }
            }
            EcoOrder::Subsidise { kind, on } => {
                let at = kind_of(kind)? as u8;
                if let Some(l) = self.st_mut().economy.lands.get_mut(code) {
                    if *on {
                        l.subsidies.insert(at);
                    } else {
                        l.subsidies.remove(&at);
                    }
                }
                let what = if *on { "begin" } else { "end" };
                format!("Subsidies {what} for {}", name(at.into()))
            }
            EcoOrder::Nationalise { place, kind } => {
                let at = kind_of(kind)?;
                let why = "Businesses bought by the state";
                self.strategy_spend(id, Account::Firms, quote.cash.0, why, true);
                let c = self.countries.get_mut(id).expect("country");
                c.elite_support = (c.elite_support - 2).max(0);
                self.st_mut().economy.set_state_share(place, at, 1000);
                format!("The state has bought {}", name(at))
            }
            EcoOrder::Privatise { place, kind } => {
                let at = kind_of(kind)?;
                let e = &self.st().economy;
                let state = e
                    .place(place)
                    .and_then(|p| p.building(at))
                    .map_or(0, |b| b.state);
                let price = e.worth_of(place, at) * state / 1000 / ECO_MILLION;
                let why = "State businesses sold";
                let paid = self.pay(id, Account::Firms, Account::Treasury, price, why);
                let c = self.countries.get_mut(id).expect("country");
                c.budget.revenue.0 += paid;
                self.st_mut().economy.set_state_share(place, at, 0);
                format!("Investors have bought {}", name(at))
            }
            EcoOrder::Works { percent } => {
                let e = &mut *self.st_mut().economy;
                if let (Some(b), Some(l)) = (e.books.get(code), e.lands.get_mut(code)) {
                    l.works = b.first_works * i64::from(*percent) / 100;
                }
                format!("Construction by the state: {percent}% of the level of 2000")
            }
            EcoOrder::Officials { on } => {
                if let Some(l) = self.st_mut().economy.lands.get_mut(code) {
                    l.officials = *on;
                }
                if *on {
                    "Officials choose building sites".into()
                } else {
                    "Officials choose no more building sites".into()
                }
            }
            EcoOrder::Border {
                good,
                import,
                export,
            } => {
                let g = t.good(good).ok_or("Unknown good.")? as u8;
                if let Some(b) = self.st_mut().economy.books.get_mut(code) {
                    b.border.insert(g, [*import, *export]);
                }
                format!(
                    "New duties on {}: {import}% on imports, {export}% on exports",
                    low(&t.goods[usize::from(g)].name)
                )
            }
        };
        self.event(id, false, report);
        Ok(())
    }
    /// Once a month a government that no player leads looks at its economy.
    pub(in crate::strategy) fn economy_ai(&mut self, content: &Content, id: &CountryId) {
        if !self.has_economy() || !self.ai_chance(id, "economy", 25) {
            return;
        }
        let e = &self.st().economy;
        let (Some(l), Some(b)) = (e.lands.get(&id.0), e.books.get(&id.0)) else {
            return;
        };
        let now = (l.works * 100 / b.first_works.max(1)) as i32;
        let weeks = l.treasury / l.flows.outlays.max(1);
        let act = |world: &mut Self, order| {
            world.ai_order(content, id, StrategyAction::Economy(order));
        };
        // Building follows the purse, by degrees.
        if weeks < 2 && now > 60 {
            return act(self, EcoOrder::Works { percent: now - 10 });
        }
        if weeks > 40 && now < 160 {
            return act(self, EcoOrder::Works { percent: now + 10 });
        }
        // Subsidies end when money runs out; arms works at home are worth some losses.
        let t = eco_table();
        if let Some(k) = l.subsidies.first().filter(|_| weeks < 2) {
            let kind = t.kinds[usize::from(*k)].id.clone();
            return act(self, EcoOrder::Subsidise { kind, on: false });
        }
        if weeks > 8 && !self.eco_has_law(id, Statute::FreeMarket) {
            let losing = t.kinds.iter().enumerate().find(|(i, k)| {
                let guns = k.main < ECO_GOODS && t.goods[k.main].group == "military";
                let sums = e.places_of(&id.0).filter_map(|p| p.building(*i));
                guns && !l.subsidies.contains(&(*i as u8))
                    && sums.map(|b| b.profit).sum::<i64>() < 0
            });
            if let Some((_, k)) = losing {
                let kind = k.id.clone();
                return act(self, EcoOrder::Subsidise { kind, on: true });
            }
        }
        // What the country lacks and could make itself is ordered where it would pay best.
        let open = l.queue.iter().filter(|q| q.ordered).count();
        if weeks > 4
            && open < 2
            && self.ai_chance(id, "eco-site", 40)
            && let Some((place, kind)) = e.scarce_site(&id.0)
        {
            return act(
                self,
                EcoOrder::Build {
                    place,
                    kind,
                    levels: 1,
                },
            );
        }
        // Governments that believe in markets sell what earns money, now and then.
        let sells = self.eco_has_law(id, Statute::FreeMarket)
            || self.eco_has_law(id, Statute::SocialMarket);
        if sells && self.ai_chance(id, "eco-sell", 6) {
            let best = e
                .places_of(&id.0)
                .flat_map(|p| p.buildings.iter().map(move |b| (p, b)))
                .filter(|(_, b)| b.state >= 500 && b.profit > 0 && !b.info().public())
                .max_by_key(|(_, b)| b.profit);
            if let Some((p, b)) = best {
                let (place, kind) = (p.id.clone(), b.info().id.clone());
                act(self, EcoOrder::Privatise { place, kind });
            }
        }
    }
}
impl EcoState {
    /// Who owns a building, in thousandths for the state.
    pub fn set_state_share(&mut self, place: &str, kind: usize, share: i64) {
        self.change_owner(place, kind, share >= 1000, 0);
    }
    /// A place and a kind of building for the good that is dearest in a country.
    fn scarce_site(&self, land: &str) -> Option<(String, String)> {
        let t = eco_table();
        let l = self.lands.get(land)?;
        let market = self.market_of(land)?;
        let g = (0..ECO_GOODS)
            .filter(|g| t.goods[*g].traded && market.prices[*g] > 13_000)
            .max_by_key(|g| (market.prices[*g], market.buys[*g]))?;
        let mut best: Option<(i64, &EcoPlace, &EcoKind)> = None;
        for p in self.places_of(land).filter(|p| p.spare && p.hands > 600) {
            for (i, k) in t.kinds.iter().enumerate().filter(|(_, k)| k.main == g) {
                if p.room_for(k, &l.queue) < 100 {
                    continue;
                }
                let gain = self.forecast(p, &self.new_building(p, i)).yearly_return();
                if gain > 500 && best.is_none_or(|b| b.0 < gain) {
                    best = Some((gain, p, k));
                }
            }
        }
        best.map(|(_, p, k)| (p.id.clone(), k.id.clone()))
    }
}
/// The name of a building inside a sentence.
fn low(name: &str) -> String {
    let mut c = name.chars();
    c.next()
        .map_or(String::new(), |f| f.to_lowercase().chain(c).collect())
}
fn grouped(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}
fn signed(n: i64) -> String {
    format!("{}{}", if n < 0 { "−" } else { "+" }, grouped(n))
}
