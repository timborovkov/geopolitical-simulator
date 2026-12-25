//! Terms and effects of industrial, trade and research orders.
use super::*;
use crate::strategy::views::{money_text, name};

fn signed_money(v: i64) -> String {
    if v < 0 {
        money_text(v)
    } else {
        format!("+{}", money_text(v))
    }
}
/// "4.5 years"
fn years(tenths: i64) -> String {
    if tenths >= 400 {
        "over 40 years".into()
    } else if tenths % 10 == 0 {
        format!("{} years", tenths / 10)
    } else {
        format!("{}.{} years", tenths / 10, tenths % 10)
    }
}
fn percent_text(centi: i32) -> String {
    let v = centi.unsigned_abs();
    format!("{}.{}", v / 100, v % 100 / 10)
}
impl World {
    /// Plain words for one technology effect.
    pub fn tech_effect_text(&self, content: &Content, id: &CountryId, e: &TechEffect) -> String {
        match e {
            TechEffect::Output(g, v) => format!("+{v}% {} output", g.lower()),
            TechEffect::Unlock(g) => format!("Opens {}", g.info().industry.to_lowercase()),
            TechEffect::Method(m) => format!("Method: {}", m.info().label.to_lowercase()),
            TechEffect::Deposits(g, v) => format!("+{v}% {} deposits", g.lower()),
            TechEffect::Saves(g, v) => format!("−{v}% {} needed", g.lower()),
            TechEffect::BuildSpeed(v) => format!("+{v}% construction speed"),
            TechEffect::Crew => "+1 construction crew".into(),
            TechEffect::CleanAir(v) if *v < 0 => format!("+{}% smoke", -v),
            TechEffect::CleanAir(v) => format!("−{v}% smoke"),
            TechEffect::Team => "+1 research team".into(),
            TechEffect::Freight(v) => format!("−{v}% freight costs"),
            TechEffect::Force(branch, v) => format!(
                "+{v}% {} strength",
                match branch {
                    Branch::Army => "army",
                    Branch::Navy => "naval",
                    Branch::Air => "air",
                }
            ),
            TechEffect::Spying(v) => format!("+{v}% skill at stealing technology"),
            TechEffect::Secrecy(v) => format!("+{v}% protection against thieves"),
            TechEffect::Learning(v) => format!("−{v}% work on what others know"),
            TechEffect::Prestige(v) => format!("+{v} prestige"),
            TechEffect::Nation(kind, amount) => self.effect_text(
                content,
                id,
                &Effect {
                    kind: *kind,
                    amount: *amount,
                    days: None,
                    target: None,
                },
            ),
        }
    }
}
impl World {
    /// "With free market: +2% industrial output"
    pub fn bond_text(&self, content: &Content, id: &CountryId, b: &Bond) -> String {
        let effect =
            self.tech_effect_text(content, id, &TechEffect::Nation(b.effect.0, b.effect.1));
        format!("{}: {effect}", b.climate.text())
    }
}
impl World {
    /// Price, legality and plain-language consequences. The shared quote then checks
    /// that the government can pay.
    pub(in crate::strategy) fn industry_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        order: &IndustryOrder,
    ) -> Result<Quote, String> {
        let state = self.st();
        let market = &state.industry;
        let n = market.nations.get(actor).ok_or("Unknown government.")?;
        let mut q = Quote::default();
        let room = || {
            if n.works.len() >= MAX_WORKS {
                Err(format!(
                    "The queue is full at {MAX_WORKS} projects. Finish or cancel one first."
                ))
            } else {
                Ok(())
            }
        };
        let wait = |q: &mut Quote| {
            if n.works.len() >= n.crews as usize {
                q.lines.push(format!(
                    "Waits for a crew: {} of {} are busy",
                    n.crews.min(n.works.len() as i32),
                    n.crews
                ));
            }
        };
        match order {
            IndustryOrder::Expand { good } => {
                room()?;
                let k = good.index();
                let info = good.info();
                if n.levels[k] == 0
                    && let Some(t) = info.needs.and_then(tech)
                    && !n.research.known.contains(t.key)
                {
                    return Err(format!(
                        "Research {} before founding {}.",
                        t.name,
                        info.industry.to_lowercase()
                    ));
                }
                let cap = self.industry_cap(actor, *good);
                if n.planned(*good) >= cap {
                    return Err(if cap == 0 {
                        format!("There is no {} worth digging for here.", good.lower())
                    } else if info.extracted {
                        format!(
                            "Every known deposit is in use at level {cap}. Energy research can open new ones."
                        )
                    } else {
                        "This industry can grow no further.".into()
                    });
                }
                let i = self.investment(content, actor, *good);
                q.cash = Money(i.cost);
                q.days = Some(i.days);
                q.lines.push(format!(
                    "Makes {} of {} a year",
                    money_text(i.output),
                    good.lower()
                ));
                q.lines.push(match i.payback {
                    Some(p) => format!(
                        "Treasury {} a year; pays back in {}",
                        signed_money(i.gain),
                        years(p)
                    ),
                    None => "Loses money at today's prices".into(),
                });
                if i.price_change <= -20 {
                    q.lines.push(format!(
                        "World price −{} points as the extra output arrives",
                        percent_text(i.price_change)
                    ));
                }
                if n.supply[k] < 980 {
                    q.lines.push(format!(
                        "Eases your shortage: {}% of needs are met today",
                        n.supply[k] / 10
                    ));
                }
                if let Some((short, at)) = self.industry_bottleneck(actor, *good) {
                    q.lines
                        .push(format!("Short of {}: would run at {at}%", short.lower()));
                }
                wait(&mut q);
            }
            IndustryOrder::Modernise { good, method } => {
                room()?;
                let k = good.index();
                let m = method.info();
                let levels = n.levels[k];
                if levels == 0 {
                    return Err(format!(
                        "You have no {} to convert.",
                        good.info().industry.to_lowercase()
                    ));
                }
                if n.methods[k] == *method {
                    return Err("This is how they work today.".into());
                }
                if n.works
                    .iter()
                    .any(|w| matches!(w.kind, WorksKind::Modernise { good: g, .. } if g == *good))
                {
                    return Err("A conversion is already queued here.".into());
                }
                if let Some(t) = m.tech.and_then(tech)
                    && !n.research.known.contains(t.key)
                {
                    return Err(format!("Research {} first.", t.name));
                }
                let size = i64::from(good.info().size) * i64::from(levels) / 100;
                q.cash = Money(self.money_of(content, actor, m.cost * size));
                q.days = Some(
                    (60 + 2 * levels as u32) * 100
                        / (100 + self.build_speed(content, actor)).max(50) as u32,
                );
                let old = n.methods[k].info();
                q.lines.push(m.text.into());
                let mut change = |label: &str, now: i32, then: i32| {
                    if now != then {
                        q.lines.push(format!(
                            "{label} {}{}%",
                            if then > now { "+" } else { "−" },
                            ((then - now) * 100 / now.max(1)).abs()
                        ));
                    }
                };
                change("Output", old.output, m.output);
                change("Jobs", old.jobs, m.jobs);
                change("Smoke", old.pollution, m.pollution);
                let mut after = n.clone();
                after.methods[k] = *method;
                let gain = |n: &NationIndustry, output: i32| {
                    market.margin(n, *good) * n.made[k] / 1000 * i64::from(output)
                };
                let shift = (gain(&after, m.output) / i64::from(old.output) - gain(n, 1))
                    * TREASURY_SHARE
                    / 100;
                q.lines
                    .push(format!("Treasury {} a year", signed_money(shift)));
                q.lines.push("Output −15% during the work".into());
                wait(&mut q);
            }
            IndustryOrder::TrainCrew => {
                room()?;
                let coming = n.works.iter().filter(|w| w.kind == WorksKind::Crew).count() as i32;
                if n.crews + coming >= MAX_CREWS {
                    return Err(format!("{MAX_CREWS} crews are as many as you can manage."));
                }
                let extra = (n.crews + coming - industry_profile(actor).crews).max(0);
                q.cash = Money(self.bps(content, actor, 20 + 12 * extra).max(1));
                q.days = Some(120);
                q.lines.push("One more project can move at a time".into());
                q.lines.push(format!(
                    "Costs {} a year to keep",
                    money_text(self.bps(content, actor, 3).max(1))
                ));
                wait(&mut q);
            }
            IndustryOrder::Cancel { works } => {
                let w = n
                    .works
                    .iter()
                    .find(|w| w.id == *works)
                    .ok_or("That project is no longer in the queue.")?;
                q.lines.push(format!(
                    "{} returns to the Treasury",
                    money_text(Self::refund(w))
                ));
            }
            IndustryOrder::Prioritise { works } => {
                let at = n
                    .works
                    .iter()
                    .position(|w| w.id == *works)
                    .ok_or("That project is no longer in the queue.")?;
                if at == 0 {
                    return Err("Already first in the queue.".into());
                }
                q.lines.push("Moves to the front of the queue".into());
            }
            IndustryOrder::SetTariff { good, percent } => {
                let k = good.index();
                if !TARIFFS.contains(percent) {
                    return Err("Choose 0, 10, 20 or 35 percent.".into());
                }
                let now = n.tariffs[k];
                if now == *percent {
                    return Err("This is the rate today.".into());
                }
                q.influence = if *percent > now { 5 } else { 0 };
                for (why, more) in self.org_tariff_price(actor, *percent, now) {
                    q.influence += more;
                    q.lines.push(why);
                }
                let price = i64::from(market.prices[k]);
                let duty = n.imported[k] * price / 10_000 * i64::from(*percent - now) * 7 / 1000;
                if duty != 0 {
                    q.lines
                        .push(format!("Customs {} a year", signed_money(duty)));
                } else {
                    q.lines
                        .push(format!("You import no {} today", good.lower()));
                }
                let mut then = n.clone();
                then.tariffs[k] = *percent;
                let shift =
                    market.home_parts(&then, *good).total() - market.home_parts(n, *good).total();
                let here = market.national_price(n, *good);
                if shift.abs() >= 50 {
                    q.lines.push(format!(
                        "Home price from {} to about {}",
                        (here + 50) / 100,
                        (here + shift + 50) / 100
                    ));
                }
                q.lines.push(if *percent > now {
                    format!(
                        "{} grow dearer at home: better for makers, worse for buyers",
                        good.label()
                    )
                } else {
                    format!("{} grow cheaper at home", good.label())
                });
                let sore = self.tariff_victims(content, actor, *good, *percent - now);
                for (other, v) in sore {
                    q.lines.push(format!(
                        "{} opinion with {}",
                        if v < 0 {
                            format!("−{}", -v)
                        } else {
                            format!("+{v}")
                        },
                        name(content, &other)
                    ));
                }
            }
            IndustryOrder::SetExports { good, control } => {
                let k = good.index();
                if n.controls[k] == *control {
                    return Err("This is the rule today.".into());
                }
                let tighter = *control > n.controls[k];
                if tighter && n.exported[k] == 0 {
                    return Err(format!("You export no {} to restrict.", good.lower()));
                }
                q.influence = if tighter { 10 } else { 0 };
                let spare = (n.made[k] - n.need[k]).max(0);
                let after = spare * control.percent() / 100;
                let change = (after - n.exported[k]) * i64::from(market.prices[k]) / 10_000;
                q.lines
                    .push(format!("Exports {} a year", signed_money(change)));
                let share = (n.exported[k] - after) * 10_000 / market.supply[k].max(1);
                let points = share * i64::from(good.info().swing) / 10;
                if points.abs() >= 50 {
                    q.lines.push(format!(
                        "World price {}{} points",
                        if points > 0 { "+" } else { "−" },
                        percent_text(points as i32)
                    ));
                }
                if tighter {
                    q.lines.push(format!(
                        "Unsold {} piles up and slows your {}",
                        good.lower(),
                        good.info().industry.to_lowercase()
                    ));
                    for (other, share) in self.customers(content, actor, *good) {
                        q.lines.push(format!(
                            "−{} opinion with {}, a customer",
                            4 + share / 100,
                            name(content, &other)
                        ));
                    }
                }
            }
            IndustryOrder::Embargo { target, good } => {
                let k = good.index();
                let them = market
                    .nations
                    .get(target)
                    .filter(|_| target != actor)
                    .ok_or("Choose another power.")?;
                if n.embargoes
                    .iter()
                    .any(|e| &e.target == target && e.good == *good)
                {
                    return Err("You already refuse to sell this to them.".into());
                }
                let who = name(content, target);
                if state.has_pact(actor, target, Pact::Alliance)
                    || state.has_pact(actor, target, Pact::Trade)
                {
                    return Err(format!(
                        "You have an agreement with {who}. End it before cutting them off."
                    ));
                }
                if state.trade.denial(actor, target, *good) > 0 || state.at_war(actor, target) {
                    return Err(format!("Trade with {who} is already closed."));
                }
                if n.exported[k] == 0 || them.imported[k] == 0 {
                    return Err(format!("You sell {who} no {}.", good.lower()));
                }
                let share = self.supplier_share(content, target, actor, *good);
                q.influence = 15;
                let cut = i64::from(share) * them.imported[k] / them.need[k].max(1) / 10;
                q.lines.push(format!(
                    "{who} loses about {cut}% of its {} at first",
                    good.lower()
                ));
                q.lines.push(format!(
                    "Other sellers need about {} months to step in",
                    self.replacement_days(actor, *good).div_ceil(30)
                ));
                if matches!(good, Good::Grain | Good::Pharma) {
                    q.lines
                        .push("+3 infamy: food and medicine are different".into());
                }
                q.lines.push(format!("−20 opinion with {who}"));
                q.lines.push("+1 world tension".into());
            }
            IndustryOrder::LiftEmbargo { target, good } => {
                if !n
                    .embargoes
                    .iter()
                    .any(|e| &e.target == target && e.good == *good)
                {
                    return Err("There is nothing to lift.".into());
                }
                q.lines
                    .push(format!("+6 opinion with {}", name(content, target)));
            }
            IndustryOrder::SetReserve { good, days } => {
                let k = good.index();
                if !good.storable() {
                    return Err(format!("{} cannot be stored for long.", good.label()));
                }
                if !RESERVE_DAYS.contains(days) {
                    return Err("Choose 0, 30, 60 or 90 days.".into());
                }
                if n.reserve_days[k] == *days {
                    return Err("This is the target today.".into());
                }
                let goal = n.need[k] * i64::from(*days) / 365;
                let missing = (goal - n.stock[k]).max(0);
                let price = i64::from(market.prices[k]);
                if missing > 0 {
                    q.lines.push(format!(
                        "Buys {} over six months at today's price",
                        money_text(missing * price / 10_000)
                    ));
                } else {
                    q.lines.push("No further purchases".into());
                }
                q.lines
                    .push("Released by itself when supplies run short".into());
                q.lines.push("About 6% a year spoils".into());
            }
            IndustryOrder::SellReserve { good } => {
                let k = good.index();
                if n.stock[k] == 0 {
                    return Err(format!("The {} reserve is empty.", good.lower()));
                }
                q.lines.push(format!(
                    "{} to the Treasury",
                    signed_money(self.reserve_value(n, *good))
                ));
                q.lines.push("The reserve target returns to zero".into());
            }
            IndustryOrder::Research { tech: key } => {
                let t = tech(key).ok_or("Unknown technology.")?;
                match self.tech_status(actor, t) {
                    TechStatus::Known => return Err("Already mastered.".into()),
                    TechStatus::Active(..) => return Err("Already under way.".into()),
                    TechStatus::Locked(why) | TechStatus::Closed(why) => return Err(why),
                    TechStatus::Available => {}
                }
                let teams = n.research.teams as usize;
                if n.research.active.len() >= teams {
                    return Err(format!(
                        "All {teams} research team{} busy. Shelve a project to free one.",
                        if teams == 1 { " is" } else { "s are" }
                    ));
                }
                let (cost, _) = self.research_cost(actor, t);
                let done = n.research.shelved.get(t.key).copied().unwrap_or(0);
                let rate = self.research_rate(content, actor).0;
                let share = (rate / (n.research.active.len() as i64 + 1)).max(1);
                q.days = Some(((cost - done).max(0) / share + 1).min(9999) as u32);
                for e in t.effects {
                    q.lines.push(self.tech_effect_text(content, actor, e));
                }
                if let Some(b) = t.bond {
                    q.lines.push(self.bond_text(content, actor, &b));
                }
                if !market.discovered.contains_key(t.key) {
                    q.lines.push("First to master it wins prestige".into());
                }
                if let Some(rival) = t.excludes.and_then(tech) {
                    q.lines.push(format!("Closes {}", rival.name));
                }
            }
            IndustryOrder::ShelveResearch { tech: key } => {
                if !n.research.active.iter().any(|a| &a.tech == key) {
                    return Err("That project is not running.".into());
                }
                q.lines.push("The work so far is kept for later".into());
            }
            IndustryOrder::Lab(order) => return self.lab_terms(content, actor, order),
            IndustryOrder::Home(order) => return self.home_order_terms(content, actor, order),
            IndustryOrder::FundResearch { level } => {
                if n.research.budget == *level {
                    return Err("This is the budget today.".into());
                }
                q.lines.push(format!(
                    "{}{}% research speed",
                    if level.speed() < 0 { "−" } else { "+" },
                    level.speed().abs()
                ));
                let cost = self.gdp(content, actor) * i64::from(level.cost()) / 10_000;
                q.lines.push(match cost {
                    0 => "No extra cost".into(),
                    c if c < 0 => format!("Saves {} a year", money_text(-c)),
                    c => format!("Costs {} a year", money_text(c)),
                });
            }
        }
        Ok(q)
    }
    fn refund(w: &Works) -> i64 {
        w.paid * i64::from(w.days - w.done) / i64::from(w.days.max(1)) * 80 / 100
    }
    /// What selling a whole reserve would bring in after the traders' cut.
    pub(super) fn reserve_value(&self, n: &NationIndustry, good: Good) -> i64 {
        let k = good.index();
        n.stock[k] * i64::from(self.st().industry.prices[k]) / 10_000 * 94 / 100
    }
    /// Powers that notice a change in a tariff, with the shift in opinion.
    fn tariff_victims(
        &self,
        content: &Content,
        id: &CountryId,
        good: Good,
        change: i32,
    ) -> Vec<(CountryId, i32)> {
        self.suppliers(content, id, good)
            .into_iter()
            .filter_map(|s| match s.origin {
                Origin::Power(other) if s.share >= 80 => {
                    let pact = self.st().has_pact(id, &other, Pact::Trade);
                    let hurt = change * (10 + s.share / 50) / 60 * if pact { 3 } else { 2 } / 2;
                    let shift = if change > 0 {
                        -hurt.clamp(2, 15)
                    } else {
                        (-hurt / 2).clamp(1, 5)
                    };
                    Some((other, shift))
                }
                _ => None,
            })
            .take(3)
            .collect()
    }
    /// Thousandths of `buyer`'s imports of a good that come from `seller`.
    pub fn supplier_share(
        &self,
        content: &Content,
        buyer: &CountryId,
        seller: &CountryId,
        good: Good,
    ) -> i32 {
        self.suppliers(content, buyer, good)
            .iter()
            .find(|s| s.origin == Origin::Power(seller.clone()))
            .map_or(0, |s| s.share)
    }
    /// Powers that buy a noticeable share of a good from this one, largest first.
    pub fn customers(
        &self,
        content: &Content,
        id: &CountryId,
        good: Good,
    ) -> Vec<(CountryId, i32)> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        let mut rows: Vec<(CountryId, i32)> = state
            .industry
            .nations
            .iter()
            .filter(|(other, n)| *other != id && n.imported[good.index()] > 0)
            .map(|(other, _)| (other.clone(), self.supplier_share(content, other, id, good)))
            .filter(|(_, share)| *share >= 80)
            .collect();
        rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        rows.truncate(4);
        rows
    }
    fn my_industry(&mut self, id: &CountryId) -> &mut NationIndustry {
        self.st_mut().industry.nations.get_mut(id).expect("nation")
    }
    /// Influence in the quote is already charged; cash is not.
    pub(in crate::strategy) fn industry_apply(
        &mut self,
        content: &Content,
        id: &CountryId,
        order: &IndustryOrder,
        quote: &Quote,
    ) -> Result<(), String> {
        let me = name(content, id);
        let prices = self.home_targets(id);
        let say = match order {
            IndustryOrder::Expand { .. }
            | IndustryOrder::Modernise { .. }
            | IndustryOrder::TrainCrew => {
                let kind = match order {
                    IndustryOrder::Expand { good } => WorksKind::Expand { good: *good },
                    IndustryOrder::Modernise { good, method } => WorksKind::Modernise {
                        good: *good,
                        method: *method,
                    },
                    _ => WorksKind::Crew,
                };
                let paid = self.strategy_spend(
                    id,
                    Account::Firms,
                    quote.cash.0,
                    "Industrial construction",
                    true,
                );
                let works = Works {
                    id: self.st_mut().allocate(),
                    kind,
                    done: 0,
                    days: quote.days.unwrap_or(1).max(1),
                    paid,
                };
                self.my_industry(id).works.push(works);
                format!("Construction ordered: {}.", kind.title())
            }
            IndustryOrder::Cancel { works } => {
                let n = self.my_industry(id);
                let at = n
                    .works
                    .iter()
                    .position(|w| w.id == *works)
                    .ok_or("That project is no longer in the queue.")?;
                let w = n.works.remove(at);
                self.strategy_receive(id, Self::refund(&w), "Cancelled construction");
                format!("Construction cancelled: {}.", w.kind.title())
            }
            IndustryOrder::Prioritise { works } => {
                let n = self.my_industry(id);
                let at = n
                    .works
                    .iter()
                    .position(|w| w.id == *works)
                    .ok_or("That project is no longer in the queue.")?;
                let w = n.works.remove(at);
                n.works.insert(0, w);
                format!("First in the queue: {}.", w.kind.title())
            }
            IndustryOrder::SetTariff { good, percent } => {
                let now = self.my_industry(id).tariffs[good.index()];
                let sore = self.tariff_victims(content, id, *good, *percent - now);
                self.my_industry(id).tariffs[good.index()] = *percent;
                for (other, v) in sore {
                    self.st_mut().shift_opinion(id, &other, v);
                    if *percent > now {
                        self.notify(
                            &other,
                            format!("{me} raises its {} tariff to {percent}%.", good.lower()),
                        );
                    }
                }
                format!("{} tariff set to {percent}%.", good.label())
            }
            IndustryOrder::SetExports { good, control } => {
                let tighter = *control > self.my_industry(id).controls[good.index()];
                let customers = if tighter {
                    self.customers(content, id, *good)
                } else {
                    vec![]
                };
                self.my_industry(id).controls[good.index()] = *control;
                for (other, share) in &customers {
                    self.st_mut().shift_opinion(id, other, -(4 + share / 100));
                }
                if tighter {
                    self.world_news(
                        &[],
                        &format!(
                            "{me} restricts its {} exports: {}.",
                            good.lower(),
                            control.label().to_lowercase()
                        ),
                    );
                }
                format!("{}: {}.", good.label(), control.label().to_lowercase())
            }
            IndustryOrder::Embargo { target, good } => {
                self.close_tap(id, target, *good);
                if matches!(good, Good::Grain | Good::Pharma) {
                    self.add_infamy(id, 3, "Cut off food or medicine");
                }
                self.shift_tension(1);
                let them = name(content, target);
                self.world_news(
                    &[target],
                    &format!("{me} stops selling {} to {them}.", good.lower()),
                );
                format!("No more {} for {them}.", good.lower())
            }
            IndustryOrder::LiftEmbargo { target, good } => {
                self.my_industry(id)
                    .embargoes
                    .retain(|e| &e.target != target || e.good != *good);
                self.st_mut().shift_opinion(id, target, 6);
                let them = name(content, target);
                self.notify(
                    target,
                    format!("{me} sells {} to {them} again.", good.lower()),
                );
                format!("{} flows to {them} again.", good.label())
            }
            IndustryOrder::SetReserve { good, days } => {
                self.my_industry(id).reserve_days[good.index()] = *days;
                format!("{} reserve: {days} days.", good.label())
            }
            IndustryOrder::SellReserve { good } => {
                let value = self.reserve_value(self.national_industry(id).expect("nation"), *good);
                let n = self.my_industry(id);
                n.stock[good.index()] = 0;
                n.reserve_days[good.index()] = 0;
                let got = self.strategy_receive(id, value, "Strategic reserve sold");
                format!("{} reserve sold for {}.", good.label(), money_text(got))
            }
            IndustryOrder::Research { tech: key } => {
                self.begin_research(id, key);
                let title = tech(key).map_or(key.as_str(), |t| t.name);
                format!("Research begun: {title}.")
            }
            IndustryOrder::ShelveResearch { tech: key } => {
                let r = &mut self.my_industry(id).research;
                if let Some(at) = r.active.iter().position(|a| &a.tech == key) {
                    let a = r.active.remove(at);
                    r.shelved.insert(a.tech, a.done);
                }
                let title = tech(key).map_or(key.as_str(), |t| t.name);
                format!("Research set aside: {title}.")
            }
            IndustryOrder::Lab(order) => self.lab_apply(content, id, order, quote)?,
            IndustryOrder::Home(order) => self.home_order_apply(content, id, order, quote)?,
            IndustryOrder::FundResearch { level } => {
                self.my_industry(id).research.budget = *level;
                let cost = level.cost();
                self.nation_mut(id)
                    .set_modifier("Research budget", EffectKind::Income, -cost);
                format!("Research budget: {}.", level.label().to_lowercase())
            }
        };
        self.home_reprice(id, prices);
        if !say.is_empty() {
            self.event(id, false, say);
        }
        Ok(())
    }
    /// Tell the player when an order lands on them; other governments just know.
    fn notify(&mut self, target: &CountryId, text: String) {
        if target == &self.player {
            self.event(target, false, text);
        }
    }
}
