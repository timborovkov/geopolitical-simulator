//! Read-only projections shared by clients, command checks and the AI.
//! A quote is the single source of truth for what an order costs and whether it
//! is allowed: applying an order re-evaluates exactly the same function.
use super::*;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Quote {
    /// Whole influence points.
    pub influence: i32,
    /// National cash, in millions.
    pub cash: Money,
    pub days: Option<u32>,
    /// Plain-language consequences, most important first.
    pub lines: Vec<String>,
    /// Present when another government must agree.
    pub acceptance: Option<Acceptance>,
}
/// Transparent reasons behind another government's answer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Acceptance {
    pub reasons: Vec<(String, i32)>,
}
impl Acceptance {
    pub fn score(&self) -> i32 {
        self.reasons.iter().map(|(_, v)| v).sum()
    }
    /// The offer is accepted at zero or above.
    pub fn accepted(&self) -> bool {
        self.score() >= 0
    }
    pub(super) fn add(&mut self, label: impl Into<String>, value: i32) {
        if value != 0 {
            self.reasons.push((label.into(), value));
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowerScore {
    pub country: CountryId,
    pub economy: i32,
    pub military: i32,
    pub reach: i32,
    pub prestige: i32,
    pub society: i32,
}
impl PowerScore {
    pub fn total(&self) -> i32 {
        self.economy + self.military + self.reach + self.prestige + self.society
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AmbitionGoal {
    pub label: String,
    pub current: i64,
    pub target: i64,
    pub met: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WarForecast {
    /// Both sides as the attacker's own service sees them.
    pub attacker: Strength,
    pub defender: Strength,
    pub attacker_allies: Vec<CountryId>,
    pub defender_allies: Vec<CountryId>,
    pub notes: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AgendaStatus {
    Completed,
    /// Days elapsed and required.
    Active(u32, u32),
    Available,
    Locked(String),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AchievementDefinition {
    pub id: &'static str,
    pub name: &'static str,
    pub text: &'static str,
    pub icon: &'static str,
}
const fn trophy(
    id: &'static str,
    name: &'static str,
    text: &'static str,
    icon: &'static str,
) -> AchievementDefinition {
    AchievementDefinition {
        id,
        name,
        text,
        icon,
    }
}
static ACHIEVEMENTS: [AchievementDefinition; 20] = [
    trophy(
        "frequent_flyer",
        "Every Envoy Abroad",
        "Have all of your envoys posted at the same time.",
        "airplane",
    ),
    trophy(
        "good_neighbour",
        "Regional Partner",
        "Bring a new regional state into your sphere.",
        "flag",
    ),
    trophy(
        "sun_never_sets",
        "Global Influence",
        "Lead spheres worth 40 weight.",
        "globe",
    ),
    trophy(
        "duty_free",
        "Trading Nation",
        "Sign eight trade agreements and hold them at once.",
        "package",
    ),
    trophy(
        "group_photo",
        "Five Alliances",
        "Sign five alliances and hold them at once.",
        "handshake",
    ),
    trophy(
        "to_do_list",
        "National Planner",
        "Finish five national focuses.",
        "book",
    ),
    trophy(
        "inbox_zero",
        "Long-Term Planner",
        "Finish thirty national focuses.",
        "graduation",
    ),
    trophy(
        "main_character",
        "National Path",
        "Finish fifteen focuses that only your country has.",
        "crown",
    ),
    trophy(
        "terms_and_conditions",
        "Victor's Terms",
        "Impose your terms at the end of a war.",
        "scales",
    ),
    trophy(
        "home_before_christmas",
        "Swift Victory",
        "Win a war that you started in under 200 days.",
        "target",
    ),
    trophy(
        "not_today",
        "Successful Defence",
        "Win a war that another country started.",
        "shield",
    ),
    trophy(
        "some_assembly",
        "Patron State",
        "Hold a client state.",
        "factory",
    ),
    trophy(
        "boring",
        "Five Years of Peace",
        "Spend the first five years without a war.",
        "heart",
    ),
    trophy(
        "suspiciously_popular",
        "Broad Support",
        "Reach 85% approval.",
        "users",
    ),
    trophy(
        "household_name",
        "International Prestige",
        "Reach 95 prestige.",
        "music",
    ),
    trophy(
        "dragons_hoard",
        "Full Treasury",
        "Hold free cash worth a tenth of opening GDP.",
        "vault",
    ),
    trophy(
        "nobodys_debtor",
        "Low National Debt",
        "Bring debt below 5% of opening GDP with no arrears.",
        "coins",
    ),
    trophy(
        "punching_up",
        "Rising Power",
        "Climb three places above your opening power rank.",
        "chart",
    ),
    trophy(
        "two_minutes",
        "Crisis Leadership",
        "Be in office when world tension reaches 70.",
        "warning",
    ),
    trophy(
        "mission_accomplished",
        "Ambition Fulfilled",
        "Fulfil your grand ambition.",
        "trophy",
    ),
];
pub fn achievement_catalogue() -> &'static [AchievementDefinition] {
    &ACHIEVEMENTS
}
/// Compact campaign money, for example `$2.4B`; amounts are held in millions.
pub fn money_text(amount: i64) -> String {
    let sign = if amount < 0 { "−" } else { "" };
    let v = amount.unsigned_abs();
    let scaled = |unit: u64, suffix: &str| {
        let tenths = v / (unit / 10);
        if tenths >= 1000 || tenths.is_multiple_of(10) {
            format!("{sign}${}{suffix}", tenths / 10)
        } else {
            format!("{sign}${}.{}{suffix}", tenths / 10, tenths % 10)
        }
    };
    if v >= 1_000_000 {
        scaled(1_000_000, "T")
    } else if v >= 1000 {
        scaled(1000, "B")
    } else {
        format!("{sign}${v}M")
    }
}
fn signed(v: i64) -> String {
    if v < 0 {
        format!("−{}", v.unsigned_abs())
    } else {
        format!("+{v}")
    }
}
fn span_text(days: u32) -> String {
    if days >= 365 && days.is_multiple_of(365) {
        let years = days / 365;
        format!("{years} year{}", if years == 1 { "" } else { "s" })
    } else {
        match days {
            0..=89 => format!("{days} days"),
            90..=729 => format!("{} months", (days + 15) / 30),
            _ => format!("about {} years", (days + 182) / 365),
        }
    }
}
/// Output of 2000 in millions. Campaigns use [`World::gdp`], which grows.
pub(super) fn gdp(content: &Content, id: &CountryId) -> i64 {
    content.country(id).map_or(1, |d| d.gdp.units().max(1))
}
pub(super) fn bps(content: &Content, id: &CountryId, amount: i32) -> i64 {
    gdp(content, id) * i64::from(amount) / 10_000
}
/// Economic scale of a government at the start: the integer root of GDP in millions.
pub(super) fn scale(content: &Content, id: &CountryId) -> i64 {
    gdp(content, id).isqrt()
}
impl World {
    /// Ten-thousandths of the output of 2000, by the figures of last year.
    pub fn grown(&self, id: &CountryId) -> i64 {
        (self.strategy.as_ref())
            .and_then(|s| s.economy.books.get(&id.0))
            .map_or(ECO_ONE, |b| b.grown)
    }
    /// Yearly output in millions as published last. Costs, debts and power are measured by it.
    pub fn gdp(&self, content: &Content, id: &CountryId) -> i64 {
        let before = content.country(id).map_or(1, |d| d.gdp.units());
        (before * self.grown(id) / ECO_ONE).max(1)
    }
    pub(super) fn bps(&self, content: &Content, id: &CountryId, amount: i32) -> i64 {
        self.gdp(content, id) * i64::from(amount) / 10_000
    }
    /// Economic scale of a government: the integer root of output in millions.
    pub(super) fn scale(&self, content: &Content, id: &CountryId) -> i64 {
        self.gdp(content, id).isqrt()
    }
    /// What an effect does, with sums of money at today's output.
    pub fn effect_text(&self, content: &Content, country: &CountryId, effect: &Effect) -> String {
        effect_text_at(content, country, effect, self.grown(country))
    }
}
pub(super) fn name(content: &Content, id: &CountryId) -> String {
    content
        .country(id)
        .map_or_else(|| id.0.clone(), |d| d.name.clone())
}
/// Names that take an article inside a sentence, written as a person would write them.
pub fn with_articles(text: &str) -> String {
    const NAMES: [&str; 13] = [
        "United States",
        "United Kingdom",
        "United Arab Emirates",
        "Netherlands",
        "Philippines",
        "Central African Republic",
        "DR Congo",
        "Dominican Republic",
        "Bahamas",
        "Comoros",
        "Gambia",
        "Maldives",
        "Solomon Islands",
    ];
    let mut out = String::with_capacity(text.len() + 8);
    let mut rest = text;
    while let Some((at, found)) = NAMES
        .iter()
        .filter_map(|n| rest.find(n).map(|i| (i, *n)))
        .min()
    {
        let (before, after) = (&rest[..at], &rest[at + found.len()..]);
        out.push_str(before);
        let article = out.to_lowercase();
        // A heading such as "United States: ..." keeps its bare name.
        if !article.ends_with("the ") && !article.ends_with('"') && !after.starts_with(':') {
            let opens = out.is_empty()
                || [". ", "? ", "! ", "World news: "]
                    .iter()
                    .any(|p| out.ends_with(p));
            out.push_str(if opens { "The " } else { "the " });
        }
        out.push_str(found);
        rest = after;
    }
    out.push_str(rest);
    out
}
pub(super) fn target_name(content: &Content, code: &str) -> String {
    content
        .strategy
        .as_ref()
        .and_then(|s| s.minor(code))
        .map_or_else(
            || name(content, &CountryId(code.into())),
            |m| m.name.clone(),
        )
}
pub fn effect_text(content: &Content, country: &CountryId, effect: &Effect) -> String {
    effect_text_at(content, country, effect, ECO_ONE)
}
fn effect_text_at(content: &Content, country: &CountryId, effect: &Effect, grown: i64) -> String {
    use EffectKind as E;
    let v = signed(i64::from(effect.amount));
    let whom = effect.target.as_deref().map(|t| {
        if t == "all" {
            "every government".to_string()
        } else if effect.kind == E::RegionInfluence {
            content
                .strategy
                .as_ref()
                .and_then(|s| s.regions.get(t).cloned())
                .unwrap_or_else(|| t.into())
        } else {
            target_name(content, t)
        }
    });
    let whom = whom.unwrap_or_default();
    let share = |amount: i32| bps(content, country, amount) * grown / ECO_ONE;
    let money = |amount: i64| {
        if amount < 0 {
            money_text(amount)
        } else {
            format!("+{}", money_text(amount))
        }
    };
    let mut text = match effect.kind {
        E::Approval => format!("{v} approval"),
        E::EliteSupport => format!("{v} elite support"),
        E::LegislativeSupport => format!("{v} legislative support"),
        E::Administration => format!("{v} administration"),
        E::EnergyCapacity => format!("{v} energy capacity"),
        E::FoodCapacity => format!("{v} food capacity"),
        E::Cash => money(share(effect.amount)),
        E::Influence => format!("{v} influence"),
        E::Prestige => format!("{v} prestige"),
        E::Tension => format!("{v} world tension"),
        E::Readiness => format!("{v} readiness"),
        E::Army => format!("{v}% army strength"),
        E::Navy => format!("{v}% naval strength"),
        E::Air => format!("{v}% air strength"),
        E::Opinion => format!("{v} opinion with {whom}"),
        E::RegionInfluence => format!("{v} influence share across {whom}"),
        E::InfluenceGain => {
            let sign = if effect.amount < 0 { "−" } else { "+" };
            let a = effect.amount.unsigned_abs();
            format!("{sign}{}.{:02} influence a day", a / 100, a % 100)
        }
        E::Income => format!("{} a year", money(share(effect.amount))),
        E::PublicMood => format!("{v} lasting approval"),
        E::Combat => format!("{v}% combat strength"),
        E::Procurement => {
            if effect.amount >= 0 {
                format!("−{}% force costs", effect.amount)
            } else {
                format!("+{}% force costs", -effect.amount)
            }
        }
        E::EnvoyEffect => format!("{v}% envoy effectiveness"),
        E::EnvoySlots => format!(
            "{v} envoy slot{}",
            if effect.amount.abs() == 1 { "" } else { "s" }
        ),
        E::Covert => format!("{v}% covert security"),
        E::Research => format!("{v}% research speed"),
        E::Production => format!("{v}% industrial output"),
    };
    if let Some(days) = effect.days {
        text += &format!(" for {}", span_text(days));
    }
    text
}

fn affordable(state: &Nation, free_cash: i64, quote: Quote) -> Result<Quote, String> {
    if quote.influence * 100 > state.influence {
        return Err(format!(
            "Needs {} influence; you have {}.",
            quote.influence,
            state.influence / 100
        ));
    }
    if quote.cash.0 > free_cash.max(0) {
        return Err(format!(
            "Needs {} in free cash; you have {}.",
            money_text(quote.cash.0),
            money_text(free_cash.max(0))
        ));
    }
    Ok(quote)
}
/// The opening strength of every power. It depends on the pack alone and takes a whole
/// opening state to work out, so the last answer is kept for as long as the pack is used.
fn opening_scores(content: &Content) -> std::sync::Arc<Vec<(CountryId, i32)>> {
    type Kept = Option<(u64, std::sync::Arc<Vec<(CountryId, i32)>>)>;
    static KEPT: std::sync::Mutex<Kept> = std::sync::Mutex::new(None);
    let hash = content.hash();
    let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((of, scores)) = &*kept
        && *of == hash
    {
        return scores.clone();
    }
    let scores = StrategyState::opening(content).map_or(vec![], |state| {
        let size = |c: &CountryId| scale(content, c);
        let list = World::scores(content, &state, size, |c| {
            let approval = content.country(c).map_or(50, |d| d.approval.units() as i32);
            (100, approval, 95)
        });
        list.iter()
            .map(|s| (s.country.clone(), s.total()))
            .collect()
    });
    let scores = std::sync::Arc::new(scores);
    *kept = Some((hash, scores.clone()));
    scores
}
impl World {
    pub(super) fn st(&self) -> &StrategyState {
        self.strategy.as_ref().expect("grand-strategy state")
    }
    pub(super) fn st_mut(&mut self) -> &mut StrategyState {
        self.strategy.as_mut().expect("grand-strategy state")
    }
    pub(super) fn nation(&self, id: &CountryId) -> &Nation {
        &self.st().nations[id]
    }
    pub(super) fn nation_mut(&mut self, id: &CountryId) -> &mut Nation {
        self.st_mut().nations.get_mut(id).expect("nation")
    }
    /// Indexed draw in 0..n; never depends on evaluation order.
    pub(super) fn roll(&self, key: &str, n: i32) -> i32 {
        let h = crate::stable_hash(format!("{}:{}:{key}", self.seed, self.day.units()).as_bytes());
        let mixed = (h ^ (h >> 29)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        ((mixed >> 33) % u64::from(n.unsigned_abs().max(1))) as i32
    }
    pub(super) fn sphere_weight(&self, content: &Content, id: &CountryId) -> i32 {
        content.strategy.as_ref().map_or(0, |rules| {
            self.st()
                .sphere_members(id)
                .filter_map(|code| rules.minor(code))
                .map(|m| m.weight)
                .sum()
        })
    }
    pub(super) fn force_unit_cost(&self, content: &Content, id: &CountryId, branch: Branch) -> i64 {
        let base = match branch {
            Branch::Army => 240,
            Branch::Navy => 1200,
            Branch::Air => 800,
        };
        let discount = i64::from(
            self.nation(id)
                .modifier(EffectKind::Procurement)
                .clamp(-50, 60),
        );
        (base * self.scale(content, id).clamp(150, 2000) * (100 - discount) / 100_000).max(1)
    }
    /// Yearly cost in millions of strength above what the ordinary budget carries.
    fn extra_force_upkeep(&self, content: &Content, id: &CountryId) -> i64 {
        let n = self.nation(id);
        let excess = i64::from(n.total_force() - n.baseline_force);
        if excess <= 0 {
            return 0;
        }
        let total = i64::from(n.total_force().max(1));
        let value: i64 = Branch::ALL
            .iter()
            .map(|b| i64::from(n.force(*b)) * self.force_unit_cost(content, id, *b))
            .sum();
        value * excess / total * 8 / 100
    }
    /// Yearly cost in millions of keeping the whole establishment equipped and paid.
    fn standing_force_upkeep(&self, content: &Content, id: &CountryId) -> i64 {
        let n = self.nation(id);
        Branch::ALL
            .iter()
            .map(|b| i64::from(n.force(*b)) * self.force_unit_cost(content, id, *b))
            .sum::<i64>()
            * FORCE_UPKEEP_PERCENT
            / 100
    }
    /// Yearly rate at which ministries find uses for cash nobody has claimed.
    pub(super) fn idle_cash_spending(&self, content: &Content, id: &CountryId) -> i64 {
        let idle = self.cash_reserve(content, id, IDLE_CASH_BPS).max(0);
        idle * IDLE_CASH_PERCENT / 100
    }
    /// Where readiness settles: temperament and world tension in peace, orders otherwise.
    pub(super) fn readiness_target(
        &self,
        content: &Content,
        id: &CountryId,
        level: Mobilisation,
    ) -> i32 {
        let temper = content
            .strategy
            .as_ref()
            .and_then(|s| s.nation(id))
            .map_or(0, |n| n.assertiveness);
        let peace = (35 + temper / 3 + self.st().tension / 5 + self.base_readiness(id)).min(70);
        match level {
            Mobilisation::Peacetime => peace,
            Mobilisation::Heightened => peace.max(75),
            Mobilisation::Mobilised => 100,
        }
    }
    pub(super) fn deal_cost(&self, content: &Content, id: &CountryId, weight: i32) -> i64 {
        self.bps(content, id, 6 + 2 * weight).max(1)
    }
    /// What a development deal is worth: big economies build more, old ties open doors,
    /// and a state that already has a patron listens with half an ear.
    pub(super) fn deal_share(&self, content: &Content, id: &CountryId, code: &str) -> i32 {
        let state = self.st();
        let ties = content
            .strategy
            .as_ref()
            .and_then(|s| s.minor(code)?.leanings.get(id).copied())
            .unwrap_or(0);
        let taken = state.minors[code].sphere.as_ref().is_some_and(|o| o != id);
        let full = 7 + (self.scale(content, id) / 900).min(6) as i32 + ties.min(25) / 5;
        if taken { full * 2 / 3 } else { full }
    }
    pub(super) fn intervention_cost(&self, content: &Content, id: &CountryId, weight: i32) -> i64 {
        self.bps(content, id, 4 + 2 * weight).max(1)
    }
    /// Strength deployable without a shared land border.
    pub(super) fn projection(n: &Nation) -> i32 {
        (n.army * 10).min(n.navy * 12) / 10 + n.air * 6 / 10 + n.navy / 2
    }
    pub(super) fn intervention_chance(
        &self,
        content: &Content,
        actor: &CountryId,
        code: &str,
    ) -> i32 {
        let (Some(rules), Some(minor)) = (
            content.strategy.as_ref().and_then(|s| s.minor(code)),
            self.st().minors.get(code),
        ) else {
            return 0;
        };
        let n = self.nation(actor);
        let reach = Self::projection(n) * n.readiness.max(20) / 100;
        let share = minor.influence.get(actor).copied().unwrap_or(0);
        let guarded = minor.sphere.as_ref().is_some_and(|s| s != actor);
        (32 + reach / 2 + share / 4
            - rules.weight * 5
            - (minor.stability - 40) / 2
            - if guarded { 15 } else { 0 }
            - if self.peacekept(code) { 25 } else { 0 })
        .clamp(5, 90)
    }
    pub(super) fn exposure_chance(&self, actor: &CountryId, target: &CountryId) -> i32 {
        (50 - self.network_cover(actor, target) - self.nation(actor).modifier(EffectKind::Covert))
            .clamp(5, 90)
    }
    /// Smaller donor or recipient economy bounds a single aid package.
    pub(super) fn aid_amount(&self, content: &Content, from: &CountryId, to: &CountryId) -> i64 {
        self.bps(content, from, 20)
            .min(self.bps(content, to, 100))
            .max(1)
    }
    pub(super) fn aid_opinion(&self, content: &Content, from: &CountryId, to: &CountryId) -> i32 {
        let amount = self.aid_amount(content, from, to);
        8 + (amount * 800 / self.gdp(content, to)).clamp(0, 8) as i32
    }

    /// Cost, conditions and consequences of an order for one government today.
    pub fn strategy_quote(
        &self,
        content: &Content,
        actor: &CountryId,
        action: &StrategyAction,
    ) -> Result<Quote, String> {
        let quote = self.strategy_terms(content, actor, action)?;
        affordable(
            self.nation(actor),
            self.countries[actor].available_cash().0,
            quote,
        )
    }
    /// The same terms without checking that the government can pay for them today,
    /// so a client can show the price of an order that is still out of reach.
    pub fn strategy_terms(
        &self,
        content: &Content,
        actor: &CountryId,
        action: &StrategyAction,
    ) -> Result<Quote, String> {
        let (Some(state), Some(rules)) = (&self.strategy, &content.strategy) else {
            return Err("Grand-strategy orders are not available in this campaign".into());
        };
        let nation = state.nations.get(actor).ok_or("Unknown government")?;
        if !self.countries.contains_key(actor) {
            return Err("Unknown government".into());
        }
        self.face_refusal(content, actor, action)?;
        let mut quote = self.quote_order(content, state, rules, nation, actor, action)?;
        for line in &mut quote.lines {
            *line = with_articles(line);
        }
        if state.cheats.yesmen
            && actor == &self.player
            && let Some(answer) = &mut quote.acceptance
            && !answer.accepted()
        {
            let missing = -answer.score();
            answer.add("Cheat: everyone says yes", missing);
        }
        Ok(quote)
    }
    fn quote_order(
        &self,
        content: &Content,
        state: &StrategyState,
        rules: &StrategyDefinition,
        nation: &Nation,
        actor: &CountryId,
        action: &StrategyAction,
    ) -> Result<Quote, String> {
        let mut q = Quote::default();
        let is_player = actor == &self.player;
        let foreign = |target: &CountryId| -> Result<String, String> {
            if target == actor {
                return Err("Choose another government.".into());
            }
            if !state.nations.contains_key(target) {
                return Err("Unknown government.".into());
            }
            Ok(name(content, target))
        };
        let cooldown = |target: &CountryId| -> Result<(), String> {
            match state
                .relation(actor, target)
                .and_then(|r| r.cooldown_until)
                .filter(|d| *d > self.day)
            {
                Some(day) => Err(format!(
                    "{} will hear nothing new until {}.",
                    name(content, target),
                    spelled(day)
                )),
                None => Ok(()),
            }
        };
        if let StrategyAction::TakeOver { country } = action {
            return self.takeover_terms(content, actor, country);
        }
        if let StrategyAction::Cheat(order) = action {
            return self.cheat_terms(content, actor, order);
        }
        self.statehood_bar(content, actor, action)?;
        match action {
            StrategyAction::Union(order) => return self.union_terms(content, actor, order),
            StrategyAction::Rebellion(order) => return self.rebel_terms(content, actor, order),
            StrategyAction::Charter(order) => return self.charter_terms(content, actor, order),
            StrategyAction::SelfRule(order) => return self.self_rule_terms(content, actor, order),
            StrategyAction::Politics(order) => return self.politics_terms(content, actor, order),
            StrategyAction::Industry(order) => return self.industry_terms(content, actor, order),
            StrategyAction::Statecraft(order) => {
                return self.statecraft_terms(content, actor, order);
            }
            StrategyAction::Theatre(order) => return self.theatre_terms(content, actor, order),
            StrategyAction::Trade(order) => return self.trade_terms(content, actor, order),
            StrategyAction::Finance(order) => return self.finance_terms(content, actor, order),
            StrategyAction::Nuclear(order) => return self.nuclear_terms(content, actor, order),
            StrategyAction::Province(order) => return self.province_terms(content, actor, order),
            StrategyAction::Route(order) => return self.route_terms(content, actor, order),
            StrategyAction::Shock(order) => return self.shock_terms(content, actor, order),
            StrategyAction::Population(order) => {
                return self.population_terms(content, actor, order);
            }
            StrategyAction::Economy(order) => return self.economy_terms(content, actor, order),
            StrategyAction::Configure {
                difficulty,
                ambition,
            } => {
                if !is_player {
                    return Err("Only the player chooses an ambition.".into());
                }
                if state.ambition_won.is_some() && *ambition != state.ambition {
                    return Err("Your ambition is already fulfilled.".into());
                }
                q.lines.push(format!("Ambition: {}", ambition.label()));
                q.lines.push(match difficulty {
                    Difficulty::Relaxed => "Relaxed: 25% more influence, patient rivals".into(),
                    Difficulty::Standard => "Standard: an even field".into(),
                    Difficulty::Ruthless => "Ruthless: 20% less influence, sharper rivals".into(),
                });
                if *ambition != state.ambition && state.ambition_days > 0 {
                    q.lines
                        .push("Progress towards the previous ambition is lost".into());
                }
            }
            StrategyAction::TakeOver { .. } | StrategyAction::Cheat(_) => {
                unreachable!("answered above")
            }
            StrategyAction::StartAgenda { agenda } => {
                let focus = agenda.clone();
                q = self.focus_terms(content, actor, &FocusOrder::Start { focus })?;
            }
            StrategyAction::Focus(order) => q = self.focus_terms(content, actor, order)?,
            StrategyAction::ResolveDecision { decision, option } => {
                if !is_player {
                    return Err("This decision belongs to another government.".into());
                }
                let pending = state
                    .decisions
                    .iter()
                    .find(|d| d.id == *decision)
                    .ok_or("That decision is no longer open.")?;
                if is_shock_card(&pending.event) {
                    return self.shock_card_terms(content, &pending.event, *option);
                }
                if is_story(&pending.event) {
                    self.story_quote(content, actor, &pending.event, *option, &mut q)?;
                    return Ok(q);
                }
                let chosen = rules
                    .event(&pending.event)
                    .and_then(|e| e.options.get(*option))
                    .ok_or("Unknown option.")?;
                for e in &chosen.effects {
                    if e.kind == EffectKind::Cash && e.amount < 0 {
                        q.cash.0 -= self.bps(content, actor, e.amount);
                    }
                    if e.kind == EffectKind::Influence && e.amount < 0 {
                        q.influence -= e.amount;
                    }
                    if e.amount != 0 {
                        q.lines.push(self.effect_text(content, actor, e));
                    }
                }
            }
            StrategyAction::AssignEnvoy { target } => {
                let major = CountryId(target.clone());
                if &major == actor {
                    return Err("Choose another government.".into());
                }
                let is_major = state.nations.contains_key(&major);
                if !is_major && !state.minors.contains_key(target) {
                    return Err("Unknown destination.".into());
                }
                let place = target_name(content, target);
                if !is_major {
                    self.occupied_refusal(content, target)?;
                }
                if nation.envoys.iter().any(|e| &e.target == target) {
                    return Err(format!("An envoy is already posted to {place}."));
                }
                if is_major && state.at_war(actor, &major) {
                    return Err(format!("You are at war with {place}."));
                }
                let slots = self.envoy_slots(content, actor);
                if nation.envoys.len() as i32 >= slots {
                    return Err(format!("All {slots} envoys are posted; recall one first."));
                }
                q.influence = 5;
                if let Some(t) = self.pledged_out(actor, target) {
                    q.lines.push(format!(
                        "This breaks your treaty with {}: −35 trust, +7 infamy",
                        name(content, t.other(actor))
                    ));
                }
                if is_major {
                    q.lines.push(format!(
                        "{} opinion with {place} each month",
                        signed(i64::from(self.envoy_opinion(actor)))
                    ));
                } else {
                    let own = state.minors[target]
                        .influence
                        .get(actor)
                        .copied()
                        .unwrap_or(0);
                    q.lines.push(format!(
                        "About {} share in {place} each month (now {own}%)",
                        signed(i64::from(self.envoy_share(content, actor, target)))
                    ));
                    let ties = rules
                        .minor(target)
                        .map_or(0, |m| m.leanings.get(actor).copied().unwrap_or(0));
                    if ties < 10 {
                        q.lines
                            .push(format!("Few ties to {place}, so envoys there work slowly"));
                    }
                    q.lines.push(format!(
                        "A sphere needs {SPHERE_THRESHOLD}% and a 15-point lead"
                    ));
                }
            }
            StrategyAction::RecallEnvoy { target } => {
                if !nation.envoys.iter().any(|e| &e.target == target) {
                    return Err("No envoy is posted there.".into());
                }
                q.lines.push(format!(
                    "The envoy to {} comes home and can be reassigned",
                    target_name(content, target)
                ));
            }
            StrategyAction::ProposePact { target, pact } => {
                let them = foreign(target)?;
                // Two governments can hold sanctions against each other.
                let held = if *pact == Pact::Sanctions {
                    state.trade.case(actor, target).is_some()
                } else {
                    state.has_pact(actor, target, *pact)
                };
                if held {
                    return Err(format!("{} with {them} is already in force.", pact.label()));
                }
                if state.at_war(actor, target) {
                    return Err(format!("You are at war with {them}."));
                }
                if *pact == Pact::Sanctions {
                    if state.has_pact(actor, target, Pact::Alliance) {
                        return Err(format!("{them} is your ally."));
                    }
                    q.influence = 25;
                    q.lines = vec![
                        format!("−20 opinion with {them}"),
                        format!("{them} loses income and an existing trade agreement"),
                        "Makes a later declaration of war cheaper".into(),
                    ];
                } else {
                    self.embassy_bar(content, actor, target)?;
                    if state.has_pact(actor, target, Pact::Sanctions) {
                        return Err("Sanctions stand in the way; they must be lifted first.".into());
                    }
                    if *pact == Pact::Nonaggression && state.has_pact(actor, target, Pact::Alliance)
                    {
                        return Err(format!("{them} is already your ally."));
                    }
                    if *pact == Pact::Alliance
                        && (nation.overlord.is_some() || state.nations[target].overlord.is_some())
                    {
                        return Err("Client states cannot sign alliances.".into());
                    }
                    if state
                        .proposals
                        .iter()
                        .any(|p| &p.from == actor && p.kind == ProposalKind::Pact(*pact))
                        && target == &self.player
                    {
                        return Err("That offer is already on the table.".into());
                    }
                    cooldown(target)?;
                    q.influence = match pact {
                        Pact::Trade => 20,
                        Pact::Nonaggression => 15,
                        _ => 45,
                    };
                    q.lines = match pact {
                        Pact::Trade => vec![
                            format!(
                                "+{} a year for you",
                                money_text(self.trade_value(content, actor, target))
                            ),
                            format!(
                                "+{} a year for {them}",
                                money_text(self.trade_value(content, target, actor))
                            ),
                            "Relations settle 10 points warmer".into(),
                        ],
                        Pact::Nonaggression => {
                            vec!["Neither side can declare war on the other".into()]
                        }
                        _ => vec![
                            "Allies are called when either side is attacked".into(),
                            "Neither side can declare war on the other".into(),
                            "Relations settle 15 points warmer".into(),
                        ],
                    };
                    if target != &self.player {
                        let answer = self.pact_acceptance(content, actor, target, *pact);
                        q.lines.push(if answer.accepted() {
                            format!("{them} would accept")
                        } else {
                            format!("{them} would refuse; asking anyway costs 5 influence")
                        });
                        q.acceptance = Some(answer);
                    }
                }
            }
            StrategyAction::BreakPact { target, pact } => {
                let them = foreign(target)?;
                let Some(relation) = state
                    .relation(actor, target)
                    .filter(|r| r.pacts.contains(pact))
                else {
                    return Err(format!("No {} is in force.", pact.label().to_lowercase()));
                };
                if *pact == Pact::Sanctions {
                    if relation.sanctioned_by.as_ref() != Some(actor)
                        && state.trade.case(actor, target).is_none()
                    {
                        return Err(format!("Only {them} can lift these sanctions."));
                    }
                    q.lines = vec![format!("+10 opinion with {them}")];
                } else {
                    q.influence = 15;
                    q.lines = match pact {
                        Pact::Alliance => {
                            vec![format!("−30 opinion with {them}"), "−10 prestige".into()]
                        }
                        Pact::Nonaggression => vec![
                            format!("−15 opinion with {them}"),
                            "A 180-day truce still holds".into(),
                        ],
                        _ => vec![
                            format!("−15 opinion with {them}"),
                            "Both sides lose the trade income".into(),
                        ],
                    };
                }
            }
            StrategyAction::Respond { proposal, accept } => {
                if !is_player {
                    return Err("This proposal belongs to another government.".into());
                }
                let p = state
                    .proposals
                    .iter()
                    .find(|p| p.id == *proposal)
                    .ok_or("That proposal has lapsed.")?;
                let them = name(content, &p.from);
                match (&p.kind, accept) {
                    (ProposalKind::Pact(pact), true) => q
                        .lines
                        .push(format!("{} with {them} takes effect", pact.label())),
                    (ProposalKind::Pact(_), false) => {
                        q.lines.push(format!("−3 opinion with {them}"));
                    }
                    (ProposalKind::CallToArms { war }, true) => {
                        let w = state.war(*war).ok_or("That war is over.")?;
                        q.lines.push(format!(
                            "You go to war with {}",
                            name(
                                content,
                                if w.defenders.contains(&p.from) {
                                    &w.attacker
                                } else {
                                    &w.defender
                                }
                            )
                        ));
                        q.lines.push("+5 prestige".into());
                    }
                    (ProposalKind::CallToArms { war }, false)
                        if self.called_to_attack(&p.from, *war) =>
                    {
                        q.lines = vec![
                            format!("The alliance with {them} survives with +20 strain"),
                            format!("−4 prestige and −15 trust with {them}"),
                        ];
                    }
                    (ProposalKind::CallToArms { .. }, false) => {
                        q.lines = vec![
                            format!("The alliance with {them} ends"),
                            "−12 prestige".into(),
                            format!("−30 opinion with {them}"),
                        ];
                    }
                    (ProposalKind::Peace { war, terms }, true) => {
                        let w = state.war(*war).ok_or("That war is over.")?;
                        q.lines = self.peace_lines(content, w, &p.from, *terms);
                    }
                    (ProposalKind::Peace { .. }, false) => q.lines.push("The war goes on".into()),
                }
            }
            StrategyAction::Denounce { target } => {
                let them = foreign(target)?;
                if state.has_pact(actor, target, Pact::Alliance) {
                    return Err(format!("{them} is your ally."));
                }
                cooldown(target)?;
                q.influence = 8;
                q.lines = vec![
                    format!("−15 opinion with {them}"),
                    format!("−2 prestige for {them}"),
                    format!("+3 opinion with governments hostile to {them}"),
                    "+1 world tension".into(),
                ];
            }
            StrategyAction::SendAid { target } => {
                let them = foreign(target)?;
                if state.at_war(actor, target) {
                    return Err(format!("You are at war with {them}."));
                }
                cooldown(target)?;
                q.influence = 5;
                q.cash = Money(self.aid_amount(content, actor, target));
                q.lines = vec![
                    format!(
                        "+{} opinion with {them}",
                        self.aid_opinion(content, actor, target)
                    ),
                    "+1 prestige".into(),
                ];
            }
            StrategyAction::Destabilise { target } => {
                let them = foreign(target)?;
                if state.has_pact(actor, target, Pact::Alliance) {
                    return Err(format!("{them} is your ally."));
                }
                cooldown(target)?;
                q.influence = 35;
                q.lines = vec![
                    format!("−6 approval and −5 elite support in {them}"),
                    format!(
                        "{}% chance of exposure: −25 opinion, −4 prestige, +4 infamy, +2 world tension",
                        self.exposure_chance(actor, target)
                    ),
                ];
            }
            StrategyAction::Recruit { branch } => {
                if let Some(until) = nation.disarmed_until.filter(|d| *d > self.day) {
                    return Err(format!(
                        "Disarmament terms forbid recruitment until {}.",
                        spelled(until)
                    ));
                }
                if nation.recruits.len() >= MAX_RECRUITS {
                    return Err(format!("All {MAX_RECRUITS} training programmes are busy."));
                }
                let queued: i32 = nation.recruits.iter().map(|r| r.points).sum();
                if nation.total_force() + queued + RECRUIT_POINTS > nation.baseline_force * 2 + 20 {
                    return Err("Your forces are at the limit the country can sustain.".into());
                }
                q.influence = 5;
                // Expansion beyond the opening establishment is progressively dearer.
                let excess = (nation.total_force() + queued - nation.baseline_force).max(0) * 100
                    / nation.baseline_force.max(1);
                let unit = self.force_unit_cost(content, actor, *branch);
                q.cash = Money(unit * i64::from(RECRUIT_POINTS) * i64::from(100 + excess) / 100);
                q.days = Some(match branch {
                    Branch::Army => 90,
                    Branch::Navy => 240,
                    Branch::Air => 150,
                });
                q.lines
                    .push(format!("+{RECRUIT_POINTS} {} strength", branch.label()));
                if nation.total_force() + queued + RECRUIT_POINTS > nation.baseline_force {
                    q.lines.push(format!(
                        "About {} a year in upkeep above the ordinary budget",
                        money_text((unit * i64::from(RECRUIT_POINTS) * 8 / 100).max(1))
                    ));
                }
            }
            StrategyAction::Mobilise { level } => {
                if *level == nation.mobilisation {
                    return Err(format!("Already at {}.", level.label().to_lowercase()));
                }
                let target = self.readiness_target(content, actor, *level);
                let yearly = match level {
                    Mobilisation::Peacetime => 0,
                    Mobilisation::Heightened => self.bps(content, actor, 30),
                    Mobilisation::Mobilised => self.bps(content, actor, 120),
                };
                if *level > nation.mobilisation {
                    q.influence = 10;
                }
                q.lines
                    .push(format!("Readiness moves towards {target}%, week by week"));
                if yearly > 0 {
                    q.lines.push(format!("Costs {} a year", money_text(yearly)));
                }
                if *level > nation.mobilisation {
                    q.lines.push(format!(
                        "+{} world tension",
                        if *level == Mobilisation::Mobilised {
                            2
                        } else {
                            1
                        }
                    ));
                }
            }
            StrategyAction::SetStance { stance } => {
                if *stance == nation.stance {
                    return Err("That stance is already in force.".into());
                }
                q.lines = match stance {
                    Stance::Defensive => vec![
                        "Stronger at home, weaker abroad".into(),
                        "30% fewer losses, slower movement".into(),
                    ],
                    Stance::Balanced => vec!["Ordinary strength, pace and losses".into()],
                    Stance::Offensive => vec![
                        "10% stronger and 30% faster movement either way".into(),
                        "50% heavier losses".into(),
                    ],
                };
            }
            StrategyAction::DeclareWar { target, goal } => {
                let them = foreign(target)?;
                self.war_legal(content, actor, target)?;
                if *goal == WarGoal::Client {
                    self.client_legal(content, actor, target)?;
                }
                let opinion = state.opinion(actor, target);
                let pretext = self.pretext_total(content, actor, &target.0);
                let justified = opinion < -60
                    || state.has_pact(actor, target, Pact::Sanctions)
                    || pretext >= JUSTIFIED_WAR;
                let case = self.war_case(content, actor, target, *goal);
                q.influence = if justified { 30 } else { 60 } + case.influence;
                q.lines.extend(Self::case_lines(&case));
                if !justified {
                    q.lines.push(format!(
                        "Pretext {pretext} of {JUSTIFIED_WAR}: a prepared case would halve the cost"
                    ));
                }
                q.lines.push(format!("If you win: {}", goal_text(*goal)));
                if let Some(forecast) = self.war_forecast(content, actor, target) {
                    q.lines.push(format!(
                        "Expected strength {} against {}",
                        forecast.attacker.text(),
                        forecast.defender.text()
                    ));
                    if !forecast.defender_allies.is_empty() {
                        q.lines.push(format!(
                            "{} would join {them}",
                            forecast
                                .defender_allies
                                .iter()
                                .map(|a| name(content, a))
                                .collect::<Vec<_>>()
                                .join(", ")
                        ));
                    }
                }
                q.lines
                    .push("+8 world tension; other governments think less of you".into());
                if opinion > -30 {
                    q.lines.push("−6 prestige: an unprovoked war".into());
                }
                q.lines
                    .push(self.war_infamy_line(actor, target, opinion, &case));
                q.lines.extend(self.alarm_line(
                    content,
                    actor,
                    &target.0,
                    attack_alarm(case.weight),
                ));
            }
            StrategyAction::LaunchOffensive { war } => {
                self.guns_silent(*war)?;
                let w = state.war(*war).ok_or("That war is over.")?;
                if w.side(actor).is_none() {
                    return Err("You are not fighting this war.".into());
                }
                if w.offensives.contains(actor) {
                    return Err("An offensive is already ordered for this week.".into());
                }
                q.influence = 15;
                q.lines = vec![
                    "All-out attack on the main front this week: +35% strength".into(),
                    "75% heavier losses, more stores used and +2 war exhaustion".into(),
                ];
            }
            StrategyAction::SeekPeace { war, terms } => {
                let w = state.war(*war).ok_or("That war is over.")?;
                if !w.leads(actor) {
                    return Err("Only the leading belligerents can negotiate.".into());
                }
                let other = if &w.attacker == actor {
                    &w.defender
                } else {
                    &w.attacker
                };
                if *terms == PeaceTerms::Enforce && w.score_for(actor) < 25 {
                    return Err("You must be winning clearly to dictate terms (score 25).".into());
                }
                if *terms != PeaceTerms::Concede {
                    cooldown(other)?;
                }
                if other == &self.player
                    && state.proposals.iter().any(
                        |p| matches!(p.kind, ProposalKind::Peace { war: id, .. } if id == *war),
                    )
                {
                    return Err("Terms are already on the table.".into());
                }
                q.lines = self.peace_lines(content, w, actor, *terms);
                if other != &self.player && *terms != PeaceTerms::Concede {
                    let answer = self.peace_acceptance(content, w, actor, *terms);
                    q.lines.push(format!(
                        "{} would {}",
                        name(content, other),
                        if answer.accepted() {
                            "accept"
                        } else {
                            "refuse, and close talks for 30 days"
                        }
                    ));
                    q.acceptance = Some(answer);
                }
            }
            StrategyAction::Develop { target } => {
                let minor = state.minors.get(target).ok_or("Unknown regional state.")?;
                let d = rules.minor(target).ok_or("Unknown regional state.")?;
                self.occupied_refusal(content, target)?;
                if let Some(day) = minor.next_deal.get(actor).filter(|n| **n > self.day) {
                    return Err(format!(
                        "The last deal with {} is still being built. The next can be signed from {}.",
                        d.name,
                        spelled(*day)
                    ));
                }
                let own = minor.influence.get(actor).copied().unwrap_or(0);
                if own >= 95 {
                    return Err(format!(
                        "{} already follows your lead in everything.",
                        d.name
                    ));
                }
                q.influence = 30;
                q.cash = Money(self.deal_cost(content, actor, d.weight));
                q.lines = vec![
                    format!(
                        "+{} points of share in {}, at the expense of the strongest rival",
                        self.deal_share(content, actor, target).min(100 - own),
                        d.name
                    ),
                    format!(
                        "+{DEAL_STABILITY} stability: a steadier state is less likely to turn on its patron"
                    ),
                ];
                if let Some(owner) = minor.sphere.as_ref().filter(|o| *o != actor) {
                    q.lines.push(format!(
                        "−5 opinion with {}, whose sphere this is",
                        name(content, owner)
                    ));
                }
                if let Some(t) = self.pledged_out(actor, target) {
                    q.lines.push(format!(
                        "This breaks your treaty with {}: −35 trust, +7 infamy",
                        name(content, t.other(actor))
                    ));
                }
            }
            StrategyAction::Intervene { target } => {
                let minor = state.minors.get(target).ok_or("Unknown regional state.")?;
                let d = rules.minor(target).ok_or("Unknown regional state.")?;
                self.occupied_refusal(content, target)?;
                if minor.sphere.as_ref() == Some(actor) {
                    return Err(format!("{} is already in your sphere.", d.name));
                }
                if let Some(owner) = &minor.sphere
                    && (state.has_pact(actor, owner, Pact::Alliance)
                        || nation.overlord.as_ref() == Some(owner))
                {
                    return Err(format!(
                        "{} belongs to your ally {}.",
                        d.name,
                        name(content, owner)
                    ));
                }
                if state.interventions.iter().any(|i| &i.actor == actor) {
                    return Err("One intervention at a time.".into());
                }
                if state.interventions.iter().any(|i| &i.target == target) {
                    return Err("Another power is already intervening there.".into());
                }
                if nation.disarmed_until.is_some_and(|d| d > self.day) {
                    return Err("Disarmament terms forbid interventions.".into());
                }
                q.influence = 45;
                q.cash = Money(self.intervention_cost(content, actor, d.weight));
                q.days = Some(120);
                q.lines = vec![
                    format!(
                        "{}% chance of success",
                        self.intervention_chance(content, actor, target)
                    ),
                    format!("Success: {} joins your sphere at 70%", d.name),
                    "Failure: −10 prestige and lighter forces".into(),
                    format!(
                        "Either way, +{} infamy, tension rises and others object",
                        if minor.sphere.is_some() { 9 } else { 5 }
                    ),
                ];
            }
        }
        Ok(q)
    }
    fn peace_lines(
        &self,
        content: &Content,
        war: &War,
        proposer: &CountryId,
        terms: PeaceTerms,
    ) -> Vec<String> {
        let other = if &war.attacker == proposer {
            &war.defender
        } else {
            &war.attacker
        };
        let truce = format!("A {}-year truce follows", TRUCE_DAYS / 365);
        let (winner, loser) = match terms {
            PeaceTerms::White => {
                return vec!["The war ends with no gains on either side".into(), truce];
            }
            PeaceTerms::Enforce => (proposer, other),
            PeaceTerms::Concede => (other, proposer),
        };
        let goal = if winner == &war.attacker {
            war.goal
        } else {
            WarGoal::Humiliate
        };
        vec![
            format!(
                "{} wins against {}: {}",
                name(content, winner),
                name(content, loser),
                goal_text(goal)
            ),
            truce,
        ]
    }
    /// Shared legality of a declaration, without its cost.
    pub(super) fn war_legal(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
    ) -> Result<(), String> {
        let state = self.st();
        let them = name(content, target);
        let nation = &state.nations[actor];
        if state.at_war(actor, target) {
            return Err(format!("You are already at war with {them}."));
        }
        if let Some(overlord) = &nation.overlord {
            return Err(format!(
                "{} decides your foreign wars.",
                name(content, overlord)
            ));
        }
        if state.nations[target].overlord.as_ref() == Some(actor) {
            return Err(format!("{them} is your client."));
        }
        if state.has_pact(actor, target, Pact::Alliance) {
            return Err(format!("{them} is your ally."));
        }
        if state.has_pact(actor, target, Pact::Nonaggression) {
            return Err(format!("A non-aggression pact with {them} is in force."));
        }
        if let Some(until) = state
            .relation(actor, target)
            .and_then(|r| r.truce_until)
            .filter(|d| *d > self.day)
        {
            return Err(format!(
                "A truce with {them} holds until {}.",
                spelled(until)
            ));
        }
        if state
            .wars
            .iter()
            .any(|w| w.side(actor).is_some() && w.side(actor) == w.side(target))
        {
            return Err(format!("You are fighting alongside {them}."));
        }
        if state.wars_of(actor).count() >= 2 {
            return Err("Two wars at once is already too many.".into());
        }
        if nation.disarmed_until.is_some_and(|d| d > self.day) {
            return Err("Disarmament terms forbid offensive war.".into());
        }
        if nation.exhaustion >= 50 {
            return Err("The country is too exhausted for another war.".into());
        }
        Ok(())
    }
    pub(super) fn client_legal(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
    ) -> Result<(), String> {
        let state = self.st();
        let them = name(content, target);
        if self.nuclear_power(content, target) {
            return Err(format!("{them} is a nuclear power; it cannot be a client."));
        }
        if state.nations[target].overlord.is_some() {
            return Err(format!("{them} already answers to another power."));
        }
        if state.nations[target].total_force() * 100 >= state.nations[actor].total_force() * 60 {
            return Err(format!(
                "{them} is too strong: clients need under 60% of your forces."
            ));
        }
        Ok(())
    }
    /// Signed reasons behind another government's answer to a treaty offer.
    pub(super) fn pact_acceptance(
        &self,
        content: &Content,
        actor: &CountryId,
        target: &CountryId,
        pact: Pact,
    ) -> Acceptance {
        let state = self.st();
        let rules = content.strategy.as_ref().expect("strategy rules");
        let mut a = Acceptance::default();
        a.add(
            match pact {
                Pact::Trade => "Caution about new commitments",
                Pact::Nonaggression => "Reluctance to rule out force",
                _ => "The weight of a mutual defence promise",
            },
            match pact {
                Pact::Trade => -28,
                Pact::Nonaggression => -30,
                _ => -80,
            },
        );
        a.add("Opinion of you", state.opinion(actor, target));
        a.add(
            "Alarm at what you have taken",
            -self.alarm(target, actor) / 3,
        );
        if self.nuclear_outcast(actor) {
            a.add("You used nuclear weapons", -45);
        }
        self.embassy_reasons(actor, target, Some(pact), &mut a);
        a.add(
            "Your international standing",
            (state.nations[actor].prestige - 40) / 5,
        );
        let regime = |id: &CountryId| {
            self.governing_regime(content, id)
                .is_ok_and(|r| r.competitive())
        };
        if pact == Pact::Alliance {
            a.add(
                if regime(actor) == regime(target) {
                    "Compatible political systems"
                } else {
                    "Different political systems"
                },
                if regime(actor) == regime(target) {
                    6
                } else {
                    -12
                },
            );
            let held = state.partners(target, Pact::Alliance).len() as i32;
            a.add("Already tied to other allies", -6 * (held - 2).max(0));
            if self.nuclear_power(content, target) {
                a.add("A nuclear guarantee is not given lightly", -15);
            }
            let mine = state.partners(actor, Pact::Alliance).len() as i32;
            a.add("Your alliances could drag them in", -4 * (mine - 3).max(0));
        }
        if pact == Pact::Trade {
            a.add(
                "Economic interest",
                (self.scale(content, actor) / 250).clamp(1, 10) as i32,
            );
            let held = state.partners(target, Pact::Trade).len() as i32;
            a.add("Protecting existing partners", -2 * (held - 5).max(0));
        }
        if pact == Pact::Nonaggression && rules.adjacent(actor, target) {
            a.add("A quiet shared border", 10);
        }
        if pact != Pact::Trade {
            let own = state.nations[target].total_force().max(1);
            let ratio = state.nations[actor].total_force() * 10 / own;
            a.add("Your military weight", (ratio - 5).clamp(-6, 12));
            // Two shared rivals already count in full.
            let hostile = |x: &CountryId, o: &CountryId| state.opinion(x, o) <= -40;
            let shared = (state.nations.keys())
                .filter(|o| *o != actor && *o != target && hostile(actor, o) && hostile(target, o))
                .take(2)
                .count() as i32;
            a.add("Shared rivals", (shared * 6).min(12));
        }
        if pact != Pact::Alliance && state.has_pact(actor, target, Pact::Alliance) {
            a.add("Existing alliance", 15);
        }
        if pact == Pact::Alliance && state.has_pact(actor, target, Pact::Trade) {
            a.add("Existing trade ties", 5);
        }
        if state
            .partners(target, Pact::Alliance)
            .iter()
            .any(|ally| state.at_war(actor, ally) || state.opinion(actor, ally) <= -50)
        {
            a.add("You are at odds with their ally", -20);
        }
        if pact == Pact::Alliance {
            self.alliance_interest(content, actor, target, &mut a);
        }
        if pact == Pact::Alliance && state.wars_of(actor).next().is_some() {
            a.add("You are at war", -30);
        }
        if actor == &self.player {
            match state.difficulty {
                Difficulty::Relaxed => a.add("Relaxed difficulty", 8),
                Difficulty::Standard => {}
                Difficulty::Ruthless => a.add("Ruthless difficulty", -8),
            }
        }
        a
    }
    /// Signed reasons behind the opposing leader's answer to peace terms.
    pub(super) fn peace_acceptance(
        &self,
        content: &Content,
        war: &War,
        actor: &CountryId,
        terms: PeaceTerms,
    ) -> Acceptance {
        if terms == PeaceTerms::Concede {
            let mut a = Acceptance::default();
            a.add("They get what they wanted", 50);
            return a;
        }
        let demands = match terms {
            PeaceTerms::White => vec![],
            _ if &war.attacker == actor => vec![Demand::Goal(war.goal)],
            _ => vec![Demand::Goal(WarGoal::Humiliate)],
        };
        self.settlement_acceptance(content, war, actor, &demands, &[])
    }
    /// All nations, strongest first.
    pub fn power_ranking(&self, content: &Content) -> Vec<PowerScore> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        let size = |c: &CountryId| self.scale(content, c);
        let mut scores = Self::scores(content, state, size, |id| {
            let c = &self.countries[id];
            let daily = self.gdp(content, id) / 365;
            if c.report.output.0 <= 0 {
                (100, c.approval, 95)
            } else {
                (
                    // Output already counts every factory where there is an economy.
                    (c.report.output.0 * 100 / daily.max(1)).clamp(40, 200)
                        * if self.has_economy() {
                            100
                        } else {
                            self.industrial_growth(id)
                        }
                        / 100,
                    c.approval,
                    (c.report.energy_coverage + c.report.food_coverage) / 2,
                )
            }
        });
        self.fold_merged(&mut scores);
        scores.sort_by(|a, b| {
            b.total()
                .cmp(&a.total())
                .then_with(|| a.country.cmp(&b.country))
        });
        scores
    }
    /// Industry against its opening size, in percent; half the growth counts, since
    /// factories are only part of an economy.
    pub fn industrial_growth(&self, id: &CountryId) -> i64 {
        let sum = |levels: &[i32]| levels.iter().map(|v| i64::from(*v)).sum::<i64>();
        let opening = sum(&industry_profile(id).levels).max(1);
        let now = self
            .national_industry(id)
            .map_or(opening, |n| sum(&n.levels));
        (100 + (now - opening) * 50 / opening).clamp(60, 200)
    }
    fn scores(
        content: &Content,
        state: &StrategyState,
        size: impl Fn(&CountryId) -> i64,
        society: impl Fn(&CountryId) -> (i64, i32, i32),
    ) -> Vec<PowerScore> {
        let Some(rules) = &content.strategy else {
            return vec![];
        };
        let mut reach: BTreeMap<&CountryId, i32> = BTreeMap::new();
        for m in &rules.minors {
            if let Some(owner) = state.minors.get(&m.code).and_then(|s| s.sphere.as_ref()) {
                *reach.entry(owner).or_insert(0) += 2 * m.weight;
            }
        }
        for r in &state.relations {
            for p in &r.pacts {
                let v = match p {
                    Pact::Alliance => 5,
                    Pact::Trade => 2,
                    _ => 0,
                };
                *reach.entry(&r.a).or_insert(0) += v;
                *reach.entry(&r.b).or_insert(0) += v;
            }
        }
        for n in state.nations.values() {
            if let Some(o) = &n.overlord {
                *reach.entry(o).or_insert(0) += 10;
            }
        }
        state
            .nations
            .iter()
            .map(|(id, n)| {
                let (output, approval, needs) = society(id);
                PowerScore {
                    country: id.clone(),
                    economy: (size(id) * output / 1000) as i32,
                    military: n.total_force() * (50 + n.readiness / 2) / 100,
                    reach: reach.get(id).copied().unwrap_or(0),
                    prestige: n.prestige,
                    society: (approval + needs) / 4,
                }
            })
            .collect()
    }
    /// Place in the opening order of powers, starting at one.
    pub fn opening_rank(&self, content: &Content, id: &CountryId) -> usize {
        let scores = opening_scores(content);
        let own = (scores.iter().find(|s| &s.0 == id)).map_or(0, |s| s.1);
        1 + scores.iter().filter(|s| s.1 > own).count()
    }
    pub(super) fn influence_parts(
        &self,
        content: &Content,
        id: &CountryId,
        add: &mut dyn FnMut(&str, i32),
    ) {
        let (Some(state), Some(country)) = (&self.strategy, self.countries.get(id)) else {
            return;
        };
        let n = &state.nations[id];
        let sum = std::cell::Cell::new(0);
        let mut push = |label: &str, v: i32| {
            if v != 0 {
                add(label, v);
                sum.set(sum.get() + v);
            }
        };
        push("Foreign ministry", 85);
        push("Domestic approval", country.approval - 50);
        push("Prestige", n.prestige / 3);
        for m in n
            .modifiers
            .iter()
            .filter(|m| m.kind == EffectKind::InfluenceGain)
        {
            push(&m.source, m.amount);
        }
        // Standing commitments keep the diplomatic service busy before any new idea.
        push("Envoys", -ENVOY_UPKEEP * n.envoys.len() as i32);
        push("Sphere commitments", -self.sphere_weight(content, id) / 2);
        push(
            "Alliance obligations",
            -ALLIANCE_UPKEEP * state.partners(id, Pact::Alliance).len() as i32,
        );
        push("War exhaustion", -n.exhaustion);
        push("Wars", -10 * state.wars_of(id).count() as i32);
        let adjustment = if id == &self.player {
            match state.difficulty {
                Difficulty::Relaxed => 25,
                Difficulty::Standard => 0,
                Difficulty::Ruthless => -20,
            }
        } else if state.difficulty == Difficulty::Ruthless {
            15
        } else {
            0
        };
        let base = sum.get();
        push("Difficulty", base.max(0) * adjustment / 100);
        if sum.get() < 20 {
            let floor = 20 - sum.get();
            push("Minimum diplomatic service", floor);
        }
        // Goodwill nobody calls in is slowly forgotten.
        let unused = n.influence / 100 - INFLUENCE_COMFORT;
        push(
            "Unused goodwill fades",
            -(unused.max(0) + (unused - INFLUENCE_COMFORT).max(0)) * 6 / 10,
        );
    }
    pub(super) fn influence_total(&self, content: &Content, id: &CountryId) -> i32 {
        let mut sum = 0;
        self.influence_parts(content, id, &mut |_, v| sum += v);
        sum
    }
    /// Daily influence in hundredths with labelled contributions.
    pub fn influence_rate(&self, content: &Content, id: &CountryId) -> (i32, Vec<(String, i32)>) {
        let mut parts = vec![];
        self.influence_parts(content, id, &mut |label, v| parts.push((label.into(), v)));
        (parts.iter().map(|(_, v)| v).sum(), parts)
    }
    /// Yearly value in millions of a trade agreement for `id`.
    pub fn trade_value(&self, content: &Content, id: &CountryId, with: &CountryId) -> i64 {
        let product = i128::from(self.gdp(content, id)) * i128::from(self.gdp(content, with));
        let base = ((product.isqrt() * 15 / 10_000) as i64).min(self.bps(content, id, 80));
        (base * i64::from(100 + self.embassy_trade(id, with)) / 100).max(1)
    }
    /// What the national budget gains or loses on an average day. Much tax arrives in
    /// one monthly payment, so a single settled day says little. Receipts are averaged
    /// over the last month; one-off purchases are left out.
    pub fn average_daily_balance(&self, content: &Content) -> i64 {
        let id = &self.player;
        let c = &self.countries[id];
        let elapsed = content.start_day().map_or(0, crate::CampaignDay::units);
        let window = self.day.units().saturating_sub(elapsed).min(30);
        if window == 0 {
            return 0;
        }
        if self.has_economy() {
            let r = &c.report;
            return r.revenue.0 + self.strategy_income(content, id).0 / 365
                - r.spending.0
                - r.interest.0
                - r.unpaid.0;
        }
        let entries = || self.ledger.iter().filter(|e| &e.country == id);
        let taxes = entries()
            .filter(|e| e.to == Account::Treasury && e.day.units() + window > self.day.units())
            .filter(|e| e.reason.to_string().contains("ncome tax"))
            .map(|e| e.amount.0)
            .sum::<i64>()
            / i64::from(window);
        let local: i64 = c.subnational.as_ref().map_or(0, |state| {
            state
                .regions
                .iter()
                .map(|region| {
                    let paid = region
                        .last
                        .as_ref()
                        .map_or(0, |last| last.paid_base.0 + last.paid_supplement.0);
                    taxes * region.tax_entitlement_bps.units_i64() / 10_000 - paid
                })
                .sum()
        });
        let strategic = if self.strategy.is_some() {
            self.strategy_income(content, id).0 / 365
        } else {
            0
        };
        // The day's spending leaves out monthly strategic bills; their yearly rate counts them.
        let due = c.report.spending.0 + c.report.interest.0 + c.report.unpaid.0;
        taxes + strategic - due - local
    }
    /// Net yearly strategic income in millions with labelled contributions.
    pub fn strategy_income(&self, content: &Content, id: &CountryId) -> (i64, Vec<(String, i64)>) {
        let Some(state) = self
            .strategy
            .as_ref()
            .filter(|s| s.nations.contains_key(id))
        else {
            return (0, vec![]);
        };
        let n = &state.nations[id];
        let mut parts: Vec<(String, i64)> = vec![];
        let mut push = |label: &str, v: i64| {
            if v != 0 {
                parts.push((label.into(), v));
            }
        };
        push(
            "Spheres of influence",
            self.scale(content, id) * i64::from(self.sphere_weight(content, id)) * 2 / 5,
        );
        push(
            "Trade agreements",
            state
                .partners(id, Pact::Trade)
                .iter()
                .map(|p| self.trade_value(content, id, p))
                .sum(),
        );
        for m in n.modifiers.iter().filter(|m| m.kind == EffectKind::Income) {
            push(&m.source, self.bps(content, id, m.amount));
        }
        push(
            "Client tribute",
            state.clients(id).map(|c| self.bps(content, c, 30)).sum(),
        );
        if n.overlord.is_some() {
            push("Tribute paid", -self.bps(content, id, 30));
        }
        push(
            "Force upkeep",
            -self.standing_force_upkeep(content, id) - self.extra_force_upkeep(content, id),
        );
        push("Envoys", -self.bps(content, id, n.envoys.len() as i32));
        push(
            "Departments spend idle cash",
            -self.idle_cash_spending(content, id),
        );
        push(
            "Mobilisation",
            -match n.mobilisation {
                Mobilisation::Peacetime => 0,
                Mobilisation::Heightened => self.bps(content, id, 30),
                Mobilisation::Mobilised => self.bps(content, id, 120),
            },
        );
        let (lost, enforcing) = self.sanction_bills(content, id);
        push("Foreign sanctions", -lost);
        push("Sanctions you enforce", -enforcing);
        (parts.iter().map(|(_, v)| v).sum(), parts)
    }
    pub fn envoy_slots(&self, content: &Content, id: &CountryId) -> i32 {
        let (Some(state), Some(rules)) = (&self.strategy, &content.strategy) else {
            return 0;
        };
        let base = rules.nation(id).map_or(0, |n| n.envoys);
        state
            .nations
            .get(id)
            .map_or(0, |n| (base + n.modifier(EffectKind::EnvoySlots)).max(1))
    }
    fn envoy_effect(&self, id: &CountryId) -> i32 {
        (100 + self.nation(id).modifier(EffectKind::EnvoyEffect)).clamp(25, 300)
    }
    pub(super) fn envoy_opinion(&self, id: &CountryId) -> i32 {
        (4 * self.envoy_effect(id) / 100).max(1)
    }
    /// Monthly share one envoy adds in a regional state before rivals respond.
    pub(super) fn envoy_share(&self, content: &Content, id: &CountryId, code: &str) -> i32 {
        let state = self.st();
        let n = &state.nations[id];
        let stability = state.minors.get(code).map_or(50, |m| m.stability);
        let base = 3 + n.prestige / 25 + (self.scale(content, id) / 1000).min(3) as i32;
        // Stable states move slowly and a wide sphere stretches every service.
        let spread = 100 + 3 * self.sphere_weight(content, id);
        // Existing ties open doors; a stranger starts from nothing.
        let ties = content
            .strategy
            .as_ref()
            .and_then(|s| s.minor(code)?.leanings.get(id).copied())
            .unwrap_or(0);
        let milli = i64::from(base * (50 + ties.min(25) * 3))
            * i64::from(self.envoy_effect(id))
            * i64::from(115 - stability * 6 / 10)
            / i64::from(spread);
        let help = self.regional_help(id, code);
        ((milli + 5_000) / 10_000).clamp(1, 15) as i32 + help
    }
    /// One month of competition in a regional state, shared by forecast and runtime.
    pub(super) fn stepped_minor(&self, content: &Content, code: &str) -> Option<Minor> {
        let state = self.strategy.as_ref()?;
        let natural = &content.strategy.as_ref()?.minor(code)?.leanings;
        let mut minor = state.minors.get(code)?.clone();
        let posted: Vec<&CountryId> = state
            .nations
            .iter()
            .filter(|(_, n)| n.envoys.iter().any(|e| e.target == code))
            .map(|(id, _)| id)
            .collect();
        for (id, share) in &mut minor.influence {
            if posted.contains(&id) {
                continue;
            }
            let floor = natural.get(id).copied().unwrap_or(0);
            let held = minor.sphere.as_ref() == Some(id);
            // A wide sphere cannot be minded from the capital alone.
            let hold = (80 - self.sphere_weight(content, id) * 2 / 3).clamp(35, 75);
            let floor = floor + self.regional_hold(id, code);
            if *share > if held { hold.max(floor) } else { floor } {
                *share -= 1;
            }
        }
        for id in posted {
            minor.gain(id, self.envoy_share(content, id, code));
        }
        minor.influence.retain(|_, v| *v > 0);
        Some(minor)
    }
    /// Months one more envoy would need to bring a state into a sphere if every
    /// current posting stayed put. `None` when four years would not be enough.
    pub fn months_to_sphere(&self, content: &Content, id: &CountryId, code: &str) -> Option<u32> {
        let state = self.strategy.as_ref()?;
        let natural = &content.strategy.as_ref()?.minor(code)?.leanings;
        let mut minor = state.minors.get(code)?.clone();
        let mut posted: Vec<(&CountryId, i32)> = state
            .nations
            .iter()
            .filter(|(c, n)| *c != id && n.envoys.iter().any(|e| e.target == code))
            .map(|(c, _)| (c, self.envoy_share(content, c, code)))
            .collect();
        posted.push((id, self.envoy_share(content, id, code)));
        for month in 0..=48 {
            let own = minor.influence.get(id).copied().unwrap_or(0);
            let rival = minor
                .influence
                .iter()
                .filter(|(c, _)| *c != id)
                .map(|(_, v)| *v)
                .max()
                .unwrap_or(0);
            if own >= SPHERE_THRESHOLD && own - rival >= 15 {
                return Some(month);
            }
            for (c, share) in &mut minor.influence {
                if *share > natural.get(c).copied().unwrap_or(0) + self.regional_hold(c, code)
                    && !posted.iter().any(|(p, _)| *p == c)
                {
                    *share -= 1;
                }
            }
            for (c, gain) in &posted {
                minor.gain(c, *gain);
            }
        }
        None
    }
    /// Expected monthly change of one power's share in a regional state.
    pub fn minor_trend(&self, content: &Content, code: &str, id: &CountryId) -> i32 {
        let Some(next) = self.stepped_minor(content, code) else {
            return 0;
        };
        let now = &self.st().minors[code].influence;
        next.influence.get(id).copied().unwrap_or(0) - now.get(id).copied().unwrap_or(0)
    }
    pub fn ambition_goals(&self, content: &Content, ambition: Ambition) -> Vec<AmbitionGoal> {
        let Some(state) = &self.strategy else {
            return vec![];
        };
        let id = &self.player;
        let (c, n) = (&self.countries[id], &state.nations[id]);
        let at_least = |label: &str, current: i64, target: i64| AmbitionGoal {
            label: label.into(),
            current,
            target,
            met: current >= target,
        };
        let at_most = |label: &str, current: i64, target: i64| AmbitionGoal {
            label: label.into(),
            current,
            target,
            met: current <= target,
        };
        let weight = i64::from(self.sphere_weight(content, id));
        let size = self.scale(content, id);
        match ambition {
            Ambition::Prosperity => vec![
                at_least("Public approval", c.approval.into(), 68),
                at_least(
                    "Energy and food delivered (%)",
                    c.report.energy_coverage.min(c.report.food_coverage).into(),
                    95,
                ),
                at_most(
                    "Public debt, % of GDP (ceiling)",
                    c.debt.0 * 100 / self.gdp(content, id),
                    20,
                ),
                at_most("Unpaid bills, $M (ceiling)", c.arrears.0, 0),
                at_least(
                    "Prestige",
                    n.prestige.into(),
                    content
                        .strategy
                        .as_ref()
                        .and_then(|s| s.nation(id))
                        .map_or(60, |p| i64::from(p.prestige + 10).clamp(40, 90)),
                ),
                at_least("Finished national focuses", n.completed.len() as i64, 30),
            ],
            Ambition::Concert => vec![
                at_least(
                    "Trade agreements",
                    state.partners(id, Pact::Trade).len() as i64,
                    10,
                ),
                at_least(
                    "Alliances",
                    state.partners(id, Pact::Alliance).len() as i64,
                    4,
                ),
                at_least("Sphere weight", weight, (10 + size / 100).clamp(10, 30)),
                at_most("World tension (ceiling)", state.tension.into(), 30),
            ],
            Ambition::Hegemony => {
                let opening = self.opening_rank(content, id) as i64;
                let rank = 1 + self
                    .power_ranking(content)
                    .iter()
                    .position(|s| &s.country == id)
                    .unwrap_or(0) as i64;
                // The five strongest must come first; a smaller power may settle for a seat
                // among the great ones.
                let target = (opening / 3).max(1);
                let triumphs = state
                    .concluded
                    .iter()
                    .filter(|w| w.winner.as_ref() == Some(id))
                    .count()
                    + state.clients(id).count();
                vec![
                    at_most("Power rank", rank, target),
                    at_least(
                        "Sphere weight",
                        weight,
                        if opening <= 1 {
                            80
                        } else {
                            (12 + size / 80).clamp(12, 45)
                        },
                    ),
                    at_least("Prestige", n.prestige.into(), 60),
                    at_least(
                        "Wars won or clients held",
                        triumphs as i64,
                        // The strongest power has to prove more than that it is strong.
                        if opening <= 1 { 5 } else { 3 },
                    ),
                ]
            }
        }
    }
    /// The older, shorter form of `focus_status`.
    pub fn agenda_status(&self, content: &Content, id: &CountryId, agenda: &str) -> AgendaStatus {
        match self.focus_status(content, id, agenda) {
            FocusStatus::Done(_) => AgendaStatus::Completed,
            FocusStatus::Running(done, days) => AgendaStatus::Active(done, days),
            FocusStatus::Open | FocusStatus::Paused(..) => AgendaStatus::Available,
            FocusStatus::Locked(why) => AgendaStatus::Locked(why.join(" ")),
            FocusStatus::Closed(why) => AgendaStatus::Locked(why),
        }
    }
}
pub(super) fn goal_text(goal: WarGoal) -> &'static str {
    match goal {
        WarGoal::Humiliate => "public humiliation and a large transfer of prestige",
        WarGoal::Reparations => "reparations worth 3% of the loser's GDP, and +4 infamy",
        WarGoal::Disarm => "40% fewer forces and no recruitment for five years, and +6 infamy",
        WarGoal::Client => "the loser becomes a client state and pays tribute, and +14 infamy",
    }
}
